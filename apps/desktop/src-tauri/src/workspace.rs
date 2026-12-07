use serde::Serialize;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::Mutex;
use tauri::State;
use tauri_plugin_dialog::DialogExt;

/// Resolve an existing workspace entry without allowing absolute paths,
/// parent traversal, or symlinks to escape the selected workspace root.
pub fn resolve_existing(root: &Path, relative: &str) -> Result<PathBuf, String> {
    let relative_path = validate_relative(relative)?;
    let canonical_root = root
        .canonicalize()
        .map_err(|error| format!("Cannot resolve workspace root: {error}"))?;
    let candidate = canonical_root.join(relative_path);
    let canonical_candidate = candidate
        .canonicalize()
        .map_err(|error| format!("Workspace entry does not exist: {error}"))?;

    if !canonical_candidate.starts_with(&canonical_root) {
        return Err("Workspace path escapes the selected root".to_string());
    }

    Ok(canonical_candidate)
}

/// Resolve a new or writable entry. Its parent must already exist inside the
/// workspace; an existing symlink is canonicalized and checked as well.
pub fn resolve_for_write(root: &Path, relative: &str) -> Result<PathBuf, String> {
    let relative_path = validate_relative(relative)?;
    let file_name = relative_path
        .file_name()
        .ok_or_else(|| "Workspace path must include a file or directory name".to_string())?;
    let parent = relative_path.parent().unwrap_or_else(|| Path::new(""));
    let canonical_root = root
        .canonicalize()
        .map_err(|error| format!("Cannot resolve workspace root: {error}"))?;
    let canonical_parent = canonical_root
        .join(parent)
        .canonicalize()
        .map_err(|error| format!("Workspace parent does not exist: {error}"))?;

    if !canonical_parent.starts_with(&canonical_root) {
        return Err("Workspace path escapes the selected root".to_string());
    }

    let candidate = canonical_parent.join(file_name);
    match std::fs::symlink_metadata(&candidate) {
        Ok(_) => {
            let canonical_candidate = candidate
                .canonicalize()
                .map_err(|error| format!("Cannot resolve workspace entry: {error}"))?;
            if !canonical_candidate.starts_with(&canonical_root) {
                return Err("Workspace path escapes the selected root".to_string());
            }
            Ok(canonical_candidate)
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(candidate),
        Err(error) => Err(format!("Cannot inspect workspace entry: {error}")),
    }
}

fn validate_relative(relative: &str) -> Result<PathBuf, String> {
    if relative.trim().is_empty() {
        return Err("Workspace path cannot be empty".to_string());
    }
    if relative.contains('\\') || relative.contains('\0') {
        return Err("Workspace path contains an unsupported character".to_string());
    }

    let path = Path::new(relative);
    if path.is_absolute() {
        return Err("Absolute paths are not allowed inside a workspace".to_string());
    }

    let mut clean = PathBuf::new();
    for component in path.components() {
        match component {
            Component::Normal(part) => clean.push(part),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err("Workspace path traversal is not allowed".to_string());
            }
        }
    }

    if clean.as_os_str().is_empty() {
        return Err("Workspace path must identify an entry".to_string());
    }

    Ok(clean)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_root() -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock must be after epoch")
            .as_nanos();
        let path = std::env::temp_dir().join(format!("excodes-workspace-{nonce}"));
        fs::create_dir_all(&path).expect("temporary workspace should be created");
        path
    }

    #[test]
    fn rejects_parent_traversal() {
        let root = temp_root();
        assert!(resolve_for_write(&root, "../outside.txt").is_err());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn rejects_absolute_paths() {
        let root = temp_root();
        assert!(resolve_for_write(&root, "/tmp/outside.txt").is_err());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn resolves_existing_file_inside_root() {
        let root = temp_root();
        fs::write(root.join("hello.txt"), "hello").expect("file should be written");
        let resolved = resolve_existing(&root, "hello.txt").expect("file should resolve");
        assert_eq!(resolved, root.canonicalize().unwrap().join("hello.txt"));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn allows_new_file_in_existing_subdirectory() {
        let root = temp_root();
        fs::create_dir(root.join("src")).expect("directory should be created");
        let resolved = resolve_for_write(&root, "src/main.rs").expect("path should resolve");
        assert_eq!(resolved, root.canonicalize().unwrap().join("src/main.rs"));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn rejects_missing_parent_directory() {
        let root = temp_root();
        assert!(resolve_for_write(&root, "missing/file.txt").is_err());
        let _ = fs::remove_dir_all(root);
    }
}


#[derive(Default)]
pub struct WorkspaceState {
    root: Mutex<Option<PathBuf>>,
}

#[derive(Serialize)]
pub struct WorkspaceEntry {
    name: String,
    path: String,
    kind: String,
    size: u64,
}

fn workspace_root(state: &WorkspaceState) -> Result<PathBuf, String> {
    state.root.lock().map_err(|_| "Workspace lock is unavailable".to_string())?
        .clone().ok_or_else(|| "Сначала открой папку проекта".to_string())
}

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
pub fn workspace_open_directory(path: String, state: State<'_, WorkspaceState>) -> Result<String, String> {
    let canonical = PathBuf::from(path).canonicalize()
        .map_err(|error| format!("Не удалось открыть папку: {error}"))?;
    if !canonical.is_dir() {
        return Err("Выбранный путь не является папкой".to_string());
    }
    let display = canonical.to_string_lossy().into_owned();
    *state.root.lock().map_err(|_| "Workspace lock is unavailable".to_string())? = Some(canonical);
    Ok(display)
}

#[tauri::command]
pub fn workspace_close(state: State<'_, WorkspaceState>) -> Result<(), String> {
    *state.root.lock().map_err(|_| "Workspace lock is unavailable".to_string())? = None;
    Ok(())
}

#[tauri::command]
pub fn workspace_list_directory(path: Option<String>, state: State<'_, WorkspaceState>) -> Result<Vec<WorkspaceEntry>, String> {
    let root = workspace_root(&state)?;
    let dir = match path.as_deref() {
        Some("") | None => root.clone(),
        Some(relative) => resolve_existing(&root, relative)?,
    };
    if !dir.is_dir() { return Err("Указанный путь не является папкой".to_string()); }
    let mut entries = Vec::new();
    for item in fs::read_dir(&dir).map_err(|error| format!("Не удалось прочитать папку: {error}"))? {
        let item = item.map_err(|error| format!("Ошибка чтения элемента: {error}"))?;
        let file_type = item.file_type().map_err(|error| format!("Не удалось определить тип: {error}"))?;
        if file_type.is_symlink() { continue; }
        let metadata = item.metadata().map_err(|error| format!("Не удалось прочитать свойства: {error}"))?;
        let full = item.path();
        let relative = full.strip_prefix(&root).map_err(|_| "Путь вышел за пределы workspace".to_string())?;
        entries.push(WorkspaceEntry {
            name: item.file_name().to_string_lossy().into_owned(),
            path: relative.to_string_lossy().replace('\\', "/"),
            kind: if file_type.is_dir() { "dir" } else if file_type.is_file() { "file" } else { "other" }.to_string(),
            size: if file_type.is_file() { metadata.len() } else { 0 },
        });
    }
    entries.sort_by(|a,b| (a.kind != "dir").cmp(&(b.kind != "dir")).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())));
    Ok(entries)
}

#[tauri::command]
pub fn workspace_read_file(path: String, state: State<'_, WorkspaceState>) -> Result<String, String> {
    let root = workspace_root(&state)?;
    let target = resolve_existing(&root, &path)?;
    if !target.is_file() { return Err("Указанный путь не является файлом".to_string()); }
    let metadata = fs::metadata(&target).map_err(|error| error.to_string())?;
    if metadata.len() > 5 * 1024 * 1024 { return Err("Файл больше 5 МБ: открытие заблокировано".to_string()); }
    fs::read_to_string(target).map_err(|error| format!("Не удалось прочитать UTF-8 файл: {error}"))
}

#[tauri::command]
pub fn workspace_write_file(path: String, content: String, state: State<'_, WorkspaceState>) -> Result<(), String> {
    if content.len() > 5 * 1024 * 1024 { return Err("Файл больше 5 МБ: сохранение заблокировано".to_string()); }
    let root = workspace_root(&state)?;
    let target = resolve_for_write(&root, &path)?;
    if target.exists() && !target.is_file() { return Err("Нельзя записать данные в папку".to_string()); }
    fs::write(target, content).map_err(|error| format!("Не удалось сохранить файл: {error}"))
}

#[tauri::command]
pub fn workspace_create_entry(path: String, kind: String, state: State<'_, WorkspaceState>) -> Result<(), String> {
    let root = workspace_root(&state)?;
    let target = resolve_for_write(&root, &path)?;
    if target.exists() { return Err("Файл или папка уже существует".to_string()); }
    match kind.as_str() {
        "file" => fs::write(target, "").map_err(|error| error.to_string()),
        "dir" => fs::create_dir(target).map_err(|error| error.to_string()),
        _ => Err("Неизвестный тип элемента".to_string()),
    }
}

#[tauri::command]
pub fn workspace_rename_entry(from: String, to: String, state: State<'_, WorkspaceState>) -> Result<(), String> {
    let root = workspace_root(&state)?;
    let source = resolve_existing(&root, &from)?;
    let target = resolve_for_write(&root, &to)?;
    if target.exists() { return Err("Целевой файл или папка уже существует".to_string()); }
    fs::rename(source, target).map_err(|error| format!("Не удалось переименовать: {error}"))
}

#[tauri::command]
pub fn workspace_delete_entry(path: String, state: State<'_, WorkspaceState>) -> Result<(), String> {
    let root = workspace_root(&state)?;
    if path.trim().is_empty() { return Err("Нельзя удалить корень workspace".to_string()); }
    let target = resolve_existing(&root, &path)?;
    if target == root { return Err("Нельзя удалить корень workspace".to_string()); }
    if target.is_dir() { fs::remove_dir_all(target) } else { fs::remove_file(target) }
        .map_err(|error| format!("Не удалось удалить: {error}"))
}
