#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use excodes_desktop_core::{process, runtime, workspace::Workspace};
use serde::Serialize;
use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int};
use tauri::Manager;

mod ai_diagnostics;
mod cloud_ai;
mod workspace;
mod terminal;

#[tauri::command]
async fn terminal_run(
    app: tauri::AppHandle,
    state: tauri::State<'_, Workspace>,
    root: String,
    line: String,
) -> Result<(i32, String), String> {
    use tauri_plugin_dialog::{DialogExt, MessageDialogButtons};
    use std::sync::atomic::{AtomicBool, Ordering};
    static RUNNING: AtomicBool = AtomicBool::new(false);
    struct Guard;
    impl Drop for Guard {
        fn drop(&mut self) { RUNNING.store(false, Ordering::Release); }
    }

    terminal::validate(&line)?;
    let directory = state.selected_directory()?;
    if directory.to_string_lossy() != root {
        return Err("Папка проекта изменилась".into());
    }
    if RUNNING.swap(true, Ordering::AcqRel) {
        return Err("Дождитесь завершения предыдущей команды".into());
    }
    let guard = Guard;
    tauri::async_runtime::spawn_blocking(move || {
        let _guard = guard;
        let prompt = format!(
            "Команда получит ваши права на компьютере и сможет изменять файлы вне проекта.\n\nПапка: {root}\n\nКоманда: {line}"
        );
        if !app.dialog().message(prompt).title("ExCodes — выполнить команду?")
            .buttons(MessageDialogButtons::OkCancel).blocking_show() {
            return Err("Запуск отменён".into());
        }
        if app.state::<Workspace>().selected_directory()? != directory {
            return Err("Папка проекта изменилась".into());
        }
        terminal::run(&directory, &line, std::time::Duration::from_secs(120))
    }).await.map_err(|e| e.to_string())?
}

#[repr(C)]
struct CoreInfo {
    version_major: u32,
    version_minor: u32,
    version_patch: u32,
    name: *const c_char,
}

#[repr(C)]
#[derive(Default)]
struct AiHardwareProfile {
    architecture: c_int,
    ram_total_mb: u64,
    ram_available_mb: u64,
    gpu_vram_available_mb: u64,
    disk_available_mb: u64,
    gpu_vram_known: u32,
}

#[repr(C)]
struct NativeLanguageInfo {
    id: c_int,
    name: *const c_char,
    language_id: *const c_char,
    primary_extension: *const c_char,
}

unsafe extern "C" {
    fn excodes_core_initialize() -> c_int;
    fn excodes_core_get_info() -> CoreInfo;
    fn excodes_ai_probe_hardware(
        storage_path: *const c_char,
        out_profile: *mut AiHardwareProfile,
    ) -> c_int;
    fn excodes_language_count() -> usize;
    fn excodes_language_at(index: usize) -> *const NativeLanguageInfo;
}

#[derive(Serialize)]
struct CoreStatus {
    name: String,
    version: String,
    initialized: bool,
}

#[derive(Serialize)]
struct HardwareInfo {
    architecture: String,
    ram_total_mb: u64,
    ram_available_mb: u64,
    gpu_vram_available_mb: u64,
    gpu_vram_known: bool,
    disk_available_mb: u64,
    storage_path: String,
}

#[derive(Serialize)]
struct LanguageInfo {
    id: i32,
    name: String,
    language_id: String,
    primary_extension: String,
}

fn native_string(value: *const c_char) -> Result<String, String> {
    if value.is_null() {
        return Err("Native Core returned a null string".to_string());
    }
    Ok(unsafe { CStr::from_ptr(value) }.to_string_lossy().into_owned())
}

#[tauri::command]
fn core_status() -> Result<CoreStatus, String> {
    let info = unsafe { excodes_core_get_info() };
    Ok(CoreStatus {
        name: native_string(info.name)?,
        version: format!(
            "{}.{}.{}",
            info.version_major, info.version_minor, info.version_patch
        ),
        initialized: true,
    })
}

#[tauri::command]
fn language_catalog() -> Result<Vec<LanguageInfo>, String> {
    let count = unsafe { excodes_language_count() };
    let mut languages = Vec::with_capacity(count);

    for index in 0..count {
        let pointer = unsafe { excodes_language_at(index) };
        if pointer.is_null() {
            return Err(format!("Language registry entry {index} is null"));
        }
        let item = unsafe { &*pointer };
        languages.push(LanguageInfo {
            id: item.id,
            name: native_string(item.name)?,
            language_id: native_string(item.language_id)?,
            primary_extension: native_string(item.primary_extension)?,
        });
    }

    Ok(languages)
}

#[tauri::command]
fn hardware_probe(app: tauri::AppHandle) -> Result<HardwareInfo, String> {
    let storage_dir = app
        .path()
        .app_data_dir()
        .map_err(|error| format!("Cannot resolve app data directory: {error}"))?;

    std::fs::create_dir_all(&storage_dir)
        .map_err(|error| format!("Cannot prepare app data directory: {error}"))?;

    let path = CString::new(storage_dir.to_string_lossy().as_bytes())
        .map_err(|_| "Storage path contains an invalid NUL byte".to_string())?;

    let mut profile = AiHardwareProfile::default();
    let status = unsafe { excodes_ai_probe_hardware(path.as_ptr(), &mut profile) };
    if status != 0 {
        return Err(format!("Hardware probe failed with Core status {status}"));
    }

    let architecture = match profile.architecture {
        1 => "x86_64",
        2 => "ARM64",
        _ => "unknown",
    };

    Ok(HardwareInfo {
        architecture: architecture.to_string(),
        ram_total_mb: profile.ram_total_mb,
        ram_available_mb: profile.ram_available_mb,
        gpu_vram_available_mb: profile.gpu_vram_available_mb,
        gpu_vram_known: profile.gpu_vram_known != 0,
        disk_available_mb: profile.disk_available_mb,
        storage_path: storage_dir.to_string_lossy().into_owned(),
    })
}

#[tauri::command]
async fn run_native(path: String, source: String) -> Result<process::RunResult, String> {
    tauri::async_runtime::spawn_blocking(move || process::run_source(path, source))
        .await
        .map_err(|error| format!("Process worker failed: {error}"))?
}

#[tauri::command]
fn ai_diagnostics() -> ai_diagnostics::AiDiagnostics {
    ai_diagnostics::collect()
}

#[tauri::command]
async fn runtime_catalog() -> Result<Vec<runtime::RuntimeInfo>, String> {
    tauri::async_runtime::spawn_blocking(runtime::catalog)
        .await
        .map_err(|error| format!("Runtime detection worker failed: {error}"))
}

#[tauri::command]
fn install_runtime(id: String) -> Result<String, String> {
    runtime::install(&id)
}

#[tauri::command]
fn sync_window_theme(window: tauri::WebviewWindow, dark: bool) -> Result<(), String> {
    let theme = if dark { tauri::Theme::Dark } else { tauri::Theme::Light };
    window.set_theme(Some(theme)).map_err(|error| error.to_string())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(Workspace::default())
        .setup(|_app| {
            let status = unsafe { excodes_core_initialize() };
            if status != 0 {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::Other,
                    format!("ExCodes Core initialization failed: {status}"),
                )
                .into());
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            core_status,
            terminal_run,
            sync_window_theme,
            hardware_probe,
            ai_diagnostics,
            cloud_ai::cloud_ai_ask,
            cloud_ai::ollama_web_search,
            language_catalog,
            run_native,
            runtime_catalog,
            install_runtime,
            workspace::workspace_pick_directory,
            workspace::workspace_open_directory,
            workspace::workspace_close,
            workspace::workspace_list_directory,
            workspace::workspace_read_file,
            workspace::workspace_write_file,
            workspace::workspace_create_entry,
            workspace::workspace_rename_entry,
            workspace::workspace_delete_entry
        ])
        .run(tauri::generate_context!())
        .expect("failed to run ExCodes Desktop");
}
