#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod runtime;

use std::ffi::{c_char, CStr};

#[repr(C)]
struct CoreInfo {
    version_major: u32,
    version_minor: u32,
    version_patch: u32,
    name: *const c_char,
}

extern "C" {
    fn excodes_core_initialize() -> i32;
    fn excodes_core_get_info() -> CoreInfo;
    fn excodes_core_is_initialized() -> i32;
}

#[derive(serde::Serialize)]
struct CoreStatus {
    name: String,
    version: String,
    initialized: bool,
}

#[tauri::command]
fn core_status() -> Result<CoreStatus, String> {
    let info = unsafe { excodes_core_get_info() };
    if info.name.is_null() {
        return Err("ExCodes Core returned an invalid name".to_string());
    }

    let name = unsafe { CStr::from_ptr(info.name) }
        .to_string_lossy()
        .into_owned();

    let initialized = unsafe { excodes_core_is_initialized() } != 0;

    Ok(CoreStatus {
        name,
        version: format!(
            "{}.{}.{}",
            info.version_major, info.version_minor, info.version_patch
        ),
        initialized,
    })
}

#[tauri::command]
fn detect_runtimes() -> Vec<runtime::RuntimeInfo> {
    runtime::detect_runtimes()
}

fn main() {
    tauri::Builder::default()
        .setup(|_app| {
            let status = unsafe { excodes_core_initialize() };
            if status != 0 {
                return Err(std::io::Error::other(
                    format!("ExCodes Core initialization failed: {status}")
                ).into());
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![core_status, detect_runtimes])
        .run(tauri::generate_context!())
        .expect("failed to run ExCodes Desktop");
}
