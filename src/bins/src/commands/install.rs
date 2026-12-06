use crate::setup_errors::SetupError;
use crate::{dialogs, shared, windows};
use velopack::constants;
use velopack::locator::*;
use velopack::{bundle::BundleZip, wide_strings::string_to_wide, windows_channel_tag};

use ::windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
use anyhow::Result;
use pretty_bytes_rust::{pretty_bytes, PrettyBytesOptions};
use std::{
    ffi::OsString,
    fs::{self},
    path::{Path, PathBuf},
};

/// Installs the given package. If `channel_override` is set, the installed manifest's `<channel>`
/// is rewritten to it before any hooks run or the app is launched.
pub fn install(pkg: &mut BundleZip, install_to: Option<&PathBuf>, start_args: Option<Vec<OsString>>, channel_override: Option<&str>) -> Result<()> {
    // find and parse nuspec
    info!("Reading package manifest...");
    let app = pkg.read_manifest()?;

    info!("Package manifest loaded successfully.");
    info!("    Package ID: {}", app.id);
    info!("    Package Version: {}", app.version);
    info!("    Package Title: {}", app.title);
    info!("    Package Authors: {}", app.authors);
    info!("    Package Description: {}", app.description);
    info!("    Package Machine Architecture: {}", app.machine_architecture);
    info!("    Package Runtime Dependencies: {}", app.runtime_dependencies);

    if !windows::prerequisite::prompt_and_install_all_missing(&app.title, &app.version.to_string(), &app.runtime_dependencies, None)? {
        info!("Cancelling setup. Pre-requisites not installed.");
        return Ok(());
    }

    info!("Determining install directory...");
    let (root_path, _root_is_default) = if let Some(path) = install_to {
        (path.clone(), false)
    } else {
        let appdata = windows::known_path::get_local_app_data()?;
        (Path::new(&appdata).join(&app.id), true)
    };

    // path needs to exist for future operations (disk space etc)
    if !root_path.exists() {
        shared::retry_io(|| fs::create_dir_all(&root_path))?;
    }

    info!("Installation Directory: {:?}", root_path);

    // do we have enough disk space?
    let (compressed_size, extracted_size) = pkg.calculate_size();
    let required_space = compressed_size + extracted_size + (50 * 1000 * 1000); // archive + velopack overhead

    let mut free_space: u64 = 0;
    let root_pcwstr = string_to_wide(&root_path);
    if let Ok(()) = unsafe { GetDiskFreeSpaceExW(root_pcwstr.as_pcwstr(), None, None, Some(&mut free_space)) } {
        if free_space < required_space {
            return Err(SetupError::InsufficientDiskSpace {
                app_title: app.title.clone(),
                required_space: format_disk_space(required_space),
                available_space: format_disk_space(free_space),
            }
            .into());
        }
    }

    info!(
        "There is {} free space available at destination, this package requires {}.",
        format_disk_space(free_space),
        format_disk_space(required_space)
    );

    // does this app support this OS / architecture?
    if !app.os_min_version.is_empty() && !windows::is_os_version_or_greater(&app.os_min_version)? {
        return Err(SetupError::OsVersionRequired {
            app_title: app.title.clone(),
            os_version: app.os_min_version.clone(),
        }
        .into());
    }

    if !app.machine_architecture.is_empty() && !windows::is_cpu_architecture_supported(&app.machine_architecture)? {
        return Err(SetupError::CpuArchUnsupported {
            app_title: app.title.clone(),
            machine_arch: app.machine_architecture.clone(),
        }
        .into());
    }

    let mut root_path_renamed: Option<PathBuf> = None;
    // does the target directory exist and have files? (eg. already installed)
    if !shared::is_dir_empty(&root_path) {
        // the target directory is not empty, and not dead
        let installed_version = auto_locate_app_manifest(LocationContext::FromSpecifiedRootDir(root_path.clone(), None))
            .ok()
            .map(|loc| loc.get_manifest_version().clone());
        // Running a newer installer is how a user updates by hand: there is nothing to ask.
        let is_update = installed_version.as_ref().is_some_and(|installed| installed < &app.version);
        if !is_update {
            match dialogs::show_existing_install_dialog(&app.title, &app.version, &root_path, installed_version.as_ref()) {
                dialogs::ExistingInstall::Install => {}
                dialogs::ExistingInstall::Start => {
                    // The installed updater starts the app the way its launcher does, runtime check included.
                    let update_exe = root_path.join("Update.exe");
                    info!("User chose to start the existing installation with {:?}.", update_exe);
                    std::process::Command::new(&update_exe)
                        .arg("start")
                        .current_dir(&root_path)
                        .spawn()
                        .map_err(|e| anyhow::anyhow!("Unable to start {:?}: {}", update_exe, e))?;
                    return Ok(());
                }
                dialogs::ExistingInstall::Cancel => {
                    error!("Directory already exists, and user cancelled overwrite.");
                    return Ok(());
                }
            }
        }
        info!("User chose to overwrite existing installation.");

        shared::force_stop_package(&root_path).map_err(|z| SetupError::StopApplicationFailed {
            app_title: app.title.clone(),
            error: z.to_string(),
        })?;

        let renamed = root_path.with_extension(shared::random_string(16));
        info!("Renaming existing directory to '{:?}' to allow rollback...", renamed);

        shared::retry_io(|| fs::rename(&root_path, &renamed)).map_err(|_| SetupError::RemoveExistingDirFailed {
            app_title: app.title.clone(),
        })?;

        root_path_renamed = Some(renamed);
    }

    info!("Preparing and cleaning installation directory...");
    remove_dir_all::ensure_empty_dir(&root_path)?;

    info!("Acquiring lock...");
    let paths = create_config_from_root_dir(&root_path);
    let locator = VelopackLocator::new_with_manifest(paths, app);
    let _mutex = locator.try_get_exclusive_lock()?;

    let tx = if dialogs::get_silent() {
        info!("Will not show splash because silent mode is on.");
        let (tx, _) = std::sync::mpsc::channel::<i16>();
        tx
    } else {
        info!("Reading splash image...");
        let manifest = locator.get_manifest();
        let splash_bytes = pkg.get_splash_bytes();
        windows::splash::show_splash_dialog(
            manifest.title,
            manifest.version.to_string(),
            splash_bytes,
            windows::splash::SplashOptions {
                splash_progress_color: Some(manifest.splash_progress_color),
            },
        )
    };

    let install_result = install_impl(pkg, &locator, &tx, start_args, channel_override, root_path_renamed.as_deref());
    let _ = tx.send(windows::splash::MSG_CLOSE);

    if install_result.is_ok() {
        info!("Installation completed successfully!");
        if let Some(renamed) = root_path_renamed {
            info!("Removing rollback directory...");
            let _ = shared::retry_io(|| remove_dir_all::remove_dir_all(&renamed));
        }
    } else {
        error!("Installation failed!");
        if let Some(renamed) = root_path_renamed {
            info!("Rolling back installation...");
            let _ = shared::force_stop_package(&root_path);
            let _ = shared::retry_io(|| remove_dir_all::remove_dir_all(&root_path));
            let _ = shared::retry_io(|| fs::rename(&renamed, &root_path));
        } else {
            // Nothing was installed here before, so nothing of a failed install is worth keeping.
            info!("Removing the incomplete installation...");
            drop(_mutex);
            let _ = shared::retry_io(|| remove_dir_all::remove_dir_all(&root_path));
        }
        if install_result.as_ref().is_err_and(|e| e.downcast_ref::<shared::runtime::Cancelled>().is_some()) {
            info!("The user cancelled the installation.");
            return Ok(());
        }
        install_result?;
    }

    Ok(())
}

fn format_disk_space(bytes: u64) -> String {
    pretty_bytes(
        bytes,
        Some(PrettyBytesOptions {
            use_1024_instead_of_1000: Some(false),
            number_of_decimal: Some(2),
            remove_zero_decimal: Some(false),
        }),
    )
}

#[cfg(test)]
mod tests {
    #[test]
    fn format_disk_space_uses_byte_units() {
        assert_eq!(super::format_disk_space(832_980_000), "832.98 MB");
    }
}

fn install_impl(
    pkg: &mut BundleZip,
    locator: &VelopackLocator,
    tx: &std::sync::mpsc::Sender<i16>,
    start_args: Option<Vec<OsString>>,
    channel_override: Option<&str>,
    previous_root: Option<&Path>,
) -> Result<()> {
    info!("Starting installation!");

    // all application paths
    let updater_path = locator.get_update_path();
    let packages_path = locator.get_packages_dir();
    let current_path = locator.get_current_bin_dir();
    let nupkg_path = locator.get_ideal_local_nupkg_path(None, None);
    let main_exe_path = locator.get_main_exe_path();

    info!("Extracting Update.exe...");
    let _ = pkg
        .extract_zip_predicate_to_path(|name| name.ends_with("Squirrel.exe"), &updater_path)
        .map_err(|_| SetupError::UpdateExeMissing {
            app_title: locator.get_manifest_title(),
        })?;
    super::uninstall::copy_uninstall_exe(&updater_path, locator.get_is_portable())?;

    let _ = pkg.extract_stubs_to_dir(locator.get_root_dir());
    let _ = tx.send(5);

    info!("Copying nupkg to packages directory...");
    shared::retry_io(|| fs::create_dir_all(&packages_path))?;
    pkg.copy_bundle_to_file(&nupkg_path)?;
    let _ = tx.send(10);

    pkg.extract_lib_contents_to_path(&current_path, |p| {
        let _ = tx.send(((p as f32) / 100.0 * 80.0 + 10.0) as i16);
    })?;

    // must happen before the install hook runs / the app is launched, so they see the new channel
    if let Some(channel) = channel_override {
        info!("Applying channel override '{}' to installed manifest...", channel);
        if let Err(e) = windows_channel_tag::patch_installed_channel(&locator.get_root_dir(), channel) {
            warn!("Failed to apply channel override (non-fatal): {}", e);
        }
    }

    // A package without a main executable names a runtime to download; an installation this one
    // replaces may already have it.
    let previous_current = previous_root.map(|root| root.join("current"));
    windows::runtime::prepare(
        &windows::runtime::Request {
            app_dir: &current_path,
            locator,
            previous_app_dir: previous_current.as_deref(),
            previous_root,
            stub: &windows::runtime::stub_path(&locator.get_root_dir(), locator),
        },
        &dialogs::progress::ChannelProgressReporter::new(tx.clone()),
    )
    .map_err(|e| match e.downcast::<shared::runtime::Cancelled>() {
        Ok(cancelled) => anyhow::Error::from(cancelled),
        // The dialog names the cause in the system's language; the log keeps the error itself.
        Err(e) => {
            error!("Unable to prepare the runtime: {:?}", e);
            SetupError::RuntimeFailed { app_title: locator.get_manifest_title(), message: windows::runtime::failure_message(&e, true) }.into()
        }
    })?;
    // What is left takes moments and is not worth undoing.
    dialogs::progress::disallow_cancel();
    let _ = tx.send(windows::splash::MSG_INDEFINITE);

    if !main_exe_path.exists() {
        return Err(SetupError::MainExeMissing {
            app_title: locator.get_manifest_title(),
        }
        .into());
    }

    if locator.get_manifest_shortcut_locations() != ShortcutLocationFlags::NONE {
        info!("Creating shortcuts...");
        windows::create_or_update_manifest_lnks(locator, None);
    }

    info!("Starting process install hook");
    if !windows::run_hook(locator, constants::HOOK_CLI_INSTALL, 30) {
        dialogs::show_install_hook_warning(&locator.get_manifest_title());
    }

    let _ = tx.send(100);
    windows::registry::write_uninstall_entry(locator)?;

    if !dialogs::get_silent() {
        info!("Starting app...");
        shared::start_package(locator, start_args, Some(constants::HOOK_ENV_FIRSTRUN))?;
    }

    Ok(())
}
