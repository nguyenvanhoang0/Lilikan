use rusqlite::params;
use serde_json::{Value, json};
use uuid::Uuid;

use super::{PANE, create_request, doc_state, opened, save, setup, text_content};
use crate::{
    common::{
        clock::{Clock, SystemClock},
        id::{ContextId, OpId},
    },
    foundation::{
        n1_vault::{object_registry::create_object, storage::DbFile},
        n3_editor::{DocTarget, EdDocCreateReq, Editor},
        n4_versions::prune_history,
    },
};

fn unnamed(context_id: ContextId) -> EdDocCreateReq {
    EdDocCreateReq {
        title: String::new(),
        ..create_request(context_id, OpId::new())
    }
}

fn blank_paragraph() -> Value {
    json!({"type":"doc","content":[{"type":"paragraph","attrs":{"id":"paragraph-1"}}]})
}

fn doc_creations(editor: &Editor) -> (i64, i64) {
    editor
        .vault
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT (SELECT COUNT(*) FROM docs),
                        (SELECT COUNT(*) FROM core_events WHERE event_kind = 'doc.created')",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )?)
        })
        .unwrap()
}

// Nghiệm thu P-A29: ca 10 nhận Bản thảo độc lập, giữ nguyên các revision.
#[test]
fn reuses_untouched_draft_without_a_revision_or_new_doc() {
    let (_directory, editor, context_id) = setup();
    let doc_id = editor.ed_doc_create(unnamed(context_id)).unwrap().doc_id;
    let target = DocTarget { context_id, doc_id };
    let before = doc_state(&editor, target);
    let before_creations = doc_creations(&editor);
    let result = editor.ed_doc_create(unnamed(context_id)).unwrap();

    assert_eq!(doc_creations(&editor), before_creations);
    assert_eq!(doc_state(&editor, target), before);
    assert_eq!(result.doc_id, doc_id);
    assert_eq!(serde_json::to_value(result).unwrap()["reused"], true);
}

fn write_and_erase(editor: &Editor, target: DocTarget) -> (Uuid, Uuid) {
    let edit_token = editor.acquire_edit_rights(target, PANE).unwrap();
    let first = opened(editor, target).revision_id;
    let written = save(editor, target, edit_token, first, text_content("a"));
    let erased = save(editor, target, edit_token, written, blank_paragraph());
    assert_ne!(first, written);
    assert_ne!(written, erased);
    assert_eq!(opened(editor, target).content, blank_paragraph());
    (written, erased)
}

// Nghiệm thu P-A29: ca 11 hồi quy, xanh trên mã cũ sau khi đã lưu chữ rồi xóa hết.
#[test]
fn rejects_draft_with_text_in_an_old_revision() {
    let (_directory, editor, context_id) = setup();
    let doc_id = editor.ed_doc_create(unnamed(context_id)).unwrap().doc_id;
    let target = DocTarget { context_id, doc_id };
    write_and_erase(&editor, target);
    assert_ne!(
        editor.ed_doc_create(unnamed(context_id)).unwrap().doc_id,
        doc_id
    );
}

// Nghiệm thu P-A29: ca 12 mọi mốc toàn khoảng trắng, kể cả khoảng trắng không ngắt.
#[test]
fn reuses_draft_after_whitespace_only_writes() {
    let (_directory, editor, context_id) = setup();
    let doc_id = editor.ed_doc_create(unnamed(context_id)).unwrap().doc_id;
    let target = DocTarget { context_id, doc_id };
    let edit_token = editor.acquire_edit_rights(target, PANE).unwrap();
    let first = opened(&editor, target).revision_id;
    let spaces = save(&editor, target, edit_token, first, text_content("  "));
    let nbsp = save(
        &editor,
        target,
        edit_token,
        spaces,
        text_content("\u{a0}\u{202f}\u{2007}"),
    );
    assert_ne!(spaces, first);
    assert_ne!(nbsp, spaces);
    let result = editor.ed_doc_create(unnamed(context_id)).unwrap();
    assert_eq!(result.doc_id, doc_id);
    assert_eq!(serde_json::to_value(result).unwrap()["reused"], true);
}

// Nghiệm thu P-A29: duyệt vòng 1 B1, lưu ngắt mềm trắng và giữ dấu mốc từng có chữ.
#[test]
fn saved_soft_break_reopens_draft_only_while_history_is_blank() {
    let (_directory, editor, context_id) = setup();
    let doc_id = editor.ed_doc_create(unnamed(context_id)).unwrap().doc_id;
    let target = DocTarget { context_id, doc_id };
    let token = editor.acquire_edit_rights(target, PANE).unwrap();
    let first = opened(&editor, target).revision_id;
    let mut content = blank_paragraph();
    content["content"][0]["content"] = json!([{"type": "hardBreak"}]);
    let soft_break = save(&editor, target, token, first, content.clone());
    assert_ne!(soft_break, first);
    assert_eq!(opened(&editor, target).content, content);
    let reused = editor.ed_doc_create(unnamed(context_id)).unwrap();
    assert_eq!(doc_creations(&editor), (1, 1));
    assert_eq!(reused.doc_id, doc_id);
    assert!(reused.reused);

    content["content"][0]["content"] = json!([
        {"type": "text", "text": " \u{a0}"}, {"type": "hardBreak"},
        {"type": "text", "text": "\u{202f}"}
    ]);
    let spaces = save(&editor, target, token, soft_break, content.clone());
    assert_eq!(
        editor.ed_doc_create(unnamed(context_id)).unwrap().doc_id,
        doc_id
    );
    let written = save(&editor, target, token, spaces, text_content("a"));
    save(&editor, target, token, written, content);
    let next = editor.ed_doc_create(unnamed(context_id)).unwrap();
    assert_ne!(next.doc_id, doc_id);
    assert!(!next.reused);
}

// Nghiệm thu P-A29: ca 13 hồi quy, xanh trên mã cũ với từng ghi chú, neo, ghim, phiên bản và Lưu trữ.
#[test]
fn rejects_each_nonempty_draft_reference() {
    for change in [
        "note",
        "anchor",
        "pin",
        "version",
        "archived",
        "module_reference",
    ] {
        let (_directory, editor, context_id) = setup();
        let doc_id = editor.ed_doc_create(unnamed(context_id)).unwrap().doc_id;
        let target = DocTarget { context_id, doc_id };
        let rev = opened(&editor, target).revision_id;
        editor.vault.write(DbFile::Workspace, |tx| {
            let extra = Uuid::new_v4();
            match change {
                "note" => {
                    tx.execute("INSERT INTO doc_notes (note_id, doc_id, context_id, body, created_utc_ms, updated_utc_ms)
                                VALUES (?1, ?2, ?3, 'Ghi chú', 11, 11)", params![extra.as_bytes(), doc_id.to_bytes(), context_id.to_bytes()])?;
                }
                "anchor" => {
                    tx.execute("INSERT INTO text_anchors (anchor_id, doc_id, context_id, anchor_role, owner_part, created_utc_ms)
                                VALUES (?1, ?2, ?3, 'note', 'n3', 11)", params![extra.as_bytes(), doc_id.to_bytes(), context_id.to_bytes()])?;
                }
                "pin" => {
                    tx.execute("INSERT INTO doc_pins (revision_id, reason_code, reason_part, pinned_utc_ms)
                                VALUES (?1, 'author_pin', 'n4', 11)", [rev.as_bytes()])?;
                }
                "version" => {
                    let scope: [u8; 16] = tx.query_row("SELECT scope_id FROM contexts WHERE context_id = ?1", [context_id.to_bytes()], |row| row.get(0))?;
                    create_object(tx, extra, "doc_version", Some(Uuid::from_bytes(scope)), 11)?;
                    tx.execute("INSERT INTO doc_versions (version_id, doc_id, version_no, created_utc_ms)
                                VALUES (?1, ?2, 2, 11)", params![extra.as_bytes(), doc_id.to_bytes()])?;
                }
                "archived" => {
                    use crate::foundation::n1_vault::archive::{ArchiveOperation, archive};
                    archive(tx, &ArchiveOperation { op_id: OpId::new(), root_object_id: doc_id.0, reason: None, now: 11 }, &[])?;
                }
                "module_reference" => {
                    let scope: [u8; 16] = tx.query_row("SELECT scope_id FROM contexts WHERE context_id = ?1", [context_id.to_bytes()], |row| row.get(0))?;
                    create_object(tx, extra, "idea", Some(Uuid::from_bytes(scope)), 11)?;
                    tx.execute("INSERT INTO ideas (idea_id, title, body_doc_id, created_utc_ms, updated_utc_ms)
                                VALUES (?1, 'Ý tưởng', ?2, 11, 11)", params![extra.as_bytes(), doc_id.to_bytes()])?;
                }
                _ => unreachable!(),
            }
            Ok(())
        }).unwrap();
        assert_ne!(
            editor.ed_doc_create(unnamed(context_id)).unwrap().doc_id,
            doc_id,
            "{change}"
        );
    }
}

// Nghiệm thu P-A29: ca 25 hồi quy, xanh trên mã cũ. Tạo mới khi không còn cha của mốc trắng.
#[test]
fn rejects_draft_with_a_pruned_parent_revision() {
    for keep_initial in [true, false] {
        let (_directory, editor, context_id) = setup();
        let doc_id = editor.ed_doc_create(unnamed(context_id)).unwrap().doc_id;
        let target = DocTarget { context_id, doc_id };
        let initial = opened(&editor, target).revision_id;
        let (written, erased) = write_and_erase(&editor, target);
        let after_retention =
            SystemClock::default().utc_now_ms().unwrap() + 2 * 24 * 60 * 60 * 1000;
        assert_eq!(
            prune_history(&editor.vault, after_retention)
                .unwrap()
                .revisions_deleted,
            1
        );
        let initial_link = (*initial.as_bytes(), None);
        let last_link = (*erased.as_bytes(), Some(*written.as_bytes()));
        assert_eq!(
            retained_parent_links(&editor, target),
            [initial_link, last_link]
        );

        if !keep_initial {
            // N4 giữ mốc tạo loại manual. Dữ liệu thử này dựng riêng ảnh chụp hợp lệ chỉ còn mốc cuối.
            editor
                .vault
                .write(DbFile::Workspace, |tx| {
                    assert_eq!(
                        tx.execute(
                            "DELETE FROM doc_revisions WHERE revision_id = ?1",
                            [initial.as_bytes()]
                        )?,
                        1
                    );
                    Ok(())
                })
                .unwrap();
            assert_eq!(retained_parent_links(&editor, target), [last_link]);
        }
        assert_eq!(opened(&editor, target).content, blank_paragraph());
        let request = unnamed(context_id);
        let expected = request.op_id.0;
        let created = editor.ed_doc_create(request).unwrap();
        assert_eq!(created.doc_id.0, expected);
        assert_eq!(doc_creations(&editor), (2, 2));
    }
}

fn retained_parent_links(editor: &Editor, target: DocTarget) -> Vec<([u8; 16], Option<[u8; 16]>)> {
    editor.vault.read(DbFile::Workspace, |db| {
        let mut stmt = db.prepare(
            "SELECT revision_id, parent_revision_id FROM doc_revisions WHERE doc_id = ?1 ORDER BY rowid",
        )?;
        let rows = stmt.query_map([target.doc_id.to_bytes()], |row| Ok((row.get(0)?, row.get(1)?)))?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }).unwrap()
}

// Nghiệm thu P-A29: ca 22, gửi lại lượt tạo Bản thảo sau khi đổi tên và ngôn ngữ.
#[test]
fn replays_draft_creation_after_its_title_and_language_changed() {
    let (_directory, editor, context_id) = setup();
    let op_id = OpId::new();
    let request = || EdDocCreateReq {
        title: String::new(),
        ..create_request(context_id, op_id)
    };
    let first = editor.ed_doc_create(request()).unwrap();
    editor
        .vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE docs SET title = 'Bản thảo', language_tag = 'en' WHERE doc_id = ?1",
                [first.doc_id.to_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let second = editor.ed_doc_create(request()).unwrap();
    assert_eq!(second, first);
    assert_eq!(doc_creations(&editor), (1, 1));
    assert_eq!(serde_json::to_value(second).unwrap()["reused"], false);
}
