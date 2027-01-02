//! Nghiệm thu các migration `m07_moc` từ 0002 qua đường mở kho N1.

use super::*;

const SCHEMA: &str = "SELECT type, name, tbl_name, sql FROM sqlite_schema ORDER BY type, name";
const LEDGER: &str = "SELECT owner, seq, name, checksum, app_version, applied_utc_ms
                      FROM schema_migrations ORDER BY owner, seq";
const M7_INDEXES: &str = "SELECT name, tbl_name, sql FROM sqlite_schema
                          WHERE type = 'index'
                            AND tbl_name IN ('moc_fact_states', 'moc_relation_states', 'moc_knowledge')
                          ORDER BY name";
const OLD_FACT_ROWS: &str = "SELECT fact_id, context_id, profile_id, profile_kind, attribute_code, value,
                                    start_mode, start_chapter_id, start_scene_id, start_anchor_id,
                                    start_binding_no, start_world_min, start_event_id, start_event_edge,
                                    end_mode, end_chapter_id, end_scene_id, end_anchor_id,
                                    end_binding_no, end_world_min, end_event_id, end_event_edge,
                                    basis_code, evidence_id, created_utc_ms
                             FROM moc_fact_states ORDER BY fact_id";
const OLD_RELATION_ROWS: &str = "SELECT state_id, context_id, relation_id, relation_kind, value,
                                        start_mode, start_chapter_id, start_scene_id, start_world_min,
                                        start_event_id, start_event_edge, end_mode, end_chapter_id,
                                        end_scene_id, end_world_min, end_event_id, end_event_edge,
                                        evidence_id
                                 FROM moc_relation_states ORDER BY state_id";
const OLD_KNOWLEDGE_ROWS: &str = "SELECT knowledge_id, context_id, claim_id, knower_id, knower_kind,
                                         belief_code, from_mode, from_chapter_id, from_scene_id,
                                         from_anchor_id, from_binding_no, from_world_min, evidence_id
                                  FROM moc_knowledge ORDER BY knowledge_id";

#[derive(Clone, Copy)]
struct BoundaryValues {
    mode: &'static str,
    chapter_id: Option<Uuid>,
    scene_id: Option<Uuid>,
    anchor_id: Option<Uuid>,
    binding_no: Option<i64>,
    world_min: Option<f64>,
    event_id: Option<Uuid>,
    event_edge: Option<&'static str>,
}

impl BoundaryValues {
    fn blank(mode: &'static str) -> Self {
        Self {
            mode,
            chapter_id: None,
            scene_id: None,
            anchor_id: None,
            binding_no: None,
            world_min: None,
            event_id: None,
            event_edge: None,
        }
    }

    fn valid_for(mode: &'static str, refs: &SeededRefs) -> Self {
        let mut value = Self::blank(mode);
        match mode {
            "chapter" => value.chapter_id = Some(refs.chapter_id),
            "scene" => value.scene_id = Some(refs.scene_id),
            "anchor" => {
                value.anchor_id = Some(refs.anchor_id);
                value.binding_no = Some(refs.binding_no);
            }
            "world" => value.world_min = Some(12.5),
            "event" => {
                value.event_id = Some(refs.event_id);
                value.event_edge = Some("after");
            }
            "unknown" | "ongoing" => {}
            other => panic!("unexpected mode: {other}"),
        }
        value
    }
}

#[derive(Clone, Copy)]
enum TargetTable {
    FactStart,
    FactEnd,
    RelationStart,
    RelationEnd,
    KnowledgeFrom,
}

impl TargetTable {
    const ALL: [Self; 5] = [
        Self::FactStart,
        Self::FactEnd,
        Self::RelationStart,
        Self::RelationEnd,
        Self::KnowledgeFrom,
    ];

    fn table_name(self) -> &'static str {
        match self {
            Self::FactStart | Self::FactEnd => "moc_fact_states",
            Self::RelationStart | Self::RelationEnd => "moc_relation_states",
            Self::KnowledgeFrom => "moc_knowledge",
        }
    }

    fn prefix(self) -> &'static str {
        match self {
            Self::FactStart | Self::RelationStart => "start_",
            Self::FactEnd | Self::RelationEnd => "end_",
            Self::KnowledgeFrom => "from_",
        }
    }
}

fn uuid_bytes(value: Option<Uuid>) -> Option<[u8; 16]> {
    value.map(|id| *id.as_bytes())
}

fn insert_boundary(
    tx: &Transaction<'_>,
    target: TargetTable,
    refs: &SeededRefs,
    boundary: BoundaryValues,
    line_id: Option<Uuid>,
) -> Result<(), AppError> {
    let row_id = Uuid::new_v4();
    let line_bytes = uuid_bytes(line_id);
    match target {
        TargetTable::FactStart => {
            let end = BoundaryValues::blank("ongoing");
            if let Some(line) = line_bytes {
                tx.execute(
                    "INSERT INTO moc_fact_states
                        (fact_id, context_id, profile_id, profile_kind, attribute_code, value,
                         start_mode, start_chapter_id, start_scene_id, start_anchor_id, start_binding_no,
                         start_world_min, start_event_id, start_event_edge,
                         end_mode, end_chapter_id, end_scene_id, end_anchor_id, end_binding_no,
                         end_world_min, end_event_id, end_event_edge,
                         basis_code, evidence_id, created_utc_ms, line_id)
                     VALUES (?1, ?2, ?3, 'wiki_profile', 'status', '\"ok\"',
                             ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11,
                             ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19,
                             'author', ?20, 10, ?21)",
                    params![
                        row_id.as_bytes(),
                        refs.context_id.as_bytes(),
                        refs.profile_id.as_bytes(),
                        boundary.mode,
                        uuid_bytes(boundary.chapter_id),
                        uuid_bytes(boundary.scene_id),
                        uuid_bytes(boundary.anchor_id),
                        boundary.binding_no,
                        boundary.world_min,
                        uuid_bytes(boundary.event_id),
                        boundary.event_edge,
                        end.mode,
                        uuid_bytes(end.chapter_id),
                        uuid_bytes(end.scene_id),
                        uuid_bytes(end.anchor_id),
                        end.binding_no,
                        end.world_min,
                        uuid_bytes(end.event_id),
                        end.event_edge,
                        refs.evidence_id.as_bytes(),
                        line,
                    ],
                )?;
            } else {
                tx.execute(
                    "INSERT INTO moc_fact_states
                        (fact_id, context_id, profile_id, profile_kind, attribute_code, value,
                         start_mode, start_chapter_id, start_scene_id, start_anchor_id, start_binding_no,
                         start_world_min, start_event_id, start_event_edge,
                         end_mode, end_chapter_id, end_scene_id, end_anchor_id, end_binding_no,
                         end_world_min, end_event_id, end_event_edge,
                         basis_code, evidence_id, created_utc_ms)
                     VALUES (?1, ?2, ?3, 'wiki_profile', 'status', '\"ok\"',
                             ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11,
                             ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19,
                             'author', ?20, 10)",
                    params![
                        row_id.as_bytes(),
                        refs.context_id.as_bytes(),
                        refs.profile_id.as_bytes(),
                        boundary.mode,
                        uuid_bytes(boundary.chapter_id),
                        uuid_bytes(boundary.scene_id),
                        uuid_bytes(boundary.anchor_id),
                        boundary.binding_no,
                        boundary.world_min,
                        uuid_bytes(boundary.event_id),
                        boundary.event_edge,
                        end.mode,
                        uuid_bytes(end.chapter_id),
                        uuid_bytes(end.scene_id),
                        uuid_bytes(end.anchor_id),
                        end.binding_no,
                        end.world_min,
                        uuid_bytes(end.event_id),
                        end.event_edge,
                        refs.evidence_id.as_bytes(),
                    ],
                )?;
            }
        }
        TargetTable::FactEnd => {
            let start = BoundaryValues::blank("unknown");
            if let Some(line) = line_bytes {
                tx.execute(
                    "INSERT INTO moc_fact_states
                        (fact_id, context_id, profile_id, profile_kind, attribute_code, value,
                         start_mode, start_chapter_id, start_scene_id, start_anchor_id, start_binding_no,
                         start_world_min, start_event_id, start_event_edge,
                         end_mode, end_chapter_id, end_scene_id, end_anchor_id, end_binding_no,
                         end_world_min, end_event_id, end_event_edge,
                         basis_code, evidence_id, created_utc_ms, line_id)
                     VALUES (?1, ?2, ?3, 'wiki_profile', 'status', '\"ok\"',
                             ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11,
                             ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19,
                             'author', ?20, 10, ?21)",
                    params![
                        row_id.as_bytes(),
                        refs.context_id.as_bytes(),
                        refs.profile_id.as_bytes(),
                        start.mode,
                        uuid_bytes(start.chapter_id),
                        uuid_bytes(start.scene_id),
                        uuid_bytes(start.anchor_id),
                        start.binding_no,
                        start.world_min,
                        uuid_bytes(start.event_id),
                        start.event_edge,
                        boundary.mode,
                        uuid_bytes(boundary.chapter_id),
                        uuid_bytes(boundary.scene_id),
                        uuid_bytes(boundary.anchor_id),
                        boundary.binding_no,
                        boundary.world_min,
                        uuid_bytes(boundary.event_id),
                        boundary.event_edge,
                        refs.evidence_id.as_bytes(),
                        line,
                    ],
                )?;
            } else {
                tx.execute(
                    "INSERT INTO moc_fact_states
                        (fact_id, context_id, profile_id, profile_kind, attribute_code, value,
                         start_mode, start_chapter_id, start_scene_id, start_anchor_id, start_binding_no,
                         start_world_min, start_event_id, start_event_edge,
                         end_mode, end_chapter_id, end_scene_id, end_anchor_id, end_binding_no,
                         end_world_min, end_event_id, end_event_edge,
                         basis_code, evidence_id, created_utc_ms)
                     VALUES (?1, ?2, ?3, 'wiki_profile', 'status', '\"ok\"',
                             ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11,
                             ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19,
                             'author', ?20, 10)",
                    params![
                        row_id.as_bytes(),
                        refs.context_id.as_bytes(),
                        refs.profile_id.as_bytes(),
                        start.mode,
                        uuid_bytes(start.chapter_id),
                        uuid_bytes(start.scene_id),
                        uuid_bytes(start.anchor_id),
                        start.binding_no,
                        start.world_min,
                        uuid_bytes(start.event_id),
                        start.event_edge,
                        boundary.mode,
                        uuid_bytes(boundary.chapter_id),
                        uuid_bytes(boundary.scene_id),
                        uuid_bytes(boundary.anchor_id),
                        boundary.binding_no,
                        boundary.world_min,
                        uuid_bytes(boundary.event_id),
                        boundary.event_edge,
                        refs.evidence_id.as_bytes(),
                    ],
                )?;
            }
        }
        TargetTable::RelationStart => {
            let end = BoundaryValues::blank("ongoing");
            if let Some(line) = line_bytes {
                tx.execute(
                    "INSERT INTO moc_relation_states
                        (state_id, context_id, relation_id, relation_kind, value,
                         start_mode, start_chapter_id, start_scene_id, start_anchor_id, start_binding_no,
                         start_world_min, start_event_id, start_event_edge,
                         end_mode, end_chapter_id, end_scene_id, end_anchor_id, end_binding_no,
                         end_world_min, end_event_id, end_event_edge,
                         evidence_id, line_id)
                     VALUES (?1, ?2, ?3, 'rel_relation', '{\"attitude\":\"warm\"}',
                             ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11,
                             ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19,
                             ?20, ?21)",
                    params![
                        row_id.as_bytes(),
                        refs.context_id.as_bytes(),
                        refs.relation_id.as_bytes(),
                        boundary.mode,
                        uuid_bytes(boundary.chapter_id),
                        uuid_bytes(boundary.scene_id),
                        uuid_bytes(boundary.anchor_id),
                        boundary.binding_no,
                        boundary.world_min,
                        uuid_bytes(boundary.event_id),
                        boundary.event_edge,
                        end.mode,
                        uuid_bytes(end.chapter_id),
                        uuid_bytes(end.scene_id),
                        uuid_bytes(end.anchor_id),
                        end.binding_no,
                        end.world_min,
                        uuid_bytes(end.event_id),
                        end.event_edge,
                        refs.evidence_id.as_bytes(),
                        line,
                    ],
                )?;
            } else {
                tx.execute(
                    "INSERT INTO moc_relation_states
                        (state_id, context_id, relation_id, relation_kind, value,
                         start_mode, start_chapter_id, start_scene_id, start_anchor_id, start_binding_no,
                         start_world_min, start_event_id, start_event_edge,
                         end_mode, end_chapter_id, end_scene_id, end_anchor_id, end_binding_no,
                         end_world_min, end_event_id, end_event_edge,
                         evidence_id)
                     VALUES (?1, ?2, ?3, 'rel_relation', '{\"attitude\":\"warm\"}',
                             ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11,
                             ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19,
                             ?20)",
                    params![
                        row_id.as_bytes(),
                        refs.context_id.as_bytes(),
                        refs.relation_id.as_bytes(),
                        boundary.mode,
                        uuid_bytes(boundary.chapter_id),
                        uuid_bytes(boundary.scene_id),
                        uuid_bytes(boundary.anchor_id),
                        boundary.binding_no,
                        boundary.world_min,
                        uuid_bytes(boundary.event_id),
                        boundary.event_edge,
                        end.mode,
                        uuid_bytes(end.chapter_id),
                        uuid_bytes(end.scene_id),
                        uuid_bytes(end.anchor_id),
                        end.binding_no,
                        end.world_min,
                        uuid_bytes(end.event_id),
                        end.event_edge,
                        refs.evidence_id.as_bytes(),
                    ],
                )?;
            }
        }
        TargetTable::RelationEnd => {
            let start = BoundaryValues::blank("unknown");
            if let Some(line) = line_bytes {
                tx.execute(
                    "INSERT INTO moc_relation_states
                        (state_id, context_id, relation_id, relation_kind, value,
                         start_mode, start_chapter_id, start_scene_id, start_anchor_id, start_binding_no,
                         start_world_min, start_event_id, start_event_edge,
                         end_mode, end_chapter_id, end_scene_id, end_anchor_id, end_binding_no,
                         end_world_min, end_event_id, end_event_edge,
                         evidence_id, line_id)
                     VALUES (?1, ?2, ?3, 'rel_relation', '{\"attitude\":\"warm\"}',
                             ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11,
                             ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19,
                             ?20, ?21)",
                    params![
                        row_id.as_bytes(),
                        refs.context_id.as_bytes(),
                        refs.relation_id.as_bytes(),
                        start.mode,
                        uuid_bytes(start.chapter_id),
                        uuid_bytes(start.scene_id),
                        uuid_bytes(start.anchor_id),
                        start.binding_no,
                        start.world_min,
                        uuid_bytes(start.event_id),
                        start.event_edge,
                        boundary.mode,
                        uuid_bytes(boundary.chapter_id),
                        uuid_bytes(boundary.scene_id),
                        uuid_bytes(boundary.anchor_id),
                        boundary.binding_no,
                        boundary.world_min,
                        uuid_bytes(boundary.event_id),
                        boundary.event_edge,
                        refs.evidence_id.as_bytes(),
                        line,
                    ],
                )?;
            } else {
                tx.execute(
                    "INSERT INTO moc_relation_states
                        (state_id, context_id, relation_id, relation_kind, value,
                         start_mode, start_chapter_id, start_scene_id, start_anchor_id, start_binding_no,
                         start_world_min, start_event_id, start_event_edge,
                         end_mode, end_chapter_id, end_scene_id, end_anchor_id, end_binding_no,
                         end_world_min, end_event_id, end_event_edge,
                         evidence_id)
                     VALUES (?1, ?2, ?3, 'rel_relation', '{\"attitude\":\"warm\"}',
                             ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11,
                             ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19,
                             ?20)",
                    params![
                        row_id.as_bytes(),
                        refs.context_id.as_bytes(),
                        refs.relation_id.as_bytes(),
                        start.mode,
                        uuid_bytes(start.chapter_id),
                        uuid_bytes(start.scene_id),
                        uuid_bytes(start.anchor_id),
                        start.binding_no,
                        start.world_min,
                        uuid_bytes(start.event_id),
                        start.event_edge,
                        boundary.mode,
                        uuid_bytes(boundary.chapter_id),
                        uuid_bytes(boundary.scene_id),
                        uuid_bytes(boundary.anchor_id),
                        boundary.binding_no,
                        boundary.world_min,
                        uuid_bytes(boundary.event_id),
                        boundary.event_edge,
                        refs.evidence_id.as_bytes(),
                    ],
                )?;
            }
        }
        TargetTable::KnowledgeFrom => {
            if let Some(line) = line_bytes {
                tx.execute(
                    "INSERT INTO moc_knowledge
                        (knowledge_id, context_id, claim_id, knower_id, knower_kind, belief_code,
                         from_mode, from_chapter_id, from_scene_id, from_anchor_id, from_binding_no,
                         from_world_min, from_event_id, from_event_edge, evidence_id, line_id)
                     VALUES (?1, ?2, ?3, ?4, 'wiki_profile', 'knows',
                             ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
                    params![
                        row_id.as_bytes(),
                        refs.context_id.as_bytes(),
                        refs.claim_id.as_bytes(),
                        refs.profile_id.as_bytes(),
                        boundary.mode,
                        uuid_bytes(boundary.chapter_id),
                        uuid_bytes(boundary.scene_id),
                        uuid_bytes(boundary.anchor_id),
                        boundary.binding_no,
                        boundary.world_min,
                        uuid_bytes(boundary.event_id),
                        boundary.event_edge,
                        refs.evidence_id.as_bytes(),
                        line,
                    ],
                )?;
            } else {
                tx.execute(
                    "INSERT INTO moc_knowledge
                        (knowledge_id, context_id, claim_id, knower_id, knower_kind, belief_code,
                         from_mode, from_chapter_id, from_scene_id, from_anchor_id, from_binding_no,
                         from_world_min, from_event_id, from_event_edge, evidence_id)
                     VALUES (?1, ?2, ?3, ?4, 'wiki_profile', 'knows',
                             ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
                    params![
                        row_id.as_bytes(),
                        refs.context_id.as_bytes(),
                        refs.claim_id.as_bytes(),
                        refs.profile_id.as_bytes(),
                        boundary.mode,
                        uuid_bytes(boundary.chapter_id),
                        uuid_bytes(boundary.scene_id),
                        uuid_bytes(boundary.anchor_id),
                        boundary.binding_no,
                        boundary.world_min,
                        uuid_bytes(boundary.event_id),
                        boundary.event_edge,
                        refs.evidence_id.as_bytes(),
                    ],
                )?;
            }
        }
    }
    Ok(())
}

fn assert_mode_check_rejected(
    vault: &Vault,
    target: TargetTable,
    refs: &SeededRefs,
    boundary: BoundaryValues,
    expected_fragment: &str,
    label: &str,
) {
    let table = target.table_name();
    let count_sql = format!("SELECT count(*) FROM {table}");
    let before = vault
        .read(DbFile::Workspace, |conn| Ok(scalar_i64(conn, &count_sql)))
        .unwrap();

    let error = vault
        .write(DbFile::Workspace, |tx| {
            insert_boundary(tx, target, refs, boundary, None)
        })
        .err()
        .unwrap_or_else(|| panic!("{table} ({label}): expected CHECK failure"));

    let detail = error.detail.unwrap_or_default();
    assert!(
        detail.contains("CHECK constraint failed"),
        "{table} ({label}): expected CHECK constraint failure, got: {detail}"
    );
    assert!(
        !detail.contains("FOREIGN KEY constraint failed"),
        "{table} ({label}): hit foreign key error instead of CHECK: {detail}"
    );
    assert!(
        detail.contains(expected_fragment),
        "{table} ({label}): expected CHECK fragment `{expected_fragment}`, got: {detail}"
    );

    let after = vault
        .read(DbFile::Workspace, |conn| Ok(scalar_i64(conn, &count_sql)))
        .unwrap();
    assert_eq!(after, before, "{table} ({label}): row count changed");
}

fn applied_sequence(conn: &Connection) -> i64 {
    scalar_i64(
        conn,
        "SELECT max(seq) FROM schema_migrations WHERE owner = 'm07_moc'",
    )
}

fn seed_valid_legacy_rows(tx: &Transaction<'_>, refs: &SeededRefs) -> Result<(), AppError> {
    tx.execute(
        "INSERT INTO moc_fact_states
            (fact_id, context_id, profile_id, profile_kind, attribute_code, value,
             start_mode, start_anchor_id, start_binding_no,
             end_mode, end_event_id, end_event_edge,
             basis_code, evidence_id, created_utc_ms)
         VALUES (?1, ?2, ?3, 'wiki_profile', 'location', '\"Harbor\"',
                 'anchor', ?4, ?5, 'event', ?6, 'after', 'anchor', ?7, 10)",
        params![
            Uuid::new_v4().as_bytes(),
            refs.context_id.as_bytes(),
            refs.profile_id.as_bytes(),
            refs.anchor_id.as_bytes(),
            refs.binding_no,
            refs.event_id.as_bytes(),
            refs.evidence_id.as_bytes(),
        ],
    )?;
    tx.execute(
        "INSERT INTO moc_relation_states
            (state_id, context_id, relation_id, relation_kind, value,
             start_mode, start_chapter_id, end_mode, evidence_id)
         VALUES (?1, ?2, ?3, 'rel_relation', '{\"trust\":2}',
                 'chapter', ?4, 'ongoing', ?5)",
        params![
            Uuid::new_v4().as_bytes(),
            refs.context_id.as_bytes(),
            refs.relation_id.as_bytes(),
            refs.chapter_id.as_bytes(),
            refs.evidence_id.as_bytes(),
        ],
    )?;
    tx.execute(
        "INSERT INTO moc_knowledge
            (knowledge_id, context_id, claim_id, knower_id, knower_kind, belief_code,
             from_mode, from_world_min, evidence_id)
         VALUES (?1, ?2, ?3, ?4, 'wiki_profile', 'suspects', 'world', 42.5, ?5)",
        params![
            Uuid::new_v4().as_bytes(),
            refs.context_id.as_bytes(),
            refs.claim_id.as_bytes(),
            refs.profile_id.as_bytes(),
            refs.evidence_id.as_bytes(),
        ],
    )?;
    Ok(())
}

// Nghiệm thu P-M43 ca 1 (và đối chiếu chỉ mục ca 9): nâng kho 0001 có hàng hợp lệ ở cả ba bảng.
#[test]
fn p_m43_01_preserves_valid_rows_and_matches_fresh_schema() {
    let legacy = TestWorkspace::new();
    let old_vault = legacy.open_m7_0001();
    let refs = run_write(&old_vault, seed_refs);
    run_write(&old_vault, |tx| seed_valid_legacy_rows(tx, &refs));
    drop(old_vault);

    let before = {
        let conn = legacy.snapshot();
        assert_eq!(applied_sequence(&conn), 1);
        assert!(rows(&conn, "PRAGMA foreign_key_check").is_empty());
        (
            rows(&conn, OLD_FACT_ROWS),
            rows(&conn, OLD_RELATION_ROWS),
            rows(&conn, OLD_KNOWLEDGE_ROWS),
        )
    };
    assert_eq!(before.0.len(), 1);
    assert_eq!(before.1.len(), 1);
    assert_eq!(before.2.len(), 1);

    let upgraded_vault = legacy.open_m7_through(2);
    upgraded_vault
        .read(DbFile::Workspace, |conn| {
            assert_eq!(applied_sequence(conn), 2);
            assert_eq!(
                conn.pragma_query_value(None, "foreign_keys", |row| row.get::<_, i64>(0))?,
                1
            );
            assert!(rows(conn, "PRAGMA foreign_key_check").is_empty());
            Ok(())
        })
        .unwrap();
    drop(upgraded_vault);

    let upgraded = legacy.snapshot();
    assert_eq!(
        (
            rows(&upgraded, OLD_FACT_ROWS),
            rows(&upgraded, OLD_RELATION_ROWS),
            rows(&upgraded, OLD_KNOWLEDGE_ROWS),
        ),
        before
    );
    assert_eq!(
        rows(&upgraded, "SELECT line_id FROM moc_fact_states"),
        [[Value::Null]]
    );
    assert_eq!(
        rows(
            &upgraded,
            "SELECT start_anchor_id, start_binding_no, end_anchor_id, end_binding_no, line_id
             FROM moc_relation_states"
        ),
        [[
            Value::Null,
            Value::Null,
            Value::Null,
            Value::Null,
            Value::Null
        ]]
    );
    assert_eq!(
        rows(
            &upgraded,
            "SELECT from_event_id, from_event_edge, line_id FROM moc_knowledge"
        ),
        [[Value::Null, Value::Null, Value::Null]]
    );

    let temp_tables = rows(
        &upgraded,
        "SELECT name FROM sqlite_schema WHERE type = 'table' AND name LIKE 'moc_%_new'",
    );
    assert!(temp_tables.is_empty(), "{temp_tables:?}");

    let index_names: Vec<String> = rows(&upgraded, M7_INDEXES)
        .into_iter()
        .map(|row| match &row[0] {
            Value::Text(name) => name.clone(),
            other => panic!("unexpected index name: {other:?}"),
        })
        .collect();
    for expected in [
        "ix_moc_fact_states_context",
        "ix_moc_fact_states_context_line",
        "ix_moc_relation_states_context",
        "ix_moc_relation_states_context_line",
        "ix_moc_relation_states_start_anchor_start_binding_no",
        "ix_moc_relation_states_end_anchor_end_binding_no",
        "ix_moc_knowledge_context_claim",
        "ix_moc_knowledge_context_line",
        "ix_moc_knowledge_from_event",
    ] {
        assert!(
            index_names.iter().any(|name| name == expected),
            "missing index {expected} in {index_names:?}"
        );
    }

    let fresh = TestWorkspace::new();
    let fresh_vault = fresh.open_m7_through(2);
    drop(fresh_vault);
    assert_eq!(rows(&upgraded, SCHEMA), rows(&fresh.snapshot(), SCHEMA));
}

// Nghiệm thu P-M43 ca 2: moc_relation_states nhận biên neo ở cả start_ và end_.
#[test]
fn p_m43_02_relation_state_accepts_anchor_boundaries() {
    let ws = TestWorkspace::new();
    let vault = ws.open();
    let refs = run_write(&vault, seed_refs);

    let anchor_boundary = BoundaryValues::valid_for("anchor", &refs);
    run_write(&vault, |tx| {
        insert_boundary(tx, TargetTable::RelationStart, &refs, anchor_boundary, None)?;
        insert_boundary(tx, TargetTable::RelationEnd, &refs, anchor_boundary, None)
    });

    vault
        .read(DbFile::Workspace, |conn| {
            let start_rows = rows(
                conn,
                "SELECT start_mode, start_anchor_id, start_binding_no
                 FROM moc_relation_states WHERE start_mode = 'anchor'",
            );
            assert_eq!(
                start_rows,
                [[
                    Value::Text("anchor".into()),
                    Value::Blob(refs.anchor_id.as_bytes().to_vec()),
                    Value::Integer(refs.binding_no),
                ]]
            );
            let end_rows = rows(
                conn,
                "SELECT end_mode, end_anchor_id, end_binding_no
                 FROM moc_relation_states WHERE end_mode = 'anchor'",
            );
            assert_eq!(
                end_rows,
                [[
                    Value::Text("anchor".into()),
                    Value::Blob(refs.anchor_id.as_bytes().to_vec()),
                    Value::Integer(refs.binding_no),
                ]]
            );
            Ok(())
        })
        .unwrap();
}

// Nghiệm thu P-M43 ca 3: chế độ anchor đòi đủ cả cặp (anchor_id, binding_no) trên mọi tiền tố.
#[test]
fn p_m43_03_anchor_mode_requires_both_anchor_columns() {
    let ws = TestWorkspace::new();
    let vault = ws.open();
    let refs = run_write(&vault, seed_refs);

    for target in TargetTable::ALL {
        let prefix = target.prefix();
        let anchor_col = format!("{prefix}anchor_id");
        let binding_col = format!("{prefix}binding_no");
        let mode_col = format!("{prefix}mode");

        assert_mode_check_rejected(
            &vault,
            target,
            &refs,
            BoundaryValues::blank("anchor"),
            &format!("({mode_col} = 'anchor') = ({anchor_col} IS NOT NULL)"),
            "missing both anchor columns",
        );

        let mut only_anchor = BoundaryValues::blank("anchor");
        only_anchor.anchor_id = Some(refs.anchor_id);
        assert_mode_check_rejected(
            &vault,
            target,
            &refs,
            only_anchor,
            &format!("({mode_col} = 'anchor') = ({binding_col} IS NOT NULL)"),
            "anchor_id without binding_no",
        );

        let mut only_binding = BoundaryValues::blank("anchor");
        only_binding.binding_no = Some(refs.binding_no);
        assert_mode_check_rejected(
            &vault,
            target,
            &refs,
            only_binding,
            &format!("({mode_col} = 'anchor') = ({anchor_col} IS NOT NULL)"),
            "binding_no without anchor_id",
        );
    }
}

// Nghiệm thu P-M43 ca 4: mỗi chế độ chỉ nhận đúng cột của mình; unknown/ongoing chỉ nhận NULL.
#[test]
fn p_m43_04_modes_reject_stray_or_missing_columns() {
    let ws = TestWorkspace::new();
    let vault = ws.open();
    let refs = run_write(&vault, seed_refs);

    for target in TargetTable::ALL {
        let prefix = target.prefix();
        let mode_col = format!("{prefix}mode");

        let mut chapter_with_scene = BoundaryValues::valid_for("chapter", &refs);
        chapter_with_scene.scene_id = Some(refs.scene_id);
        assert_mode_check_rejected(
            &vault,
            target,
            &refs,
            chapter_with_scene,
            &format!("({mode_col} = 'scene') = ({prefix}scene_id IS NOT NULL)"),
            "chapter with scene_id",
        );

        let mut chapter_with_world = BoundaryValues::valid_for("chapter", &refs);
        chapter_with_world.world_min = Some(1.0);
        assert_mode_check_rejected(
            &vault,
            target,
            &refs,
            chapter_with_world,
            &format!("({mode_col} = 'world') = ({prefix}world_min IS NOT NULL)"),
            "chapter with world_min",
        );

        assert_mode_check_rejected(
            &vault,
            target,
            &refs,
            BoundaryValues::blank("chapter"),
            &format!("({mode_col} = 'chapter') = ({prefix}chapter_id IS NOT NULL)"),
            "chapter missing chapter_id",
        );

        assert_mode_check_rejected(
            &vault,
            target,
            &refs,
            BoundaryValues::blank("scene"),
            &format!("({mode_col} = 'scene') = ({prefix}scene_id IS NOT NULL)"),
            "scene missing scene_id",
        );

        let mut scene_with_chapter = BoundaryValues::valid_for("scene", &refs);
        scene_with_chapter.chapter_id = Some(refs.chapter_id);
        assert_mode_check_rejected(
            &vault,
            target,
            &refs,
            scene_with_chapter,
            &format!("({mode_col} = 'chapter') = ({prefix}chapter_id IS NOT NULL)"),
            "scene with chapter_id",
        );

        assert_mode_check_rejected(
            &vault,
            target,
            &refs,
            BoundaryValues::blank("world"),
            &format!("({mode_col} = 'world') = ({prefix}world_min IS NOT NULL)"),
            "world missing world_min",
        );

        let mut world_with_chapter = BoundaryValues::valid_for("world", &refs);
        world_with_chapter.chapter_id = Some(refs.chapter_id);
        assert_mode_check_rejected(
            &vault,
            target,
            &refs,
            world_with_chapter,
            &format!("({mode_col} = 'chapter') = ({prefix}chapter_id IS NOT NULL)"),
            "world with chapter_id",
        );

        let null_only_modes: &[&str] = match target {
            TargetTable::FactEnd | TargetTable::RelationEnd => &["unknown", "ongoing"],
            TargetTable::FactStart | TargetTable::RelationStart | TargetTable::KnowledgeFrom => {
                &["unknown"]
            }
        };
        for null_mode in null_only_modes {
            let mut with_chapter = BoundaryValues::blank(null_mode);
            with_chapter.chapter_id = Some(refs.chapter_id);
            assert_mode_check_rejected(
                &vault,
                target,
                &refs,
                with_chapter,
                &format!("({mode_col} = 'chapter') = ({prefix}chapter_id IS NOT NULL)"),
                &format!("{null_mode} with chapter_id"),
            );

            let mut with_scene = BoundaryValues::blank(null_mode);
            with_scene.scene_id = Some(refs.scene_id);
            assert_mode_check_rejected(
                &vault,
                target,
                &refs,
                with_scene,
                &format!("({mode_col} = 'scene') = ({prefix}scene_id IS NOT NULL)"),
                &format!("{null_mode} with scene_id"),
            );

            let mut with_anchor = BoundaryValues::blank(null_mode);
            with_anchor.anchor_id = Some(refs.anchor_id);
            with_anchor.binding_no = Some(refs.binding_no);
            assert_mode_check_rejected(
                &vault,
                target,
                &refs,
                with_anchor,
                &format!("({mode_col} = 'anchor') = ({prefix}anchor_id IS NOT NULL)"),
                &format!("{null_mode} with anchor pair"),
            );

            let mut with_world = BoundaryValues::blank(null_mode);
            with_world.world_min = Some(5.0);
            assert_mode_check_rejected(
                &vault,
                target,
                &refs,
                with_world,
                &format!("({mode_col} = 'world') = ({prefix}world_min IS NOT NULL)"),
                &format!("{null_mode} with world_min"),
            );

            let mut with_event = BoundaryValues::blank(null_mode);
            with_event.event_id = Some(refs.event_id);
            with_event.event_edge = Some("before");
            assert_mode_check_rejected(
                &vault,
                target,
                &refs,
                with_event,
                &format!("({mode_col} = 'event') = ({prefix}event_id IS NOT NULL)"),
                &format!("{null_mode} with event pair"),
            );
        }
    }
}

// Nghiệm thu P-M43 ca 5: chế độ event đòi đủ cả cặp (event_id, event_edge) trên mọi tiền tố.
#[test]
fn p_m43_05_event_mode_requires_both_event_columns() {
    let ws = TestWorkspace::new();
    let vault = ws.open();
    let refs = run_write(&vault, seed_refs);

    for target in TargetTable::ALL {
        let prefix = target.prefix();
        let event_col = format!("{prefix}event_id");
        let edge_col = format!("{prefix}event_edge");
        let mode_col = format!("{prefix}mode");

        assert_mode_check_rejected(
            &vault,
            target,
            &refs,
            BoundaryValues::blank("event"),
            &format!("({mode_col} = 'event') = ({event_col} IS NOT NULL)"),
            "missing both event columns",
        );

        let mut only_event = BoundaryValues::blank("event");
        only_event.event_id = Some(refs.event_id);
        assert_mode_check_rejected(
            &vault,
            target,
            &refs,
            only_event,
            &format!("({mode_col} = 'event') = ({edge_col} IS NOT NULL)"),
            "event_id without event_edge",
        );

        let mut only_edge = BoundaryValues::blank("event");
        only_edge.event_edge = Some("after");
        assert_mode_check_rejected(
            &vault,
            target,
            &refs,
            only_edge,
            &format!("({mode_col} = 'event') = ({event_col} IS NOT NULL)"),
            "event_edge without event_id",
        );
    }
}

// Nghiệm thu P-M43 ca 6: moc_knowledge nhận biên sự kiện với cả ba cạnh before/after/during.
#[test]
fn p_m43_06_knowledge_accepts_event_boundaries() {
    let ws = TestWorkspace::new();
    let vault = ws.open();
    let refs = run_write(&vault, seed_refs);

    run_write(&vault, |tx| {
        for edge in ["before", "after", "during"] {
            let mut boundary = BoundaryValues::blank("event");
            boundary.event_id = Some(refs.event_id);
            boundary.event_edge = Some(edge);
            insert_boundary(tx, TargetTable::KnowledgeFrom, &refs, boundary, None)?;
        }
        Ok(())
    });

    vault
        .read(DbFile::Workspace, |conn| {
            let stored = rows(
                conn,
                "SELECT from_mode, from_event_id, from_event_edge
                 FROM moc_knowledge ORDER BY from_event_edge",
            );
            let event_blob = Value::Blob(refs.event_id.as_bytes().to_vec());
            assert_eq!(
                stored,
                [
                    [
                        Value::Text("event".into()),
                        event_blob.clone(),
                        Value::Text("after".into()),
                    ],
                    [
                        Value::Text("event".into()),
                        event_blob.clone(),
                        Value::Text("before".into()),
                    ],
                    [
                        Value::Text("event".into()),
                        event_blob,
                        Value::Text("during".into()),
                    ],
                ]
            );
            Ok(())
        })
        .unwrap();
}

// Nghiệm thu P-M43 ca 7: line_id trống và có giá trị 16 byte đều nhận ở cả ba bảng.
#[test]
fn p_m43_07_line_id_accepts_null_and_blob_on_all_three_tables() {
    let ws = TestWorkspace::new();
    let vault = ws.open();
    let refs = run_write(&vault, seed_refs);

    run_write(&vault, |tx| {
        for target in [
            TargetTable::FactStart,
            TargetTable::RelationStart,
            TargetTable::KnowledgeFrom,
        ] {
            let boundary = BoundaryValues::blank("unknown");
            insert_boundary(tx, target, &refs, boundary, None)?;
            insert_boundary(tx, target, &refs, boundary, Some(refs.line_id))?;
        }
        Ok(())
    });

    let line_blob = Value::Blob(refs.line_id.as_bytes().to_vec());
    vault
        .read(DbFile::Workspace, |conn| {
            for table in ["moc_fact_states", "moc_relation_states", "moc_knowledge"] {
                let stored = rows(
                    conn,
                    &format!("SELECT line_id FROM {table} ORDER BY line_id IS NOT NULL"),
                );
                assert_eq!(
                    stored,
                    [[Value::Null], [line_blob.clone()]],
                    "unexpected line_id rows in {table}"
                );
            }
            Ok(())
        })
        .unwrap();
}

// Nghiệm thu P-M43 ca 8: hàng sai ở bảng dựng sau cùng (moc_knowledge) làm hoàn nguyên cả migration.
#[test]
fn p_m43_08_invalid_legacy_row_rolls_back_entire_migration() {
    let legacy = TestWorkspace::new();
    let old_vault = legacy.open_m7_0001();
    let refs = run_write(&old_vault, seed_refs);
    run_write(&old_vault, |tx| {
        // Hai bảng dựng trước chứa hàng hợp lệ; lỗi nằm ở bảng dựng thứ ba để kiểm rollback toàn giao dịch.
        tx.execute(
            "INSERT INTO moc_fact_states
                (fact_id, context_id, profile_id, profile_kind, attribute_code, value,
                 start_mode, start_chapter_id, end_mode, basis_code, created_utc_ms)
             VALUES (?1, ?2, ?3, 'wiki_profile', 'location', '\"Harbor\"',
                     'chapter', ?4, 'ongoing', 'author', 10)",
            params![
                Uuid::new_v4().as_bytes(),
                refs.context_id.as_bytes(),
                refs.profile_id.as_bytes(),
                refs.chapter_id.as_bytes(),
            ],
        )?;
        tx.execute(
            "INSERT INTO moc_relation_states
                (state_id, context_id, relation_id, relation_kind, value,
                 start_mode, start_chapter_id, end_mode)
             VALUES (?1, ?2, ?3, 'rel_relation', '{\"trust\":2}',
                     'chapter', ?4, 'ongoing')",
            params![
                Uuid::new_v4().as_bytes(),
                refs.context_id.as_bytes(),
                refs.relation_id.as_bytes(),
                refs.chapter_id.as_bytes(),
            ],
        )?;
        tx.execute(
            "INSERT INTO moc_knowledge
                (knowledge_id, context_id, claim_id, knower_id, knower_kind, belief_code,
                 from_mode)
             VALUES (?1, ?2, ?3, ?4, 'wiki_profile', 'knows', 'anchor')",
            params![
                Uuid::new_v4().as_bytes(),
                refs.context_id.as_bytes(),
                refs.claim_id.as_bytes(),
                refs.profile_id.as_bytes(),
            ],
        )?;
        Ok(())
    });
    drop(old_vault);

    let before = {
        let conn = legacy.snapshot();
        assert_eq!(applied_sequence(&conn), 1);
        (
            rows(&conn, SCHEMA),
            rows(&conn, LEDGER),
            rows(&conn, M7_INDEXES),
            rows(&conn, OLD_FACT_ROWS),
            rows(&conn, OLD_RELATION_ROWS),
            rows(&conn, OLD_KNOWLEDGE_ROWS),
        )
    };

    let error = Vault::open(legacy.path())
        .err()
        .expect("expected m07_moc/0002 migration to fail on invalid legacy row");
    let detail = error.detail.unwrap_or_default();
    assert!(detail.contains("0002_bo_sung_bien_va_dong.sql"), "{detail}");
    assert!(detail.contains("CHECK constraint failed"), "{detail}");

    let after_conn = legacy.snapshot();
    assert_eq!(applied_sequence(&after_conn), 1);
    assert_eq!(
        (
            rows(&after_conn, SCHEMA),
            rows(&after_conn, LEDGER),
            rows(&after_conn, M7_INDEXES),
            rows(&after_conn, OLD_FACT_ROWS),
            rows(&after_conn, OLD_RELATION_ROWS),
            rows(&after_conn, OLD_KNOWLEDGE_ROWS),
        ),
        before
    );
    assert!(rows(&after_conn, "PRAGMA foreign_key_check").is_empty());
    let temp_tables = rows(
        &after_conn,
        "SELECT name FROM sqlite_schema WHERE type = 'table' AND name LIKE 'moc_%_new'",
    );
    assert!(temp_tables.is_empty(), "{temp_tables:?}");
    let receipt = rows(
        &after_conn,
        "SELECT seq FROM schema_migrations WHERE owner = 'm07_moc' ORDER BY seq",
    );
    assert_eq!(receipt, [[Value::Integer(1)]]);
    drop(after_conn);

    // Kho vẫn mở lại được bằng bộ chạy giới hạn ở 0001.
    drop(legacy.open_m7_0001());
}

// Nghiệm thu P-M63: 10, P-G71: 15e. Kho 0002 có sẵn bản ghi: mọi cột cũ nguyên, mọi hàng đang dùng.
#[test]
fn removed_column_keeps_existing_rows_live() {
    let legacy = TestWorkspace::new();
    let old_vault = legacy.open_m7_through(2);
    let refs = run_write(&old_vault, seed_refs);
    run_write(&old_vault, |tx| seed_valid_legacy_rows(tx, &refs));
    drop(old_vault);
    let tables = ["moc_fact_states", "moc_relation_states", "moc_knowledge"]
        .map(|table| format!("SELECT * FROM {table} ORDER BY 1"));
    let read = |conn: &Connection| tables.each_ref().map(|sql| rows(conn, sql));
    let mut expected = read(&legacy.snapshot());
    assert!(expected.iter().all(|table| table.len() == 1));
    expected[0][0].extend([Value::Null, Value::Null]);

    drop(legacy.open());
    let upgraded = legacy.snapshot();
    assert_eq!(applied_sequence(&upgraded), 4);
    assert_eq!(read(&upgraded), expected);
    assert!(rows(&upgraded, "PRAGMA foreign_key_check").is_empty());

    let fresh = TestWorkspace::new();
    drop(fresh.open());
    assert_eq!(rows(&upgraded, SCHEMA), rows(&fresh.snapshot(), SCHEMA));
}
