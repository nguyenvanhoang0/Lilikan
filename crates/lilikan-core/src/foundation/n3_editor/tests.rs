use std::fs;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::time::Instant;

use rusqlite::params;
use serde_json::{Value, json};
use uuid::Uuid;

use super::{
    DocKind, DocTarget, EdDocCreateReq, EdDocOpenReq, EdDocOpenRes, EdDocSaveReq, Editor, SaveKind,
};
use crate::common::id::{ContextId, LibraryId, OpId};
use crate::foundation::n1_vault::{
    object_registry::create_object,
    storage::{DbFile, Vault},
};

mod anchor;
mod check_dismissals;
mod empty_drafts;
mod language;
mod notes;
mod resume;
mod resume_archive;

const PANE: &str = "main-pane";
const OTHER_PANE: &str = "side-pane";

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("lilikan-{}", Uuid::new_v4()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn open(&self) -> Editor {
        Editor::new(Vault::open(&self.0).unwrap())
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn setup() -> (TempDir, Editor, ContextId) {
    let directory = TempDir::new();
    let editor = directory.open();
    let library = LibraryId::new();
    let context = ContextId::new();
    editor
        .vault
        .write(DbFile::Workspace, |tx| {
            create_object(tx, library.0, "library", None, 1)?;
            tx.execute(
                "INSERT INTO scopes (scope_id, scope_kind, created_utc_ms) VALUES (?1, 'library', 1)",
                [library.0.as_bytes()],
            )?;
            create_object(tx, context.0, "context", Some(library.0), 1)?;
            tx.execute(
                "INSERT INTO contexts (context_id, scope_id, context_kind, created_utc_ms)
                 VALUES (?1, ?2, 'library', 1)",
                params![context.0.as_bytes(), library.0.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    (directory, editor, context)
}

fn create_request(context_id: ContextId, op_id: OpId) -> EdDocCreateReq {
    EdDocCreateReq {
        op_id,
        context_id,
        volume_id: None,
        title: "Bản văn".to_owned(),
        doc_kind: DocKind::Prose,
        language_tag: "vi".to_owned(),
    }
}

fn create_doc(editor: &Editor, context_id: ContextId) -> DocTarget {
    let req = create_request(context_id, OpId::new());
    let doc_id = editor.ed_doc_create(req).unwrap().doc_id;
    DocTarget { context_id, doc_id }
}

fn setup_editing() -> (TempDir, Editor, DocTarget, Uuid) {
    let (directory, editor, context) = setup();
    let target = create_doc(&editor, context);
    let token = editor.acquire_edit_rights(target, PANE).unwrap();
    (directory, editor, target, token)
}

fn opened(editor: &Editor, target: DocTarget) -> EdDocOpenRes {
    editor
        .ed_doc_open(EdDocOpenReq {
            continue_writing: false,
            target,
            pane_id: PANE.to_owned(),
            is_main_pane: true,
            workspace_key: None,
        })
        .unwrap()
}

fn text_content(text: &str) -> Value {
    json!({
        "type": "doc",
        "content": [{
            "type": "paragraph",
            "attrs": {"id": "paragraph-1"},
            "content": [{"type": "text", "text": text, "marks": [{"type": "bold"}]}],
        }],
    })
}

fn assert_matches_content_schema(content: &Value) {
    let schema: Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/sqlite/json/noi_dung.schema.json"
    )))
    .unwrap();
    jsonschema::validator_for(&schema)
        .unwrap()
        .validate(content)
        .unwrap();
}

fn save_request(
    target: DocTarget,
    edit_token: Uuid,
    expected_rev: Uuid,
    content: Value,
) -> EdDocSaveReq {
    EdDocSaveReq {
        op_id: OpId::new(),
        target,
        pane_id: PANE.to_owned(),
        edit_token,
        expected_rev,
        save_kind: SaveKind::Auto,
        content,
    }
}

fn save(
    editor: &Editor,
    target: DocTarget,
    edit_token: Uuid,
    expected_rev: Uuid,
    content: Value,
) -> Uuid {
    editor
        .ed_doc_save(save_request(target, edit_token, expected_rev, content))
        .unwrap()
        .revision_id
}

#[derive(Debug, PartialEq, Eq)]
struct DocState {
    blobs: i64,
    revisions: i64,
    saved_events: i64,
    working: [u8; 16],
    tip: [u8; 16],
    last_content_write: Option<i64>,
    is_content_write: bool,
}

fn doc_state(editor: &Editor, target: DocTarget) -> DocState {
    editor
        .vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT (SELECT COUNT(*) FROM content_blobs),
                        (SELECT COUNT(*) FROM doc_revisions WHERE doc_id = ?2),
                        (SELECT COUNT(*) FROM core_events
                         WHERE event_kind = 'doc.saved' AND context_id = ?1 AND object_id = ?2),
                        h.working_revision_id, tip.revision_id, h.last_content_write_utc_ms,
                        r.is_content_write
                 FROM doc_heads h
                 JOIN doc_version_tips tip ON tip.context_id = h.context_id
                     AND tip.doc_id = h.doc_id AND tip.version_id = h.main_version_id
                 JOIN doc_revisions r ON r.revision_id = h.working_revision_id
                 WHERE h.context_id = ?1 AND h.doc_id = ?2",
                params![target.context_id.0.as_bytes(), target.doc_id.0.as_bytes()],
                |row| {
                    Ok(DocState {
                        blobs: row.get(0)?,
                        revisions: row.get(1)?,
                        saved_events: row.get(2)?,
                        working: row.get(3)?,
                        tip: row.get(4)?,
                        last_content_write: row.get(5)?,
                        is_content_write: row.get(6)?,
                    })
                },
            )?)
        })
        .unwrap()
}

// Nghiệm thu P-A04: mở bản trắng v1 hợp lệ và gửi lại lệnh tạo chỉ có một sự kiện.
#[test]
fn creates_one_blank_version_on_create_retry() {
    let (_directory, editor, context_id) = setup();
    let op_id = OpId::new();
    let first = editor
        .ed_doc_create(create_request(context_id, op_id))
        .unwrap();
    let retry = editor
        .ed_doc_create(create_request(context_id, op_id))
        .unwrap();
    assert_eq!(first.doc_id, retry.doc_id);
    let target = DocTarget {
        context_id,
        doc_id: first.doc_id,
    };
    let open = opened(&editor, target);
    assert_matches_content_schema(&open.content);
    let state = doc_state(&editor, target);
    assert_eq!(state.working, *open.revision_id.as_bytes());
    assert_eq!(state.tip, state.working);
    assert_eq!(
        (state.blobs, state.revisions, state.saved_events),
        (1, 1, 0)
    );
    assert!(!state.is_content_write);
    assert_eq!(state.last_content_write, None);
    assert!(!open.can_edit);

    let payloads = editor
        .vault
        .read(DbFile::Workspace, |conn| {
            let mut statement = conn.prepare(
                "SELECT payload FROM core_events
                 WHERE event_kind = 'doc.created' AND object_id = ?1 AND context_id = ?2
                   AND object_kind = 'doc'
                   AND scope_id = (SELECT scope_id FROM contexts WHERE context_id = ?2)",
            )?;
            Ok(statement
                .query_map(
                    params![target.doc_id.to_bytes(), context_id.to_bytes()],
                    |row| row.get::<_, String>(0),
                )?
                .collect::<Result<Vec<_>, _>>()?)
        })
        .unwrap();
    let expected_payload = json!({ "op_id": op_id, "revision_id": open.revision_id });
    assert_eq!(payloads.len(), 1);
    assert_eq!(
        serde_json::from_str::<Value>(&payloads[0]).unwrap(),
        expected_payload
    );
}

// Nghiệm thu P-A04: lỗi của bên gọi hủy cả Doc trắng và sự kiện tạo trong giao dịch chung.
#[test]
fn rolls_back_doc_creation_with_the_callers_transaction() {
    let (_directory, editor, context_id) = setup();
    let op_id = OpId::new();
    let error = editor
        .vault
        .write::<()>(DbFile::Workspace, |tx| {
            let created = super::create_doc(tx, create_request(context_id, op_id))?;
            let pending: bool = tx.query_row(
                "SELECT EXISTS (SELECT 1 FROM doc_heads WHERE doc_id = ?1)
                    AND EXISTS (SELECT 1 FROM core_events
                                WHERE object_id = ?1 AND event_kind = 'doc.created')",
                [created.doc_id.to_bytes()],
                |row| row.get(0),
            )?;
            assert!(pending);
            Err(crate::common::error::AppError::new("conflict.state"))
        })
        .unwrap_err();
    assert_eq!(error.code, "conflict.state");
    let untouched: bool = editor
        .vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT NOT EXISTS (SELECT 1 FROM objects WHERE kind IN ('doc', 'doc_version'))
                    AND NOT EXISTS (SELECT 1 FROM docs)
                    AND NOT EXISTS (SELECT 1 FROM doc_revisions)
                    AND NOT EXISTS (SELECT 1 FROM content_blobs)
                    AND NOT EXISTS (SELECT 1 FROM core_events WHERE event_kind = 'doc.created')",
                [],
                |row| row.get(0),
            )?)
        })
        .unwrap();
    assert!(untouched);
    assert!(
        editor
            .ed_doc_create(create_request(context_id, op_id))
            .is_ok()
    );
}

// Nghiệm thu P-A04: lần lưu không đổi thử lại được theo MHT-06, sau lần ghi mới thì báo mốc cũ.
#[test]
fn retries_an_unchanged_save_only_while_its_base_is_current() {
    let (_directory, editor, target, token) = setup_editing();
    let blank = opened(&editor, target);
    let op_id = OpId::new();
    let retry_unchanged = || {
        let mut req = save_request(target, token, blank.revision_id, blank.content.clone());
        req.op_id = op_id;
        editor.ed_doc_save(req)
    };
    let before = doc_state(&editor, target);
    assert_eq!(retry_unchanged().unwrap().revision_id, blank.revision_id);
    assert_eq!(retry_unchanged().unwrap().revision_id, blank.revision_id);
    assert_eq!(doc_state(&editor, target), before);

    let latest = save(
        &editor,
        target,
        token,
        blank.revision_id,
        text_content("New content"),
    );
    let after = doc_state(&editor, target);
    assert_eq!(retry_unchanged().unwrap_err().code, "conflict.stale");
    assert_eq!(doc_state(&editor, target), after);
    assert_eq!(opened(&editor, target).revision_id, latest);
}

// Nghiệm thu P-A04: lưu và mở lại nguyên Unicode tổ hợp, NFC và NFD cho hai blob.
#[test]
fn round_trips_unicode_without_normalizing() {
    let (directory, editor, target, token) = setup_editing();
    let blank = opened(&editor, target);
    let composed = text_content("Tiếng 👩‍💻");
    let decomposed = text_content("Tie\u{0302}\u{0301}ng 👩‍💻");
    let first_rev = save(&editor, target, token, blank.revision_id, composed.clone());
    assert_eq!(opened(&editor, target).content, composed);
    let second_rev = save(&editor, target, token, first_rev, decomposed.clone());
    assert_ne!(second_rev, first_rev);
    assert_eq!(doc_state(&editor, target).blobs, 3);
    drop(editor);

    let editor = directory.open();
    let reopened = opened(&editor, target);
    assert_eq!(reopened.revision_id, second_rev);
    assert_eq!(reopened.version_id, blank.version_id);
    assert_eq!(reopened.content, decomposed);
    assert_matches_content_schema(&reopened.content);
}

// Nghiệm thu P-A04: hai revision dùng chung blob; đổi thứ tự khóa không tạo revision.
#[test]
fn deduplicates_content_and_preserves_the_revision_on_no_op() {
    let (_directory, editor, target, token) = setup_editing();
    let seed = opened(&editor, target).revision_id;
    let first: Value =
        serde_json::from_str(r#"{"type":"doc","attrs":{"b":2,"a":1},"content":[]}"#).unwrap();
    let reordered: Value =
        serde_json::from_str(r#"{"content":[],"attrs":{"a":1,"b":2},"type":"doc"}"#).unwrap();
    let saved_a = save(&editor, target, token, seed, first.clone());
    let saved_b = save(&editor, target, token, saved_a, text_content("B"));
    let restored_a = save(&editor, target, token, saved_b, first);
    assert_ne!(saved_a, restored_a);
    let before_no_op = doc_state(&editor, target);
    assert_eq!(
        (
            before_no_op.blobs,
            before_no_op.revisions,
            before_no_op.saved_events
        ),
        (3, 4, 3)
    );
    assert_eq!(before_no_op.working, *restored_a.as_bytes());
    assert_eq!(before_no_op.tip, before_no_op.working);
    assert!(before_no_op.is_content_write);
    assert!(before_no_op.last_content_write.is_some());
    let no_op = save(&editor, target, token, restored_a, reordered.clone());
    assert_eq!(no_op, restored_a);
    assert_eq!(doc_state(&editor, target), before_no_op);
    let open = opened(&editor, target);
    assert_eq!(open.content, reordered);
    assert_matches_content_schema(&open.content);
}

// Nghiệm thu P-A04: từ chối expected_rev cũ ngay cả khi nội dung đã khớp đầu mới.
#[test]
fn rejects_a_stale_revision_without_writing() {
    let (_directory, editor, target, token) = setup_editing();
    let initial_rev = opened(&editor, target).revision_id;
    let content = text_content("Nội dung mới");
    let committed = save(&editor, target, token, initial_rev, content.clone());
    let before = doc_state(&editor, target);

    for stale_content in [content.clone(), text_content("Nội dung cũ")] {
        let error = editor
            .ed_doc_save(save_request(target, token, initial_rev, stale_content))
            .unwrap_err();
        assert_eq!(error.code, "conflict.stale");
        assert_eq!(doc_state(&editor, target), before);
    }
    let open = opened(&editor, target);
    assert_eq!(open.revision_id, committed);
    assert_eq!(open.content, content);
}

// Nghiệm thu P-A04: panic sau khi ghi nhưng trước commit giữ đầu, tip, blob và sự kiện trước.
#[test]
fn reopens_the_last_committed_revision_after_a_panic() {
    let (directory, editor, target, token) = setup_editing();
    let initial_rev = opened(&editor, target).revision_id;
    let content = text_content("Đã lưu bền");
    let committed = save(&editor, target, token, initial_rev, content.clone());
    let before = doc_state(&editor, target);
    let pending = save_request(target, token, committed, text_content("Chưa commit"));

    let interrupted = catch_unwind(AssertUnwindSafe(|| {
        editor.vault.write::<()>(DbFile::Workspace, |tx| {
            let uncommitted = editor.save_doc(tx, pending, &[])?.revision_id;
            let event_written: bool = tx.query_row(
                "SELECT EXISTS (SELECT 1 FROM core_events WHERE event_kind = 'doc.saved'
                 AND json_extract(payload, '$.revision_id') = ?1)",
                [uncommitted.to_string()],
                |row| row.get(0),
            )?;
            assert!(event_written);
            assert_eq!(doc_state(&editor, target), before);
            panic!("interrupt after saving");
        })
    }))
    .unwrap_err();
    assert_eq!(
        interrupted.downcast_ref::<&str>(),
        Some(&"interrupt after saving")
    );
    drop(editor);

    let editor = directory.open();
    let open = opened(&editor, target);
    assert_eq!(open.revision_id, committed);
    assert_eq!(open.content, content);
    assert_eq!(doc_state(&editor, target), before);
}

// Nghiệm thu P-A04: nội dung sai schema bị từ chối mà không ghi.
#[test]
fn rejects_nonconforming_content_without_writing() {
    let (_directory, editor, target, token) = setup_editing();
    let initial_rev = opened(&editor, target).revision_id;
    let before = doc_state(&editor, target);
    for content in [
        json!({"content": []}),
        json!({"type":"doc","content":[{"type":"text","text":1}]}),
        json!({"type":"doc","attrs":[]}),
    ] {
        let error = editor
            .ed_doc_save(save_request(target, token, initial_rev, content))
            .unwrap_err();
        assert_eq!(error.code, "input.invalid");
        let fields = error.fields.unwrap();
        assert!(fields.iter().any(|field| field.field == "content"));
        assert_eq!(doc_state(&editor, target), before);
    }
}

// Nghiệm thu P-A04: mỗi không gian chỉ có một khung giữ quyền; mã quyền cũ bị từ chối.
#[test]
fn rejects_other_panes_and_tokens_from_an_earlier_grant() {
    let (_directory, editor, context) = setup();
    let target = create_doc(&editor, context);
    let other = create_doc(&editor, context);
    let token = editor.acquire_edit_rights(target, PANE).unwrap();
    assert!(opened(&editor, target).can_edit);
    assert!(!opened(&editor, other).can_edit);
    for candidate in [target, other] {
        let error = editor
            .acquire_edit_rights(candidate, OTHER_PANE)
            .unwrap_err();
        assert_eq!(error.code, "conflict.edit_rights");
    }

    let initial_rev = opened(&editor, target).revision_id;
    let before = doc_state(&editor, target);
    let mut foreign = save_request(target, token, initial_rev, text_content("Khung khác"));
    foreign.pane_id = OTHER_PANE.to_owned();
    let error = editor.ed_doc_save(foreign).unwrap_err();
    assert_eq!(error.code, "conflict.edit_rights");

    editor.release_edit_rights(token).unwrap();
    let fresh = editor.acquire_edit_rights(target, PANE).unwrap();
    assert_ne!(fresh, token);
    let expired = save_request(target, token, initial_rev, text_content("Quyền cũ"));
    let error = editor.ed_doc_save(expired).unwrap_err();
    assert_eq!(error.code, "conflict.edit_rights");
    assert_eq!(doc_state(&editor, target), before);
}

// Nghiệm thu P-A04: gửi lại op_id đã thành công không ghi thêm revision hay sự kiện.
#[test]
fn retries_a_save_after_a_later_revision_without_writing_again() {
    let (_directory, editor, target, token) = setup_editing();
    let initial_rev = opened(&editor, target).revision_id;
    let content = text_content("A");
    let first = save_request(target, token, initial_rev, content.clone());
    let op_id = first.op_id;
    let written = editor.ed_doc_save(first).unwrap().revision_id;
    let latest = save(&editor, target, token, written, text_content("B"));
    let before = doc_state(&editor, target);
    let mut retry = save_request(target, token, initial_rev, content);
    retry.op_id = op_id;

    assert_eq!(editor.ed_doc_save(retry).unwrap().revision_id, written);
    assert_eq!(opened(&editor, target).revision_id, latest);
    assert_eq!(doc_state(&editor, target), before);
}

// Nghiệm thu P-A04: lưu rồi mở lại cây xuất từ editor P-B04 và giữ nguyên ID đoạn.
#[test]
fn round_trips_the_pb04_editor_tree_and_preserves_block_ids() {
    let (directory, editor, target, token) = setup_editing();
    let initial_rev = opened(&editor, target).revision_id;
    // Kết quả getContent() sau Shift+Enter và gõ tiếp ở đoạn đang in đậm.
    let exported = json!({
        "type": "doc",
        "content": [
            {
                "type": "heading",
                "attrs": {"id": "h-thu", "level": 3},
                "content": [{"type": "text", "text": "Thư gửi Hạnh"}],
            },
            {
                "type": "paragraph",
                "attrs": {"id": "p-gio"},
                "content": [
                    {"type": "text", "marks": [{"type": "bold"}], "text": "Tie\u{0302}\u{0301}ng gió"},
                    {"type": "hardBreak"},
                    {"type": "text", "marks": [{"type": "bold"}], "text": "Gió lại về."},
                ],
            },
            {"type": "sceneBreak"},
            {"type": "paragraph", "attrs": {"id": "p-trong"}},
        ],
    });
    let saved = save(&editor, target, token, initial_rev, exported.clone());
    drop(editor);

    let editor = directory.open();
    let reopened = opened(&editor, target);
    assert_eq!(reopened.revision_id, saved);
    assert_eq!(reopened.content, exported);
    assert_matches_content_schema(&reopened.content);
    let editor_schema: Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../app/src/lib/editor/content-schema.json"
    )))
    .unwrap();
    jsonschema::validator_for(&editor_schema)
        .unwrap()
        .validate(&reopened.content)
        .unwrap();
    let blocks = reopened.content["content"].as_array().unwrap();
    let ids: Vec<_> = blocks
        .iter()
        .filter_map(|block| block["attrs"]["id"].as_str())
        .collect();
    assert_eq!(ids, ["h-thu", "p-gio", "p-trong"]);
}

// Nghiệm thu P-A04: đo vòng lưu/mở chương 20.000 từ mà không áp trần kích thước.
#[test]
fn saves_and_opens_a_twenty_thousand_word_chapter() {
    let (_directory, editor, target, token) = setup_editing();
    let initial_rev = opened(&editor, target).revision_id;
    let paragraphs: Vec<_> = (0..200)
        .map(|index| {
            let words = format!("Chương {} ", index).repeat(50);
            json!({
                "type": "paragraph",
                "attrs": {"id": format!("paragraph-{index}")},
                "content": [{"type": "text", "text": words}],
            })
        })
        .collect();
    let content = json!({"type": "doc", "content": paragraphs});
    let req = save_request(target, token, initial_rev, content.clone());
    let start_save = Instant::now();
    let saved = editor.ed_doc_save(req).unwrap().revision_id;
    let save_elapsed = start_save.elapsed();
    let start_open = Instant::now();
    let open = opened(&editor, target);
    let open_elapsed = start_open.elapsed();
    eprintln!("20,000 words: save {save_elapsed:?}, open {open_elapsed:?}");
    assert_eq!(open.revision_id, saved);
    assert_eq!(open.content, content);
    assert_matches_content_schema(&open.content);
}

// Nghiệm thu P-A59: kho cũ chỉ có ngữ cảnh Truyện, tạo trực tiếp trong giao dịch.
#[test]
fn draft_language_without_library_uses_catalog() {
    let directory = TempDir::new();
    let editor = directory.open();
    editor
        .vault
        .write(DbFile::Workspace, |tx| {
            let story = Uuid::new_v4();
            let context = ContextId::new();
            create_object(tx, story, "story", None, 1)?;
            tx.execute(
                "INSERT INTO scopes (scope_id, scope_kind, created_utc_ms)
                 VALUES (?1, 'story', 1)",
                [story.as_bytes()],
            )?;
            create_object(tx, context.0, "context", Some(story), 1)?;
            tx.execute(
                "INSERT INTO contexts (context_id, scope_id, context_kind, created_utc_ms)
                 VALUES (?1, ?2, 'main', 1)",
                params![context.to_bytes(), story.as_bytes()],
            )?;
            let doc = super::create_doc(
                tx,
                EdDocCreateReq {
                    language_tag: String::new(),
                    ..create_request(context, OpId::new())
                },
            )?;
            let tag: String = tx.query_row(
                "SELECT language_tag FROM docs WHERE doc_id=?1",
                [doc.doc_id.to_bytes()],
                |row| row.get(0),
            )?;
            assert_eq!(tag, "vi");
            Ok(())
        })
        .unwrap();
}
