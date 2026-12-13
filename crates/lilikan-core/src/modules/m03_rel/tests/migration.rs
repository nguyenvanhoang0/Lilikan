//! Nghiệm thu giao dịch đổi cột qua đường mở kho N1.

use std::fs;

use super::*;
use crate::foundation::n1_vault::storage::open_with_workspace_migrations_through;

const SCHEMA: &str = "SELECT type, name, tbl_name, sql FROM sqlite_schema ORDER BY type, name";
const LEDGER: &str = "SELECT owner, seq, name, checksum, app_version, applied_utc_ms
                      FROM schema_migrations ORDER BY owner, seq";
const INDEX: &str = "SELECT name, tbl_name, sql FROM sqlite_schema
                     WHERE type = 'index' AND tbl_name = 'rel_types' ORDER BY name";
const RELATION_ROWS: [&str; 6] = [
    "SELECT type_id, scope_id, family_no, name, inverse_name, from_types, to_types,
            directed, half_edge, important, max_count, must_coexist, acyclic, transitive,
            min_age_gap, variants, builtin, created_utc_ms FROM rel_types ORDER BY type_id",
    "SELECT context_id, relation_id, type_id, source_id, source_kind, target_id, target_kind,
            variant, scope_note, important, secret, is_real, proposition_id, proposition_kind,
            created_utc_ms FROM rel_relations ORDER BY context_id, relation_id",
    "SELECT goal_id, context_id, holder_id, holder_kind, wanted_type_id, wanted_target_id,
            wanted_target_kind, from_mode, from_chapter_id, from_scene_id, from_world_min, note
     FROM rel_goals ORDER BY goal_id",
    "SELECT span_id, context_id, relation_id, start_mode, start_chapter_id, start_scene_id,
            start_world_min, end_mode, end_chapter_id, end_scene_id, end_world_min, note
     FROM rel_spans ORDER BY span_id",
    "SELECT context_id, relation_id, travel_mode, days, requires
     FROM rel_route_costs ORDER BY context_id, relation_id, travel_mode",
    "SELECT context_id, rule_code, result_key, decision, created_relation_id, decided_utc_ms
     FROM rel_inference_marks ORDER BY context_id, rule_code, result_key",
];

fn open_m3_0001(directory: &Path) -> Result<Vault, AppError> {
    open_with_workspace_migrations_through(directory, "m03_rel", 1)
}

fn legacy_workspace(directory: &TestWorkspace, number_of_types: i64, with_links: bool) {
    // Tạo bằng bộ chạy N1 và các tệp SQL nhúng của bản M3 0001.
    let vault = open_m3_0001(directory.path()).unwrap();
    if number_of_types == 0 {
        return;
    }
    vault
        .write(DbFile::Workspace, |tx| {
            let scope_id = library_scope(tx)?;
            let mut type_ids = Vec::new();
            for family_no in 1..=number_of_types {
                let type_id = Uuid::new_v4();
                create_object(tx, type_id, "rel_type", Some(scope_id), family_no)?;
                tx.execute(
                    "INSERT INTO rel_types
                        (type_id, scope_id, family_no, name, inverse_name, from_types, to_types,
                         directed, half_edge, important, max_count, must_coexist,
                         acyclic, transitive, min_age_gap, variants, builtin, created_utc_ms)
                     VALUES (?1, ?2, ?3, 'Companion', 'Reciprocal', '[\"character\"]', '[\"place\"]',
                             0, 1, 1, 2, 1, 1, 1, 3, '[\"known\"]', 1, ?3)",
                    params![type_id.as_bytes(), scope_id.as_bytes(), family_no],
                )?;
                type_ids.push(type_id);
            }
            if with_links {
                seed_links(tx, scope_id, type_ids[0])?;
            }
            Ok(())
        })
        .unwrap();
}

fn seed_links(tx: &Transaction<'_>, scope_id: Uuid, type_id: Uuid) -> Result<(), AppError> {
    let context_id = Uuid::new_v4();
    create_object(tx, context_id, "context", Some(scope_id), 1)?;
    tx.execute(
        "INSERT INTO contexts (context_id, scope_id, context_kind, created_utc_ms)
         VALUES (?1, ?2, 'library', 1)",
        params![context_id.as_bytes(), scope_id.as_bytes()],
    )?;
    let source_id = Uuid::new_v4();
    let target_id = Uuid::new_v4();
    for (id, title) in [(source_id, "Source"), (target_id, "Target")] {
        create_object(tx, id, "wiki_profile", Some(scope_id), 1)?;
        tx.execute(
            "INSERT INTO wiki_profiles (profile_id, title, created_utc_ms, updated_utc_ms)
             VALUES (?1, ?2, 1, 1)",
            params![id.as_bytes(), title],
        )?;
    }

    let first_relation = Uuid::new_v4();
    for relation_id in [first_relation, Uuid::new_v4()] {
        create_object(tx, relation_id, "rel_relation", Some(scope_id), 1)?;
        tx.execute(
            "INSERT INTO rel_relations
                (context_id, relation_id, type_id, source_id, source_kind, target_id, target_kind,
                 variant, scope_note, important, secret, is_real, created_utc_ms)
             VALUES (?1, ?2, ?3, ?4, 'wiki_profile', ?5, 'wiki_profile',
                     'known', 'Companion note', 1, 1, 0, 4)",
            params![
                context_id.as_bytes(),
                relation_id.as_bytes(),
                type_id.as_bytes(),
                source_id.as_bytes(),
                target_id.as_bytes()
            ],
        )?;
    }
    tx.execute(
        "INSERT INTO rel_goals
            (goal_id, context_id, holder_id, holder_kind, wanted_type_id, wanted_target_id,
             wanted_target_kind, from_mode, from_world_min, note)
         VALUES (?1, ?2, ?3, 'wiki_profile', ?4, ?5, 'wiki_profile', 'calendar', 18.5, 'Goal')",
        params![
            Uuid::new_v4().as_bytes(),
            context_id.as_bytes(),
            source_id.as_bytes(),
            type_id.as_bytes(),
            target_id.as_bytes()
        ],
    )?;
    let relation_key = [context_id.as_bytes(), first_relation.as_bytes()];
    tx.execute(
        "INSERT INTO rel_spans
            (span_id, context_id, relation_id, start_mode, start_world_min, end_mode, note)
         VALUES (randomblob(16), ?1, ?2, 'calendar', 2.5, 'ongoing', 'Span')",
        relation_key,
    )?;
    tx.execute(
        "INSERT INTO rel_route_costs (context_id, relation_id, travel_mode, days, requires)
         VALUES (?1, ?2, 'walk', 2.5, '[\"known\"]')",
        relation_key,
    )?;
    tx.execute(
        "INSERT INTO rel_inference_marks
            (context_id, rule_code, result_key, decision, created_relation_id, decided_utc_ms)
         VALUES (?1, 'fixture_rule', 'fixture_result', 'accepted', ?2, 3)",
        relation_key,
    )?;
    Ok(())
}

fn applied_sequence(conn: &Connection) -> i64 {
    conn.query_row(
        "SELECT max(seq) FROM schema_migrations WHERE owner = 'm03_rel'",
        [],
        |row| row.get(0),
    )
    .unwrap()
}

fn assert_upgraded(conn: &Connection) {
    assert_eq!(applied_sequence(conn), 2, "m03_rel/0002 was not committed");
    let version = rusqlite::version_number();
    assert!(
        version >= 3_035_000,
        "DROP COLUMN requires SQLite >= 3.35, got {}",
        rusqlite::version()
    );
    assert!(rows(conn, "PRAGMA foreign_key_check").is_empty());
}

fn related_data(conn: &Connection) -> [Vec<Vec<Value>>; 6] {
    RELATION_ROWS.map(|statement| rows(conn, statement))
}

fn assert_opened_upgraded(directory: &TestWorkspace) {
    let vault = directory.open();
    vault
        .read(DbFile::Workspace, |conn| {
            assert_upgraded(conn);
            assert_eq!(
                conn.pragma_query_value(None, "foreign_keys", |row| row.get::<_, i64>(0))?,
                1
            );
            Ok(())
        })
        .unwrap();
}

fn assert_upgraded_schema_matches_fresh(directory: &TestWorkspace, fresh: &TestWorkspace) {
    let upgraded = directory.snapshot();
    let created = fresh.snapshot();
    assert_upgraded(&upgraded);
    assert_upgraded(&created);
    assert_eq!(rows(&upgraded, SCHEMA), rows(&created, SCHEMA));
}

// Nghiệm thu P-M03: ca 1 nâng kho 5 loại, 2 cạnh, 1 mục tiêu và cả ba bảng lá.
#[test]
fn commits_upgrade_with_incoming_foreign_keys() {
    let directory = TestWorkspace::new();
    legacy_workspace(&directory, 5, true);
    let before = {
        let old = directory.snapshot();
        assert_eq!(applied_sequence(&old), 1);
        assert!(rows(&old, "PRAGMA foreign_key_check").is_empty());
        related_data(&old)
    };
    assert_eq!(before.each_ref().map(Vec::len), [5, 2, 1, 1, 1, 1]);
    assert_opened_upgraded(&directory);
    assert_eq!(related_data(&directory.snapshot()), before);
}

// Nghiệm thu P-M03: ca 2 đường tạo mới commit 0002 và giống đường nâng kho có dữ liệu.
#[test]
fn fresh_workspace_schema_matches_populated_upgrade() {
    let directory = TestWorkspace::new();
    legacy_workspace(&directory, 5, true);
    let fresh = TestWorkspace::new();
    assert_opened_upgraded(&fresh);
    assert_opened_upgraded(&directory);
    assert_upgraded_schema_matches_fresh(&directory, &fresh);
}

// Nghiệm thu P-M03: ca 3 kho 0001 rỗng nâng thành schema của kho tạo mới.
#[test]
fn commits_empty_upgrade_with_fresh_schema() {
    let directory = TestWorkspace::new();
    legacy_workspace(&directory, 0, false);
    assert_opened_upgraded(&directory);
    let fresh = TestWorkspace::new();
    assert_opened_upgraded(&fresh);
    assert_upgraded_schema_matches_fresh(&directory, &fresh);
}

// Nghiệm thu P-M03: ca 4 DROP gặp chỉ mục bám cột, sau khi UPDATE đã chạy xong.
#[test]
fn rolls_back_when_drop_column_is_interrupted_after_copy() {
    let directory = TestWorkspace::new();
    legacy_workspace(&directory, 5, true);
    let writer = Connection::open(directory.database()).unwrap();
    writer
        .execute_batch("CREATE INDEX ix_pm03_break_after_update ON rel_types (family_no);")
        .unwrap();
    let schema_before = rows(&writer, SCHEMA);
    let ledger_before = rows(&writer, LEDGER);
    let data_before = related_data(&writer);
    drop(writer);

    let error = Vault::open(directory.path())
        .err()
        .expect("expected DROP COLUMN to fail");
    let detail = error.detail.unwrap();
    assert!(detail.contains("0002_ho_17_khac.sql"), "{detail}");
    assert!(
        detail.contains("ix_pm03_break_after_update") && detail.contains("after drop column"),
        "{detail}"
    );

    let reopened = directory.snapshot();
    assert_eq!(applied_sequence(&reopened), 1);
    assert_eq!(rows(&reopened, SCHEMA), schema_before);
    assert_eq!(rows(&reopened, LEDGER), ledger_before);
    assert_eq!(related_data(&reopened), data_before);
    assert!(rows(&reopened, "PRAGMA foreign_key_check").is_empty());
    drop(reopened);
    let writer = Connection::open(directory.database()).unwrap();
    writer
        .execute_batch("DROP INDEX ix_pm03_break_after_update;")
        .unwrap();
    drop(writer);

    assert_opened_upgraded(&directory);
    assert_eq!(related_data(&directory.snapshot()), data_before);
}

fn assert_refuses_unknown(
    directory: &TestWorkspace,
    sequence: i64,
    open: impl FnOnce(&Path) -> Result<Vault, AppError>,
) {
    let database = directory.database();
    {
        let conn = Connection::open(&database).unwrap();
        let checkpoint: (i64, i64, i64) = conn
            .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?))
            })
            .unwrap();
        assert_eq!(checkpoint, (0, 0, 0));
    }
    let bytes_before = fs::read(&database).unwrap();
    let before = {
        let conn = directory.snapshot();
        (
            rows(&conn, SCHEMA),
            rows(&conn, LEDGER),
            related_data(&conn),
        )
    };
    let error = open(directory.path())
        .err()
        .expect("opener unexpectedly accepted an unknown migration");
    assert_eq!(error.code, "vault.format_newer");
    assert_eq!(
        error.detail.unwrap(),
        format!("workspace.sqlite3: unknown migration m03_rel/{sequence}")
    );
    assert_eq!(fs::read(database).unwrap(), bytes_before);
    let conn = directory.snapshot();
    assert_eq!(
        (
            rows(&conn, SCHEMA),
            rows(&conn, LEDGER),
            related_data(&conn)
        ),
        before
    );
}

// Nghiệm thu P-M03: ca 8 bản chỉ biết M3 0001 từ chối kho đã chạy 0002 thật.
#[test]
fn upgraded_workspace_refuses_m3_0001_opener_without_writing() {
    let directory = TestWorkspace::new();
    legacy_workspace(&directory, 5, true);
    drop(open_m3_0001(directory.path()).unwrap());
    let before_upgrade = {
        let conn = directory.snapshot();
        assert_eq!(applied_sequence(&conn), 1);
        related_data(&conn)
    };
    assert_opened_upgraded(&directory);
    {
        let conn = directory.snapshot();
        assert_eq!(
            rows(
                &conn,
                "SELECT seq FROM schema_migrations WHERE owner = 'm03_rel' ORDER BY seq"
            ),
            [[Value::Integer(1)], [Value::Integer(2)]]
        );
        assert_eq!(related_data(&conn), before_upgrade);
    }
    assert_refuses_unknown(&directory, 2, open_m3_0001);
    assert_opened_upgraded(&directory);
}

// Hồi quy riêng: bản hiện hành vẫn từ chối mục sổ lạ trong tương lai.
#[test]
fn current_opener_refuses_unknown_m3_ledger_version_without_writing() {
    let directory = TestWorkspace::new();
    let vault = directory.open();
    let sequence = vault
        .write(DbFile::Workspace, |tx| {
            let known = applied_sequence(tx);
            tx.execute(
                "INSERT INTO schema_migrations (owner, seq, name, checksum, app_version, applied_utc_ms)
                 SELECT owner, seq + 1, 'future.sql', checksum, app_version, applied_utc_ms
                 FROM schema_migrations WHERE owner = 'm03_rel' AND seq = ?1",
                [known],
            )?;
            Ok(known + 1)
        })
        .unwrap();
    drop(vault);
    assert_refuses_unknown(&directory, sequence, |path| Vault::open(path));
}

// Nghiệm thu P-M03: ca 9 định nghĩa chỉ mục là hồi quy, phải còn sau khi 0002 commit.
#[test]
fn preserves_type_indexes_after_committed_upgrade() {
    let directory = TestWorkspace::new();
    legacy_workspace(&directory, 5, true);
    let before = rows(&directory.snapshot(), INDEX);
    assert!(
        before
            .iter()
            .any(|row| row[0] == Value::Text("ix_rel_types_scope".into()))
    );
    assert_opened_upgraded(&directory);
    assert_eq!(rows(&directory.snapshot(), INDEX), before);
}

// Nghiệm thu P-M03: ca 10 giữ nguyên ID và số họ của cả 16 họ đã có.
#[test]
fn retains_all_existing_family_numbers_after_commit() {
    let directory = TestWorkspace::new();
    legacy_workspace(&directory, 16, false);
    let query = "SELECT type_id, family_no FROM rel_types ORDER BY family_no";
    let original = rows(&directory.snapshot(), query);
    assert_eq!(original.len(), 16);
    assert_opened_upgraded(&directory);
    assert_eq!(rows(&directory.snapshot(), query), original);
}
