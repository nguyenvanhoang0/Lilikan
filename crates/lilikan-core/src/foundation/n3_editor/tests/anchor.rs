use std::num::NonZeroUsize;

use rusqlite::{
    Connection, Transaction,
    hooks::{AuthAction, AuthContext, Authorization, TransactionOperation},
};

use super::*;
use crate::{
    common::{
        breakpoint::{is_breakpoint, with_breakpoints},
        error::AppError,
    },
    foundation::{
        n3_editor::anchor::{self, AnchorBinding, AnchorRange, Attachment, Boundary},
        n4_versions::{find_revision, prune_history, read_content},
    },
};

const OWNER: &str = "m04_tl";
const OTHER: &str = "m02_wiki";
const ROLE: &str = "prose";

fn paragraph(id: &str, text: &str) -> Value {
    json!({
        "type": "paragraph",
        "attrs": { "id": id },
        "content": [{ "type": "text", "text": text }],
    })
}

fn doc(paragraphs: Vec<Value>) -> Value {
    json!({ "type": "doc", "content": paragraphs })
}

fn range(revision_id: Uuid, start: (&str, i64), end: (&str, i64)) -> AnchorRange {
    AnchorRange {
        revision_id,
        start: Boundary {
            paragraph_id: start.0.to_owned(),
            offset: start.1,
        },
        end: Boundary {
            paragraph_id: end.0.to_owned(),
            offset: end.1,
        },
    }
}

fn revisions() -> (TempDir, Editor, DocTarget, Uuid, Uuid) {
    let (directory, editor, target, token) = setup_editing();
    let r3 = save(
        &editor,
        target,
        token,
        opened(&editor, target).revision_id,
        doc(vec![
            paragraph("p7", "012345678901chậu me01234567890"),
            paragraph("p8", "abc"),
        ]),
    );
    let r5 = save(
        &editor,
        target,
        token,
        r3,
        doc(vec![
            paragraph("p7", "01234567890123chậu me"),
            paragraph("p8", "abc"),
            paragraph("p9", "def"),
        ]),
    );
    editor.release_edit_rights(token).unwrap();
    (directory, editor, target, r3, r5)
}

fn create(editor: &Editor, target: DocTarget, range: &AnchorRange) -> Uuid {
    editor
        .vault
        .write(DbFile::Workspace, |tx| {
            anchor::create(tx, target, ROLE, OWNER, range, 1)
        })
        .unwrap()
}

fn current(editor: &Editor, id: Uuid) -> AnchorBinding {
    editor
        .vault
        .read(DbFile::Workspace, |conn| anchor::read_current(conn, id))
        .unwrap()
        .unwrap()
}

fn stored(conn: &Connection) -> rusqlite::Result<(i64, i64, Option<i64>)> {
    conn.query_row(
        "SELECT (SELECT COUNT(*) FROM text_anchors),
                (SELECT COUNT(*) FROM anchor_revisions),
                (SELECT MAX(current_binding_no) FROM text_anchors)",
        [],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    )
}

fn assert_create_rejected(editor: &Editor, target: DocTarget, range: &AnchorRange) {
    editor
        .vault
        .write(DbFile::Workspace, |tx| {
            let before = stored(tx)?;
            assert_eq!(
                anchor::create(tx, target, ROLE, OWNER, range, 1)
                    .unwrap_err()
                    .code,
                "input.invalid"
            );
            assert_eq!(stored(tx)?, before);
            Ok(())
        })
        .unwrap();
}

// Nghiệm thu P-A33, ca 1: tạo đúng lần 1 và giữ vai trò của bên gọi.
#[test]
fn creates_and_reads_exact_binding() {
    let (_directory, editor, target, r3, _) = revisions();
    let first = range(r3, ("p7", 12), ("p7", 19));
    let id = create(&editor, target, &first);
    let binding = current(&editor, id);
    assert_eq!(binding.binding_no, 1);
    assert_eq!(binding.range, first);
    assert_eq!(binding.attachment, Attachment::Exact);
    assert_eq!(binding.boundary_excerpt.as_deref(), Some("chậu me"));
    assert_eq!(binding.target, target);
    assert_eq!(binding.anchor_role, ROLE);
    assert_eq!(binding.owner_part, OWNER);
    editor
        .vault
        .read(DbFile::Workspace, |conn| {
            assert_eq!(stored(conn)?, (1, 1, Some(1)));
            assert_eq!(anchor::read_binding(conn, id, 1)?, Some(binding));
            assert!(anchor::read_binding(conn, id, 2)?.is_none());
            Ok(())
        })
        .unwrap();
}

// Nghiệm thu P-A33, ca 2: ngắt giữa hai câu ghi, rồi thử lại trên cùng neo.
#[test]
fn relinks_atomically_and_preserves_the_original_binding() {
    let (_directory, editor, target, r3, r5) = revisions();
    let id = create(&editor, target, &range(r3, ("p7", 12), ("p7", 19)));
    let first = current(&editor, id);
    let second = range(r5, ("p7", 14), ("p7", 21));
    let point = "n3.anchor.before_current_binding";
    let (result, visits) = with_breakpoints(&[(point, NonZeroUsize::MIN)], || {
        editor.vault.write(DbFile::Workspace, |tx| {
            let error =
                anchor::relink(tx, id, OWNER, &second, Attachment::Relinked, 2).unwrap_err();
            assert!(is_breakpoint(&error, point));
            assert!(!tx.is_autocommit());
            assert_eq!(stored(tx)?, (1, 1, Some(1)));
            assert_eq!(anchor::read_current(tx, id)?.as_ref(), Some(&first));
            Err::<(), _>(error)
        })
    })
    .unwrap();
    assert_eq!(visits[point], 1);
    assert!(is_breakpoint(&result.unwrap_err(), point));

    editor
        .vault
        .read(DbFile::Workspace, |conn| {
            assert_eq!(stored(conn)?, (1, 1, Some(1)));
            assert!(anchor::read_binding(conn, id, 2)?.is_none());
            assert_eq!(anchor::read_binding(conn, id, 1)?.as_ref(), Some(&first));
            Ok(())
        })
        .unwrap();

    let no = editor
        .vault
        .write(DbFile::Workspace, |tx| {
            anchor::relink(tx, id, OWNER, &second, Attachment::Relinked, 3)
        })
        .unwrap();
    assert_eq!(no, 2);
    let binding = current(&editor, id);
    assert_eq!(binding.binding_no, 2);
    assert_eq!(binding.attachment, Attachment::Relinked);
    assert_eq!(binding.range, second);
    assert_eq!(binding.boundary_excerpt.as_deref(), Some("chậu me"));
    editor
        .vault
        .read(DbFile::Workspace, |conn| {
            assert_eq!(stored(conn)?, (1, 2, Some(2)));
            assert_eq!(anchor::read_binding(conn, id, 1)?, Some(first));
            Ok(())
        })
        .unwrap();
}

fn assert_disk_full(
    write: impl FnOnce(&Transaction<'_>, DocTarget, Uuid, &AnchorRange) -> Result<(), AppError>,
) {
    let (_directory, editor, target, token) = setup_editing();
    let r1 = save(
        &editor,
        target,
        token,
        opened(&editor, target).revision_id,
        doc(vec![paragraph("p7", "abc")]),
    );
    let id = create(&editor, target, &range(r1, ("p7", 0), ("p7", 3)));
    let first = current(&editor, id);
    let length = 65_536;
    let r2 = save(
        &editor,
        target,
        token,
        r1,
        doc(vec![paragraph("long", &"x".repeat(length))]),
    );
    let long = range(r2, ("long", 0), ("long", length.try_into().unwrap()));
    let error = editor
        .vault
        .write(DbFile::Workspace, |tx| {
            let pages: i64 = tx.pragma_query_value(None, "page_count", |row| row.get(0))?;
            let maximum: i64 =
                tx.pragma_update_and_check(None, "max_page_count", pages, |row| row.get(0))?;
            assert_eq!(maximum, pages);
            let result = write(tx, target, id, &long);
            assert!(
                tx.is_autocommit(),
                "SQLite must have aborted the transaction"
            );
            result
        })
        .unwrap_err();
    editor
        .vault
        .read(DbFile::Workspace, |conn| {
            assert_eq!(stored(conn)?, (1, 1, Some(1)));
            assert_eq!(anchor::read_current(conn, id)?.as_ref(), Some(&first));
            assert_eq!(anchor::read_binding(conn, id, 1)?.as_ref(), Some(&first));
            assert!(anchor::read_binding(conn, id, 2)?.is_none());
            Ok(())
        })
        .unwrap();
    assert_eq!(error.code, "db.disk_full", "{error:?}");
    assert!(error.retry);
}

// Duyệt P-A33 B1: SQLite tự lùi cả giao dịch khi không còn trang cho lần gắn đầu.
#[test]
fn create_reports_disk_full_without_replacing_the_error() {
    assert_disk_full(|tx, target, _, range| {
        anchor::create(tx, target, ROLE, OWNER, range, 2).map(|_| ())
    });
}

// Duyệt P-A33 B1: lỗi hết chỗ khi thêm lần gắn giữ nguyên con trỏ và lịch sử.
#[test]
fn relink_reports_disk_full_without_replacing_the_error() {
    assert_disk_full(|tx, _, id, range| {
        anchor::relink(tx, id, OWNER, range, Attachment::Relinked, 2).map(|_| ())
    });
}

// Duyệt P-A33 B1: khi SQLite từ chối lùi điểm lưu, phải lùi cả lượt ghi bên gọi.
#[test]
fn failed_savepoint_cleanup_aborts_the_caller_transaction() {
    let (_directory, editor, target, r3, r5) = revisions();
    let original = range(r3, ("p7", 12), ("p7", 19));
    let id = create(&editor, target, &original);
    let first = current(&editor, id);
    let second = range(r5, ("p7", 14), ("p7", 21));
    let point = "n3.anchor.before_current_binding";
    let result = editor.vault.write(DbFile::Workspace, |tx| {
        anchor::create(tx, target, ROLE, OWNER, &original, 2)?;
        tx.authorizer(Some(|context: AuthContext<'_>| match context.action {
            AuthAction::Savepoint {
                operation: TransactionOperation::Rollback,
                savepoint_name: "n3_anchor_write",
            } => Authorization::Deny,
            _ => Authorization::Allow,
        }))?;
        let (result, visits) = with_breakpoints(&[(point, NonZeroUsize::MIN)], || {
            anchor::relink(tx, id, OWNER, &second, Attachment::Relinked, 3)
        })?;
        assert_eq!(visits[point], 1);
        let error = result.unwrap_err();
        assert_eq!(error.code, "db.integrity", "{error:?}");
        assert!(
            tx.is_autocommit(),
            "failed cleanup must roll back the caller"
        );
        Err::<(), _>(error)
    });
    assert_eq!(result.unwrap_err().code, "db.integrity");
    editor
        .vault
        .read(DbFile::Workspace, |conn| {
            assert_eq!(stored(conn)?, (1, 1, Some(1)));
            assert_eq!(anchor::read_current(conn, id)?.as_ref(), Some(&first));
            assert!(anchor::read_binding(conn, id, 2)?.is_none());
            Ok(())
        })
        .unwrap();
}

// Nghiệm thu P-A33, ca 3: thứ tự đoạn tính theo cây của revision.
#[test]
fn rejects_reversed_paragraphs() {
    let (_directory, editor, target, r3, _) = revisions();
    assert_create_rejected(&editor, target, &range(r3, ("p8", 0), ("p7", 1)));
    assert_create_rejected(&editor, target, &range(r3, ("p7", 3), ("p7", 1)));
}

// Nghiệm thu P-A33, ca 4: p9 có ở r5 nhưng không có ở r3.
#[test]
fn rejects_a_paragraph_present_only_in_a_newer_revision() {
    let (_directory, editor, target, r3, r5) = revisions();
    let id = create(&editor, target, &range(r5, ("p9", 0), ("p9", 3)));
    assert_create_rejected(&editor, target, &range(r3, ("p9", 0), ("p9", 3)));
    let before = current(&editor, id);
    editor
        .vault
        .write(DbFile::Workspace, |tx| {
            let error = anchor::relink(
                tx,
                id,
                OWNER,
                &range(r3, ("p9", 0), ("p9", 3)),
                Attachment::Relinked,
                2,
            )
            .unwrap_err();
            assert_eq!(error.code, "input.invalid");
            assert_eq!(stored(tx)?, (1, 1, Some(1)));
            assert_eq!(anchor::read_current(tx, id)?.as_ref(), Some(&before));
            Ok(())
        })
        .unwrap();
}

// Nghiệm thu P-A33, ca 5: biên được chạm cuối đoạn, không được vượt quá.
#[test]
fn validates_offsets_against_scalar_length() {
    let (_directory, editor, target, r3, _) = revisions();
    assert_create_rejected(&editor, target, &range(r3, ("p7", 0), ("p7", 40)));
    assert_create_rejected(&editor, target, &range(r3, ("p7", -1), ("p7", 0)));
    let id = create(&editor, target, &range(r3, ("p7", 29), ("p7", 30)));
    assert_eq!(current(&editor, id).boundary_excerpt.as_deref(), Some("0"));
}

// Nghiệm thu P-A33, ca 6: trích đúng byte, đếm scalar theo từng đoạn.
#[test]
fn extracts_nfd_and_multiblock_text_with_exact_bytes() {
    let (_directory, editor, target, token) = setup_editing();
    let r3 = save(
        &editor,
        target,
        token,
        opened(&editor, target).revision_id,
        doc(vec![
            paragraph("nfd", "a\u{0306}\u{0301}b"),
            paragraph("nfc", "012345678901chậu mai"),
            paragraph("p7", "abc"),
            paragraph("p8", "def"),
        ]),
    );
    for (start, end, excerpt) in [
        (("nfd", 0), ("nfd", 3), "a\u{0306}\u{0301}"),
        (("nfc", 12), ("nfc", 20), "chậu mai"),
        (("p7", 1), ("p8", 2), "bc\nde"),
        (("p7", 1), ("p8", 3), "bc\ndef"),
    ] {
        let id = create(&editor, target, &range(r3, start, end));
        assert_eq!(
            current(&editor, id).boundary_excerpt.unwrap().as_bytes(),
            excerpt.as_bytes()
        );
    }
}

// Nghiệm thu P-A33, ca 7: quyền ghi phụ thuộc phần tạo neo, kể cả đánh dấu mất.
#[test]
fn enforces_owner_and_preserves_role_when_marking_lost() {
    let (_directory, editor, target, r3, r5) = revisions();
    let id = create(&editor, target, &range(r3, ("p7", 12), ("p7", 19)));
    let second = range(r5, ("p7", 14), ("p7", 21));
    editor
        .vault
        .write(DbFile::Workspace, |tx| {
            assert_eq!(
                anchor::relink(tx, id, OTHER, &second, Attachment::Relinked, 2)
                    .unwrap_err()
                    .code,
                "conflict.state"
            );
            assert_eq!(
                anchor::mark_lost(tx, id, OTHER, 2).unwrap_err().code,
                "conflict.state"
            );
            assert_eq!(stored(tx)?, (1, 1, Some(1)));
            let error = anchor::create(tx, target, ROLE, "not_registered", &second, 2).unwrap_err();
            assert_eq!(error.code, "input.invalid");
            assert_eq!(stored(tx)?, (1, 1, Some(1)));
            assert_eq!(
                anchor::relink(tx, id, OWNER, &second, Attachment::Fuzzy, 2)?,
                2
            );
            let before = anchor::read_current(tx, id)?.unwrap();
            assert_eq!(before.attachment, Attachment::Fuzzy);
            assert_eq!(anchor::mark_lost(tx, id, OWNER, 3)?, 3);
            assert_eq!(anchor::read_binding(tx, id, 2)?.as_ref(), Some(&before));
            let after = anchor::read_current(tx, id)?.unwrap();
            assert_eq!(
                after,
                AnchorBinding {
                    binding_no: 3,
                    attachment: Attachment::Lost,
                    ..before
                }
            );
            Ok(())
        })
        .unwrap();
}

// Nghiệm thu P-A33, ca 8: hồi quy, xanh trên DDL cũ.
#[test]
fn caller_can_roll_back_both_rows() {
    let (_directory, editor, target, r3, _) = revisions();
    let abort = editor.vault.write(DbFile::Workspace, |tx| {
        let id = anchor::create(
            tx,
            target,
            ROLE,
            OWNER,
            &range(r3, ("p7", 12), ("p7", 19)),
            1,
        )?;
        assert_eq!(stored(tx)?, (1, 1, Some(1)));
        assert!(anchor::read_binding(tx, id, 1)?.is_some());
        Err::<(), _>(AppError::new("op.cancelled"))
    });
    assert_eq!(abort.unwrap_err().code, "op.cancelled");
    editor
        .vault
        .read(DbFile::Workspace, |conn| {
            assert_eq!(stored(conn)?, (0, 0, None));
            Ok(())
        })
        .unwrap();
}

// Nghiệm thu P-A33, ca 9: hồi quy bảo vệ tham chiếu của N4, kể cả lần gắn cũ.
#[test]
fn pruning_keeps_historical_binding_revision_and_removes_unreferenced_revision() {
    let (_directory, editor, target, token) = setup_editing();
    let old_content = doc(vec![paragraph("p7", "chậu me")]);
    let r3 = save(
        &editor,
        target,
        token,
        opened(&editor, target).revision_id,
        old_content,
    );
    let control = save(
        &editor,
        target,
        token,
        r3,
        doc(vec![paragraph("p7", "control")]),
    );
    let r5 = save(
        &editor,
        target,
        token,
        control,
        doc(vec![paragraph("p7", "chậu mai")]),
    );
    let id = create(&editor, target, &range(r3, ("p7", 0), ("p7", 7)));
    editor
        .vault
        .write(DbFile::Workspace, |tx| {
            anchor::relink(
                tx,
                id,
                OWNER,
                &range(r5, ("p7", 0), ("p7", 8)),
                Attachment::Relinked,
                2,
            )?;
            Ok(())
        })
        .unwrap();
    let saved: i64 = editor
        .vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT saved_utc_ms FROM doc_revisions WHERE revision_id = ?1",
                [r5.as_bytes()],
                |row| row.get(0),
            )?)
        })
        .unwrap();
    let now = saved + 200 * 24 * 60 * 60 * 1_000;
    assert!(prune_history(&editor.vault, now).unwrap().revisions_deleted > 0);
    editor
        .vault
        .read(DbFile::Workspace, |conn| {
            assert!(find_revision(conn, control)?.is_none());
            assert_eq!(
                anchor::read_current(conn, id)?.unwrap().range.revision_id,
                r5
            );
            let first = anchor::read_binding(conn, id, 1)?.unwrap();
            assert_eq!(first.range.revision_id, r3);
            assert_eq!(first.boundary_excerpt.as_deref(), Some("chậu me"));
            let revision = find_revision(conn, first.range.revision_id)?.unwrap();
            assert_eq!(
                read_content(conn, &revision.content_key)?["content"][0]["content"][0]["text"],
                "chậu me"
            );
            Ok(())
        })
        .unwrap();
}

// Ca kề P-A33: ID có thật vẫn bị từ chối nếu revision thuộc Doc hoặc ngữ cảnh khác.
#[test]
fn rejects_revisions_from_a_different_doc_or_context() {
    let (_directory, editor, target, r3, _) = revisions();
    let other_doc = create_doc(&editor, target.context_id);
    let other_token = editor.acquire_edit_rights(other_doc, PANE).unwrap();
    let other_rev = save(
        &editor,
        other_doc,
        other_token,
        opened(&editor, other_doc).revision_id,
        doc(vec![paragraph("p7", "other")]),
    );
    let context = ContextId::new();
    let branch_rev = Uuid::new_v4();
    editor.vault.write(DbFile::Workspace, |tx| {
        create_object(tx, context.0, "context", None, 1)?;
        tx.execute(
            "INSERT INTO contexts (context_id, scope_id, parent_context_id, context_kind, created_utc_ms)
             SELECT ?1, scope_id, context_id, 'branch', 1 FROM contexts WHERE context_id = ?2",
            params![context.to_bytes(), target.context_id.to_bytes()],
        )?;
        tx.execute(
            "INSERT INTO doc_revisions
                (revision_id, doc_id, version_id, context_id, content_key, save_kind, saved_utc_ms, write_seq)
             SELECT ?1, doc_id, version_id, ?2, content_key, 'branch', 1, ?4
             FROM doc_revisions WHERE revision_id = ?3",
            params![branch_rev.as_bytes(), context.to_bytes(), r3.as_bytes(), crate::foundation::n4_versions::next_write_seq(tx)?],
        )?;
        tx.execute(
            "INSERT INTO doc_version_tips (context_id, doc_id, version_id, revision_id)
             SELECT context_id, doc_id, version_id, revision_id
             FROM doc_revisions WHERE revision_id = ?1",
            [branch_rev.as_bytes()],
        )?;
        Ok(())
    }).unwrap();
    assert_create_rejected(&editor, target, &range(other_rev, ("p7", 0), ("p7", 1)));
    assert_create_rejected(&editor, target, &range(branch_rev, ("p7", 0), ("p7", 1)));
    let branch_target = DocTarget {
        context_id: context,
        ..target
    };
    let id = create(
        &editor,
        branch_target,
        &range(branch_rev, ("p7", 0), ("p7", 1)),
    );
    assert_eq!(current(&editor, id).target, branch_target);
}

// Nghiệm thu P-C44 phần 1, ca 8: một hàm đọc các đoạn kèm chữ cho neo, con trỏ và chỗ gợi ý của Wiki. Nút xuống
// dòng là một ký tự, nút lạ không chiếm chỗ, đoạn trong khối lồng vẫn theo thứ tự đọc, đoạn không có ID thì bỏ.
#[test]
fn paragraph_texts_count_characters_like_anchors() {
    let text = |text: &str| json!({"type": "text", "text": text});
    let content = json!({"type": "doc", "content": [
        {"type": "heading", "attrs": {"id": "a"}, "content": [text("Bến "), text("🌊Gió")]},
        {"type": "blockquote", "content": [
            {"type": "paragraph", "attrs": {"id": "b"}, "content": [
                text("một"), {"type": "hardBreak"}, {"type": "image"}, text("hai")
            ]}
        ]},
        {"type": "paragraph", "content": [text("không có ID")]},
        {"type": "paragraph", "attrs": {"id": "c"}}
    ]});
    let found: Vec<_> = super::super::anchor::paragraph_texts(&content).collect();
    let expected = [("a", "Bến 🌊Gió"), ("b", "một\nhai"), ("c", "")];
    assert_eq!(found, expected.map(|(id, text)| (id, text.to_owned())));
}
