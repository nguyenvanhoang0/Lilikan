//! Nghiệm thu P-G40 qua lệnh thật: mốc cũ hỏng không chặn lượt mở, và để lại đúng một dòng chẩn đoán.

use std::path::Path;

use lilikan_core::foundation::n6_framework::diagnostics::{Recorder, RunKind};

use super::*;

const CHILD: &str = "LILIKAN_G40_TEST_CHILD";

/// Lưu hai mốc của một Chương: điểm Viết tiếp trỏ đoạn `p-viet` ở mốc cũ, mốc mới đã bỏ đoạn đó.
/// Trả đích và mã của hai mốc.
fn chapter_with_a_lost_paragraph(app: &Harness) -> (Value, Value, Value) {
    let story_id = app.call("lib_story_create", json!({ "op_id": op() }))["story_id"].clone();
    let story = app.call("lib_story_get", json!({ "story_id": story_id }));
    let chapter = app.call(
        "lib_chapter_create",
        json!({ "op_id": op(), "story_id": story_id, "context_id": null, "volume_id": null }),
    );
    let target = json!({ "context_id": story["context_id"], "doc_id": chapter["doc_id"] });
    let doc = open_doc(app, &target, true);
    let save = |rev: &Value, content: Value| {
        app.call(
            "ed_doc_save",
            json!({ "op_id": op(), "context_id": target["context_id"], "doc_id": target["doc_id"],
                    "pane_id": PANE_ID, "expected_rev": rev, "save_kind": "auto",
                    "content": content }),
        )["revision_id"]
            .clone()
    };
    let old = save(&doc["revision_id"], text_content("Gió lại về bến."));
    let point = json!({ "target": target, "version_id": doc["version_id"], "revision_id": old,
                        "caret": { "paragraph_id": "p-viet", "offset": 3 }, "scroll_ratio": null });
    for scope in [
        json!({ "kind": "doc", "target": target }),
        json!({ "kind": "space" }),
    ] {
        app.call(
            "ed_resume_set",
            json!({ "op_id": op(), "workspace_key": WORKSPACE_KEY, "scope": scope, "point": point }),
        );
    }
    let mut content = text_content("");
    content["content"].as_array_mut().unwrap().pop();
    let tip = save(&old, content);
    (target, old, tip)
}

fn open_doc(app: &Harness, target: &Value, continue_writing: bool) -> Value {
    app.call(
        "ed_doc_open",
        json!({ "context_id": target["context_id"], "doc_id": target["doc_id"],
                "pane_id": PANE_ID, "is_main_pane": true, "workspace_key": WORKSPACE_KEY,
                "continue_writing": continue_writing }),
    )
}

fn damage(root: &Path, vault_id: &Value, revision_id: &Value) {
    let path = root
        .join("data/vaults")
        .join(vault_id.as_str().unwrap())
        .join("workspace.sqlite3");
    let revision = uuid::Uuid::parse_str(revision_id.as_str().unwrap()).unwrap();
    let changed = rusqlite::Connection::open(path)
        .unwrap()
        .execute(
            "UPDATE content_blobs SET payload = zeroblob(stored_bytes)
             WHERE content_key = (SELECT content_key FROM doc_revisions WHERE revision_id = ?1)",
            [revision.as_bytes()],
        )
        .unwrap();
    assert_eq!(changed, 1);
}

// Nghiệm thu P-G40 ca 1, 1b, 8: thẻ Viết tiếp, Bảng lệnh và Soạn thảo cùng gọi thì một lần mở kho vẫn chỉ một dòng.
#[test]
fn a_damaged_revision_leaves_one_line_per_vault_opening() {
    // Bộ ghi chẩn đoán chỉ mở được một lần mỗi tiến trình, nên ca này chạy trong tiến trình con.
    if std::env::var_os(CHILD).is_none() {
        let name = "a_damaged_revision_leaves_one_line_per_vault_opening";
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", &format!("tests::damaged_history::{name}")])
            .env(CHILD, "1")
            .output()
            .unwrap();
        let report = String::from_utf8_lossy(&output.stdout);
        assert!(
            output.status.success() && report.contains("1 passed"),
            "{report}\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
        return;
    }
    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("Kho truyện");
    std::fs::create_dir(&folder).unwrap();
    let machine = root.path().join("machine");
    let recorder = Recorder::start(
        &machine,
        Instant::now(),
        true,
        RunKind::Cold,
        "test",
        NonZeroUsize::new(64).unwrap(),
    );
    assert!(recorder.is_some(), "recorder starts once per process");
    let app = Harness::start(AppState::new(
        root.path().join("data"),
        Box::new(move || Some(folder.clone())),
        recorder,
    ));
    let vault_id = app.open_vault()["vault_id"].clone();
    let (target, old, tip) = chapter_with_a_lost_paragraph(&app);
    damage(root.path(), &vault_id, &old);

    for _ in 0..2 {
        for scope in [
            json!({ "kind": "space" }),
            json!({ "kind": "space" }),
            json!({ "kind": "doc", "target": target }),
        ] {
            let resume = app.call(
                "ed_resume_get",
                json!({ "workspace_key": WORKSPACE_KEY, "scope": scope }),
            );
            assert_eq!(resume["point"]["revision_id"], tip);
            assert_eq!(resume["point"]["caret"], json!(null));
            assert_eq!(resume["fallback"], json!("document_start"));
        }
        for continue_writing in [true, false] {
            let doc = open_doc(&app, &target, continue_writing);
            assert_eq!(doc["revision_id"], tip);
            assert_eq!(doc["can_edit"], json!(true));
            assert_eq!(doc["fallback"], json!("document_start"));
        }
        app.webview.state::<AppState>().close_vault();
        app.open_vault();
    }
    app.webview.state::<AppState>().finish_recorder();

    let db = rusqlite::Connection::open(machine.join("diagnostics/diagnostics.sqlite3")).unwrap();
    let mut rows = db
        .prepare(
            "SELECT result_code, value_ms FROM diag_samples WHERE sample_kind = 'damaged_revision'",
        )
        .unwrap();
    let lines: Vec<(String, Option<i64>)> = rows
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(lines, vec![("db.integrity".to_string(), None); 2]);
}
