//! Nghiệm thu P-F17: gắn, gỡ và đọc tag của hồ sơ.

use std::cell::Cell;

use rusqlite::{
    params,
    trace::{TraceEvent, TraceEventCodes},
};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{STORY, TestDirectory, sample_vault, set_wiki_level};
use crate::{
    common::{
        error::AppError,
        id::{OpId, StoryId},
    },
    foundation::{
        n1_vault::{
            archive::{ArchiveOperation, archive},
            storage::{DbFile, Vault},
        },
        n6_framework::configuration::{ModuleLevel, ScopeTarget},
    },
    modules::m02_wiki::{
        commands::{
            WikiProfileGetReq, WikiProfileListReq, WikiTagListReq, read_profile_list,
            wiki_profile_get, wiki_profile_list, wiki_tag_list,
        },
        lifecycle::{merge_profiles, purge_profile, undo_merge},
        profile::{NewProfile, archive_profile, create_profile, insert_profile, restore_profile},
        tags::set_profile_tag,
    },
};

const LIBRARY: Uuid = Uuid::from_u128(1);
const SAU: Uuid = Uuid::from_u128(0x301);
const HAI: Uuid = Uuid::from_u128(0x302);
const TU: Uuid = Uuid::from_u128(0x303);

fn vault() -> (TestDirectory, Vault) {
    let (directory, vault) = sample_vault();
    for (id, title) in [(SAU, "Ông Sáu"), (HAI, "Hai Đò"), (TU, "Tư Ghe")] {
        create(&vault, STORY, id, title);
    }
    (directory, vault)
}

fn create(vault: &Vault, scope_id: Uuid, id: Uuid, title: &str) {
    let request = NewProfile {
        op_id: OpId(id),
        scope_id,
        title,
        type_codes: &[],
    };
    create_profile(vault, &request, 10).unwrap();
}

fn link(vault: &Vault, profile: Uuid, name: &str) {
    set_profile_tag(vault, OpId::new(), profile, name, true, 20).unwrap();
}

fn unlink(vault: &Vault, profile: Uuid, name: &str) {
    set_profile_tag(vault, OpId::new(), profile, name, false, 30).unwrap();
}

fn tags(vault: &Vault, profile_id: Uuid) -> Value {
    json!(
        wiki_profile_get(vault, WikiProfileGetReq { profile_id })
            .unwrap()
            .tags
    )
}

fn own(names: &[&str]) -> Value {
    json!(
        names
            .iter()
            .map(|name| json!({"name": name, "merged": false}))
            .collect::<Vec<_>>()
    )
}

fn row_tags(vault: &Vault, id: Uuid) -> Vec<String> {
    wiki_profile_list(vault, list_request())
        .unwrap()
        .items
        .into_iter()
        .find(|item| item.id == id)
        .unwrap()
        .tags
}

fn list_request() -> WikiProfileListReq {
    WikiProfileListReq {
        scope_id: None,
        volume_id: None,
        types: None,
        after: None,
        limit: None,
    }
}

fn used(vault: &Vault, scope_id: Uuid) -> Vec<String> {
    wiki_tag_list(vault, WikiTagListReq { scope_id })
        .unwrap()
        .tags
}

fn count(directory: &TestDirectory, sql: &str) -> i64 {
    directory
        .workspace()
        .query_row(sql, [], |row| row.get(0))
        .unwrap()
}

/// Số tag, liên kết và sự kiện hồ sơ trong kho.
fn written(directory: &TestDirectory) -> [i64; 3] {
    [
        "SELECT count(*) FROM wiki_tags",
        "SELECT count(*) FROM wiki_tag_links",
        "SELECT count(*) FROM core_events WHERE event_kind = 'wiki.profile_changed'",
    ]
    .map(|sql| count(directory, sql))
}

fn code(result: Result<(), AppError>) -> String {
    result.unwrap_err().code.to_string()
}

#[test]
fn a_tag_is_reused_by_every_spelling_and_survives_reopening() {
    // Ca 1, 2: giữ cách viết cũ; «Bến Giò» là tag khác.
    let (directory, vault) = vault();
    link(&vault, SAU, " Bến Gió ");
    link(&vault, HAI, "bến  gió");
    link(&vault, HAI, "Bến Giò");
    drop(vault);
    let vault = directory.open();
    assert_eq!(tags(&vault, SAU), own(&["Bến Gió"]));
    assert_eq!(tags(&vault, HAI), own(&["Bến Giò", "Bến Gió"]));
    assert_eq!(row_tags(&vault, HAI), ["Bến Giò", "Bến Gió"]);
    assert_eq!(used(&vault, STORY), ["Bến Giò", "Bến Gió"]);
    assert_eq!(count(&directory, "SELECT count(*) FROM wiki_tags"), 2);
}

#[test]
fn names_are_ordered_without_accents() {
    let (_directory, vault) = vault();
    for name in ["Ưng", "Đò", "Ốc", "Chợ", "En"] {
        link(&vault, SAU, name);
    }
    let sorted = ["Chợ", "Đò", "En", "Ốc", "Ưng"];
    assert_eq!(tags(&vault, SAU), own(&sorted));
    assert_eq!(used(&vault, STORY), sorted);
}

#[test]
fn the_same_name_in_two_scopes_is_two_tags() {
    // Ca 3 ở phía lõi: tag theo phạm vi của hồ sơ.
    let (directory, vault) = vault();
    let shared = Uuid::from_u128(0x310);
    create(&vault, LIBRARY, shared, "Bến chung");
    link(&vault, SAU, "Bến Gió");
    link(&vault, shared, "bến gió");
    link(&vault, shared, "Chung");
    assert_eq!(used(&vault, STORY), ["Bến Gió"]);
    assert_eq!(used(&vault, LIBRARY), ["bến gió", "Chung"]);
    assert_eq!(
        count(
            &directory,
            "SELECT count(*) FROM wiki_tags t JOIN wiki_tag_links l USING (tag_id)
             JOIN objects o ON o.object_id = l.profile_id WHERE o.owner_scope_id <> t.scope_id"
        ),
        0
    );
    let missing = WikiTagListReq {
        scope_id: Uuid::from_u128(0xdead),
    };
    assert_eq!(
        wiki_tag_list(&vault, missing).err().unwrap().code,
        "notfound.object"
    );
}

#[test]
fn removing_the_last_use_hides_the_tag_and_linking_again_reuses_it() {
    // Ca 5, 6: tag để yên trong kho.
    let (directory, vault) = vault();
    link(&vault, SAU, "Bến Gió");
    unlink(&vault, SAU, "BẾN GIÓ");
    assert_eq!(tags(&vault, SAU), json!([]));
    assert_eq!(used(&vault, STORY), [""; 0]);
    assert_eq!(count(&directory, "SELECT count(*) FROM wiki_tags"), 1);
    link(&vault, SAU, "bến gió");
    assert_eq!(tags(&vault, SAU), own(&["Bến Gió"]));
    assert_eq!(count(&directory, "SELECT count(*) FROM wiki_tags"), 1);
}

#[test]
fn replays_and_no_ops_write_nothing_more() {
    // Ca 11.
    let (directory, vault) = vault();
    let [tags_before, links_before, events_before] = written(&directory);
    let op = OpId::new();
    for _ in 0..2 {
        set_profile_tag(&vault, op, SAU, "Bến Gió", true, 20).unwrap();
    }
    link(&vault, SAU, "bến gió");
    let once = [tags_before + 1, links_before + 1, events_before + 1];
    assert_eq!(written(&directory), once);
    // Gỡ một tag chưa từng có, kể cả tên chưa có trong kho.
    unlink(&vault, SAU, "Chưa có");
    unlink(&vault, HAI, "Bến Gió");
    assert_eq!(written(&directory), once);
    // Cùng lượt mà khác tên: không tạo tag thứ hai, không gắn tag khác.
    for name in ["Chợ Nổi", "Bến Giò"] {
        let again = set_profile_tag(&vault, op, HAI, name, true, 21);
        assert_eq!(code(again), "conflict.state");
    }
    assert_eq!(written(&directory), once);
    // Khi gỡ thì không xét: lượt gỡ không cấp ID tag.
    set_profile_tag(&vault, op, SAU, "Bến Gió", false, 22).unwrap();
    assert_eq!(tags(&vault, SAU), json!([]));
}

#[test]
fn a_change_moves_the_last_edit_time() {
    let (_directory, vault) = vault();
    let updated = || {
        wiki_profile_get(&vault, WikiProfileGetReq { profile_id: SAU })
            .unwrap()
            .updated_utc_ms
    };
    link(&vault, SAU, "Bến Gió");
    assert_eq!(updated(), 20);
    set_profile_tag(&vault, OpId::new(), SAU, "Bến Gió", true, 25).unwrap();
    assert_eq!(updated(), 20);
    unlink(&vault, SAU, "Bến Gió");
    assert_eq!(updated(), 30);
}

#[test]
fn merged_profiles_lend_their_tags_until_undone() {
    // Ca 7, qua chuỗi hai lượt gộp. Tag có ở cả hai bên là của hồ sơ giữ lại.
    let (directory, vault) = vault();
    link(&vault, SAU, "Bến Gió");
    link(&vault, HAI, "Bến Gió");
    link(&vault, HAI, "Lái đò");
    link(&vault, TU, "Ghe");
    merge_profiles(&vault, OpId::new(), TU, HAI, 21).unwrap();
    let merge = merge_profiles(&vault, OpId::new(), HAI, SAU, 22).unwrap();
    let joined = json!([
        {"name": "Bến Gió", "merged": false},
        {"name": "Ghe", "merged": true},
        {"name": "Lái đò", "merged": true},
    ]);
    // Hỏi bằng ID cũ cũng ra hồ sơ giữ lại.
    for id in [SAU, HAI, TU] {
        assert_eq!(tags(&vault, id), joined);
    }
    assert_eq!(row_tags(&vault, SAU), ["Bến Gió", "Ghe", "Lái đò"]);
    assert_eq!(used(&vault, STORY), ["Bến Gió", "Ghe", "Lái đò"]);

    // Tag của hồ sơ đã gộp không gỡ được từ đây; tag chung gỡ được phần của hồ sơ giữ lại.
    let before = written(&directory);
    unlink(&vault, SAU, "Lái đò");
    assert_eq!(written(&directory), before);
    unlink(&vault, SAU, "Bến Gió");
    assert_eq!(
        tags(&vault, SAU)[0],
        json!({"name": "Bến Gió", "merged": true})
    );
    link(&vault, SAU, "Bến Gió");

    undo_merge(&vault, merge, 23).unwrap();
    assert_eq!(tags(&vault, SAU), own(&["Bến Gió"]));
    assert_eq!(
        tags(&vault, HAI),
        json!([
            {"name": "Bến Gió", "merged": false},
            {"name": "Ghe", "merged": true},
            {"name": "Lái đò", "merged": false},
        ])
    );
}

fn operation(id: Uuid, now: i64) -> ArchiveOperation<'static> {
    ArchiveOperation {
        op_id: OpId::new(),
        root_object_id: id,
        reason: None,
        now,
    }
}

#[test]
fn archived_profiles_show_tags_but_take_no_edits() {
    // Ca 8, cả khi hồ sơ giữ lại vào Lưu trữ cùng tag của hồ sơ đã gộp.
    let (_directory, vault) = vault();
    link(&vault, SAU, "Bến Gió");
    link(&vault, HAI, "Lái đò");
    link(&vault, TU, "Ghe");
    merge_profiles(&vault, OpId::new(), HAI, SAU, 21).unwrap();
    archive_profile(&vault, &operation(SAU, 22)).unwrap();
    let shown = tags(&vault, SAU);
    assert_eq!(shown.as_array().unwrap().len(), 2);
    assert_eq!(used(&vault, STORY), ["Ghe"]);
    for linked in [true, false] {
        let edit = set_profile_tag(&vault, OpId::new(), SAU, "Bến Gió", linked, 23);
        assert_eq!(code(edit), "notfound.archived");
    }
    restore_profile(&vault, &operation(SAU, 24)).unwrap();
    assert_eq!(used(&vault, STORY), ["Bến Gió", "Ghe", "Lái đò"]);
}

#[test]
fn a_purged_merge_source_lends_no_tag() {
    let (_directory, vault) = vault();
    link(&vault, HAI, "Lái đò");
    merge_profiles(&vault, OpId::new(), HAI, SAU, 21).unwrap();
    assert_eq!(used(&vault, STORY), ["Lái đò"]);
    // archive_profile đi theo chuyển hướng, nên lưu trữ đúng nguồn qua N1.
    vault
        .write(DbFile::Workspace, |tx| {
            archive(tx, &operation(HAI, 22), &[])
        })
        .unwrap();
    purge_profile(&vault, &operation(HAI, 23)).unwrap();
    assert_eq!(tags(&vault, SAU), json!([]));
    assert_eq!(used(&vault, STORY), [""; 0]);
}

#[test]
fn blank_and_control_characters_are_refused() {
    // Ca 9.
    let (directory, vault) = vault();
    let before = written(&directory);
    for (name, reason) in [
        ("", "required"),
        (" \u{a0} ", "required"),
        ("Bến\tGió", "invalid"),
        ("Bến\nGió", "invalid"),
        ("\u{7}", "invalid"),
        ("Bến\u{85}", "invalid"),
    ] {
        let error = set_profile_tag(&vault, OpId::new(), SAU, name, true, 20).unwrap_err();
        assert_eq!(error.code, "input.invalid", "{name:?}");
        let field = &error.fields.unwrap()[0];
        assert_eq!((&*field.field, &*field.reason_key), ("name", reason));
    }
    assert_eq!(written(&directory), before);
}

#[test]
fn reading_works_while_wiki_is_off() {
    // Ca 10.
    let (_directory, vault) = vault();
    link(&vault, SAU, "Bến Gió");
    set_wiki_level(&vault, ScopeTarget::Story(StoryId(STORY)), ModuleLevel::Off);
    assert_eq!(tags(&vault, SAU), own(&["Bến Gió"]));
    assert_eq!(row_tags(&vault, SAU), ["Bến Gió"]);
    assert_eq!(used(&vault, STORY), ["Bến Gió"]);
    for linked in [true, false] {
        let edit = set_profile_tag(&vault, OpId::new(), SAU, "Bến Gió", linked, 20);
        assert_eq!(code(edit), "module.off");
    }
}

#[test]
fn equal_names_from_a_package_act_as_one_tag() {
    // Gói nạp tên thô có thể để hai tag cùng khóa trong một phạm vi.
    let (directory, vault) = vault();
    let conn = directory.workspace();
    for name in ["bến gió", "Bến Gió"] {
        let id = Uuid::new_v4();
        conn.execute(
            "INSERT INTO wiki_tags (tag_id, scope_id, name) VALUES (?1, ?2, ?3)",
            params![id.as_bytes(), STORY.as_bytes(), name],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO wiki_tag_links (profile_id, tag_id) VALUES (?1, ?2)",
            params![SAU.as_bytes(), id.as_bytes()],
        )
        .unwrap();
    }
    assert_eq!(tags(&vault, SAU), own(&["Bến Gió"]));
    assert_eq!(used(&vault, STORY), ["Bến Gió"]);
    let before = written(&directory);
    link(&vault, SAU, "BẾN GIÓ");
    assert_eq!(written(&directory), before);
    unlink(&vault, SAU, "Bến Gió");
    assert_eq!(tags(&vault, SAU), json!([]));
}

thread_local! {
    static STATEMENTS: Cell<usize> = const { Cell::new(0) };
}

/// Thêm `profiles` hồ sơ, mỗi hồ sơ 20 trong 100 tag, thẳng trong một giao dịch.
fn seed(vault: &Vault, profiles: u32) {
    vault
        .write(DbFile::Workspace, |tx| {
            for index in 0..100 {
                tx.execute(
                    "INSERT INTO wiki_tags (tag_id, scope_id, name) VALUES (randomblob(16), ?1, ?2)
                     ON CONFLICT DO NOTHING",
                    params![STORY.as_bytes(), format!("Phe {index}")],
                )?;
            }
            for index in 0..profiles {
                let profile = NewProfile {
                    op_id: OpId::new(),
                    scope_id: STORY,
                    title: "Ông Sáu",
                    type_codes: &[],
                };
                insert_profile(vault, tx, &profile, None, 2)?;
                tx.execute(
                    "INSERT INTO wiki_tag_links (profile_id, tag_id)
                     SELECT ?1, tag_id FROM wiki_tags ORDER BY rowid LIMIT 20 OFFSET ?2",
                    params![profile.op_id.0.as_bytes(), index % 81],
                )?;
            }
            Ok(())
        })
        .unwrap();
}

#[test]
fn listing_uses_the_same_number_of_statements_for_any_size() {
    // Ca 13.
    let (_directory, vault) = vault();
    let list = || {
        vault
            .read(DbFile::Workspace, |conn| {
                STATEMENTS.set(0);
                conn.trace_v2(
                    TraceEventCodes::SQLITE_TRACE_STMT,
                    Some(|event| {
                        if let TraceEvent::Stmt(..) = event {
                            STATEMENTS.set(STATEMENTS.get() + 1);
                        }
                    }),
                );
                let request = WikiProfileListReq {
                    limit: Some(500),
                    ..list_request()
                };
                let page = read_profile_list(conn, request);
                conn.trace_v2(TraceEventCodes::empty(), None);
                Ok((page?.items.len(), STATEMENTS.get()))
            })
            .unwrap()
    };
    seed(&vault, 1);
    let (few, statements) = list();
    seed(&vault, 200);
    let (many, same) = list();
    assert_eq!(many, few + 200);
    assert_eq!(statements, same);
}

/// Số đo của phiếu, chạy tay: `cargo test --release -p lilikan-core --lib -- --ignored --nocapture
/// measures_tags_of_5000`.
#[test]
#[ignore = "số đo, chạy tay"]
fn measures_tags_of_5000_profiles() {
    let (_directory, vault) = vault();
    seed(&vault, 5_000);
    let started = std::time::Instant::now();
    let mut slowest = 0;
    let mut after = None;
    loop {
        let page_started = std::time::Instant::now();
        let request = WikiProfileListReq {
            after,
            limit: Some(500),
            ..list_request()
        };
        let page = wiki_profile_list(&vault, request).unwrap();
        slowest = slowest.max(page_started.elapsed().as_millis());
        after = page.next;
        if after.is_none() {
            break;
        }
    }
    let listed = started.elapsed().as_millis();
    let started = std::time::Instant::now();
    assert_eq!(used(&vault, STORY).len(), 100);
    eprintln!(
        "5000 profiles, 20 tags each: list {listed} ms (slowest page {slowest} ms), tags {} ms",
        started.elapsed().as_millis()
    );
}
