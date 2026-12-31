//! Nghiệm thu P-G24: đổi ngôn ngữ chỉ chạm đúng ngôn ngữ của tài liệu.
use rusqlite::Transaction;

use super::{
    super::{EdDocLanguageSetReq, EdDocLanguageSetRes, LanguageConflict},
    *,
};
use crate::{
    common::{error::AppError, id::DocId},
    contracts::doc_language::DocLanguageHook,
};

fn request(target: DocTarget, tag: &str) -> EdDocLanguageSetReq {
    EdDocLanguageSetReq {
        op_id: OpId::new(),
        context_id: target.context_id,
        doc_id: target.doc_id,
        language_tag: tag.into(),
    }
}

fn change(editor: &Editor, target: DocTarget, tag: &str) -> Result<EdDocLanguageSetRes, AppError> {
    editor.ed_doc_language_set(request(target, tag), &[])
}

/// Số sự kiện đổi ngôn ngữ và giờ sửa của Doc.
fn writes(editor: &Editor, target: DocTarget) -> (i64, i64) {
    editor
        .vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT (SELECT count(*) FROM core_events
                         WHERE event_kind = 'doc.language_changed' AND object_id = ?1), updated_utc_ms
                 FROM docs WHERE doc_id = ?1",
                [target.doc_id.to_bytes()],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )?)
        })
        .unwrap()
}

fn invalid_at(result: Result<EdDocLanguageSetRes, AppError>) -> String {
    let error = result.unwrap_err();
    assert_eq!(error.code, "input.invalid");
    error.fields.unwrap()[0].field.clone()
}

// Nghiệm thu P-G24 bất biến 1, ca 6: chữ, bản và quyền sửa còn nguyên, lượt lưu sau vẫn chạy.
#[test]
fn unsaved_text_can_still_be_saved_after_the_change() {
    let (_directory, editor, target, token) = setup_editing();
    let first = save(
        &editor,
        target,
        token,
        opened(&editor, target).revision_id,
        text_content("Trước khi đổi"),
    );
    let before = doc_state(&editor, target);

    let res = change(&editor, target, "en").unwrap();
    assert_eq!(
        res,
        EdDocLanguageSetRes::Saved {
            language_tag: "en".into()
        }
    );
    assert_eq!(doc_state(&editor, target), before);
    let reopened = opened(&editor, target);
    assert_eq!(reopened.language_tag, "en");
    assert_eq!(reopened.content, text_content("Trước khi đổi"));

    save(&editor, target, token, first, text_content("Chữ chưa lưu"));
    assert_eq!(
        opened(&editor, target).content,
        text_content("Chữ chưa lưu")
    );
}

// Nghiệm thu P-G24 ca 3: nhận thẻ vùng, từ chối thẻ sai dạng mà không ghi.
#[test]
fn accepts_region_tags_and_refuses_malformed_ones() {
    let (_directory, editor, context) = setup();
    let target = create_doc(&editor, context);
    for tag in ["VI", "vi-VN", "es-419"] {
        change(&editor, target, tag).unwrap();
        assert_eq!(opened(&editor, target).language_tag, tag);
    }
    let before = writes(&editor, target);
    for tag in ["", " ", "tiếng Anh", "e", "en_US", "en-"] {
        assert_eq!(invalid_at(change(&editor, target, tag)), "language_tag");
    }
    assert_eq!(writes(&editor, target), before);
}

// Nghiệm thu P-G24 ca 7: gửi lại và đổi về đúng ngôn ngữ đang có đều không ghi thêm.
#[test]
fn replays_and_unchanged_values_write_nothing() {
    let (_directory, editor, context) = setup();
    let target = create_doc(&editor, context);
    let untouched = writes(&editor, target);
    change(&editor, target, "vi").unwrap();
    assert_eq!(writes(&editor, target), untouched);

    let req = request(target, "en");
    let first = editor.ed_doc_language_set(req.clone(), &[]).unwrap();
    let after = writes(&editor, target);
    assert_eq!(after.0, 1);
    assert_eq!(editor.ed_doc_language_set(req, &[]).unwrap(), first);
    assert_eq!(writes(&editor, target), after);
}

struct Refuses(DocId);

impl DocLanguageHook for Refuses {
    fn conflicts(&self, _: &Transaction<'_>, _: DocId, _: &str) -> Result<Vec<DocId>, AppError> {
        Ok(vec![self.0])
    }
}

// Nghiệm thu P-G24 ca 2: có mô-đun báo vướng thì trả tên Doc và không ghi gì.
#[test]
fn a_module_conflict_leaves_the_doc_unchanged() {
    let (_directory, editor, context) = setup();
    let target = create_doc(&editor, context);
    let before = writes(&editor, target);
    let res = editor
        .ed_doc_language_set(request(target, "en"), &[&Refuses(target.doc_id)])
        .unwrap();
    let conflict = LanguageConflict {
        doc_id: target.doc_id,
        title: "Bản văn".into(),
    };
    assert_eq!(
        res,
        EdDocLanguageSetRes::Blocked {
            docs: vec![conflict]
        }
    );
    assert_eq!(writes(&editor, target), before);
    assert_eq!(opened(&editor, target).language_tag, "vi");
}

// Nghiệm thu P-G24 ca 9: thân ý tưởng và bài của hồ sơ (loại body) không đổi được; Doc lạ báo thiếu.
#[test]
fn bodies_and_unknown_docs_are_refused() {
    let (_directory, editor, context_id) = setup();
    let doc_id = editor
        .ed_doc_create(EdDocCreateReq {
            doc_kind: DocKind::Body,
            ..create_request(context_id, OpId::new())
        })
        .unwrap()
        .doc_id;
    let body = DocTarget { context_id, doc_id };
    assert_eq!(invalid_at(change(&editor, body, "en")), "doc_id");
    let missing = DocTarget {
        context_id,
        doc_id: DocId::new(),
    };
    assert_eq!(
        change(&editor, missing, "en").unwrap_err().code,
        "notfound.object"
    );
}

// Nghiệm thu P-G24 ca 7: kho chỉ đọc từ chối.
#[test]
fn a_read_only_vault_refuses_the_change() {
    let (directory, editor, context) = setup();
    let target = create_doc(&editor, context);
    editor
        .vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO vault_capabilities VALUES ('future.testing','future',1,0,1,'future',1)",
                [],
            )?;
            Ok(())
        })
        .unwrap();
    drop(editor);
    let editor = directory.open();
    let refused = change(&editor, target, "en").unwrap_err();
    assert_eq!(refused.code, "vault.read_only");
}
