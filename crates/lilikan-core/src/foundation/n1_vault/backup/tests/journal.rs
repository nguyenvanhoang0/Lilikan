//! P-G65: nhật ký hỏng không loại gói khỏi danh sách, nhưng gói đó không còn phủ và nhường chỗ khi dọn.

use super::*;
use crate::foundation::n1_vault::backup::{
    BackupStatus, FoundBackup, GenerationJournal, discover_backup,
};

const LIBRARY: PackageScope = PackageScope::Library;

fn automatic(destination: &Path) -> BackupRequest<'_> {
    BackupRequest {
        policy: BackupPolicy::CatchUp,
        journal_last_write: Some(&|_| Ok(Some(77))),
        ..manual(destination, LIBRARY)
    }
}

/// Phiên bản cấu hình khác nhau thì nội dung không đổi vẫn ra gói mới.
fn publish_version(fixture: &Fixture, config_version: usize) -> BackupGeneration {
    let req = BackupRequest {
        config_version: u32::try_from(config_version).unwrap(),
        ..automatic(&fixture.destination)
    };
    publish(fixture, &req)
}

fn listed(fixture: &Fixture) -> BackupStatus {
    Backup::new(&fixture.vault, fixture.clock.as_ref())
        .status(&automatic(&fixture.destination), &CodecRegistry::default())
        .unwrap()
}

fn damage(generation: &BackupGeneration) {
    fs::write(generation.directory.join(publications::JOURNAL), b"broken").unwrap();
}

fn remove(generation: &BackupGeneration) {
    fs::remove_file(generation.directory.join(publications::JOURNAL)).unwrap();
}

// Ca 4b, 4c: truyện không đổi, gói còn trong danh sách, lượt kế vẫn tạo gói có nhật ký tốt.
#[test]
fn a_bad_journal_keeps_the_generation_listed_but_not_covered() {
    type Break = fn(&BackupGeneration);
    let cases: [(Break, GenerationJournal); 2] = [
        (damage, GenerationJournal::Damaged),
        (remove, GenerationJournal::Missing),
    ];
    for (break_journal, expected) in cases {
        let fixture = Fixture::new();
        let req = automatic(&fixture.destination);
        let first = publish(&fixture, &req);
        assert_eq!(
            first.journal,
            GenerationJournal::Present { through_utc_ms: 77 }
        );
        assert_eq!(publish(&fixture, &req).id, first.id);
        assert_eq!(listed(&fixture).state, BackupState::UpToDate);

        break_journal(&first);
        let status = listed(&fixture);
        assert_eq!(status.state, BackupState::Pending);
        assert_eq!(status.generations.len(), 1);
        assert_eq!(status.generations[0].journal, expected);
        let FoundBackup::Library(found) =
            discover_backup(&fixture.destination, fixture.clock.as_ref()).unwrap()
        else {
            panic!("the stories are still restorable");
        };
        assert_eq!(found.generations[0].generation.journal, expected);

        let second = publish(&fixture, &req);
        assert_ne!(second.id, first.id);
        assert_eq!(listed(&fixture).state, BackupState::UpToDate);
    }
}

// Ca 4b, khi dọn: gói hỏng nhật ký đi trước gói lành cũ hơn nó.
#[test]
fn pruning_drops_a_bad_journal_before_an_older_sound_generation() {
    let fixture = Fixture::new();
    let retain = support::limits().unwrap().retain_automatic_library;
    let mut kept: Vec<_> = (0..retain)
        .map(|version| publish_version(&fixture, version))
        .collect();
    let bad = kept.remove(1);
    damage(&bad);
    kept.push(publish_version(&fixture, retain));
    let ids = |items: &[BackupGeneration]| items.iter().map(|item| item.id).collect::<Vec<_>>();
    assert_eq!(ids(&listed(&fixture).generations), ids(&kept));
    assert!(!bad.directory.exists());
}

// Gói mới nhất luôn giữ, kể cả khi chính nó hỏng nhật ký và mọi gói cũ đều lành.
#[test]
fn the_newest_generation_survives_with_a_bad_journal() {
    let fixture = Fixture::new();
    let retain = support::limits().unwrap().retain_automatic_library;
    let all: Vec<_> = (0..retain)
        .map(|version| publish_version(&fixture, version))
        .collect();
    let newest = all.last().unwrap();
    damage(newest);
    let status = listed(&fixture);
    assert_eq!(status.generations.len(), retain);
    assert_eq!(status.generations.last().unwrap().id, newest.id);
}

// Ca 1c: gói của bản app cũ không ghi giờ nhật ký thì dùng giờ công bố.
#[test]
fn an_older_generation_reports_its_publication_time() {
    let fixture = Fixture::new();
    let req = BackupRequest {
        journal_last_write: None,
        ..automatic(&fixture.destination)
    };
    let first = publish(&fixture, &req);
    let through_utc_ms = first.published_utc_ms;
    assert_eq!(
        listed(&fixture).generations[0].journal,
        GenerationJournal::Present { through_utc_ms }
    );
}

// Gửi lại lượt sao lưu của bản app cũ: biên nhận chỉ ghi có kèm hay không vẫn đọc được.
#[test]
fn a_receipt_from_an_older_app_still_reads() {
    let fixture = Fixture::new();
    let req = automatic(&fixture.destination);
    let first = publish(&fixture, &req);
    let through_utc_ms = first.published_utc_ms;
    for (included, expected) in [
        (true, GenerationJournal::Present { through_utc_ms }),
        (false, GenerationJournal::NotIncluded),
    ] {
        fixture
            .vault
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "UPDATE op_jobs SET receipt = json_set(json_remove(receipt, '$.journal'),
                         '$.journal_included', json(?2)) WHERE job_id = ?1",
                    params![first.id.as_bytes(), included.to_string()],
                )?;
                Ok(())
            })
            .unwrap();
        let again = Backup::new(&fixture.vault, fixture.clock.as_ref())
            .run(
                first.id,
                &req,
                &CodecRegistry::default(),
                &AtomicBool::new(false),
            )
            .unwrap();
        assert_eq!((again.id, again.journal), (first.id, expected));
    }
}
