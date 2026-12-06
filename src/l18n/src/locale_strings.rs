use crate::locale_constants::*;
use crate::localization::format_message;
use fluent::FluentArgs;

// --- No-arg functions ---

pub fn btn_cancel() -> String {
    format_message(BTN_CANCEL, None)
}

pub fn btn_install_update() -> String {
    format_message(BTN_INSTALL_UPDATE, None)
}

pub fn btn_install() -> String {
    format_message(BTN_INSTALL, None)
}

pub fn btn_update() -> String {
    format_message(BTN_UPDATE, None)
}

pub fn btn_downgrade() -> String {
    format_message(BTN_DOWNGRADE, None)
}

pub fn btn_repair() -> String {
    format_message(BTN_REPAIR, None)
}

pub fn btn_open_log() -> String {
    format_message(BTN_OPEN_LOG, None)
}

pub fn btn_open_install_dir() -> String {
    format_message(BTN_OPEN_INSTALL_DIR, None)
}

pub fn btn_ok() -> String {
    format_message(BTN_OK, None)
}

pub fn btn_uninstall_keep_data() -> String {
    format_message(BTN_UNINSTALL_KEEP_DATA, None)
}

pub fn btn_uninstall_delete_data() -> String {
    format_message(BTN_UNINSTALL_DELETE_DATA, None)
}

pub fn uninstall_confirm_body() -> String {
    format_message(UNINSTALL_CONFIRM_BODY, None)
}

pub fn elevate_header(app: &str) -> String {
    let mut args = FluentArgs::new();
    args.set("app_title", app.to_string());
    format_message(ELEVATE_HEADER, Some(&args))
}

pub fn restart_header(app: &str) -> String {
    let mut args = FluentArgs::new();
    args.set("app_title", app.to_string());
    format_message(RESTART_HEADER, Some(&args))
}

pub fn missing_deps_header(app: &str) -> String {
    let mut args = FluentArgs::new();
    args.set("app_title", app.to_string());
    format_message(MISSING_DEPS_HEADER, Some(&args))
}

pub fn uninstall_errors_header(app: &str) -> String {
    let mut args = FluentArgs::new();
    args.set("app_title", app.to_string());
    format_message(UNINSTALL_ERRORS_HEADER, Some(&args))
}

pub fn error_header() -> String {
    format_message(ERROR_HEADER, None)
}

pub fn setup_error_header(app: &str) -> String {
    let mut args = FluentArgs::new();
    args.set("app_title", app.to_string());
    format_message(SETUP_ERROR_HEADER, Some(&args))
}

pub fn install_hook_header(app: &str) -> String {
    let mut args = FluentArgs::new();
    args.set("app_title", app.to_string());
    format_message(INSTALL_HOOK_HEADER, Some(&args))
}

pub fn uninstall_header(app: &str) -> String {
    let mut args = FluentArgs::new();
    args.set("app_title", app.to_string());
    format_message(UNINSTALL_HEADER, Some(&args))
}

pub fn start_corrupt_header(app: &str) -> String {
    let mut args = FluentArgs::new();
    args.set("app_title", app.to_string());
    format_message(START_CORRUPT_HEADER, Some(&args))
}

pub fn apply_header(app: &str) -> String {
    let mut args = FluentArgs::new();
    args.set("app_title", app.to_string());
    format_message(APPLY_HEADER, Some(&args))
}

pub fn restart_body() -> String {
    format_message(RESTART_BODY, None)
}

pub fn overwrite_repair_body(app: &str, version: &str) -> String {
    let mut args = FluentArgs::new();
    args.set("app_title", app.to_string());
    args.set("app_version", version.to_string());
    format_message(OVERWRITE_REPAIR_BODY, Some(&args))
}

pub fn uninstall_body() -> String {
    format_message(UNINSTALL_BODY, None)
}

pub fn uninstall_progress_body() -> String {
    format_message(UNINSTALL_PROGRESS_BODY, None)
}

pub fn install_hook_body() -> String {
    format_message(INSTALL_HOOK_BODY, None)
}

pub fn start_corrupt_body() -> String {
    format_message(START_CORRUPT_BODY, None)
}

// --- With-arg functions ---

pub fn title_update(app: &str) -> String {
    let mut args = FluentArgs::new();
    args.set("app_title", app.to_string());
    format_message(TITLE_UPDATE, Some(&args))
}

pub fn title_setup(app: &str) -> String {
    let mut args = FluentArgs::new();
    args.set("app_title", app.to_string());
    format_message(TITLE_SETUP, Some(&args))
}

pub fn title_uninstall(app: &str) -> String {
    let mut args = FluentArgs::new();
    args.set("app_title", app.to_string());
    format_message(TITLE_UNINSTALL, Some(&args))
}

pub fn uninstall_confirm_title(app: &str) -> String {
    let mut args = FluentArgs::new();
    args.set("app_title", app.to_string());
    format_message(UNINSTALL_CONFIRM_TITLE, Some(&args))
}

pub fn uninstall_progress_header(app: &str) -> String {
    let mut args = FluentArgs::new();
    args.set("app_title", app.to_string());
    format_message(UNINSTALL_PROGRESS_HEADER, Some(&args))
}

pub fn error_title(program_name: &str) -> String {
    let mut args = FluentArgs::new();
    args.set("program_name", program_name.to_string());
    format_message(ERROR_TITLE, Some(&args))
}

pub fn elevate_body(app: &str, version: &str) -> String {
    let mut args = FluentArgs::new();
    args.set("app_title", app.to_string());
    args.set("app_version", version.to_string());
    format_message(ELEVATE_BODY, Some(&args))
}

pub fn missing_deps_body(app: &str, deps: &str) -> String {
    let mut args = FluentArgs::new();
    args.set("app_title", app.to_string());
    args.set("deps", deps.to_string());
    format_message(MISSING_DEPS_BODY, Some(&args))
}

pub fn uninstall_errors_body(app: &str) -> String {
    let mut args = FluentArgs::new();
    args.set("app_title", app.to_string());
    format_message(UNINSTALL_ERRORS_BODY, Some(&args))
}

pub fn uninstall_errors_log(path: &str) -> String {
    let mut args = FluentArgs::new();
    args.set("path", path.to_string());
    format_message(UNINSTALL_ERRORS_LOG, Some(&args))
}

pub fn overwrite_already_installed(app: &str) -> String {
    let mut args = FluentArgs::new();
    args.set("app_title", app.to_string());
    format_message(OVERWRITE_ALREADY_INSTALLED, Some(&args))
}

pub fn overwrite_older_installed(app: &str) -> String {
    let mut args = FluentArgs::new();
    args.set("app_title", app.to_string());
    format_message(OVERWRITE_OLDER_INSTALLED, Some(&args))
}

pub fn overwrite_update_body(old: &str, version: &str) -> String {
    let mut args = FluentArgs::new();
    args.set("old_version", old.to_string());
    args.set("app_version", version.to_string());
    format_message(OVERWRITE_UPDATE_BODY, Some(&args))
}

pub fn overwrite_newer_installed(app: &str) -> String {
    let mut args = FluentArgs::new();
    args.set("app_title", app.to_string());
    format_message(OVERWRITE_NEWER_INSTALLED, Some(&args))
}

pub fn overwrite_downgrade_body(app: &str, old: &str) -> String {
    let mut args = FluentArgs::new();
    args.set("app_title", app.to_string());
    args.set("old_version", old.to_string());
    format_message(OVERWRITE_DOWNGRADE_BODY, Some(&args))
}

pub fn overwrite_footer(path: &str) -> String {
    let mut args = FluentArgs::new();
    args.set("path", path.to_string());
    format_message(OVERWRITE_FOOTER, Some(&args))
}

pub fn splash_header(app: &str) -> String {
    let mut args = FluentArgs::new();
    args.set("app_title", app.to_string());
    format_message(SPLASH_HEADER, Some(&args))
}

pub fn splash_body(app: &str, version: &str) -> String {
    let mut args = FluentArgs::new();
    args.set("app_title", app.to_string());
    args.set("app_version", version.to_string());
    format_message(SPLASH_BODY, Some(&args))
}

pub fn deps_download_header(app: &str) -> String {
    let mut args = FluentArgs::new();
    args.set("app_title", app.to_string());
    format_message(DEPS_DOWNLOAD_HEADER, Some(&args))
}

pub fn deps_download_body(dep_name: &str) -> String {
    let mut args = FluentArgs::new();
    args.set("dep_name", dep_name.to_string());
    format_message(DEPS_DOWNLOAD_BODY, Some(&args))
}

pub fn apply_body(version: &str) -> String {
    let mut args = FluentArgs::new();
    args.set("app_version", version.to_string());
    format_message(APPLY_BODY, Some(&args))
}

pub fn setup_disk_space_insufficient(app: &str, required_space: &str, available_space: &str) -> String {
    let mut args = FluentArgs::new();
    args.set("app_title", app.to_string());
    args.set("required_space", required_space.to_string());
    args.set("available_space", available_space.to_string());
    format_message(SETUP_DISK_SPACE_INSUFFICIENT, Some(&args))
}

pub fn setup_windows_version_unsupported() -> String {
    format_message(SETUP_WINDOWS_VERSION_UNSUPPORTED, None)
}

pub fn setup_embedded_zip_missing() -> String {
    format_message(SETUP_EMBEDDED_ZIP_MISSING, None)
}

pub fn setup_os_version_required(os_version: &str) -> String {
    let mut args = FluentArgs::new();
    args.set("os_version", os_version.to_string());
    format_message(SETUP_OS_VERSION_REQUIRED, Some(&args))
}

pub fn setup_cpu_arch_unsupported(machine_arch: &str) -> String {
    let mut args = FluentArgs::new();
    args.set("machine_arch", machine_arch.to_string());
    format_message(SETUP_CPU_ARCH_UNSUPPORTED, Some(&args))
}

pub fn setup_stop_app_failed(error: &str) -> String {
    let mut args = FluentArgs::new();
    args.set("error", error.to_string());
    format_message(SETUP_STOP_APP_FAILED, Some(&args))
}

pub fn setup_remove_dir_failed() -> String {
    format_message(SETUP_REMOVE_DIR_FAILED, None)
}

pub fn setup_update_exe_missing() -> String {
    format_message(SETUP_UPDATE_EXE_MISSING, None)
}

pub fn setup_main_exe_missing() -> String {
    format_message(SETUP_MAIN_EXE_MISSING, None)
}

// --- Messages of the runtime download (this fork) ---

pub fn btn_retry() -> String {
    format_message(BTN_RETRY, None)
}

pub fn progress_cancelling() -> String {
    format_message(PROGRESS_CANCELLING, None)
}

pub fn runtime_prepare_body() -> String {
    format_message(RUNTIME_PREPARE_BODY, None)
}

pub fn runtime_prepare_header(app: &str) -> String {
    let mut args = FluentArgs::new();
    args.set("app_title", app.to_string());
    format_message(RUNTIME_PREPARE_HEADER, Some(&args))
}

pub fn runtime_download_starting() -> String {
    format_message(RUNTIME_DOWNLOAD_STARTING, None)
}

/// `done` and `total` are sizes already formatted for display.
pub fn runtime_downloading(done: &str, total: Option<&str>) -> String {
    let mut args = FluentArgs::new();
    args.set("done", done.to_string());
    match total {
        Some(total) => {
            args.set("total", total.to_string());
            format_message(RUNTIME_DOWNLOADING, Some(&args))
        }
        None => format_message(RUNTIME_DOWNLOADING_UNKNOWN, Some(&args)),
    }
}

pub fn runtime_verifying() -> String {
    format_message(RUNTIME_VERIFYING, None)
}

pub fn runtime_unpacking() -> String {
    format_message(RUNTIME_UNPACKING, None)
}

pub fn runtime_finishing() -> String {
    format_message(RUNTIME_FINISHING, None)
}

pub fn btn_start() -> String {
    format_message(BTN_START, None)
}

pub fn overwrite_incomplete_header(app: &str) -> String {
    let mut args = FluentArgs::new();
    args.set("app_title", app.to_string());
    format_message(OVERWRITE_INCOMPLETE_HEADER, Some(&args))
}

pub fn overwrite_incomplete_body(app: &str) -> String {
    let mut args = FluentArgs::new();
    args.set("app_title", app.to_string());
    format_message(OVERWRITE_INCOMPLETE_BODY, Some(&args))
}

pub fn runtime_failed_header(app: &str) -> String {
    let mut args = FluentArgs::new();
    args.set("app_title", app.to_string());
    format_message(RUNTIME_FAILED_HEADER, Some(&args))
}

pub fn runtime_failed_download() -> String {
    format_message(RUNTIME_FAILED_DOWNLOAD, None)
}

pub fn runtime_failed_invalid() -> String {
    format_message(RUNTIME_FAILED_INVALID, None)
}

pub fn runtime_failed_other() -> String {
    format_message(RUNTIME_FAILED_OTHER, None)
}

pub fn setup_runtime_download() -> String {
    format_message(SETUP_RUNTIME_DOWNLOAD, None)
}

pub fn setup_runtime_invalid() -> String {
    format_message(SETUP_RUNTIME_INVALID, None)
}

pub fn setup_runtime_other() -> String {
    format_message(SETUP_RUNTIME_OTHER, None)
}
