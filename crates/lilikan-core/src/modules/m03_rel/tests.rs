//! Dữ liệu thử chung cho ca dùng M3 và nâng lược đồ quan hệ.

use std::{fs, path::PathBuf};

use rusqlite::{Connection, Transaction, params, types::Value};
use uuid::Uuid;

use super::{CreateRelationType, create_relation_type};
use crate::common::error::AppError;
use crate::foundation::n1_vault::{
    object_registry::create_object,
    storage::{DbFile, Vault},
};

mod migration;

const OLD_DDL: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/phat-trien/sqlite/workspace/m03_rel/0001_khoi_tao.sql"
));

struct TestDir(PathBuf);

impl TestDir {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("lilikan-pm03-{}", Uuid::new_v4()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn open(&self) -> Vault {
        Vault::open(&self.0).unwrap()
    }

    fn snapshot(&self) -> Connection {
        Connection::open_with_flags(
            self.0.join("workspace.sqlite3"),
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .unwrap()
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn table_ddl() -> &'static str {
    let start = OLD_DDL.find("CREATE TABLE rel_types (").unwrap();
    let end = OLD_DDL[start..].find(") STRICT;").unwrap() + ") STRICT;".len();
    &OLD_DDL[start..start + end]
}

fn index_ddl() -> &'static str {
    OLD_DDL
        .lines()
        .find(|line| line.starts_with("CREATE INDEX ix_rel_types_scope "))
        .unwrap()
}

// Chỉ thay schema trước khi đặt dữ liệu; giữ sổ và checksum gốc của mọi migration khác.
fn install_type_schema(tx: &Transaction<'_>, ddl: &str) -> Result<(), AppError> {
    tx.execute_batch("DROP TABLE rel_types;")?;
    tx.execute_batch(ddl)?;
    tx.execute_batch(index_ddl())?;
    Ok(())
}

fn library_scope(tx: &Transaction<'_>) -> Result<Uuid, AppError> {
    let scope_id = Uuid::new_v4();
    create_object(tx, scope_id, "library", None, 1)?;
    tx.execute(
        "INSERT INTO scopes (scope_id, scope_kind, created_utc_ms) VALUES (?1, 'library', 1)",
        [scope_id.as_bytes()],
    )?;
    Ok(scope_id)
}

fn rows(conn: &Connection, sql: &str) -> Vec<Vec<Value>> {
    let mut statement = conn.prepare(sql).unwrap();
    let columns = statement.column_count();
    statement
        .query_map([], |row| {
            (0..columns)
                .map(|index| row.get::<_, Value>(index))
                .collect()
        })
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap()
}

fn request(scope_id: Uuid, family_no: Option<i64>) -> CreateRelationType {
    CreateRelationType {
        scope_id,
        family_no,
        name: "Song hành".into(),
        from_types: vec!["character".into()],
        to_types: vec!["place".into()],
        half_edge: false,
        must_coexist: false,
        acyclic: false,
        transitive: false,
        min_age_gap: None,
    }
}

fn scope(vault: &Vault) -> Uuid {
    vault.write(DbFile::Workspace, library_scope).unwrap()
}

fn write_counts(vault: &Vault) -> [i64; 2] {
    vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT (SELECT count(*) FROM objects), (SELECT count(*) FROM rel_types)",
                [],
                |row| Ok([row.get(0)?, row.get(1)?]),
            )?)
        })
        .unwrap()
}

fn rejection_issue(
    vault: &Vault,
    request: CreateRelationType,
    field: &str,
    reason: &str,
) -> Option<String> {
    let family_no = request.family_no;
    let before = write_counts(vault);
    let result = create_relation_type(vault, request, 5);
    let after = write_counts(vault);
    let expected_fields = [crate::common::error::FieldError {
        field: field.into(),
        reason_key: reason.into(),
    }];
    let rejected = result.as_ref().is_err_and(|error| {
        error.code == "input.invalid" && error.fields.as_deref() == Some(&expected_fields)
    });

    if rejected && after == before {
        None
    } else {
        Some(format!(
            "{family_no:?} / {field}: {result:?}, counts {before:?} -> {after:?}"
        ))
    }
}

// Nghiệm thu P-M03: ca 5 tạo loại họ 17 trên kho do N1 mở.
#[test]
fn creates_family_seventeen_through_m3() {
    let directory = TestDir::new();
    let vault = directory.open();
    let scope_id = scope(&vault);
    let type_id = create_relation_type(&vault, request(scope_id, Some(17)), 5).unwrap();

    vault
        .read(DbFile::Workspace, |conn| {
            let stored = conn.query_row(
                "SELECT family_no, name, from_types, to_types,
                        half_edge, must_coexist, acyclic, transitive, min_age_gap
                 FROM rel_types WHERE type_id = ?1 AND scope_id = ?2",
                params![type_id.as_bytes(), scope_id.as_bytes()],
                |row| {
                    Ok((
                        row.get::<_, i64>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                        row.get::<_, String>(3)?,
                        [row.get::<_, i64>(4)?, row.get(5)?, row.get(6)?, row.get(7)?],
                        row.get::<_, Option<i64>>(8)?,
                    ))
                },
            )?;
            assert_eq!(
                stored,
                (
                    17,
                    "Song hành".into(),
                    r#"["character"]"#.into(),
                    r#"["place"]"#.into(),
                    [0; 4],
                    None
                )
            );
            Ok(())
        })
        .unwrap();
    let object = vault.read_object(type_id).unwrap().unwrap();
    assert_eq!(object.kind, "rel_type");
    assert_eq!(object.owner_scope_id, Some(scope_id));
}

// Nghiệm thu P-M03: ca 6 từ chối từng thuộc tính riêng và không ghi.
#[test]
fn rejects_each_family_seventeen_inference_field() {
    type SetField = fn(&mut CreateRelationType);
    let directory = TestDir::new();
    let vault = directory.open();
    let scope_id = scope(&vault);
    let fields: [(&str, SetField); 5] = [
        ("half_edge", |req| req.half_edge = true),
        ("must_coexist", |req| req.must_coexist = true),
        ("acyclic", |req| req.acyclic = true),
        ("transitive", |req| req.transitive = true),
        ("min_age_gap", |req| req.min_age_gap = Some(0)),
    ];
    let issues: Vec<_> = fields
        .into_iter()
        .filter_map(|(field, set)| {
            let mut input = request(scope_id, Some(17));
            set(&mut input);
            rejection_issue(&vault, input, field, "invalid")
        })
        .collect();
    assert!(issues.is_empty(), "{issues:#?}");
}

// Nghiệm thu P-M03: ca 7 kiểm theo danh mục, kể cả 18 mà lược đồ chấp nhận.
#[test]
fn rejects_family_numbers_outside_the_catalog() {
    let directory = TestDir::new();
    let vault = directory.open();
    let scope_id = scope(&vault);
    let issues: Vec<_> = [0, 18]
        .into_iter()
        .filter_map(|family_no| {
            rejection_issue(
                &vault,
                request(scope_id, Some(family_no)),
                "family_no",
                "invalid",
            )
        })
        .collect();
    assert!(issues.is_empty(), "{issues:#?}");
}

// Nghiệm thu P-M03: ca 11 thiếu họ trả lỗi, dù DDL có mặc định 1.
#[test]
fn rejects_missing_family_even_with_a_database_default() {
    let directory = TestDir::new();
    let vault = directory.open();
    let scope_id = scope(&vault);
    vault
        .read(DbFile::Workspace, |conn| {
            let default: String = conn.query_row(
                "SELECT dflt_value FROM pragma_table_info('rel_types') WHERE name = 'family_no'",
                [],
                |row| row.get(0),
            )?;
            assert_eq!(default, "1");
            Ok(())
        })
        .unwrap();
    let issue = rejection_issue(&vault, request(scope_id, None), "family_no", "required");
    assert_eq!(issue, None);

    let type_id = create_relation_type(&vault, request(scope_id, Some(16)), 5).unwrap();
    vault
        .read(DbFile::Workspace, |conn| {
            let family_no: i64 = conn.query_row(
                "SELECT family_no FROM rel_types WHERE type_id = ?1",
                [type_id.as_bytes()],
                |row| row.get(0),
            )?;
            assert_eq!(family_no, 16);
            Ok(())
        })
        .unwrap();
}
