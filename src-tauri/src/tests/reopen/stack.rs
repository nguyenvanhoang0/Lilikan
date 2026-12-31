use std::{
    ffi::OsString,
    fs::{self, File},
    io::{self, Write},
    path::Path,
    process::{Command, Stdio},
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

use super::clock;

pub(in crate::tests) const DEBUGGER: &str = "LILIKAN_B52_STACK_DEBUGGER";
pub(super) const STACK_CONTROL: &str = "LILIKAN_B52_STACK_CONTROL";

// Ngân sách của công cụ ngoài, độc lập với hạn của fixture. Lúc A đứng tự nhiên (28/12),
// CDB vẫn đang chờ gắn sau 11,6 giây nên 10 giây không đủ để có ngăn xếp.
const CAPTURE_LIMIT: Duration = Duration::from_secs(30);

pub(in crate::tests) fn begin(debugger: OsString, pid: u32, started: Duration) -> JoinHandle<()> {
    let test = thread::current().name().map(str::to_owned);
    let controlled = std::env::var_os(STACK_CONTROL).is_some();
    thread::spawn(move || {
        let attach_started = clock::now().saturating_sub(started);
        let debugger = Path::new(&debugger);
        let (outcome, output) =
            capture(debugger, pid).unwrap_or_else(|error| ("error", error.to_string()));
        let trace = serde_json::json!({
            "test": test,
            "pid": pid,
            "debugger": debugger.file_name().and_then(|name| name.to_str()),
            "controlled": controlled,
            "outcome": outcome,
            "attach_started_us": attach_started.as_micros(),
            "finished_us": clock::now().saturating_sub(started).as_micros(),
        });
        let _ = writeln!(io::stderr().lock(), "B52_STACK {trace}\n{output}");
    })
}

fn capture(debugger: &Path, pid: u32) -> io::Result<(&'static str, String)> {
    let mut command = Command::new(debugger);
    let pid = pid.to_string();
    let tool = debugger
        .file_stem()
        .and_then(|name| name.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    match tool.as_str() {
        "cdb" => {
            let executable = std::env::current_exe()?;
            command
                .args(["-pv", "-p", &pid, "-sins", "-y"])
                .arg(executable.parent().unwrap())
                .args(["-c", "~* k 64; qd"]);
        }
        "lldb" => {
            command.args([
                "--no-lldbinit",
                "--batch",
                "--attach-pid",
                &pid,
                "-o",
                "thread backtrace all",
                "-o",
                "process detach",
            ]);
        }
        _ => return Err(io::Error::other("unsupported installed Windows debugger")),
    }
    // Lấy tất cả luồng để định danh luồng Tauri theo stack, kể cả trước lúc có HWND.
    run_bounded(&mut command)
}

/// In các tiến trình WebView2 do `pid` sinh ra, trực tiếp hay gián tiếp.
pub(super) fn report_webview_processes(pid: u32) {
    let mut command = Command::new("powershell.exe");
    command
        .args(["-NoProfile", "-NonInteractive", "-Command"])
        .arg(include_str!("webview_processes.ps1"))
        .env("LILIKAN_B89_ROOT_PID", pid.to_string());
    let (outcome, output) =
        run_bounded(&mut command).unwrap_or_else(|error| ("error", error.to_string()));
    let trace = serde_json::json!({
        "test": thread::current().name(),
        "pid": pid,
        "outcome": outcome,
    });
    let _ = writeln!(io::stderr().lock(), "B89_PROCESSES {trace}\n{output}");
}

fn run_bounded(command: &mut Command) -> io::Result<(&'static str, String)> {
    let dir = tempfile::tempdir()?;
    let output = dir.path().join("stack.txt");
    let log = File::create(&output)?;
    let mut child = command
        .stdin(Stdio::null())
        .stdout(log.try_clone()?)
        .stderr(log)
        .spawn()?;
    let started = Instant::now();
    let outcome = loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                break if status.success() {
                    "captured"
                } else {
                    "failed"
                };
            }
            Ok(None) if started.elapsed() < CAPTURE_LIMIT => {
                thread::sleep(super::wait::TICK);
            }
            result => {
                let _ = child.kill();
                child.wait()?;
                let _ = result?;
                break "timeout";
            }
        }
    };
    Ok((
        outcome,
        String::from_utf8_lossy(&fs::read(output)?).into_owned(),
    ))
}
