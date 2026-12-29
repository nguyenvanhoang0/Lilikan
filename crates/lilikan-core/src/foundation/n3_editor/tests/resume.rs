use super::{
    DbFile, DocKind, DocTarget, EdDocOpenReq, EdDocSaveReq, Editor, OTHER_PANE, OpId, Uuid,
    create_doc, create_request, json, opened, save, save_request, setup, setup_editing,
    text_content,
};
use crate::{
    common::{UtcMs, id::DocId},
    foundation::{
        n1_vault::archive::{ArchiveOperation, archive},
        n3_editor::{
            EdResumeGetReq, EdResumeGetRes, EdResumeSetReq, ResumePoint, ResumeScope, ResumeSource,
        },
    },
};

const SPACE: &str = "writing";

fn position(editor: &Editor, target: DocTarget, offset: u64) -> ResumePoint {
    let current = opened(editor, target);
    ResumePoint {
        target,
        revision_id: current.revision_id,
        version_id: current.version_id,
        caret: Some(json!({
            "paragraph_id": current.content["content"][0]["attrs"]["id"].as_str().unwrap(),
            "offset": offset,
        })),
        scroll_ratio: Some(0.25),
    }
}

fn get(editor: &Editor, scope: ResumeScope) -> EdResumeGetRes {
    get_in_space(editor, SPACE, scope)
}

fn get_in_space(editor: &Editor, workspace_key: &str, scope: ResumeScope) -> EdResumeGetRes {
    editor
        .ed_resume_get(EdResumeGetReq {
            workspace_key: workspace_key.into(),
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

fn open_with_resume(editor: &Editor, target: DocTarget) -> super::EdDocOpenRes {
    editor
        .ed_doc_open(EdDocOpenReq {
            continue_writing: false,
            target,
            pane_id: OTHER_PANE.into(),
            is_main_pane: false,
            workspace_key: Some(SPACE.into()),
        })
        .unwrap()
}

fn assert_caret_schema(caret: &serde_json::Value) {
    let schema: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/sqlite/json/chung.schema.json"
    )))
    .unwrap();
    jsonschema::validator_for(&schema["$defs"]["vi_tri_van_ban"])
        .unwrap()
        .validate(caret)
        .unwrap();
}

// Nghiệm thu P-A09 · A09-1: giữ đoạn trên revision hiện hành và kẹp offset ở đơn vị UTF-16.
#[test]
fn review_resume_rejoins_the_opened_revision_and_clamps_offset_after_reopen() {
    let (directory, editor, target, token) = setup_editing();
    let old = opened(&editor, target);
    let revision = save(
        &editor,
        target,
        token,
        old.revision_id,
        text_content("One two"),
    );
    let point = position(&editor, target, 5);
    assert_eq!(point.revision_id, revision);
    assert_caret_schema(point.caret.as_ref().unwrap());
    let doc = ResumeScope::Doc(target);
    put(&editor, doc, point.clone(), OpId::new());
    put(&editor, ResumeScope::Space, point.clone(), OpId::new());

    let content = text_content("🚀");
    let latest = save(&editor, target, token, point.revision_id, content.clone());
    assert_ne!(latest, point.revision_id);
    drop(editor);

    let editor = directory.open();
    let effective = ResumePoint {
        revision_id: latest,
        caret: Some(json!({ "paragraph_id": "paragraph-1", "offset": 2 })),
        scroll_ratio: None,
        ..point
    };
    for scope in [doc, ResumeScope::Space] {
        let result = get(&editor, scope);
        assert_eq!(result.point.as_ref(), Some(&effective));
        assert!(result.reason.is_none());
        assert_eq!(
            serde_json::to_value(&result).unwrap()["resume_relocated"],
            true
        );
    }
    let opened_with_resume = open_with_resume(&editor, target);
    assert_eq!(opened_with_resume.revision_id, latest);
    assert_eq!(opened_with_resume.version_id, effective.version_id);
    assert_eq!(opened_with_resume.content, content);
    assert_eq!(opened_with_resume.resume.as_ref(), Some(&effective));
    assert_eq!(
        serde_json::to_value(&opened_with_resume).unwrap()["resume_relocated"],
        true
    );
    assert_caret_schema(opened_with_resume.resume.unwrap().caret.as_ref().unwrap());

    let default = get_in_space(&editor, "other-space", doc);
    assert_eq!(
        serde_json::to_value(&default).unwrap()["resume_relocated"],
        false
    );
    let default = default.point.unwrap();
    assert_eq!(default.revision_id, latest);
    assert!(default.caret.is_none());
    assert!(default.scroll_ratio.is_none());

    let token = editor.acquire_edit_rights(target, super::PANE).unwrap();
    let next = save(&editor, target, token, latest, text_content("🚀!"));
    assert_ne!(next, latest);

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

// Nghiệm thu P-A09 · A09-5: gõ và lưu tiếp từ biên ký tự trên revision đã dò.
#[test]
fn review_resume_relocates_to_a_utf16_boundary_and_can_save_the_next_edit() {
    let (_directory, editor, target, token) = setup_editing();
    let initial = opened(&editor, target).revision_id;
    let first = save(&editor, target, token, initial, text_content("x🚀"));
    let scope = ResumeScope::Doc(target);
    put(&editor, scope, position(&editor, target, 1), OpId::new());
    let latest = save(&editor, target, token, first, text_content("🚀"));

    let resolved = get(&editor, scope);
    let reopened = open_with_resume(&editor, target);
    assert!(resolved.resume_relocated);
    assert!(reopened.resume_relocated);
    assert_eq!(reopened.revision_id, latest);
    let point = resolved.point.unwrap();
    assert_eq!(reopened.resume.as_ref(), Some(&point));
    assert_eq!(point.revision_id, latest);
    let caret = point.caret.unwrap();
    assert_caret_schema(&caret);
    let paragraph = &reopened.content["content"][0];
    assert_eq!(caret["paragraph_id"], paragraph["attrs"]["id"]);

    // Editor chèn chữ tại offset UTF-16 của đoạn. Cắt giữa hai surrogate làm chuỗi mất hợp lệ.
    let offset = caret["offset"].as_u64().unwrap() as usize;
    let mut units: Vec<_> = paragraph["content"][0]["text"]
        .as_str()
        .unwrap()
        .encode_utf16()
        .collect();
    units.insert(offset, u16::from(b'Z'));
    let typed =
        String::from_utf16(&units).expect("restored caret must preserve the surrogate pair");
    assert_eq!(offset, 0);
    assert_eq!(typed, "Z🚀");
    let content = text_content(&typed);
    let next = save(
        &editor,
        target,
        token,
        reopened.revision_id,
        content.clone(),
    );
    let reopened = opened(&editor, target);
    assert_ne!(next, latest);
    assert_eq!(reopened.revision_id, next);
    assert_eq!(reopened.content, content);
}

// Nghiệm thu P-A09 · A09-1: mất đoạn cũ thì về đầu revision đang mở.
#[test]
fn review_resume_uses_the_document_start_when_the_paragraph_is_gone() {
    let (_directory, editor, target, token) = setup_editing();
    let initial = opened(&editor, target).revision_id;
    let first = save(&editor, target, token, initial, text_content("One"));
    put(
        &editor,
        ResumeScope::Doc(target),
        position(&editor, target, 1),
        OpId::new(),
    );
    let mut content = text_content("Two");
    content["content"][0]["attrs"]["id"] = json!("paragraph-2");
    let latest = save(&editor, target, token, first, content.clone());

    let opened = open_with_resume(&editor, target);
    assert_eq!(opened.revision_id, latest);
    assert_eq!(opened.content, content);
    let resume = opened.resume.as_ref().unwrap();
    assert_eq!(resume.revision_id, opened.revision_id);
    assert_eq!(resume.version_id, opened.version_id);
    assert!(resume.caret.is_none());
    assert!(resume.scroll_ratio.is_none());
    assert_eq!(
        serde_json::to_value(&opened).unwrap()["resume_relocated"],
        true
    );
}

#[test]
fn retry_preserves_resume_row_and_invalid_revision_cannot_replace_it() {
    let (_directory, editor, context) = setup();
    let target = create_doc(&editor, context);
    let point = position(&editor, target, 0);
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
    let unchanged = get(&editor, ResumeScope::Space);
    assert_eq!(
        serde_json::to_value(&unchanged).unwrap()["resume_relocated"],
        false
    );
    assert_eq!(unchanged.point, Some(point));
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
    assert!(current.point.is_none());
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
            continue_writing: false,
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
            continue_writing: false,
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

fn record_main_open(editor: &Editor, target: DocTarget, now: UtcMs) {
    editor
        .vault
        .write(DbFile::Workspace, |tx| {
            crate::foundation::n3_editor::resume::record_open(tx, target, now)
        })
        .unwrap();
}

// Nghiệm thu P-A09 · A09-Q2: dự phòng đọc khung chính của không gian và tab đang hoạt động.
#[test]
fn review_space_falls_back_to_the_main_pane_of_its_active_tab() {
    let (_directory, editor, context) = setup();
    let inactive = create_doc(&editor, context);
    let active = create_doc(&editor, context);
    let other_space = create_doc(&editor, context);
    let other_key = "research";
    editor
        .vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
            "INSERT INTO local_workspace_tabs (workspace_key, tab_no, name, layout_code, is_active)
             VALUES (?1, 1, 'Old', '', 0), (?1, 2, 'Current', '', 1)",
            [SPACE],
        )?;
            for (key, pane, tab, role, target) in [
                (SPACE, "inactive", Some(1), "main", inactive),
                (SPACE, "active", Some(2), "main", active),
                (SPACE, "side", Some(2), "side", other_space),
                (other_key, "main", None, "main", other_space),
            ] {
                tx.execute(
                    "INSERT INTO local_panes
                 (workspace_key, pane_id, tab_no, pane_role, target_kind, target_id, context_id)
                 VALUES (?1, ?2, ?3, ?4, 'doc', ?5, ?6)",
                    rusqlite::params![
                        key,
                        pane,
                        tab,
                        role,
                        target.doc_id.to_bytes(),
                        target.context_id.to_bytes(),
                    ],
                )?;
            }
            Ok(())
        })
        .unwrap();
    record_main_open(&editor, active, 1);
    record_main_open(&editor, other_space, 2);
    let writing = get(&editor, ResumeScope::Space);
    assert_eq!(writing.recent[0].target, other_space);
    assert_eq!(writing.point.unwrap().target, active);
    let research = get_in_space(&editor, other_key, ResumeScope::Space);
    assert_eq!(research.point.unwrap().target, other_space);
    let empty = get_in_space(&editor, "empty", ResumeScope::Space);
    assert!(empty.point.is_none());
    assert!(empty.reason.is_none());
}

// Nghiệm thu P-A09 · A09-4: UTC lùi không đảo thứ tự lượt mở đã commit.
#[test]
fn review_recent_follows_open_order_when_the_clock_moves_back() {
    let (directory, editor, context) = setup();
    let first = create_doc(&editor, context);
    let second = create_doc(&editor, context);
    let first_utc = 2_000_000_002_000;
    let second_utc = 1_999_999_999_000;
    record_main_open(&editor, first, first_utc);
    record_main_open(&editor, second, second_utc);
    drop(editor);

    let editor = directory.open();
    let recent = get(&editor, ResumeScope::Space).recent;
    assert_eq!(
        recent
            .iter()
            .map(|row| (row.target, row.last_opened_utc_ms))
            .collect::<Vec<_>>(),
        [(second, second_utc), (first, first_utc)]
    );
}

// Nghiệm thu P-A09 · A09-4: trùng UTC và mở lại vẫn xếp đúng lượt mới nhất.
#[test]
fn review_recent_follows_open_order_at_equal_utc_and_moves_reopened_docs() {
    let (_directory, editor, context) = setup();
    let mut targets = [create_doc(&editor, context), create_doc(&editor, context)];
    targets.sort_by_key(|target| target.doc_id);
    let [first, second] = targets;
    for target in targets {
        record_main_open(&editor, target, 1);
    }
    let recent = get(&editor, ResumeScope::Space).recent;
    assert_eq!((recent[0].target, recent[1].target), (second, first));

    record_main_open(&editor, first, 1);
    let recent = get(&editor, ResumeScope::Space).recent;
    assert_eq!(
        recent
            .iter()
            .map(|row| (row.target, row.open_count))
            .collect::<Vec<_>>(),
        [(first, 2), (second, 1)]
    );
    assert!(recent.iter().all(|row| row.last_opened_utc_ms == 1));
}

fn open_main(editor: &Editor, target: DocTarget) {
    editor
        .ed_doc_open(EdDocOpenReq {
            continue_writing: false,
            target,
            pane_id: "main".into(),
            is_main_pane: true,
            workspace_key: Some(SPACE.into()),
        })
        .unwrap();
}

// Nghiệm thu P-B12: mở rồi đổi Doc ở khung chính ghi `local_panes`; không gian thiếu điểm thì
// Viết tiếp mở Doc khung chính đang giữ và báo nguồn dự phòng.
#[test]
fn main_pane_opens_feed_the_space_fallback_with_its_source() {
    let (_directory, editor, context) = setup();
    let first = create_doc(&editor, context);
    let second = create_doc(&editor, context);
    open_main(&editor, first);
    open_main(&editor, second);
    // Lượt mở ở khung khác không đổi Doc dự phòng.
    open_with_resume(&editor, first);
    let panes: i64 = editor
        .vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT COUNT(*) FROM local_panes WHERE workspace_key = ?1",
                [SPACE],
                |row| row.get(0),
            )?)
        })
        .unwrap();
    assert_eq!(panes, 1);
    let fallback = get(&editor, ResumeScope::Space);
    assert_eq!(fallback.point.unwrap().target, second);
    assert_eq!(fallback.point_source, Some(ResumeSource::MainPane));
    assert!(fallback.reason.is_none());

    put(
        &editor,
        ResumeScope::Space,
        position(&editor, first, 0),
        OpId::new(),
    );
    let saved = get(&editor, ResumeScope::Space);
    assert_eq!(saved.point.unwrap().target, first);
    assert_eq!(saved.point_source, Some(ResumeSource::SavedPoint));
    let doc = get(&editor, ResumeScope::Doc(second));
    assert_eq!(doc.point_source, Some(ResumeSource::SavedPoint));
    let empty = get_in_space(&editor, "empty", ResumeScope::Space);
    assert_eq!(empty.point_source, None);
}

// Nghiệm thu P-K07 ca 7: bài của hồ sơ mở ở khung chính không thay Chương đang viết.
#[test]
fn body_docs_never_replace_the_chapter_to_resume() {
    let (_directory, editor, context) = setup();
    let chapter = create_doc(&editor, context);
    let body = {
        let mut req = create_request(context, OpId::new());
        req.doc_kind = DocKind::Body;
        let doc_id = editor.ed_doc_create(req).unwrap().doc_id;
        DocTarget {
            context_id: context,
            doc_id,
        }
    };
    open_main(&editor, chapter);
    open_main(&editor, body);
    let token = editor.acquire_edit_rights(body, "main").unwrap();
    let revision = open_with_resume(&editor, body).revision_id;
    editor
        .ed_doc_save(EdDocSaveReq {
            pane_id: "main".into(),
            ..save_request(body, token, revision, text_content("Ông Sáu ít nói"))
        })
        .unwrap();
    let fallback = get(&editor, ResumeScope::Space);
    assert_eq!(fallback.point.unwrap().target, chapter);
    assert_eq!(fallback.point_source, Some(ResumeSource::MainPane));
    assert_eq!(fallback.recent.len(), 1);
    assert_eq!(fallback.recent[0].target, chapter);

    let written = position(&editor, chapter, 0);
    put(&editor, ResumeScope::Space, written, OpId::new());
    let caret = position(&editor, body, 3);
    put(&editor, ResumeScope::Space, caret.clone(), OpId::new());
    put(&editor, ResumeScope::Doc(body), caret.clone(), OpId::new());
    let space = get(&editor, ResumeScope::Space);
    assert_eq!(space.point.unwrap().target, chapter);
    assert_eq!(space.point_source, Some(ResumeSource::SavedPoint));
    assert_eq!(space.recent.len(), 1);
    // Điểm cấp Doc vẫn ghi, để mở lại bài đúng con trỏ.
    assert_eq!(get(&editor, ResumeScope::Doc(body)).point, Some(caret));
}

// P-B12: bộ nối bộ ghi phiên đọc Thư viện, Truyện và Quyển chứa Doc.
#[test]
fn doc_scope_names_the_library_of_a_library_doc() {
    let (_directory, editor, context) = setup();
    let target = create_doc(&editor, context);
    let scope = editor.doc_scope(target).unwrap();
    assert!(scope.library_id.is_some());
    assert_eq!(editor.library_scope().unwrap(), scope.library_id);
    assert_eq!(scope.story_id, None);
    assert_eq!(scope.volume_id, None);
    let missing = DocTarget {
        context_id: context,
        doc_id: DocId::new(),
    };
    assert_eq!(
        editor.doc_scope(missing).unwrap_err().code,
        "notfound.object"
    );
}

// Duyệt #86 C4: điểm cấp không gian đã Lưu trữ không che Doc dự phòng hợp lệ ở khung chính; lý do
// của điểm được giữ (A09-Q2).
#[test]
fn review_an_archived_space_point_falls_back_to_the_main_pane() {
    let (_directory, editor, context) = setup();
    let saved = create_doc(&editor, context);
    let fallback = create_doc(&editor, context);
    put(
        &editor,
        ResumeScope::Space,
        position(&editor, saved, 0),
        OpId::new(),
    );
    open_main(&editor, fallback);
    editor
        .vault
        .write(DbFile::Workspace, |tx| {
            archive(
                tx,
                &ArchiveOperation {
                    op_id: OpId::new(),
                    root_object_id: saved.doc_id.0,
                    reason: None,
                    now: 1,
                },
                &[],
            )
        })
        .unwrap();
    let resume = get(&editor, ResumeScope::Space);
    assert_eq!(resume.point.unwrap().target, fallback);
    assert_eq!(resume.point_source, Some(ResumeSource::MainPane));
    assert_eq!(resume.reason.unwrap().code, "notfound.archived");
    // Phạm vi Doc không có đường dự phòng: vẫn trả rỗng kèm lý do.
    let doc = get(&editor, ResumeScope::Doc(saved));
    assert!(doc.point.is_none());
    assert_eq!(doc.reason.unwrap().code, "notfound.archived");
}
