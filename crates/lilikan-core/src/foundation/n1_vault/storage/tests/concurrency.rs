use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Rc;
use std::sync::{Arc, Barrier, mpsc};
use std::thread;
use std::time::{Duration, Instant};

use rusqlite::{Connection, TransactionBehavior};

use super::{
    AppError, DbFile, TempDir, Vault, create_test_write_table, insert_test_row,
    notify_on_next_enqueue, test_row_count,
};

// Nghiệm thu P-A07: các lần ghi đồng thời lần lượt commit và trả đúng kết quả.
#[test]
fn serializes_concurrent_writes() {
    let directory = TempDir::new();
    let vault = Vault::open(&directory.0).unwrap();
    create_test_write_table(&vault);
    vault.write(DbFile::Workspace, insert_test_row).unwrap();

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
                        .write(DbFile::Workspace, |tx| {
                            let value: i64 = tx.query_row(
                                "UPDATE test_writes SET value = value + ?1
                                 RETURNING value",
                                [*increment],
                                |row| row.get(0),
                            )?;
                            Ok(Rc::new(value))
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
    // Rút thời gian chờ SQLite ở kết nối ghi của từng lượt mở (P-C52): hai kết nối tách nhau thì
    // lượt sau vẫn hết giờ chờ trước khi lượt đầu xong.
    const BUSY: Duration = Duration::from_millis(50);
    let directory = TempDir::new();
    let first = Vault::open(&directory.0).unwrap();
    let second = Vault::open(&directory.0).unwrap();
    for vault in [&first, &second] {
        vault
            .with_connection(
                DbFile::Workspace,
                false,
                |conn| Ok(conn.busy_timeout(BUSY)?),
            )
            .unwrap();
    }
    let (write_started, writing) = mpsc::sync_channel(0);
    let (enqueued, waiting) = mpsc::channel();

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
                waiting.recv_timeout(Duration::from_secs(5)).unwrap();
                thread::sleep(BUSY * 6);
                Ok(count)
            })
        });
        writing.recv_timeout(Duration::from_secs(5)).unwrap();
        notify_on_next_enqueue(enqueued);
        let result = second.write(DbFile::Workspace, |tx| Ok(count_migrations(tx)?));
        let first_count = writer.join().unwrap().unwrap();
        assert_eq!(result, Ok(first_count));
    });
}

// Nghiệm thu P-A11, MHT-05: kho B mở lại được khi kho A đang chờ migration.
#[test]
fn opening_one_vault_does_not_block_reopening_another() {
    let new_directory = TempDir::new();
    let existing_directory = TempDir::new();
    let existing = Vault::open(&existing_directory.0).unwrap();
    let mut locker = Connection::open(new_directory.0.join(DbFile::Journal.name())).unwrap();
    locker.pragma_update(None, "journal_mode", "WAL").unwrap();
    let held = locker
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .unwrap();

    thread::scope(|scope| {
        let opening = scope.spawn(|| Vault::open(&new_directory.0));
        // Workspace xuất hiện khi lượt mở đã bắt đầu và chưa qua tệp journal đang bị khóa.
        let workspace = new_directory.0.join(DbFile::Workspace.name());
        let deadline = Instant::now() + Duration::from_secs(5);
        while !workspace.exists() && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(1));
        }
        assert!(workspace.exists());

        let concurrent_open = scope.spawn(|| Vault::open(&new_directory.0));
        let (finished, reopening) = mpsc::channel();
        let existing_path = &existing_directory.0;
        scope.spawn(move || finished.send(Vault::open(existing_path)).unwrap());
        let reopened = reopening.recv_timeout(Duration::from_secs(2));
        let still_opening = !opening.is_finished() && !concurrent_open.is_finished();
        held.rollback().unwrap();

        let first = opening.join().unwrap().unwrap();
        let second = concurrent_open.join().unwrap().unwrap();
        assert!(Arc::ptr_eq(&first.storage, &second.storage));
        assert!(still_opening);
        assert!(Arc::ptr_eq(
            &existing.storage,
            &reopened.unwrap().unwrap().storage
        ));
    });
}

// Nghiệm thu P-A11, PR #25: lượt đang chờ nhận lại kết nối sau lỗi hoặc panic.
#[test]
fn waiting_writer_commits_after_rollback_or_panic() {
    const WAIT: Duration = Duration::from_secs(5);
    for panics in [false, true] {
        let directory = TempDir::new();
        let vault = Vault::open(&directory.0).unwrap();
        create_test_write_table(&vault);
        let (started, writing) = mpsc::channel();
        let (finish, release) = mpsc::channel();
        let (requested, requesting) = mpsc::channel();
        let (observed, reading) = mpsc::channel();

        thread::scope(|scope| {
            let first_vault = &vault;
            let first = scope.spawn(move || {
                catch_unwind(AssertUnwindSafe(|| {
                    first_vault.write(DbFile::Workspace, |tx| {
                        insert_test_row(tx)?;
                        started.send(()).unwrap();
                        release.recv_timeout(WAIT).unwrap();
                        assert!(!panics, "interrupted writer");
                        Err::<(), _>(AppError::new("input.invalid"))
                    })
                }))
            });
            writing.recv_timeout(WAIT).unwrap();

            let second_vault = &vault;
            let second = scope.spawn(move || {
                requested.send(()).unwrap();
                second_vault.write(DbFile::Workspace, |tx| {
                    let count: i64 =
                        tx.query_row("SELECT COUNT(*) FROM test_writes", [], |row| row.get(0))?;
                    observed.send(count).unwrap();
                    insert_test_row(tx)
                })
            });
            requesting.recv_timeout(WAIT).unwrap();
            let waiting = reading.recv_timeout(Duration::from_millis(100));
            finish.send(()).unwrap();

            assert_eq!(waiting, Err(mpsc::RecvTimeoutError::Timeout));
            let result = first.join().unwrap();
            if panics {
                assert!(result.is_err());
            } else {
                assert_eq!(result.unwrap().unwrap_err().code, "input.invalid");
            }
            second.join().unwrap().unwrap();
            assert_eq!(reading.recv_timeout(WAIT), Ok(0));
        });

        assert_eq!(test_row_count(&vault), 1);
    }
}

// Nghiệm thu P-A07, MHT-05: đường dẫn khác đến cùng kho dùng chung đối tượng.
// Đọc và ghi vẫn dùng kho đã mở nếu liên kết ban đầu đổi đích.
#[test]
fn alias_and_real_path_use_the_same_vault_for_reads_and_writes() {
    let directory = TempDir::new();
    let first_path = directory.0.join("first");
    let second_path = directory.0.join("second");
    std::fs::create_dir(&first_path).unwrap();

    #[cfg(unix)]
    let alias = {
        let alias = directory.0.join("alias");
        std::os::unix::fs::symlink(&first_path, &alias).unwrap();
        alias
    };
    #[cfg(not(unix))]
    let alias = {
        let child = first_path.join("child");
        std::fs::create_dir(&child).unwrap();
        child.join("..")
    };

    let first = Vault::open(&alias).unwrap();
    let second = Vault::open(&second_path).unwrap();
    for (vault, value) in [(&first, 11), (&second, 22)] {
        create_test_write_table(vault);
        vault
            .write(DbFile::Workspace, |tx| {
                insert_test_row(tx)?;
                tx.execute("UPDATE test_writes SET value = ?1", [value])?;
                Ok(())
            })
            .unwrap();
    }

    #[cfg(unix)]
    {
        std::fs::remove_file(&alias).unwrap();
        std::os::unix::fs::symlink(&second_path, &alias).unwrap();
    }

    let reopened = Vault::open(&first_path).unwrap();
    assert!(Arc::ptr_eq(&first.storage, &reopened.storage));
    let read_value = |vault: &Vault| {
        vault
            .read(DbFile::Workspace, |conn| {
                Ok(conn.query_row("SELECT value FROM test_writes", [], |row| {
                    row.get::<_, i64>(0)
                })?)
            })
            .unwrap()
    };
    assert_eq!(read_value(&reopened), 11);
    reopened
        .write(DbFile::Workspace, |tx| {
            tx.execute("UPDATE test_writes SET value = value + 1", [])?;
            Ok(())
        })
        .unwrap();
    assert_eq!(read_value(&reopened), 12);
    assert_eq!(read_value(&second), 22);
}

// Nghiệm thu P-A07, MHT-05: đóng hết lượt mở thì lần sau dựng đối tượng mới.
#[test]
fn opens_a_new_storage_after_the_last_handle_closes() {
    let directory = TempDir::new();
    let first = Vault::open(&directory.0).unwrap();
    create_test_write_table(&first);
    let second = Vault::open(&directory.0).unwrap();
    let storage = Arc::downgrade(&first.storage);
    first.write(DbFile::Workspace, insert_test_row).unwrap();

    drop(first);
    assert!(storage.upgrade().is_some());
    drop(second);
    assert!(storage.upgrade().is_none());

    let reopened = Vault::open(&directory.0).unwrap();
    assert!(!storage.ptr_eq(&Arc::downgrade(&reopened.storage)));
    assert_eq!(test_row_count(&reopened), 1);
}

// Nghiệm thu P-A07: hai lượt đọc thấy dữ liệu đã commit khi giao dịch ghi còn mở.
#[test]
fn readers_run_in_parallel_with_open_write() {
    const WAIT: Duration = Duration::from_secs(5);
    let directory = TempDir::new();
    let vault = &Vault::open(&directory.0).unwrap();
    create_test_write_table(vault);

    thread::scope(|scope| {
        let (write_started, writing) = mpsc::channel();
        let (finish_write, write_finished) = mpsc::channel();
        let writer = scope.spawn(move || {
            vault
                .write(DbFile::Workspace, |tx| {
                    insert_test_row(tx)?;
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
                .read(DbFile::Workspace, |conn| {
                    let count: i64 =
                        conn.query_row("SELECT COUNT(*) FROM test_writes", [], |row| row.get(0))?;
                    read_started.send(count).unwrap();
                    read_finished.recv_timeout(WAIT).unwrap();
                    Ok(())
                })
                .unwrap();
        });
        assert_eq!(reading.recv_timeout(WAIT).unwrap(), 0);
        assert_eq!(test_row_count(vault), 0);
        finish_read.send(()).unwrap();
        reader.join().unwrap();
        finish_write.send(()).unwrap();
        writer.join().unwrap();
    });

    assert_eq!(test_row_count(vault), 1);
}

// Nghiệm thu P-A07, Q2: hai câu SQL trong cùng lượt đọc giữ một mốc dù có commit xen giữa.
#[test]
fn read_keeps_one_snapshot_across_a_commit() {
    let directory = TempDir::new();
    let vault = Vault::open(&directory.0).unwrap();
    create_test_write_table(&vault);

    let counts = vault
        .read(DbFile::Workspace, |conn| {
            let count_rows = || {
                conn.query_row("SELECT COUNT(*) FROM test_writes", [], |row| {
                    row.get::<_, i64>(0)
                })
            };
            let before = count_rows()?;
            vault.write(DbFile::Workspace, insert_test_row)?;
            Ok((before, count_rows()?))
        })
        .unwrap();

    assert_eq!(counts, (0, 0));
    assert_eq!(test_row_count(&vault), 1);
}
