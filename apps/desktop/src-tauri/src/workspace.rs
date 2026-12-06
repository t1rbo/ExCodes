use std::path::{Component, Path, PathBuf};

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
