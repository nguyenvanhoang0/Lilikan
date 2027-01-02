use super::empty_items::{archive_item, cover};
use super::*;
use crate::{
    common::{
        error::AppError,
        id::{ContextId, DocId},
    },
    foundation::{
        n3_editor::{DocKind, EdDocCreateReq, EdDocRenameReq, Editor},
        n5_search::{
            SearchIndex, SearchProjectors, SearchQueryReq, SearchScope, search_query,
            update_search_index,
        },
    },
};
use std::num::NonZeroU32;

fn request(story_id: StoryId, title: &str) -> LibStoryUpdateReq {
    LibStoryUpdateReq {
        op_id: OpId::new(),
        story_id,
        title: Some(title.into()),
        description: None,
        cover: None,
    }
}

fn state(v: &Vault, event: &str) -> (i64, i64) {
    v.read(DbFile::Workspace, |c| {
        Ok(c.query_row(
            "SELECT commit_seq,
                    (SELECT count(*) FROM core_events
                     WHERE event_kind = ?1) FROM workspace_marks",
            [event],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?)
    })
    .unwrap()
}

fn invalid(e: AppError, field: &str) {
    assert_eq!(e.code, "input.invalid");
    assert_eq!(e.fields.unwrap()[0].field, field);
}

fn context(v: &Vault, story_id: StoryId) -> ContextId {
    lib_story_get(v, LibStoryGetReq { story_id })
        .unwrap()
        .context_id
}

fn draft(v: &Vault, context_id: ContextId, volume_id: Option<VolumeId>) -> DocId {
    Editor::new(v.clone())
        .ed_doc_create(EdDocCreateReq {
            op_id: OpId::new(),
            context_id,
            volume_id,
            title: "Mưa".into(),
            doc_kind: DocKind::Prose,
            language_tag: "vi".into(),
        })
        .unwrap()
        .doc_id
}

fn rename(context_id: ContextId, doc_id: DocId) -> EdDocRenameReq {
    EdDocRenameReq {
        op_id: OpId::new(),
        context_id,
        doc_id,
        title: "Cảnh đoàn tụ".into(),
    }
}

#[test]
fn updates_survive_reopen() {
    // Nghiệm thu P-A49: giữ ID và đọc đủ cấp chứa sau khi mở lại.
    let mut t = TestVault::new();
    let v = t.vault();
    let s = story(v);
    let context_id = context(v, s);
    let b = volume(v, s);
    let c = chapter(v, s, Some(b));
    let body = chapters(v, s, None)[0].doc_id.unwrap();
    let d = draft(v, context_id, Some(b));
    let asset_id = v.write(DbFile::Workspace, |tx| cover(tx, s.0)).unwrap();
    let mut r = request(s, "Mùa gió chướng");
    r.description = Some("Mô tả".into());
    lib_story_update(v, r, 4).unwrap();
    let book = LibVolumeUpdateReq {
        story_id: s,
        volume_id: b,
        op_id: OpId::new(),
        title: Some("Mùa nước nổi".into()),
        cover: Some(CoverChange::Set { asset_id }),
    };
    let LibVolumeUpdateRes(saved) = lib_volume_update(v, book.clone(), 5).unwrap();
    let updated = lib_chapter_update(
        v,
        LibChapterUpdateReq {
            story_id: s,
            chapter_id: c,
            op_id: OpId::new(),
            title: Some("Cầu Bến Gió".into()),
        },
        6,
    )
    .unwrap();
    Editor::new(v.clone())
        .ed_doc_rename(rename(context_id, d))
        .unwrap();
    let v = t.reopen();
    assert_eq!(json!(updated), json!(chapters(v, s, None)[0]));
    assert_eq!(json!(LibVolumeUpdateRes(saved.clone())), json!(saved));
    let page = lib_story_get(v, LibStoryGetReq { story_id: s }).unwrap();
    assert_eq!(page.story.title, "Mùa gió chướng");
    assert_eq!(page.story.description.as_deref(), Some("Mô tả"));
    assert_eq!(saved.cover_asset_id, Some(asset_id));
    assert_eq!(page.volumes[0], saved);
    assert_eq!(chapters(v, s, None)[0].title, "Cầu Bến Gió");
    for (doc_id, kind, title) in [
        (body, "chapter", "Cầu Bến Gió"),
        (d, "draft", "Cảnh đoàn tụ"),
    ] {
        let p = json!(lib_doc_place_get(v, LibDocPlaceGetReq { context_id, doc_id }).unwrap());
        assert_eq!(p["kind"], kind);
        assert_eq!(p["title"], title);
        assert_eq!(p["story_id"], json!(s));
        assert_eq!(p["story_title"], "Mùa gió chướng");
        assert_eq!(p["volume_id"], json!(b));
        assert_eq!(p["volume_title"], "Mùa nước nổi");
        if doc_id == body {
            assert_eq!(p["chapter_id"], json!(c));
            assert_eq!(p["chapter_no"], 1);
        }
        // P-F89 ca 7: Doc chính của Chương đang dùng không mang vai hay cờ Lưu trữ.
        assert_eq!((p.get("role_code"), p.get("archived")), (None, None));
    }
    let LibVolumeUpdateRes(cleared) = lib_volume_update(
        v,
        LibVolumeUpdateReq {
            op_id: OpId::new(),
            cover: Some(CoverChange::Clear),
            title: None,
            ..book
        },
        7,
    )
    .unwrap();
    assert_eq!(cleared.cover_asset_id, None);
    assert_eq!(cleared.title, "Mùa nước nổi");
    let mut r = request(s, "");
    r.cover = Some(CoverChange::Set { asset_id });
    let LibStoryUpdateRes(result) = lib_story_update(v, r, 8).unwrap();
    assert_eq!(result.title, "");
    assert_eq!(result.description, page.story.description);
    assert_eq!(result.cover_asset_id, Some(asset_id));
}

#[test]
fn replay_skips_writes() {
    // Nghiệm thu P-A49: gửi lại không đổi mốc hay thêm sự kiện.
    let t = TestVault::new();
    let v = t.vault();
    let s = story(v);
    let r = request(s, "  Cầu  ");
    let before = state(v, "structure.updated");
    let a = lib_story_update(v, r.clone(), 8).unwrap();
    assert_eq!(a, lib_story_update(v, r, 9).unwrap());
    assert_eq!(state(v, "structure.updated"), (before.0 + 1, before.1 + 1));
    assert_eq!(json!(a)["title"], "Cầu");
}

#[test]
fn replay_volume_cover_and_chapter_title() {
    // P-A49 vòng 1: hồi quy, xanh trên mã cũ. Mỗi cặp chỉ ghi và phát sự kiện một lần.
    let t = TestVault::new();
    let v = t.vault();
    let story_id = story(v);
    let volume_id = volume(v, story_id);
    let chapter_id = chapter(v, story_id, Some(volume_id));
    let asset_id = v
        .write(DbFile::Workspace, |tx| cover(tx, story_id.0))
        .unwrap();
    let book = LibVolumeUpdateReq {
        op_id: OpId::new(),
        story_id,
        volume_id,
        title: None,
        cover: Some(CoverChange::Set { asset_id }),
    };
    let before = state(v, "structure.updated");
    let first = lib_volume_update(v, book.clone(), 12).unwrap();
    assert_eq!(first.0.cover_asset_id, Some(asset_id));
    assert_eq!(first, lib_volume_update(v, book, 13).unwrap());
    assert_eq!(state(v, "structure.updated"), (before.0 + 1, before.1 + 1));

    let ch = LibChapterUpdateReq {
        op_id: OpId::new(),
        story_id,
        chapter_id,
        title: Some("Cầu Bến Gió".into()),
    };
    let before = state(v, "structure.updated");
    let first = lib_chapter_update(v, ch.clone(), 14).unwrap();
    assert_eq!(first.0.title, "Cầu Bến Gió");
    assert_eq!(first, lib_chapter_update(v, ch, 15).unwrap());
    assert_eq!(state(v, "structure.updated"), (before.0 + 1, before.1 + 1));
}

#[test]
fn preserves_title_bytes() {
    // Nghiệm thu P-A49: đếm scalar và giữ dấu tổ hợp.
    let t = TestVault::new();
    let v = t.vault();
    let s = story(v);
    for title in ["Cầu", "Ca\u{302}\u{300}u", &"ế".repeat(200), ""] {
        assert_eq!(
            lib_story_update(v, request(s, &format!("  {title}  ")), 9)
                .unwrap()
                .0
                .title,
            title
        );
    }
}

#[test]
fn rejects_bad_titles() {
    // Nghiệm thu P-A49: không cắt mất ký tự điều khiển ở biên.
    let t = TestVault::new();
    let v = t.vault();
    let s = story(v);
    let before = state(v, "structure.updated");
    for title in ["abc\n", "a\tb", "a\u{2028}b", &"ế".repeat(201)] {
        invalid(
            lib_story_update(v, request(s, title), 9).unwrap_err(),
            "title",
        );
    }
    assert_eq!(state(v, "structure.updated"), before);
}

#[test]
fn rejects_invalid_covers() {
    // Nghiệm thu P-A49: ảnh khác Truyện và ảnh đã Lưu trữ.
    let t = TestVault::new();
    let v = t.vault();
    let s = story(v);
    let other = story(v);
    let ids = v
        .write(DbFile::Workspace, |tx| {
            let a = cover(tx, s.0)?;
            archive_item(tx, a)?;
            Ok([cover(tx, other.0)?, a])
        })
        .unwrap();
    let before = state(v, "structure.updated");
    for asset_id in ids {
        let mut r = request(s, "Sai");
        r.cover = Some(CoverChange::Set { asset_id });
        invalid(lib_story_update(v, r, 9).unwrap_err(), "cover");
    }
    assert_eq!(state(v, "structure.updated"), before);
}

#[test]
fn rejects_chapter_body() {
    // Nghiệm thu P-A49: Doc chính không có tên riêng.
    let t = TestVault::new();
    let v = t.vault();
    let s = story(v);
    chapter(v, s, None);
    let d = chapters(v, s, None)[0].doc_id.unwrap();
    invalid(
        Editor::new(v.clone())
            .ed_doc_rename(rename(context(v, s), d))
            .unwrap_err(),
        "doc_id",
    );
}

#[test]
fn named_story_is_not_reused() {
    // Nghiệm thu P-A49: đặt tên rồi bấm Thêm.
    let t = TestVault::new();
    let v = t.vault();
    let s = story(v);
    lib_story_update(v, request(s, "Mưa"), 8).unwrap();
    let new = lib_story_create(v, LibStoryCreateReq { op_id: OpId::new() }, 9).unwrap();
    assert!(!new.reused);
    assert_ne!(new.story_id, s);
}

#[test]
fn search_tracks_rename() {
    // Nghiệm thu P-A49: cập nhật chỉ mục sau khi tên cũ đã tìm được.
    check_search_rename(0);
}

#[test]
fn search_tracks_rename_from_branch() {
    // P-A49 B1: một tiêu đề dùng chung cho mạch chính và một hoặc nhiều nhánh.
    for branches in [1, 2] {
        check_search_rename(branches);
    }
}

pub(super) fn inherited_branch(
    v: &Vault,
    story: StoryId,
    parent: ContextId,
    doc: DocId,
) -> ContextId {
    // Như P-A08, nhánh thừa hưởng cả đầu phiên bản và bản làm việc.
    let branch = ContextId::new();
    v.write(DbFile::Workspace, |tx| {
        crate::foundation::n1_vault::object_registry::create_object(
            tx, branch.0, "context", Some(story.0), 1,
        )?;
        let id = branch.to_bytes();
        let parent = parent.to_bytes();
        tx.execute(
            "INSERT INTO contexts (context_id, scope_id, parent_context_id, context_kind, created_utc_ms)
             VALUES (?1, ?2, ?3, 'branch', 1)",
            params![id, story.to_bytes(), parent],
        )?;
        tx.execute(
            "INSERT INTO branch_meta (context_id, branch_kind, canon_code, fork_context_id, created_utc_ms)
             VALUES (?1, 'branch', 'hypothetical', ?2, 1)",
            params![id, parent],
        )?;
        tx.execute(
            "INSERT INTO doc_version_tips (context_id, doc_id, version_id, revision_id)
             SELECT ?1, doc_id, version_id, revision_id FROM doc_version_tips
             WHERE context_id = ?2 AND doc_id = ?3",
            params![id, parent, doc.to_bytes()],
        )?;
        tx.execute(
            "INSERT INTO doc_heads (context_id, doc_id, main_version_id, main_auto, working_revision_id)
             SELECT ?1, doc_id, main_version_id, 0, working_revision_id FROM doc_heads
             WHERE context_id = ?2 AND doc_id = ?3",
            params![id, parent, doc.to_bytes()],
        )?;
        Ok(branch)
    }).unwrap()
}

fn check_search_rename(branches: usize) {
    let t = TestVault::new();
    let v = t.vault();
    let s = story(v);
    let ctx = context(v, s);
    v.write(DbFile::Workspace, |tx| {
        tx.execute(
            "INSERT INTO vault_info
                 (singleton,vault_id,format_version,created_utc_ms,created_app_version)
                 VALUES(1,?1,1,1,'test')",
            [Uuid::new_v4().as_bytes()],
        )?;
        Ok(())
    })
    .unwrap();
    let d = draft(v, ctx, None);
    let mut contexts = vec![ctx];
    for _ in 0..branches {
        contexts.push(inherited_branch(v, s, ctx, d));
    }
    let index = SearchIndex::bind(v, SearchProjectors::default()).unwrap();
    let limit = NonZeroU32::new(10).unwrap();
    let find = |context, q: &str| {
        search_query(
            v,
            SearchQueryReq {
                query: q,
                scope: SearchScope::Context(context),
                limit,
                doc_kinds: None,
                sources: None,
            },
        )
        .unwrap()
        .hits
        .into_iter()
        .any(|h| h.source_id == d.0)
    };
    update_search_index(&index, limit, 10).unwrap();
    for &context in &contexts {
        assert!(find(context, "Mưa"));
    }
    let e = Editor::new(v.clone());
    let r = rename(contexts[branches], d);
    let before = state(v, "doc.renamed");
    e.ed_doc_rename(r.clone()).unwrap();
    e.ed_doc_rename(r).unwrap();
    update_search_index(&index, limit, 11).unwrap();
    for &context in contexts.iter().rev() {
        assert!(!find(context, "Mưa"));
        assert!(
            find(context, "đoàn"),
            "missing new title in {context:?}, main={ctx:?}"
        );
    }
    assert_eq!(state(v, "doc.renamed"), (before.0 + 1, before.1 + 1));
}

#[test]
fn place_of_an_archived_chapter_is_still_refused() {
    // P-F89 ca 7, hồi quy: cờ Lưu trữ thêm vào kết quả không mở lối đọc chỗ của Chương đã cất.
    let t = TestVault::new();
    let v = t.vault();
    let s = story(v);
    let c = chapter(v, s, None);
    let (context_id, doc_id) = v
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT context_id, doc_id FROM chapter_docs WHERE chapter_id = ?1",
                [c.to_bytes()],
                |r| {
                    Ok((
                        ContextId::from_bytes(r.get(0)?),
                        DocId::from_bytes(r.get(1)?),
                    ))
                },
            )?)
        })
        .unwrap();
    v.write(DbFile::Workspace, |tx| archive_item(tx, c.0))
        .unwrap();
    assert_eq!(
        lib_doc_place_get(v, LibDocPlaceGetReq { context_id, doc_id })
            .unwrap_err()
            .code,
        "notfound.archived"
    );
}

#[test]
fn rejects_wrong_story_and_archived_targets() {
    // Nghiệm thu P-A49: không đổi nhầm đối tượng khi sai Truyện hoặc đã Lưu trữ.
    let t = TestVault::new();
    let v = t.vault();
    let s = story(v);
    let other = story(v);
    let b = volume(v, s);
    let c = chapter(v, s, None);
    let book = LibVolumeUpdateReq {
        story_id: other,
        volume_id: b,
        title: Some("Sai".into()),
        cover: None,
        op_id: OpId::new(),
    };
    let ch = LibChapterUpdateReq {
        story_id: other,
        chapter_id: c,
        title: Some("Sai".into()),
        op_id: OpId::new(),
    };
    assert_eq!(
        lib_volume_update(v, book, 10).unwrap_err().code,
        "input.invalid"
    );
    assert_eq!(
        lib_chapter_update(v, ch, 10).unwrap_err().code,
        "input.invalid"
    );
    v.write(DbFile::Workspace, |tx| archive_item(tx, other.0))
        .unwrap();
    assert_eq!(
        lib_story_update(v, request(other, "Sai"), 10)
            .unwrap_err()
            .code,
        "notfound.archived"
    );
}
