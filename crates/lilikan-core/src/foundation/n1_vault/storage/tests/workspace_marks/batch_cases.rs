use rusqlite::{Error, ErrorCode};

use super::{AppError, DbFile, Transaction, Uuid, mark, seed, seeded_sample};

// Nghiệm thu P-A22, ca 21: nhiều lô của một giao dịch cùng cấp một mốc.
#[test]
fn import_shaped_batches_advance_once_and_replay_is_unchanged() {
    let (_directory, vault) = seeded_sample(41);
    let revision = Uuid::new_v4();
    let apply_batches = |tx: &Transaction<'_>| -> Result<[usize; 3], AppError> {
        let stories = tx.execute(
            "UPDATE stories SET title = 'Imported story' WHERE title <> 'Imported story'",
            [],
        )?;
        let docs = tx.execute(
            "UPDATE docs SET title = 'Imported doc' WHERE title <> 'Imported doc'",
            [],
        )?;
        let revisions = tx.execute(
            "INSERT OR IGNORE INTO doc_revisions
                (revision_id, doc_id, version_id, context_id, content_key, save_kind,
                 is_content_write, saved_utc_ms, write_seq)
             SELECT ?1, doc_id, version_id, context_id, content_key, 'import', 0, saved_utc_ms, (SELECT MAX(write_seq) + 1 FROM doc_revisions)
             FROM doc_revisions WHERE save_kind = 'session_end'",
            [revision.as_bytes()],
        )?;
        Ok([stories, docs, revisions])
    };
    assert_eq!(
        vault.write(DbFile::Workspace, apply_batches).unwrap(),
        [1, 1, 1]
    );
    let after_first = mark(&vault);
    assert_eq!(
        vault.write(DbFile::Workspace, apply_batches).unwrap(),
        [0, 0, 0]
    );
    let stored = vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT (SELECT title FROM stories), (SELECT title FROM docs),
                    (SELECT count(*) FROM doc_revisions WHERE revision_id = ?1)",
                [revision.as_bytes()],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, i64>(2)?,
                    ))
                },
            )?)
        })
        .unwrap();
    assert_eq!(stored, ("Imported story".into(), "Imported doc".into(), 1));
    assert_eq!((after_first, mark(&vault)), (42, 42));
}

pub(super) fn abort_operational_insert(tx: &Transaction<'_>) -> Result<(), AppError> {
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
}

// Nghiệm thu P-A22, ca 23: ABORT ở bảng không tính rồi cắt bảng dữ liệu thật.
#[test]
fn caught_operational_abort_cannot_hide_a_table_clear() {
    let (_directory, vault) = seeded_sample(42);
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO pkg_foreign_records VALUES
                (randomblob(16), 'm02_wiki', 'fixture', 1, NULL, '{}', 0)",
                [],
            )?;
            Ok(())
        })
        .unwrap();
    seed(&vault, 42);
    vault
        .write(DbFile::Workspace, |tx| {
            // Đo opcode ở lượt riêng để phép đo không đặt dấu cho lượt xóa.
            let mut explain = tx.prepare("EXPLAIN DELETE FROM pkg_foreign_records")?;
            let ops = explain
                .query_map([], |row| row.get::<_, String>(1))?
                .collect::<Result<Vec<_>, _>>()?;
            assert!(ops.iter().any(|op| op == "Clear"));
            Ok(())
        })
        .unwrap();
    assert_eq!(mark(&vault), 42);

    vault
        .write(DbFile::Workspace, |tx| {
            let before = tx.total_changes();
            abort_operational_insert(tx)?;
            assert_eq!(tx.execute("DELETE FROM pkg_foreign_records", [])?, 1);
            assert_eq!(tx.total_changes() - before, 1);
            Ok(())
        })
        .unwrap();
    let records: i64 = vault
        .read(DbFile::Workspace, |conn| {
            Ok(
                conn.query_row("SELECT count(*) FROM pkg_foreign_records", [], |row| {
                    row.get(0)
                })?,
            )
        })
        .unwrap();
    assert_eq!((mark(&vault), records), (43, 0));
}

// Nghiệm thu P-A22, ca kề 22: hook ở bảng dữ liệu có thể làm tăng thừa khi ABORT.
#[test]
fn caught_data_abort_can_advance_conservatively() {
    let (_directory, vault) = seeded_sample(42);
    vault
        .write(DbFile::Workspace, |tx| {
            let before = tx.total_changes();
            let revision = Uuid::new_v4();
            let result = tx.execute(
                "INSERT OR ABORT INTO doc_revisions
                (revision_id, doc_id, version_id, context_id, content_key, save_kind, saved_utc_ms, write_seq)
             SELECT ?1, doc_id, version_id, context_id, content_key, 'manual', saved_utc_ms, (SELECT MAX(write_seq) FROM doc_revisions) + step
             FROM doc_revisions CROSS JOIN (SELECT 1 AS step UNION ALL SELECT 2)
             WHERE save_kind = 'session_end'",
                [revision.as_bytes()],
            );
            assert!(matches!(result, Err(Error::SqliteFailure(err, _))
            if err.code == ErrorCode::ConstraintViolation));
            assert_eq!(tx.total_changes(), before);
            Ok(())
        })
        .unwrap();
    let revisions: i64 = vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row("SELECT count(*) FROM doc_revisions", [], |row| row.get(0))?)
        })
        .unwrap();
    assert_eq!((mark(&vault), revisions), (43, 1));
}
