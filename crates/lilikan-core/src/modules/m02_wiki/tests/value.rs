use std::num::NonZeroUsize;

use rusqlite::{Connection, params};
use uuid::Uuid;

use super::{HANH, OTHER_PROFILE, PLACE, STORY, sample_vault};
use crate::{
    common::breakpoint::{is_breakpoint, with_breakpoints},
    foundation::n1_vault::storage::Vault,
    modules::m02_wiki::{
        definition::{NewDefinition, ValueKind, create_definition},
        value::{AFTER_VALUE_WRITE, AttributeValue, SetAttribute, get_attribute, set_attribute},
    },
};

const ENEMY: &str = "enemy";
const VALUE_ID: Uuid = Uuid::from_u128(0xb0);
const CHAPTER: Uuid = Uuid::from_u128(0x13);

fn define_reference(vault: &Vault) {
    create_definition(
        vault,
        STORY,
        &NewDefinition {
            code: ENEMY,
            name: "Kẻ thù",
            kind: ValueKind::Ref,
            unit: None,
            time_varying: false,
            sort: 0,
        },
        &[],
        2,
    )
    .unwrap();
}

fn req(value: &AttributeValue) -> SetAttribute<'_> {
    SetAttribute {
        id: VALUE_ID,
        profile_id: HANH,
        section_code: "overview",
        attribute_code: ENEMY,
        position: 0,
        value,
    }
}

fn stored_target_rows(conn: &Connection) -> Vec<(i64, Uuid, String)> {
    let mut stmt = conn.prepare(
        "SELECT position, target_id, target_kind FROM wiki_attribute_refs WHERE attribute_id = ?1 ORDER BY position",
    ).unwrap();
    stmt.query_map([VALUE_ID.as_bytes()], |row| {
        Ok((row.get(0)?, Uuid::from_bytes(row.get(1)?), row.get(2)?))
    })
    .unwrap()
    .collect::<Result<_, _>>()
    .unwrap()
}

fn stored_value_rows(conn: &Connection) -> Vec<(Uuid, String)> {
    let mut stmt = conn
        .prepare("SELECT attribute_id, value FROM wiki_attributes WHERE attribute_code = ?1")
        .unwrap();
    stmt.query_map([ENEMY], |row| {
        Ok((Uuid::from_bytes(row.get(0)?), row.get(1)?))
    })
    .unwrap()
    .collect::<Result<_, _>>()
    .unwrap()
}

#[test]
fn replacing_two_references_with_one_keeps_value_identity_and_empty_json() {
    // Nghiệm thu P-M02 ca 7: hai đích có khóa ngoại cùng loại, còn đúng một hàng giá trị.
    let (directory, vault) = sample_vault();
    define_reference(&vault);
    let conn = directory.workspace();
    for targets in [vec![OTHER_PROFILE, PLACE], vec![PLACE], vec![]] {
        let value = AttributeValue::Ref(targets.clone());
        set_attribute(&vault, &req(&value), 3).unwrap();
        assert_eq!(stored_value_rows(&conn), [(VALUE_ID, "[]".into())]);
        let expected: Vec<_> = (0_i64..)
            .zip(targets)
            .map(|(i, id)| (i, id, "wiki_profile".into()))
            .collect();
        assert_eq!(stored_target_rows(&conn), expected);
        assert_eq!(get_attribute(&vault, VALUE_ID).unwrap().value, value);
    }
}

fn assert_rejects_target(target: Uuid, expected: &str) {
    let (directory, vault) = sample_vault();
    define_reference(&vault);
    let conn = directory.workspace();
    let bad = AttributeValue::Ref(vec![OTHER_PROFILE, target]);
    let (result, visits) = with_breakpoints(&[], || set_attribute(&vault, &req(&bad), 3)).unwrap();
    assert_eq!(result.unwrap_err().code, expected);
    assert!(!visits.contains_key(AFTER_VALUE_WRITE));
    assert!(stored_value_rows(&conn).is_empty());
    assert!(stored_target_rows(&conn).is_empty());

    let old = AttributeValue::Ref(vec![OTHER_PROFILE, PLACE]);
    set_attribute(&vault, &req(&old), 3).unwrap();
    assert_eq!(
        set_attribute(&vault, &req(&bad), 4).unwrap_err().code,
        expected
    );
    assert_eq!(get_attribute(&vault, VALUE_ID).unwrap().value, old);

    // Kiểm trực tiếp khóa ghép, không dựa vào trigger cấm xóa hàng objects.
    let error = conn
        .execute(
            "INSERT INTO wiki_attribute_refs (attribute_id, position, target_id, target_kind)
         VALUES (?1, 2, ?2, 'wiki_profile')",
            params![VALUE_ID.as_bytes(), target.as_bytes()],
        )
        .unwrap_err();
    assert_eq!(
        error.sqlite_error().unwrap().extended_code,
        rusqlite::ffi::SQLITE_CONSTRAINT_FOREIGNKEY
    );
}

#[test]
fn missing_target_is_rejected_before_writing() {
    // Nghiệm thu P-M02 ca 8: thiếu ID, lỗi danh mục trước INSERT.
    assert_rejects_target(Uuid::new_v4(), "notfound.object");
}

#[test]
fn chapter_target_cannot_satisfy_wiki_profile_reference() {
    // Nghiệm thu P-M02 ca 19: có ID Chương thật nhưng không cùng loại.
    assert_rejects_target(CHAPTER, "input.invalid");
}

#[test]
fn breakpoint_rolls_back_create_and_preserves_previous_targets_during_replace() {
    // Nghiệm thu P-M02 ca 9: ngắt trong ca dùng sau ghi hàng giá trị và trước đích.
    let (directory, mut vault) = sample_vault();
    define_reference(&vault);
    let old = AttributeValue::Ref(vec![OTHER_PROFILE, PLACE]);
    let new = AttributeValue::Ref(vec![PLACE]);
    let interrupt = |vault: &Vault, value: &AttributeValue| {
        let (result, visits) = with_breakpoints(&[(AFTER_VALUE_WRITE, NonZeroUsize::MIN)], || {
            set_attribute(vault, &req(value), 4)
        })
        .unwrap();
        assert!(is_breakpoint(&result.unwrap_err(), AFTER_VALUE_WRITE));
        assert_eq!(visits[AFTER_VALUE_WRITE], 1);
    };

    interrupt(&vault, &old);
    drop(vault);
    vault = directory.open();
    assert_eq!(
        get_attribute(&vault, VALUE_ID).unwrap_err().code,
        "notfound.object"
    );
    assert!(stored_target_rows(&directory.workspace()).is_empty());

    set_attribute(&vault, &req(&old), 3).unwrap();
    let before = get_attribute(&vault, VALUE_ID).unwrap();
    let targets_before = stored_target_rows(&directory.workspace());
    interrupt(&vault, &new);
    drop(vault);
    vault = directory.open();
    assert_eq!(get_attribute(&vault, VALUE_ID).unwrap(), before);
    assert_eq!(
        stored_value_rows(&directory.workspace()),
        [(VALUE_ID, "[]".into())]
    );
    assert_eq!(stored_target_rows(&directory.workspace()), targets_before);

    set_attribute(&vault, &req(&new), 4).unwrap();
    assert_eq!(get_attribute(&vault, VALUE_ID).unwrap().value, new);
}

#[test]
fn uses_the_owning_dictionary_when_a_story_shares_a_library_profile() {
    // Chốt TL #199: một mã ở hai phạm vi có thể mang kiểu khác nhau.
    use crate::{
        common::id::{OpId, StoryId},
        foundation::n6_framework::configuration::{
            CfgModuleSetReq, ModuleChange, ScopeTarget, cfg_module_set,
        },
        modules::m02_wiki::definition::rename_definition,
    };

    let (directory, vault) = sample_vault();
    let library = Uuid::from_u128(1);
    let shared = Uuid::new_v4();
    let conn = directory.workspace();
    conn.execute(
        "INSERT INTO objects (object_id, kind, owner_part, owner_scope_id, created_utc_ms, updated_utc_ms)
         VALUES (?1, 'wiki_profile', 'm02_wiki', ?2, 1, 1)",
        params![shared.as_bytes(), library.as_bytes()],
    ).unwrap();
    conn.execute(
        "INSERT INTO wiki_profiles (profile_id, title, created_utc_ms, updated_utc_ms)
         VALUES (?1, 'Hồ sơ dùng chung', 1, 1)",
        [shared.as_bytes()],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO wiki_sections (profile_id, section_code) VALUES (?1, 'overview')",
        [shared.as_bytes()],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO scope_shared_refs VALUES (?1, ?2, 'wiki_profile', 1)",
        params![STORY.as_bytes(), shared.as_bytes()],
    )
    .unwrap();

    let role = NewDefinition {
        code: "role",
        name: "Vai trong dàn",
        kind: ValueKind::Option,
        unit: None,
        time_varying: false,
        sort: 0,
    };
    let option = create_definition(&vault, library, &role, &["Nhân vật chính"], 2).unwrap()[0];
    let choice = AttributeValue::Option(option);
    let shared_value = SetAttribute {
        id: Uuid::new_v4(),
        profile_id: shared,
        section_code: "overview",
        attribute_code: "role",
        position: 0,
        value: &choice,
    };
    set_attribute(&vault, &shared_value, 3).unwrap();

    let text = AttributeValue::Text("Vai trong truyện".into());
    let story_value = SetAttribute {
        id: Uuid::new_v4(),
        profile_id: HANH,
        value: &text,
        ..shared_value
    };
    assert_eq!(
        set_attribute(&vault, &story_value, 3).unwrap_err().code,
        "notfound.object"
    );
    create_definition(
        &vault,
        STORY,
        &NewDefinition {
            kind: ValueKind::Text,
            ..role
        },
        &[],
        3,
    )
    .unwrap();
    set_attribute(&vault, &story_value, 4).unwrap();

    cfg_module_set(
        &vault,
        CfgModuleSetReq {
            op_id: OpId::new(),
            target: ScopeTarget::Story(StoryId(STORY)),
            change: ModuleChange::Feature {
                feature_key: "wiki.prof".into(),
                enabled: false.into(),
            },
        },
        5,
    )
    .unwrap();
    assert_eq!(
        set_attribute(&vault, &story_value, 6).unwrap_err().code,
        "module.off"
    );
    rename_definition(&vault, library, "role", "Vai trong Thư viện").unwrap();
    assert_eq!(get_attribute(&vault, story_value.id).unwrap().value, text);
    let read = get_attribute(&vault, shared_value.id).unwrap();
    assert_eq!(read.value, choice);
    assert_eq!(read.option_name.as_deref(), Some("Nhân vật chính"));
}

#[test]
fn retains_fictional_date_text_in_json() {
    // Chốt TL #199: dữ liệu ngày ở Wiki v0 giữ chuỗi tác giả.
    let (directory, vault) = sample_vault();
    let code = "meeting_date";
    create_definition(
        &vault,
        STORY,
        &NewDefinition {
            code,
            name: "Ngày gặp",
            kind: ValueKind::Date,
            unit: None,
            time_varying: false,
            sort: 0,
        },
        &[],
        2,
    )
    .unwrap();
    let text = "mồng 3 Trăng Lá, năm 12";
    let date = AttributeValue::Date(text.into());
    let req = SetAttribute {
        attribute_code: code,
        ..req(&date)
    };
    set_attribute(&vault, &req, 3).unwrap();
    assert_eq!(get_attribute(&vault, req.id).unwrap().value, date);
    let json: String = directory
        .workspace()
        .query_row(
            "SELECT value FROM wiki_attributes WHERE attribute_id = ?1",
            [req.id.as_bytes()],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(serde_json::from_str::<String>(&json).unwrap(), text);
}
