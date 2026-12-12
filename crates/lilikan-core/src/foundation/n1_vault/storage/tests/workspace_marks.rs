use rusqlite::{Error, ErrorCode, params};

use super::{
    AppError, DbFile, TempDir, Transaction, Uuid, Vault, create_test_write_table, insert_test_row,
    load_workspace_sample, test_row_count,
};
use crate::common::clock::{Clock, TestClock};
use crate::foundation::n1_vault::storage::workspace_commit_seq;

mod clients;
pub(super) mod durability;
mod migrations;

const COPY_REVISION: &str = "INSERT INTO doc_revisions
    (revision_id, doc_id, version_id, context_id, content_key, save_kind, is_content_write, saved_utc_ms)
    SELECT ?1, doc_id, version_id, context_id, content_key, ?2, 0, saved_utc_ms
    FROM doc_revisions WHERE save_kind = 'session_end'";

fn seeded_sample(mark: i64) -> (TempDir, Vault) {
    let directory = TempDir::new();
    let vault = Vault::open(&directory.0).unwrap();
    load_workspace_sample(&vault).unwrap();
    seed(&vault, mark);
    (directory, vault)
}

fn seeded_rows(mark: i64) -> (TempDir, Vault) {
    let directory = TempDir::new();
    let vault = Vault::open(&directory.0).unwrap();
    create_test_write_table(&vault);
    seed(&vault, mark);
    (directory, vault)
}

fn seed(vault: &Vault, mark: i64) {
    vault
        .write(DbFile::Workspace, |tx| {
            assert_eq!(
                tx.execute("UPDATE workspace_marks SET commit_seq = ?1", [mark])?,
                1
            );
            Ok(())
        })
        .unwrap();
}

fn mark(vault: &Vault) -> i64 {
    vault
        .read_transaction(DbFile::Workspace, workspace_commit_seq)
        .unwrap()
}

fn publication(tx: &Transaction<'_>, snapshot: i64) -> Result<(), AppError> {
    assert_eq!(
        tx.execute(
            "INSERT INTO backup_publications (generation_id, scope_id, source_vault_id,
                snapshot_commit_seq, manifest_hash, policy_code, published_utc_ms)
             SELECT randomblob(16), stories.story_id, vault_info.vault_id, ?1, 'sample', 'manual', 1
             FROM stories CROSS JOIN vault_info LIMIT 1",
            [snapshot],
        )?,
        1
    );
    Ok(())
}

// Nghiệm thu P-A22, ca 1: năm hàng thuộc cùng một giao dịch.
#[test]
fn assigns_one_mark_to_five_data_changes() {
    let (_directory, vault) = seeded_sample(41);
    vault
        .write(DbFile::Workspace, |tx| {
            for _ in 0..3 {
                assert_eq!(
                    tx.execute(COPY_REVISION, params![Uuid::new_v4().as_bytes(), "manual"])?,
                    1
                );
            }
            assert_eq!(
                tx.execute("UPDATE stories SET title = 'Revised story'", [])?,
                1
            );
            assert_eq!(tx.execute("UPDATE docs SET title = 'Revised doc'", [])?, 1);
            Ok(())
        })
        .unwrap();
    let stored = vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT (SELECT count(*) FROM doc_revisions),
                    (SELECT title FROM stories), (SELECT title FROM docs)",
                [],
                |row| {
                    Ok((
                        row.get::<_, i64>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                    ))
                },
            )?)
        })
        .unwrap();
    assert_eq!(stored, (4, "Revised story".into(), "Revised doc".into()));
    assert_eq!(mark(&vault), 42);
}

// Nghiệm thu P-A22, ca 2: hồi quy, xanh trên mã cũ.
#[test]
fn operations_and_receipts_do_not_advance_the_mark() {
    let (_directory, vault) = seeded_sample(42);
    vault.write(DbFile::Workspace, |tx| {
        publication(tx, 41)?;
        let job = Uuid::new_v4();
        assert_eq!(tx.execute(
            "INSERT INTO op_jobs (job_id, job_kind, requested_utc_ms) VALUES (?1, 'vault_backup_now', 1)",
            [job.as_bytes()],
        )?, 1);
        assert_eq!(tx.execute(
            "INSERT INTO op_attempts (attempt_id, job_id, queued_utc_ms) VALUES (randomblob(16), ?1, 1)",
            [job.as_bytes()],
        )?, 1);
        assert_eq!(tx.execute(
            "INSERT INTO event_consumers (consumer_key, updated_utc_ms) VALUES ('backup', 1)",
            [],
        )?, 1);
        Ok(())
    }).unwrap();
    assert_eq!(mark(&vault), 42);
}

// Nghiệm thu P-A22, ca 3: hồi quy, xanh trên mã cũ.
#[test]
fn pruning_core_events_keeps_the_mark() {
    let directory = TempDir::new();
    let clock = std::sync::Arc::new(TestClock::new(1));
    let vault = Vault::open_with_clock(&directory.0, clock.clone()).unwrap();
    seed(&vault, 42);
    vault.register_event_consumer("search", 1).unwrap();
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO core_events (event_kind, committed_utc_ms) VALUES ('doc.saved', ?1)",
                [clock.utc_now_ms()?],
            )?;
            Ok(())
        })
        .unwrap();
    let retention_ms: u64 = env!("LILIKAN_EVENT_RETENTION_MS").parse().unwrap();
    clock.advance_ms(retention_ms + 1);
    assert_eq!(
        vault
            .prune_core_events(clock.utc_now_ms().unwrap())
            .unwrap(),
        1
    );
    assert_eq!(mark(&vault), 42);
}

// Nghiệm thu P-A22, ca 4: hồi quy, xanh trên mã cũ.
#[test]
fn reading_and_writing_no_rows_keep_the_mark() {
    let (_directory, vault) = seeded_rows(42);
    assert_eq!(mark(&vault), 42);
    vault
        .write(DbFile::Workspace, |tx| {
            assert_eq!(tx.execute("UPDATE test_writes SET value = 2", [])?, 0);
            Ok(())
        })
        .unwrap();
    vault.write(DbFile::Workspace, |_| Ok(())).unwrap();
    assert_eq!(mark(&vault), 42);
}

// Nghiệm thu P-A22, ca 5: revision và biên nhận dùng chung một mốc.
#[test]
fn revision_and_receipt_advance_the_same_mark() {
    let (_directory, vault) = seeded_sample(42);
    vault
        .write(DbFile::Workspace, |tx| {
            assert_eq!(
                tx.execute(COPY_REVISION, params![Uuid::new_v4().as_bytes(), "manual"])?,
                1
            );
            publication(tx, 41)
        })
        .unwrap();
    assert_eq!(mark(&vault), 43);
}

// Nghiệm thu P-A22, ca 5: callback cho hàng đầu vẫn chạy dù cả câu bị ABORT.
#[test]
fn caught_operational_abort_cannot_hide_a_story_update() {
    const UPDATE_STORY: &str = "UPDATE stories SET title = 'Story survived ABORT'";
    let (_directory, vault) = seeded_sample(42);
    vault
        .write(DbFile::Workspace, |tx| {
            tx.prepare_cached(UPDATE_STORY)?;
            Ok(())
        })
        .unwrap();
    let abort = |tx: &Transaction<'_>| -> Result<(), AppError> {
        let before = tx.total_changes();
        let result = tx.execute(
            "INSERT OR ABORT INTO event_consumers (consumer_key, updated_utc_ms)
             VALUES ('backup', 1), ('search', 1)",
            [],
        );
        assert!(matches!(result, Err(Error::SqliteFailure(err, _))
            if err.code == ErrorCode::ConstraintViolation));
        let backup: i64 = tx.query_row(
            "SELECT count(*) FROM event_consumers WHERE consumer_key = 'backup'",
            [],
            |row| row.get(0),
        )?;
        assert_eq!(backup, 0);
        assert_eq!(tx.total_changes(), before);
        Ok(())
    };
    vault.write(DbFile::Workspace, abort).unwrap();
    assert_eq!(mark(&vault), 42);
    vault
        .write(DbFile::Workspace, |tx| {
            let before = tx.total_changes();
            abort(tx)?;
            assert_eq!(tx.prepare_cached(UPDATE_STORY)?.execute([])?, 1);
            assert_eq!(tx.total_changes() - before, 1);
            Ok(())
        })
        .unwrap();
    let title: String = vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row("SELECT title FROM stories", [], |row| row.get(0))?)
        })
        .unwrap();
    assert_eq!(title, "Story survived ABORT");
    assert_eq!(mark(&vault), 43);
}

// Nghiệm thu P-A22, ca 6: hồi quy, xanh trên mã cũ.
#[test]
fn closure_error_rolls_back_rows_and_mark() {
    let (_directory, vault) = seeded_rows(41);
    let result = vault.write::<()>(DbFile::Workspace, |tx| {
        insert_test_row(tx)?;
        insert_test_row(tx)?;
        Err(AppError::new("input.invalid"))
    });
    assert_eq!(result.unwrap_err().code, "input.invalid");
    assert_eq!((mark(&vault), test_row_count(&vault)), (41, 0));
}

// Nghiệm thu P-A22, ca 12: chốt ảnh chụp trước khi lần ghi khác commit.
#[test]
fn read_snapshot_keeps_the_matching_mark_and_rows() {
    let (_directory, vault) = seeded_rows(42);
    vault
        .read_transaction(DbFile::Workspace, |tx| {
            let rows = || {
                tx.query_row("SELECT count(*) FROM test_writes", [], |row| {
                    row.get::<_, i64>(0)
                })
            };
            assert_eq!((workspace_commit_seq(tx)?, rows()?), (42, 0));
            vault.write(DbFile::Workspace, insert_test_row)?;
            assert_eq!((workspace_commit_seq(tx)?, rows()?), (42, 0));
            Ok(())
        })
        .unwrap();
    assert_eq!((mark(&vault), test_row_count(&vault)), (43, 1));
}

// Nghiệm thu P-A22, ca 13: hồi quy, xanh trên mã cũ.
#[test]
fn other_databases_commit_without_advancing_workspace() {
    let (_directory, vault) = seeded_rows(42);
    for file in [DbFile::Journal, DbFile::Index] {
        vault
            .write(file, |tx| {
                tx.execute_batch(
                    "CREATE TABLE file_writes (value INTEGER);
                INSERT INTO file_writes VALUES (1);",
                )?;
                Ok(())
            })
            .unwrap();
        assert_eq!(
            vault
                .read(file, |conn| Ok(conn.query_row(
                    "SELECT value FROM file_writes",
                    [],
                    |row| row.get::<_, i64>(0),
                )?))
                .unwrap(),
            1
        );
    }
    assert_eq!(mark(&vault), 42);
}

// Nghiệm thu P-A22, ca 15: cắt bảng và REPLACE đều phải được tính.
#[test]
fn table_delete_and_replace_each_advance_one_mark() {
    let (_directory, vault) = seeded_rows(41);
    vault
        .write(DbFile::Workspace, |tx| {
            for _ in 0..2 {
                insert_test_row(tx)?;
            }
            Ok(())
        })
        .unwrap();
    seed(&vault, 41);
    vault
        .write(DbFile::Workspace, |tx| {
            assert_eq!(tx.execute("DELETE FROM test_writes", [])?, 2);
            Ok(())
        })
        .unwrap();
    let after_delete = (mark(&vault), test_row_count(&vault));
    vault.write(DbFile::Workspace, insert_test_row).unwrap();
    seed(&vault, 42);
    vault
        .write(DbFile::Workspace, |tx| {
            assert_eq!(
                tx.execute(
                    "INSERT OR REPLACE INTO test_writes (rowid, value) VALUES (1, 2)",
                    []
                )?,
                1
            );
            Ok(())
        })
        .unwrap();
    assert_eq!(test_row_count(&vault), 1);
    assert_eq!((after_delete, mark(&vault)), ((42, 0), 43));
}

// Nghiệm thu P-A22, ca 16: SQLite tính UPDATE dù giá trị giữ nguyên.
#[test]
fn setting_the_same_value_still_advances_mark() {
    let (_directory, vault) = seeded_rows(41);
    vault.write(DbFile::Workspace, insert_test_row).unwrap();
    seed(&vault, 41);
    vault
        .write(DbFile::Workspace, |tx| {
            assert_eq!(tx.execute("UPDATE test_writes SET value = 1", [])?, 1);
            Ok(())
        })
        .unwrap();
    assert_eq!(mark(&vault), 42);
}

// Nghiệm thu P-A22, ca 20: hồi quy, xanh trên mã cũ với mốc gieo thử.
#[test]
fn read_only_workspace_reads_the_mark() {
    let (directory, vault) = seeded_rows(42);
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
            "INSERT INTO vault_capabilities VALUES ('future.testing', 'test', 1, 0, 1, 'test', 0)",
            [],
        )?;
            Ok(())
        })
        .unwrap();
    seed(&vault, 42);
    drop(vault);
    let reopened = Vault::open(&directory.0).unwrap();
    assert_eq!(mark(&reopened), 42);
    assert_eq!(
        reopened
            .write(DbFile::Workspace, insert_test_row)
            .unwrap_err()
            .code,
        "vault.read_only"
    );
    assert_eq!(mark(&reopened), 42);
}
