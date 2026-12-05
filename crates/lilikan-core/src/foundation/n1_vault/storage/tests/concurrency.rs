use std::rc::Rc;
use std::sync::{Barrier, mpsc};
use std::thread;
use std::time::Duration;

use super::{DbFile, TempDir, Vault, insert_usage_row, usage_row_count};

// Nghiệm thu P-A07: các lần ghi đồng thời lần lượt commit và trả đúng kết quả.
#[test]
fn serializes_concurrent_writes() {
    let directory = TempDir::new();
    let vault = Vault::open(&directory.0).unwrap();
    vault.write(DbFile::Usage, insert_usage_row).unwrap();

    const WRITERS: usize = 8;
    let start = Barrier::new(WRITERS);
    let mut committed = thread::scope(|scope| {
        let writers: Vec<_> = (0..WRITERS)
            .map(|_| {
                scope.spawn(|| {
                    start.wait();
                    // Closure mượn dữ liệu và trả kết quả không Send như chữ ký P-A01 cho phép.
                    let increment = Rc::new(1);
                    let result = vault
                        .write(DbFile::Usage, |tx| {
                            let opened: i64 = tx.query_row(
                                "UPDATE usage_feature_daily SET opened = opened + ?1
                                 RETURNING opened",
                                [*increment],
                                |row| row.get(0),
                            )?;
                            Ok(Rc::new(opened))
                        })
                        .unwrap();
                    *result
                })
            })
            .collect();
        writers
            .into_iter()
            .map(|writer| writer.join().unwrap())
            .collect::<Vec<_>>()
    });
    committed.sort_unstable();
    assert_eq!(committed, (2..=WRITERS as i64 + 1).collect::<Vec<_>>());
}

// Nghiệm thu P-A07, A07-1: hai lượt mở cùng kho xếp chung hàng ghi, kể cả khi
// lượt đầu giữ giao dịch lâu hơn thời gian chờ SQLite của workspace.
#[test]
fn reopened_vaults_share_the_write_queue() {
    let directory = TempDir::new();
    let first = Vault::open(&directory.0).unwrap();
    let second = Vault::open(&directory.0).unwrap();
    let (write_started, writing) = mpsc::sync_channel(0);

    let count_migrations = |conn: &rusqlite::Connection| {
        conn.query_row("SELECT COUNT(*) FROM schema_migrations", [], |row| {
            row.get::<_, i64>(0)
        })
    };
    thread::scope(|scope| {
        let writer = scope.spawn(move || {
            first.write(DbFile::Workspace, |tx| {
                let count = count_migrations(tx)?;
                write_started.send(()).unwrap();
                thread::sleep(Duration::from_millis(6200));
                Ok(count)
            })
        });
        writing.recv_timeout(Duration::from_secs(5)).unwrap();
        let result = second.write(DbFile::Workspace, |tx| Ok(count_migrations(tx)?));
        let first_count = writer.join().unwrap().unwrap();
        assert_eq!(result, Ok(first_count));
    });
}

// Nghiệm thu P-A07: hai lượt đọc thấy dữ liệu đã commit khi giao dịch ghi còn mở.
#[test]
fn readers_run_in_parallel_with_open_write() {
    const WAIT: Duration = Duration::from_secs(5);
    let directory = TempDir::new();
    let vault = &Vault::open(&directory.0).unwrap();

    thread::scope(|scope| {
        let (write_started, writing) = mpsc::channel();
        let (finish_write, write_finished) = mpsc::channel();
        let writer = scope.spawn(move || {
            vault
                .write(DbFile::Usage, |tx| {
                    insert_usage_row(tx)?;
                    write_started.send(()).unwrap();
                    write_finished.recv_timeout(WAIT).unwrap();
                    Ok(())
                })
                .unwrap();
        });
        writing.recv_timeout(WAIT).unwrap();

        let (read_started, reading) = mpsc::channel();
        let (finish_read, read_finished) = mpsc::channel();
        let reader = scope.spawn(move || {
            vault
                .read(DbFile::Usage, |conn| {
                    let count: i64 =
                        conn.query_row("SELECT COUNT(*) FROM usage_feature_daily", [], |row| {
                            row.get(0)
                        })?;
                    read_started.send(count).unwrap();
                    read_finished.recv_timeout(WAIT).unwrap();
                    Ok(())
                })
                .unwrap();
        });
        assert_eq!(reading.recv_timeout(WAIT).unwrap(), 0);
        assert_eq!(usage_row_count(vault), 0);
        finish_read.send(()).unwrap();
        reader.join().unwrap();
        finish_write.send(()).unwrap();
        writer.join().unwrap();
    });

    assert_eq!(usage_row_count(vault), 1);
}

// Nghiệm thu P-A07, Q2: hai câu SQL trong cùng lượt đọc giữ một mốc dù có commit xen giữa.
#[test]
fn read_keeps_one_snapshot_across_a_commit() {
    let directory = TempDir::new();
    let vault = Vault::open(&directory.0).unwrap();

    let counts = vault
        .read(DbFile::Usage, |conn| {
            let count_rows = || {
                conn.query_row("SELECT COUNT(*) FROM usage_feature_daily", [], |row| {
                    row.get::<_, i64>(0)
                })
            };
            let before = count_rows()?;
            vault.write(DbFile::Usage, insert_usage_row)?;
            Ok((before, count_rows()?))
        })
        .unwrap();

    assert_eq!(counts, (0, 0));
    assert_eq!(usage_row_count(&vault), 1);
}
