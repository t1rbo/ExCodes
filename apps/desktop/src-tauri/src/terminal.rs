use std::{
    io::Read,
    path::Path,
    process::{Command, Stdio},
    sync::{mpsc, Arc, Mutex},
    thread,
    time::{Duration, Instant},
};

const LIMIT: usize = 64 * 1024;

pub fn validate(line: &str) -> Result<(), String> {
    if line.trim().is_empty()
        || line.len() > 1024
        || line.chars().any(|c| {
            c.is_control() || matches!(c, '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
        })
    {
        return Err("Введите одну команду длиной до 1024 байт".into());
    }
    Ok(())
}

#[cfg(windows)]
fn shell(line: &str) -> Command {
    use std::os::windows::process::CommandExt;
    let windows = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
    let mut cmd = Command::new(Path::new(&windows).join("System32").join("cmd.exe"));
    cmd.creation_flags(0x08000000)
        .args(["/D", "/S", "/C"])
        .raw_arg(format!("\"chcp 65001 >nul & {line}\""));
    cmd
}

#[cfg(not(windows))]
fn shell(line: &str) -> Command {
    let mut cmd = Command::new("/bin/sh");
    cmd.args(["-c", line]);
    cmd
}

pub fn run(root: &Path, line: &str, timeout: Duration) -> Result<(i32, String), String> {
    validate(line)?;
    let mut child = shell(line)
        .current_dir(root)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    let output = Arc::new(Mutex::new(Vec::<u8>::new()));
    let (done, recv) = mpsc::channel();
    let pipes: [Box<dyn Read + Send>; 2] = [
        Box::new(child.stdout.take().unwrap()),
        Box::new(child.stderr.take().unwrap()),
    ];
    for mut pipe in pipes {
        let output = output.clone();
        let done = done.clone();
        thread::spawn(move || {
            let mut buf = [0; 4096];
            while let Ok(n) = pipe.read(&mut buf) {
                if n == 0 {
                    break;
                }
                let mut bytes = output.lock().unwrap();
                let keep = n.min(LIMIT + 1 - bytes.len());
                bytes.extend_from_slice(&buf[..keep]);
            }
            let _ = done.send(());
        });
    }
    let start = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if start.elapsed() < timeout => thread::sleep(Duration::from_millis(25)),
            other => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(other.err().map(|e| e.to_string()).unwrap_or_else(|| {
                    "Время ожидания истекло. Дочерние процессы могут продолжить работу.".into()
                }));
            }
        }
    };
    // A background child may still hold a pipe open after the shell exits.
    for _ in 0..2 {
        if recv.recv_timeout(Duration::from_millis(400)).is_err() {
            break;
        }
    }
    let bytes = output.lock().unwrap();
    let mut text = String::from_utf8_lossy(&bytes[..bytes.len().min(LIMIT)]).into_owned();
    if bytes.len() > LIMIT {
        text.push_str("\n… вывод ограничен 64 КиБ");
    }
    Ok((status.code().unwrap_or(-1), text))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn single_line() {
        for invalid in [
            "",
            " ",
            "echo a\necho b",
            "a\0b",
            "\u{202e}abc",
            &"a".repeat(1025),
        ] {
            assert!(validate(invalid).is_err());
        }
    }
    #[test]
    fn reports_both_streams_and_status() {
        let (code, text) = run(
            &std::env::temp_dir(),
            "echo hello && echo problem >&2 && exit 7",
            Duration::from_secs(5),
        )
        .unwrap();
        assert_eq!(code, 7);
        assert!(text.contains("hello") && text.contains("problem"));
    }
}
