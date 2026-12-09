use serde::Serialize;
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
    process::{Child, Command, ExitStatus, Stdio},
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};

const MAX_SOURCE_BYTES: usize = 1_048_576;
const MAX_OUTPUT_BYTES: usize = 131_072;
const RUN_TIMEOUT: Duration = Duration::from_secs(12);
const COMPILE_TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Serialize, Debug)]
pub struct RunResult {
    pub exit_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    pub duration_ms: u128,
    pub timed_out: bool,
    pub output_truncated: bool,
    pub stage: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_path: Option<String>,
}

struct Captured {
    bytes: Vec<u8>,
    truncated: bool,
}

fn drain_pipe<R: Read + Send + 'static>(mut pipe: R, target: Arc<Mutex<Captured>>) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        let mut chunk = [0_u8; 8192];
        loop {
            match pipe.read(&mut chunk) {
                Ok(0) | Err(_) => break,
                Ok(count) => {
                    if let Ok(mut captured) = target.lock() {
                        let remaining = MAX_OUTPUT_BYTES.saturating_sub(captured.bytes.len());
                        let keep = remaining.min(count);
                        captured.bytes.extend_from_slice(&chunk[..keep]);
                        if keep < count {
                            captured.truncated = true;
                        }
                    } else {
                        break;
                    }
                }
            }
        }
    })
}

fn collect_output(child: &mut Child, timeout: Duration) -> Result<(ExitStatus, String, String, bool, bool), String> {
    let stdout = Arc::new(Mutex::new(Captured { bytes: Vec::new(), truncated: false }));
    let stderr = Arc::new(Mutex::new(Captured { bytes: Vec::new(), truncated: false }));

    let stdout_thread = child.stdout.take().map(|pipe| drain_pipe(pipe, Arc::clone(&stdout)));
    let stderr_thread = child.stderr.take().map(|pipe| drain_pipe(pipe, Arc::clone(&stderr)));

    let started = Instant::now();
    let mut timed_out = false;
    let status = loop {
        match child.try_wait().map_err(|e| format!("Cannot wait for process: {e}"))? {
            Some(status) => break status,
            None if started.elapsed() >= timeout => {
                timed_out = true;
                #[cfg(windows)]
                {
                    let pid = child.id().to_string();
                    let _ = Command::new("taskkill")
                        .args(["/PID", pid.as_str(), "/T", "/F"])
                        .stdout(Stdio::null())
                        .stderr(Stdio::null())
                        .status();
                }
                let _ = child.kill();
                break child.wait().map_err(|e| format!("Cannot stop timed-out process: {e}"))?;
            }
            None => thread::sleep(Duration::from_millis(20)),
        }
    };

    // Join readers so all buffered output is captured before returning.
    if let Some(handle) = stdout_thread { let _ = handle.join(); }
    if let Some(handle) = stderr_thread { let _ = handle.join(); }
    let out = stdout.lock().map_err(|_| "stdout capture lock failed".to_string())?;
    let err = stderr.lock().map_err(|_| "stderr capture lock failed".to_string())?;
    Ok((
        status,
        String::from_utf8_lossy(&out.bytes).into_owned(),
        String::from_utf8_lossy(&err.bytes).into_owned(),
        timed_out,
        out.truncated || err.truncated,
    ))
}

fn start(program: &str, args: &[String], cwd: &Path) -> Result<Child, String> {
    Command::new(program)
        .args(args)
        .current_dir(cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Не удалось запустить {program}: {e}"))
}

pub(crate) fn run_command(program: &str, args: &[String], cwd: &Path, timeout: Duration) -> Result<(i32, String, String, bool, bool), String> {
    let mut child = start(program, args, cwd)?;
    let (status, stdout, stderr, timed_out, truncated) = collect_output(&mut child, timeout)?;
    Ok((status.code().unwrap_or(-1), stdout, stderr, timed_out, truncated))
}

fn compile(source: &Path, output: &Path, cwd: &Path, cpp: bool) -> Result<(i32, String, String, bool, bool), String> {
    let source_arg = source.to_string_lossy().into_owned();
    let output_arg = output.to_string_lossy().into_owned();
    let candidates: &[&str] = if cfg!(windows) {
        if cpp { &["clang++", "g++", "cl"] } else { &["clang", "gcc", "cl"] }
    } else if cpp {
        &["clang++", "g++"]
    } else {
        &["clang", "gcc"]
    };

    let mut last_error = String::new();
    for compiler in candidates {
        let args = if *compiler == "cl" {
            let mut a = vec!["/nologo".to_string()];
            if cpp { a.push("/std:c++20".to_string()); }
            a.push(source_arg.clone());
            a.push(format!("/Fe:{output_arg}"));
            a
        } else {
            let standard = if cpp { "-std=c++20" } else { "-std=c11" };
            vec![standard.into(), "-O0".into(), source_arg.clone(), "-o".into(), output_arg.clone()]
        };

        match run_command(compiler, &args, cwd, COMPILE_TIMEOUT) {
            Ok(result) => return Ok(result),
            Err(error) => {
                last_error = error;
                if !last_error.contains("не удалось запустить") && !last_error.contains("Не удалось запустить") {
                    return Err(last_error);
                }
            }
        }
    }
    Err(if last_error.is_empty() {
        "Компилятор не найден. Установите MSVC Build Tools, LLVM/Clang или MinGW-w64 и добавьте его в PATH.".into()
    } else {
        format!("{last_error}. Установите MSVC Build Tools, LLVM/Clang или MinGW-w64 и добавьте его в PATH.")
    })
}

fn result(stage: &str, code: Option<i32>, stdout: String, stderr: String, elapsed: Instant, timed_out: bool, truncated: bool) -> RunResult {
    RunResult {
        exit_code: code,
        stdout,
        stderr,
        duration_ms: elapsed.elapsed().as_millis(),
        timed_out,
        output_truncated: truncated,
        stage: stage.into(),
        source_path: None,
    }
}

pub fn run_source(path: String, source: String) -> Result<RunResult, String> {
    if source.len() > MAX_SOURCE_BYTES {
        return Err("Файл слишком большой для альфа-запуска (лимит 1 МБ).".into());
    }

    let extension = Path::new(&path)
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    if !matches!(extension.as_str(), "py" | "c" | "cpp" | "cc" | "cxx" | "js" | "mjs" | "ts" | "go" | "rs" | "java" | "cs") {
        return Err("Для этого расширения пока нет runtime-адаптера ExCodes.".into());
    }

    let started = Instant::now();
    let root = std::env::temp_dir().join("ExCodes").join("alpha-runs");
    fs::create_dir_all(&root).map_err(|e| format!("Не удалось создать временную папку: {e}"))?;
    let run_dir: PathBuf = root.join(format!("run-{}-{}", std::process::id(), unique_suffix()));
    fs::create_dir(&run_dir).map_err(|e| format!("Не удалось подготовить папку запуска: {e}"))?;

    let file_name = if extension == "java" { "Main.java".to_string() } else if extension == "cs" { "Program.cs".to_string() } else { format!("main.{extension}") };
    let source_file = run_dir.join(&file_name);
    let output_file = run_dir.join(if cfg!(windows) { "program.exe" } else { "program" });

    let outcome = (|| {
        fs::write(&source_file, source.as_bytes()).map_err(|e| format!("Не удалось сохранить временный исходный файл: {e}"))?;

        if extension == "py" {
            let runtime = crate::runtime::python_runtime().ok_or_else(|| {
                "Python 3 не найден. Откройте «Языки», установите Python и перезапустите ExCodes.".to_string()
            })?;
            let mut args: Vec<String> = runtime.prefix.iter().map(|arg| (*arg).into()).collect();
            args.extend(["-X".into(), "utf8".into(), "-u".into(), file_name.clone()]);
            let (code, stdout, stderr, timed_out, truncated) =
                run_command(runtime.program, &args, &run_dir, RUN_TIMEOUT)?;
            let mut report = result("run", Some(code), stdout, stderr, started, timed_out, truncated);
            let traceback_path = source_file.canonicalize().unwrap_or_else(|_| source_file.clone());
            report.source_path = traceback_path.into_os_string().into_string().ok();
            return Ok(report);
        }

        if matches!(extension.as_str(), "js" | "mjs") {
            let (code, stdout, stderr, timed_out, truncated) =
                run_command("node", &[file_name.clone()], &run_dir, RUN_TIMEOUT)?;
            return Ok(result("run", Some(code), stdout, stderr, started, timed_out, truncated));
        }

        if extension == "ts" {
            let build_dir = run_dir.join("build");
            fs::create_dir_all(&build_dir).map_err(|e| format!("Не удалось создать каталог TypeScript: {e}"))?;
            let (cc, co, ce, ct, ctr) = run_command("tsc", &[
                "--target".into(), "ES2020".into(), "--module".into(), "commonjs".into(),
                "--outDir".into(), build_dir.to_string_lossy().into_owned(), file_name.clone()
            ], &run_dir, COMPILE_TIMEOUT)?;
            if ct || cc != 0 { return Ok(result("compile", Some(cc), co, ce, started, ct, ctr)); }
            let (code, stdout, stderr, timed_out, truncated) = run_command("node", &[build_dir.join("main.js").to_string_lossy().into_owned()], &run_dir, RUN_TIMEOUT)?;
            return Ok(result("run", Some(code), format!("{co}{stdout}"), format!("{ce}{stderr}"), started, timed_out, ctr || truncated));
        }

        if extension == "go" {
            let (code, stdout, stderr, timed_out, truncated) =
                run_command("go", &["run".into(), file_name.clone()], &run_dir, COMPILE_TIMEOUT)?;
            return Ok(result("run", Some(code), stdout, stderr, started, timed_out, truncated));
        }

        if extension == "rs" {
            let (cc, co, ce, ct, ctr) = run_command("rustc", &[
                file_name.clone(), "-o".into(), output_file.to_string_lossy().into_owned()
            ], &run_dir, COMPILE_TIMEOUT)?;
            if ct || cc != 0 { return Ok(result("compile", Some(cc), co, ce, started, ct, ctr)); }
            let (code, stdout, stderr, timed_out, truncated) = run_command(output_file.to_string_lossy().as_ref(), &[], &run_dir, RUN_TIMEOUT)?;
            return Ok(result("run", Some(code), format!("{co}{stdout}"), format!("{ce}{stderr}"), started, timed_out, ctr || truncated));
        }

        if extension == "java" {
            let (cc, co, ce, ct, ctr) = run_command("javac", &[file_name.clone()], &run_dir, COMPILE_TIMEOUT)?;
            if ct || cc != 0 { return Ok(result("compile", Some(cc), co, ce, started, ct, ctr)); }
            let (code, stdout, stderr, timed_out, truncated) = run_command("java", &["-cp".into(), run_dir.to_string_lossy().into_owned(), "Main".into()], &run_dir, RUN_TIMEOUT)?;
            return Ok(result("run", Some(code), format!("{co}{stdout}"), format!("{ce}{stderr}"), started, timed_out, ctr || truncated));
        }

        if extension == "cs" {
            let project = run_dir.join("project");
            let (nc, no, ne, nt, ntr) = run_command("dotnet", &[
                "new".into(), "console".into(), "--output".into(), project.to_string_lossy().into_owned(), "--force".into()
            ], &run_dir, COMPILE_TIMEOUT)?;
            if nt || nc != 0 { return Ok(result("prepare", Some(nc), no, ne, started, nt, ntr)); }
            fs::write(project.join("Program.cs"), source.as_bytes()).map_err(|e| format!("Не удалось записать C# файл: {e}"))?;
            let (code, stdout, stderr, timed_out, truncated) = run_command("dotnet", &[
                "run".into(), "--project".into(), project.to_string_lossy().into_owned(), "--no-launch-profile".into()
            ], &run_dir, COMPILE_TIMEOUT)?;
            return Ok(result("run", Some(code), format!("{no}{stdout}"), format!("{ne}{stderr}"), started, timed_out, ntr || truncated));
        }

        let cpp = matches!(extension.as_str(), "cpp" | "cc" | "cxx");
        let (compile_code, compile_out, compile_err, compile_timeout, compile_truncated) =
            compile(&source_file, &output_file, &run_dir, cpp)?;
        if compile_timeout || compile_code != 0 {
            return Ok(result("compile", Some(compile_code), compile_out, compile_err, started, compile_timeout, compile_truncated));
        }

        let executable = output_file;
        let (code, stdout, stderr, timed_out, truncated) =
            run_command(executable.to_string_lossy().as_ref(), &[], &run_dir, RUN_TIMEOUT)?;
        Ok(result("run", Some(code), format!("{compile_out}{stdout}"), format!("{compile_err}{stderr}"), started, timed_out, compile_truncated || truncated))
    })();

    let _ = fs::remove_dir_all(&run_dir);
    outcome
}

fn unique_suffix() -> u128 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(1);
    ((std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos()) << 16)
        ^ NEXT.fetch_add(1, Ordering::Relaxed) as u128
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn python_output_is_capped_without_deadlocking() {
        let result = run_source("output.py".into(), "print('X' * 200000)".into()).unwrap();
        assert_eq!(result.exit_code, Some(0));
        assert!(result.stdout.len() <= MAX_OUTPUT_BYTES);
        assert!(result.output_truncated);
    }

    #[test]
    fn python_stderr_is_captured_separately() {
        let result = run_source(
            "stderr.py".into(),
            "import sys; print('EXCODES_STDERR_CHECK', file=sys.stderr)".into(),
        ).unwrap();
        assert_eq!(result.exit_code, Some(0));
        assert!(result.stderr.contains("EXCODES_STDERR_CHECK"));
        assert!(!result.stdout.contains("EXCODES_STDERR_CHECK"));
    }

    #[test]
    fn timed_out_child_is_terminated_and_reported() {
        let runtime = crate::runtime::python_runtime().expect("Python 3 is required for process tests");
        let mut args: Vec<String> = runtime.prefix.iter().map(|arg| (*arg).into()).collect();
        args.extend(["-c".into(), "import time; time.sleep(3)".into()]);
        let cwd = std::env::temp_dir();
        let (_, _, _, timed_out, _) =
            run_command(runtime.program, &args, &cwd, Duration::from_millis(150)).unwrap();
        assert!(timed_out);
    }

    #[test]
    fn concurrent_python_runs_keep_their_output_isolated() {
        let workers: Vec<_> = (0..6)
            .map(|index| {
                thread::spawn(move || {
                    let marker = format!("EXCODES_PARALLEL_{index}");
                    let source = format!("print('{marker}')");
                    let result = run_source("parallel.py".into(), source).unwrap();
                    assert_eq!(result.exit_code, Some(0));
                    assert!(result.stdout.contains(&marker));
                })
            })
            .collect();

        for worker in workers {
            worker.join().expect("parallel runner thread panicked");
        }
    }

    #[test]
    fn python_preserves_unicode_output_and_reports_script_errors() {
        let output = run_source("unicode.py".into(), "print('Привет, Эврика!')".into()).unwrap();
        assert_eq!(output.exit_code, Some(0));
        assert!(output.stdout.contains("Привет, Эврика!"));
        let error = run_source("broken.py".into(), "raise ValueError('EXCODES_FAILURE')".into()).unwrap();
        assert_ne!(error.exit_code, Some(0));
        assert!(error.stderr.contains("ValueError: EXCODES_FAILURE"));
        let source_path = error.source_path.expect("expected a Python source path");
        assert_eq!(Path::new(&source_path).file_name().and_then(|name| name.to_str()), Some("main.py"));
        assert!(error.stderr.contains("main.py\", line 1"));
    }

    #[test]
    fn rejects_unsupported_language_extensions() {
        let error = run_source("example.rb".into(), "puts 'hello'".into()).unwrap_err();
        assert!(error.contains("runtime-адаптера"));
    }

    #[test]
    fn rejects_oversized_source_before_creating_a_process() {
        let source = "x".repeat(MAX_SOURCE_BYTES + 1);
        let error = run_source("example.py".into(), source).unwrap_err();
        assert!(error.contains("лимит 1 МБ"));
    }

    #[test]
    fn python_runs_in_a_separate_process() {
        let result = run_source("hello.py".into(), "print('EXCODES_ALPHA_OK')".into()).unwrap();
        assert_eq!(result.exit_code, Some(0));
        assert!(result.stdout.contains("EXCODES_ALPHA_OK"));
        assert!(!result.timed_out);
    }
}
