use std::{sync::mpsc, thread, time::Duration};

use rusqlite::{Connection, Transaction, TransactionBehavior, params, types::Value};
use uuid::Uuid;

use crate::common::error::AppError;
use crate::foundation::{
    n1_vault::storage::{DbFile, Vault},
    n3_editor::DocTarget,
};

use super::{INDEX_WAIT, WAIT, Workspace, wait_for_index_lock};

pub(super) fn event_head(vault: &Vault) -> i64 {
    vault
        .read(
            DbFile::Workspace,
            crate::foundation::n5_search::index::event_head,
        )
        .unwrap()
}

pub(super) fn block_database_write<T>(
    workspace: &Workspace,
    file: DbFile,
    run: impl FnOnce() -> Result<(), AppError> + Send,
    while_blocked: impl FnOnce(&Transaction<'_>) -> T,
) -> (Result<(), AppError>, T) {
    let vault = workspace.vault();
    let timeout_ms: i64 = vault
        .write(file, |tx| {
            let timeout_ms = tx.pragma_query_value(None, "busy_timeout", |row| row.get(0))?;
            tx.busy_handler(Some(wait_for_index_lock))?;
            Ok(timeout_ms)
        })
        .unwrap();
    let name = match file {
        DbFile::Index => "index.sqlite3",
        DbFile::Workspace => "workspace.sqlite3",
        _ => unreachable!("Test locks only index or workspace"),
    };
    let (result, observed) = thread::scope(|scope| {
        let mut locker = Connection::open(workspace.directory.join(name)).unwrap();
        let lock = locker
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .unwrap();
        let (waiting, blocked) = mpsc::channel();
        let (resume, resumed) = mpsc::channel();
        let writing = scope.spawn(move || {
            INDEX_WAIT.with(|wait| wait.replace(Some((waiting, resumed))));
            run()
        });
        let observed = blocked.recv_timeout(WAIT).map(|()| while_blocked(&lock));
        lock.commit().unwrap();
        // Trên Windows, tệp chỉ thay được sau khi kết nối giữ khóa đã đóng.
        drop(locker);
        let _ = resume.send(());
        (writing.join().unwrap(), observed)
    });
    // Callback của bộ thử thay thế bộ chờ mặc định trên kết nối ghi dùng lại.
    vault
        .write(file, |tx| {
            tx.busy_timeout(Duration::from_millis(timeout_ms.try_into().unwrap()))?;
            Ok(())
        })
        .unwrap();
    let observed = observed.unwrap_or_else(|err| {
        panic!("writer did not signal SQLite lock wait: {err}; worker result: {result:?}")
    });
    (result, observed)
}

// Nghiệm thu P-C19: một lượt giữ khóa phải trả lại cấu hình của cùng kết nối ghi.
#[test]
fn blocking_write_preserves_busy_timeout() {
    let workspace = Workspace::new();
    workspace.update();
    let vault = workspace.vault();
    let file = DbFile::Index;
    let busy_timeout = || {
        vault
            .write(file, |tx| {
                Ok(tx.pragma_query_value(None, "busy_timeout", |row| row.get::<_, i64>(0))?)
            })
            .unwrap()
    };
    let before = busy_timeout();
    assert!(before > 0);
    let (result, ()) =
        block_database_write(&workspace, file, || vault.write(file, |_| Ok(())), |_| ());
    result.unwrap();
    assert_eq!(busy_timeout(), before);
}

pub(super) type IndexSnapshot = (Vec<Value>, Vec<Vec<Value>>);

pub(super) fn index_snapshot(conn: &Connection) -> IndexSnapshot {
    fn read_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Vec<Value>> {
        (0..row.as_ref().column_count())
            .map(|index| row.get(index))
            .collect()
    }

    let meta = conn
        .query_row("SELECT * FROM search_meta", [], read_row)
        .unwrap();
    let rows = conn
        .prepare(
            "SELECT s.*, p.body, p.body_folded FROM search_sources s
         LEFT JOIN search_postings p ON p.rowid = s.fts_rowid ORDER BY s.fts_rowid",
        )
        .unwrap()
        .query_map([], read_row)
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    (meta, rows)
}

pub(super) fn assert_segments(vault: &Vault, target: DocTarget, revision: Uuid) {
    let rows = vault
        .read(DbFile::Index, |conn| {
            let orphaned: i64 = conn.query_row(
                "SELECT count(*) FROM search_postings p LEFT JOIN search_sources s
                 ON p.rowid = s.fts_rowid WHERE s.fts_rowid IS NULL",
                [],
                |row| row.get(0),
            )?;
            assert_eq!(orphaned, 0);
            let mut query = conn.prepare(
                "SELECT segment_key, source_revision_id, p.body IS NOT NULL
             FROM search_sources s LEFT JOIN search_postings p ON p.rowid = s.fts_rowid
             WHERE source_id = ?1 AND context_id = ?2 ORDER BY segment_key",
            )?;
            let rows = query
                .query_map(
                    params![target.doc_id.to_bytes(), target.context_id.to_bytes()],
                    |row| {
                        Ok((
                            row.get::<_, String>(0)?,
                            Uuid::from_bytes(row.get(1)?),
                            row.get::<_, bool>(2)?,
                        ))
                    },
                )?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            Ok(rows)
        })
        .unwrap();
    assert_eq!(
        rows,
        [
            ("".into(), revision, true),
            ("/content/0".into(), revision, true)
        ]
    );
}
