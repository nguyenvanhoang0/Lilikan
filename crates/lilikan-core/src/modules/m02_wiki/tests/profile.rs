//! Ca nghiệm thu nghiệp vụ hồ sơ và đường lập chỉ mục Wiki của P-M18.

use std::{num::NonZeroU32, sync::atomic::AtomicBool};

use rusqlite::{Connection, params};
use uuid::Uuid;

use super::{HANH, OTHER_PROFILE, STORY, TestDirectory, sample_vault, set_wiki_level};
use crate::{
    common::id::{ContextId, OpId, StoryId},
    foundation::{
        n1_vault::{archive::ArchiveOperation, storage::Vault},
        n2_library::{LibStoryCreateReq, lib_story_create},
        n5_search::{
            SearchIndex, SearchProjectors, SearchQueryReq, SearchScope, run_search_index,
            search_query,
        },
        n6_framework::configuration::{
            CfgModuleSetReq, ModuleChange, ModuleLevel, ScopeTarget, cfg_module_set,
        },
    },
    modules::m02_wiki::{
        lifecycle::{merge_profiles, undo_merge},
        profile::{
            NewProfile, add_alias, archive_profile, create_profile, edit_alias, get_profile,
            remove_alias, rename_profile, restore_profile, set_profile_types,
        },
        search::WikiSearchProjector,
    },
};

const MAIN: ContextId = ContextId(Uuid::from_u128(0x11));

#[test]
fn creates_profile_without_chapters_or_timeline() {
    // Nghiệm thu P-M18: tạo hồ sơ ở Truyện trống, dùng ngôn ngữ mặc định hiện hành.
    let directory = TestDirectory::new();
    let vault = directory.open();
    let story = lib_story_create(&vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
        .unwrap()
        .story_id;
    set_wiki_level(&vault, ScopeTarget::Story(story), ModuleLevel::Basic);
    let conn = directory.workspace();
    conn.execute(
        "INSERT INTO scope_settings (target_id, target_kind, setting_key, value, updated_utc_ms)
         VALUES (?1, 'story', 'lang.default', '\"en\"', 6)",
        [story.to_bytes()],
    )
    .unwrap();
    for query in [
        "SELECT count(*) FROM chapters",
        "SELECT count(*) FROM tl_timelines",
    ] {
        assert_eq!(
            conn.query_row(query, [], |row| row.get::<_, i64>(0))
                .unwrap(),
            0
        );
    }
    let op = OpId::new();
    let req = NewProfile {
        op_id: op,
        scope_id: story.0,
        title: "Ông Bảy",
        type_codes: &["character"],
    };
    let id = create_profile(&vault, &req, 7).unwrap();
    let object = vault.read_object(id).unwrap().unwrap();
    assert_eq!(
        (object.kind.as_str(), object.owner_scope_id),
        ("wiki_profile", Some(story.0))
    );
    assert_eq!(names(&conn, id), vec![("primary".into(), "Ông Bảy".into())]);
    assert_eq!(
        conn.query_row(
            "SELECT language_tag FROM wiki_names WHERE profile_id = ?1 AND name_role = 'primary'",
            [id.as_bytes()],
            |row| row.get::<_, String>(0)
        )
        .unwrap(),
        "en"
    );
    assert_eq!(
        conn.query_row(
            "SELECT body_doc_id FROM wiki_profiles WHERE profile_id = ?1",
            [id.as_bytes()],
            |row| row.get::<_, Option<Vec<u8>>>(0)
        )
        .unwrap(),
        None
    );
    assert_eq!(create_profile(&vault, &req, 8).unwrap(), id);
    assert_eq!(events(&conn, id), 1);
    drop(vault);
    assert_eq!(get_profile(&directory.open(), id).unwrap().title, "Ông Bảy");
}

#[test]
fn renames_existing_profile_and_keeps_old_title_as_an_alias() {
    // Nghiệm thu P-M18: dữ liệu cũ có title nhưng chưa có hàng primary vẫn đổi tên được.
    let (directory, vault) = sample_vault();
    let conn = directory.workspace();
    conn.execute(
        "UPDATE wiki_profiles SET title = 'Ông Bảy' WHERE profile_id = ?1",
        [HANH.as_bytes()],
    )
    .unwrap();
    let op = OpId::new();
    rename_profile(&vault, op, HANH, "Lê Văn Bảy", 10).unwrap();
    assert_eq!(get_profile(&vault, HANH).unwrap().title, "Lê Văn Bảy");
    assert_eq!(
        names(&conn, HANH),
        vec![
            ("alias".into(), "Ông Bảy".into()),
            ("primary".into(), "Lê Văn Bảy".into())
        ]
    );
    rename_profile(&vault, op, HANH, "Lê Văn Bảy", 10).unwrap();
    assert_eq!(events(&conn, HANH), 1);
}

#[test]
fn searches_canonical_name_and_alias_as_one_result() {
    // Nghiệm thu P-M18: N5 bắt kịp sự kiện sau mỗi thay đổi và trả một hàng mỗi hồ sơ.
    let (directory, vault) = sample_vault();
    let conn = directory.workspace();
    conn.execute(
        "UPDATE wiki_profiles SET title = 'Ông Bảy' WHERE profile_id = ?1",
        [HANH.as_bytes()],
    )
    .unwrap();
    let index = wiki_index(&vault);
    sync(&index);
    let alias = add_alias(&vault, OpId::new(), HANH, "Bảy Chậu", 10)
        .unwrap()
        .unwrap();
    rename_profile(&vault, OpId::new(), HANH, "Lê Văn Bảy", 10).unwrap();
    sync(&index);
    for query in ["bay chau", "le van bay", "bay", "ong bay"] {
        assert_eq!(hits(&vault, query), [HANH], "{query}");
    }
    edit_alias(&vault, OpId::new(), HANH, alias, "Bác Bảy", 10).unwrap();
    sync(&index);
    assert!(hits(&vault, "bay chau").is_empty());
    assert_eq!(hits(&vault, "bac bay"), [HANH]);
    remove_alias(&vault, OpId::new(), HANH, alias, 10).unwrap();
    sync(&index);
    assert!(hits(&vault, "bac bay").is_empty());

    let linked_alias = Uuid::from_u128(0xf3);
    let link_id = Uuid::from_u128(0xf5);
    let linked_profile = OTHER_PROFILE;
    conn.execute(
        "UPDATE wiki_text_links SET name_id = ?2 WHERE link_id = ?1",
        params![link_id.as_bytes(), linked_alias.as_bytes()],
    )
    .unwrap();
    rename_profile(&vault, OpId::new(), linked_profile, "ông lái đò", 11).unwrap();
    rename_profile(&vault, OpId::new(), linked_profile, "Lê Văn Sáu", 12).unwrap();
    let link = || {
        conn.query_row(
            "SELECT profile_id, name_id FROM wiki_text_links WHERE link_id = ?1",
            [link_id.as_bytes()],
            |row| {
                Ok((
                    row.get::<_, [u8; 16]>(0)?,
                    row.get::<_, Option<[u8; 16]>>(1)?,
                ))
            },
        )
        .unwrap()
    };
    assert_eq!(
        link(),
        (*linked_profile.as_bytes(), Some(*linked_alias.as_bytes()))
    );
    remove_alias(&vault, OpId::new(), linked_profile, linked_alias, 13).unwrap();
    assert_eq!(link(), (*linked_profile.as_bytes(), None));
}

#[test]
fn duplicate_titles_return_both_candidates() {
    // Nghiệm thu P-M18: hai ID có cùng tên được lập chỉ mục độc lập khi dựng lại.
    let (directory, vault) = sample_vault();
    let conn = directory.workspace();
    for id in [HANH, OTHER_PROFILE] {
        conn.execute(
            "UPDATE wiki_profiles SET title = 'Alex' WHERE profile_id = ?1",
            [id.as_bytes()],
        )
        .unwrap();
    }
    sync(&wiki_index(&vault));
    let mut result = hits(&vault, "alex");
    result.sort_unstable();
    assert_eq!(result, [HANH, OTHER_PROFILE]);
}

#[test]
fn deduplicates_aliases_with_the_search_analyzer() {
    // Nghiệm thu P-M18: so sau bỏ dấu và hoa thường, giữ nguyên chữ đã nhập lần đầu.
    let (directory, vault) = sample_vault();
    let conn = directory.workspace();
    let first = add_alias(&vault, OpId::new(), HANH, "Bảy Chậu", 10).unwrap();
    let again = add_alias(&vault, OpId::new(), HANH, "bảy chậu", 11).unwrap();
    assert_eq!(
        names(&conn, HANH),
        vec![("alias".into(), "Bảy Chậu".into())]
    );
    assert!(first.is_some());
    assert_eq!(first, again);
    assert_eq!(events(&conn, HANH), 1);
}

#[test]
fn archive_restore_keeps_profile_content_and_updates_search() {
    // Nghiệm thu P-M18: hồi quy, dữ liệu đã được N1 giữ trên mã cũ. Sự kiện Wiki và N5 phải đổi.
    let (directory, vault) = sample_vault();
    let conn = directory.workspace();
    add_alias(&vault, OpId::new(), HANH, "Bảy Chậu", 6).unwrap();
    let before = content(&conn);
    let index = wiki_index(&vault);
    sync(&index);
    let event_count = events(&conn, HANH);
    let archive = ArchiveOperation {
        op_id: OpId::new(),
        root_object_id: HANH,
        reason: None,
        now: 11,
    };
    archive_profile(&vault, &archive).unwrap();
    archive_profile(&vault, &archive).unwrap();
    assert_eq!(
        vault.read_object(HANH).unwrap().unwrap().lifecycle,
        "archived"
    );
    assert_eq!(content(&conn), before);
    let restore = ArchiveOperation {
        op_id: OpId::new(),
        now: 12,
        ..archive
    };
    restore_profile(&vault, &restore).unwrap();
    restore_profile(&vault, &restore).unwrap();
    assert_eq!(
        vault.read_object(HANH).unwrap().unwrap().lifecycle,
        "active"
    );
    assert_eq!(content(&conn), before);
    assert_eq!(events(&conn, HANH), event_count + 2);
    sync(&index);
    assert_eq!(hits(&vault, "bay chau"), [HANH]);
    archive_profile(
        &vault,
        &ArchiveOperation {
            op_id: OpId::new(),
            now: 13,
            ..archive
        },
    )
    .unwrap();
    sync(&index);
    assert!(hits(&vault, "bay chau").is_empty());
}

#[test]
fn editing_a_merged_id_modifies_only_the_destination() {
    // Nghiệm thu P-M18: gộp bằng P-M12, ghi bằng ID cũ, rồi kiểm hai dòng và chỉ mục.
    let (directory, vault) = sample_vault();
    let conn = directory.workspace();
    let index = wiki_index(&vault);
    sync(&index);
    let merge = merge_profiles(&vault, OpId::new(), HANH, OTHER_PROFILE, 6).unwrap();
    rename_profile(&vault, OpId::new(), HANH, "Lê Văn Bảy", 7).unwrap();
    assert_eq!(
        conn.query_row(
            "SELECT title FROM wiki_profiles WHERE profile_id = ?1",
            [HANH.as_bytes()],
            |row| row.get::<_, String>(0)
        )
        .unwrap(),
        "Hạnh"
    );
    assert_eq!(
        get_profile(&vault, OTHER_PROFILE).unwrap().title,
        "Lê Văn Bảy"
    );
    sync(&index);
    assert_eq!(hits(&vault, "le van bay"), [OTHER_PROFILE]);
    assert!(hits(&vault, "hanh").is_empty());
    undo_merge(&vault, merge, 8).unwrap();
    sync(&index);
    assert_eq!(hits(&vault, "hanh"), [HANH]);
}

#[test]
fn disabled_profile_feature_blocks_writes_and_preserves_reads() {
    // Nghiệm thu P-M18: tắt riêng wiki.prof, kiểm mã lỗi rồi bật lại cùng đích.
    let (directory, vault) = sample_vault();
    let conn = directory.workspace();
    set_profile_enabled(&vault, false);
    assert_eq!(get_profile(&vault, HANH).unwrap().title, "Hạnh");
    assert_eq!(
        rename_profile(&vault, OpId::new(), HANH, "Lê Văn Bảy", 7)
            .unwrap_err()
            .code,
        "conflict.state"
    );
    assert_eq!(content(&conn).0, "Hạnh");
    assert_eq!(events(&conn, HANH), 0);
    let archive = ArchiveOperation {
        op_id: OpId::new(),
        root_object_id: HANH,
        reason: None,
        now: 7,
    };
    assert_eq!(
        archive_profile(&vault, &archive).unwrap_err().code,
        "conflict.state"
    );
    assert_eq!(
        add_alias(&vault, OpId::new(), HANH, "Bảy Chậu", 7)
            .unwrap_err()
            .code,
        "conflict.state"
    );
    set_profile_enabled(&vault, true);
    assert_eq!(get_profile(&vault, HANH).unwrap().title, "Hạnh");
    rename_profile(&vault, OpId::new(), HANH, "Lê Văn Bảy", 8).unwrap();
    assert_eq!(get_profile(&vault, HANH).unwrap().title, "Lê Văn Bảy");
}

fn set_profile_enabled(vault: &Vault, enabled: bool) {
    cfg_module_set(
        vault,
        CfgModuleSetReq {
            op_id: OpId::new(),
            target: ScopeTarget::Story(StoryId(STORY)),
            change: ModuleChange::Feature {
                feature_key: "wiki.prof".into(),
                enabled: enabled.into(),
            },
        },
        6,
    )
    .unwrap();
}

fn names(conn: &Connection, id: Uuid) -> Vec<(String, String)> {
    conn.prepare("SELECT name_role, name_text FROM wiki_names WHERE profile_id = ?1 ORDER BY 1, 2")
        .unwrap()
        .query_map([id.as_bytes()], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

fn events(conn: &Connection, id: Uuid) -> i64 {
    conn.query_row("SELECT count(*) FROM core_events WHERE event_kind = 'wiki.profile_changed' AND object_id = ?1",
        [id.as_bytes()], |row| row.get(0)).unwrap()
}

fn content(conn: &Connection) -> (String, Vec<(String, String)>, String, String, String) {
    conn.query_row(
        "SELECT p.title, t.type_code, s.section_code, a.value
         FROM wiki_profiles p JOIN wiki_profile_types t USING (profile_id)
         JOIN wiki_sections s USING (profile_id)
         JOIN wiki_attributes a USING (profile_id, section_code)
         WHERE p.profile_id = ?1",
        [HANH.as_bytes()],
        |row| {
            Ok((
                row.get(0)?,
                names(conn, HANH),
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
            ))
        },
    )
    .unwrap()
}

fn sync(index: &SearchIndex) {
    run_search_index(index, NonZeroU32::MIN, 20, &AtomicBool::new(false)).unwrap();
}

fn hits(vault: &Vault, text: &str) -> Vec<Uuid> {
    search_query(
        vault,
        SearchQueryReq {
            query: text,
            scope: SearchScope::Context(MAIN),
            limit: NonZeroU32::new(20).unwrap(),
        },
    )
    .unwrap()
    .into_iter()
    .filter(|hit| hit.source_kind == "wiki_profile")
    .map(|hit| hit.source_id)
    .collect()
}

fn wiki_index(vault: &Vault) -> SearchIndex {
    // Kho mẫu chỉ có siêu dữ liệu Doc. Bỏ đầu Doc để N5 không đọc blob không được dựng.
    vault
        .write(
            crate::foundation::n1_vault::storage::DbFile::Workspace,
            |tx| {
                tx.execute("DELETE FROM doc_heads", [])?;
                Ok(())
            },
        )
        .unwrap();
    let mut projectors = SearchProjectors::default();
    projectors.register(WikiSearchProjector).unwrap();
    SearchIndex::bind(vault, projectors).unwrap()
}

#[test]
fn rejects_unknown_type_without_creating_any_rows() {
    // Nghiệm thu P-M18: mã tự đặt phải có trong danh mục tại đúng phạm vi.
    let (directory, vault) = sample_vault();
    let id = OpId::new();
    let req = NewProfile {
        op_id: id,
        scope_id: STORY,
        title: "Alex",
        type_codes: &["test_unknown"],
    };
    assert_eq!(
        create_profile(&vault, &req, 10).unwrap_err().code,
        "input.invalid"
    );
    assert!(vault.read_object(id.0).unwrap().is_none());
    let conn = directory.workspace();
    assert_eq!(events(&conn, id.0), 0);
    conn.execute(
        "INSERT INTO wiki_type_catalog (scope_id, type_code, name) VALUES (?1, 'test_custom', 'Nhãn thử')",
        [STORY.as_bytes()],
    ).unwrap();
    let codes = &["test_custom", "item", "test_custom"];
    let id = create_profile(
        &vault,
        &NewProfile {
            type_codes: codes,
            ..req
        },
        11,
    )
    .unwrap();
    assert_eq!(
        get_profile(&vault, id).unwrap().type_codes,
        ["item", "test_custom"]
    );
    let operation = OpId::new();
    set_profile_types(&vault, operation, id, &["term"], 12).unwrap();
    set_profile_types(&vault, operation, id, &["term"], 12).unwrap();
    assert_eq!(get_profile(&vault, id).unwrap().type_codes, ["term"]);
    assert_eq!(events(&conn, id), 2);
}

#[test]
fn rolls_back_creation_if_its_event_cannot_be_written() {
    // Nghiệm thu P-M18: ép lỗi ngay sau ghi hồ sơ và tên, tại lệnh ghi sự kiện.
    let (directory, vault) = sample_vault();
    let conn = directory.workspace();
    conn.execute_batch(
        "CREATE TRIGGER block_wiki_event BEFORE INSERT ON core_events
         WHEN new.event_kind = 'wiki.profile_changed'
         BEGIN SELECT RAISE(ABORT, 'test Wiki event failure'); END;",
    )
    .unwrap();
    let op = OpId::new();
    let req = NewProfile {
        op_id: op,
        scope_id: STORY,
        title: "Alex",
        type_codes: &["character"],
    };
    let error = create_profile(&vault, &req, 10).unwrap_err();
    assert_eq!(error.code, "db.integrity");
    assert!(
        error
            .detail
            .as_deref()
            .is_some_and(|detail| detail.contains("test Wiki event failure"))
    );
    assert!(vault.read_object(op.0).unwrap().is_none());
    assert!(names(&conn, op.0).is_empty());
    assert_eq!(events(&conn, op.0), 0);
    conn.execute("DROP TRIGGER block_wiki_event", []).unwrap();
    assert_eq!(create_profile(&vault, &req, 11).unwrap(), op.0);
}
