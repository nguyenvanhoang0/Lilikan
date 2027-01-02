use std::num::NonZeroUsize;

use rusqlite::{Connection, params};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{
    HANH, OTHER_PROFILE as X, PLACE as Y, STORY, TestDirectory, clear_types, sample_vault,
};
use crate::{
    common::{
        breakpoint::{is_breakpoint, with_breakpoints},
        id::{OpId, StoryId},
    },
    foundation::{
        n1_vault::{
            archive::{ArchiveOperation, archive},
            storage::{DbFile, Vault},
        },
        n6_framework::configuration::{
            CfgModuleSetReq, ModuleChange, ModuleLevel, ScopeTarget, cfg_module_set,
        },
    },
    modules::m02_wiki::{
        catalog::initialize_scope,
        definition::{NewDefinition, ValueKind, create_definition},
        lifecycle::{
            AFTER_MOVING_REFS, AFTER_PURGE_REVIEWS, clean_purged_profiles, count_ref_uses,
            merge_profiles, purge_profile, resolve_profile, undo_merge,
        },
        section::add_catalog_section,
        value::{AFTER_VALUE_WRITE, AttributeValue, SetAttribute, get_attribute, set_attribute},
    },
};

const A: Uuid = Uuid::from_u128(0xb1);
const B: Uuid = Uuid::from_u128(0xb2);
const C: Uuid = Uuid::from_u128(0xb3);
const OWN: Uuid = Uuid::from_u128(0xb4);
const SECOND_OWNER: Uuid = Uuid::from_u128(0xb5);

fn reference_fixture() -> (TestDirectory, Vault) {
    let (directory, vault) = sample_vault();
    clear_types(&directory, Y);
    let conn = directory.workspace();
    conn.execute(
        "INSERT INTO objects (object_id, kind, owner_part, owner_scope_id, created_utc_ms, updated_utc_ms)
         VALUES (?1, 'wiki_profile', 'm02_wiki', ?2, 1, 1)",
        params![SECOND_OWNER.as_bytes(), STORY.as_bytes()],
    ).unwrap();
    conn.execute(
        "INSERT INTO wiki_profiles (profile_id, title, created_utc_ms, updated_utc_ms)
         VALUES (?1, 'Another profile', 1, 1)",
        [SECOND_OWNER.as_bytes()],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO wiki_sections (profile_id, section_code) VALUES (?1, 'overview')",
        [SECOND_OWNER.as_bytes()],
    )
    .unwrap();
    create_definition(
        &vault,
        STORY,
        &NewDefinition {
            code: "enemy",
            name: "Kẻ thù",
            kind: ValueKind::Ref,
            unit: None,
            time_varying: false,
            sort: 0,
        },
        &[],
        4,
    )
    .unwrap();
    set_ref(&vault, A, HANH, 0, &[X]);
    set_ref(&vault, B, SECOND_OWNER, 0, &[X]);
    set_ref(&vault, C, HANH, 1, &[Y]);
    (directory, vault)
}

fn set_ref(vault: &Vault, id: Uuid, owner: Uuid, position: i64, targets: &[Uuid]) {
    write_ref(vault, id, owner, position, targets, 5).unwrap();
}

fn write_ref(
    vault: &Vault,
    id: Uuid,
    owner: Uuid,
    position: i64,
    targets: &[Uuid],
    now: i64,
) -> Result<(), crate::common::error::AppError> {
    set_attribute(
        vault,
        &SetAttribute {
            id,
            profile_id: owner,
            section_code: "overview",
            attribute_code: "enemy",
            position,
            value: &AttributeValue::Ref(targets.to_vec()),
        },
        now,
    )
}

fn targets(vault: &Vault) -> [Uuid; 3] {
    [A, B, C].map(|id| {
        let AttributeValue::Ref(targets) = get_attribute(vault, id).unwrap().value else {
            panic!("expected reference value");
        };
        let [target] = targets.as_slice() else {
            panic!("expected one target");
        };
        *target
    })
}

fn merge_count(conn: &Connection) -> (i64, i64, i64) {
    conn.query_row(
        "SELECT (SELECT count(*) FROM wiki_merges), (SELECT count(*) FROM wiki_redirects),
                (SELECT count(*) FROM core_events WHERE event_kind = 'wiki.profile_merged')",
        [],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    )
    .unwrap()
}

fn moved_log() -> Value {
    json!({"wiki_attribute_refs": [[A, 0], [B, 0]]})
}

fn seed_merged_snapshot(conn: &Connection, merge_id: Uuid) {
    conn.execute(
        "UPDATE wiki_attribute_refs SET target_id = ?2 WHERE target_id = ?1",
        params![X.as_bytes(), Y.as_bytes()],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO wiki_merges (merge_id, kept_profile_id, merged_profile_id, field_choices,
                                  moved_links, dropped, merged_utc_ms)
         VALUES (?1, ?2, ?3, '{}', ?4, '[]', 6)",
        params![
            merge_id.as_bytes(),
            Y.as_bytes(),
            X.as_bytes(),
            moved_log().to_string()
        ],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO wiki_redirects (from_profile_id, to_profile_id, merge_id) VALUES (?1, ?2, ?3)",
        params![X.as_bytes(), Y.as_bytes(), merge_id.as_bytes()],
    )
    .unwrap();
}

#[test]
fn merge_moves_exactly_the_logged_positions_and_emits_one_event() {
    // Nghiệm thu P-M12 ca 1: nhật ký thật ghi đúng hai vị trí đã chuyển.
    let (directory, vault) = reference_fixture();
    let op_id = OpId::new();
    let merge_id = merge_profiles(&vault, op_id, X, Y, 6).unwrap();
    assert_eq!(
        targets(&vault),
        [Y, Y, Y],
        "merge must move both references to Y"
    );
    let conn = directory.workspace();
    let log: String = conn
        .query_row(
            "SELECT moved_links FROM wiki_merges WHERE merge_id = ?1",
            [merge_id.as_bytes()],
            |row| row.get(0),
        )
        .unwrap();
    // Nghiệm thu P-M57: nhật ký mới có phần rỗng, giữ mẫu P-M12 cũ để thử đọc ngược.
    let mut expected = moved_log();
    expected["parts"] = json!({});
    expected["order"] = json!([]);
    expected["needs_review"] = json!([]);
    // P-K22: nguồn là nhân vật, đích chưa có loại.
    expected["profile"] = json!({"added_types": ["character"]});
    let mut log = serde_json::from_str::<Value>(&log).unwrap();
    // P-G32: nhật ký giữ thêm số đếm để gửi lại trả y như cũ.
    let totals = log.as_object_mut().unwrap().remove("totals").unwrap();
    assert_eq!(totals["counts"]["referring_fields"], 2);
    assert_eq!(log, expected);
    assert_eq!(merge_profiles(&vault, op_id, X, Y, 6).unwrap(), merge_id);
    assert_eq!(merge_count(&conn), (1, 1, 1));
    let (source, payload): ([u8; 16], String) = conn
        .query_row(
            "SELECT object_id, payload FROM core_events WHERE event_kind = 'wiki.profile_merged'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(Uuid::from_bytes(source), X);
    assert_eq!(
        serde_json::from_str::<Value>(&payload).unwrap(),
        json!({"op_id": op_id.0, "items": [X, Y]})
    );
}

fn assert_undone(conn: &Connection, vault: &Vault, merge_id: Uuid) {
    undo_merge(vault, merge_id, 7).unwrap();
    assert_eq!(
        targets(vault),
        [X, X, Y],
        "undo must restore only the moved positions"
    );
    let stamp: Option<i64> = conn
        .query_row(
            "SELECT undone_utc_ms FROM wiki_merges WHERE merge_id = ?1",
            [merge_id.as_bytes()],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(stamp, Some(7));
    assert_eq!(merge_count(conn).1, 0);
    assert_eq!(resolve_profile(vault, X).unwrap(), X);
}

#[test]
fn undo_uses_the_log_written_by_merge() {
    // Nghiệm thu P-M12 ca 2: chạy gộp thật trước khi hoàn tác.
    let (directory, vault) = reference_fixture();
    let merge_id = merge_profiles(&vault, OpId::new(), X, Y, 6).unwrap();
    assert_eq!(targets(&vault), [Y, Y, Y], "real merge must precede undo");
    assert_undone(&directory.workspace(), &vault, merge_id);
}

#[test]
fn undo_can_read_a_saved_merge_log() {
    // Nghiệm thu P-M12 ca 2: hoàn tác độc lập từ nhật ký đã lưu.
    let (directory, vault) = reference_fixture();
    let conn = directory.workspace();
    let merge_id = Uuid::new_v4();
    seed_merged_snapshot(&conn, merge_id);
    assert_undone(&conn, &vault, merge_id);
}

#[test]
fn review_b1_undo_preserves_a_recreated_reference_after_reopen() {
    // Nghiệm thu P-M12 ca 14: cùng ID, vị trí và đích có thể là liên kết tác giả vừa tạo lại.
    assert_undo_conflicts_after_replacement(7, 8);
}

#[test]
fn review_b1_undo_detects_replacement_at_the_same_timestamp() {
    // Nghiệm thu P-M12 ca 14: thời điểm trùng mốc gộp vẫn là hai lượt ghi khác nhau.
    assert_undo_conflicts_after_replacement(6, 6);
}

fn assert_undo_conflicts_after_replacement(clear_at: i64, replace_at: i64) {
    let (directory, vault) = reference_fixture();
    let merge_id = merge_profiles(&vault, OpId::new(), X, Y, 6).unwrap();
    write_ref(&vault, A, HANH, 0, &[], clear_at).unwrap();
    write_ref(&vault, A, HANH, 0, &[Y], replace_at).unwrap();
    drop(vault);
    let vault = directory.open();

    let result = undo_merge(&vault, merge_id, 9);
    assert_eq!(
        targets(&vault),
        [Y, Y, Y],
        "undo must preserve the replacement and all other refs"
    );
    assert_eq!(result.unwrap_err().code, "conflict.state");
    let conn = directory.workspace();
    assert_eq!(merge_count(&conn), (1, 1, 1));
    assert_eq!(resolve_profile(&vault, X).unwrap(), Y);
    let undone: Option<i64> = conn
        .query_row(
            "SELECT undone_utc_ms FROM wiki_merges WHERE merge_id = ?1",
            [merge_id.as_bytes()],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(undone, None);
}

#[test]
fn review_b1_unrelated_or_interrupted_replacement_leaves_undo_available() {
    // Nghiệm thu P-M12 ca 14: sửa C và lần ghi A bị ngắt không làm mất khả năng hoàn tác.
    let (directory, vault) = reference_fixture();
    let merge_id = merge_profiles(&vault, OpId::new(), X, Y, 6).unwrap();
    write_ref(&vault, C, HANH, 1, &[Y], 6).unwrap();
    let (result, _) = with_breakpoints(&[(AFTER_VALUE_WRITE, NonZeroUsize::MIN)], || {
        write_ref(&vault, A, HANH, 0, &[], 6)
    })
    .unwrap();
    assert!(is_breakpoint(&result.unwrap_err(), AFTER_VALUE_WRITE));
    assert_undone(&directory.workspace(), &vault, merge_id);
}

#[test]
fn interrupted_merge_rolls_back_after_moving_all_refs() {
    // Nghiệm thu P-M12 ca 3: ngắt sau UPDATE, trước nhật ký, chuyển hướng và sự kiện.
    let (directory, vault) = reference_fixture();
    let (result, _) = with_breakpoints(&[(AFTER_MOVING_REFS, NonZeroUsize::MIN)], || {
        merge_profiles(&vault, OpId::new(), X, Y, 6)
    })
    .expect("merge must hit the breakpoint after moving all references");
    assert!(is_breakpoint(&result.unwrap_err(), AFTER_MOVING_REFS));
    drop(vault);
    let vault = directory.open();
    assert_eq!(targets(&vault), [X, X, Y]);
    assert_eq!(merge_count(&directory.workspace()), (0, 0, 0));
    merge_profiles(&vault, OpId::new(), X, Y, 8).unwrap();
    assert_eq!(targets(&vault), [Y, Y, Y]);
}

#[test]
fn merged_id_resolves_to_the_kept_profile() {
    // Nghiệm thu P-M12 ca 4: ID cũ vẫn tồn tại và đọc ra ID hiện hành.
    let (directory, vault) = reference_fixture();
    merge_profiles(&vault, OpId::new(), X, Y, 6).unwrap();
    assert_eq!(
        resolve_profile(&vault, X).unwrap(),
        Y,
        "X must resolve to Y"
    );
    assert_eq!(merge_count(&directory.workspace()).1, 1);
    assert_eq!(vault.read_object(X).unwrap().unwrap().object_id, X);
}

fn archive_for_purge(vault: &Vault, profile: Uuid) {
    let operation = ArchiveOperation {
        op_id: OpId::new(),
        root_object_id: profile,
        reason: None,
        now: 9,
    };
    vault
        .write(DbFile::Workspace, |tx| archive(tx, &operation, &[]))
        .unwrap();
}

fn purge_request(profile: Uuid) -> ArchiveOperation<'static> {
    ArchiveOperation {
        op_id: OpId::new(),
        root_object_id: profile,
        reason: None,
        now: 10,
    }
}

#[test]
fn purge_cleans_own_content_but_keeps_the_stub_and_incoming_refs() {
    // Nghiệm thu P-M12 ca 5: N1 phải chạy bộ dọn thật của M2.
    let (directory, vault) = reference_fixture();
    initialize_scope(&vault, STORY, 4).unwrap();
    set_ref(&vault, OWN, X, 0, &[Y]);
    let conn = directory.workspace();
    conn.execute(
        "UPDATE wiki_profiles SET summary = 'old summary', body_doc_id = (SELECT doc_id FROM docs LIMIT 1)
         WHERE profile_id = ?1", [X.as_bytes()],
    ).unwrap();
    archive_for_purge(&vault, X);
    purge_profile(&vault, &purge_request(X)).unwrap();
    assert_eq!(
        vault.read_object(X).unwrap().unwrap().lifecycle,
        "purged_stub"
    );
    assert_eq!(targets(&vault), [X, X, Y]);
    let content: i64 = conn
        .query_row(
            "SELECT (SELECT count(*) FROM wiki_attributes WHERE profile_id = ?1)
              + (SELECT count(*) FROM wiki_sections WHERE profile_id = ?1)
              + (SELECT count(*) FROM wiki_names WHERE profile_id = ?1)
              + (SELECT count(*) FROM wiki_profiles WHERE profile_id = ?1
                 AND (title <> '' OR summary IS NOT NULL OR body_doc_id IS NOT NULL))",
            [X.as_bytes()],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(
        content, 0,
        "M2 cleaner must remove the profile's own content"
    );
    let edit = add_catalog_section(&vault, X, "abilities", 11);
    assert_eq!(
        edit.err().map(|error| error.code).as_deref(),
        Some("notfound.object")
    );
}

fn review_items(conn: &Connection, profile: Uuid) -> Vec<(String, Uuid)> {
    let mut stmt = conn
        .prepare(
            "SELECT dedupe_key, target_id FROM review_queue
         WHERE item_kind = 'wiki_ref_purged' AND source_part = 'm02_wiki'
           AND json_extract(payload, '$.purged_profile_id') = ?1 ORDER BY dedupe_key",
        )
        .unwrap();
    stmt.query_map([profile.to_string()], |row| {
        Ok((row.get(0)?, Uuid::from_bytes(row.get(1)?)))
    })
    .unwrap()
    .collect::<Result<_, _>>()
    .unwrap()
}

fn two_reviews() -> Vec<(String, Uuid)> {
    vec![
        (format!("ref:{A}"), HANH),
        (format!("ref:{B}"), SECOND_OWNER),
    ]
}

#[derive(Debug, Eq, PartialEq)]
struct QueuedReview {
    id: Uuid,
    stub: String,
    state: String,
    resolved_at: Option<i64>,
}

fn review_for_a(conn: &Connection) -> QueuedReview {
    conn.query_row(
        "SELECT item_id, json_extract(payload, '$.purged_profile_id'), state, resolved_utc_ms
         FROM review_queue WHERE source_part = 'm02_wiki' AND item_kind = 'wiki_ref_purged'
           AND dedupe_key = ?1",
        [format!("ref:{A}")],
        |row| {
            Ok(QueuedReview {
                id: Uuid::from_bytes(row.get(0)?),
                stub: row.get(1)?,
                state: row.get(2)?,
                resolved_at: row.get(3)?,
            })
        },
    )
    .unwrap()
}

#[test]
fn review_b2_purge_refreshes_the_existing_item_for_a_replaced_stub() {
    // Nghiệm thu P-M12 ca 15: việc đã xử lý cho X mở lại đúng một lần khi đích mới Y bị dọn.
    let (directory, vault) = reference_fixture();
    let conn = directory.workspace();
    archive_for_purge(&vault, X);
    purge_profile(&vault, &purge_request(X)).unwrap();
    let item_id = review_for_a(&conn).id;
    conn.execute(
        "UPDATE review_queue SET state = 'done', resolved_utc_ms = 11 WHERE item_id = ?1",
        [item_id.as_bytes()],
    )
    .unwrap();
    write_ref(&vault, A, HANH, 0, &[Y], 12).unwrap();
    archive_for_purge(&vault, Y);
    let mut purge_y = purge_request(Y);
    purge_y.now = 13;
    purge_profile(&vault, &purge_y).unwrap();
    assert_eq!(get_attribute(&vault, A).unwrap().purged_ref_targets, [Y]);
    let current = QueuedReview {
        id: item_id,
        stub: Y.to_string(),
        state: "open".into(),
        resolved_at: None,
    };
    assert_eq!(review_for_a(&conn), current);
    assert_eq!(
        review_items(&conn, Y),
        [(format!("ref:{A}"), HANH), (format!("ref:{C}"), HANH)]
    );
    assert_eq!(review_items(&conn, X), [(format!("ref:{B}"), SECOND_OWNER)]);
    purge_profile(&vault, &purge_y).unwrap();
    assert_eq!(review_for_a(&conn), current);

    conn.execute(
        "UPDATE review_queue SET state = 'done', resolved_utc_ms = 14 WHERE item_id = ?1",
        [item_id.as_bytes()],
    )
    .unwrap();
    let resolved = review_for_a(&conn);
    let stub = vault.read_object(Y).unwrap().unwrap();
    // Vào bộ dọn thật để kiểm cả nhánh ghi trùng của N2, ngoài biên nhận gửi lại của N1.
    vault
        .write(DbFile::Workspace, |tx| {
            clean_purged_profiles(tx, &[stub], 15)
        })
        .unwrap();
    assert_eq!(review_for_a(&conn), resolved);
}

#[test]
fn review_b2_keeps_the_item_for_an_old_stub_that_is_still_referenced() {
    // Nghiệm thu P-M12 ca 15: hai đích cùng tồn tại thì việc cũ vẫn chỉ một stub hiện hành.
    let (directory, vault) = reference_fixture();
    set_ref(&vault, A, HANH, 0, &[X, Y]);
    let conn = directory.workspace();
    archive_for_purge(&vault, X);
    purge_profile(&vault, &purge_request(X)).unwrap();
    let previous = review_for_a(&conn);
    archive_for_purge(&vault, Y);
    purge_profile(&vault, &purge_request(Y)).unwrap();
    assert_eq!(get_attribute(&vault, A).unwrap().purged_ref_targets, [X, Y]);
    assert_eq!(review_for_a(&conn), previous);
}

#[test]
fn purge_queues_one_item_per_attribute_for_its_owner() {
    // Nghiệm thu P-M12 ca 6: hai vị trí cùng giá trị chỉ tạo một việc.
    let (directory, vault) = reference_fixture();
    set_ref(&vault, A, HANH, 0, &[X, X]);
    archive_for_purge(&vault, X);
    purge_profile(&vault, &purge_request(X)).unwrap();
    assert_eq!(review_items(&directory.workspace(), X), two_reviews());
}

#[test]
fn interrupted_purge_queues_reviews_once_after_reopen_and_retry() {
    // Nghiệm thu P-M12 ca 7: gửi lại cùng op_id trong một lần mở kho theo MHT-06.
    let (directory, vault) = reference_fixture();
    archive_for_purge(&vault, X);
    let (result, _) = with_breakpoints(&[(AFTER_PURGE_REVIEWS, NonZeroUsize::MIN)], || {
        purge_profile(&vault, &purge_request(X))
    })
    .expect("purge must hit the breakpoint after writing reviews");
    assert!(is_breakpoint(&result.unwrap_err(), AFTER_PURGE_REVIEWS));
    drop(vault);
    let vault = directory.open();
    assert!(review_items(&directory.workspace(), X).is_empty());
    assert_eq!(vault.read_object(X).unwrap().unwrap().lifecycle, "archived");
    let operation = purge_request(X);
    purge_profile(&vault, &operation).unwrap();
    assert_eq!(review_items(&directory.workspace(), X), two_reviews());
    purge_profile(&vault, &operation).unwrap();
    assert_eq!(review_items(&directory.workspace(), X), two_reviews());
    drop(vault);
    let _vault = directory.open();
    assert_eq!(review_items(&directory.workspace(), X), two_reviews());
}

#[test]
fn reading_a_reference_to_a_stub_reports_the_purged_target() {
    // Nghiệm thu P-M12 ca 8: giữ ID, thêm cờ để nơi đọc biết đích đã dọn.
    let (_directory, vault) = reference_fixture();
    archive_for_purge(&vault, X);
    purge_profile(&vault, &purge_request(X)).unwrap();
    let value = get_attribute(&vault, A).unwrap();
    assert_eq!(value.value, AttributeValue::Ref(vec![X]));
    assert_eq!(value.purged_ref_targets, [X]);
    assert!(
        get_attribute(&vault, C)
            .unwrap()
            .purged_ref_targets
            .is_empty()
    );
}

#[test]
fn referenced_object_cannot_be_deleted_directly() {
    // Nghiệm thu P-M12 ca 9: ca hồi quy, xanh trên mã cũ.
    let (directory, vault) = reference_fixture();
    let error = directory
        .workspace()
        .execute("DELETE FROM objects WHERE object_id = ?1", [X.as_bytes()])
        .unwrap_err();
    assert_eq!(
        error.sqlite_error_code(),
        Some(rusqlite::ErrorCode::ConstraintViolation)
    );
    assert_eq!(targets(&vault), [X, X, Y]);
}

#[test]
fn counts_values_instead_of_reference_positions() {
    // Nghiệm thu P-M12 ca 10: hai vị trí của A vẫn chỉ tính một giá trị.
    let (_directory, vault) = reference_fixture();
    set_ref(&vault, A, HANH, 0, &[X, X]);
    assert_eq!(count_ref_uses(&vault, X).unwrap(), 2);
    assert_eq!(count_ref_uses(&vault, Y).unwrap(), 1);
}

#[test]
fn wiki_merge_works_with_m7_off() {
    // Nghiệm thu P-M12 ca 11: dùng cấu hình thật và giữ dữ kiện M7 sẵn có.
    let (directory, vault) = reference_fixture();
    cfg_module_set(
        &vault,
        CfgModuleSetReq {
            op_id: OpId::new(),
            target: ScopeTarget::Story(StoryId(STORY)),
            change: ModuleChange::Module {
                module_code: "m07_moc".into(),
                level: ModuleLevel::Off.into(),
            },
        },
        5,
    )
    .unwrap();
    let conn = directory.workspace();
    conn.execute("UPDATE moc_fact_states SET profile_id = ?1", [X.as_bytes()])
        .unwrap();
    let facts = || {
        conn.query_row("SELECT profile_id, value FROM moc_fact_states", [], |row| {
            Ok((row.get::<_, Vec<u8>>(0)?, row.get::<_, String>(1)?))
        })
        .unwrap()
    };
    let before = facts();
    merge_profiles(&vault, OpId::new(), X, Y, 6).unwrap();
    assert_eq!(targets(&vault), [Y, Y, Y]);
    assert_eq!(facts(), before);
}

#[test]
fn rejects_self_merge_without_writes() {
    // Nghiệm thu P-M12 ca 12: tự gộp trả input.invalid và giữ nguyên dữ liệu.
    let (directory, vault) = reference_fixture();
    let conn = directory.workspace();
    let self_merge = merge_profiles(&vault, OpId::new(), X, X, 6);
    assert_eq!(
        self_merge.err().map(|error| error.code).as_deref(),
        Some("input.invalid")
    );
    assert_eq!(merge_count(&conn), (0, 0, 0));
    assert_eq!(targets(&vault), [X, X, Y]);
}

#[test]
fn rejects_an_already_redirected_destination_without_writes() {
    // Nghiệm thu P-M12 ca 12: đích đã gộp trả conflict.state và giữ nguyên dữ liệu.
    let (directory, vault) = reference_fixture();
    let conn = directory.workspace();
    seed_merged_snapshot(&conn, Uuid::new_v4());
    let before = merge_count(&conn);
    let redirected = merge_profiles(&vault, OpId::new(), HANH, X, 7);
    assert_eq!(
        redirected.err().map(|error| error.code).as_deref(),
        Some("conflict.state")
    );
    assert_eq!(merge_count(&conn), before);
    assert_eq!(targets(&vault), [Y, Y, Y]);
}

#[test]
fn purging_merge_destination_preserves_the_redirect_to_its_stub() {
    // Nghiệm thu P-M12 ca 13: bộ dọn dùng được với nhật ký và chuyển hướng đã lưu.
    let (directory, vault) = reference_fixture();
    let conn = directory.workspace();
    seed_merged_snapshot(&conn, Uuid::new_v4());
    assert_purged_merge_destination(&conn, &vault);
}

#[test]
fn merge_then_purge_keeps_live_references_pointing_at_the_stub() {
    // Nghiệm thu P-M12 ca 13: chạy gộp và dọn thật qua hai ca dùng.
    let (directory, vault) = reference_fixture();
    merge_profiles(&vault, OpId::new(), X, Y, 6).unwrap();
    assert_purged_merge_destination(&directory.workspace(), &vault);
}

fn assert_purged_merge_destination(conn: &Connection, vault: &Vault) {
    archive_for_purge(vault, Y);
    purge_profile(vault, &purge_request(Y)).unwrap();
    assert_eq!(targets(vault), [Y, Y, Y]);
    assert_eq!(
        vault.read_object(Y).unwrap().unwrap().lifecycle,
        "purged_stub"
    );
    assert_eq!(
        review_items(conn, Y),
        [
            (format!("ref:{A}"), HANH),
            (format!("ref:{B}"), SECOND_OWNER),
            (format!("ref:{C}"), HANH),
        ]
    );
    assert_eq!(resolve_profile(vault, X).unwrap(), Y);
}

// Nghiệm thu P-M81: gửi lại tham chiếu không cập nhật giờ, không phát thêm sự kiện.
#[test]
fn m81_same_ref_preserves_edit() {
    let (dir, vault) = reference_fixture();
    let conn = dir.workspace();
    let count = || {
        conn.query_row("SELECT count(*) FROM core_events WHERE event_kind='wiki.profile_changed' AND object_id=?",[HANH.as_bytes()],|r|r.get::<_,i64>(0)).unwrap()
    };
    let before = count();
    write_ref(&vault, A, HANH, 0, &[X], 8).unwrap();
    assert_eq!(get_attribute(&vault, A).unwrap().updated_utc_ms, 5);
    assert_eq!(count(), before);
    write_ref(&vault, A, HANH, 0, &[Y], 9).unwrap();
    assert_eq!(count(), before + 1);
}
