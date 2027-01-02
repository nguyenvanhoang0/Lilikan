//! P-C47: nhiều nơi nghe lượt ghi, và nơi chỉ nghe phần có nội dung để sao lưu.

use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

use super::{AppError, DbFile, TempDir, Transaction, Vault, seeded_sample};
use crate::foundation::n1_vault::storage::CommitObserver;

type Heard = (Arc<AtomicUsize>, Arc<CommitObserver>);

fn counter() -> Heard {
    let heard = Arc::new(AtomicUsize::new(0));
    let seen = heard.clone();
    let observer: Arc<CommitObserver> = Arc::new(move |_: &Vault| {
        seen.fetch_add(1, Ordering::Relaxed);
    });
    (heard, observer)
}

fn listening() -> (TempDir, Vault, Heard, Heard) {
    let (directory, vault) = seeded_sample(41);
    let (every, content) = (counter(), counter());
    vault.observe_workspace_commits(&every.1);
    vault.observe_content_commits(&content.1);
    (directory, vault, every, content)
}

/// Số lượt báo cho nơi nghe mọi lượt ghi và nơi chỉ nghe nội dung.
fn heard(write: impl FnOnce(&Transaction<'_>) -> Result<usize, AppError>) -> (usize, usize) {
    let (_directory, vault, every, content) = listening();
    assert!(vault.write(DbFile::Workspace, write).unwrap() > 0);
    (
        every.0.load(Ordering::Relaxed),
        content.0.load(Ordering::Relaxed),
    )
}

const LOCAL_ROW: &str = "INSERT OR REPLACE INTO local_settings (setting_key, value, updated_utc_ms)
                         VALUES ('ui.theme', '\"dark\"', 1)";

// Ca 6, 9: đổi nội dung thì cả hai nghe, đổi trạng thái của máy thì chỉ nơi cập nhật chỉ mục tìm kiếm nghe.
#[test]
fn local_state_is_heard_only_by_the_listener_of_every_commit() {
    assert_eq!(
        heard(|tx| Ok(tx.execute("UPDATE stories SET title = 'Mới'", [])?)),
        (1, 1)
    );
    assert_eq!(heard(|tx| Ok(tx.execute(LOCAL_ROW, [])?)), (1, 0));
    assert_eq!(
        heard(|tx| Ok(
            tx.execute(LOCAL_ROW, [])? + tx.execute("UPDATE stories SET title = 'Mới'", [])?
        )),
        (1, 1)
    );
}

// Kề bên: câu xóa cả bảng và bảng WITHOUT ROWID không gọi update_hook.
#[test]
fn commits_without_row_hooks_are_still_told_apart() {
    for (table, expected) in [("local_probe", (1, 0)), ("probe", (1, 1))] {
        for (shape, change) in [
            ("", "DELETE FROM"),
            ("WITHOUT ROWID", "INSERT OR REPLACE INTO"),
            ("WITHOUT ROWID", "UPDATE"),
        ] {
            let (_directory, vault, every, content) = listening();
            vault
                .write(DbFile::Workspace, |tx| {
                    Ok(tx.execute_batch(&format!(
                        "CREATE TABLE {table} (id INTEGER PRIMARY KEY, name TEXT) {shape};
                         INSERT INTO {table} VALUES (1, 'a'), (2, 'b');"
                    ))?)
                })
                .unwrap();
            let before = (
                every.0.swap(0, Ordering::Relaxed),
                content.0.swap(0, Ordering::Relaxed),
            );
            assert_eq!(before.0, 1);
            let sql = match change {
                "UPDATE" => format!("UPDATE {table} SET name = 'c'"),
                "DELETE FROM" => format!("DELETE FROM {table}"),
                _ => format!("{change} {table} VALUES (1, 'c')"),
            };
            vault
                .write(DbFile::Workspace, |tx| Ok(tx.execute(&sql, [])?))
                .unwrap();
            let after = (
                every.0.load(Ordering::Relaxed),
                content.0.load(Ordering::Relaxed),
            );
            assert_eq!(after, expected, "{sql} {shape}");
        }
    }
}

#[test]
fn a_dropped_listener_leaves_the_others_listening() {
    let (_directory, vault, every, content) = listening();
    let rename = || {
        vault
            .write(DbFile::Workspace, |tx| {
                Ok(tx.execute("UPDATE stories SET title = 'Mới'", [])?)
            })
            .unwrap()
    };
    rename();
    drop(every.1);
    rename();
    let late = counter();
    vault.observe_workspace_commits(&late.1);
    rename();
    let count = |heard: &AtomicUsize| heard.load(Ordering::Relaxed);
    assert_eq!((count(&every.0), count(&content.0)), (1, 3));
    assert_eq!(count(&late.0), 1);
}

#[test]
fn a_failed_or_empty_write_is_not_announced() {
    let (_directory, vault, every, content) = listening();
    let nothing = vault.write(DbFile::Workspace, |tx| {
        Ok(tx.execute("UPDATE stories SET title = 'Mới' WHERE 0", [])?)
    });
    assert_eq!(nothing.unwrap(), 0);
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute("UPDATE stories SET title = 'Mới'", [])?;
            Err::<(), _>(AppError::new("input.invalid"))
        })
        .unwrap_err();
    assert_eq!(every.0.load(Ordering::Relaxed), 0);
    assert_eq!(content.0.load(Ordering::Relaxed), 0);
}
