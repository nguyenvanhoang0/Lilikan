use rusqlite::params;
use uuid::Uuid;

use super::{HANH, OTHER_PROFILE, STORY, sample_vault};
use crate::{
    common::id::{OpId, StoryId},
    foundation::{
        n1_vault::storage::Vault,
        n6_framework::configuration::{
            CfgModuleSetReq, ModuleChange, ModuleLevel, ScopeTarget, cfg_module_set,
        },
    },
    modules::m02_wiki::{
        catalog::initialize_scope,
        definition::{
            NewDefinition, ValueKind, create_definition, get_definition, list_selectable_options,
            rename_definition,
        },
        section::{
            ProfileSection, add_catalog_section, create_subsection, list_sections, move_subsection,
            rename_subsection, set_subsection_hidden, suggest_sections,
        },
        value::{AttributeValue, SetAttribute, get_attribute, set_attribute},
    },
};

fn section(vault: &Vault, profile: Uuid, code: &str) -> ProfileSection {
    list_sections(vault, profile, true)
        .unwrap()
        .into_iter()
        .find(|item| item.code == code)
        .unwrap()
}

fn field(vault: &Vault, code: &str, kind: ValueKind, options: &[&str]) -> Vec<Uuid> {
    create_definition(
        vault,
        STORY,
        &NewDefinition {
            code,
            name: code,
            kind,
            unit: None,
            time_varying: false,
            sort: 0,
        },
        options,
        2,
    )
    .unwrap()
}

fn assign(vault: &Vault, profile: Uuid, section: &str, code: &str, value: AttributeValue) -> Uuid {
    let id = Uuid::new_v4();
    set_attribute(
        vault,
        &SetAttribute {
            id,
            profile_id: profile,
            section_code: section,
            attribute_code: code,
            position: 0,
            value: &value,
        },
        3,
    )
    .unwrap();
    id
}

#[test]
fn creates_subsection_of_root_with_generated_code() {
    // Nghiệm thu P-M02 ca 10: cha ở cùng hồ sơ, tên NFD giữ byte gốc.
    let (_directory, vault) = sample_vault();
    initialize_scope(&vault, STORY, 2).unwrap();
    add_catalog_section(&vault, HANH, "abilities", 1).unwrap();
    let code = create_subsection(&vault, HANH, "abilities", "Túi đồ", 2).unwrap();
    let hex = code.strip_prefix("u_").unwrap();
    assert_eq!(hex.len(), 12);
    assert!(
        hex.bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    );
    let before = section(&vault, HANH, &code);
    assert_eq!(before.name.as_deref(), Some("Túi đồ"));
    assert_eq!(before.parent_code.as_deref(), Some("abilities"));
    assert_eq!(before.position, 2);
    assert!(!before.hidden);
    assert!(!before.collapsed);
    rename_subsection(&vault, HANH, &code, "Túi đồ").unwrap();
    assert_eq!(section(&vault, HANH, &code).name.as_deref(), Some("Túi đồ"));
}

#[test]
fn rejects_nested_cross_profile_and_self_parent() {
    // Nghiệm thu P-M02 ca 11: cha phải là mục gốc thuộc đúng hồ sơ.
    let (directory, vault) = sample_vault();
    initialize_scope(&vault, STORY, 2).unwrap();
    add_catalog_section(&vault, OTHER_PROFILE, "abilities", 1).unwrap();
    let child = create_subsection(&vault, HANH, "overview", "Túi đồ", 2).unwrap();
    let before = list_sections(&vault, HANH, true).unwrap();
    for wrong in [child.as_str(), "abilities"] {
        assert_eq!(
            create_subsection(&vault, HANH, wrong, "Con", 3)
                .unwrap_err()
                .code,
            "input.invalid"
        );
        assert_eq!(
            move_subsection(&vault, HANH, &child, wrong)
                .unwrap_err()
                .code,
            "input.invalid"
        );
    }
    assert_eq!(list_sections(&vault, HANH, true).unwrap(), before);
    let error = directory.workspace().execute(
        "UPDATE wiki_sections SET parent_section_code = section_code WHERE profile_id = ?1 AND section_code = ?2",
        params![HANH.as_bytes(), child],
    ).unwrap_err();
    assert_eq!(
        error.sqlite_error().unwrap().extended_code,
        rusqlite::ffi::SQLITE_CONSTRAINT_CHECK
    );
}

#[test]
fn move_is_scoped_by_profile_even_when_section_codes_match() {
    // Nghiệm thu P-M02 ca 12: cùng tên và cùng mã giữa hai hồ sơ, mỗi mục hai giá trị.
    let (directory, vault) = sample_vault();
    initialize_scope(&vault, STORY, 2).unwrap();
    for profile in [HANH, OTHER_PROFILE] {
        add_catalog_section(&vault, profile, "abilities", 1).unwrap();
    }
    let code = create_subsection(&vault, HANH, "overview", "Túi đồ", 1).unwrap();
    let other_code = create_subsection(&vault, OTHER_PROFILE, "overview", "Túi đồ", 1).unwrap();
    directory.workspace().execute(
        "UPDATE wiki_sections SET section_code = ?3 WHERE profile_id = ?1 AND section_code = ?2",
        params![OTHER_PROFILE.as_bytes(), other_code, code],
    ).unwrap();
    field(&vault, "bag", ValueKind::Text, &[]);
    let ids: Vec<_> = [HANH, OTHER_PROFILE]
        .into_iter()
        .flat_map(|profile| {
            ["Bút", "Giấy"].map(|text| {
                assign(
                    &vault,
                    profile,
                    &code,
                    "bag",
                    AttributeValue::Text(text.into()),
                )
            })
        })
        .collect();
    let before: Vec<_> = ids
        .iter()
        .map(|id| get_attribute(&vault, *id).unwrap())
        .collect();
    move_subsection(&vault, HANH, &code, "abilities").unwrap();
    assert_eq!(
        section(&vault, HANH, &code).parent_code.as_deref(),
        Some("abilities")
    );
    assert_eq!(
        section(&vault, OTHER_PROFILE, &code).parent_code.as_deref(),
        Some("overview")
    );
    assert_eq!(
        ids.iter()
            .map(|id| get_attribute(&vault, *id).unwrap())
            .collect::<Vec<_>>(),
        before
    );
}

#[test]
fn hiding_and_showing_subsection_preserves_collapsed_and_values() {
    // Nghiệm thu P-M02 ca 13: độc lập với thu gọn và giữ cả hai giá trị.
    let (directory, vault) = sample_vault();
    let code = create_subsection(&vault, HANH, "overview", "Túi đồ", 1).unwrap();
    field(&vault, "bag", ValueKind::Text, &[]);
    let ids = ["Bút", "Giấy"].map(|text| {
        assign(
            &vault,
            HANH,
            &code,
            "bag",
            AttributeValue::Text(text.into()),
        )
    });
    let before = ids.map(|id| get_attribute(&vault, id).unwrap());
    directory
        .workspace()
        .execute(
            "UPDATE wiki_sections SET collapsed = 1 WHERE profile_id = ?1 AND section_code = ?2",
            params![HANH.as_bytes(), code],
        )
        .unwrap();
    for hidden in [true, false] {
        set_subsection_hidden(&vault, HANH, &code, hidden).unwrap();
        let snapshot = section(&vault, HANH, &code);
        assert!(snapshot.collapsed);
        assert_eq!(snapshot.hidden, hidden);
        assert_eq!(
            list_sections(&vault, HANH, false)
                .unwrap()
                .iter()
                .any(|item| item.code == code),
            !hidden
        );
        assert_eq!(ids.map(|id| get_attribute(&vault, id).unwrap()), before);
    }
}

fn set_module(vault: &Vault, module_code: &str, level: ModuleLevel) {
    cfg_module_set(
        vault,
        CfgModuleSetReq {
            op_id: OpId::new(),
            target: ScopeTarget::Story(StoryId(STORY)),
            change: ModuleChange::Module {
                module_code: module_code.into(),
                level: level.into(),
            },
        },
        5,
    )
    .unwrap();
}

#[test]
fn two_labels_return_exact_suggestions_and_ignore_disabled_features() {
    // Nghiệm thu P-M02 ca 14: N6 cấp các tính năng thật, một mục khớp hai nhãn chỉ trả một lần.
    let (directory, vault) = sample_vault();
    initialize_scope(&vault, STORY, 2).unwrap();
    directory
        .workspace()
        .execute(
            "INSERT INTO wiki_profile_types VALUES (?1, 'creature')",
            [HANH.as_bytes()],
        )
        .unwrap();
    set_module(&vault, "m02_wiki", ModuleLevel::Basic);
    set_module(&vault, "m04_tl", ModuleLevel::Basic);
    set_module(&vault, "m03_rel", ModuleLevel::Basic);
    set_module(&vault, "m07_moc", ModuleLevel::Adv);
    let codes = || {
        suggest_sections(&vault, HANH)
            .unwrap()
            .into_iter()
            .map(|item| item.code)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        codes(),
        [
            "overview",
            "relations",
            "knowledge",
            "trail",
            "sources",
            "status",
            "abilities",
            "personality",
            "habitat",
        ]
    );
    set_module(&vault, "m07_moc", ModuleLevel::Off);
    set_module(&vault, "m03_rel", ModuleLevel::Off);
    assert_eq!(
        codes(),
        [
            "overview",
            "trail",
            "sources",
            "status",
            "abilities",
            "personality",
            "habitat"
        ]
    );
}

#[test]
fn disabling_wiki_and_reinitializing_keeps_every_saved_row() {
    // Nghiệm thu P-M02 ca 18: N6 tắt/bật qua ca dùng thật, dữ liệu M2 giữ nguyên.
    let (directory, vault) = sample_vault();
    initialize_scope(&vault, STORY, 2).unwrap();
    initialize_scope(&vault, Uuid::from_u128(1), 2).unwrap();
    let option = field(&vault, "color", ValueKind::Option, &["Lam"])[0];
    let code = create_subsection(&vault, HANH, "overview", "Túi đồ", 1).unwrap();
    let id = assign(&vault, HANH, &code, "color", AttributeValue::Option(option));
    rename_definition(&vault, STORY, "role", "Vai đã đổi").unwrap();
    let definition = get_definition(&vault, STORY, "role").unwrap();
    let previous = get_attribute(&vault, id).unwrap();
    let sections = list_sections(&vault, HANH, true).unwrap();
    let options = list_selectable_options(&vault, STORY, "color").unwrap();
    set_module(&vault, "m02_wiki", ModuleLevel::Basic);
    let suggestions = suggest_sections(&vault, HANH).unwrap();
    set_module(&vault, "m02_wiki", ModuleLevel::Off);
    assert_eq!(
        suggest_sections(&vault, HANH).unwrap_err().code,
        "module.off"
    );
    assert_eq!(get_attribute(&vault, id).unwrap(), previous);
    assert_eq!(list_sections(&vault, HANH, true).unwrap(), sections);
    drop(vault);
    let vault = directory.open();
    initialize_scope(&vault, STORY, 6).unwrap();
    set_module(&vault, "m02_wiki", ModuleLevel::Basic);
    assert_eq!(get_definition(&vault, STORY, "role").unwrap(), definition);
    assert_eq!(
        get_definition(&vault, Uuid::from_u128(1), "role")
            .unwrap()
            .name,
        "Vai trong dàn"
    );
    assert_eq!(get_attribute(&vault, id).unwrap(), previous);
    assert_eq!(list_sections(&vault, HANH, true).unwrap(), sections);
    assert_eq!(
        list_selectable_options(&vault, STORY, "color").unwrap(),
        options
    );
    assert_eq!(suggest_sections(&vault, HANH).unwrap(), suggestions);
    let conn = directory.workspace();
    for scope in [STORY, Uuid::from_u128(1)] {
        assert_eq!(
            conn.query_row(
                "SELECT count(*) FROM wiki_section_catalog WHERE scope_id = ?1",
                [scope.as_bytes()],
                |row| row.get::<_, i64>(0),
            )
            .unwrap(),
            18
        );
    }
}

// Nghiệm thu P-M81: tên ẩn vẫn giữ chỗ.
#[test]
fn m81_hidden_name() {
    let (_dir, vault) = sample_vault();
    let child = create_subsection(&vault, HANH, "overview", "Nỗi sợ", 0).unwrap();
    set_subsection_hidden(&vault, HANH, &child, true).unwrap();
    assert_eq!(
        create_subsection(&vault, HANH, "overview", " noi so ", 1)
            .unwrap_err()
            .code,
        "conflict.state"
    );
}

// Nghiệm thu P-M81: phát đúng một sự kiện khi thêm mục hai lần.
#[test]
fn m81_events() {
    let (dir, vault) = sample_vault();
    initialize_scope(&vault, STORY, 2).unwrap();
    let conn = dir.workspace();
    let count = || {
        conn.query_row("SELECT count(*) FROM core_events WHERE event_kind='wiki.profile_changed' AND object_id=?",[HANH.as_bytes()],|r|r.get::<_,i64>(0)).unwrap()
    };
    let before = count();
    for _ in 0..2 {
        add_catalog_section(&vault, HANH, "personality", 0).unwrap();
        assert_eq!(count(), before + 1);
    }
}
