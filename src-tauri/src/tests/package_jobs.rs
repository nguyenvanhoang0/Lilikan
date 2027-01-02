//! Ca IPC của các việc nhập, xuất và phục hồi kho (P-B24).

use lilikan_core::foundation::n1_vault::jobs::{JobBatch, JobRequest};
use serde_json::json;
use std::{sync::atomic::AtomicBool, time::Duration};
use tauri::Manager;
use uuid::Uuid;

use super::Harness;
use crate::state::AppState;

mod automatic;
mod backup;
mod library;

/// Hạn tổng cho một lượt sao lưu, nhập hay phục hồi trong bộ thử. Ca chờ theo tiến độ của lượt; hạn chỉ để ca
/// treo thì đỏ, nên dài hơn nhiều so với một lượt trên máy CI chậm (phiếu P-F88, ca 10).
pub(crate) const WAIT: Duration = Duration::from_secs(60);

#[test]
fn job_status_reads_committed_progress_and_cancel_keeps_done() {
    // Nghiệm thu P-B24: lệnh trạng thái đọc tiến độ bền, hủy việc đã xong giữ Done.
    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("vault");
    std::fs::create_dir(&folder).unwrap();
    let app = Harness::with_picker(&root.path().join("data"), Some(folder));
    app.open_vault();
    let session = app._app.state::<AppState>().session().unwrap();
    let job_id = Uuid::new_v4();
    session
        .vault
        .enqueue_job(JobRequest {
            job_id,
            job_kind: "vault_export",
            scope_id: None,
            format_code: Some("md"),
        })
        .unwrap();
    let status = app.call("vault_job_status", json!({ "job_id": job_id }));
    assert_eq!(status["phase"], "queued");
    let pending_without_flag = app.call(
        "vault_job_cancel",
        json!({ "op_id": Uuid::new_v4(), "job_id": job_id }),
    );
    assert_eq!(pending_without_flag, json!({ "cancelled": false }));
    assert_eq!(
        app.call("vault_job_status", json!({ "job_id": job_id })),
        status
    );
    session
        .vault
        .run_job(job_id, &AtomicBool::new(false), |_, _| {
            Ok(JobBatch::Done {
                item_count: 3,
                receipt: Some(json!({ "written": 3 })),
            })
        })
        .unwrap();
    let result = app.call(
        "vault_job_cancel",
        json!({ "op_id": Uuid::new_v4(), "job_id": job_id }),
    );
    assert_eq!(result, json!({ "cancelled": false }));
    let status = app.call("vault_job_status", json!({ "job_id": job_id }));
    assert_eq!(status["phase"], "done");
    assert_eq!(status["item_count"], 3);
    assert_eq!(status["receipt"], json!({ "written": 3 }));
    assert!(status["error"].is_null());
    let missing = app
        .invoke(
            "vault_job_cancel",
            json!({ "op_id": Uuid::new_v4(), "job_id": Uuid::new_v4() }),
        )
        .unwrap_err();
    assert_eq!(missing["code"], "notfound.object");
}

#[test]
fn running_job_cancels_at_batch_boundary_and_status_keeps_error() {
    // Nghiệm thu P-B24: yêu cầu hủy khi lô đang chạy, xác nhận lõi đã commit đúng một lô.
    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("vault");
    std::fs::create_dir(&folder).unwrap();
    let app = Harness::with_picker(&root.path().join("data"), Some(folder));
    app.open_vault();
    let state = app._app.state::<AppState>();
    let vault = state.session().unwrap().vault.clone();
    let job_id = Uuid::new_v4();
    vault
        .enqueue_job(JobRequest {
            job_id,
            job_kind: "vault_export",
            scope_id: None,
            format_code: Some("md"),
        })
        .unwrap();
    let (entered, wait_entered) = std::sync::mpsc::channel();
    let (release, wait_release) = std::sync::mpsc::channel();
    state
        .jobs
        .start(
            job_id,
            json!("vault_export"),
            Some(vault.clone()),
            true,
            || Ok(()),
            move |cancel| {
                vault.run_job(job_id, cancel, |_, position| {
                    if position == 0 {
                        entered.send(()).unwrap();
                        wait_release.recv_timeout(WAIT).unwrap();
                        return Ok(JobBatch::More(std::num::NonZeroU32::MIN));
                    }
                    assert_eq!(position, 1);
                    Ok(JobBatch::Done {
                        item_count: 2,
                        receipt: None,
                    })
                })
            },
        )
        .unwrap();
    wait_entered.recv_timeout(WAIT).unwrap();
    let request = json!({"op_id": Uuid::new_v4(), "job_id": job_id});
    assert_eq!(
        app.call("vault_job_cancel", request.clone()),
        json!({"cancelled": true})
    );
    assert_eq!(
        app.call("vault_job_cancel", request.clone()),
        json!({"cancelled": true})
    );
    release.send(()).unwrap();
    let status = finish(&app, job_id);
    assert_eq!(status["phase"], "cancelled");
    assert_eq!(status["item_count"], 1);
    assert_eq!(status["error"]["code"], "op.cancelled");
    assert_eq!(
        app.call("vault_job_cancel", request),
        json!({"cancelled": false})
    );
}

#[test]
fn ipc_passes_every_field_of_background_error() {
    // Nghiệm thu P-B24: việc đã cấp ID trả nguyên lỗi đích và chẩn đoán của lõi giả.
    use lilikan_core::common::error::{AppError, FieldError};
    let root = tempfile::tempdir().unwrap();
    let app = Harness::with_picker(root.path(), None);
    let state = app._app.state::<AppState>();
    let job_id = Uuid::new_v4();
    let mut error = AppError::new("io.unreadable").with_detail("Destination unavailable");
    error.fields = Some(vec![FieldError {
        field: "destination".into(),
        reason_key: "synced_destination".into(),
    }]);
    let expected = json!(error);
    state
        .jobs
        .start(
            job_id,
            json!("vault_export"),
            None,
            true,
            || Ok(()),
            move |_| Err(error),
        )
        .unwrap();
    let status = finish(&app, job_id);
    assert_eq!(status["phase"], "failed");
    assert_eq!(status["error"], expected);
}

#[test]
fn picker_cancellation_does_not_open_a_vault_or_create_a_job() {
    // Nghiệm thu P-B24: hủy ở mỗi hộp chọn trả ngay, trước khi lấy phiên hoặc tạo việc.
    let root = tempfile::tempdir().unwrap();
    let data = root.path().join("data");
    let app = Harness::with_picker(&data, None);
    let job = Uuid::new_v4();
    let requests = [
        (
            "vault_backup_now",
            json!({"op_id": job, "destination": null,
            "scope": {"kind": "library"}, "policy_version": 1, "config_version": 1}),
        ),
        (
            "vault_backup_restore",
            json!({"op_id": job, "package_directory": null, "vault_folder": null}),
        ),
        (
            "vault_backup_restore",
            json!({"op_id": job, "package_directory": root.path(), "vault_folder": null}),
        ),
        (
            "vault_import_preview",
            json!({"op_id": job, "package_path": null}),
        ),
        (
            "vault_import",
            json!({"op_id": job, "package_path": null, "decisions": {}, "allow_partial": false}),
        ),
        (
            "vault_export",
            json!({"op_id": job, "story_id": Uuid::new_v4(), "scope": "Story",
            "context_id": null, "include_archived": false, "directory": null}),
        ),
        (
            "vault_rebuild_folder",
            json!({"op_id": job, "destination": null,
            "policy_version": 1, "config_version": 1}),
        ),
        (
            "vault_folder_relink",
            json!({"op_id": job, "vault_folder": null}),
        ),
    ];
    for (command, request) in requests {
        assert_eq!(
            app.call(command, request),
            json!({"status":"cancelled"}),
            "{command}"
        );
    }
    assert!(!data.exists());
    let bad_path = app
        .invoke(
            "vault_backup_now",
            json!({"op_id": job, "destination": "",
        "scope": {"kind": "library"}, "policy_version": 1, "config_version": 1}),
        )
        .unwrap_err();
    assert_eq!(bad_path["code"], "input.invalid");
    let unknown = app
        .invoke("vault_job_status", json!({"job_id": job}))
        .unwrap_err();
    assert_eq!(unknown["code"], "notfound.object");
}

#[test]
fn exports_a_chapter_and_reuses_the_same_job() {
    // Nghiệm thu P-B24: xuất thật qua IPC và không tạo tệp thứ hai khi gửi lại.
    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("vault");
    let output = root.path().join("markdown");
    std::fs::create_dir(&folder).unwrap();
    std::fs::create_dir(&output).unwrap();
    let app = Harness::with_picker(&root.path().join("data"), Some(folder));
    app.open_vault();
    let story = app.call("lib_story_create", json!({"op_id": Uuid::new_v4()}));
    let chapter = app.call(
        "lib_chapter_create",
        json!({"op_id": Uuid::new_v4(),
        "story_id": story["story_id"], "context_id": null, "volume_id": null}),
    );
    let job_id = Uuid::new_v4();
    let request = json!({"op_id": job_id, "story_id": story["story_id"],
        "context_id": null, "scope": {"Chapter": chapter["chapter_id"]},
        "include_archived": false, "directory": output});
    let mut missing = request.clone();
    missing["scope"]["Chapter"] = json!(Uuid::new_v4());
    let error = app.invoke("vault_export", missing).unwrap_err();
    assert_eq!(error["code"], "notfound.object");
    let unassigned = app
        .invoke("vault_job_status", json!({"job_id": job_id}))
        .unwrap_err();
    assert_eq!(unassigned["code"], "notfound.object");
    assert_eq!(std::fs::read_dir(&output).unwrap().count(), 0);
    for _ in 0..2 {
        assert_eq!(
            app.call("vault_export", request.clone())["job_id"],
            job_id.to_string()
        );
        let status = finish(&app, job_id);
        assert_eq!(status["phase"], "done", "{status}");
        assert_eq!(status["item_count"], 1);
        assert_eq!(std::fs::read_dir(&output).unwrap().count(), 1);
    }
    let file = std::fs::read_dir(&output)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let original = std::fs::read(&file).unwrap();
    std::fs::write(&file, b"edited").unwrap();
    let mut retry = request;
    let conflict = Uuid::new_v4();
    retry["op_id"] = json!(conflict);
    app.call("vault_export", retry.clone());
    assert_eq!(finish(&app, conflict)["error"]["code"], "conflict.state");
    assert_eq!(std::fs::read(&file).unwrap(), b"edited");
    retry["replace_existing"] = json!(true);
    assert_eq!(
        app.invoke("vault_export", retry.clone()).unwrap_err()["code"],
        "conflict.state"
    );
    let replacement = Uuid::new_v4();
    retry["op_id"] = json!(replacement);
    app.call("vault_export", retry);
    assert_eq!(finish(&app, replacement)["phase"], "done");
    assert_eq!(std::fs::read(file).unwrap(), original);
}

#[test]
fn rejects_export_of_existing_chapter_without_main_doc_before_assigning_job() {
    // Nghiệm thu P-B24: Chương cũ vẫn có mặt trong Truyện dù chưa có Doc chính.
    use lilikan_core::foundation::n1_vault::storage::DbFile;

    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("vault");
    let output = root.path().join("markdown");
    std::fs::create_dir(&folder).unwrap();
    std::fs::create_dir(&output).unwrap();
    let app = Harness::with_picker(&root.path().join("data"), Some(folder));
    app.open_vault();
    let story = app.call("lib_story_create", json!({"op_id": Uuid::new_v4()}));
    let chapter = app.call(
        "lib_chapter_create",
        json!({"op_id": Uuid::new_v4(), "story_id": story["story_id"],
            "context_id": null, "volume_id": null}),
    );
    let chapter_id: Uuid = serde_json::from_value(chapter["chapter_id"].clone()).unwrap();
    let session = app._app.state::<AppState>().session().unwrap();
    let removed = session
        .vault
        .write(DbFile::Workspace, |tx| {
            Ok(tx.execute(
                "DELETE FROM chapter_docs WHERE chapter_id = ?1 AND role_code = 'main'",
                [chapter_id.as_bytes()],
            )?)
        })
        .unwrap();
    assert_eq!(removed, 1);

    let job_id = Uuid::new_v4();
    let error = app
        .invoke(
            "vault_export",
            json!({"op_id": job_id, "story_id": story["story_id"],
        "context_id": null, "scope": {"Chapter": chapter_id}, "include_archived": false,
        "directory": output}),
        )
        .unwrap_err();
    assert_eq!(error["code"], "notfound.object");
    assert_eq!(
        error["detail"],
        format!("Chapter {chapter_id} has no main document")
    );
    let unassigned = app
        .invoke("vault_job_status", json!({"job_id": job_id}))
        .unwrap_err();
    assert_eq!(unassigned["code"], "notfound.object");
    assert_eq!(std::fs::read_dir(&output).unwrap().count(), 0);
}

#[test]
fn preview_and_import_errors_follow_job_assignment() {
    // Nghiệm thu P-B24: xem trước trả lỗi trực tiếp, lỗi sau nhận việc đi qua trạng thái.
    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("vault");
    std::fs::create_dir(&folder).unwrap();
    let app = Harness::with_picker(&root.path().join("data"), Some(folder));
    app.open_vault();
    let package = root.path().join("missing-manifest");
    std::fs::create_dir(&package).unwrap();
    let job_id = Uuid::new_v4();
    let preview = app
        .invoke(
            "vault_import_preview",
            json!({"op_id": job_id,
        "package_path": package}),
        )
        .unwrap_err();
    assert_eq!(preview["code"], "io.unreadable");
    let unassigned = app
        .invoke("vault_job_status", json!({"job_id": job_id}))
        .unwrap_err();
    assert_eq!(unassigned["code"], "notfound.object");
    let accepted = app.call(
        "vault_import",
        json!({ "op_id": job_id, "package_path": package,
                "decisions": {}, "allow_partial": false }),
    );
    assert_eq!(accepted["job_id"], job_id.to_string());
    let outcome = finish(&app, job_id);
    assert_eq!(outcome["phase"], "failed");
    assert_eq!(outcome["error"]["code"], "io.unreadable");
}

#[test]
fn rejects_corrupt_zip_at_preview_and_in_background() {
    // Nghiệm thu P-B24: ZIP hỏng trả cùng mã khi xem trước và khi nhập trong nền.
    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("vault");
    std::fs::create_dir(&folder).unwrap();
    let app = Harness::with_picker(&root.path().join("data"), Some(folder));
    app.open_vault();

    for name in ["package.zip", "package.ZIP"] {
        let archive = root.path().join(name);
        std::fs::write(&archive, []).unwrap();
        let job_id = Uuid::new_v4();
        let preview = app
            .invoke(
                "vault_import_preview",
                json!({"op_id": job_id, "package_path": archive}),
            )
            .unwrap_err();
        assert_eq!(preview["code"], "io.unreadable");
        app.call(
            "vault_import",
            json!({"op_id":job_id,"package_path":archive,"decisions":{},"allow_partial":false}),
        );
        let failed = finish(&app, job_id);
        assert_eq!(failed["error"]["code"], preview["code"], "{failed}");
    }
}

#[test]
fn previews_and_imports_a_story_package() {
    // Nghiệm thu P-B24: giữ nguyên nghĩa chưa so, và nhập một gói thật qua hai lệnh.
    use lilikan_core::foundation::n1_vault::package::{
        CaptureRequest, CodecRegistry, HistoryPolicy, PackageScope, capture_package,
    };

    let root = tempfile::tempdir().unwrap();
    let source_folder = root.path().join("source");
    let target_folder = root.path().join("target");
    let package_base = root.path().join("packages");
    for folder in [&source_folder, &target_folder, &package_base] {
        std::fs::create_dir(folder).unwrap();
    }
    let source = Harness::with_picker(&root.path().join("source-data"), Some(source_folder));
    source.open_vault();
    let story = source.call("lib_story_create", json!({"op_id": Uuid::new_v4()}));
    let chapter = source.call(
        "lib_chapter_create",
        json!({"op_id": Uuid::new_v4(),
        "story_id": story["story_id"], "context_id": null, "volume_id": null}),
    );
    let story_id = serde_json::from_value(story["story_id"].clone()).unwrap();
    let source_session = source._app.state::<AppState>().session().unwrap();
    let package = capture_package(
        &source_session.vault,
        &CaptureRequest {
            destination: &package_base,
            job_id: Uuid::new_v4(),
            scope: PackageScope::Story(story_id),
            history: HistoryPolicy::Full,
            policy_version: 1,
            config_version: 1,
        },
        &CodecRegistry::default(),
        || false,
    )
    .unwrap();
    let preview = source.call(
        "vault_import_preview",
        json!({"op_id": Uuid::new_v4(), "package_path": package.directory}),
    );
    let matched = preview["matches"]
        .as_array()
        .unwrap()
        .iter()
        .find(|candidate| candidate["id"] == chapter["chapter_id"])
        .unwrap();
    assert_eq!(matched["can_reuse"], false);
    assert!(matched["conflict"].is_null());

    // Mô phỏng gói v2 trước P-A38 và tính lại hash từng lô trước khi nén.
    let picked = root.path().join("gói.zip");
    let archive = std::process::Command::new(if cfg!(windows) { "python" } else { "python3" })
        .args([
            "-c",
            r#"from pathlib import Path
import hashlib, json, sys, zipfile
manifest = Path("manifest.json")
data = json.loads(manifest.read_bytes())
for entry in data["files"]:
    if entry["kind"] != "records":
        continue
    path = Path(entry["path"])
    rows = [json.loads(line) for line in path.read_bytes().splitlines()]
    for row in rows:
        if row["kind"] == "doc_revision":
            row.pop("write_seq", None)
    batch = "".join(json.dumps(row, separators=(",", ":")) + "\n" for row in rows).encode()
    path.write_bytes(batch)
    entry.update(bytes=len(batch), sha256=hashlib.sha256(batch).hexdigest())
manifest.write_text(json.dumps(data), encoding="utf-8")
with zipfile.ZipFile(sys.argv[1], "x") as archive:
    for path in Path(".").rglob("*"):
        if path.is_file():
            archive.write(path, path.as_posix())"#,
        ])
        .arg(&picked)
        .current_dir(&package.directory)
        .status()
        .unwrap();
    assert!(archive.success());
    let restored_folder = root.path().join("restored");
    std::fs::create_dir(&restored_folder).unwrap();
    let restored = Harness::with_picker(&root.path().join("restored-data"), None);
    let restore_id = Uuid::new_v4();
    let request = json!({"op_id":restore_id,"package_directory":package.directory,"vault_folder":restored_folder});
    let accepted = restored.call("vault_backup_restore", request.clone());
    assert_eq!(accepted.get("diagnostic"), Some(&serde_json::Value::Null));
    let outcome = finish(&restored, restore_id);
    assert_eq!(
        outcome["receipt"]["diagnostic"], "legacy_revision_order",
        "{outcome}"
    );
    let repeated = restored.call("vault_backup_restore", request);
    assert_eq!(repeated["diagnostic"], "legacy_revision_order");
    assert_eq!(finish(&restored, restore_id)["phase"], "done");
    let target = Harness::start(
        AppState::new(root.path().join("target-data"), Box::new(|| None), None)
            .with_zip_picker(Box::new(move || Some(picked.clone()))),
    );
    assert_eq!(
        target.call(
            "vault_open",
            json!({"op_id": Uuid::new_v4(), "vault_folder": target_folder, "create_new": true})
        )["status"],
        "opened"
    );
    // P-B54: đợi worker nghỉ trước khi việc nhập gói giữ bản sao Vault.
    let active = target.state().session().unwrap();
    let before_import = super::search::drained(&active);
    let job_id = Uuid::new_v4();
    let preview = target.call(
        "vault_import_preview",
        json!({"op_id": job_id, "package_path": null}),
    );
    let submission = target.call(
        "vault_import",
        json!({"op_id": job_id, "package_path": null, "decisions": {}, "allow_partial": false}),
    );
    assert_eq!(
        (preview["status"].as_str(), submission["status"].as_str()),
        (Some("ready"), Some("accepted"))
    );
    assert_eq!(preview["scope"], json!({"kind": "story", "id": story_id}));
    assert_eq!(submission["job_id"], job_id.to_string());
    let status = finish(&target, job_id);
    assert_eq!(status["phase"], "done", "{status}");
    assert_eq!(
        status["receipt"]["diagnostic"], "legacy_revision_order",
        "{status}"
    );
    target.call(
        "vault_import",
        json!({"op_id":job_id,"package_path":null,"decisions":{},"allow_partial":false}),
    );
    let repeated = finish(&target, job_id);
    assert_eq!(repeated["phase"], "done", "{repeated}");
    assert_eq!(repeated["item_count"], status["item_count"]);
    assert!(super::search::drained(&active) > before_import);
    let imported = target.call("lib_story_get", json!({"story_id": story_id}));
    assert_eq!(imported["story"]["story_id"], story["story_id"]);
    assert_eq!(imported["chapter_count"], 1);
}

#[test]
fn a_picked_package_folder_is_asked_for_once() {
    // Nghiệm thu P-E28: chọn thư mục gói, xem trước trả đường dẫn, nhập gửi lại đúng đường dẫn đó.
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };

    let root = tempfile::tempdir().unwrap();
    let [source_folder, target_folder, packages] =
        ["source", "target", "packages"].map(|name| root.path().join(name));
    for folder in [&source_folder, &target_folder, &packages] {
        std::fs::create_dir(folder).unwrap();
    }
    let source = Harness::with_picker(&root.path().join("source-data"), Some(source_folder));
    source.open_vault();
    let story = source.call("lib_story_create", json!({"op_id": Uuid::new_v4()}));
    source.call(
        "lib_chapter_create",
        json!({"op_id": Uuid::new_v4(), "story_id": story["story_id"],
            "context_id": null, "volume_id": null}),
    );
    let package = story_package(&source, &story["story_id"], &packages);

    let asked = Arc::new(AtomicUsize::new(0));
    let (count, picked) = (asked.clone(), package.clone());
    let target = Harness::start(AppState::new(
        root.path().join("target-data"),
        Box::new(move || {
            count.fetch_add(1, Ordering::SeqCst);
            Some(picked.clone())
        }),
        None,
    ));
    target.call(
        "vault_open",
        json!({"op_id": Uuid::new_v4(), "vault_folder": target_folder, "create_new": true}),
    );
    let kinds = |preview: &serde_json::Value, state: &str| -> Vec<(String, u64)> {
        preview["kind_counts"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| {
                let count = row[state].as_u64().unwrap();
                (row["kind"].as_str().unwrap().to_owned(), count)
            })
            .collect()
    };
    let expected = [("chapter".to_owned(), 1), ("story".to_owned(), 1)];

    let preview = target.call(
        "vault_import_preview",
        json!({"op_id": Uuid::new_v4(), "package_path": null, "source": "folder"}),
    );
    assert_eq!(preview["package_path"], json!(package));
    assert_eq!(kinds(&preview, "new"), expected);
    assert_eq!(preview["conflicts"], json!([]));
    assert_eq!(preview["story_copy_blocked"], json!(null));

    let job = Uuid::new_v4();
    target.call(
        "vault_import",
        json!({"op_id": job, "package_path": preview["package_path"], "decisions": {},
            "allow_partial": false}),
    );
    let status = finish(&target, job);
    assert_eq!(status["phase"], "done", "{status}");
    assert_eq!(asked.load(Ordering::SeqCst), 1);

    // Nhập lại lần hai: mọi mục trùng hệt, Kệ vẫn một Truyện.
    let again = target.call(
        "vault_import_preview",
        json!({"op_id": Uuid::new_v4(), "package_path": preview["package_path"]}),
    );
    assert_eq!(
        kinds(&again, "new"),
        [("chapter".into(), 0), ("story".into(), 0)]
    );
    assert_eq!(kinds(&again, "same"), expected);
    let shelf = target.call(
        "lib_shelf_list",
        json!({"offset": null, "limit": null, "title_filter": null, "sort": null}),
    );
    assert_eq!(shelf["total_stories"], 1);
}

/// Gói một Truyện của kho đang mở, ở dạng thư mục.
fn story_package(
    app: &Harness,
    story_id: &serde_json::Value,
    destination: &std::path::Path,
) -> std::path::PathBuf {
    use lilikan_core::foundation::n1_vault::package::{
        CaptureRequest, CodecRegistry, HistoryPolicy, PackageScope, capture_package,
    };

    let session = app.state().session().unwrap();
    let request = CaptureRequest {
        destination,
        job_id: Uuid::new_v4(),
        scope: PackageScope::Story(serde_json::from_value(story_id.clone()).unwrap()),
        history: HistoryPolicy::Full,
        policy_version: 1,
        config_version: 1,
    };
    let package = capture_package(&session.vault, &request, &CodecRegistry::default(), || {
        false
    })
    .unwrap();
    package.directory
}

pub(crate) fn finish(app: &Harness, job_id: Uuid) -> serde_json::Value {
    let deadline = std::time::Instant::now() + WAIT;
    loop {
        let status = app.call("vault_job_status", json!({ "job_id": job_id }));
        if matches!(
            status["phase"].as_str(),
            Some("done" | "failed" | "cancelled")
        ) {
            return status;
        }
        assert!(std::time::Instant::now() < deadline, "{status}");
        // Nhường máy cho lượt đang chạy, không quay vòng chiếm một nhân.
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn restored_workspace_is_registered_once_across_processes() {
    // Nghiệm thu P-B24: gói thật, biên nhận và mục kho cùng sống qua lần mở sổ mới.
    use lilikan_core::foundation::n1_vault::package::{
        CaptureRequest, CodecRegistry, HistoryPolicy, PackageScope, capture_package,
    };

    let root = tempfile::tempdir().unwrap();
    let source_folder = root.path().join("source-vault");
    let package_base = root.path().join("packages");
    let restored_folder = root.path().join("restored-vault");
    let different_folder = root.path().join("different-vault");
    for folder in [
        &source_folder,
        &package_base,
        &restored_folder,
        &different_folder,
    ] {
        std::fs::create_dir(folder).unwrap();
    }
    let source = Harness::with_picker(&root.path().join("source-data"), Some(source_folder));
    let opened = source.open_vault();
    let session = source._app.state::<AppState>().session().unwrap();
    let captured = capture_package(
        &session.vault,
        &CaptureRequest {
            destination: &package_base,
            job_id: Uuid::new_v4(),
            scope: PackageScope::Library,
            history: HistoryPolicy::Full,
            policy_version: 1,
            config_version: 1,
        },
        &CodecRegistry::default(),
        || false,
    )
    .unwrap();
    let data = root.path().join("restored-data");
    let job = Uuid::new_v4();
    let request = json!({"op_id": job, "package_directory": captured.directory,
        "vault_folder": restored_folder});
    let app = Harness::with_picker(&data, None);
    let accepted = app.call("vault_backup_restore", request.clone());
    assert_eq!(accepted["job_id"], job.to_string());
    let restored = finish(&app, job);
    assert_eq!(restored["phase"], "done", "{restored}");
    assert_eq!(restored["receipt"]["vault_id"], opened["vault_id"]);
    let committed_folder = json!(restored_folder.canonicalize().unwrap());
    assert_eq!(restored["receipt"]["vault_folder"], committed_folder);
    let search_job: Uuid =
        serde_json::from_value(restored["receipt"]["search_job_id"].clone()).unwrap();
    let indexed = finish(&app, search_job);
    assert_eq!(indexed["phase"], "done", "{indexed}");
    assert_eq!(
        app.call(
            "vault_job_cancel",
            json!({"op_id": Uuid::new_v4(), "job_id": search_job})
        ),
        json!({"cancelled": false})
    );
    drop(app);

    let reopened = Harness::with_picker(&data, None);
    let from_disk = reopened.call("vault_job_status", json!({"job_id": job}));
    assert_eq!(from_disk["phase"], "done");
    assert_eq!(from_disk["receipt"]["vault_folder"], committed_folder);
    reopened.call("vault_backup_restore", request.clone());
    let repeated = finish(&reopened, job);
    assert_eq!(repeated["receipt"]["vault_id"], opened["vault_id"]);
    assert_eq!(repeated["receipt"]["vault_folder"], committed_folder);
    drop(reopened);

    let reopened = Harness::with_picker(&data, None);
    let mut changed = request;
    changed["vault_folder"] = json!(different_folder);
    reopened.call("vault_backup_restore", changed);
    assert_eq!(finish(&reopened, job)["error"]["code"], "conflict.state");
    let registry: serde_json::Value =
        serde_json::from_slice(&std::fs::read(data.join("vaults.json")).unwrap()).unwrap();
    assert_eq!(registry["vaults"].as_array().unwrap().len(), 1);
    assert_eq!(registry["vaults"][0]["open_seq"], 0);
    assert!(registry["vaults"][0]["last_opened_utc_ms"].is_null());
    assert_eq!(std::fs::read_dir(data.join("vaults")).unwrap().count(), 1);
}

#[test]
fn journal_backup_setting_is_written_through_cfg_local_set() {
    // Nghiệm thu P-B24/B26: giá trị cục bộ dùng hợp đồng N6, đọc lại được ở lần sao lưu tiếp.
    use lilikan_core::foundation::n6_framework::configuration::{CfgLocalGetReq, cfg_local_get};

    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("vault");
    std::fs::create_dir(&folder).unwrap();
    let data = root.path().join("data");
    let app = Harness::with_picker(&data, Some(folder));
    let opened = app.open_vault();
    let journal = data
        .join("vaults")
        .join(opened["vault_id"].as_str().unwrap())
        .join("journal.sqlite3");
    let destination = root.path().join("backup");
    std::fs::create_dir(&destination).unwrap();
    let backup = |job: Uuid| {
        let request = json!({"op_id": job, "destination": destination, "scope": {"kind": "library"},
            "policy_version": 1, "config_version": 1});
        assert_eq!(
            app.call("vault_backup_now", request)["job_id"],
            job.to_string()
        );
        let status = finish(&app, job);
        assert_eq!(status["phase"], "done", "{status}");
        status["receipt"]["journal"]["status"].clone()
    };
    assert_eq!(backup(Uuid::new_v4()), "present");
    let request = json!({"op_id": Uuid::new_v4(), "key": "journal.in_backup", "target": null, "value": false});
    for _ in 0..2 {
        assert_eq!(
            app.call("cfg_local_set", request.clone()),
            json!({"value": false})
        );
    }
    let session = app._app.state::<AppState>().session().unwrap();
    let setting = cfg_local_get(
        &session.vault,
        CfgLocalGetReq {
            key: "journal.in_backup".into(),
            target: None,
        },
    )
    .unwrap();
    assert_eq!(setting.value, false);
    assert_eq!(backup(Uuid::new_v4()), "not_included");
    assert!(journal.is_file());
    let mut invalid = request;
    invalid["op_id"] = json!(Uuid::new_v4());
    invalid["value"] = json!("false");
    let error = app.invoke("cfg_local_set", invalid).unwrap_err();
    assert_eq!(error["code"], "input.invalid");
    assert_eq!(error["fields"][0]["field"], "value");
}

#[test]
fn local_setting_is_read_through_cfg_local_get() {
    // Nghiệm thu P-B28: đọc mặc định, giá trị vừa ghi và lỗi khóa sai qua lệnh Tauri cfg_local_get.
    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("vault");
    std::fs::create_dir(&folder).unwrap();
    let data = root.path().join("data");
    let app = Harness::with_picker(&data, Some(folder));
    app.open_vault();

    assert_eq!(
        app.call(
            "cfg_local_get",
            json!({"key": "backup.destination", "target": null})
        ),
        json!({"value": ""})
    );
    app.call(
        "cfg_local_set",
        json!({"op_id": Uuid::new_v4(), "key": "backup.destination", "target": null, "value": "E:\\Sao lưu"}),
    );
    assert_eq!(
        app.call(
            "cfg_local_get",
            json!({"key": "backup.destination", "target": null})
        ),
        json!({"value": "E:\\Sao lưu"})
    );
    let error = app
        .invoke(
            "cfg_local_get",
            json!({"key": "backup.unknown", "target": null}),
        )
        .unwrap_err();
    assert_eq!(error["code"], "input.invalid");
}

#[test]
fn relink_moves_registry_entry_without_creating_second_workspace() {
    // Nghiệm thu P-B24: chọn gói cùng ID rồi đóng và mở bằng đường dẫn mới.
    use lilikan_core::foundation::n1_vault::{
        package::CodecRegistry,
        rebuild::{RebuildFolderRequest, vault_rebuild_folder},
    };

    let root = tempfile::tempdir().unwrap();
    let data = root.path().join("data");
    let folder = root.path().join("vault-before");
    let destination = root.path().join("vault-after");
    std::fs::create_dir(&folder).unwrap();
    std::fs::create_dir(&destination).unwrap();
    let app = Harness::with_picker(&data, Some(folder.clone()));
    let opened = app.open_vault();
    let session = app._app.state::<AppState>().session().unwrap();
    vault_rebuild_folder(
        &session.vault,
        &RebuildFolderRequest {
            destination: &destination,
            job_id: Uuid::new_v4(),
            policy_version: 1,
            config_version: 1,
        },
        &CodecRegistry::default(),
    )
    .unwrap();
    std::fs::remove_dir(&folder).unwrap();
    let job_id = Uuid::new_v4();
    let accepted = app.call(
        "vault_folder_relink",
        json!({"op_id": job_id, "vault_folder": destination}),
    );
    assert_eq!(accepted["job_id"], job_id.to_string());
    let status = finish(&app, job_id);
    assert_eq!(status["phase"], "done", "{status}");
    assert_eq!(status["receipt"]["vault_id"], opened["vault_id"]);
    drop(session);
    app._app.state::<AppState>().close_vault();
    drop(app);
    let reopened = Harness::with_picker(&data, None);
    let result = reopened.open_vault();
    assert_eq!(result["vault_id"], opened["vault_id"]);
    assert_eq!(std::fs::read_dir(data.join("vaults")).unwrap().count(), 1);

    let foreign_folder = root.path().join("foreign-vault");
    let foreign_destination = root.path().join("foreign-package");
    std::fs::create_dir(&foreign_folder).unwrap();
    std::fs::create_dir(&foreign_destination).unwrap();
    let foreign = Harness::with_picker(&root.path().join("foreign-data"), Some(foreign_folder));
    assert_ne!(foreign.open_vault()["vault_id"], opened["vault_id"]);
    let foreign_job = Uuid::new_v4();
    foreign.call(
        "vault_rebuild_folder",
        json!({"op_id": foreign_job, "destination": foreign_destination,
        "policy_version": 1, "config_version": 1}),
    );
    assert_eq!(finish(&foreign, foreign_job)["phase"], "done");
    let registry = data.join("vaults.json");
    let before = std::fs::read(&registry).unwrap();
    let wrong = Uuid::new_v4();
    reopened.call(
        "vault_folder_relink",
        json!({"op_id": wrong, "vault_folder": foreign_destination}),
    );
    assert_eq!(
        finish(&reopened, wrong)["error"]["code"],
        "vault.id_mismatch"
    );
    assert_eq!(std::fs::read(registry).unwrap(), before);
}

#[test]
fn rebuild_populates_an_empty_destination_and_cannot_be_cancelled_after_publish() {
    // Nghiệm thu P-B24: diễn tiến qua IPC, dựng vào đích rỗng rồi đọc ID kho đã công bố.
    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("vault");
    let destination = root.path().join("destination");
    std::fs::create_dir(&folder).unwrap();
    std::fs::create_dir(&destination).unwrap();
    let app = Harness::with_picker(&root.path().join("data"), Some(folder.clone()));
    let opened = app.open_vault();
    let job_id = Uuid::new_v4();
    let request = json!({"op_id": job_id, "destination": destination, "policy_version": 1, "config_version": 1});
    assert_eq!(
        app.call("vault_rebuild_folder", request)["job_id"],
        job_id.to_string()
    );
    let status = finish(&app, job_id);
    assert_eq!(status["phase"], "done", "{status}");
    assert_eq!(status["receipt"]["vault_id"], opened["vault_id"]);
    assert!(std::fs::read_dir(&destination).unwrap().count() > 0);
    let cancel = app.call(
        "vault_job_cancel",
        json!({"op_id": Uuid::new_v4(), "job_id": job_id}),
    );
    assert_eq!(cancel, json!({"cancelled": false}));
    // Nghiệm thu P-E90, ca 6, 7: thư mục cũ còn thì chỉ dựng, chưa nối. Thư mục cũ mất rồi thì lượt sau vào
    // cùng đích bỏ bước dựng và nối; đích khác có tệp lạ vẫn bị từ chối.
    assert_eq!(status["receipt"]["vault_folder"], serde_json::Value::Null);
    let rebuild = |destination: &std::path::Path| {
        let job = Uuid::new_v4();
        app.call(
            "vault_rebuild_folder",
            json!({"op_id": job, "destination": destination,
            "policy_version": 1, "config_version": 1}),
        );
        finish(&app, job)
    };
    assert_eq!(rebuild(&destination)["error"]["code"], "conflict.state");
    std::fs::remove_dir(&folder).unwrap();
    let occupied = root.path().join("occupied");
    std::fs::create_dir(&occupied).unwrap();
    std::fs::write(occupied.join("ghi chú.txt"), "của tác giả").unwrap();
    let error = &rebuild(&occupied)["error"];
    assert_eq!(error["code"], "conflict.state");
    assert_eq!(error["fields"][0]["reason_key"], "folder_not_empty");
    assert_eq!(std::fs::read_dir(&occupied).unwrap().count(), 1);
    let connected = rebuild(&destination);
    assert_eq!(connected["phase"], "done", "{connected}");
    assert_eq!(connected["receipt"]["vault_folder"], json!(destination));
}

#[test]
fn backup_now_and_list_share_the_published_generation() {
    // Nghiệm thu P-B24: lệnh tay trả ID việc, danh sách và biên nhận chỉ cùng thế hệ.
    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("vault");
    let destination = root.path().join("backup");
    std::fs::create_dir(&folder).unwrap();
    std::fs::create_dir(&destination).unwrap();
    let app = Harness::with_picker(&root.path().join("data"), Some(folder));
    let opened = app.open_vault();
    let list_req = json!({"destination": destination, "scope": {"kind": "library"}});
    let initial = app.call("vault_backup_list", list_req.clone());
    assert_eq!(initial["state"], "pending");
    assert!(initial["coverage"].is_null());
    let job_id = Uuid::new_v4();
    let mut now_req = list_req.clone();
    now_req["op_id"] = json!(job_id);
    for _ in 0..2 {
        assert_eq!(
            app.call("vault_backup_now", now_req.clone())["job_id"],
            job_id.to_string()
        );
        let done = finish(&app, job_id);
        assert_eq!(done["phase"], "done", "{done}");
        let listed = app.call("vault_backup_list", list_req.clone());
        assert_eq!(listed["state"], "up_to_date");
        assert_eq!(listed["generations"].as_array().unwrap().len(), 1);
        assert!(listed["generations"][0]["published_utc_ms"].is_i64());
        // Biên nhận giữ nguyên các trường của thế hệ, thêm một khóa phụ cho kết quả kiểm (P-G59).
        let mut receipt = done["receipt"].clone();
        let checks = receipt.as_object_mut().unwrap().remove("checks").unwrap();
        assert_eq!(
            checks,
            json!([{"number": 1, "id": receipt["id"], "result": "checked"}])
        );
        receipt["checked"] = json!(true);
        assert_eq!(listed["generations"][0], receipt);
        assert_eq!(listed["unreadable"], json!([]));
        assert_eq!(listed["coverage"]["generation_id"], done["receipt"]["id"]);
        assert_eq!(listed["coverage"]["source_vault_id"], opened["vault_id"]);
        assert_eq!(
            listed["coverage"]["commit_seq"],
            done["receipt"]["commit_seq"]
        );
    }
}

#[test]
fn chapter_markdown_ipc_matches_export_and_hides_non_main_chapter() {
    // Nghiệm thu P-B51: trùng byte với tệp vault_export, ẩn story_id/chapter_id với Doc không chính,
    // vẫn đọc được khi Chương/Doc đã Lưu trữ, và chặn revision sai context_id/doc_id.
    use lilikan_core::{
        common::id::OpId,
        foundation::n1_vault::{
            archive::{ArchiveOperation, archive},
            storage::DbFile,
        },
    };

    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("vault");
    let output = root.path().join("markdown");
    std::fs::create_dir(&folder).unwrap();
    std::fs::create_dir(&output).unwrap();
    let app = Harness::with_picker(&root.path().join("data"), Some(folder));
    app.open_vault();

    let story = app.call("lib_story_create", json!({"op_id": Uuid::new_v4()}));
    let story_id: Uuid = serde_json::from_value(story["story_id"].clone()).unwrap();
    let detail = app.call("lib_story_get", json!({"story_id": story_id}));
    let context_id: Uuid = serde_json::from_value(detail["context_id"].clone()).unwrap();
    let chapter = app.call(
        "lib_chapter_create",
        json!({"op_id": Uuid::new_v4(), "story_id": story_id, "context_id": null, "volume_id": null}),
    );
    let chapter_id: Uuid = serde_json::from_value(chapter["chapter_id"].clone()).unwrap();
    let doc_id: Uuid = serde_json::from_value(chapter["doc_id"].clone()).unwrap();

    let session = app._app.state::<AppState>().session().unwrap();
    session
        .vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE chapters SET title = ?1 WHERE chapter_id = ?2",
                rusqlite::params!["Chương 1: Ra khơi?", chapter_id.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();

    let opened = app.call(
        "ed_doc_open",
        json!({"context_id": context_id, "doc_id": doc_id, "pane_id": "main", "is_main_pane": true, "workspace_key": "main"}),
    );
    let content = json!({
        "type": "doc",
        "content": [
            {"type": "paragraph", "attrs": {"id": "p1"}, "content": [{"type": "text", "text": "a\u{302}\u{301} và "}, {"type": "text", "text": "nghiêng", "marks": [{"type": "italic"}]}, {"type": "hardBreak"}, {"type": "text", "text": "Dòng sau"}]},
            {"type": "sceneBreak"},
            {"type": "paragraph", "attrs": {"id": "p2"}, "content": [{"type": "text", "text": "Cuối"}]}
        ]
    });
    let saved = app.call(
        "ed_doc_save",
        json!({
            "op_id": Uuid::new_v4(),
            "context_id": context_id,
            "doc_id": doc_id,
            "pane_id": "main",
            "expected_rev": opened["revision_id"],
            "save_kind": "auto",
            "content": content,
        }),
    );
    let revision_id: Uuid = serde_json::from_value(saved["revision_id"].clone()).unwrap();

    let job_id = Uuid::new_v4();
    app.call(
        "vault_export",
        json!({"op_id": job_id, "story_id": story_id, "context_id": context_id,
               "scope": {"Chapter": chapter_id}, "include_archived": false, "directory": output}),
    );
    let status = finish(&app, job_id);
    assert_eq!(status["phase"], "done", "{status}");
    let file_entry = std::fs::read_dir(&output).unwrap().next().unwrap().unwrap();
    let exported_name = file_entry.file_name().into_string().unwrap();
    let exported = std::fs::read(file_entry.path()).unwrap();
    assert_eq!(status["receipt"], json!({ "file_name": exported_name }));
    assert_eq!(
        app.call("vault_job_status", json!({ "job_id": job_id }))["receipt"],
        status["receipt"]
    );
    app.call(
        "vault_export",
        json!({"op_id": job_id, "story_id": story_id, "context_id": context_id,
               "scope": {"Chapter": chapter_id}, "include_archived": false, "directory": output}),
    );
    assert_eq!(finish(&app, job_id)["receipt"], status["receipt"]);

    // Thay tệp cũ trả đúng tên tệp vừa thay; xuất Quyển và hủy giữ receipt null.
    std::fs::write(file_entry.path(), "bản sửa tay").unwrap();
    let replace_job = Uuid::new_v4();
    app.call(
        "vault_export",
        json!({"op_id": replace_job, "story_id": story_id, "context_id": context_id,
               "scope": {"Chapter": chapter_id}, "include_archived": false,
               "replace_existing": true, "directory": output}),
    );
    let replaced = finish(&app, replace_job);
    assert_eq!(replaced["phase"], "done", "{replaced}");
    assert_eq!(replaced["receipt"], json!({ "file_name": exported_name }));

    let volume = app.call(
        "lib_volume_create",
        json!({"op_id": Uuid::new_v4(), "story_id": story_id}),
    );
    let volume_job = Uuid::new_v4();
    let volume_dir = root.path().join("volume-out");
    std::fs::create_dir(&volume_dir).unwrap();
    app.call(
        "vault_export",
        json!({"op_id": volume_job, "story_id": story_id, "context_id": context_id,
               "scope": {"Volume": volume["volume_id"]}, "include_archived": false,
               "directory": volume_dir}),
    );
    let volume_status = finish(&app, volume_job);
    assert_eq!(volume_status["phase"], "done", "{volume_status}");
    assert!(volume_status["receipt"].is_null(), "{volume_status}");

    let res = app.call(
        "vault_chapter_markdown_get",
        json!({"context_id": context_id, "doc_id": doc_id, "revision_id": revision_id}),
    );
    assert_eq!(
        res["markdown"].as_str().unwrap().as_bytes(),
        exported.as_slice()
    );
    assert_eq!(res["revision_id"], revision_id.to_string());
    assert_eq!(res["title"], "Chương 1: Ra khơi?");
    assert_eq!(res["story_id"], story_id.to_string());
    assert_eq!(res["chapter_id"], chapter_id.to_string());
    assert_eq!(res["include_archived"], false);

    // Revision sai context_id hoặc doc_id phải trả notfound.object.
    let other_chapter = app.call(
        "lib_chapter_create",
        json!({"op_id": Uuid::new_v4(), "story_id": story_id, "context_id": null, "volume_id": null}),
    );
    let other_doc_id: Uuid = serde_json::from_value(other_chapter["doc_id"].clone()).unwrap();
    let other_opened = app.call(
        "ed_doc_open",
        json!({"context_id": context_id, "doc_id": other_doc_id, "pane_id": "other", "is_main_pane": true, "workspace_key": "other"}),
    );
    // Chỉ riêng Doc chính Lưu trữ trong Chương active cũng trả include_archived: true.
    session
        .vault
        .write(DbFile::Workspace, |tx| {
            archive(
                tx,
                &ArchiveOperation {
                    op_id: OpId::new(),
                    root_object_id: other_doc_id,
                    reason: None,
                    now: 9,
                },
                &[],
            )
        })
        .unwrap();
    let doc_archived = app.call(
        "vault_chapter_markdown_get",
        json!({"context_id": context_id, "doc_id": other_doc_id, "revision_id": other_opened["revision_id"]}),
    );
    assert_eq!(doc_archived["include_archived"], true);
    let wrong_doc = app
        .invoke(
            "vault_chapter_markdown_get",
            json!({"context_id": context_id, "doc_id": other_chapter["doc_id"], "revision_id": revision_id}),
        )
        .unwrap_err();
    assert_eq!(wrong_doc["code"], "notfound.object");
    let wrong_ctx = app
        .invoke(
            "vault_chapter_markdown_get",
            json!({"context_id": Uuid::new_v4(), "doc_id": doc_id, "revision_id": revision_id}),
        )
        .unwrap_err();
    assert_eq!(wrong_ctx["code"], "notfound.object");

    // Chuyển Doc thành bản dịch: không trả story_id/chapter_id/include_archived và dùng docs.title.
    session
        .vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE chapter_docs SET role_code = 'translation' WHERE context_id = ?1 AND doc_id = ?2",
                rusqlite::params![context_id.as_bytes(), doc_id.as_bytes()],
            )?;
            tx.execute(
                "UPDATE docs SET title = ?1 WHERE doc_id = ?2",
                rusqlite::params!["Chapter 1 EN", doc_id.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let translated = app.call(
        "vault_chapter_markdown_get",
        json!({"context_id": context_id, "doc_id": doc_id, "revision_id": revision_id}),
    );
    assert_eq!(translated["title"], "Chapter 1 EN");
    assert!(translated.get("story_id").is_none(), "{translated}");
    assert!(translated.get("chapter_id").is_none(), "{translated}");
    assert!(translated.get("include_archived").is_none(), "{translated}");
    assert!(
        translated["markdown"]
            .as_str()
            .unwrap()
            .starts_with("# Chapter 1 EN\n\n")
    );

    // Chương và Doc đã Lưu trữ vẫn đọc được Markdown để sao chép chỉ đọc.
    session
        .vault
        .write(DbFile::Workspace, |tx| {
            archive(
                tx,
                &ArchiveOperation {
                    op_id: OpId::new(),
                    root_object_id: chapter_id,
                    reason: None,
                    now: 10,
                },
                &[doc_id],
            )
        })
        .unwrap();
    let archived = app.call(
        "vault_chapter_markdown_get",
        json!({"context_id": context_id, "doc_id": doc_id, "revision_id": revision_id}),
    );
    assert_eq!(archived["markdown"], translated["markdown"]);
    assert!(archived.get("include_archived").is_none(), "{archived}");
}
