//! Nghiệm thu P-K18 ca 4 đến 8: trường gợi ý theo mục.

use uuid::Uuid;

use super::{HANH, STORY, TestDirectory, sample_vault, set_wiki_level, summary::open_read_only};
use crate::{
    common::{
        error::AppError,
        id::{OpId, StoryId},
    },
    foundation::{
        n1_vault::storage::Vault,
        n6_framework::configuration::{
            CfgModuleSetReq, ModuleChange, ModuleLevel, ScopeTarget, cfg_module_set,
        },
    },
    modules::m02_wiki::{
        catalog::{initialize_missing_scopes, initialize_scope},
        commands::{
            WikiAttributeInput, WikiAttributeSetReq, WikiDefinitionCreateReq,
            WikiDefinitionListReq, WikiDefinitionListRes, wiki_attribute_set,
            wiki_definition_create, wiki_definition_list,
        },
        definition::{
            NewDefinition, ValueKind, create_definition, get_definition, rename_definition,
            set_definition_hidden, set_definition_many,
        },
        profile::{NewProfile, create_profile},
        section::add_catalog_section,
    },
};

const LIBRARY: Uuid = Uuid::from_u128(1);
const STORY_TARGET: ScopeTarget = ScopeTarget::Story(StoryId(STORY));

/// Bảng của phiếu, trừ mục Vị trí và địa lý.
const BASIC: [(&str, &[(&str, &str)]); 11] = [
    ("overview", &[("birth_date", "Ngày sinh"), ("age", "Tuổi")]),
    ("sources", &[("open_question", "Vấn đề mở")]),
    (
        "status",
        &[
            ("appearance", "Ngoại hình"),
            ("health", "Sức khỏe"),
            ("existence", "Tồn tại"),
        ],
    ),
    (
        "abilities",
        &[
            ("occupation", "Nghề"),
            ("limits", "Giới hạn"),
            ("skills", "Năng lực và kỹ năng"),
            ("belongings", "Đồ mang theo"),
        ],
    ),
    (
        "personality",
        &[
            ("traits", "Tính cách"),
            ("voice", "Giọng nói"),
            ("desire", "Ham muốn"),
            ("fear", "Nỗi sợ"),
        ],
    ),
    (
        "habitat",
        &[
            ("habitat", "Môi trường sống"),
            ("behavior", "Tập tính"),
            ("diet", "Thức ăn"),
        ],
    ),
    (
        "properties",
        &[
            ("material", "Chất liệu và hình dạng"),
            ("purpose", "Công dụng"),
            ("usage_condition", "Điều kiện dùng"),
        ],
    ),
    ("governance", &[("population", "Dân cư")]),
    (
        "goals_rules",
        &[("goal", "Mục tiêu"), ("internal_rule", "Quy tắc nội bộ")],
    ),
    (
        "definition",
        &[("meaning", "Định nghĩa"), ("example", "Ví dụ trong truyện")],
    ),
    (
        "system_rules",
        &[
            ("rule", "Quy tắc"),
            ("cost", "Giới hạn và cái giá"),
            ("exception", "Ngoại lệ"),
        ],
    ),
];

fn vault() -> (TestDirectory, Vault) {
    let (directory, vault) = sample_vault();
    for scope in [STORY, LIBRARY] {
        initialize_scope(&vault, scope, 2).unwrap();
    }
    (directory, vault)
}

fn list(vault: &Vault, scope_id: Uuid) -> WikiDefinitionListRes {
    wiki_definition_list(vault, WikiDefinitionListReq { scope_id }).unwrap()
}

fn suggested(vault: &Vault, scope_id: Uuid) -> Vec<String> {
    let suggestions = list(vault, scope_id).suggestions;
    suggestions.into_iter().map(|field| field.code).collect()
}

fn pick_request(scope_id: Uuid, suggestion: &str) -> WikiDefinitionCreateReq {
    WikiDefinitionCreateReq {
        op_id: OpId::new(),
        scope_id,
        suggestion: Some(suggestion.into()),
        name: None,
        kind: None,
        unit: None,
        options: Vec::new(),
    }
}

fn pick(vault: &Vault, scope_id: Uuid, suggestion: &str) -> Result<String, AppError> {
    wiki_definition_create(vault, pick_request(scope_id, suggestion), 30)
        .map(|created| created.attribute_code)
}

fn assign(vault: &Vault, profile_id: Uuid, attribute_code: &str) -> Result<(), AppError> {
    let request = WikiAttributeSetReq {
        op_id: OpId::new(),
        profile_id,
        attribute_id: Uuid::new_v4(),
        section_code: "overview".into(),
        attribute_code: attribute_code.into(),
        position: None,
        value: Some(WikiAttributeInput::Text {
            text: "Khàn, chậm".into(),
        }),
    };
    wiki_attribute_set(vault, request, 31).map(drop)
}

/// Trường tác giả tự đặt.
fn author_field(vault: &Vault, code: &str, name: &str, kind: ValueKind) {
    let definition = NewDefinition {
        code,
        name,
        kind,
        unit: None,
        time_varying: false,
        sort: 5,
    };
    create_definition(vault, STORY, &definition, &[], 3).unwrap();
}

fn set_place_feature(vault: &Vault) {
    cfg_module_set(
        vault,
        CfgModuleSetReq {
            op_id: OpId::new(),
            target: STORY_TARGET,
            change: ModuleChange::Feature {
                feature_key: "wiki.place".into(),
                enabled: true.into(),
            },
        },
        5,
    )
    .unwrap();
}

fn data_version(conn: &rusqlite::Connection) -> i64 {
    conn.query_row("PRAGMA data_version", [], |row| row.get(0))
        .unwrap()
}

#[test]
fn every_section_offers_its_fields() {
    // Nghiệm thu P-K18 ca 4: 28 trường khi «Nơi chốn» tắt, đủ 29 khi bật.
    let (_directory, vault) = vault();
    let read = || -> Vec<_> {
        let suggestions = list(&vault, STORY).suggestions;
        suggestions
            .into_iter()
            .map(|field| (field.section_code, field.code, field.name))
            .collect()
    };
    let row = |section: &str, code: &str, name: &str| {
        (section.to_owned(), code.to_owned(), name.to_owned())
    };
    let mut expected: Vec<_> = BASIC
        .iter()
        .flat_map(|(section, fields)| {
            fields
                .iter()
                .map(move |(code, name)| row(section, code, name))
        })
        .collect();
    assert_eq!(expected.len(), 28);
    assert_eq!(read(), expected);

    set_place_feature(&vault);
    let place = expected
        .iter()
        .position(|field| field.0 == "governance")
        .unwrap();
    expected.insert(place, row("geography", "terrain", "Địa hình và khí hậu"));
    assert_eq!(read(), expected);
}

#[test]
fn a_picked_field_belongs_to_the_owner_of_the_profile() {
    // Nghiệm thu P-K18 ca 5: hồ sơ của Truyện và hồ sơ Dùng chung; chọn lần hai dùng lại trường.
    let (_directory, vault) = vault();
    let shared = create_profile(
        &vault,
        &NewProfile {
            op_id: OpId::new(),
            scope_id: LIBRARY,
            title: "Ông Sáu",
            type_codes: &["character"],
        },
        2,
    )
    .unwrap();
    add_catalog_section(&vault, shared, "overview", 0).unwrap();
    for (scope, profile) in [(STORY, HANH), (LIBRARY, shared)] {
        let before = list(&vault, scope).items.len();
        assert_eq!(pick(&vault, scope, "voice").unwrap(), "voice");
        assert_eq!(pick(&vault, scope, "voice").unwrap(), "voice");
        assign(&vault, profile, "voice").unwrap();

        let after = list(&vault, scope);
        assert_eq!(after.items.len(), before + 1);
        let field = after
            .items
            .iter()
            .find(|item| item.code == "voice")
            .unwrap();
        assert_eq!(field.name, "Giọng nói");
        assert_eq!(field.kind, ValueKind::Text);
        assert!(field.builtin && !field.hidden);
        assert_eq!(field.suggested_section.as_deref(), Some("personality"));
        assert_eq!(after.items.last().unwrap().code, "voice");
        assert!(!suggested(&vault, scope).contains(&"voice".into()));
    }
    // Tác giả đổi tên thì vẫn là trường đó.
    rename_definition(&vault, STORY, "voice", "Cách nói").unwrap();
    assert_eq!(pick(&vault, STORY, "voice").unwrap(), "voice");
    assert!(!suggested(&vault, STORY).contains(&"voice".into()));
}

#[test]
fn an_author_field_with_the_same_name_is_reused() {
    // Nghiệm thu P-K18 ca 6: khác dấu, khác kiểu, và mã được so trước tên.
    let (_directory, vault) = vault();
    author_field(&vault, "u_voice", " Giong noi ", ValueKind::Text);
    author_field(&vault, "u_age", "Tuổi", ValueKind::Number);
    let before = list(&vault, STORY);
    let codes: Vec<_> = before.suggestions.iter().map(|field| &field.code).collect();
    assert_eq!(codes.len(), 26);
    assert!(
        !codes
            .iter()
            .any(|code| ["voice", "age"].contains(&code.as_str()))
    );
    assert_eq!(pick(&vault, STORY, "voice").unwrap(), "u_voice");
    assert_eq!(pick(&vault, STORY, "age").unwrap(), "u_age");
    assert_eq!(list(&vault, STORY).items.len(), before.items.len());
    let reused = get_definition(&vault, STORY, "u_age").unwrap();
    assert_eq!((reused.kind, reused.builtin), (ValueKind::Number, false));

    // Cả trường mã `voice` lẫn trường tự đặt cùng tên, như khi nhập gói.
    author_field(&vault, "voice", "Chất giọng", ValueKind::Text);
    assert_eq!(pick(&vault, STORY, "voice").unwrap(), "voice");
}

#[test]
fn a_hidden_field_is_neither_offered_nor_shown_again() {
    // Nghiệm thu P-K18 ca 6: trường ẩn do gợi ý tạo ra và trường ẩn của tác giả.
    let (_directory, vault) = vault();
    pick(&vault, STORY, "fear").unwrap();
    author_field(&vault, "u_voice", "Giọng nói", ValueKind::Text);
    for (code, suggestion) in [("fear", "fear"), ("u_voice", "voice")] {
        set_definition_hidden(&vault, STORY, code, true).unwrap();
        assert!(!suggested(&vault, STORY).contains(&suggestion.into()));
        let error = pick(&vault, STORY, suggestion).unwrap_err();
        assert_eq!(error.code, "conflict.state");
        assert_eq!(error.detail.as_deref(), Some(code));
        assert!(get_definition(&vault, STORY, code).unwrap().hidden);
    }
    // Còn một trường cùng tên đang hiện thì dùng trường đó.
    rename_definition(&vault, STORY, "role", "Giọng nói").unwrap();
    assert_eq!(pick(&vault, STORY, "voice").unwrap(), "role");
}

#[test]
fn opening_an_existing_story_offers_fields_without_writing() {
    // Nghiệm thu P-K18 ca 7: Truyện đã đủ mặc định thì không ghi thêm gì khi mở kho và khi đọc.
    let (directory, vault) = vault();
    initialize_missing_scopes(&vault, 3).unwrap();
    let conn = directory.workspace();
    let before = data_version(&conn);
    assert_eq!(initialize_missing_scopes(&vault, 4).unwrap(), 0);
    assert_eq!(suggested(&vault, STORY).len(), 28);
    assert_eq!(data_version(&conn), before);
    let codes: Vec<_> = list(&vault, STORY)
        .items
        .into_iter()
        .map(|item| item.code)
        .collect();
    assert_eq!(codes, ["role", "gender"]);
}

#[test]
fn a_request_is_either_a_suggestion_or_an_author_field() {
    // Nghiệm thu P-K18, Hợp đồng «Chọn gợi ý».
    let (directory, vault) = vault();
    let conn = directory.workspace();
    let before = data_version(&conn);
    let plain = || WikiDefinitionCreateReq {
        suggestion: None,
        ..pick_request(STORY, "")
    };
    let cases = [
        ("name", plain()),
        (
            "kind",
            WikiDefinitionCreateReq {
                name: Some("Biệt tài".into()),
                ..plain()
            },
        ),
        ("suggestion", pick_request(STORY, "no_such_field")),
        // Vai trong dàn là trường mặc định, không phải gợi ý.
        ("suggestion", pick_request(STORY, "role")),
        (
            "name",
            WikiDefinitionCreateReq {
                name: Some("Giọng nói".into()),
                ..pick_request(STORY, "voice")
            },
        ),
        (
            "kind",
            WikiDefinitionCreateReq {
                kind: Some(ValueKind::Text),
                ..pick_request(STORY, "voice")
            },
        ),
        (
            "unit",
            WikiDefinitionCreateReq {
                unit: Some("tuổi".into()),
                ..pick_request(STORY, "age")
            },
        ),
        (
            "options",
            WikiDefinitionCreateReq {
                options: vec!["Trầm".into()],
                ..pick_request(STORY, "voice")
            },
        ),
    ];
    for (field, request) in cases {
        let error = wiki_definition_create(&vault, request, 30).err().unwrap();
        assert_eq!(error.code, "input.invalid", "{field}");
        assert_eq!(error.fields.unwrap()[0].field, field);
    }
    assert_eq!(data_version(&conn), before);
}

#[test]
fn wiki_off_or_a_read_only_vault_blocks_picking_only() {
    // Nghiệm thu P-K18 ca 8.
    let (directory, vault) = vault();
    let fields = list(&vault, STORY).items.len();
    set_wiki_level(&vault, STORY_TARGET, ModuleLevel::Off);
    let off = list(&vault, STORY);
    assert_eq!((off.items.len(), off.suggestions.len()), (fields, 0));
    assert_eq!(pick(&vault, STORY, "voice").unwrap_err().code, "module.off");
    assert_eq!(suggested(&vault, LIBRARY).len(), 28);
    set_wiki_level(&vault, STORY_TARGET, ModuleLevel::Basic);
    drop(vault);

    let vault = open_read_only(&directory);
    assert_eq!(suggested(&vault, STORY).len(), 28);
    assert_eq!(
        pick(&vault, STORY, "voice").unwrap_err().code,
        "vault.read_only"
    );
}

// Nghiệm thu P-G14: Sức khỏe, Đồ mang theo tạo từ nay bật sẵn «Nhiều điều cùng lúc»; trường khác thì không.
#[test]
fn health_and_belongings_start_with_many_things() {
    let (_directory, vault) = vault();
    for (code, many) in [("health", true), ("belongings", true), ("voice", false)] {
        pick(&vault, STORY, code).unwrap();
        let field = get_definition(&vault, STORY, code).unwrap();
        assert_eq!((field.many, field.builtin), (many, true), "{code}");
    }
    // Chọn lại trường tác giả đã đổi về một giá trị thì giữ lựa chọn đó.
    set_definition_many(&vault, STORY, "health", false).unwrap();
    pick(&vault, STORY, "health").unwrap();
    assert!(!get_definition(&vault, STORY, "health").unwrap().many);
}
