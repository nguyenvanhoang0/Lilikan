use rusqlite::params;
use uuid::Uuid;

use super::*;
use crate::{
    common::id::{DocId, OpId},
    foundation::{
        n1_vault::{
            archive::{ArchiveOperation, archive},
            storage::DbFile,
        },
        n2_library::{LibChapterMoveReq, lib_chapter_move},
        n6_framework::configuration::ModuleLevel,
    },
};

mod fixture;
use fixture::Fixture;

// Nghiệm thu P-M25: EN v2 giữ đúng mốc VI v1, kể cả khi VI v2 có nội dung mới.
#[test]
fn binds_the_selected_revision_only_to_the_requested_translation_version() {
    let f = Fixture::new();
    let r1 = f.save(f.vi_doc, "Nguồn đầu");
    f.add_version(f.vi_doc);
    f.save(f.vi_doc, "Nguồn ở bản hai");
    let en_v2 = f.add_version(f.en_doc);
    let vi_v1 = &f.versions(f.vi_doc)[0];
    let request = f.request(en_v2, vi_v1);

    let id = set_source(&f.vault, &request, 10).unwrap();
    assert_eq!(f.bindings(), vec![(id, true, 10)]);
    let rows = list_sources(&f.vault, f.context_id, f.en_doc).unwrap();
    assert_eq!(rows.len(), 2);
    assert!(rows[0].source.is_none());
    assert_eq!(rows[1].translated_version_id, en_v2);
    let active = rows[1].source.as_ref().unwrap();
    assert_eq!(active.source_binding_id, id);
    assert_eq!(
        active.reference,
        SourceReference::Revision {
            doc_id: f.vi_doc,
            revision_id: r1
        }
    );
    assert_eq!(
        active.version.as_ref().unwrap().version_id,
        vi_v1.version_id
    );
    assert_eq!(active.version.as_ref().unwrap().version_no, 1);
    assert_eq!(active.status, SourceStatus::Current);
}

// Nghiệm thu P-M25: lưu r2 trong đúng VI v1 chuyển EN v2 sang Cần rà và giữ r1.
#[test]
fn detects_a_new_tip_in_the_same_version() {
    let f = Fixture::new();
    let r1 = f.save(f.vi_doc, "Nguồn đầu");
    let vi_v1 = &f.versions(f.vi_doc)[0];
    let en_v2 = f.add_version(f.en_doc);
    let request = f.request(en_v2, vi_v1);
    f.seed_binding(&request);
    let r2 = f.save(f.vi_doc, "Nguồn đã sửa");
    let versions = f.versions(f.vi_doc);
    assert_ne!(r1, r2);
    assert_eq!(versions.len(), 1);
    assert_eq!(versions[0].version_id, vi_v1.version_id);
    assert_eq!(versions[0].tip_revision_id, r2);

    let active = binding(&f, en_v2);
    assert_eq!(active.status, SourceStatus::NeedsReview);
    assert_eq!(active.reference, request.source);
}

// Nghiệm thu P-M25: tên đọc theo ID sau đổi nhãn và chuyển Chương sang Quyển khác.
#[test]
fn reads_the_new_label_after_moving_the_source_chapter() {
    let f = Fixture::new();
    let vi_v1 = &f.versions(f.vi_doc)[0];
    let en_v2 = f.add_version(f.en_doc);
    let request = f.request(en_v2, vi_v1);
    let original = f.seed_binding(&request);
    let first_volume = f.add_volume();
    let second_volume = f.add_volume();
    for volume_id in [first_volume, second_volume] {
        lib_chapter_move(
            &f.vault,
            LibChapterMoveReq {
                op_id: OpId::new(),
                context_id: Some(f.context_id),
                story_id: f.story_id,
                chapter_id: f.chapter_id,
                volume_id: Some(volume_id),
                before_chapter_id: None,
            },
            11,
        )
        .unwrap();
    }
    f.vault
        .write(DbFile::Workspace, |tx| {
            // N4 chưa mở ca đổi nhãn; đặt tên mới vào fixture như sau khi N4 đã lưu.
            assert_eq!(
                tx.execute(
                    "UPDATE doc_versions SET label = ?1 WHERE version_id = ?2",
                    params!["Bản đầu", vi_v1.version_id.as_bytes()]
                )?,
                1
            );
            let placed: [u8; 16] = tx.query_row(
            "SELECT volume_id FROM chapter_placements WHERE context_id = ?1 AND chapter_id = ?2",
            params![f.context_id.to_bytes(), f.chapter_id.to_bytes()], |row| row.get(0),
        )?;
            assert_eq!(placed, second_volume.to_bytes());
            Ok(())
        })
        .unwrap();

    let active = binding(&f, en_v2);
    assert_eq!(active.reference, request.source);
    assert_eq!(active.version.unwrap().label.as_deref(), Some("Bản đầu"));
    assert_eq!(active.source_binding_id, original);
    assert_eq!(f.bindings(), vec![(original, true, 10)]);
}

// Nghiệm thu P-M25: từ chối lượt chưa xác nhận; đổi nguồn giữ cả hàng trước và lượt gửi lại.
#[test]
fn requires_confirmation_before_replacing_the_active_binding() {
    let f = Fixture::new();
    f.add_version(f.vi_doc);
    let vi = f.versions(f.vi_doc);
    let en_v2 = f.add_version(f.en_doc);
    let original = f.seed_binding(&f.request(en_v2, &vi[0]));
    let mut request = f.request(en_v2, &vi[1]);
    assert_eq!(
        set_source(&f.vault, &request, 11).unwrap_err().code,
        "input.invalid"
    );
    assert_eq!(f.bindings(), vec![(original, true, 10)]);

    request.confirmed = true;
    let replacement = set_source(&f.vault, &request, 12).unwrap();
    assert_eq!(set_source(&f.vault, &request, 13).unwrap(), replacement);
    assert_eq!(
        f.bindings(),
        vec![(original, false, 10), (replacement, true, 12)]
    );
    assert_eq!(binding(&f, en_v2).reference, request.source);
}

// Nghiệm thu P-M25: Doc khác nhưng cùng ngôn ngữ bị từ chối trước khi ghi.
#[test]
fn rejects_another_doc_with_the_same_language() {
    let f = Fixture::new();
    let second_vi = f
        .editor
        .ed_doc_create(crate::foundation::n3_editor::EdDocCreateReq {
            op_id: OpId::new(),
            context_id: f.context_id,
            volume_id: None,
            title: "Nguồn khác".into(),
            doc_kind: crate::foundation::n3_editor::DocKind::Prose,
            language_tag: "vi".into(),
        })
        .unwrap()
        .doc_id;
    let mut request = f.request(
        f.versions(second_vi)[0].version_id,
        &f.versions(f.vi_doc)[0],
    );
    request.translated_doc_id = second_vi;
    assert_eq!(
        set_source(&f.vault, &request, 10).unwrap_err().code,
        "input.invalid"
    );
    assert!(f.bindings().is_empty());
}

// Nghiệm thu P-M25: lưu trữ nguồn làm báo Thiếu bản nguồn, Doc dịch vẫn mở ở mốc đã lưu.
#[test]
fn reports_the_archived_source_without_preventing_opening_the_translation() {
    let f = Fixture::new();
    let en_v2 = f.add_version(f.en_doc);
    let translation_tip = f.save(f.en_doc, "Translation");
    let request = f.request(en_v2, &f.versions(f.vi_doc)[0]);
    let original = f.seed_binding(&request);
    f.vault
        .write(DbFile::Workspace, |tx| {
            archive(
                tx,
                &ArchiveOperation {
                    op_id: OpId::new(),
                    root_object_id: f.vi_doc.0,
                    reason: None,
                    now: 11,
                },
                &[],
            )
        })
        .unwrap();
    assert_eq!(f.open(f.en_doc).revision_id, translation_tip);

    let active = binding(&f, en_v2);
    assert_eq!(active.status, SourceStatus::SourceMissing);
    assert_eq!(active.reference, request.source);
    assert_eq!(f.bindings(), vec![(original, true, 10)]);
}

// Nghiệm thu P-M25: chỉ ghi khi lang.pair bật; đọc nguồn đã lưu với mô-đun tắt.
#[test]
fn keeps_reading_with_the_feature_disabled() {
    let f = Fixture::new();
    let en_v2 = f.add_version(f.en_doc);
    let request = f.request(en_v2, &f.versions(f.vi_doc)[0]);
    f.seed_binding(&request);
    f.set_level(ModuleLevel::Off);
    let error = set_source(&f.vault, &request, 11).unwrap_err();
    assert_eq!(error.code, "module.off");
    assert_eq!(binding(&f, en_v2).reference, request.source);
}

// Nghiệm thu P-M25: nguồn ngoài có hoặc không có URL đều mở lại được từ JSON đã lưu.
#[test]
fn round_trips_the_external_reference_without_emitting_an_event() {
    let f = Fixture::new();
    let versions = f.versions(f.en_doc);
    let en_v1 = versions[0].version_id;
    let en_v2 = f.add_version(f.en_doc);
    let event_count = || {
        f.vault
            .read(DbFile::Workspace, |conn| {
                Ok(
                    conn.query_row("SELECT COUNT(*) FROM core_events", [], |row| {
                        row.get::<_, i64>(0)
                    })?,
                )
            })
            .unwrap()
    };
    let events_before = event_count();
    for (version, url) in [
        (en_v1, None),
        (en_v2, Some("https://example.org/original".into())),
    ] {
        let mut request = f.request(version, &f.versions(f.vi_doc)[0]);
        request.source = SourceReference::External(ExternalSource {
            label: "Tư liệu nguồn".into(),
            url,
        });
        let id = set_source(&f.vault, &request, 10).unwrap();
        let active = binding(&f, version);
        assert_eq!(active.source_binding_id, id);
        assert_eq!(active.reference, request.source);
        assert_eq!(active.status, SourceStatus::Current);
        assert!(active.version.is_none());
    }
    assert_eq!(event_count(), events_before);
}

// Nghiệm thu P-M25: ID thiếu và mốc thuộc Doc khác trả đúng lỗi trước khi ghi.
#[test]
fn rejects_missing_ids_and_a_revision_of_another_doc() {
    let f = Fixture::new();
    let en_v1 = &f.versions(f.en_doc)[0];
    let vi_v1 = &f.versions(f.vi_doc)[0];
    let wrong_revision = f.request(en_v1.version_id, en_v1);
    assert_eq!(
        set_source(&f.vault, &wrong_revision, 10).unwrap_err().code,
        "input.invalid"
    );
    let wrong_version = f.request(vi_v1.version_id, vi_v1);
    assert_eq!(
        set_source(&f.vault, &wrong_version, 10).unwrap_err().code,
        "notfound.object"
    );
    let mut missing_doc = f.request(en_v1.version_id, vi_v1);
    missing_doc.source = SourceReference::Revision {
        doc_id: DocId::new(),
        revision_id: vi_v1.tip_revision_id,
    };
    assert_eq!(
        set_source(&f.vault, &missing_doc, 10).unwrap_err().code,
        "notfound.object"
    );
    missing_doc.source = SourceReference::Revision {
        doc_id: f.en_doc,
        revision_id: en_v1.tip_revision_id,
    };
    assert_eq!(
        set_source(&f.vault, &missing_doc, 10).unwrap_err().code,
        "input.invalid"
    );
    assert!(f.bindings().is_empty());
}

// Nghiệm thu P-M25: lỗi đúng lúc thêm hàng mới phải hoàn tác việc tắt hàng cũ.
#[test]
fn rolls_back_the_deactivation_when_the_replacement_insert_fails() {
    let f = Fixture::new();
    f.add_version(f.vi_doc);
    let vi = f.versions(f.vi_doc);
    let en_v2 = f.add_version(f.en_doc);
    let original = f.seed_binding(&f.request(en_v2, &vi[0]));
    f.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute_batch(
                "CREATE TRIGGER fail_replacement BEFORE INSERT ON tr_sources
            WHEN EXISTS (SELECT 1 FROM tr_sources WHERE active = 0)
            BEGIN SELECT RAISE(ABORT, 'replacement after deactivation'); END;",
            )?;
            Ok(())
        })
        .unwrap();
    let mut request = f.request(en_v2, &vi[1]);
    request.confirmed = true;
    let error = set_source(&f.vault, &request, 11).unwrap_err();
    assert!(format!("{error:?}").contains("replacement after deactivation"));
    assert_eq!(f.bindings(), vec![(original, true, 10)]);
}

// Nghiệm thu P-M25: mốc thiếu vẫn giữ định danh đã liên kết để đọc và chẩn đoán.
#[test]
fn reports_missing_revision_with_its_binding_intact() {
    let f = Fixture::new();
    let old_revision = f.save(f.vi_doc, "Nguồn đầu");
    let en_v2 = f.add_version(f.en_doc);
    let request = f.request(en_v2, &f.versions(f.vi_doc)[0]);
    let original = f.seed_binding(&request);
    f.save(f.vi_doc, "Nguồn đã sửa");
    f.simulate_missing_revision(old_revision);

    let active = binding(&f, en_v2);
    assert_eq!(active.status, SourceStatus::SourceMissing);
    assert_eq!(active.reference, request.source);
    assert_eq!(active.source_binding_id, original);
    assert!(active.version.is_none());
}

fn binding(f: &Fixture, version_id: Uuid) -> ActiveSource {
    list_sources(&f.vault, f.context_id, f.en_doc)
        .unwrap()
        .into_iter()
        .find(|row| row.translated_version_id == version_id)
        .unwrap()
        .source
        .unwrap()
}
