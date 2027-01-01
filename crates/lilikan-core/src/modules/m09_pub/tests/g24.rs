//! Nghiệm thu P-G24: mốc và lần đăng sau khi Doc của Chương đổi ngôn ngữ.
use super::*;
use crate::foundation::n2_library::LibProgressRevokeReq;
use crate::foundation::n3_editor::EdDocLanguageSetReq;
use commands::*;

impl Fixture {
    pub(super) fn change_language(&self, doc_id: DocId, tag: &str) {
        self.editor
            .ed_doc_language_set(
                EdDocLanguageSetReq {
                    op_id: OpId::new(),
                    context_id: self.context_id,
                    doc_id,
                    language_tag: tag.into(),
                },
                &[],
            )
            .unwrap();
    }
}

fn setup() -> (Fixture, PublicationScope<'static>, PublishedRevision) {
    let f = Fixture::new();
    let target = create_target(&f.vault, f.story_id, "Blog", 3).unwrap();
    let (chapter, rev) = f.chapter();
    let scope = f.scope(chapter, target, "vi");
    (f, scope, rev)
}

fn page(f: &Fixture) -> PubStoryProgressGetRes {
    pub_story_progress_get(
        &f.vault,
        PubStoryProgressGetReq {
            context_id: f.context_id,
        },
    )
    .unwrap()
}

fn chapter(f: &Fixture, id: ChapterId) -> StoryChapter {
    let chapters = page(f).chapters;
    chapters.into_iter().find(|c| c.chapter_id == id).unwrap()
}

fn marks(f: &Fixture, scope: PublicationScope<'_>, tag: &str) -> Vec<(String, Uuid)> {
    f.vault
        .read(DbFile::Workspace, |conn| {
            current_progress(conn, scope.context_id, scope.chapter_id, tag)
        })
        .unwrap()
        .into_iter()
        .map(|row| (row.stage_code, row.revision_id.unwrap()))
        .collect()
}

// Nghiệm thu P-G24 ca 3b, 4: hai mốc và một lần đăng còn nguyên trên trang Tiến độ của Truyện tiếng Việt.
#[test]
fn the_page_keeps_marks_and_records_after_the_change() {
    let (f, scope, rev) = setup();
    f.confirm(scope, "draft_done", rev);
    f.confirm(scope, "edited", rev);
    f.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE work_progress SET confirmed_utc_ms = 9 WHERE stage_code = 'draft_done'",
                [],
            )?;
            Ok(())
        })
        .unwrap();
    record_publication(&f.vault, scope, &[rev], 20).unwrap();
    let before = page(&f);
    assert_eq!(before.chapters[0].stage.as_deref(), Some("edited"));

    for tag in ["vi-VN", "en"] {
        f.change_language(rev.doc_id, tag);
        let after = page(&f);
        assert_eq!(after.chapters[0].stage, before.chapters[0].stage, "{tag}");
        assert_eq!(after.chapters[0].published, Some(true), "{tag}");
        assert_eq!(after.records[0].language_tag, "vi");
        assert_eq!(after.records[0].revision_id, Some(rev.revision_id));
        assert!(after.untargeted.is_empty(), "{tag}");
        // Số phiên bản của bản đã đăng vẫn tra được.
        let shown = &after.chapters[0].revisions;
        assert!(shown.iter().any(|r| r.revision_id == rev.revision_id));
        let summary = f.summary(scope.target_id, tag);
        assert_eq!((summary.edited, summary.published), (1, 1), "{tag}");
    }
}

// Nghiệm thu P-G24 ca 4: mốc Sẵn sàng đăng ở lại hàng chờ, bản mới sau khi đăng thành bản cập nhật.
#[test]
fn readiness_and_updates_survive_the_change() {
    let (f, scope, rev) = setup();
    confirm_readiness(&f.vault, scope, rev, 15).unwrap();
    f.change_language(rev.doc_id, "en");
    let ready = page(&f).readiness;
    assert_eq!(ready.len(), 1);
    assert_eq!(ready[0].is_update, Some(false));
    assert_eq!(f.summary(scope.target_id, "en").backlog, [scope.chapter_id]);

    let en = f.scope(scope.chapter_id, scope.target_id, "en");
    record_publication(&f.vault, en, &[rev], 20).unwrap();
    assert!(page(&f).readiness.is_empty());
    let next = f.save(rev.doc_id, "Second");
    confirm_readiness(&f.vault, en, next, 25).unwrap();
    let ready = page(&f).readiness;
    assert_eq!(ready.len(), 1);
    assert_eq!(ready[0].is_update, Some(true));
}

// Nghiệm thu P-G24 ca 4: mốc không đích kèm ngôn ngữ lúc ghi, thu hồi vẫn xét đúng lần đăng của Doc.
#[test]
fn untargeted_marks_carry_the_recorded_language() {
    let (f, scope, rev) = setup();
    f.confirm(scope, "ready", rev);
    f.change_language(rev.doc_id, "en");
    let untargeted = page(&f).untargeted;
    assert_eq!(untargeted.len(), 1);
    assert_eq!(untargeted[0].language_tag, "vi");

    record_publication(&f.vault, scope, &[], 20).unwrap();
    let en = f.scope(scope.chapter_id, scope.target_id, "en");
    record_publication(&f.vault, en, &[rev], 21).unwrap();
    let published = f
        .vault
        .read(DbFile::Workspace, |conn| {
            current_progress(conn, scope.context_id, scope.chapter_id, "en")
        })
        .unwrap()
        .into_iter()
        .find(|row| row.stage_code == "published")
        .unwrap()
        .progress_id;
    f.change_language(rev.doc_id, "fr");
    let revoke = LibProgressRevokeReq {
        op_id: OpId::new(),
        progress_id: published,
    };
    assert_eq!(
        lib_progress_revoke(&f.vault, revoke, 30).unwrap_err().code,
        "input.invalid"
    );
}

// Nghiệm thu P-G24 ca 4b: lần đăng ghi trước khi đổi vẫn gắn được bản, giữ ngôn ngữ lúc ghi.
#[test]
fn an_unbound_record_can_be_bound_after_the_change() {
    let (f, scope, rev) = setup();
    let id = record_publication(&f.vault, scope, &[], 20).unwrap();
    f.change_language(rev.doc_id, "en");
    assert_eq!(chapter(&f, scope.chapter_id).published, Some(true));
    bind_publication(&f.vault, id, &[rev], 30).unwrap();
    assert_eq!(f.unbound(id), Some(false));
    assert_eq!(page(&f).records[0].language_tag, "vi");
    assert_eq!(
        marks(&f, scope, "en"),
        [("published".to_owned(), rev.revision_id)]
    );
}

// Nghiệm thu P-G24 ca 4b, ca kề: có bản dịch mang ngôn ngữ lúc ghi thì chỉ gắn được bản dịch đó.
#[test]
fn an_unbound_record_prefers_the_doc_still_in_its_language() {
    let (f, scope, rev) = setup();
    let id = record_publication(&f.vault, scope, &[], 20).unwrap();
    f.change_language(rev.doc_id, "en");
    let translation = f.save(f.attach_doc(scope.chapter_id, "vi"), "Bản dịch");
    let refused = bind_publication(&f.vault, id, &[rev], 30).unwrap_err();
    assert_eq!(refused.code, "input.invalid");
    assert_eq!(f.unbound(id), Some(true));
    bind_publication(&f.vault, id, &[translation], 31).unwrap();
}

// Nghiệm thu P-G24 ca kề của P-G22: sửa, bỏ và trả lại lần đăng cũ vẫn giữ mốc Đã đăng khớp.
#[test]
fn corrections_still_move_the_published_mark() {
    let (f, scope, first) = setup();
    let id = record_publication(&f.vault, scope, &[first], 20).unwrap();
    f.change_language(first.doc_id, "en");
    let second = f.save(first.doc_id, "Second");
    let edit = PublicationEdit {
        published: None,
        published_link: None,
        revisions: Some(&[second]),
    };
    update_publication(&f.vault, id, &edit, 30).unwrap();
    let mark = [("published".to_owned(), second.revision_id)];
    assert_eq!(marks(&f, scope, "en"), mark);

    let pick = PublicationPick::Publication(id);
    void_publications(&f.vault, f.context_id, pick, 40).unwrap();
    assert!(marks(&f, scope, "en").is_empty());
    assert_eq!(chapter(&f, scope.chapter_id).published, Some(false));
    restore_publications(&f.vault, f.context_id, pick, 50).unwrap();
    assert_eq!(marks(&f, scope, "en"), mark);
}

// Nghiệm thu P-G24 ca kề: lần gỡ không gắn bản đi theo lần đăng nó thay, bài đã gỡ không hiện lại.
#[test]
fn an_unpublication_follows_the_record_it_replaces() {
    let (f, scope, rev) = setup();
    let published = record_publication(&f.vault, scope, &[rev], 20).unwrap();
    f.append_publication(scope, 7, Some(published), "unpublish", 86_400_000 * 3, None);
    assert_eq!(chapter(&f, scope.chapter_id).published, Some(false));
    f.change_language(rev.doc_id, "en");
    assert_eq!(chapter(&f, scope.chapter_id).published, Some(false));
}

// Nghiệm thu P-G24 ca kề: ghi nhiều Chương theo ngôn ngữ của Truyện vẫn thấy Chương đã đăng trước khi đổi.
#[test]
fn a_batch_still_sees_the_chapter_as_published() {
    let (f, scope, rev) = setup();
    record_publication(&f.vault, scope, &[rev], 20).unwrap();
    f.change_language(rev.doc_id, "en");
    let items = [BatchPublication {
        chapter_id: scope.chapter_id,
        revisions: &[],
        published_utc_ms: 21,
        tz_offset_min: 0,
    }];
    for language_tag in ["vi", "en"] {
        let batch = PublicationBatch {
            context_id: f.context_id,
            language_tag,
            target_id: scope.target_id,
            items: &items,
            is_update: false,
        };
        let outcome = record_publications(&f.vault, OpId::new(), &batch, 22).unwrap();
        assert!(matches!(outcome, BatchOutcome::Blocked(ref list) if list.len() == 1));
    }
}

// Nghiệm thu P-G24 ca kề: Chương còn Doc ở ngôn ngữ của trang thì mốc và lần đăng của bản dịch không lẫn vào.
#[test]
fn the_page_leaves_out_a_published_translation() {
    let (f, scope, rev) = setup();
    f.confirm(scope, "draft_done", rev);
    let translation = f.save(f.attach_doc(scope.chapter_id, "en"), "Translation");
    let en = f.scope(scope.chapter_id, scope.target_id, "en");
    f.confirm(en, "edited", translation);
    record_publication(&f.vault, en, &[translation], 20).unwrap();
    let page = page(&f);
    assert_eq!(page.records.len(), 1);
    assert_eq!(page.chapters[0].stage.as_deref(), Some("draft_done"));
    assert_eq!(page.chapters[0].published, Some(false));
    assert!(page.untargeted.is_empty());
}
