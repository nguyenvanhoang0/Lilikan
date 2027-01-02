//! P-G65: nhật ký hỏng không loại gói khỏi danh sách, nhưng gói đó không còn phủ và nhường chỗ khi dọn.

use super::*;
use crate::{
    common::error::AppError,
    foundation::{
        n1_vault::backup::{FoundBackup, GenerationJournal, JournalMark, discover_backup},
        n6_framework::session_recorder::writing_stamp,
    },
};

const LIBRARY: PackageScope = PackageScope::Library;

/// Dấu thật của N6, cộng số mục tiêu thay cho dấu của M8 mà phần nền không được gọi.
fn read_mark(conn: &rusqlite::Connection) -> Result<JournalMark, AppError> {
    let goals: i64 = conn.query_row("SELECT count(*) FROM journey_goals", [], |row| row.get(0))?;
    Ok(JournalMark {
        through_utc_ms: Some(77),
        stamp: format!("{}:{goals}", writing_stamp(conn)?),
    })
}

fn automatic(destination: &Path) -> BackupRequest<'_> {
    BackupRequest {
        policy: BackupPolicy::CatchUp,
        journal_mark: Some(&read_mark),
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
        .status(&automatic(&fixture.destination))
        .unwrap()
}

/// Như lượt sao lưu kế thấy, sau khi đã so băm.
fn checked(fixture: &Fixture) -> BackupStatus {
    recover(
        &fixture.vault,
        &fixture.clock,
        &automatic(&fixture.destination),
    )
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
        let status = checked(&fixture);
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
    let status = checked(&fixture);
    assert_eq!(status.generations.len(), retain);
    assert_eq!(status.generations.last().unwrap().id, newest.id);
}

// Ca 1c: gói của bản app cũ không ghi giờ nhật ký thì dùng giờ công bố.
#[test]
fn an_older_generation_reports_its_publication_time() {
    let fixture = Fixture::new();
    let req = BackupRequest {
        journal_mark: None,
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

fn add_goal(fixture: &Fixture) {
    fixture
        .vault
        .write(DbFile::Journal, |tx| {
            tx.execute(
                "INSERT INTO journey_goals (goal_id, measure, scope_kind, period_kind, created_utc_ms)
                 VALUES (?1, 'words', 'all', 'day', 1)",
                [Uuid::new_v4().as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
}

/// Một phiên viết; `words` bằng 0 là mở app mà không viết chữ nào.
fn add_session(fixture: &Fixture, words: i64) {
    let id = Uuid::new_v4();
    fixture
        .vault
        .write(DbFile::Journal, |tx| {
            tx.execute(
                "INSERT INTO act_sessions (session_id, session_kind, source_code, started_utc_ms,
                     local_day, tz_offset_min, rule_version)
                 VALUES (?1, 'writing', 'test', 1, '2026-12-31', 420, 1)",
                [id.as_bytes()],
            )?;
            if words > 0 {
                tx.execute(
                    "INSERT INTO act_counts (session_id, batch_seq, item_no, day, txn_kind, added, rule_version)
                     VALUES (?1, 1, 1, '2026-12-31', 'typing', ?2, 1)",
                    params![id.as_bytes(), words],
                )?;
            }
            Ok(())
        })
        .unwrap();
}

/// Như khi tệp nhật ký ở máy bị mất và app dựng tệp trống: giờ dựng khác, không còn phiên nào.
fn lose_journal(fixture: &Fixture) {
    fixture
        .vault
        .write(DbFile::Journal, |tx| {
            tx.execute_batch(
                "DELETE FROM act_counts; DELETE FROM act_sessions; DELETE FROM journey_goals;
                 UPDATE schema_migrations SET applied_utc_ms = applied_utc_ms + 1;",
            )?;
            Ok(())
        })
        .unwrap();
}

fn ids(generations: &[BackupGeneration]) -> Vec<Uuid> {
    generations.iter().map(|item| item.id).collect()
}

// Ca 1b: truyện không đổi mà có thêm mục tiêu hay phiên có chữ thì ra gói mới, thế chỗ gói tự động liền
// trước. Mở app không viết gì thì vẫn là gói cũ.
#[test]
fn a_journal_change_replaces_the_previous_automatic_generation() {
    let fixture = Fixture::new();
    let older = publish_version(&fixture, 0);
    let req = automatic(&fixture.destination);
    let mut previous = publish(&fixture, &req);
    let changes: [fn(&Fixture); 2] = [add_goal, |fixture| add_session(fixture, 120)];
    for change in changes {
        add_session(&fixture, 0);
        assert_eq!(listed(&fixture).state, BackupState::UpToDate);
        assert_eq!(publish(&fixture, &req).id, previous.id);

        change(&fixture);
        assert_eq!(listed(&fixture).state, BackupState::Pending);
        let next = publish(&fixture, &req);
        assert_ne!(next.id, previous.id);
        let status = listed(&fixture);
        assert_eq!(status.state, BackupState::UpToDate);
        assert_eq!(ids(&status.generations), [older.id, next.id]);
        previous = next;
    }
}

// Ca 1b: gói liền trước do tác giả bấm sao lưu thì còn nguyên cạnh gói mới.
#[test]
fn a_journal_change_keeps_the_generation_made_by_hand() {
    let fixture = Fixture::new();
    let by_hand = publish(
        &fixture,
        &BackupRequest {
            policy: BackupPolicy::FullLibrary,
            ..automatic(&fixture.destination)
        },
    );
    add_goal(&fixture);
    let next = publish(&fixture, &automatic(&fixture.destination));
    assert_eq!(ids(&listed(&fixture).generations), [by_hand.id, next.id]);
}

// Ca 1d: nhật ký mới không nối tiếp nhật ký trong gói cũ thì gói cũ ở lại, và lượt sau chỉ thay gói mới.
#[test]
fn a_journal_that_started_over_never_replaces_the_old_one() {
    let fixture = Fixture::new();
    for _ in 0..3 {
        add_session(&fixture, 120);
    }
    let req = automatic(&fixture.destination);
    let full = publish(&fixture, &req);
    lose_journal(&fixture);
    add_goal(&fixture);
    let restarted = publish(&fixture, &req);
    assert_eq!(ids(&listed(&fixture).generations), [full.id, restarted.id]);

    add_goal(&fixture);
    let next = publish(&fixture, &req);
    assert_eq!(ids(&listed(&fixture).generations), [full.id, next.id]);
}

// Ca 1d: cùng giờ dựng mà thiếu một phiên thì cũng không thay.
#[test]
fn a_journal_missing_a_session_never_replaces_the_old_one() {
    let fixture = Fixture::new();
    add_session(&fixture, 120);
    add_session(&fixture, 0);
    let req = automatic(&fixture.destination);
    let full = publish(&fixture, &req);
    fixture
        .vault
        .write(DbFile::Journal, |tx| {
            tx.execute(
                "DELETE FROM act_sessions WHERE session_id NOT IN (SELECT session_id FROM act_counts)",
                [],
            )?;
            Ok(())
        })
        .unwrap();
    add_goal(&fixture);
    let next = publish(&fixture, &req);
    assert_eq!(ids(&listed(&fixture).generations), [full.id, next.id]);
}

/// Lượt sao lưu dừng ngay sau khi công bố; trả ID thế hệ đã nằm ở nơi lưu.
fn interrupt_before_pruning(fixture: &Fixture, req: &BackupRequest<'_>) -> Uuid {
    let job = Uuid::new_v4();
    Backup::new(&fixture.vault, fixture.clock.as_ref())
        .run_observed(
            job,
            req,
            &CodecRegistry::default(),
            &AtomicBool::new(false),
            &mut |boundary| match boundary {
                Boundary::AfterRename => Err(AppError::new("op.cancelled")),
                _ => Ok(()),
            },
            |path| fs2::available_space(path),
        )
        .unwrap_err();
    job
}

// Ca 1b: bị ngắt sau khi công bố, trước khi dọn. Mở lại vẫn dọn đúng gói bị thay, không đẩy gói cũ hơn.
#[test]
fn an_interrupted_replacement_still_prunes_the_replaced_generation() {
    let fixture = Fixture::new();
    let older = publish_version(&fixture, 0);
    let req = automatic(&fixture.destination);
    let replaced = publish(&fixture, &req);
    add_goal(&fixture);
    let job = interrupt_before_pruning(&fixture, &req);
    assert!(replaced.directory.exists());
    assert_eq!(ids(&checked(&fixture).generations), [older.id, job]);
    assert!(!replaced.directory.exists());
}

// Gói thay thế mà hỏng nhật ký trước khi kịp dọn thì gói bị thay còn là bản nhật ký tốt duy nhất: giữ lại.
#[test]
fn a_damaged_replacement_does_not_drop_the_replaced_generation() {
    let fixture = Fixture::new();
    let req = automatic(&fixture.destination);
    let replaced = publish(&fixture, &req);
    add_goal(&fixture);
    let job = interrupt_before_pruning(&fixture, &req);
    let replacement = replaced.directory.with_file_name(format!("2-{job}"));
    fs::write(replacement.join(publications::JOURNAL), b"broken").unwrap();
    assert_eq!(ids(&checked(&fixture).generations), [replaced.id, job]);
}

// Gói của bản app cũ chưa ghi dấu: lượt tới nhịp kế tạo một gói có dấu, thế chỗ gói cũ.
#[test]
fn a_generation_without_a_stamp_is_renewed_once() {
    let fixture = Fixture::new();
    let req = automatic(&fixture.destination);
    publish(
        &fixture,
        &BackupRequest {
            journal_mark: None,
            ..automatic(&fixture.destination)
        },
    );
    let renewed = publish(&fixture, &req);
    assert_eq!(publish(&fixture, &req).id, renewed.id);
    assert_eq!(ids(&listed(&fixture).generations), [renewed.id]);
}
