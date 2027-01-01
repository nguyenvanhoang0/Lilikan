//! Nghiệm thu P-C52 ô 1: kho chép từ khuôn của bộ thử bằng kho dựng thật và mỗi ca có kho riêng.
#![cfg(test)]

#[path = "common/template.rs"]
mod template;

use std::path::{Path, PathBuf};

use lilikan_core::{
    common::id::OpId,
    foundation::{
        n1_vault::storage::Vault,
        n2_library::{LibStoryCreateReq, lib_story_create},
    },
};
use rusqlite::{Connection, OpenFlags, types::Value};
use uuid::Uuid;

struct Dir(PathBuf);

impl Dir {
    fn new() -> Self {
        Self(std::env::temp_dir().join(format!("lilikan-{}", Uuid::new_v4())))
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn connect(directory: &Path, file: &str) -> Connection {
    let path = directory.join(file);
    Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap()
}

/// Mọi hàng của `sql`, xếp theo nội dung.
fn rows(db: &Connection, sql: &str) -> Vec<String> {
    let mut statement = db.prepare(sql).unwrap();
    let width = statement.column_count();
    let mut rows = statement
        .query_map([], |row| {
            let values: Vec<Value> = (0..width)
                .map(|i| row.get(i))
                .collect::<rusqlite::Result<_>>()?;
            Ok(format!("{values:?}"))
        })
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    rows.sort_unstable();
    rows
}

fn names(db: &Connection) -> Vec<String> {
    db.prepare("SELECT name FROM sqlite_schema WHERE type='table' ORDER BY name")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

#[test]
fn a_seeded_vault_equals_a_real_one() {
    let root = Dir::new();
    let [seeded, real] = ["seeded", "real"].map(|name| root.0.join(name));
    template::seed(&seeded);
    for directory in [&seeded, &real] {
        drop(Vault::open(directory).unwrap());
    }
    for file in ["workspace.sqlite3", "journal.sqlite3", "index.sqlite3"] {
        let [left, right] = [&seeded, &real].map(|directory| connect(directory, file));
        assert!(!names(&right).is_empty(), "{file}");
        for sql in [
            "PRAGMA application_id",
            "PRAGMA user_version",
            "PRAGMA journal_mode",
            "SELECT * FROM sqlite_schema",
        ] {
            assert_eq!(rows(&left, sql), rows(&right, sql), "{file}: {sql}");
        }
        for table in names(&right) {
            // Giờ chạy migration là cột duy nhất được khác.
            let columns = if table == "schema_migrations" {
                "owner,seq,name,checksum,app_version"
            } else {
                "*"
            };
            let sql = format!("SELECT {columns} FROM \"{table}\"");
            assert_eq!(rows(&left, &sql), rows(&right, &sql), "{file}: {sql}");
        }
    }
}

#[test]
fn seeded_vaults_do_not_share_anything() {
    let root = Dir::new();
    let [first, second] = ["first", "second"].map(|name| {
        let directory = root.0.join(name);
        template::seed(&directory);
        let vault = Vault::open(&directory).unwrap();
        (directory, vault)
    });
    let objects = |directory: &Path| {
        rows(
            &connect(directory, "workspace.sqlite3"),
            "SELECT object_id FROM objects",
        )
    };
    let create = |vault: &Vault| {
        lib_story_create(vault, LibStoryCreateReq { op_id: OpId::new() }, 1).unwrap();
    };
    create(&first.1);
    assert!(!objects(&first.0).is_empty());
    assert!(objects(&second.0).is_empty());
    // Khuôn chụp trước khi có phạm vi Thư viện nên hai kho không chung ID nào.
    create(&second.1);
    let other = objects(&second.0);
    assert!(objects(&first.0).iter().all(|id| !other.contains(id)));
    // Thư mục đã có kho thì khuôn không đè lên.
    template::seed(&first.0);
    assert!(!objects(&first.0).is_empty());
}
