//! Kiểm ca dùng N6 trên kho thật và dữ liệu mẫu của bộ kiểm DDL.

use std::{collections::BTreeMap, fs, path::PathBuf};

use rusqlite::{Connection, types::Value as SqlValue};
use serde_json::json;

use super::*;
use crate::{
    common::{error::AppError, id::OpId},
    foundation::n1_vault::storage::{DbFile, Vault},
};

const LIBRARY: ScopeTarget = ScopeTarget::Library(LibraryId(Uuid::from_u128(0x01)));
const STORY_ID: StoryId = StoryId(Uuid::from_u128(0x10));
const STORY: ScopeTarget = ScopeTarget::Story(STORY_ID);
const VOLUME: ScopeTarget = ScopeTarget::Volume(VolumeId(Uuid::from_u128(0x12)));

struct TempDir(PathBuf);

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn sample_vault() -> (TempDir, Vault) {
    let directory = TempDir(std::env::temp_dir().join(format!("lilikan-{}", Uuid::new_v4())));
    let vault = Vault::open(&directory.0).unwrap();
    let conn = Connection::open(directory.0.join("workspace.sqlite3")).unwrap();
    conn.execute_batch(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/sqlite/du_lieu_mau/workspace.sql"
    )))
    .unwrap();
    (directory, vault)
}

fn get_scope(vault: &Vault, target: ScopeTarget) -> CfgScopeGetRes {
    cfg_scope_get(vault, CfgScopeGetReq { target }).unwrap()
}

fn module_change(code: &str, level: ModuleLevel) -> ModuleChange {
    ModuleChange::Module {
        module_code: code.into(),
        level,
    }
}

fn write_module(vault: &Vault, target: ScopeTarget, code: &str, level: ModuleLevel) {
    cfg_module_set(
        vault,
        CfgModuleSetReq {
            op_id: OpId::new(),
            target,
            change: module_change(code, level),
        },
        9,
    )
    .unwrap();
}

type Rows = Vec<Vec<SqlValue>>;

fn snapshot(vault: &Vault) -> (Rows, BTreeMap<String, Rows>) {
    vault
        .read(DbFile::Workspace, |conn| {
            let read_rows = |sql: &str| -> Result<Rows, AppError> {
                let mut stmt = conn.prepare(sql)?;
                let columns = stmt.column_count();
                let rows =
                    stmt.query_map([], |row| (0..columns).map(|index| row.get(index)).collect())?;
                Ok(rows.collect::<rusqlite::Result<_>>()?)
            };
            let schema = read_rows("SELECT * FROM sqlite_master ORDER BY name")?;
            let tables = schema
                .iter()
                .filter_map(|row| match (&row[0], &row[1]) {
                    (SqlValue::Text(kind), SqlValue::Text(table)) if kind == "table" => Some(table),
                    _ => None,
                })
                .filter(|table| {
                    !matches!(
                        table.as_str(),
                        "module_preferences"
                            | "feature_overrides"
                            | "core_events"
                            | "sqlite_sequence"
                    )
                })
                .map(|table| {
                    Ok((
                        table.clone(),
                        read_rows(&format!("SELECT * FROM \"{table}\""))?,
                    ))
                })
                .collect::<Result<_, AppError>>()?;
            Ok((schema, tables))
        })
        .unwrap()
}

#[test]
fn switches_leave_schema_and_other_tables_unchanged() {
    // Nghiệm thu P-C02: KT-01, 500 lệnh trên dữ liệu của mọi mô-đun có trong mẫu.
    let (_directory, vault) = sample_vault();
    let before = snapshot(&vault);
    let catalog = catalog::catalog().unwrap();
    let modules: Vec<_> = catalog.modules().collect();
    let features: Vec<_> = catalog
        .features
        .iter()
        .filter(|(_, feature)| feature.tier != catalog::FeatureTier::Core)
        .map(|(key, _)| key)
        .collect();
    let targets = [LIBRARY, STORY, VOLUME];
    let mut state = 7_u32;
    let mut pick = |len: usize| {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (state >> 8) as usize % len
    };
    for now in 0..500 {
        let target = targets[pick(targets.len())];
        let change = if pick(2) == 0 {
            module_change(
                modules[pick(modules.len())],
                [ModuleLevel::Off, ModuleLevel::Basic, ModuleLevel::Adv][pick(3)],
            )
        } else {
            ModuleChange::Feature {
                feature_key: features[pick(features.len())].to_string(),
                enabled: pick(2) == 0,
            }
        };
        cfg_module_set(
            &vault,
            CfgModuleSetReq {
                op_id: OpId::new(),
                target,
                change,
            },
            now,
        )
        .unwrap();
    }
    assert_eq!(snapshot(&vault), before);
    let events: i64 = vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT count(*) FROM core_events WHERE event_kind = 'scope.level_changed'",
                [],
                |row| row.get(0),
            )?)
        })
        .unwrap();
    assert_eq!(events, 500);
}

#[test]
fn inherits_per_key_and_preserves_received_story_defaults() {
    // Nghiệm thu P-C02: Quyển ghi đè một khóa, khóa khác vẫn theo Truyện.
    let (_directory, vault) = sample_vault();
    write_module(&vault, LIBRARY, "m01_idea", ModuleLevel::Basic);
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO scope_settings VALUES (?1, 'library', 'lang.default', '\"en\"', 9)",
                [LIBRARY.id().as_bytes()],
            )?;
            receive_story_defaults(tx, STORY_ID, 1, 9)
        })
        .unwrap();
    write_module(&vault, LIBRARY, "m01_idea", ModuleLevel::Off);
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE scope_settings SET value = '\"vi\"' WHERE target_kind = 'library'",
                [],
            )?;
            receive_story_defaults(tx, STORY_ID, 2, 10)
        })
        .unwrap();

    let volume = get_scope(&vault, VOLUME);
    assert_eq!(
        volume.settings["lang.default"],
        Effective {
            value: json!("en"),
            source: ScopeSource::Received(STORY_ID)
        }
    );
    assert_eq!(volume.settings["tl.color_layer"].value, "presence");
    assert_eq!(
        volume.settings["tl.color_layer"].source,
        ScopeSource::Scope(VOLUME)
    );
    assert_eq!(
        volume.settings["wiki.suggest"].source,
        ScopeSource::Scope(STORY)
    );
    assert_eq!(volume.modules["m01_idea"].value, ModuleLevel::Basic);
    assert_eq!(
        get_scope(&vault, LIBRARY).modules["m01_idea"].value,
        ModuleLevel::Off
    );
    assert_eq!(
        get_scope(&vault, STORY).modules["m04_tl"].value,
        ModuleLevel::Off
    );
    assert!(volume.features["tl.lin"].value);
}

#[test]
fn disables_dependents_without_rewriting_their_choices() {
    let (_directory, vault) = sample_vault();
    write_module(&vault, VOLUME, "m07_moc", ModuleLevel::Adv);
    assert!(get_scope(&vault, VOLUME).features["tl.clue"].value);
    write_module(&vault, STORY, "m02_wiki", ModuleLevel::Off);
    let blocked = get_scope(&vault, VOLUME);
    assert_eq!(blocked.modules["m07_moc"].value, ModuleLevel::Off);
    assert_eq!(blocked.missing_dependencies["m07_moc"], ["m02_wiki"]);
    assert!(!blocked.features["tl.clue"].value);
    write_module(&vault, STORY, "m02_wiki", ModuleLevel::Basic);
    assert_eq!(
        get_scope(&vault, VOLUME).modules["m07_moc"].value,
        ModuleLevel::Adv
    );
}

#[test]
fn retries_return_original_event_and_failed_events_rollback() {
    let (_directory, vault) = sample_vault();
    let op_id = OpId::new();
    let request = || CfgModuleSetReq {
        op_id,
        target: VOLUME,
        change: module_change("m04_tl", ModuleLevel::Adv),
    };
    let first = cfg_module_set(&vault, request(), 10).unwrap();
    write_module(&vault, VOLUME, "m04_tl", ModuleLevel::Off);
    assert_eq!(cfg_module_set(&vault, request(), 11).unwrap(), first);
    assert_eq!(
        get_scope(&vault, VOLUME).modules["m04_tl"].value,
        ModuleLevel::Off
    );
    vault.read(DbFile::Workspace, |conn| {
        let (scope, target, module): (Vec<u8>, Vec<u8>, String) = conn.query_row(
            "SELECT scope_id, object_id, json_extract(payload, '$.module') FROM core_events WHERE seq = ?1",
            [first.event_seq], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )?;
        assert_eq!(scope, STORY_ID.to_bytes());
        assert_eq!(target, *VOLUME.id().as_bytes());
        assert_eq!(module, "m04_tl");
        Ok(())
    }).unwrap();
    vault.write(DbFile::Workspace, |tx| {
        tx.execute_batch("CREATE TRIGGER test_fail_event BEFORE INSERT ON core_events BEGIN SELECT RAISE(ABORT, 'test event failure'); END")?;
        Ok(())
    }).unwrap();
    let error = cfg_module_set(
        &vault,
        CfgModuleSetReq {
            op_id: OpId::new(),
            target: VOLUME,
            change: module_change("m04_tl", ModuleLevel::Basic),
        },
        12,
    )
    .unwrap_err();
    assert_eq!(error.code, "db.integrity");
    assert_eq!(
        get_scope(&vault, VOLUME).modules["m04_tl"].value,
        ModuleLevel::Off
    );
}

#[test]
fn local_values_follow_catalog_and_invalid_input_never_writes() {
    // Nghiệm thu P-C02: sai kiểu hoặc khóa ngoài danh mục trả input.invalid và giữ dữ liệu.
    let (_directory, vault) = sample_vault();
    let read = |key: &str| cfg_local_get(&vault, CfgLocalGetReq { key: key.into() });
    let write = |key: &str, value| {
        cfg_local_set(
            &vault,
            CfgLocalSetReq {
                op_id: OpId::new(),
                key: key.into(),
                value,
            },
            10,
        )
    };
    assert_eq!(read("journal.enabled").unwrap().value, true);
    assert_eq!(read("ui.theme").unwrap().value, "giay_am");
    for (key, value) in [
        ("ui.theme", json!(false)),
        ("ui.theme", json!("unknown")),
        ("journal.enabled", json!("false")),
        ("lib.page_size", json!(1.0)),
        ("lib.page_size", json!(9_007_199_254_740_992_i64)),
        ("lang.default", json!("vi")),
    ] {
        assert_eq!(write(key, value).unwrap_err().code, "input.invalid");
    }
    assert_eq!(read("ui.theme").unwrap().value, "giay_am");
    assert_eq!(read("lib.page_size").unwrap().value, 48);
    assert_eq!(read("lang.default").unwrap_err().code, "input.invalid");
    write("journal.enabled", json!(false)).unwrap();
    write("ui.theme", json!("dark")).unwrap();
    write("lib.page_size", json!(24)).unwrap();
    assert_eq!(read("journal.enabled").unwrap().value, false);
    assert_eq!(read("ui.theme").unwrap().value, "dark");
    assert_eq!(read("lib.page_size").unwrap().value, 24);
    assert!(
        !get_scope(&vault, VOLUME)
            .settings
            .contains_key("journal.enabled")
    );
}

mod kits;
