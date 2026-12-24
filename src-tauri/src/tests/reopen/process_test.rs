//! Tiến trình thử nhỏ để kiểm dọn cây con của P-B37.

use std::{
    fs,
    io::{self, Write},
    path::Path,
    process::{Command, Stdio},
    sync::{Barrier, mpsc},
    thread,
    time::Duration,
};

use super::{
    clock,
    fixture::{self, expect_secondary_exit, launch, started, test_directory, wait_for},
    job::Job,
    process::{page_error, publish_page_error, publish_page_error_with},
};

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
        "page-error" => {
            publish_page_error(&data.join("a-error"), "original page error").unwrap();
            loop {
                thread::park();
            }
        }
        "job-wait-eof" => {
            std::io::copy(&mut std::io::stdin().lock(), &mut std::io::sink()).unwrap();
            true
        }
        "job-exit-enroll" => {
            clock::publish(&data.join("job-ready"));
            let mut request = String::new();
            std::io::stdin().read_line(&mut request).unwrap();
            assert_eq!(request.trim(), "42");
            eprintln!("supervisor stderr sample");
            std::process::exit(3);
        }
        "exit-101" | "exit-3" | "secondary-exit-3" => {
            if mode != "exit-3" {
                wait_for("the parent releases the exit probe", || {
                    data.join("release-exit").is_file()
                });
            }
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
    fs::write(directory.join("release-exit"), []).unwrap();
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
        let b = launch(directory, "secondary-exit-3", "b");
        fs::write(directory.join("release-exit"), []).unwrap();
        expect_secondary_exit(&b, directory, "b");
    }));
    let failure = result.unwrap_err();
    let message = failure.downcast_ref::<String>().unwrap();
    for evidence in ["thoat_som", "A alive", "B exited(3)", "last stage spawned"] {
        assert!(message.contains(evidence), "{evidence}: {message}");
    }
    assert!(!process_exists(primary.unwrap()));
}

// P-B37 B3: cùng đường chờ khi chủ Job thoát trước tín hiệu dựng hoặc nhận thành viên.
#[test]
fn b37_job_owner_exit_has_the_shared_diagnostics() {
    let before_ready = tempfile::tempdir().unwrap();
    let failure = std::panic::catch_unwind(|| {
        Job::with_command(
            before_ready.path(),
            fixture::desktop_command(before_ready.path(), "exit-3", "job"),
        );
    })
    .unwrap_err();
    let message = failure.downcast_ref::<String>().unwrap();
    for item in [
        "job-ready",
        "thoat_som",
        "JOB exited(3)",
        "last stage spawned",
        "elapsed=",
        "stderr line 06",
        "stderr line 25",
    ] {
        assert!(message.contains(item), "{item}: {message}");
    }
    assert_eq!(
        message
            .lines()
            .filter(|line| line.starts_with("stderr line "))
            .count(),
        20
    );

    let before_enroll = tempfile::tempdir().unwrap();
    let failure = std::panic::catch_unwind(|| {
        let mut job = Job::with_command(
            before_enroll.path(),
            fixture::desktop_command(before_enroll.path(), "job-exit-enroll", "job"),
        );
        if let Err(error) = job.enroll(42, Vec::new) {
            panic!("job-enrolled-42: {error}");
        }
    })
    .unwrap_err();
    let message = failure.downcast_ref::<String>().unwrap();
    for item in [
        "thoat_som",
        "JOB exited(3)",
        "last stage ready",
        "supervisor stderr sample",
    ] {
        assert!(message.contains(item), "{item}: {message}");
    }
}

// Quyết định TL: giữ lỗi WebView gốc và trạng thái A còn sống, chưa prepared.
#[test]
fn b37_page_error_stops_startup_with_the_live_process_snapshot() {
    let failure = std::panic::catch_unwind(|| {
        let (_desktop, _data, _a) = started("page-error");
    })
    .unwrap_err();
    let message = failure.downcast_ref::<String>().unwrap();
    for item in [
        "a-error after",
        "original page error",
        "A alive, last stage spawned",
    ] {
        assert!(message.contains(item), "{item}: {message}");
    }
}

// Nghiệm thu P-B93: tệp lỗi chỉ xuất hiện khi đã ghi xong và tệp tạm cùng thư mục không mang đuôi -error.
#[test]
fn b37_page_error_is_hidden_until_write_finishes() {
    let (_desktop, data) = test_directory();
    let directory = data.path().to_path_buf();
    let target = directory.join("a-error");
    let (paused_tx, paused_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();

    let writer = thread::spawn(move || {
        publish_page_error_with(&target, |file| {
            file.write_all(b"original ")?;
            file.flush()?;
            paused_tx.send(()).unwrap();
            release_rx.recv().unwrap();
            file.write_all(b"page error")
        })
    });

    paused_rx.recv().unwrap();
    assert_eq!(page_error(), None);
    let entries: Vec<String> = fs::read_dir(&directory)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert!(
        entries.iter().all(|name| !name.ends_with("-error")),
        "temp file must not match -error: {entries:?}"
    );
    assert_eq!(
        entries
            .iter()
            .filter(|name| name.starts_with(".page-err-") && name.ends_with(".tmp"))
            .count(),
        1,
        "temp file must be created in the target directory: {entries:?}"
    );

    release_tx.send(()).unwrap();
    writer.join().unwrap().unwrap();
    assert_eq!(page_error().as_deref(), Some("original page error"));
    assert_no_page_error_temp_files(&directory);
}

// Nghiệm thu P-B93: lỗi đầu thắng khi ghi nối tiếp hoặc đồng thời; lỗi khác AlreadyExists phải báo.
#[test]
fn b37_page_error_keeps_first_error_across_serial_and_concurrent_writes() {
    let dir = tempfile::tempdir().unwrap();
    let serial = dir.path().join("a-error");
    publish_page_error(&serial, "first error").unwrap();
    publish_page_error(&serial, "second error").unwrap();
    assert_eq!(fs::read_to_string(&serial).unwrap(), "first error");
    assert_no_page_error_temp_files(dir.path());

    let first = "first concurrent page error";
    let second = "second concurrent page error";
    for round in 0..200 {
        let round_dir = dir.path().join(format!("round-{round}"));
        fs::create_dir(&round_dir).unwrap();
        let target = round_dir.join("a-error");
        let barrier = Barrier::new(2);
        thread::scope(|scope| {
            let handles = [first, second].map(|message| {
                let target = &target;
                let barrier = &barrier;
                scope.spawn(move || {
                    publish_page_error_with(target, |file| {
                        let written = file.write_all(message.as_bytes());
                        barrier.wait();
                        written
                    })
                })
            });
            for handle in handles {
                handle.join().unwrap().unwrap();
            }
        });
        let content = fs::read_to_string(&target).unwrap();
        assert!(
            content == first || content == second,
            "round {round} wrote corrupted content: {content:?}"
        );
        assert_no_page_error_temp_files(&round_dir);
    }

    let missing_parent = dir.path().join("missing").join("a-error");
    assert!(publish_page_error(&missing_parent, "boom").is_err());

    let failing = dir.path().join("failing-error");
    let result = publish_page_error_with(&failing, |file| {
        file.write_all(b"partial")?;
        Err(io::Error::other("write failed"))
    });
    assert!(result.is_err());
    assert!(!failing.exists());
    assert_no_page_error_temp_files(dir.path());
}

// Nghiệm thu P-B93: giải mã chuỗi JSON như checkpoint, giữ nguyên khi không phải chuỗi JSON.
#[test]
fn b37_page_error_decodes_json_string_payload() {
    let dir = tempfile::tempdir().unwrap();
    let json_target = dir.path().join("json-error");
    publish_page_error(&json_target, r#""vault_open: \"io.unreadable\"""#).unwrap();
    let decoded = fs::read_to_string(&json_target).unwrap();
    assert_eq!(decoded, r#"vault_open: "io.unreadable""#);
    assert!(!decoded.contains(r#"\""#));

    let raw_target = dir.path().join("raw-error");
    publish_page_error(&raw_target, "original page error").unwrap();
    assert_eq!(
        fs::read_to_string(&raw_target).unwrap(),
        "original page error"
    );

    let number_target = dir.path().join("number-error");
    publish_page_error(&number_target, "123").unwrap();
    assert_eq!(fs::read_to_string(&number_target).unwrap(), "123");
}

fn assert_no_page_error_temp_files(directory: &Path) {
    let leftovers: Vec<String> = fs::read_dir(directory)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| name.starts_with(".page-err-"))
        .collect();
    assert!(leftovers.is_empty(), "leftover temp files: {leftovers:?}");
}
