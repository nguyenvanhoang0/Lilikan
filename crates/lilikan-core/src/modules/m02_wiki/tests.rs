use std::fs;
use std::path::PathBuf;

use rusqlite::Connection;
use uuid::Uuid;

use crate::{
    common::id::{LibraryId, OpId, StoryId},
    foundation::{
        n1_vault::storage::Vault,
        n6_framework::configuration::{
            CfgModuleSetReq, ModuleChange, ModuleLevel, ScopeTarget, cfg_module_set,
        },
    },
};

mod adoption;
mod catalog;
mod definition;
mod field_suggestions;
mod lifecycle;
mod migration;
mod placement;
mod profile;
mod profile_search;
mod read_model;
mod section;
mod section_body;
mod summary;
mod tags;
mod text_links;
mod value;
mod wiki_reader;

const SAMPLE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/phat-trien/sqlite/du_lieu_mau/workspace.sql"
));
const STORY: Uuid = Uuid::from_u128(0x10);
const HANH: Uuid = Uuid::from_u128(0x21);
const OTHER_PROFILE: Uuid = Uuid::from_u128(0x22);
const PLACE: Uuid = Uuid::from_u128(0x23);

struct TestDirectory(PathBuf);

impl TestDirectory {
    fn new() -> Self {
        Self(std::env::temp_dir().join(format!("lilikan-wiki-{}", Uuid::new_v4())))
    }

    fn open(&self) -> Vault {
        Vault::open(&self.0).unwrap()
    }

    fn workspace(&self) -> Connection {
        let conn = Connection::open(self.0.join("workspace.sqlite3")).unwrap();
        conn.pragma_update(None, "foreign_keys", true).unwrap();
        conn
    }
}

impl Drop for TestDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn sample_vault() -> (TestDirectory, Vault) {
    let directory = TestDirectory::new();
    let vault = directory.open();
    let conn = directory.workspace();
    conn.execute_batch(SAMPLE).unwrap();
    // Bỏ khả năng N4 trong kho mẫu để ca Wiki có thể mở lại ở chế độ ghi.
    conn.execute(
        "DELETE FROM vault_capabilities WHERE capability_key = 'n4.route_merge'",
        [],
    )
    .unwrap();
    for profile in [HANH, OTHER_PROFILE, PLACE] {
        conn.execute(
            "INSERT INTO wiki_sections (profile_id, section_code) VALUES (?1, 'overview')",
            [profile.as_bytes()],
        )
        .unwrap();
    }
    drop(conn);
    set_wiki_level(
        &vault,
        ScopeTarget::Library(LibraryId(Uuid::from_u128(1))),
        ModuleLevel::Basic,
    );
    set_wiki_level(
        &vault,
        ScopeTarget::Story(StoryId(STORY)),
        ModuleLevel::Basic,
    );
    (directory, vault)
}

/// Bỏ loại của hồ sơ mẫu để gộp được nó với hồ sơ loại khác, từ khi P-G32 chặn cặp khác loại.
fn clear_types(directory: &TestDirectory, profile: Uuid) {
    directory
        .workspace()
        .execute(
            "DELETE FROM wiki_profile_types WHERE profile_id = ?1",
            [profile.as_bytes()],
        )
        .unwrap();
}

pub(super) fn set_wiki_level(vault: &Vault, target: ScopeTarget, level: ModuleLevel) {
    cfg_module_set(
        vault,
        CfgModuleSetReq {
            op_id: OpId::new(),
            target,
            change: ModuleChange::Module {
                module_code: "m02_wiki".into(),
                level: level.into(),
            },
        },
        5,
    )
    .unwrap();
}

#[test]
fn wiki_off_rejects_subsection_creation_and_reference_replacement() {
    // Nghiệm thu P-M02 ca 18, B1 vòng 1: thử ghi sau Off, rồi bật lại để kiểm hai hàng đích.
    use crate::modules::m02_wiki::{
        catalog::initialize_scope,
        definition::{NewDefinition, ValueKind, create_definition},
        section::{add_catalog_section, create_subsection, list_sections},
        value::{AttributeValue, SetAttribute, get_attribute, set_attribute},
    };

    let (directory, vault) = sample_vault();
    let story = ScopeTarget::Story(StoryId(STORY));
    initialize_scope(&vault, STORY, 2).unwrap();
    add_catalog_section(&vault, HANH, "abilities", 1).unwrap();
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
        2,
    )
    .unwrap();
    let one = AttributeValue::Ref(vec![OTHER_PROFILE]);
    let two = AttributeValue::Ref(vec![OTHER_PROFILE, PLACE]);
    let req = SetAttribute {
        id: Uuid::new_v4(),
        profile_id: HANH,
        section_code: "abilities",
        attribute_code: "enemy",
        position: 0,
        value: &one,
    };
    set_attribute(&vault, &req, 3).unwrap();
    let previous = get_attribute(&vault, req.id).unwrap();
    let sections = list_sections(&vault, HANH, true).unwrap();
    assert_eq!(sections.len(), 2);

    set_wiki_level(&vault, story, ModuleLevel::Off);
    let create = create_subsection(&vault, HANH, "abilities", "Túi đồ", 2);
    let replacement = SetAttribute { value: &two, ..req };
    let update = set_attribute(&vault, &replacement, 4);
    assert_eq!(
        (
            create.err().map(|error| error.code),
            update.err().map(|error| error.code)
        ),
        (Some("module.off".into()), Some("module.off".into()))
    );
    drop(vault);
    let vault = directory.open();
    set_wiki_level(&vault, story, ModuleLevel::Basic);
    assert_eq!(list_sections(&vault, HANH, true).unwrap(), sections);
    assert_eq!(get_attribute(&vault, req.id).unwrap(), previous);
    assert_eq!(
        directory
            .workspace()
            .query_row(
                "SELECT count(*) FROM wiki_attribute_refs WHERE attribute_id = ?1",
                [req.id.as_bytes()],
                |row| row.get::<_, i64>(0),
            )
            .unwrap(),
        1
    );

    create_subsection(&vault, HANH, "abilities", "Túi đồ", 2).unwrap();
    set_attribute(&vault, &replacement, 4).unwrap();
    assert_eq!(list_sections(&vault, HANH, true).unwrap().len(), 3);
    assert_eq!(get_attribute(&vault, req.id).unwrap().value, two);
}

#[test]
fn wiki_off_rejects_all_other_author_writes_and_allows_initialization() {
    // Ca kề B1: chốt dùng cho mọi đường ghi của tác giả, còn khởi tạo vẫn nạp dữ liệu.
    use crate::modules::m02_wiki::{
        catalog::initialize_scope,
        definition::{
            NewDefinition, ValueKind, add_option, change_definition_kind, create_definition,
            get_definition, rename_definition, rename_option, set_definition_hidden,
            set_option_hidden,
        },
        section::{
            add_catalog_section, create_subsection, move_subsection, rename_subsection,
            set_subsection_hidden,
        },
    };

    let (directory, vault) = sample_vault();
    initialize_scope(&vault, STORY, 2).unwrap();
    add_catalog_section(&vault, HANH, "abilities", 1).unwrap();
    let child = create_subsection(&vault, HANH, "overview", "Túi đồ", 2).unwrap();
    let draft = NewDefinition {
        code: "color",
        name: "Màu",
        kind: ValueKind::Option,
        unit: None,
        time_varying: false,
        sort: 0,
    };
    let option = create_definition(&vault, STORY, &draft, &["Lam"], 2).unwrap()[0];

    set_wiki_level(&vault, ScopeTarget::Story(StoryId(STORY)), ModuleLevel::Off);
    let conn = directory.workspace();
    let version = || {
        conn.query_row("PRAGMA data_version", [], |row| row.get::<_, i64>(0))
            .unwrap()
    };
    let before = version();
    let writes = [
        (
            "add_catalog_section",
            add_catalog_section(&vault, HANH, "sources", 3),
        ),
        (
            "move_subsection",
            move_subsection(&vault, HANH, &child, "abilities"),
        ),
        (
            "rename_subsection",
            rename_subsection(&vault, HANH, &child, "Tên mới"),
        ),
        (
            "set_subsection_hidden",
            set_subsection_hidden(&vault, HANH, &child, true),
        ),
        (
            "create_definition",
            create_definition(
                &vault,
                STORY,
                &NewDefinition {
                    code: "color_extra",
                    ..draft
                },
                &[],
                3,
            )
            .map(drop),
        ),
        (
            "rename_definition",
            rename_definition(&vault, STORY, "color", "Đổi màu"),
        ),
        (
            "set_definition_hidden",
            set_definition_hidden(&vault, STORY, "color", true),
        ),
        (
            "change_definition_kind",
            change_definition_kind(&vault, STORY, "color", ValueKind::Text),
        ),
        (
            "add_option",
            add_option(&vault, STORY, "color", "Chàm", 1).map(drop),
        ),
        ("rename_option", rename_option(&vault, option, "Chàm")),
        ("set_option_hidden", set_option_hidden(&vault, option, true)),
    ];
    for (name, result) in writes {
        let error = result.expect_err(name);
        assert_eq!(error.code, "module.off", "{name}");
        assert_eq!(error.detail.as_deref(), Some("wiki.prof"), "{name}");
    }
    assert_eq!(version(), before);

    let library = Uuid::from_u128(1);
    set_wiki_level(
        &vault,
        ScopeTarget::Library(LibraryId(library)),
        ModuleLevel::Off,
    );
    initialize_scope(&vault, library, 6).unwrap();
    assert_eq!(
        get_definition(&vault, library, "role").unwrap().kind,
        ValueKind::Text
    );
}
mod gender;
