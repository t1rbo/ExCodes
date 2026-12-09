use serde::Serialize;
use std::process::Command;

#[derive(Serialize)]
pub struct RuntimeInfo {
    id: String,
    name: String,
    installed: bool,
    version: Option<String>,
    executable: Option<String>,
}

pub(crate) struct PythonRuntime {
    pub program: &'static str,
    pub prefix: &'static [&'static str],
    pub version: String,
}

fn find_python_with(
    mut check: impl FnMut(&str, &[&str]) -> Option<String>,
) -> Option<PythonRuntime> {
    let candidates: &[(&'static str, &'static [&'static str])] = if cfg!(windows) {
        &[("py", &["-3"]), ("python", &[]), ("python3", &[])]
    } else {
        &[("python3", &[]), ("python", &[])]
    };
    for &(program, prefix) in candidates {
        let mut args = prefix.to_vec();
        args.extend(["-I", "-S", "-c", "import sys; print('Python ' + sys.version.split()[0])"]);
        if let Some(version) = check(program, &args) {
            // Require Python 3 from a successful interpreter invocation. A launcher
            // or Windows Store alias merely starting does not prove availability.
            if version.trim().starts_with("Python 3.") {
                return Some(PythonRuntime {
                    program,
                    prefix,
                    version: version.trim().to_string(),
                });
            }
        }
    }
    None
}

pub(crate) fn python_runtime() -> Option<PythonRuntime> {
    find_python_with(|program, args| {
        let args: Vec<String> = args.iter().map(|arg| (*arg).to_string()).collect();
        let (code, stdout, _, timed_out, _) = crate::process::run_command(
            program,
            &args,
            &std::env::temp_dir(),
            std::time::Duration::from_secs(2),
        ).ok()?;
        if code == 0 && !timed_out { Some(stdout) } else { None }
    })
}

fn candidates(id: &str) -> &'static [&'static str] {
    match id {
        "python" => &["python3", "python", "py"],
        "c" => &["clang", "gcc", "cc", "cl"],
        "cpp" => &["clang++", "g++", "c++", "cl"],
        "javascript" => &["node"],
        "typescript" => &["tsc"],
        "java" => &["java"],
        "csharp" => &["dotnet"],
        "go" => &["go"],
        "rust" => &["rustc"],
        _ => &[],
    }
}

fn probe(id: &str) -> RuntimeInfo {
    let name = match id {
        "python" => "Python", "c" => "C toolchain", "cpp" => "C++ toolchain",
        "javascript" => "Node.js", "typescript" => "TypeScript",
        "java" => "Java JDK", "csharp" => ".NET SDK", "go" => "Go",
        "rust" => "Rust", _ => "Unknown",
    };
    if id == "python" {
        return match python_runtime() {
            Some(python) => RuntimeInfo {
                id: id.into(), name: name.into(), installed: true,
                version: Some(python.version), executable: Some(python.program.into()),
            },
            None => RuntimeInfo {
                id: id.into(), name: name.into(), installed: false,
                version: None, executable: None,
            },
        };
    }
    for executable in candidates(id) {
        let output = Command::new(executable).arg("--version").output();
        if let Ok(result) = output {
            if result.status.success() {
                let text = String::from_utf8_lossy(
                    if result.stdout.is_empty() { &result.stderr } else { &result.stdout }
                ).trim().to_string();
                return RuntimeInfo {
                    id: id.into(), name: name.into(), installed: true,
                    version: Some(text.lines().next().unwrap_or("installed").to_string()),
                    executable: Some((*executable).into()),
                };
            }
        }
    }
    RuntimeInfo { id: id.into(), name: name.into(), installed: false, version: None, executable: None }
}

pub fn catalog() -> Vec<RuntimeInfo> {
    ["python", "c", "cpp", "javascript", "typescript", "java", "csharp", "go", "rust"]
        .iter().map(|id| probe(id)).collect()
}

fn package_for(id: &str) -> Result<(&'static str, Vec<&'static str>), String> {
    #[cfg(target_os = "windows")]
    {
        let package = match id {
            "python" => "Python.Python.3.12",
            "c" | "cpp" => "LLVM.LLVM",
            "javascript" | "typescript" => "OpenJS.NodeJS.LTS",
            "java" => "EclipseAdoptium.Temurin.21.JDK",
            "csharp" => "Microsoft.DotNet.SDK.8",
            "go" => "GoLang.Go",
            "rust" => "Rustlang.Rustup",
            _ => return Err("Неизвестный пакет".into()),
        };
        return Ok(("winget", vec!["install", "--id", package, "--exact", "--accept-package-agreements", "--accept-source-agreements"]));
    }
    #[cfg(target_os = "macos")]
    {
        let package = match id {
            "python" => "python@3.12", "c" | "cpp" => "llvm",
            "javascript" | "typescript" => "node", "java" => "openjdk@21",
            "csharp" => "dotnet-sdk", "go" => "go", "rust" => "rustup-init",
            _ => return Err("Неизвестный пакет".into()),
        };
        return Ok(("brew", vec!["install", package]));
    }
    #[cfg(target_os = "linux")]
    {
        if id == "javascript" || id == "typescript" {
            return Ok(("apt-get", vec!["install", "-y", "nodejs", "npm"]));
        }
        let package = match id {
            "python" => "python3", "c" | "cpp" => "build-essential",
            "java" => "default-jdk", "csharp" => "dotnet-sdk-8.0",
            "go" => "golang-go", "rust" => "rustc",
            _ => return Err("Неизвестный пакет".into()),
        };
        return Ok(("apt-get", vec!["install", "-y", package]));
    }
    #[allow(unreachable_code)]
    Err("Для этой ОС пока нет автоматического сценария установки.".into())
}

pub fn install(id: &str) -> Result<String, String> {
    if !matches!(id, "python" | "c" | "cpp" | "javascript" | "typescript" | "java" | "csharp" | "go" | "rust") {
        return Err("Неизвестный идентификатор языка.".into());
    }
    if probe(id).installed {
        return Ok("Инструмент уже установлен.".into());
    }

    #[cfg(target_os = "linux")]
    let (program, args) = {
        let (manager, mut args) = package_for(id)?;
        if manager == "apt-get" {
            let mut full = vec!["apt-get".to_string()];
            full.extend(args.drain(..).map(str::to_string));
            ("pkexec".to_string(), full)
        } else { (manager.to_string(), args.iter().map(|x| x.to_string()).collect()) }
    };

    #[cfg(not(target_os = "linux"))]
    let (program, args) = {
        let (manager, args) = package_for(id)?;
        (manager.to_string(), args.iter().map(|x| x.to_string()).collect::<Vec<_>>())
    };

    let output = Command::new(&program).args(&args).output()
        .map_err(|e| format!("Не удалось запустить менеджер пакетов {program}: {e}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("Установка завершилась с кодом {:?}: {}", output.status.code(), stderr.lines().last().unwrap_or("ошибка менеджера пакетов")));
    }

    if id == "typescript" {
        #[cfg(target_os = "windows")]
        let ts = Command::new("npm").args(["install", "--global", "typescript"]).output();
        #[cfg(not(target_os = "windows"))]
        let ts = Command::new("npm").args(["install", "--global", "typescript"]).output();
        if let Ok(result) = ts {
            if !result.status.success() {
                return Err("Node.js установлен, но установка TypeScript через npm завершилась ошибкой.".into());
            }
        }
    }

    Ok(String::from_utf8_lossy(&output.stdout).lines().last().unwrap_or("Установка завершена.").to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn python_probe_skips_failed_aliases_and_python_two() {
        let mut attempts = 0;
        let found = find_python_with(|_, args| {
            assert!(args.contains(&"-c"));
            attempts += 1;
            if attempts == 1 { Some("Python 2.7.18".into()) }
            else { Some("Python 3.12.0\n".into()) }
        }).expect("must try another interpreter");
        assert_eq!(attempts, 2);
        assert_eq!(found.version, "Python 3.12.0");
    }

    #[test]
    fn python_probe_requires_successful_interpreter_output() {
        assert!(find_python_with(|_, _| None).is_none());
        assert!(find_python_with(|_, _| Some("Python was not found".into())).is_none());
    }

    #[test]
    fn runtime_catalog_has_stable_supported_ids() {
        let catalog = catalog();
        let ids: Vec<&str> = catalog.iter().map(|runtime| runtime.id.as_str()).collect();
        assert_eq!(
            ids,
            vec!["python", "c", "cpp", "javascript", "typescript", "java", "csharp", "go", "rust"]
        );
    }

    #[test]
    fn unknown_runtime_is_rejected_before_package_manager_execution() {
        let error = install("not-a-runtime").unwrap_err();
        assert!(error.contains("Неизвестный идентификатор"));
    }

    #[test]
    fn package_mapping_rejects_unknown_runtime() {
        assert!(package_for("not-a-runtime").is_err());
    }

    #[test]
    fn runtime_candidates_are_never_empty_for_supported_ids() {
        for id in ["python", "c", "cpp", "javascript", "typescript", "java", "csharp", "go", "rust"] {
            assert!(!candidates(id).is_empty(), "missing executable candidates for {id}");
        }
    }
}
