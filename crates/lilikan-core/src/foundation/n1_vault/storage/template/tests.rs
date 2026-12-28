use super::*;
use crate::{
    common::id::OpId,
    foundation::n1_vault::opening::{VaultOpenReq, vault_open},
};
use rusqlite::types::Value;
use std::sync::Barrier;

fn fresh() -> Arc<Cache> {
    let cache = Arc::new(Cache::default());
    FIXTURE.set(Some(cache.clone()));
    cache
}

fn real() -> Directory {
    let dir = Directory::new();
    let _real = RealOpen::enter();
    drop(Vault::open(&dir.0).unwrap());
    dir
}

fn query(db: &Connection, sql: &str) -> Vec<Vec<Value>> {
    let mut stmt = db.prepare(sql).unwrap();
    let n = stmt.column_count();
    let mut rows = stmt
        .query_map([], |r| {
            (0..n)
                .map(|i| r.get(i))
                .collect::<rusqlite::Result<Vec<Value>>>()
        })
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    rows.sort_by_cached_key(|row| format!("{row:?}"));
    rows
}

fn compare(left: &Path, right: &Path) {
    for file in FILES {
        let [a, b] = [left, right].map(|p| {
            Connection::open_with_flags(p.join(file.name()), OpenFlags::SQLITE_OPEN_READ_ONLY)
                .unwrap()
        });
        let check =
            |sql: &str| assert_eq!(query(&a, sql), query(&b, sql), "{}: {sql}", file.name());
        for sql in [
            "PRAGMA application_id",
            "PRAGMA user_version",
            "PRAGMA journal_mode",
            "SELECT * FROM sqlite_schema",
        ] {
            check(sql);
        }
        for row in query(&a, "SELECT name FROM sqlite_schema WHERE type='table'") {
            let Value::Text(name) = &row[0] else {
                unreachable!()
            };
            let fields = if name == "schema_migrations" {
                "owner,seq,name,checksum,app_version"
            } else {
                "*"
            };
            check(&format!(
                "SELECT {fields} FROM \"{}\"",
                name.replace('"', "\"\"")
            ));
        }
    }
}

fn copied(reference: &Path) -> Directory {
    let dir = Directory::new();
    drop(Vault::open(&dir.0).unwrap());
    compare(&dir.0, reference);
    dir
}

// Nghiệm thu P-C23 ô 1: đối chứng luôn dựng thật.
#[test]
fn matches_real_databases() {
    let cache = fresh();
    let reference = real();
    let _copy = copied(&reference.0);
    assert_eq!(cache.copies.load(Ordering::SeqCst), 1);
}

// Nghiệm thu P-C23 ô 2: SQL thật đổi khi thư mục cũ còn trên đĩa.
#[test]
fn rejects_stale_directory() {
    let root = Directory::new();
    let inputs = migration::template_inputs();
    let mut old = inputs.clone();
    let changed = format!("{}\n-- old", old[0].1);
    old[0].1 = &changed;
    let stale = root.0.join(key(&old));
    fs::create_dir(&stale).unwrap();
    fs::write(stale.join(DbFile::Workspace.name()), b"stale").unwrap();
    assert_ne!(key(&old), key(&inputs));
    let _real = RealOpen::enter();
    let data = build(&root.0);
    assert_eq!(
        fs::read(stale.join(DbFile::Workspace.name())).unwrap(),
        b"stale"
    );
    let reference = real();
    let copy = Directory::new();
    for (file, bytes) in FILES.into_iter().zip(data) {
        fs::write(copy.0.join(file.name()), bytes).unwrap();
    }
    compare(&copy.0, &reference.0);
}

// Nghiệm thu P-C23 ô 3: sinh ID sau khi chép.
#[test]
fn initializes_distinct_ids() {
    let cache = fresh();
    let reference = real();
    let ids = || {
        let dir = copied(&reference.0);
        let folder = Directory::new();
        let (vault, res) = vault_open(VaultOpenReq {
            op_id: OpId::new(),
            workspace_directory: dir.0.to_str().unwrap().into(),
            vault_folder: Some(folder.0.to_str().unwrap().into()),
        })
        .unwrap();
        let (scope, context): (Vec<u8>, Vec<u8>) = vault
            .read(DbFile::Workspace, |db| {
                Ok(db.query_row(
                    "SELECT scope_id,context_id FROM contexts WHERE context_kind='library'",
                    [],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )?)
            })
            .unwrap();
        (res.vault_id.unwrap(), scope, context)
    };
    let a = ids();
    let b = ids();
    assert_ne!(a.0, b.0);
    assert_ne!(a.1, b.1);
    assert_ne!(a.2, b.2);
    assert_eq!(cache.copies.load(Ordering::SeqCst), 2);
}

// Nghiệm thu P-C23 ô 4: cùng chạm bộ đệm mới, từng bản phải dùng được.
#[test]
fn publishes_once_to_sixteen_readers() {
    let cache = fresh();
    let reference = real();
    let barrier = Barrier::new(16);
    let dirs = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..16)
            .map(|_| {
                scope.spawn(|| {
                    FIXTURE.set(Some(cache.clone()));
                    barrier.wait();
                    copied(&reference.0)
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().unwrap())
            .collect::<Vec<_>>()
    });
    assert_eq!(cache.builds.load(Ordering::SeqCst), 1);
    assert_eq!(cache.copies.load(Ordering::SeqCst), 16);
    Connection::open(dirs[0].0.join(DbFile::Workspace.name()))
        .unwrap()
        .execute_batch("CREATE TABLE local_change(id INTEGER)")
        .unwrap();
    compare(&dirs[1].0, &reference.0);
    let _later = copied(&reference.0);
}

// Nghiệm thu P-C23 ô 5: hồi quy, xanh trên mã cũ khi chạy riêng và cùng bộ.
#[test]
fn opens_independently() {
    fresh();
    let reference = real();
    let _dir = copied(&reference.0);
}

// Nghiệm thu P-C23 ô 6: giới hạn là hồi quy xanh, đối chứng phải chép.
#[test]
fn migration_limit_bypasses_template() {
    let cache = fresh();
    let dir = Directory::new();
    let vault = open_with_workspace_migrations_through(&dir.0, "m01_idea", 1).unwrap();
    let seq: i64 = vault
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT max(seq) FROM schema_migrations WHERE owner='m01_idea'",
                [],
                |r| r.get(0),
            )?)
        })
        .unwrap();
    assert_eq!(seq, 1);
    assert_eq!(cache.copies.load(Ordering::SeqCst), 0);
    let other = Directory::new();
    drop(Vault::open(&other.0).unwrap());
    assert_eq!(cache.copies.load(Ordering::SeqCst), 1);
}
