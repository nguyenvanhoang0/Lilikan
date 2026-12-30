use super::*;
use crate::{
    common::id::{ContextId, DocId},
    foundation::{n3_editor::*, n5_search::*},
};

mod draft_move;

fn draft(
    v: &Vault,
    context_id: ContextId,
    volume_id: Option<VolumeId>,
    title: &str,
    doc_kind: DocKind,
) -> DocId {
    Editor::new(v.clone())
        .ed_doc_create(EdDocCreateReq {
            op_id: OpId::new(),
            context_id,
            volume_id,
            title: title.into(),
            doc_kind,
            language_tag: "vi".into(),
        })
        .unwrap()
        .doc_id
}

fn library(v: &Vault) -> ContextId {
    v.read(DbFile::Workspace, |db| {
        Ok(db.query_row(
            "SELECT context_id FROM contexts WHERE context_kind='library'",
            [],
            |r| r.get(0).map(ContextId::from_bytes),
        )?)
    })
    .unwrap()
}

fn setup() -> (TestVault, StoryId, LibDraftToChapterReq) {
    let t = TestVault::new();
    let v = t.vault();
    let s = story(v);
    let context_id = lib_story_get(v, LibStoryGetReq { story_id: s })
        .unwrap()
        .context_id;
    let first = volume(v, s);
    chapter(v, s, Some(first));
    let volume_id = Some(volume(v, s));
    assert_ne!(volume_id, Some(first));
    for _ in 1..12 {
        chapter(v, s, volume_id);
    }
    let doc_id = draft(v, context_id, volume_id, "Cảnh đoàn tụ", DocKind::Prose);
    (
        t,
        s,
        LibDraftToChapterReq {
            context_id,
            doc_id,
            volume_id,
            op_id: OpId::new(),
            after_chapter_id: None,
        },
    )
}

fn list(v: &Vault, context_id: ContextId, volume_id: Option<VolumeId>) -> Vec<Draft> {
    lib_draft_list(
        v,
        LibDraftListReq {
            context_id,
            volume_id,
            offset: None,
            limit: None,
            sort: None,
        },
    )
    .unwrap()
    .drafts
}

fn save(v: &Vault, r: LibDraftToChapterReq) -> ResumePoint {
    let e = Editor::new(v.clone());
    let target = DocTarget {
        context_id: r.context_id,
        doc_id: r.doc_id,
    };
    let edit_token = e.acquire_edit_rights(target, "draft").unwrap();
    let open = e
        .ed_doc_open(EdDocOpenReq {
            continue_writing: false,
            target,
            pane_id: "draft".into(),
            workspace_key: None,
            is_main_pane: true,
        })
        .unwrap();
    let content = json!({"type":"doc","content":[
        {"type":"paragraph","attrs":{"id":"p1"},"content":[
            {"type":"text","text":"Bến chiều "},{"type":"text","text":"á".repeat(90)}
        ]},
        {"type":"paragraph","attrs":{"id":"p2"},"content":[{"type":"text","text":"Hạnh"}]}
    ]});
    let rev = e
        .ed_doc_save(EdDocSaveReq {
            op_id: OpId::new(),
            target,
            pane_id: "draft".into(),
            edit_token,
            expected_rev: open.revision_id,
            save_kind: SaveKind::Manual,
            content,
        })
        .unwrap();
    e.ed_resume_set(EdResumeSetReq {
        op_id: OpId::new(),
        workspace_key: "draft".into(),
        scope: ResumeScope::Doc(target),
        point: ResumePoint {
            target,
            version_id: open.version_id,
            revision_id: rev.revision_id,
            caret: None,
            scroll_ratio: Some(0.45),
        },
    })
    .unwrap()
    .point
}

fn revisions(v: &Vault, id: DocId) -> Vec<Vec<u8>> {
    v.read(DbFile::Workspace, |db| {
        Ok(db
            .prepare("SELECT revision_id FROM doc_revisions WHERE doc_id=? ORDER BY revision_id")?
            .query_map([id.to_bytes()], |r| r.get(0))?
            .collect::<Result<_, _>>()?)
    })
    .unwrap()
}

// Nghiệm thu P-A51: cùng Doc, lịch sử và điểm Viết tiếp khi mở lại kho.
#[test]
fn keeps_history_and_resume_after_reopen() {
    let (mut t, s, r) = setup();
    let v = t.vault();
    let point = save(v, r);
    let history = revisions(v, r.doc_id);
    assert!(history.len() >= 2);
    let before = list(v, r.context_id, r.volume_id);
    assert_eq!(before.len(), 1);
    assert_eq!(before[0].doc_id, r.doc_id);
    let result = lib_draft_to_chapter(v, r, 10).unwrap();
    let v = t.reopen();
    assert_eq!(
        before[0].first_line,
        format!("Bến chiều {}", "á".repeat(70))
    );
    let ch = chapters(v, s, None);
    assert_eq!(ch.len(), 13);
    assert_eq!(ch[12].chapter_id, result.chapter_id);
    assert_eq!(ch[12].chapter_no, Some(13));
    assert_eq!(ch[12].doc_id, Some(r.doc_id));
    assert_eq!(ch[12].title, "Cảnh đoàn tụ");
    assert_eq!(ch[12].volume_id, r.volume_id);
    assert!(list(v, r.context_id, r.volume_id).is_empty());
    assert_eq!(revisions(v, r.doc_id), history);
    let resume = Editor::new(v.clone())
        .ed_resume_get(EdResumeGetReq {
            workspace_key: "draft".into(),
            scope: ResumeScope::Doc(point.target),
        })
        .unwrap();
    assert_eq!(json!(resume.point), json!(point));
    v.read(DbFile::Workspace, |db| {
        assert_eq!(
            db.query_row(
                "SELECT title FROM docs WHERE doc_id=?",
                [r.doc_id.to_bytes()],
                |r| r.get::<_, String>(0)
            )?,
            ""
        );
        Ok(())
    })
    .unwrap();
}

// Nghiệm thu P-A51: tách Thư viện, Truyện, Quyển và loại Doc, kể cả Doc cũ.
#[test]
fn separates_places_and_kinds() {
    let (t, _, r) = setup();
    let v = t.vault();
    let lib = library(v);
    let a = draft(v, lib, None, "A", DocKind::Prose);
    let b = draft(v, r.context_id, None, "B", DocKind::Prose);
    for kind in [DocKind::Outline, DocKind::Material, DocKind::Body] {
        draft(v, r.context_id, None, "Wiki", kind);
    }
    for (ctx, vol, id) in [
        (lib, None, a),
        (r.context_id, None, b),
        (r.context_id, r.volume_id, r.doc_id),
    ] {
        let rows = list(v, ctx, vol);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].doc_id, id);
        assert_eq!(rows[0].first_line, "");
    }
    let second = draft(v, r.context_id, None, "C", DocKind::Prose);
    save(
        v,
        LibDraftToChapterReq {
            doc_id: second,
            volume_id: None,
            ..r
        },
    );
    let page = lib_draft_list(
        v,
        LibDraftListReq {
            context_id: r.context_id,
            volume_id: None,
            offset: Some(1),
            limit: Some(1),
            sort: None,
        },
    )
    .unwrap();
    assert_eq!(page.total, 2);
    assert_eq!(page.drafts[0].doc_id, b);
}

// Nghiệm thu P-A51: chèn sau Chương 5, số của bảy Chương kế tăng một.
#[test]
fn inserts_between_existing_chapters() {
    let (t, s, mut r) = setup();
    let v = t.vault();
    let old = chapters(v, s, None);
    r.after_chapter_id = Some(old[4].chapter_id);
    lib_draft_to_chapter(v, r, 10).unwrap();
    let new = chapters(v, s, None);
    assert_eq!(new[5].doc_id, Some(r.doc_id));
    for (i, c) in old.iter().enumerate().skip(5) {
        assert_eq!(new[i + 1].chapter_id, c.chapter_id);
        assert_eq!(new[i + 1].chapter_no, Some(i as i64 + 2));
        assert_eq!(new[i + 1].sort_key, c.sort_key);
    }
    v.read(DbFile::Workspace, |db| {
        let count: i64 = db.query_row(
            "SELECT count(*) FROM structure_ops JOIN structure_op_items USING(op_id)
             WHERE op_kind='chapter_from_doc' AND before IS NOT NULL AND after IS NOT NULL",
            [],
            |row| row.get(0),
        )?;
        assert_eq!(count, 1);
        Ok(())
    })
    .unwrap();
}

// Nghiệm thu P-A51: gửi lại chỉ một lần tạo và một sự kiện.
#[test]
fn retries_only_the_same_operation() {
    let (t, s, r) = setup();
    let v = t.vault();
    let first = lib_draft_to_chapter(v, r, 10).unwrap();
    let retry = lib_draft_to_chapter(v, r, 11).unwrap();
    assert_eq!(retry.chapter_id, first.chapter_id);
    assert_eq!(first.chapter_id, ChapterId(r.op_id.0));
    assert_eq!(chapters(v, s, None).len(), 13);
    for op_id in [OpId::new(), OpId(s.0)] {
        assert_eq!(
            lib_draft_to_chapter(v, LibDraftToChapterReq { op_id, ..r }, 12)
                .unwrap_err()
                .code,
            "conflict.state"
        );
    }
    v.read(DbFile::Workspace, |db| {
        let count: i64 = db.query_row(
            "SELECT count(*) FROM core_events
             WHERE event_kind='structure.created' AND object_id=?",
            [r.op_id.to_bytes()],
            |row| row.get(0),
        )?;
        assert_eq!(count, 1);
        Ok(())
    })
    .unwrap();
}

// Nghiệm thu P-A51: hồi quy vòng 1, xanh trên mã cũ. Doc thứ hai vẫn đủ
// điều kiện chuyển, nên liên kết Chương của Doc đầu không thể che lỗi nhận sai lượt.
#[test]
fn rejects_reused_operation_for_another_eligible_draft() {
    let (t, story_id, req) = setup();
    let vault = t.vault();
    let second = draft(
        vault,
        req.context_id,
        req.volume_id,
        "Bến cũ",
        DocKind::Prose,
    );
    lib_draft_to_chapter(vault, req, 10).unwrap();

    let snapshot = || {
        vault
            .read(DbFile::Workspace, |db| {
                let key: String = db.query_row(
                    "SELECT sort_key FROM doc_placements
                 WHERE context_id=?1 AND doc_id=?2 AND volume_id=?3",
                    params![
                        req.context_id.to_bytes(),
                        second.to_bytes(),
                        req.volume_id.unwrap().to_bytes()
                    ],
                    |row| row.get(0),
                )?;
                let events: i64 = db.query_row(
                    "SELECT count(*) FROM core_events WHERE event_kind='structure.created'",
                    [],
                    |row| row.get(0),
                )?;
                Ok((key, events))
            })
            .unwrap()
    };
    let before = snapshot();
    let original = chapters(vault, story_id, None);
    assert_eq!(original.len(), 13);
    let err = lib_draft_to_chapter(
        vault,
        LibDraftToChapterReq {
            doc_id: second,
            ..req
        },
        11,
    )
    .unwrap_err();
    assert_eq!(err.code, "conflict.state");
    assert_eq!(snapshot(), before);
    assert_eq!(chapters(vault, story_id, None), original);
    let remaining = list(vault, req.context_id, req.volume_id);
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0].doc_id, second);
    assert_eq!(remaining[0].title, "Bến cũ");
}

// Nghiệm thu P-A51: sai trường thì không tạo Chương hay mất vị trí.
#[test]
fn rejects_wrong_destination() {
    let (t, s, r) = setup();
    let v = t.vault();
    let lib = library(v);
    let a = draft(v, lib, None, "A", DocKind::Prose);
    let old = chapters(v, s, None);
    let outcomes = [
        (
            LibDraftToChapterReq {
                context_id: lib,
                doc_id: a,
                volume_id: None,
                ..r
            },
            "context_id",
        ),
        (
            LibDraftToChapterReq {
                volume_id: Some(volume(v, story(v))),
                ..r
            },
            "volume_id",
        ),
        (
            LibDraftToChapterReq {
                after_chapter_id: Some(old[0].chapter_id),
                ..r
            },
            "after_chapter_id",
        ),
    ]
    .map(|(req, key)| (lib_draft_to_chapter(v, req, 10), key));
    for (result, key) in outcomes {
        let err = result.unwrap_err();
        assert_eq!(err.code, "input.invalid");
        assert_eq!(err.fields.unwrap()[0].field, key);
        assert_eq!(chapters(v, s, None), old);
        assert_eq!(list(v, r.context_id, r.volume_id)[0].doc_id, r.doc_id);
    }
}

// Nghiệm thu P-A51: tìm chữ đã ghi trước khi đổi vị trí, đọc tên Chương mới.
#[test]
fn search_finds_chapter_title() {
    let (t, _, r) = setup();
    let v = t.vault();
    v.write(DbFile::Workspace, |tx| {
        tx.execute(
            "INSERT INTO vault_info
             (singleton, vault_id, format_version, created_utc_ms, created_app_version)
             VALUES (1, ?1, 1, ?2, ?3)",
            params![Uuid::new_v4().as_bytes(), 1, env!("CARGO_PKG_VERSION")],
        )?;
        Ok(())
    })
    .unwrap();
    save(v, r);
    let index = SearchIndex::bind(v, SearchProjectors::default()).unwrap();
    let limit = 100.try_into().unwrap();
    let find = || {
        let hits = search_query(
            v,
            SearchQueryReq {
                scope: SearchScope::Context(r.context_id),
                query: "Hạnh",
                limit,
                doc_kinds: None,
                source_parts: None,
            },
        )
        .unwrap()
        .hits;
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].source_id, r.doc_id.0);
        hits[0].chapter_title.clone()
    };
    update_search_index(&index, limit, 9).unwrap();
    assert_eq!(find(), None);
    lib_draft_to_chapter(v, r, 10).unwrap();
    update_search_index(&index, limit, 11).unwrap();
    assert_eq!(find().as_deref(), Some("Cảnh đoàn tụ"));
}
