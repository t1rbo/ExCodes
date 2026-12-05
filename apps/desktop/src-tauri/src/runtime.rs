use serde::Serialize;
use std::env;
use std::path::{Path, PathBuf};

#[derive(Debug, Serialize)]
pub struct RuntimeInfo {
    id: &'static str,
    name: &'static str,
    installed: bool,
    executable: Option<String>,
}

const RUNTIMES: &[(&str, &str, &[&str])] = &[
    ("python", "Python", &["python3", "python"]),
    ("javascript", "JavaScript / Node.js", &["node"]),
    ("cpp", "C++", &["g++", "clang++", "cl"]),
    ("c", "C", &["gcc", "clang", "cl"]),
    ("csharp", "C# / .NET", &["dotnet"]),
    ("java", "Java", &["javac"]),
    ("go", "Go", &["go"]),
    ("rust", "Rust", &["rustc"]),
    ("r", "R", &["Rscript", "R"]),
    ("sql", "SQL / SQLite", &["sqlite3"]),
    ("visualbasic", "Visual Basic / .NET", &["dotnet"]),
];

fn executable_candidates(name: &str) -> Vec<String> {
    #[cfg(windows)]
    {
        let path_ext = env::var_os("PATHEXT")
            .unwrap_or_else(|| ".COM;.EXE;.BAT;.CMD".into());
        let extensions: Vec<String> = path_ext
            .to_string_lossy()
            .split(';')
            .filter(|ext| !ext.is_empty())
            .map(|ext| ext.to_string())
            .collect();

        if Path::new(name).extension().is_some() {
            vec![name.to_string()]
        } else {
            extensions
                .into_iter()
                .map(|ext| format!("{name}{ext}"))
                .collect()
        }
    }

    #[cfg(not(windows))]
    {
        vec![name.to_string()]
    }
}

fn find_on_path(names: &[&str]) -> Option<PathBuf> {
    let paths = env::var_os("PATH")?;

    for directory in env::split_paths(&paths) {
        for name in names {
            for candidate in executable_candidates(name) {
                let path = directory.join(candidate);
                if path.is_file() {
                    return Some(path);
                }
            }
        }
    }

    None
}

pub fn detect_runtimes() -> Vec<RuntimeInfo> {
    RUNTIMES
        .iter()
        .map(|(id, name, candidates)| {
            let executable = find_on_path(candidates);
            RuntimeInfo {
                id,
                name,
                installed: executable.is_some(),
                executable: executable.map(|path| path.to_string_lossy().into_owned()),
            }
        })
        .collect()
}
