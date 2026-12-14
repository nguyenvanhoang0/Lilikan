//! Tiến trình thử nhỏ để kiểm dọn cây con của P-B37.

use std::{
    fs,
    path::Path,
    process::{Command, Stdio},
    thread,
    time::Duration,
};

use super::fixture::{self, launch, test_directory, wait_for};

pub(super) fn run_cleanup_child(data: &Path, mode: &str) -> bool {
    match mode {
        "cleanup-parent" => {
            let mut leaf = fixture::desktop_command(data, "cleanup-leaf", "leaf")
                .env_remove(super::job::JOB_DATA)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .unwrap();
            assert!(leaf.wait().unwrap().success());
            true
        }
        "cleanup-leaf" => {
            fs::write(data.join("leaf-pid"), std::process::id().to_string()).unwrap();
            // Nếu ca chạy đỏ trên mã cũ, vẫn tự dừng khi thư mục thử bị dọn.
            let stop = fs::read_to_string(data.join("leaf-stop-path")).unwrap();
            let stop = Path::new(&stop);
            while stop.parent().is_some_and(Path::is_dir) && !stop.exists() {
                thread::sleep(Duration::from_millis(10));
            }
            true
        }
        "idle" => {
            fs::write(data.join("primary-pid"), std::process::id().to_string()).unwrap();
            loop {
                thread::park();
            }
        }
        "exit-101" | "exit-3" => {
            for line in 1..=25 {
                eprintln!("stderr line {line:02}");
            }
            std::process::exit(if mode == "exit-101" { 101 } else { 3 });
        }
        _ => false,
    }
}

fn process_exists(pid: u32) -> bool {
    Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            &format!(
                "if (Get-Process -Id {pid} -ErrorAction SilentlyContinue) {{ exit 0 }}; exit 1"
            ),
        ])
        .status()
        .unwrap()
        .success()
}

// Nghiệm thu P-B37, ca 7: panic của ca phải dừng cả tiến trình cháu.
#[test]
fn b37_panic_stops_the_child_and_its_descendant() {
    let stop_dir = tempfile::tempdir().unwrap();
    let stop = stop_dir.path().join("stop-leaf");
    let mut pid = None;
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let (_desktop, data) = test_directory();
        let directory = data.path();
        fs::write(directory.join("leaf-stop-path"), stop.to_str().unwrap()).unwrap();
        let _child = launch(directory, "cleanup-parent", "a");
        wait_for("the descendant has started", || {
            pid = fs::read_to_string(directory.join("leaf-pid"))
                .ok()
                .and_then(|text| text.parse().ok());
            pid.is_some()
        });
        assert!(
            process_exists(pid.unwrap()),
            "the actual descendant must be alive"
        );
        panic!("intentional test panic after the descendant started");
    }));
    assert!(result.is_err());
    let pid = pid.unwrap();
    let orphaned = process_exists(pid);
    fs::write(&stop, []).unwrap();
    assert!(!orphaned, "descendant {pid} survived the fixture panic");
}

// Nghiệm thu P-B37, ca 1: chương trình thử thoát 101 và để lại hơn 20 dòng stderr.
#[test]
fn b37_early_exit_preserves_the_last_twenty_stderr_lines() {
    let (_desktop, data) = test_directory();
    let directory = data.path();
    let _a = launch(directory, "exit-101", "a");
    let failure = std::panic::catch_unwind(|| {
        wait_for("A's prepared marker", || {
            directory.join("prepared").is_file()
        });
    })
    .unwrap_err();
    let message = failure.downcast_ref::<String>().unwrap();
    for evidence in [
        "thoat_som",
        "A exited(101)",
        "last stage spawned",
        "stderr line 06",
        "stderr line 25",
    ] {
        assert!(message.contains(evidence), "{evidence}: {message}");
    }
    assert_eq!(
        message
            .lines()
            .filter(|line| line.starts_with("stderr line "))
            .count(),
        20
    );
    assert!(!message.contains("stderr line 05"));
}

// Nghiệm thu P-B37, ca 5: tiến trình B thật thoát trong lúc tiến trình A vẫn sống.
#[test]
fn b37_early_secondary_exit_identifies_b_and_drops_a() {
    let mut primary = None;
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let (_desktop, data) = test_directory();
        let directory = data.path();
        let _a = launch(directory, "idle", "a");
        wait_for("the primary is running", || {
            primary = fs::read_to_string(directory.join("primary-pid"))
                .ok()
                .and_then(|text| text.parse().ok());
            primary.is_some()
        });
        let _b = launch(directory, "exit-3", "b");
        wait_for("B's missing marker", || {
            directory.join("b-signal").is_file()
        });
    }));
    let failure = result.unwrap_err();
    let message = failure.downcast_ref::<String>().unwrap();
    for evidence in ["thoat_som", "A alive", "B exited(3)", "last stage spawned"] {
        assert!(message.contains(evidence), "{evidence}: {message}");
    }
    assert!(!process_exists(primary.unwrap()));
}
