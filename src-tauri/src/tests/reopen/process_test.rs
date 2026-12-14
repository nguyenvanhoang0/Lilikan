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
            while data.is_dir() && !data.join("stop-leaf").exists() {
                thread::sleep(Duration::from_millis(10));
            }
            true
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
    let (_desktop, data) = test_directory();
    let directory = data.path();
    let mut pid = None;
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _child = launch(directory, "cleanup-parent", "a");
        wait_for("the descendant has started", || {
            pid = fs::read_to_string(directory.join("leaf-pid"))
                .ok()
                .and_then(|text| text.parse().ok());
            pid.is_some()
        });
        panic!("intentional test panic after the descendant started");
    }));
    assert!(result.is_err());
    let pid = pid.unwrap();
    let orphaned = process_exists(pid);
    fs::write(directory.join("stop-leaf"), []).unwrap();
    assert!(!orphaned, "descendant {pid} survived the fixture panic");
}
