use super::*;
use crate::modules::m02_wiki::{Gender, profile_gender};
use crate::modules::m02_wiki::{catalog::initialize_scope, definition::*, value::*};

fn options(v: &Vault) -> Vec<FieldOption> {
    initialize_scope(v, STORY, 5).unwrap();
    list_selectable_options(v, STORY, "gender").unwrap()
}
fn select(v: &Vault, id: Uuid, pos: i64) -> Uuid {
    let key = Uuid::new_v4();
    set_attribute(
        v,
        &SetAttribute {
            id: key,
            profile_id: HANH,
            section_code: "overview",
            attribute_code: "gender",
            position: pos,
            value: &AttributeValue::Option(id),
        },
        6,
    )
    .unwrap();
    key
}

#[test]
fn gender_reopened() {
    // Nghiệm thu P-M60 ca 1.
    let (d, v) = sample_vault();
    let opts = options(&v);
    assert_eq!(
        opts.iter().map(|o| o.name.as_str()).collect::<Vec<_>>(),
        ["Nam", "Nữ", "Khác"]
    );
    let id = opts[1].id;
    select(&v, id, 0);
    rename_option(&v, id, "Con gái").unwrap();
    drop(v);
    let opened = d.open();
    let c = d.workspace();
    assert_eq!(profile_gender(&c, HANH), Some(Gender::Female));
    assert_eq!(profile_gender(&c, OTHER_PROFILE), None);
    crate::modules::m02_wiki::lifecycle::merge_profiles(
        &opened,
        OpId::new(),
        OTHER_PROFILE,
        HANH,
        7,
    )
    .unwrap();
    assert_eq!(profile_gender(&c, OTHER_PROFILE), Some(Gender::Female));
    assert_eq!(get_label(&c, id), ("Con gái".into(), false));
}

fn get_label(c: &Connection, id: Uuid) -> (String, bool) {
    c.query_row(
        "SELECT name,hidden FROM wiki_attribute_options WHERE option_id=?",
        [id.as_bytes()],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )
    .unwrap()
}

#[test]
fn gender_reseed() {
    // Nghiệm thu P-M60 ca 2.
    let (d, v) = sample_vault();
    let id = options(&v)[1].id;
    rename_option(&v, id, "Con gái").unwrap();
    set_option_hidden(&v, id, true).unwrap();
    assert_eq!(options(&v).len(), 2);
    assert_eq!(get_label(&d.workspace(), id), ("Con gái".into(), true));
    set_option_hidden(&v, id, false).unwrap();
    assert_eq!(options(&v).len(), 3);
}

#[test]
fn gender_custom() {
    // Nghiệm thu P-M60 ca 3.
    let (_d, v) = sample_vault();
    initialize_scope(&v, STORY, 5).unwrap();
    let id = add_option(&v, STORY, "gender", "Rồng cái", 4).unwrap();
    assert_eq!(
        get_attribute(&v, select(&v, id, 0)).unwrap().value,
        AttributeValue::Option(id)
    );
    assert_eq!(profile_gender(&_d.workspace(), HANH), None);
}

#[test]
fn gender_author_text() {
    // Nghiệm thu P-M60 ca 4, hồi quy, xanh trên mã cũ.
    let (_d, v) = sample_vault();
    create_definition(
        &v,
        STORY,
        &NewDefinition {
            code: "gender",
            name: "Riêng",
            kind: ValueKind::Text,
            unit: None,
            time_varying: false,
            sort: 0,
        },
        &[],
        4,
    )
    .unwrap();
    let before = get_definition(&v, STORY, "gender").unwrap();
    assert!(options(&v).is_empty());
    assert_eq!(get_definition(&v, STORY, "gender").unwrap(), before);
    assert_eq!(profile_gender(&_d.workspace(), HANH), None);
}

#[test]
fn gender_changed_kind() {
    // Nghiệm thu P-M60 ca 11.
    let (_d, v) = sample_vault();
    options(&v);
    change_definition_kind(&v, STORY, "gender", ValueKind::Text).unwrap();
    assert!(options(&v).is_empty());
    assert_eq!(
        get_definition(&v, STORY, "gender").unwrap().kind,
        ValueKind::Text
    );
}

#[test]
fn gender_ambiguous() {
    // Nghiệm thu P-M60 ca 12.
    let (_d, v) = sample_vault();
    let opts = options(&v);
    select(&v, opts[0].id, 0);
    select(&v, opts[1].id, 1);
    assert_eq!(profile_gender(&_d.workspace(), HANH), None);
}

#[test]
fn gender_requires_all_selected_codes_to_agree() {
    // Nghiệm thu P-M60 ca 12, quyết định vòng 1, hồi quy xanh trên mã cũ.
    for custom in [true, false] {
        let (d, v) = sample_vault();
        let female = options(&v)[1].id;
        let second = if custom {
            add_option(&v, STORY, "gender", "Rồng cái", 4).unwrap()
        } else {
            female
        };
        let first_id = select(&v, female, 0);
        let second_id = select(&v, second, 1);
        assert_eq!(
            profile_gender(&d.workspace(), HANH),
            (!custom).then_some(Gender::Female)
        );
        for (id, option) in [(first_id, female), (second_id, second)] {
            assert_eq!(
                get_attribute(&v, id).unwrap().value,
                AttributeValue::Option(option)
            );
        }
    }
}
