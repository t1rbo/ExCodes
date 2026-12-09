use excodes_desktop_core::workspace::{Workspace, WorkspaceEntry};
use tauri::State;
use tauri_plugin_dialog::DialogExt;

#[tauri::command]
pub async fn workspace_pick_directory(app: tauri::AppHandle) -> Result<Option<String>, String> {
    let selected = tauri::async_runtime::spawn_blocking(move || {
        app.dialog().file().set_title("Открыть папку проекта ExCodes").blocking_pick_folder()
    })
    .await
    .map_err(|error| format!("Не удалось открыть диалог выбора папки: {error}"))?;
    selected
        .map(|path| {
            path.into_path()
                .map(|path| path.to_string_lossy().into_owned())
                .map_err(|error| format!("Не удалось получить путь выбранной папки: {error}"))
        })
        .transpose()
}

#[tauri::command]
pub fn workspace_open_directory(path: String, state: State<'_, Workspace>) -> Result<String, String> {
    state.open(&path)
}

#[tauri::command]
pub fn workspace_close(state: State<'_, Workspace>) -> Result<(), String> {
    state.close()
}

#[tauri::command]
pub fn workspace_list_directory(path: Option<String>, state: State<'_, Workspace>) -> Result<Vec<WorkspaceEntry>, String> {
    state.list(path.as_deref())
}

#[tauri::command]
pub fn workspace_read_file(path: String, state: State<'_, Workspace>) -> Result<String, String> {
    state.read(&path)
}

#[tauri::command]
pub fn workspace_write_file(path: String, content: String, state: State<'_, Workspace>) -> Result<(), String> {
    state.write(&path, &content)
}

#[tauri::command]
pub fn workspace_create_entry(path: String, kind: String, state: State<'_, Workspace>) -> Result<(), String> {
    state.create(&path, &kind)
}

#[tauri::command]
pub fn workspace_rename_entry(from: String, to: String, state: State<'_, Workspace>) -> Result<(), String> {
    state.rename(&from, &to)
}

#[tauri::command]
pub fn workspace_delete_entry(path: String, state: State<'_, Workspace>) -> Result<(), String> {
    state.delete(&path)
}
