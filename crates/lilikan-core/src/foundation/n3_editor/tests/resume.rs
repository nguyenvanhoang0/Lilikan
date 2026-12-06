use super::{
    DbFile, DocTarget, EdDocOpenReq, Editor, OTHER_PANE, OpId, Uuid, create_doc, json, opened,
    save, setup, setup_editing, text_content,
};
use crate::{
    common::id::DocId,
    foundation::{
        n1_vault::archive::{ArchiveOperation, archive},
        n3_editor::{EdResumeGetReq, EdResumeGetRes, EdResumeSetReq, ResumePoint, ResumeScope},
    },
};

const SPACE: &str = "writing";

fn position(editor: &Editor, target: DocTarget) -> ResumePoint {
    let current = opened(editor, target);
    ResumePoint {
        target,
        revision_id: current.revision_id,
        version_id: current.version_id,
        caret: Some(json!({ "offset": 1 })),
        scroll_ratio: Some(0.25),
    }
}

fn get(editor: &Editor, scope: ResumeScope) -> EdResumeGetRes {
    editor
        .ed_resume_get(EdResumeGetReq {
            workspace_key: SPACE.into(),
            scope,
        })
        .unwrap()
}

fn put(editor: &Editor, scope: ResumeScope, point: ResumePoint, op_id: OpId) {
    let result = editor
        .ed_resume_set(EdResumeSetReq {
            op_id,
            workspace_key: SPACE.into(),
            scope,
            point: point.clone(),
        })
        .unwrap();
    assert_eq!(result.point, point);
}

// Nghiệm thu P-A09: mở lại vẫn trả đúng revision đã lưu, cả khi đã có revision mới hơn.
#[test]
fn restores_saved_revision_and_position_across_workspace_reopen() {
    let (directory, editor, target, token) = setup_editing();
    let old = opened(&editor, target);
    let revision = save(&editor, target, token, old.revision_id, text_content("One"));
    let point = position(&editor, target);
    assert_eq!(point.revision_id, revision);
    let doc = ResumeScope::Doc(target);
    put(&editor, doc, point.clone(), OpId::new());
    put(&editor, ResumeScope::Space, point.clone(), OpId::new());
    let latest = save(
        &editor,
        target,
        token,
        point.revision_id,
        text_content("Two"),
    );
    assert_ne!(latest, point.revision_id);
    drop(editor);

    let editor = directory.open();
    for scope in [doc, ResumeScope::Space] {
        let result = get(&editor, scope);
        assert_eq!(result.point.as_ref(), Some(&point));
        assert!(result.reason.is_none());
    }
    let opened_with_resume = editor
        .ed_doc_open(EdDocOpenReq {
            target,
            pane_id: OTHER_PANE.into(),
            is_main_pane: false,
            workspace_key: Some(SPACE.into()),
        })
        .unwrap();
    assert_eq!(opened_with_resume.revision_id, latest);
    assert_eq!(opened_with_resume.resume, Some(point.clone()));

    let default = editor
        .ed_resume_get(EdResumeGetReq {
            workspace_key: "other-space".into(),
            scope: doc,
        })
        .unwrap()
        .point
        .unwrap();
    assert_eq!(default.revision_id, latest);
    assert!(default.caret.is_none());
    assert!(default.scroll_ratio.is_none());

    editor
        .vault
        .write(DbFile::Workspace, |tx| {
            archive(
                tx,
                &ArchiveOperation {
                    op_id: OpId::new(),
                    root_object_id: target.doc_id.0,
                    reason: None,
                    now: 1,
                },
                &[],
            )
        })
        .unwrap();
    for scope in [doc, ResumeScope::Space] {
        let archived = get(&editor, scope);
        assert!(archived.point.is_none());
        assert_eq!(archived.reason.unwrap().code, "notfound.archived");
        assert!(archived.recent.is_empty());
    }
}

#[test]
fn retry_preserves_resume_row_and_invalid_revision_cannot_replace_it() {
    let (_directory, editor, context) = setup();
    let target = create_doc(&editor, context);
    let point = position(&editor, target);
    let op_id = OpId::new();
    put(&editor, ResumeScope::Space, point.clone(), op_id);
    editor
        .vault
        .write(DbFile::Workspace, |tx| {
            tx.execute("UPDATE local_resume_points SET updated_utc_ms = 1", [])?;
            Ok(())
        })
        .unwrap();
    put(&editor, ResumeScope::Space, point.clone(), op_id);
    let error = editor
        .ed_resume_set(EdResumeSetReq {
            op_id: OpId::new(),
            workspace_key: SPACE.into(),
            scope: ResumeScope::Space,
            point: ResumePoint {
                revision_id: Uuid::new_v4(),
                ..point.clone()
            },
        })
        .unwrap_err();
    assert_eq!(error.code, "input.invalid");
    assert_eq!(get(&editor, ResumeScope::Space).point, Some(point));
    editor
        .vault
        .read(DbFile::Workspace, |tx| {
            let state: (i64, i64) = tx.query_row(
                "SELECT count(*), min(updated_utc_ms) FROM local_resume_points",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )?;
            assert_eq!(state, (1, 1));
            Ok(())
        })
        .unwrap();
}

// Nghiệm thu P-A09: chỉ lượt mở thành công ở khung chính làm đổi Mở gần nhất.
#[test]
fn recent_orders_main_opens_and_ignores_reference_or_failed_opens() {
    let (_directory, editor, context) = setup();
    let first = create_doc(&editor, context);
    let second = create_doc(&editor, context);
    let side = create_doc(&editor, context);
    let age_recent = || {
        editor
            .vault
            .write(DbFile::Workspace, |tx| {
                tx.execute("UPDATE local_doc_opens SET last_opened_utc_ms = 1", [])?;
                Ok(())
            })
            .unwrap()
    };

    opened(&editor, first);
    age_recent();
    opened(&editor, second);
    let current = get(&editor, ResumeScope::Space);
    assert_eq!(current.point.unwrap().target, second);
    assert_eq!(
        current
            .recent
            .iter()
            .map(|row| row.target)
            .collect::<Vec<_>>(),
        [second, first]
    );

    editor
        .ed_doc_open(EdDocOpenReq {
            target: side,
            pane_id: OTHER_PANE.into(),
            is_main_pane: false,
            workspace_key: None,
        })
        .unwrap();
    let unknown = DocTarget {
        context_id: context,
        doc_id: DocId::new(),
    };
    let error = editor
        .ed_doc_open(EdDocOpenReq {
            target: unknown,
            pane_id: super::PANE.into(),
            is_main_pane: true,
            workspace_key: None,
        })
        .unwrap_err();
    assert_eq!(error.code, "notfound.object");
    assert_eq!(get(&editor, ResumeScope::Space).recent, current.recent);

    age_recent();
    opened(&editor, first);
    let recent = get(&editor, ResumeScope::Space).recent;
    assert_eq!(
        recent
            .iter()
            .map(|row| (row.target, row.open_count))
            .collect::<Vec<_>>(),
        [(first, 2), (second, 1)]
    );
}
