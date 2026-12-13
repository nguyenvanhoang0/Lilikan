use std::{num::NonZeroUsize, path::Path};

use rusqlite::{Connection, params};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{WikiProfileRecord, load_wiki_profile};
use crate::{
    common::{
        breakpoint::{is_breakpoint, with_breakpoints},
        error::AppError,
        file_ops::TempDir,
    },
    foundation::n1_vault::{
        object_registry::create_object,
        package::{CodecRegistry, ModuleRecords, PackageCodec, PackageSelection, open_package},
        storage::{DbFile, Vault},
    },
};

const PROFILE: Uuid = Uuid::from_u128(0x21);
const STORY: Uuid = Uuid::from_u128(0x10);

struct D03WikiCodec;

// Dùng bộ đọc gói đang có trên main để lấy lô Wiki của fixture D03.
impl PackageCodec for D03WikiCodec {
    fn name(&self) -> &str {
        "wiki"
    }

    fn capture(&self, _: &Connection, _: &PackageSelection) -> Result<ModuleRecords, AppError> {
        unreachable!("D03 fixture is only read")
    }

    fn validate(&self, record: &Value) -> Result<(), AppError> {
        WikiProfileRecord::from_package_record(record).map(|_| ())
    }
}

fn package_profile() -> Value {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/phat-trien/hop-dong/mau-bo-tep/goi-truyen");
    let mut codecs = CodecRegistry::default();
    codecs.register(&D03WikiCodec).unwrap();
    let package = open_package(&root, &codecs).unwrap();
    assert!(package.unsupported_codecs.is_empty());
    package
        .records
        .into_iter()
        .find(|record| record["id"] == PROFILE.to_string())
        .expect("D03 should contain Hạnh's profile")
}

fn workspace() -> (TempDir, Vault) {
    let directory = TempDir::new();
    let vault = Vault::open(&directory.0).unwrap();
    vault
        .write(DbFile::Workspace, |tx| {
            create_object(tx, STORY, "story", Some(STORY), 1)?;
            tx.execute(
                "INSERT INTO scopes (scope_id, scope_kind, created_utc_ms) VALUES (?1, 'story', 1)",
                [STORY.as_bytes()],
            )?;
            tx.execute(
                "INSERT INTO module_preferences (target_id, target_kind, module_code, level, updated_utc_ms)
                 VALUES (?1, 'story', 'm02_wiki', 'off', 1)",
                [STORY.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    (directory, vault)
}

fn profile_counts(conn: &Connection) -> rusqlite::Result<(i64, i64, i64)> {
    conn.query_row(
        "SELECT (SELECT count(*) FROM objects WHERE object_id = ?1),
                (SELECT count(*) FROM wiki_profiles WHERE profile_id = ?1),
                (SELECT count(*) FROM wiki_profile_types WHERE profile_id = ?1)",
        [PROFILE.as_bytes()],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    )
}

fn assert_profile_absent_after_reopen(directory: &TempDir, vault: Vault) {
    drop(vault);
    let reopened = Vault::open(&directory.0).unwrap();
    let counts = reopened
        .read(DbFile::Workspace, |conn| Ok(profile_counts(conn)?))
        .unwrap();
    assert_eq!(counts, (0, 0, 0));
}

// Nghiệm thu P-M13: đọc gói D03 và nạp Hạnh vào phạm vi đang tắt Wiki.
#[test]
fn restores_d03_profile_with_wiki_off() {
    let (_directory, vault) = workspace();
    let profile = WikiProfileRecord::from_package_record(&package_profile()).unwrap();
    vault
        .write(DbFile::Workspace, |tx| load_wiki_profile(tx, &profile))
        .unwrap();
    let object = vault
        .read_object(PROFILE)
        .unwrap()
        .expect("registered profile");
    assert_eq!(object.object_id, PROFILE);
    assert_eq!(object.kind, "wiki_profile");
    assert_eq!(object.owner_part, "m02_wiki");
    assert_eq!(object.owner_scope_id, Some(STORY));
    assert_eq!((object.created_utc_ms, object.updated_utc_ms), (1, 1));

    vault
        .read(DbFile::Workspace, |conn| {
            assert_eq!(profile_counts(conn)?, (1, 1, 1));
            let saved: (String, String, i64, i64) = conn.query_row(
                "SELECT p.title, t.type_code, p.created_utc_ms, p.updated_utc_ms
                 FROM wiki_profiles p JOIN wiki_profile_types t USING (profile_id)
                 WHERE p.profile_id = ?1",
                [PROFILE.as_bytes()],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )?;
            assert_eq!(saved, ("Hạnh".into(), "character".into(), 1, 1));
            let level: String = conn.query_row(
                "SELECT level FROM module_preferences WHERE target_id = ?1 AND module_code = ?2",
                params![STORY.as_bytes(), "m02_wiki"],
                |row| row.get(0),
            )?;
            assert_eq!(level, "off");
            Ok(())
        })
        .unwrap();
}

// Nghiệm thu P-M13: thiếu trường hoặc sai kiểu bị trình kiểm codec từ chối.
#[test]
fn rejects_incomplete_or_malformed_profile_records() {
    let record = package_profile();
    for (field, value) in [
        ("kind", json!("unknown")),
        ("codec_version", json!(2)),
        ("id", json!("invalid UUID")),
        ("owner_scope_id", json!("invalid UUID")),
        ("title", json!(17)),
        ("profile_type", json!(false)),
        ("created_utc_ms", json!(1.5)),
        ("updated_utc_ms", json!("1")),
    ] {
        let mut missing = record.clone();
        missing.as_object_mut().unwrap().remove(field);
        let mut malformed = record.clone();
        malformed[field] = value;
        for invalid in [missing, malformed] {
            let error = D03WikiCodec.validate(&invalid).unwrap_err();
            assert_eq!(error.code, "io.unreadable", "{field}");
        }
    }
}

// Nghiệm thu P-M13: ID sở hữu có dạng đúng nhưng phạm vi không tồn tại.
#[test]
fn rejects_missing_owner_scope_without_leaving_rows() {
    let (directory, vault) = workspace();
    let mut record = package_profile();
    record["owner_scope_id"] = json!(Uuid::new_v4());
    let profile = WikiProfileRecord::from_package_record(&record).unwrap();
    let error = vault
        .write(DbFile::Workspace, |tx| {
            let result = load_wiki_profile(tx, &profile);
            assert_eq!(profile_counts(tx)?, (0, 0, 0));
            result
        })
        .unwrap_err();
    assert_eq!(error.code, "db.integrity");
    assert_profile_absent_after_reopen(&directory, vault);
}

// Nghiệm thu P-M13: đã nạp đủ ba dòng trước khi bên gọi bị ngắt ở biên commit.
#[test]
fn rolls_back_loaded_rows_when_caller_is_interrupted_before_commit() {
    const POINT: &str = "vault.before_workspace_commit";
    let (directory, vault) = workspace();
    let profile = WikiProfileRecord::from_package_record(&package_profile()).unwrap();
    let mut before_commit = (0, 0, 0);
    let (result, hits) = with_breakpoints(&[(POINT, NonZeroUsize::MIN)], || {
        vault.write(DbFile::Workspace, |tx| {
            load_wiki_profile(tx, &profile)?;
            before_commit = profile_counts(tx)?;
            tx.cache_flush()?;
            Ok(())
        })
    })
    .unwrap();
    assert_eq!(hits.get(POINT), Some(&1));
    assert!(is_breakpoint(&result.unwrap_err(), POINT));
    assert_profile_absent_after_reopen(&directory, vault);
    assert_eq!(before_commit, (1, 1, 1));
}
