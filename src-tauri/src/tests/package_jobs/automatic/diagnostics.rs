//! Bảng ca P-G41, phần sao lưu: mỗi lượt lỗi, tay hay tự động, để lại một dòng chẩn đoán.

use super::*;
use crate::tests::{failure_codes, failure_lines, with_recorder};

impl Desk {
    fn finish(self) {
        self.state().close_vault();
        self.state().finish_recorder();
    }

    fn start_manual(&self, story: &Value, destination: Option<&Path>) -> Uuid {
        let job = Uuid::new_v4();
        self.app.call(
            "vault_backup_now",
            json!({"op_id": job, "scope": {"kind": "story", "id": story},
                   "destination": destination}),
        );
        job
    }

    fn write_then_leave(&self, chapter: &Chapter, text: &str) {
        self.save(&chapter.target, text, "session_end");
        self.report("left_studio");
        self.wait_idle();
    }
}

fn failed(code: &str) -> (String, String) {
    ("backup_failed".into(), code.into())
}

// Nghiệm thu P-G41 ca 5: hai lượt tự động lỗi, một lượt tay ở nơi lưu đang dùng và một lượt ở nơi khác.
#[test]
fn every_failed_backup_leaves_one_line() {
    with_recorder(
        "tests::package_jobs::automatic::diagnostics::every_failed_backup_leaves_one_line",
        |root, recorder| {
            let (destination, away) = (root.join("backup"), root.join("rút"));
            fs::create_dir(&destination).unwrap();
            let desk = Desk::recorded(root, "vault", Some(recorder));
            desk.choose(&destination);
            let chapter = desk.chapter();
            desk.write_then_leave(&chapter, "Chữ");
            fs::rename(&destination, &away).unwrap();
            for text in ["Chữ nữa", "Chữ nữa đây"] {
                desk.write_then_leave(&chapter, text);
            }
            for destination in [None, Some(root.join("mất"))] {
                let job = desk.start_manual(&chapter.story, destination.as_deref());
                assert_eq!(finish(&desk.app, job)["phase"], "failed");
            }
            desk.finish();
            assert_eq!(failure_codes(root), vec![failed("io.unreadable"); 4]);
        },
    );
}

// Nghiệm thu P-G41 ca 5: gói Toàn Thư viện tự động lỗi cũng một dòng, kèm thời lượng của lượt.
#[test]
fn a_failed_library_backup_leaves_one_line() {
    with_recorder(
        "tests::package_jobs::automatic::diagnostics::a_failed_library_backup_leaves_one_line",
        |root, recorder| {
            let destination = root.join("backup");
            fs::create_dir(&destination).unwrap();
            let desk = Desk::recorded(root, "vault", Some(recorder));
            desk.choose(&destination);
            *desk.codec.library_error.lock().unwrap() = Some("io.disk_full");
            let chapter = desk.chapter();
            let started = Instant::now();
            desk.write_then_leave(&chapter, "Chữ");
            let elapsed = started.elapsed().as_millis() as u64;
            desk.finish();
            let lines = failure_lines(root);
            assert_eq!(failure_codes(root), [failed("io.disk_full")]);
            assert!(lines[0].2 <= elapsed, "{lines:?} {elapsed}");
        },
    );
}

// Kề ca 5: phạm vi đã xóa trong lúc chờ lượt tự động thì thẻ sao lưu không báo lỗi, nhật ký cũng không.
#[test]
fn an_automatic_backup_of_a_removed_scope_leaves_no_line() {
    with_recorder(
        "tests::package_jobs::automatic::diagnostics::an_automatic_backup_of_a_removed_scope_leaves_no_line",
        |root, recorder| {
            let desk = Desk::recorded(root, "vault", Some(recorder));
            *desk.codec.library_error.lock().unwrap() = Some("notfound.object");
            desk.write_then_leave(&desk.chapter(), "Chữ");
            assert_eq!(desk.codec.library_captures.load(Ordering::Acquire), 1);
            assert_eq!(
                desk.list(json!({"kind": "library"}))["failure"],
                Value::Null
            );
            desk.finish();
            assert!(failure_lines(root).is_empty());
        },
    );
}

// Nghiệm thu P-G41 ca 6: tác giả tự hủy, hoặc thư mục kho là nơi lưu mà đang vắng, thì không phải lỗi.
#[test]
fn cancelling_or_waiting_for_the_vault_folder_leaves_no_line() {
    with_recorder(
        "tests::package_jobs::automatic::diagnostics::cancelling_or_waiting_for_the_vault_folder_leaves_no_line",
        |root, recorder| {
            let desk = Desk::recorded(root, "vault", Some(recorder));
            let chapter = desk.chapter();
            desk.save(&chapter.target, "Chữ", "auto");
            let held = desk.codec.hold_next();
            let job = desk.start_manual(&chapter.story, None);
            held.entered();
            assert_eq!(
                desk.app.call(
                    "vault_job_cancel",
                    json!({"op_id": Uuid::new_v4(), "job_id": job}),
                )["cancelled"],
                true
            );
            held.release();
            assert_eq!(finish(&desk.app, job)["phase"], "cancelled");

            // Thư mục kho mất giữa lượt tay, rồi giữa lượt tự động.
            let (folder, away) = (root.join("vault"), root.join("kho rút"));
            let held = desk.codec.hold_next();
            let job = desk.start_manual(&chapter.story, None);
            held.entered();
            fs::rename(&folder, &away).unwrap();
            held.release();
            assert_eq!(finish(&desk.app, job)["phase"], "failed");
            fs::rename(&away, &folder).unwrap();

            let held = desk.codec.hold_next();
            desk.save(&chapter.target, "Chữ nữa", "session_end");
            desk.report("left_studio");
            held.entered();
            fs::rename(&folder, &away).unwrap();
            held.release();
            desk.wait_idle();
            fs::rename(&away, &folder).unwrap();
            desk.finish();
            assert!(failure_lines(root).is_empty(), "{:?}", failure_lines(root));
        },
    );
}

// Nghiệm thu P-G41 ca 5: phục hồi lỗi để lại một dòng cho lượt đó.
#[test]
fn a_failed_restore_leaves_one_line() {
    with_recorder(
        "tests::package_jobs::automatic::diagnostics::a_failed_restore_leaves_one_line",
        |root, recorder| {
            let (package, destination) = (root.join("package"), root.join("destination"));
            fs::create_dir(&package).unwrap();
            fs::create_dir(&destination).unwrap();
            let state = AppState::new(root.join("data"), Box::new(|| None), Some(recorder));
            let app = Harness::start(state);
            let job = Uuid::new_v4();
            app.call(
                "vault_backup_restore",
                json!({"op_id": job, "package_directory": package, "vault_folder": destination}),
            );
            let status = finish(&app, job);
            assert_eq!(status["phase"], "failed", "{status}");
            app.state().finish_recorder();
            let code = status["error"]["code"].as_str().unwrap();
            assert_eq!(
                failure_codes(root),
                [("restore_failed".to_owned(), code.to_owned())]
            );
        },
    );
}

// P-F88 ca 20, 20b: chưa mở kho nào, ngay sau lượt phục hồi lỗi, vẫn đọc được dòng lỗi; dòng không mang đường dẫn.
#[test]
fn the_error_report_is_readable_without_a_vault() {
    with_recorder(
        "tests::package_jobs::automatic::diagnostics::the_error_report_is_readable_without_a_vault",
        |root, recorder| {
            let (package, destination) = (root.join("package"), root.join("destination"));
            fs::create_dir(&package).unwrap();
            fs::create_dir(&destination).unwrap();
            let state = AppState::new(root.join("machine"), Box::new(|| None), Some(recorder));
            let app = Harness::start(state);
            let job = Uuid::new_v4();
            app.call(
                "vault_backup_restore",
                json!({"op_id": job, "package_directory": package, "vault_folder": destination}),
            );
            let status = finish(&app, job);
            assert_eq!(status["phase"], "failed", "{status}");
            // Bộ ghi dựng tệp và ghi trên luồng riêng, nên lượt đọc sớm có thể chưa thấy bảng hay chưa thấy dòng.
            let deadline = Instant::now() + Duration::from_secs(10);
            let lines = loop {
                let found = app.invoke("cfg_diag_report_get", json!({}));
                match found {
                    Ok(report) if report["failures"] != json!([]) => {
                        break report["failures"].clone();
                    }
                    waiting => assert!(Instant::now() < deadline, "{waiting:?}"),
                }
                std::thread::sleep(Duration::from_millis(10));
            };
            let line = lines[0].as_object().unwrap();
            assert_eq!(lines.as_array().unwrap().len(), 1);
            assert_eq!(line["kind"], "restore_failed");
            assert_eq!(line["code"], status["error"]["code"]);
            let mut fields: Vec<_> = line.keys().map(String::as_str).collect();
            fields.sort_unstable();
            assert_eq!(fields, ["code", "duration_ms", "kind", "recorded_utc_ms"]);
        },
    );
}
