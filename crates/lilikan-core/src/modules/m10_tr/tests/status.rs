//! Nghiệm thu P-K33: danh sách của Truyện và khung đọc trả cùng một trạng thái cho mỗi bản dịch.
use super::*;
use crate::foundation::n4_versions::{VerListReq, ver_list};

/// Một bản dịch tạo từ mốc đầu của bản gốc, đọc qua cả ba lệnh.
struct Pair {
    f: Fixture,
    translated: DocId,
}

impl Pair {
    /// Bản gốc có chữ, bản dịch còn trống.
    fn blank() -> Self {
        let f = Fixture::new();
        f.save(f.vi_doc, "Chương mười hai.");
        let request = CreateTranslationReq {
            op_id: OpId::new(),
            context_id: f.context_id,
            source_doc_id: f.vi_doc,
            source_revision_id: f.versions(f.vi_doc)[0].tip_revision_id,
            language_tag: "en".into(),
            title: "Chapter 12".into(),
        };
        let translated = create_translation(&f.vault, &request, 30).unwrap().doc_id;
        Self { f, translated }
    }

    fn reviewed() -> Self {
        let p = Self::blank();
        p.f.save(p.translated, "Chapter twelve.");
        p.review(0).unwrap();
        p
    }

    fn write(&self, text: &str) {
        self.f.save(self.f.vi_doc, text);
    }

    fn tip(&self, doc: DocId, version: usize) -> Uuid {
        self.f.versions(doc)[version].tip_revision_id
    }

    /// Xác nhận đã rà với đầu của phiên bản nguồn ở vị trí `source_version`.
    fn review(&self, source_version: usize) -> Result<Uuid, crate::common::error::AppError> {
        record_review(
            &self.f.vault,
            &RecordReviewReq {
                op_id: OpId::new(),
                context_id: self.f.context_id,
                translated_version_id: self.f.versions(self.translated)[0].version_id,
                source_revision_id: self.tip(self.f.vi_doc, source_version),
                translated_revision_id: self.tip(self.translated, 0),
            },
            60,
        )
    }

    fn bind(&self, source: SourceReference) {
        let request = SetSourceReq {
            op_id: OpId::new(),
            context_id: self.f.context_id,
            translated_doc_id: self.translated,
            translated_version_id: self.f.versions(self.translated)[0].version_id,
            source,
            confirmed: true,
        };
        set_source(&self.f.vault, &request, 40).unwrap();
    }

    fn bind_version(&self, source_version: usize) {
        self.bind(SourceReference::Revision {
            doc_id: self.f.vi_doc,
            revision_id: self.tip(self.f.vi_doc, source_version),
        });
    }

    /// Ghim bản chính; chỗ đang viết giữ nguyên.
    fn pin_main(&self, version: usize) {
        let history = ver_list(
            &self.f.vault,
            VerListReq {
                context_id: self.f.context_id,
                doc_id: self.f.vi_doc,
            },
        )
        .unwrap();
        ver_set_main(
            &self.f.vault,
            VerSetMainReq {
                op_id: OpId::new(),
                context_id: self.f.context_id,
                doc_id: self.f.vi_doc,
                expected_rev: history.working_revision_id,
                version_id: Some(history.versions[version].version_id),
            },
            50,
        )
        .unwrap();
    }

    fn listed(&self) -> TrStoryTranslation {
        story_status(
            &self.f.vault,
            &TrStoryStatusReq {
                context_id: self.f.context_id,
                story_id: self.f.story_id,
            },
        )
        .unwrap()
        .chapters
        .into_iter()
        .flat_map(|chapter| chapter.translations)
        .find(|item| item.doc_id == self.translated)
        .unwrap()
    }

    fn panel(&self) -> Option<ActiveSource> {
        list_sources(&self.f.vault, self.f.context_id, self.translated)
            .unwrap()
            .remove(0)
            .source
    }

    // Ca 7: mọi ca đọc trạng thái qua hàm này, nên danh sách lệch khung ở ca nào thì ca đó đỏ.
    fn status(&self) -> TrTranslationStatus {
        let panel = self.panel();
        let beside_original =
            list_translations(&self.f.vault, self.f.context_id, self.f.vi_doc).unwrap();
        for row in beside_original.translations {
            assert_eq!(Some(row.source), panel);
        }
        let shown = match panel {
            None => TrTranslationStatus::Unsourced,
            Some(source) => match source.status {
                Some(SourceStatus::Current) if source.review.is_some() => {
                    TrTranslationStatus::Reviewed
                }
                Some(SourceStatus::Current | SourceStatus::Unreviewed) | None => {
                    TrTranslationStatus::Unreviewed
                }
                Some(SourceStatus::NeedsReview) => TrTranslationStatus::NeedsReview,
                Some(SourceStatus::SourceMissing) => TrTranslationStatus::SourceMissing,
            },
        };
        let listed = self.listed();
        assert_eq!(listed.status, shown, "story list and panel disagree");
        listed.status
    }

    /// Số của phiên bản nguồn đang đem ra so.
    fn compared(&self) -> Option<i64> {
        self.panel()?
            .compared_version
            .map(|version| version.version_no)
    }
}

// Nghiệm thu P-K33 ca 1, 2, 4: v2 chưa sửa thì vẫn đã rà, viết tiếp ở v2 thì cần rà, chữ về như cũ thì hết.
#[test]
fn writing_in_a_new_source_version_asks_for_a_review_in_both_places() {
    let p = Pair::reviewed();
    assert_eq!(p.status(), TrTranslationStatus::Reviewed);

    p.f.add_version(p.f.vi_doc);
    assert_eq!(p.status(), TrTranslationStatus::Reviewed);

    p.write("Chương mười hai, bản hai.");
    assert_eq!(p.status(), TrTranslationStatus::NeedsReview);
    assert_eq!(p.compared(), Some(2));
    // Nguồn đã gắn không tự đổi theo phiên bản đem ra so.
    assert_eq!(p.panel().unwrap().version.unwrap().version_no, 1);

    p.write("Chương mười hai.");
    assert_eq!(p.status(), TrTranslationStatus::Reviewed);
    assert_eq!(p.compared(), Some(2));
}

// Nghiệm thu P-K33 ca 3: bản chính vẫn là v1 thì chữ ở v2 chỉ là gợi ý.
#[test]
fn a_draft_version_beside_the_main_one_is_only_a_hint() {
    let p = Pair::reviewed();
    p.pin_main(0);
    p.f.add_version(p.f.vi_doc);
    p.write("Viết thử ở bản hai.");
    assert_eq!(p.status(), TrTranslationStatus::Reviewed);
    assert!(p.listed().source_has_newer_version);
    assert_eq!(p.compared(), Some(1));

    // Đặt v2 làm bản chính thì v2 thành bản phải theo.
    p.pin_main(1);
    assert_eq!(p.status(), TrTranslationStatus::NeedsReview);
    assert_eq!(p.compared(), Some(2));
}

// Nghiệm thu P-K33 ca 3b: bản dịch theo phiên bản mới hơn bản chính thì so với chính phiên bản đó.
#[test]
fn a_translation_of_a_version_newer_than_the_main_one_follows_that_version() {
    let p = Pair::reviewed();
    p.pin_main(0);
    p.f.add_version(p.f.vi_doc);
    p.write("Bản hai.");
    p.bind_version(1);
    p.review(1).unwrap();
    assert_eq!(p.status(), TrTranslationStatus::Reviewed);
    assert_eq!(p.compared(), Some(2));
    p.write("Bản hai, sửa tiếp.");
    assert_eq!(p.status(), TrTranslationStatus::NeedsReview);
    assert_eq!(p.compared(), Some(2));
}

// Nghiệm thu P-K33 ca 5: rà theo v2 phải đổi nguồn trước; lượt rà vẫn từ chối mốc của phiên bản khác.
#[test]
fn reviewing_the_new_version_goes_through_a_source_change() {
    let p = Pair::reviewed();
    p.f.add_version(p.f.vi_doc);
    p.write("Bản hai.");
    assert_eq!(p.status(), TrTranslationStatus::NeedsReview);
    assert_eq!(p.review(1).unwrap_err().code, "input.invalid");

    p.bind_version(1);
    assert_eq!(p.status(), TrTranslationStatus::Unreviewed);
    p.review(1).unwrap();
    assert_eq!(p.status(), TrTranslationStatus::Reviewed);
}

// Nghiệm thu P-K33 ca 5b: bản trống chưa có gì để rà lại, kể cả khi từng được đánh dấu đã rà.
#[test]
fn a_blank_translation_stays_unreviewed_when_the_source_moves_on() {
    let p = Pair::blank();
    assert_eq!(p.status(), TrTranslationStatus::Unreviewed);
    p.write("Chương mười hai, viết tiếp.");
    assert_eq!(p.status(), TrTranslationStatus::Unreviewed);
    assert_eq!(p.panel().unwrap().status, Some(SourceStatus::Unreviewed));

    p.review(0).unwrap();
    assert_eq!(p.status(), TrTranslationStatus::Reviewed);
    p.write("Chương mười hai, viết tiếp nữa.");
    assert_eq!(p.status(), TrTranslationStatus::Unreviewed);

    p.f.save(p.translated, "Chapter twelve.");
    assert_eq!(p.status(), TrTranslationStatus::NeedsReview);
}

// Nghiệm thu P-K33 ca 6 (hồi quy, xanh trên mã cũ): nguồn ngoài, mất nguồn, chưa có nguồn, chưa rà.
#[test]
fn missing_external_and_absent_sources_read_the_same_in_both_places() {
    let p = Pair::blank();
    p.f.save(p.translated, "Chapter twelve.");
    assert_eq!(p.status(), TrTranslationStatus::Unreviewed);
    p.write("Chương mười hai, đã sửa.");
    assert_eq!(p.status(), TrTranslationStatus::NeedsReview);

    p.f.vault
        .write(DbFile::Workspace, |tx| {
            let request = ArchiveOperation {
                op_id: OpId::new(),
                root_object_id: p.f.vi_doc.0,
                reason: None,
                now: 70,
            };
            archive(tx, &request, &[])
        })
        .unwrap();
    let panel = p.panel().unwrap();
    assert_eq!(panel.status, Some(SourceStatus::SourceMissing));
    assert_eq!(p.listed().status, TrTranslationStatus::SourceMissing);
    assert_eq!(panel.compared_version, None);

    let p = Pair::reviewed();
    p.bind(SourceReference::External(ExternalSource {
        label: "Bản in".into(),
        url: None,
    }));
    assert_eq!(p.status(), TrTranslationStatus::Unreviewed);
    assert_eq!(p.compared(), None);

    // Phiên bản mới chưa gắn nguồn của một bản dịch còn ở Chương.
    let p = Pair::reviewed();
    p.f.add_version(p.translated);
    p.f.save(p.translated, "Chapter twelve, second pass.");
    let versions = list_sources(&p.f.vault, p.f.context_id, p.translated).unwrap();
    assert_eq!(versions[1].source, None);
    assert_eq!(p.listed().status, TrTranslationStatus::Unsourced);
}
