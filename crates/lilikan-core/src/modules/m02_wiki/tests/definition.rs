use std::collections::HashSet;

use uuid::Uuid;

use super::{HANH, OTHER_PROFILE, PLACE, STORY, TestDirectory, sample_vault};
use crate::foundation::n1_vault::storage::Vault;
use crate::modules::m02_wiki::definition::{
    NewDefinition, ValueKind, add_option, change_definition_kind, create_definition,
    get_definition, list_selectable_options, rename_definition, rename_option,
    set_definition_hidden, set_definition_many, set_option_hidden,
};
use crate::modules::m02_wiki::value::{AttributeValue, SetAttribute, get_attribute, set_attribute};

const COLOR: &str = "color";
const NOW: i64 = 2;

fn color(kind: ValueKind) -> NewDefinition<'static> {
    NewDefinition {
        code: COLOR,
        name: "Sắc",
        kind,
        unit: None,
        time_varying: false,
        sort: 0,
    }
}

fn stored_values(directory: &TestDirectory) -> Vec<(Uuid, String, String)> {
    let conn = directory.workspace();
    let mut stmt = conn.prepare(
        "SELECT attribute_id, attribute_code, value FROM wiki_attributes WHERE attribute_code = ?1 ORDER BY attribute_id",
    ).unwrap();
    stmt.query_map([COLOR], |row| {
        Ok((Uuid::from_bytes(row.get(0)?), row.get(1)?, row.get(2)?))
    })
    .unwrap()
    .collect::<Result<_, _>>()
    .unwrap()
}

fn assign_option(vault: &Vault, profile: Uuid, id: Uuid) {
    set_attribute(
        vault,
        &SetAttribute {
            id: Uuid::new_v4(),
            profile_id: profile,
            section_code: "overview",
            attribute_code: COLOR,
            position: 0,
            value: &AttributeValue::Option(id),
        },
        NOW,
    )
    .unwrap();
}

#[test]
fn creates_one_definition_and_three_stable_options() {
    // Nghiệm thu P-M02 ca 1: 1 định nghĩa và 3 ID khác nhau, đúng thứ tự.
    let (directory, vault) = sample_vault();
    let options = ["Lam", "Lục", "Đỏ"];
    let ids = create_definition(&vault, STORY, &color(ValueKind::Option), &options, NOW).unwrap();
    let available = list_selectable_options(&vault, STORY, COLOR).unwrap();
    assert_eq!(ids.iter().collect::<HashSet<_>>().len(), 3);
    assert_eq!(
        available.iter().map(|option| option.id).collect::<Vec<_>>(),
        ids
    );
    assert_eq!(
        available
            .iter()
            .map(|option| option.name.as_str())
            .collect::<Vec<_>>(),
        options
    );
    assert_eq!(
        get_definition(&vault, STORY, COLOR).unwrap().kind,
        ValueKind::Option
    );
    let conn = directory.workspace();
    assert_eq!(
        conn.query_row("SELECT count(*) FROM wiki_attribute_defs", [], |row| row
            .get::<_, i64>(0))
            .unwrap(),
        1
    );
    assert_eq!(
        conn.query_row("SELECT count(*) FROM wiki_attribute_options", [], |row| row
            .get::<_, i64>(0))
            .unwrap(),
        3
    );
    assert_eq!(
        create_definition(&vault, STORY, &color(ValueKind::Option), &["Khác"], NOW)
            .unwrap_err()
            .code,
        "conflict.state"
    );
    assert_eq!(
        list_selectable_options(&vault, STORY, COLOR).unwrap(),
        available
    );
}

#[test]
fn renames_field_without_rewriting_twelve_values() {
    // Nghiệm thu P-M02 ca 2: nhãn đổi, mã và 12 giá trị giữ từng ID và JSON.
    let (directory, vault) = sample_vault();
    let option =
        create_definition(&vault, STORY, &color(ValueKind::Option), &["Lam"], NOW).unwrap()[0];
    for _ in 0..12 {
        assign_option(&vault, HANH, option);
    }
    let before = stored_values(&directory);
    rename_definition(&vault, STORY, COLOR, "Màu").unwrap();
    let after = get_definition(&vault, STORY, COLOR).unwrap();
    assert_eq!(after.name, "Màu");
    assert_eq!(after.code, COLOR);
    assert_eq!(before.len(), 12);
    assert_eq!(stored_values(&directory), before);
}

#[test]
fn kind_changes_only_while_no_values_in_own_scope() {
    // Nghiệm thu P-M02 ca 3: hai phía điều kiện, kể cả yêu cầu lặp lại đúng kiểu hiện hành.
    let (directory, vault) = sample_vault();
    create_definition(&vault, STORY, &color(ValueKind::Text), &[], NOW).unwrap();
    change_definition_kind(&vault, STORY, COLOR, ValueKind::Option).unwrap();
    let option = add_option(&vault, STORY, COLOR, "Lam", 0).unwrap();
    assign_option(&vault, HANH, option);
    let before = stored_values(&directory);
    let old_definition = get_definition(&vault, STORY, COLOR).unwrap();
    assert_eq!(
        change_definition_kind(&vault, STORY, COLOR, ValueKind::Text)
            .unwrap_err()
            .code,
        "conflict.state"
    );
    change_definition_kind(&vault, STORY, COLOR, ValueKind::Option).unwrap();
    assert_eq!(
        get_definition(&vault, STORY, COLOR).unwrap(),
        old_definition
    );
    assert_eq!(stored_values(&directory), before);
    let library = Uuid::from_u128(1);
    create_definition(&vault, library, &color(ValueKind::Option), &[], NOW).unwrap();
    change_definition_kind(&vault, library, COLOR, ValueKind::Text).unwrap();
    assert_eq!(
        get_definition(&vault, library, COLOR).unwrap().kind,
        ValueKind::Text
    );
}

fn three_choices() -> (
    TestDirectory,
    crate::foundation::n1_vault::storage::Vault,
    Uuid,
) {
    let (directory, vault) = sample_vault();
    let id = create_definition(&vault, STORY, &color(ValueKind::Option), &["Lam"], NOW).unwrap()[0];
    for profile in [HANH, OTHER_PROFILE, PLACE] {
        assign_option(&vault, profile, id);
    }
    (directory, vault, id)
}

fn choice_names(directory: &TestDirectory, vault: &Vault) -> Vec<(Uuid, String)> {
    stored_values(directory)
        .iter()
        .map(|(value_id, _, _)| {
            let value = get_attribute(vault, *value_id).unwrap();
            let AttributeValue::Option(id) = value.value else {
                panic!("Expected a stored option");
            };
            (id, value.option_name.unwrap())
        })
        .collect()
}

#[test]
fn option_rename_resolves_all_existing_values_including_hidden_section() {
    // Nghiệm thu P-M02 ca 4: ba hồ sơ, một mục ẩn, một ID và nhãn mới.
    let (directory, vault, id) = three_choices();
    directory
        .workspace()
        .execute(
            "UPDATE wiki_sections SET hidden = 1 WHERE profile_id = ?1",
            [HANH.as_bytes()],
        )
        .unwrap();
    let before = stored_values(&directory);
    rename_option(&vault, id, "Chàm").unwrap();
    assert_eq!(stored_values(&directory), before);
    assert_eq!(
        choice_names(&directory, &vault),
        vec![(id, "Chàm".into()); 3]
    );
}

#[test]
fn hidden_option_disappears_from_choices_and_keeps_existing_label() {
    // Nghiệm thu P-M02 ca 5: ba giá trị đọc được khi ẩn và chọn lại được khi hiện.
    let (directory, vault, id) = three_choices();
    let before = stored_values(&directory);
    for hidden in [true, false] {
        set_option_hidden(&vault, id, hidden).unwrap();
        assert_eq!(
            choice_names(&directory, &vault),
            vec![(id, "Lam".into()); 3]
        );
        let available = list_selectable_options(&vault, STORY, COLOR).unwrap();
        assert_eq!(available.len(), usize::from(!hidden));
        if !hidden {
            assert_eq!(available[0].id, id);
        }
    }
    assert_eq!(stored_values(&directory), before);
}

#[test]
fn hides_and_restores_definition_without_deletion() {
    // Nghiệm thu P-M02 ca 6: không có ca dùng xóa là hồi quy xanh trên mã cũ.
    // Đường ẩn/hiện mới phải vẫn đọc được định nghĩa, ID tùy chọn và ba giá trị.
    let (directory, vault, id) = three_choices();
    let before = stored_values(&directory);
    for hidden in [true, false] {
        set_definition_hidden(&vault, STORY, COLOR, hidden).unwrap();
        assert_eq!(get_definition(&vault, STORY, COLOR).unwrap().hidden, hidden);
        assert_eq!(
            choice_names(&directory, &vault),
            vec![(id, "Lam".into()); 3]
        );
        assert_eq!(
            list_selectable_options(&vault, STORY, COLOR).unwrap().len(),
            usize::from(!hidden)
        );
    }
    assert_eq!(stored_values(&directory), before);
}

#[test]
fn value_kind_codes_round_trip_the_owning_catalog() {
    // Nên sửa vòng 1: mã ghi và mã đọc cùng khớp danh mục, kể cả khi danh mục đổi.
    let catalog: toml::Table = toml::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/sqlite/danh_muc_ma.toml"
    )))
    .unwrap();
    let codes: HashSet<_> = catalog["m02"]["attribute"]["value_kind"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| entry.as_str().unwrap())
        .collect();
    assert_eq!(codes.len(), ValueKind::ALL.len());
    assert_eq!(
        codes,
        ValueKind::ALL.map(ValueKind::code).into_iter().collect()
    );
    for kind in ValueKind::ALL {
        assert_eq!(ValueKind::parse(kind.code()).unwrap(), kind);
    }
    assert_eq!(
        ValueKind::parse("unknown").unwrap_err().code,
        "db.integrity"
    );
}

// Nghiệm thu P-M81: trùng tên ngay trong danh sách đầu vào thì bỏ cả trường.
#[test]
fn m81_duplicate_options() {
    let (_dir, vault) = sample_vault();
    let d = color(ValueKind::Option);
    assert_eq!(
        create_definition(&vault, STORY, &d, &["Đỏ", " do "], 1)
            .unwrap_err()
            .code,
        "conflict.state"
    );
    assert!(get_definition(&vault, STORY, d.code).is_err());
}

fn many(vault: &Vault, scope: Uuid, code: &str) -> bool {
    get_definition(vault, scope, code).unwrap().many
}

// Nghiệm thu P-G14: 7 và Hợp đồng «cờ chỉ cho kiểu Chữ, đổi được sau».
#[test]
fn only_text_fields_hold_many_things() {
    let (_directory, vault) = sample_vault();
    let create = |code, name, kind| {
        let definition = NewDefinition {
            code,
            name,
            ..color(kind)
        };
        create_definition(&vault, STORY, &definition, &[], NOW).unwrap();
    };
    create(COLOR, "Sắc", ValueKind::Text);
    create("height", "Chiều cao", ValueKind::Number);
    assert!(!many(&vault, STORY, COLOR));
    for on in [true, true, false, true] {
        set_definition_many(&vault, STORY, COLOR, on).unwrap();
        assert_eq!(many(&vault, STORY, COLOR), on);
    }
    let error = set_definition_many(&vault, STORY, "height", true).unwrap_err();
    assert_eq!(error.code, "input.invalid");
    set_definition_many(&vault, STORY, "height", false).unwrap();
    let error = set_definition_many(&vault, STORY, "nothing", true).unwrap_err();
    assert_eq!(error.code, "notfound.object");

    change_definition_kind(&vault, STORY, COLOR, ValueKind::Number).unwrap();
    assert!(!many(&vault, STORY, COLOR));
}
