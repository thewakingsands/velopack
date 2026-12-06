use crate::{dialogs, shared, windows};
use std::{ffi::OsStr, fs, io, path::Path};
use velopack::{constants, locator::VelopackLocator};

use anyhow::{bail, Result};

pub const UNINSTALL_EXE_NAME: &str = "uninstall.exe";

pub(super) fn copy_uninstall_exe(update_exe: &Path, is_portable: bool) -> Result<()> {
    if !is_portable {
        let uninstall_exe = update_exe.with_file_name(UNINSTALL_EXE_NAME);
        shared::retry_io(|| fs::copy(update_exe, &uninstall_exe))?;
    }
    Ok(())
}

fn remove_user_data(package_id: &str) -> Result<()> {
    // The manifest is read from disk. Only use an exact, single Windows path component.
    if Path::new(package_id).file_name() != Some(OsStr::new(package_id)) || package_id.contains(':') || package_id.ends_with(['.', ' ']) {
        bail!("Invalid package ID for removing user data: {:?}", package_id);
    }

    let path = windows::known_path::get_roaming_app_data()?.join(package_id);
    info!("Removing user data directory {:?}", path);
    match fs::remove_dir_all(&path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e.into()),
    }
}

pub fn uninstall(locator: &VelopackLocator, delete_self: bool, delete_user_data: bool, log_path: Option<&Path>) -> Result<()> {
    info!("Command: Uninstall");

    let root_path = locator.get_root_dir();
    let app_title = locator.get_manifest_title();

    // open a dialog showing indeterminate progress. we have no notion of progress
    // while deleting files or running the uninstall hook.
    let reporter = dialogs::progress::show_uninstall_progress(&app_title);

    // the real app could be running at the moment
    let _ = shared::force_stop_package(&root_path);

    // run uninstall hook
    windows::run_hook(locator, constants::HOOK_CLI_UNINSTALL, 60);

    let package_id = locator.get_manifest_id();
    let user_data_failed = delete_user_data
        && remove_user_data(&package_id).is_err_and(|e| {
            error!("Unable to remove user data: {}", e);
            true
        });

    // remove all shortcuts pointing to the app
    windows::remove_all_shortcuts_for_root_dir(&root_path);

    info!("Removing directory '{:?}'", root_path);
    let _ = remove_dir_all::remove_dir_contents(&root_path);

    let temp_dir = std::env::temp_dir();
    let temp_dir = temp_dir.join(format!("velopack_{}", package_id));

    info!("Removing directory '{:?}'", temp_dir);
    let _ = remove_dir_all::remove_dir_all(&temp_dir);

    if let Err(e) = windows::registry::remove_uninstall_entry(locator) {
        error!("Unable to remove uninstall registry entry ({}).", e);
    }

    reporter.close();
    if user_data_failed {
        dialogs::show_uninstall_complete_with_errors_dialog(&app_title, log_path);
    } else {
        info!("Finished successfully.");
        dialogs::show_uninstall_complete(&app_title);
    }

    if delete_self {
        if let Err(e) = windows::register_intent_to_delete_self(3, &root_path) {
            warn!("Unable to schedule self delete ({}).", e);
        }
    }

    Ok(())
}
