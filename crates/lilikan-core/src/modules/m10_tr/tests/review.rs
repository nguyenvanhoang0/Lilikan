use super::*;
use crate::{
    common::error::AppError,
    foundation::{
        n3_editor::SaveKind,
        n4_versions::{VerListReq, prune_history, ver_list},
    },
};

/// EN v1 dịch từ mốc đầu của VI v1, chưa rà lần nào.
struct Linked {
    f: Fixture,
    en: Uuid,
    bound: Uuid,
}

impl Linked {
    fn new() -> Self {
        let f = Fixture::new();
        let bound = f.save(f.vi_doc, "Mốc r3");
        f.save(f.en_doc, "First draft");
        let en = f.versions(f.en_doc)[0].version_id;
        set_source(&f.vault, &f.request(en, &f.versions(f.vi_doc)[0]), 10).unwrap();
        Self { f, en, bound }
    }

    fn tip(&self, doc: DocId) -> Uuid {
        self.f.versions(doc)[0].tip_revision_id
    }

    /// Đúng hai mốc đang là đầu, như màn đối chiếu vừa đọc.
    fn seen(&self) -> RecordReviewReq {
        RecordReviewReq {
            op_id: OpId::new(),
            context_id: self.f.context_id,
            translated_version_id: self.en,
            source_revision_id: self.tip(self.f.vi_doc),
            translated_revision_id: self.tip(self.f.en_doc),
        }
    }

    fn review(&self, now: i64) -> Uuid {
        record_review(&self.f.vault, &self.seen(), now).unwrap()
    }

    fn source(&self) -> ActiveSource {
        binding(&self.f, self.en)
    }

    fn bind(&self, source: SourceReference, now: i64) -> Uuid {
        let request = SetSourceReq {
            op_id: OpId::new(),
            context_id: self.f.context_id,
            translated_doc_id: self.f.en_doc,
            translated_version_id: self.en,
            source,
            confirmed: true,
        };
        set_source(&self.f.vault, &request, now).unwrap()
    }

    fn reference(&self, revision_id: Uuid) -> SourceReference {
        SourceReference::Revision {
            doc_id: self.f.vi_doc,
            revision_id,
        }
    }

    fn external(&self) -> SourceReference {
        SourceReference::External(ExternalSource {
            label: "Bản in".into(),
            url: None,
        })
    }

    fn count(&self) -> i64 {
        self.f
            .vault
            .read(DbFile::Workspace, |db| {
                Ok(db.query_row("SELECT count(*) FROM tr_reviews", [], |r| r.get(0))?)
            })
            .unwrap()
    }

    fn archive(&self, id: Uuid) {
        let request = ArchiveOperation {
            op_id: OpId::new(),
            root_object_id: id,
            reason: None,
            now: 40,
        };
        self.f
            .vault
            .write(DbFile::Workspace, |tx| archive(tx, &request, &[]))
            .unwrap();
    }
}

fn field(error: &AppError) -> Option<&str> {
    Some(error.fields.as_ref()?.first()?.field.as_str())
}

// Nghiệm thu P-M74 ca 1, 2: rà ở r7, sửa bản dịch, rồi sửa nguồn; mở lại kho giữa các bước.
#[test]
fn review_clears_needs_review_and_reports_each_side_across_reopen() {
    let mut l = Linked::new();
    let bound = l.reference(l.bound);
    assert_eq!(l.source().status, Some(SourceStatus::Current));
    assert_eq!(l.source().review, None);

    let r7 = l.f.save(l.f.vi_doc, "Mốc r7");
    assert_eq!(l.source().status, Some(SourceStatus::NeedsReview));
    assert_eq!(l.source().review, None);

    let translated = l.tip(l.f.en_doc);
    let id = l.review(20);
    l.f = l.f.reopen();
    let after = l.source();
    assert_eq!(after.status, Some(SourceStatus::Current));
    assert_eq!(after.reference, bound);
    assert_eq!(after.version.unwrap().version_no, 1);
    assert_eq!(
        after.review,
        Some(SourceReview {
            review_id: id,
            source_revision_id: r7,
            translated_revision_id: translated,
            reviewed_utc_ms: 20,
            translation_changed: false,
        })
    );

    l.f.save(l.f.en_doc, "Edited after the review");
    l.f = l.f.reopen();
    assert_eq!(l.source().status, Some(SourceStatus::Current));
    assert!(l.source().review.unwrap().translation_changed);

    // Hai phía cùng đổi thì báo cả hai.
    l.f.save(l.f.vi_doc, "Mốc r8");
    l.f = l.f.reopen();
    let after = l.source();
    assert_eq!(after.status, Some(SourceStatus::NeedsReview));
    assert_eq!(after.reference, bound);
    assert!(after.review.unwrap().translation_changed);
    assert_eq!(l.f.bindings().len(), 1);
}

// Nghiệm thu P-M74 ca 3, 4, 17: lượt mới nhất quyết định; chỉ hoàn tác được lượt mới nhất.
#[test]
fn latest_review_wins_and_only_it_can_be_undone() {
    let l = Linked::new();
    l.f.save(l.f.vi_doc, "Mốc r7");
    let first = l.review(20);
    l.f.save(l.f.vi_doc, "Mốc r9");
    assert_eq!(l.source().status, Some(SourceStatus::NeedsReview));
    let second = l.review(30);
    assert_eq!(l.source().status, Some(SourceStatus::Current));
    assert_eq!(l.source().review.unwrap().review_id, second);
    assert_eq!(l.count(), 2);

    let error = undo_review(&l.f.vault, first).unwrap_err();
    assert_eq!(error.code, "conflict.state");
    assert_eq!(l.count(), 2);

    undo_review(&l.f.vault, second).unwrap();
    assert_eq!(l.source().status, Some(SourceStatus::NeedsReview));
    assert_eq!(l.source().review.unwrap().review_id, first);
    for missing in [second, Uuid::new_v4()] {
        let error = undo_review(&l.f.vault, missing).unwrap_err();
        assert_eq!(error.code, "notfound.object");
    }
    undo_review(&l.f.vault, first).unwrap();
    assert_eq!(l.source().review, None);
    assert_eq!(l.source().status, Some(SourceStatus::NeedsReview));
}

// Nghiệm thu P-M74 ca 5: mốc đang hiện trên màn đã cũ ở một trong hai phía.
#[test]
fn rejects_a_stale_revision_on_either_side() {
    let l = Linked::new();
    l.f.save(l.f.vi_doc, "Mốc r7");
    let old_source = l.seen();
    l.f.save(l.f.vi_doc, "Mốc r8");
    let old_translation = l.seen();
    l.f.save(l.f.en_doc, "Edited");
    for (mut stale, fresh) in [(old_source, l.seen()), (old_translation, l.seen())] {
        // Mỗi lượt chỉ để cũ một phía.
        if stale.source_revision_id != fresh.source_revision_id {
            stale.translated_revision_id = fresh.translated_revision_id;
        }
        let error = record_review(&l.f.vault, &stale, 20).unwrap_err();
        assert_eq!(error.code, "conflict.stale");
    }
    assert_eq!(l.count(), 0);
}

// Nghiệm thu P-M74 ca 6: mốc thuộc phiên bản khác, kể cả khi nó là đầu của phiên bản đó.
#[test]
fn rejects_revisions_outside_the_two_versions() {
    let l = Linked::new();
    let good = l.seen();
    l.f.add_version(l.f.vi_doc);
    let vi_v2 = l.f.save(l.f.vi_doc, "VI v2");
    l.f.add_version(l.f.en_doc);
    let en_v2 = l.f.save(l.f.en_doc, "EN v2");
    for (source, translated, name) in [
        (vi_v2, good.translated_revision_id, "source_revision_id"),
        (en_v2, good.translated_revision_id, "source_revision_id"),
        (
            Uuid::new_v4(),
            good.translated_revision_id,
            "source_revision_id",
        ),
        (good.source_revision_id, en_v2, "translated_revision_id"),
        (good.source_revision_id, vi_v2, "translated_revision_id"),
    ] {
        let request = RecordReviewReq {
            op_id: OpId::new(),
            source_revision_id: source,
            translated_revision_id: translated,
            ..good
        };
        let error = record_review(&l.f.vault, &request, 20).unwrap_err();
        assert_eq!(error.code, "input.invalid");
        assert_eq!(field(&error), Some(name));
    }
    assert_eq!(l.count(), 0);
}

// Nghiệm thu P-M74 ca 7, 8: liên kết mới không mang theo lượt rà, kể cả khi trỏ lại đúng mốc cũ.
#[test]
fn a_new_binding_starts_without_reviews() {
    let l = Linked::new();
    l.f.save(l.f.vi_doc, "Mốc r7");
    let old = l.review(20);
    l.f.add_version(l.f.vi_doc);
    let vi_v2 = l.f.save(l.f.vi_doc, "VI v2");

    l.bind(l.reference(vi_v2), 30);
    assert_eq!(l.source().status, Some(SourceStatus::Current));
    assert_eq!(l.source().review, None);

    l.bind(l.reference(l.bound), 31);
    assert_eq!(l.source().status, Some(SourceStatus::NeedsReview));
    assert_eq!(l.source().review, None);
    // Lượt rà của liên kết cũ là lịch sử, không hoàn tác được nữa.
    let error = undo_review(&l.f.vault, old).unwrap_err();
    assert_eq!(error.code, "conflict.state");
    assert_eq!(l.count(), 1);
}

// Nghiệm thu P-M74 ca 9, sửa theo P-K33 ca 1, 3: có VI v2 nhưng VI v1 không đổi.
#[test]
fn a_newer_source_version_asks_for_a_review_only_once_it_is_the_main_one() {
    let l = Linked::new();
    l.f.save(l.f.vi_doc, "Mốc r7");
    l.review(20);
    let v1 = l.f.versions(l.f.vi_doc)[0].version_id;
    l.f.add_version(l.f.vi_doc);
    let expected_rev = l.f.save(l.f.vi_doc, "VI v2");
    assert_eq!(l.source().status, Some(SourceStatus::NeedsReview));
    assert!(!l.source().review.unwrap().translation_changed);

    let request = VerSetMainReq {
        op_id: OpId::new(),
        context_id: l.f.context_id,
        doc_id: l.f.vi_doc,
        expected_rev,
        version_id: Some(v1),
    };
    ver_set_main(&l.f.vault, request, 21).unwrap();
    assert_eq!(l.source().status, Some(SourceStatus::Current));
}

// Nghiệm thu P-M74 ca 10: nguồn ngoài, chưa có nguồn, Doc nguồn ở Lưu trữ.
#[test]
fn needs_an_open_internal_source() {
    let l = Linked::new();
    let mut unlinked = l.seen();
    unlinked.translated_version_id = l.f.add_version(l.f.en_doc);
    unlinked.translated_revision_id = l.f.versions(l.f.en_doc)[1].tip_revision_id;
    let error = record_review(&l.f.vault, &unlinked, 20).unwrap_err();
    assert_eq!(error.code, "notfound.object");
    unlinked.translated_version_id = Uuid::new_v4();
    let error = record_review(&l.f.vault, &unlinked, 20).unwrap_err();
    assert_eq!(error.code, "notfound.object");

    let request = l.seen();
    l.bind(l.external(), 21);
    let error = record_review(&l.f.vault, &request, 22).unwrap_err();
    assert_eq!(error.code, "input.invalid");
    l.bind(l.reference(l.bound), 23);
    l.archive(l.f.vi_doc.0);
    let error = record_review(&l.f.vault, &request, 24).unwrap_err();
    assert_eq!(error.code, "notfound.archived");
    assert_eq!(l.count(), 0);
}

// Nghiệm thu P-M74 ca 10: chỉ phiên bản nguồn ở Lưu trữ, Doc nguồn vẫn mở.
#[test]
fn an_archived_source_version_is_closed_for_review() {
    let l = Linked::new();
    let vi = l.f.versions(l.f.vi_doc)[0].version_id;
    ver_set_main(
        &l.f.vault,
        VerSetMainReq {
            op_id: OpId::new(),
            context_id: l.f.context_id,
            doc_id: l.f.vi_doc,
            expected_rev: l.bound,
            version_id: Some(vi),
        },
        6,
    )
    .unwrap();
    let vi_v2 = l.f.add_version(l.f.vi_doc);
    let revision = l.f.save(l.f.vi_doc, "VI v2");
    l.bind(l.reference(revision), 11);
    let request = RecordReviewReq {
        source_revision_id: revision,
        ..l.seen()
    };
    l.archive(vi_v2);
    let error = record_review(&l.f.vault, &request, 20).unwrap_err();
    assert_eq!(error.code, "notfound.archived");
    assert_eq!(l.count(), 0);
}

// Nghiệm thu P-M74 ca 11: gửi lại nhận ra trước khi so mốc; cùng op_id với mốc khác là xung đột.
#[test]
fn resend_returns_the_same_review_even_after_the_source_moved() {
    let l = Linked::new();
    let r7 = l.f.save(l.f.vi_doc, "Mốc r7");
    let request = l.seen();
    let id = record_review(&l.f.vault, &request, 20).unwrap();
    assert_eq!(id, request.op_id.0);
    assert_eq!(record_review(&l.f.vault, &request, 21).unwrap(), id);
    let r8 = l.f.save(l.f.vi_doc, "Mốc r8");
    assert_eq!(record_review(&l.f.vault, &request, 22).unwrap(), id);
    let changed = RecordReviewReq {
        source_revision_id: r8,
        ..request
    };
    let error = record_review(&l.f.vault, &changed, 23).unwrap_err();
    assert_eq!(error.code, "conflict.state");
    assert_eq!(l.count(), 1);
    let review = l.source().review.unwrap();
    assert_eq!(
        (review.source_revision_id, review.reviewed_utc_ms),
        (r7, 20)
    );
}

// Nghiệm thu P-M74 ca 12: tắt lang.pair vẫn đọc được lượt rà, không ghi và không hoàn tác.
#[test]
fn feature_off_keeps_reading_only() {
    let l = Linked::new();
    let id = l.review(20);
    l.f.set_level(ModuleLevel::Off);
    assert_eq!(l.source().review.unwrap().review_id, id);
    for error in [
        record_review(&l.f.vault, &l.seen(), 21).unwrap_err(),
        undo_review(&l.f.vault, id).unwrap_err(),
    ] {
        assert_eq!(error.code, "module.off");
        assert_eq!(error.detail.as_deref(), Some("lang.pair"));
    }
    assert_eq!(l.count(), 1);
}

// Nghiệm thu P-M74 ca 13: giờ máy lùi giữa hai lượt.
#[test]
fn write_order_beats_a_clock_moved_back() {
    let l = Linked::new();
    l.review(1_000);
    l.f.save(l.f.vi_doc, "Mốc r7");
    let second = l.review(5);
    let source = l.source();
    assert_eq!(source.status, Some(SourceStatus::Current));
    assert_eq!(source.review.unwrap().review_id, second);
}

// Nghiệm thu P-M74 ca 14: hồi quy, phép dọn đọc khóa ngoại nên giữ cả hai mốc đã rà.
#[test]
fn pruning_keeps_both_reviewed_revisions() {
    let l = Linked::new();
    let defaults: toml::Value = toml::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/sqlite/tham_so_mac_dinh.toml"
    )))
    .unwrap();
    let limit = defaults["lich_su"]["moc_ky_thuat_so_luong"]["gia_tri"]
        .as_integer()
        .unwrap();
    // Mốc tự lưu ngay trước mốc đã rà không ai trỏ tới, làm đối chứng cho phép dọn.
    let docs = [l.f.vi_doc, l.f.en_doc];
    let loose = docs.map(|doc| l.f.save_as(doc, "Không ai trỏ", SaveKind::Auto));
    let reviewed = docs.map(|doc| l.f.save_as(doc, "Đã rà", SaveKind::Auto));
    let id = l.review(20);
    for doc in docs {
        for index in 0..=limit {
            l.f.save_as(doc, &format!("Tự lưu {index}"), SaveKind::Auto);
        }
    }
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap();
    prune_history(&l.f.vault, i64::try_from(now.as_millis()).unwrap()).unwrap();
    for (index, doc_id) in docs.into_iter().enumerate() {
        let request = VerListReq {
            context_id: l.f.context_id,
            doc_id,
        };
        let kept = ver_list(&l.f.vault, request).unwrap().revisions;
        assert!(kept.iter().all(|r| r.revision_id != loose[index]));
        assert!(kept.iter().any(|r| r.revision_id == reviewed[index]));
    }
    assert_eq!(l.source().review.unwrap().review_id, id);
}
