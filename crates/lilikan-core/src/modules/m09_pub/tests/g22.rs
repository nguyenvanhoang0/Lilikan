//! Nghiệm thu P-G22. Tên bộ thử theo số ô của Bảng ca.
use super::*;
use crate::foundation::{
    n2_library::{LibProgressConfirmReq, lib_progress_confirm},
    n4_versions::write_fixture_revisions,
};
use commands::*;
use serde_json::Value;

pub(super) const HOUR: i64 = 3_600_000;
pub(super) const DAY: i64 = 24 * HOUR;
/// 0:00 ngày 01/12 của ca, sau mọi lượt lưu bằng đồng hồ thật của `Fixture`.
pub(super) const DEC_1: i64 = 30_000 * DAY;

pub(super) fn setup() -> (Fixture, PublicationScope<'static>, PublishedRevision) {
    let f = Fixture::new();
    let target = create_target(&f.vault, f.story_id, "Blog", 3).unwrap();
    let (chapter, rev) = f.chapter();
    let scope = f.scope(chapter, target, "vi");
    (f, scope, rev)
}

pub(super) fn page(f: &Fixture) -> PubStoryProgressGetRes {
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

pub(super) fn write(f: &Fixture, doc_id: DocId, writes: &[(u128, &str, i64)]) {
    let writes: Vec<_> = writes
        .iter()
        .map(|(id, kind, at)| (Uuid::from_u128(*id), *kind, *at))
        .collect();
    let target = DocTarget {
        context_id: f.context_id,
        doc_id,
    };
    write_fixture_revisions(&f.vault, target, &writes, false);
}

fn saves(f: &Fixture, id: ChapterId) -> Vec<(u128, i64)> {
    let list = json!(chapter(f, id))["saves"].clone();
    let list = list.as_array().cloned().unwrap_or_default();
    list.iter()
        .map(|save| {
            let id: Uuid = serde_json::from_value(save["revision_id"].clone()).unwrap();
            (id.as_u128(), save["saved_utc_ms"].as_i64().unwrap())
        })
        .collect()
}

pub(super) fn record(
    f: &Fixture,
    scope: PublicationScope<'_>,
    rev: Option<PublishedRevision>,
    published: i64,
    now: i64,
) -> Uuid {
    super::super::record_publication(
        &f.vault,
        OpId::new(),
        &NewPublication {
            scope,
            revisions: rev.as_slice(),
            published_utc_ms: published,
            tz_offset_min: 0,
            published_link: None,
        },
        now,
    )
    .unwrap()
}

pub(super) fn void(f: &Fixture, pick: PublicationPick, now: i64) -> Result<(), AppError> {
    void_publications(&f.vault, f.context_id, pick, now)
}

fn restore_voided(f: &Fixture, pick: PublicationPick, now: i64) -> Result<(), AppError> {
    restore_publications(&f.vault, f.context_id, pick, now)
}

pub(super) fn one(id: Uuid) -> PublicationPick {
    PublicationPick::Publication(id)
}

fn mark(f: &Fixture, chapter: ChapterId) -> Option<(Uuid, Option<Uuid>)> {
    mark_in(f, chapter, "vi")
}

fn mark_in(f: &Fixture, chapter: ChapterId, tag: &str) -> Option<(Uuid, Option<Uuid>)> {
    let read = |conn: &Connection| current_progress(conn, f.context_id, chapter, tag);
    let rows = f.vault.read(DbFile::Workspace, read).unwrap();
    let row = rows.into_iter().find(|r| r.stage_code == "published");
    row.map(|r| (r.progress_id, r.revision_id))
}

fn untargeted(f: &Fixture, chapter: ChapterId, rev: PublishedRevision, now: i64) -> Uuid {
    f.set_enabled(ScopeTarget::Story(f.story_id), false);
    let req = LibProgressConfirmReq {
        op_id: OpId::new(),
        context_id: f.context_id,
        chapter_id: chapter,
        language_tag: "vi".into(),
        stage_code: "published".into(),
        doc_id: Some(rev.doc_id),
        revision_id: Some(rev.revision_id),
    };
    let id = confirm_untargeted(&f.vault, req, now).unwrap().progress_id;
    f.set_enabled(ScopeTarget::Story(f.story_id), true);
    id
}

fn edit<'a>() -> PublicationEdit<'a> {
    PublicationEdit {
        published: None,
        published_link: None,
        revisions: None,
    }
}

fn blocked_by(error: AppError) -> Vec<(String, String)> {
    assert_eq!(error.code, "conflict.state");
    let fields = error.fields.unwrap();
    fields
        .into_iter()
        .map(|f| (f.field, f.reason_key))
        .collect()
}

#[test]
fn case_1_the_revision_of_the_publishing_evening_can_be_recorded() {
    let (f, scope, rev) = setup();
    let evening = DEC_1 + 21 * HOUR;
    // Buổi 01/12 chỉ có lượt tự lưu, như khi app sập. Buổi 03/12 kết thúc bình thường, vẫn ở v1.
    let last = evening + 40 * 60_000;
    let sunday = DEC_1 + 2 * DAY + 9 * HOUR;
    write(
        &f,
        rev.doc_id,
        &[
            (1, "auto", evening),
            (2, "auto", last),
            (3, "auto", sunday),
            (4, "session_end", sunday + HOUR),
        ],
    );
    let listed = saves(&f, scope.chapter_id);
    assert_eq!(listed[..2], [(4, sunday + HOUR), (2, last)]);
    assert_eq!(listed.len(), 3);

    let chosen = PublishedRevision {
        doc_id: rev.doc_id,
        revision_id: Uuid::from_u128(2),
    };
    let id = record(&f, scope, Some(chosen), last, DEC_1 + 4 * DAY);
    let page = page(&f);
    let entry = page
        .records
        .iter()
        .find(|r| r.publication_id == id)
        .unwrap();
    assert_eq!(entry.revision_id, Some(chosen.revision_id));
    let versions = &page.chapters[0].saves.as_ref().unwrap();
    assert!(versions.iter().all(|save| save.version_no == 1));
}

#[test]
fn case_1_sessions_split_only_past_the_gap_and_cover_every_version() {
    let (f, scope, rev) = setup();
    // Hai buổi trong một ngày; đúng bốn giờ vẫn là một buổi; đồng hồ lùi quá mức thì tách.
    write(
        &f,
        rev.doc_id,
        &[
            (1, "auto", DEC_1),
            (2, "auto", DEC_1 + 4 * HOUR),
            (3, "manual", DEC_1 + 8 * HOUR + 1),
            (4, "auto", DEC_1 + HOUR),
        ],
    );
    let ids = |f: &Fixture| -> Vec<_> {
        let list = saves(f, scope.chapter_id);
        list.into_iter().take(3).map(|s| s.0).collect()
    };
    assert_eq!(ids(&f), [4, 3, 2]);
    // Bản đầu của buổi không đứng riêng ở bất kỳ chỗ nào trong danh sách (P-F71 hàng 9).
    let all = saves(&f, scope.chapter_id);
    assert!(all.iter().all(|(id, _)| *id != 1), "{all:?}");
    // Bản v1 vẫn chọn được sau khi viết tiếp ở v2, và số phiên bản đi theo từng bản.
    f.fork_version(
        PublishedRevision {
            doc_id: rev.doc_id,
            revision_id: Uuid::from_u128(4),
        },
        DEC_1 + DAY,
    );
    write(&f, rev.doc_id, &[(5, "auto", DEC_1 + DAY + HOUR)]);
    let chapter = chapter(&f, scope.chapter_id);
    let numbers: Vec<_> = chapter
        .saves
        .unwrap()
        .iter()
        .take(2)
        .map(|save| (save.revision_id.as_u128(), save.version_no))
        .collect();
    assert_eq!(numbers, [(5, 2), (4, 1)]);
}

// Quyết định TL 30/12: mốc cuối phiên do `ed_doc_save` ghi, viết tiếp ngay sau đó vẫn chọn được.
#[test]
fn case_1_a_closed_session_stays_listed_after_writing_on() {
    let (f, scope, rev) = setup();
    let closed = f.save_as(rev.doc_id, "Chữ đã đăng", SaveKind::SessionEnd);
    f.save_as(rev.doc_id, "Viết tiếp", SaveKind::Auto);
    // Lượt chốt không đổi chữ gắn mốc vào chính bản tự lưu trước đó.
    let kept = f.save_as(rev.doc_id, "Tự lưu rồi mới đóng", SaveKind::Auto);
    let same = f.save_as(rev.doc_id, "Tự lưu rồi mới đóng", SaveKind::SessionEnd);
    assert_eq!(same, kept);
    f.save_as(rev.doc_id, "Mở lại", SaveKind::Auto);
    let last = f.save_as(rev.doc_id, "Viết tiếp nữa", SaveKind::Auto);
    let listed: Vec<_> = saves(&f, scope.chapter_id).iter().map(|s| s.0).collect();
    assert_eq!(
        listed,
        [last, kept, closed].map(|r| r.revision_id.as_u128())
    );
    let id = record(&f, scope, Some(closed), 10, 10);
    let records = page(&f).records;
    assert_eq!(records[0].publication_id, id);
    assert_eq!(records[0].revision_id, Some(closed.revision_id));
}

#[test]
fn case_1_a_draft_moved_from_the_library_keeps_its_saves() {
    let f = Fixture::new();
    let (chapter, rev) = super::moved::moved(&f);
    let listed = saves(&f, chapter);
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].0, rev.revision_id.as_u128());
}

#[test]
fn case_2_returns_the_latest_hundred_and_skips_pruned_revisions() {
    let (f, scope, rev) = setup();
    let writes: Vec<_> = (1..=400)
        .map(|n| (n as u128, "auto", DEC_1 + n * 5 * HOUR))
        .collect();
    write(&f, rev.doc_id, &writes);
    let listed = saves(&f, scope.chapter_id);
    assert_eq!(listed.len(), 100);
    assert_eq!((listed[0].0, listed[99].0), (400, 301));

    prune_history(&f.vault, DEC_1 + 400 * 5 * HOUR).unwrap();
    let kept = saves(&f, scope.chapter_id);
    assert!(kept.len() < 100, "{}", kept.len());
    f.vault
        .read(DbFile::Workspace, |conn| {
            for (id, _) in &kept {
                let exists: bool = conn.query_row(
                    "SELECT EXISTS (SELECT 1 FROM doc_revisions WHERE revision_id = ?1)",
                    [Uuid::from_u128(*id).as_bytes()],
                    |row| row.get(0),
                )?;
                assert!(exists);
            }
            Ok(())
        })
        .unwrap();
}

#[test]
fn case_3_a_new_date_reorders_and_moves_the_published_mark() {
    let (f, scope, v1) = setup();
    let v2 = f.save(v1.doc_id, "v2");
    let first = record(&f, scope, Some(v1), DEC_1, DEC_1 + 9 * DAY);
    let second = record(&f, scope, Some(v2), DEC_1 + 2 * DAY, DEC_1 + 9 * DAY);
    assert_eq!(f.publication_ids(scope), [second, first]);
    let update = |id, change: PublicationEdit<'_>| {
        update_publication(&f.vault, id, &change, DEC_1 + 9 * DAY + 5)
    };
    let dated = |days| PublicationEdit {
        published: Some((DEC_1 + days * DAY, 0)),
        ..edit()
    };
    update(first, dated(3)).unwrap();
    assert_eq!(f.publication_ids(scope), [first, second]);
    let moved = mark(&f, scope.chapter_id).unwrap();
    assert_eq!(moved.1, Some(v1.revision_id));
    // Gửi lại không đổi gì, kể cả ID mốc.
    update(first, dated(3)).unwrap();
    assert_eq!(mark(&f, scope.chapter_id), Some(moved));
    // Cùng ngày: lần ghi sau đứng sau, dù giờ đăng sớm hơn.
    let same_day = PublicationEdit {
        published: Some((DEC_1 + 2 * DAY + 5 * HOUR, 0)),
        ..edit()
    };
    update(first, same_day).unwrap();
    assert_eq!(f.publication_ids(scope), [second, first]);
    assert_eq!(mark(&f, scope.chapter_id).unwrap().1, Some(v2.revision_id));
}

#[test]
fn case_3_a_new_link_or_revision_keeps_the_order() {
    let (f, scope, v1) = setup();
    let v2 = f.save(v1.doc_id, "v2");
    // Lần cũ không có giờ ghi và độ lệch vẫn sửa được, ngày địa phương không đổi.
    let old = f.append_publication(scope, 1, None, "publish", DEC_1, Some(v1));
    let late = record(&f, scope, Some(v1), DEC_1, DEC_1 + DAY);
    let linked = PublicationEdit {
        published_link: Some("https://example.com/12"),
        revisions: Some(&[v2]),
        ..edit()
    };
    update_publication(&f.vault, old, &linked, DEC_1 + 2 * DAY).unwrap();
    let list = list_publications(&f.vault, scope).unwrap();
    assert_eq!(
        [list[0].publication_id, list[1].publication_id],
        [late, old]
    );
    assert_eq!(
        list[1].published_link,
        linked.published_link.map(Into::into)
    );
    assert_eq!(list[1].revisions, Some(vec![v2]));
    assert_eq!(
        (list[1].recorded_utc_ms, list[1].tz_offset_min),
        (None, None)
    );

    // Bỏ trống bản của lần mới nhất: mốc theo lần đã gắn bản còn lại.
    let unknown = PublicationEdit {
        revisions: Some(&[]),
        ..edit()
    };
    update_publication(&f.vault, late, &unknown, DEC_1 + 3 * DAY).unwrap();
    assert_eq!(f.unbound(late), Some(true));
    assert_eq!(mark(&f, scope.chapter_id).unwrap().1, Some(v2.revision_id));

    let before = json!(page(&f));
    let future = PublicationEdit {
        published: Some((DEC_1 + 9 * DAY, 0)),
        ..edit()
    };
    let foreign = PublishedRevision {
        doc_id: f.chapter().1.doc_id,
        revision_id: v1.revision_id,
    };
    let wrong = PublicationEdit {
        revisions: Some(&[foreign]),
        ..edit()
    };
    let now = DEC_1 + 4 * DAY;
    for change in [future, wrong] {
        let error = update_publication(&f.vault, late, &change, now).unwrap_err();
        assert_eq!(error.code, "input.invalid");
    }
    let missing = update_publication(&f.vault, Uuid::new_v4(), &edit(), now).unwrap_err();
    assert_eq!(missing.code, "notfound.object");
    assert_eq!(json!(page(&f))["records"], before["records"]);
}

#[test]
fn case_4_voiding_returns_the_chapter_and_undo_restores_everything() {
    let (f, scope, rev) = setup();
    f.confirm(scope, "edited", rev);
    confirm_readiness(&f.vault, scope, rev, 20).unwrap();
    let id = record(&f, scope, Some(rev), 25, 30);
    let recorded = json!(page(&f));
    let history = list_publications(&f.vault, scope).unwrap();
    for _ in 0..2 {
        void(&f, one(id), 40).unwrap();
    }
    let entry = chapter(&f, scope.chapter_id);
    assert_eq!(entry.stage.as_deref(), Some("edited"));
    assert_eq!(entry.published, Some(false));
    assert!(page(&f).records.is_empty() && f.publication_ids(scope).is_empty());
    let summary = f.summary(scope.target_id, "vi");
    assert_eq!(summary.published, 0);
    assert_eq!(summary.backlog, [scope.chapter_id]);
    assert_eq!(mark(&f, scope.chapter_id), None);
    // Không thành lần gỡ: vẫn đúng một hàng trong bảng.
    let kinds: String = f
        .vault
        .read(DbFile::Workspace, |conn| {
            let sql = "SELECT group_concat(record_kind) FROM pub_records";
            Ok(conn.query_row(sql, [], |row| row.get(0))?)
        })
        .unwrap();
    assert_eq!(kinds, "publish");
    for _ in 0..2 {
        restore_voided(&f, one(id), 50).unwrap();
    }
    assert_eq!(json!(page(&f)), recorded);
    assert_eq!(list_publications(&f.vault, scope).unwrap(), history);
    assert_eq!(mark(&f, scope.chapter_id).unwrap().1, Some(rev.revision_id));
    void(&f, one(id), 60).unwrap();
    confirm_readiness(&f.vault, scope, rev, 70).unwrap();
    assert_eq!(f.summary(scope.target_id, "vi").backlog, [scope.chapter_id]);
}

#[test]
fn case_4_voiding_falls_back_to_the_previous_publication_then_the_authors_mark() {
    let (f, scope, v1) = setup();
    let v2 = f.save(v1.doc_id, "v2");
    let own = untargeted(&f, scope.chapter_id, v1, 10);
    let first = record(&f, scope, Some(v1), 20, 20);
    let second = record(&f, scope, Some(v2), 30, 30);
    void(&f, one(second), 40).unwrap();
    let current = mark(&f, scope.chapter_id).unwrap();
    assert_eq!(current.1, Some(v1.revision_id));
    assert_ne!(current.0, own);
    assert_eq!(chapter(&f, scope.chapter_id).published, Some(true));
    void(&f, one(first), 50).unwrap();
    assert_eq!(
        mark(&f, scope.chapter_id),
        Some((own, Some(v1.revision_id)))
    );
    // Hàng đã bỏ không che mốc của tác giả ở con số đã đăng.
    assert_eq!(f.summary(scope.target_id, "vi").published, 1);
    // Lần chưa gắn bản không đặt mốc, nên bỏ nó cũng không đụng mốc của tác giả.
    let unbound = record(&f, scope, None, 60, 60);
    void(&f, one(unbound), 70).unwrap();
    assert_eq!(mark(&f, scope.chapter_id).unwrap().0, own);
    // Gắn bản rồi trả lại, bỏ nhiều lượt: mốc của tác giả vẫn là mốc về sau cùng.
    restore_voided(&f, one(unbound), 80).unwrap();
    bind_publication(&f.vault, unbound, &[v2], 90).unwrap();
    restore_voided(&f, one(second), 100).unwrap();
    for id in [unbound, second] {
        void(&f, one(id), 110).unwrap();
    }
    assert_eq!(mark(&f, scope.chapter_id).unwrap().0, own);
}

// Quyết định TL 30/12: bỏ lần đăng duy nhất rồi tắt Đăng kỳ thì vẫn đổi được nhãn.
#[test]
fn case_4_a_voided_only_publication_does_not_lock_the_label() {
    let (f, scope, rev) = setup();
    let id = record(&f, scope, Some(rev), 10, 10);
    void(&f, one(id), 20).unwrap();
    f.set_enabled(ScopeTarget::Story(f.story_id), false);
    let req = LibProgressConfirmReq {
        op_id: OpId::new(),
        context_id: f.context_id,
        chapter_id: scope.chapter_id,
        language_tag: "vi".into(),
        stage_code: "published".into(),
        doc_id: Some(rev.doc_id),
        revision_id: Some(rev.revision_id),
    };
    let progress_id = confirm_untargeted(&f.vault, req, 30).unwrap().progress_id;
    assert_eq!(chapter(&f, scope.chapter_id).published, Some(true));
    let revoke = crate::foundation::n2_library::LibProgressRevokeReq {
        op_id: OpId::new(),
        progress_id,
    };
    lib_progress_revoke(&f.vault, revoke, 40).unwrap();
    assert_eq!(chapter(&f, scope.chapter_id).published, Some(false));
}

/// Các lần đăng ghi trước P-G22: mỗi lần đặt mốc chồng lên mốc của lần trước.
fn stacked<const N: usize>(
    f: &Fixture,
    scope: PublicationScope<'_>,
    writes: [(PublishedRevision, i64); N],
) -> [Uuid; N] {
    let mut next = 0;
    writes.map(|(rev, now)| {
        next += 1;
        let id = f.append_publication(scope, next, None, "publish", now, Some(rev));
        f.vault
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "UPDATE pub_records SET recorded_utc_ms = ?2, tz_offset_min = 0
                     WHERE publication_id = ?1",
                    params![id.as_bytes(), now],
                )?;
                confirm_progress(
                    tx,
                    &ConfirmProgress {
                        progress_id: None,
                        context_id: scope.context_id,
                        chapter_id: scope.chapter_id,
                        language_tag: "vi",
                        stage_code: "published",
                        doc_id: Some(rev.doc_id),
                        revision_id: Some(rev.revision_id),
                        now,
                    },
                )
            })
            .unwrap();
        id
    })
}

#[test]
fn case_4_marks_stacked_before_this_change_are_unwound() {
    let (f, scope, v1) = setup();
    let v2 = f.save(v1.doc_id, "v2");
    let own = untargeted(&f, scope.chapter_id, v1, 10);
    let ids = stacked(&f, scope, [(v1, 20), (v2, 30)]);
    void(&f, one(ids[0]), 40).unwrap();
    assert_eq!(mark(&f, scope.chapter_id).unwrap().1, Some(v2.revision_id));
    void(&f, one(ids[1]), 50).unwrap();
    assert_eq!(mark(&f, scope.chapter_id).unwrap().0, own);
}

// Nghiệm thu P-F71 hàng 8: sửa bản của lần nào trước khi bỏ thì mốc cũng trở lại đúng, kể cả khi Doc đã đổi
// ngôn ngữ sau các lần đăng (P-G24).
#[test]
fn stacked_marks_are_unwound_after_an_edited_revision() {
    for tag in ["vi", "en"] {
        for (edited, authored) in [(0, true), (0, false), (1, true), (1, false)] {
            let (f, scope, v1) = setup();
            let v2 = f.save(v1.doc_id, "v2");
            let v3 = f.save(v1.doc_id, "v3");
            let own = authored.then(|| untargeted(&f, scope.chapter_id, v1, 10));
            let ids = stacked(&f, scope, [(v1, 20), (v2, 30)]);
            if tag != "vi" {
                f.change_language(v1.doc_id, tag);
            }
            let shown = || mark_in(&f, scope.chapter_id, tag);
            let change = PublicationEdit {
                revisions: Some(&[v3]),
                ..edit()
            };
            update_publication(&f.vault, ids[edited], &change, 40).unwrap();
            let current = [v2, v3][edited];
            assert_eq!(shown().unwrap().1, Some(current.revision_id));
            // Gửi lại không đổi mốc.
            let before = shown();
            update_publication(&f.vault, ids[edited], &change, 41).unwrap();
            assert_eq!(shown(), before);
            void(&f, one(ids[1]), 50).unwrap();
            void(&f, one(ids[0]), 60).unwrap();
            assert_eq!(shown().map(|row| row.0), own, "{tag}");
        }
    }
}

// Nghiệm thu P-F71 hàng 8: lần đăng cũ không có giờ ghi thì không phân biệt được với mốc tác giả tự đặt,
// nên giữ nguyên mốc. Hồi quy, xanh trên mã cũ.
#[test]
fn marks_under_an_untimed_publication_are_kept() {
    let forget_times = |f: &Fixture| {
        f.vault
            .write(DbFile::Workspace, |tx| {
                tx.execute("UPDATE pub_records SET recorded_utc_ms = NULL", [])?;
                Ok(())
            })
            .unwrap();
    };
    // Mốc tác giả trùng bản với lần đăng.
    let (f, scope, v1) = setup();
    let own = untargeted(&f, scope.chapter_id, v1, 10);
    let [only] = stacked(&f, scope, [(v1, 20)]);
    forget_times(&f);
    void(&f, one(only), 30).unwrap();
    assert_eq!(mark(&f, scope.chapter_id).unwrap().0, own);

    // Hai lần đăng chồng nhau: mốc của lần đầu còn lại, chấp nhận sót.
    let (f, scope, v1) = setup();
    let v2 = f.save(v1.doc_id, "v2");
    let ids = stacked(&f, scope, [(v1, 20), (v2, 30)]);
    forget_times(&f);
    void(&f, one(ids[1]), 40).unwrap();
    void(&f, one(ids[0]), 50).unwrap();
    assert_eq!(mark(&f, scope.chapter_id).unwrap().1, Some(v1.revision_id));
}

#[test]
fn case_4_a_voided_publication_keeps_its_revision_through_cleanup() {
    let (f, scope, rev) = setup();
    write(&f, rev.doc_id, &[(1, "auto", DEC_1)]);
    let chosen = PublishedRevision {
        doc_id: rev.doc_id,
        revision_id: Uuid::from_u128(1),
    };
    let id = record(&f, scope, Some(chosen), DEC_1, DEC_1 + HOUR);
    void(&f, one(id), DEC_1 + 2 * HOUR).unwrap();
    let later: Vec<_> = (2..=60)
        .map(|n| (n as u128, "auto", DEC_1 + n * HOUR))
        .collect();
    write(&f, rev.doc_id, &later);
    let year = DEC_1 + 365 * DAY;
    assert!(prune_history(&f.vault, year).unwrap().revisions_deleted > 0);
    restore_voided(&f, one(id), year).unwrap();
    let list = list_publications(&f.vault, scope).unwrap();
    assert_eq!(list[0].revisions, Some(vec![chosen]));
}

#[test]
fn case_5_refuses_while_a_later_event_refers_to_the_record() {
    let (f, scope, rev) = setup();
    let first = f.append_publication(scope, 1, None, "publish", 10, Some(rev));
    let removal = f.append_publication(scope, 2, Some(first), "unpublish", 20, None);
    let again = f.append_publication(scope, 3, Some(removal), "republish", 30, Some(rev));
    let named = |id: Uuid, reason: &str| vec![(id.to_string(), reason.to_owned())];
    let before = f.publication_ids(scope);
    assert_eq!(
        blocked_by(void(&f, one(first), 40).unwrap_err()),
        named(removal, "referenced")
    );
    assert_eq!(f.publication_ids(scope), before);
    for id in [again, removal, first] {
        void(&f, one(id), 50).unwrap();
    }
    assert_eq!(
        blocked_by(restore_voided(&f, one(removal), 60).unwrap_err()),
        named(first, "voided")
    );
    for id in [first, removal, again] {
        restore_voided(&f, one(id), 70).unwrap();
    }
    assert_eq!(f.publication_ids(scope), before);
}

pub(super) fn batch_req(
    f: &Fixture,
    target: Uuid,
    chapters: &[(ChapterId, PublishedRevision)],
) -> Value {
    let items: Vec<_> = chapters
        .iter()
        .zip(0..)
        .map(|((chapter_id, rev), day)| {
            json!({
                "chapter_id": chapter_id,
                "revisions": [{"doc_id": rev.doc_id, "revision_id": rev.revision_id}],
                "date": {"published_utc_ms": DEC_1 + day * 3 * DAY, "tz_offset_min": 420},
            })
        })
        .collect();
    json!({"op_id": OpId::new(), "context_id": f.context_id, "language_tag": "vi",
           "target_id": target, "items": items})
}

pub(super) fn add_many(f: &Fixture, req: &Value) -> Result<Value, AppError> {
    let req = serde_json::from_value(req.clone()).unwrap();
    pub_record_add_many(&f.vault, req, DEC_1 + 200 * DAY).map(|res| json!(res))
}

#[test]
fn case_6_records_thirty_two_chapters_or_nothing() {
    let f = Fixture::new();
    let target = create_target(&f.vault, f.story_id, "Blog", 3).unwrap();
    let chapters: Vec<_> = (0..32).map(|_| f.chapter()).collect();
    let days = |f: &Fixture| -> Vec<_> { page(f).records.iter().map(|r| r.local_day).collect() };
    let scope = f.scope(chapters[4].0, target, "vi");
    let taken = record(&f, scope, None, 10, 10);
    let mut req = batch_req(&f, target, &chapters);

    let blocked = add_many(&f, &req).unwrap();
    assert_eq!(blocked["kind"], "blocked");
    let names = blocked["chapters"].as_array().unwrap();
    assert_eq!(names.len(), 1);
    assert_eq!(names[0]["chapter_id"], json!(chapters[4].0));
    assert_eq!(names[0]["title"], chapter(&f, chapters[4].0).title);
    assert_eq!(page(&f).records.len(), 1);

    // Lần đã bỏ không còn làm vướng.
    void(&f, one(taken), 20).unwrap();
    // Một mục sai ở cuối thì không Chương nào được ghi.
    let good = req["items"][31].clone();
    req["items"][31]["date"]["published_utc_ms"] = json!(DEC_1 + 900 * DAY);
    assert_eq!(add_many(&f, &req).unwrap_err().code, "input.invalid");
    assert!(page(&f).records.is_empty());
    req["items"][31] = good;

    for _ in 0..2 {
        let done = add_many(&f, &req).unwrap();
        assert_eq!(done, json!({"kind": "recorded", "batch_id": req["op_id"]}));
    }
    let expected: Vec<_> = (0..32).map(|n| 30_000 + n * 3).collect();
    assert_eq!(days(&f), expected);
    assert_eq!(f.summary(target, "vi").published, 32);

    let mut other = req.clone();
    other["items"][0]["date"]["tz_offset_min"] = json!(0);
    assert_eq!(add_many(&f, &other).unwrap_err().code, "conflict.state");
    other = req.clone();
    other["items"].as_array_mut().unwrap().pop();
    assert_eq!(add_many(&f, &other).unwrap_err().code, "conflict.state");
    for items in [json!([]), json!([req["items"][0], req["items"][0]])] {
        let mut wrong = req.clone();
        wrong["op_id"] = json!(OpId::new());
        wrong["items"] = items;
        assert_eq!(add_many(&f, &wrong).unwrap_err().code, "input.invalid");
    }

    // Hoàn tác cả lượt; lần đã bỏ riêng trước đó không sống lại khi trả lại lượt.
    let batch = PublicationPick::Batch(serde_json::from_value(req["op_id"].clone()).unwrap());
    let single = page(&f).records[0].publication_id;
    let late = DEC_1 + 300 * DAY;
    void(&f, one(single), late).unwrap();
    for _ in 0..2 {
        void(&f, batch, late).unwrap();
    }
    assert!(page(&f).records.is_empty());
    assert_eq!(f.summary(target, "vi").published, 0);
    for _ in 0..2 {
        restore_voided(&f, batch, late).unwrap();
    }
    assert_eq!(days(&f), expected[1..]);
    let elsewhere = ContextId::from_bytes(*Uuid::new_v4().as_bytes());
    let error = void_publications(&f.vault, elsewhere, batch, late).unwrap_err();
    assert_eq!(error.code, "notfound.object");
}

#[test]
fn case_7_an_archived_chapter_keeps_its_name_and_number() {
    let f = Fixture::new();
    let target = create_target(&f.vault, f.story_id, "Blog", 3).unwrap();
    let (kept, rev) = f.chapter();
    let volume = f.volume();
    let (archived, archived_rev) = f.chapter_in(Some(volume));
    let before = chapter(&f, archived);
    record(&f, f.scope(kept, target, "vi"), Some(rev), 10, 10);
    let id = record(
        &f,
        f.scope(archived, target, "vi"),
        Some(archived_rev),
        20,
        20,
    );
    assert!(
        page(&f)
            .records
            .iter()
            .all(|r| r.archived_chapter.is_none())
    );
    lib_volume_delete(
        &f.vault,
        LibVolumeDeleteReq {
            op_id: OpId::new(),
            story_id: f.story_id,
            volume_id: volume,
            context_id: Some(f.context_id),
            mode: Some(VolumeDeleteMode::Archive),
            hide_turns: None,
        },
        30,
    )
    .unwrap();
    let records = page(&f).records;
    assert_eq!(records[0].archived_chapter, None);
    assert_eq!(records[1].publication_id, id);
    assert_eq!(
        records[1].archived_chapter,
        Some(ArchivedChapter {
            title: before.title,
            chapter_no: before.chapter_no,
            version_no: Some(1),
        })
    );
    assert_eq!(before.chapter_no, Some(2));
    // Như gắn bản: Quyển ở Lưu trữ thì không ghi được, lần đăng và số đã đăng còn nguyên.
    let error = void(&f, one(id), 40).unwrap_err();
    assert_eq!(error.code, "notfound.archived");
    assert_eq!(page(&f).records.len(), 2);
    assert_eq!(f.summary(target, "vi").published, 2);
}

#[test]
fn case_8_ready_marks_tell_updates_from_new_chapters() {
    let (f, scope, v1) = setup();
    confirm_readiness(&f.vault, scope, v1, 10).unwrap();
    let updates =
        |f: &Fixture| -> Vec<_> { page(f).readiness.iter().map(|r| r.is_update).collect() };
    assert_eq!(updates(&f), [Some(false)]);
    record(&f, scope, Some(v1), 20, 20);
    let v2 = f.fork_version(v1, 30);
    confirm_readiness(&f.vault, scope, v2, 40).unwrap();
    assert_eq!(updates(&f), [Some(true)]);
    // Ghi nhầm v2 rồi bỏ: v2 vẫn chờ đăng, không bị coi là đã đăng rồi.
    let wrong = record(&f, scope, Some(v2), 50, 50);
    assert!(updates(&f).is_empty());
    void(&f, one(wrong), 60).unwrap();
    assert_eq!(updates(&f), [Some(true)]);
    assert_eq!(chapter(&f, scope.chapter_id).published, Some(true));
}

#[test]
fn case_9_the_latest_label_wins_as_on_the_volume_page() {
    let (f, scope, rev) = setup();
    let stage = || json!(chapter(&f, scope.chapter_id))["stage"].clone();
    let confirm = |stage: &str, now| {
        let req = LibProgressConfirmReq {
            op_id: OpId::new(),
            context_id: scope.context_id,
            chapter_id: scope.chapter_id,
            language_tag: "vi".into(),
            stage_code: stage.into(),
            doc_id: Some(rev.doc_id),
            revision_id: Some(rev.revision_id),
        };
        lib_progress_confirm(&f.vault, req, now).unwrap();
    };
    assert_eq!(stage(), Value::Null);
    confirm("edited", 10);
    confirm("writing", 20);
    assert_eq!(stage(), "writing");
    // Sẵn sàng và Đã đăng là dấu riêng, không thay nhãn.
    confirm_readiness(&f.vault, scope, rev, 30).unwrap();
    record(&f, scope, Some(rev), 40, 40);
    assert_eq!(stage(), "writing");
    assert_eq!(chapter(&f, scope.chapter_id).published, Some(true));
    confirm("draft_done", 50);
    assert_eq!(stage(), "draft_done");
    // Cùng giờ thì mức thấp hơn, như `currentMark`.
    confirm("planned", 50);
    assert_eq!(stage(), "planned");
}

#[test]
fn case_9_the_published_sign_follows_removals_and_untargeted_marks() {
    let (f, scope, rev) = setup();
    let published = || chapter(&f, scope.chapter_id).published.unwrap();
    assert!(!published());
    untargeted(&f, scope.chapter_id, rev, 5);
    assert!(published());
    let first = f.append_publication(scope, 1, None, "publish", 10, Some(rev));
    f.append_publication(scope, 2, Some(first), "unpublish", 20, None);
    assert!(!published());
}

#[test]
fn case_11_a_disabled_feature_refuses_every_correction() {
    let (f, scope, rev) = setup();
    let id = record(&f, scope, Some(rev), 10, 10);
    let voided = record(&f, scope, Some(rev), 11, 11);
    void(&f, one(voided), 12).unwrap();
    let req = batch_req(&f, scope.target_id, &[f.chapter()]);
    f.set_enabled(ScopeTarget::Story(f.story_id), false);
    let before = json!(page(&f));
    for result in [
        update_publication(&f.vault, id, &edit(), 20),
        void(&f, one(id), 20),
        restore_voided(&f, one(voided), 20),
        add_many(&f, &req).map(|_| ()),
    ] {
        assert_eq!(result.unwrap_err().code, "module.off");
    }
    assert_eq!(json!(page(&f)), before);
    f.set_enabled(ScopeTarget::Story(f.story_id), true);
    // Lần đã bỏ không sửa, không gắn bản được; tắt Đăng kỳ thì mốc không đích không vướng nó.
    let late = update_publication(&f.vault, voided, &edit(), 30).unwrap_err();
    assert_eq!(late.code, "conflict.state");
    void(&f, one(id), 40).unwrap();
    untargeted(&f, scope.chapter_id, rev, 50);
    assert_eq!(chapter(&f, scope.chapter_id).published, Some(true));
}

// Nghiệm thu P-G22: đo lượt đọc ở 3.000 Chương, 45.000 bản lưu, 3.000 lần đăng.
#[test]
#[ignore = "3000 chapters, timing only"]
fn reads_three_thousand_chapters() {
    let f = Fixture::new();
    let target = create_target(&f.vault, f.story_id, "Blog", 3).unwrap();
    for n in 0..3_000_u128 {
        let (chapter, rev) = f.chapter();
        let writes: Vec<_> = (1..15)
            .map(|k| (n * 100 + k, "auto", DEC_1 + k as i64 * 3 * HOUR))
            .collect();
        write(&f, rev.doc_id, &writes);
        f.append_publication(
            f.scope(chapter, target, "vi"),
            1 << 64 | n,
            None,
            "publish",
            DEC_1,
            Some(rev),
        );
    }
    for _ in 0..3 {
        let start = std::time::Instant::now();
        let chapters = page(&f).chapters.len();
        eprintln!("read {chapters}: {:?}", start.elapsed());
    }
}

#[test]
#[ignore = "1000 chapters, timing only"]
fn records_a_thousand_chapters() {
    let f = Fixture::new();
    let target = create_target(&f.vault, f.story_id, "Blog", 3).unwrap();
    let chapters: Vec<_> = (0..1_000).map(|_| f.chapter()).collect();
    let mut req = batch_req(&f, target, &chapters);
    for item in req["items"].as_array_mut().unwrap() {
        item["date"]["published_utc_ms"] = json!(DEC_1);
    }
    let start = std::time::Instant::now();
    assert_eq!(add_many(&f, &req).unwrap()["kind"], "recorded");
    eprintln!("add 1000: {:?}", start.elapsed());
    let batch = PublicationPick::Batch(serde_json::from_value(req["op_id"].clone()).unwrap());
    let start = std::time::Instant::now();
    void(&f, batch, DEC_1 + 300 * DAY).unwrap();
    eprintln!("void 1000: {:?}", start.elapsed());
}

#[test]
fn case_11_a_read_only_vault_refuses_corrections_and_still_reads() {
    let (mut f, scope, rev) = setup();
    let id = record(&f, scope, Some(rev), 10, 10);
    let req = batch_req(&f, scope.target_id, &[f.chapter()]);
    f.reopen_read_only();
    for result in [
        update_publication(&f.vault, id, &edit(), 20),
        void(&f, one(id), 20),
        restore_voided(&f, one(id), 20),
        add_many(&f, &req).map(|_| ()),
    ] {
        assert_eq!(result.unwrap_err().code, "vault.read_only");
    }
    assert_eq!(page(&f).records.len(), 1);
}

// Nghiệm thu P-F77 ca 8k: Doc phần đứng trước Doc chính thì mốc vẫn theo Doc chính, sửa liên kết không dời mốc.
#[test]
fn the_mark_follows_the_main_doc_through_every_path() {
    for bound_later in [false, true] {
        let (f, scope, main) = setup();
        let part = f.save(f.attach_doc(scope.chapter_id, "vi"), "Phần hai");
        let both = [part, main];
        let id = if bound_later {
            let id = record(&f, scope, None, DEC_1, DEC_1);
            super::super::bind_publication(&f.vault, id, &both, DEC_1 + 1).unwrap();
            id
        } else {
            let publication = NewPublication {
                scope,
                revisions: &both,
                published_utc_ms: DEC_1,
                tz_offset_min: 0,
                published_link: None,
            };
            let op_id = OpId::new();
            super::super::record_publication(&f.vault, op_id, &publication, DEC_1).unwrap()
        };
        let before = mark(&f, scope.chapter_id).unwrap();
        assert_eq!(before.1, Some(main.revision_id));
        let linked = PublicationEdit {
            published_link: Some("https://example.com/12"),
            revisions: Some(&both),
            ..edit()
        };
        update_publication(&f.vault, id, &linked, DEC_1 + 2).unwrap();
        assert_eq!(mark(&f, scope.chapter_id), Some(before));
    }
}

// Ca kề bên: không có Doc chính thì mốc theo bản đầu, kể cả khi bản được gắn sau.
#[test]
fn a_record_without_the_main_doc_marks_its_first_revision() {
    let (f, scope, _) = setup();
    let [first, second] =
        ["Phần hai", "Phần ba"].map(|text| f.save(f.attach_doc(scope.chapter_id, "vi"), text));
    let id = record(&f, scope, None, DEC_1, DEC_1);
    super::super::bind_publication(&f.vault, id, &[first, second], DEC_1 + 1).unwrap();
    let revision = mark(&f, scope.chapter_id).unwrap().1;
    assert_eq!(revision, Some(first.revision_id));
}
