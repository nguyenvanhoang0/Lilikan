//! P-K22 ca 11: lượt gộp có lựa chọn đi theo sao lưu, phục hồi và bản sao của Truyện.
use super::super::{
    definition::{NewDefinition, ValueKind, create_definition},
    lifecycle::{MergeChoice, MergeField, MergePick, merge_previewed, preview_merge, undo_merge},
    section::add_catalog_section,
    value::{AttributeValue, SetAttribute, set_attribute},
};
use super::{bodies::enable, *};

/// «Hạnh» gộp vào «Ông Sáu»: Phe lấy của nguồn, Dấu vết giữ cả hai, Nghề được bổ sung.
fn merged() -> (Fixture, Uuid, Uuid, [Vec<String>; 2]) {
    let f = Fixture::new();
    let story = f.story();
    f.write(|tx| {
        profile(tx, story, H, "Hạnh")?;
        profile(tx, story, Y, "Ông Sáu")
    });
    enable(&f, story);
    super::super::catalog::initialize_scope(&f.vault, story, 2).unwrap();
    let define = |code, name, kind, options: &[&str]| {
        let definition = NewDefinition {
            code,
            name,
            kind,
            unit: None,
            time_varying: false,
            sort: 0,
        };
        create_definition(&f.vault, story, &definition, options, 3).unwrap()
    };
    let sides = define("side", "Phe", ValueKind::Option, &["Ta", "Địch"]);
    define("scar", "Dấu vết", ValueKind::Text, &[]);
    define("job", "Nghề", ValueKind::Text, &[]);
    for profile in [H, Y] {
        add_catalog_section(&f.vault, profile, "overview", 0).unwrap();
    }
    let text = |value: &str| AttributeValue::Text(value.into());
    for (profile_id, attribute_code, position, value) in [
        (H, "side", 0, AttributeValue::Option(sides[0])),
        (Y, "side", 0, AttributeValue::Option(sides[1])),
        (H, "scar", 1, text("cụt ngón út")),
        (Y, "scar", 1, text("sẹo ở cằm")),
        (H, "job", 2, text("Lái đò")),
    ] {
        let request = SetAttribute {
            id: Uuid::new_v4(),
            profile_id,
            section_code: "overview",
            attribute_code,
            position,
            value: &value,
        };
        set_attribute(&f.vault, &request, 4).unwrap();
    }
    let before = [values(&f, story, "Hạnh"), values(&f, story, "Ông Sáu")];
    let pick = |code: &str, pick| MergeChoice {
        field: MergeField::Attribute {
            section_code: "overview".into(),
            attribute_code: code.into(),
        },
        pick,
    };
    let choices = [
        pick("side", MergePick::Source),
        pick("scar", MergePick::Both),
    ];
    let stamp = preview_merge(&f.vault, H, Y, &[]).unwrap().stamp;
    let merge = merge_previewed(&f.vault, OpId::new(), H, Y, &stamp, &choices, 5, &[])
        .unwrap()
        .merge_id;
    assert_eq!(
        values(&f, story, "Ông Sáu"),
        [
            "Dấu vết (từ Hạnh)=\"cụt ngón út\"",
            "Dấu vết=\"sẹo ở cằm\"",
            "Nghề=\"Lái đò\"",
            "Phe=Ta",
        ]
    );
    (f, story, merge, before)
}

/// «Tên trường=giá trị» của hồ sơ, lựa chọn đọc theo tên.
fn values(f: &Fixture, story: Uuid, title: &str) -> Vec<String> {
    f.read(|db| {
        db.prepare(
            "SELECT d.name || '=' || coalesce(o.name, a.value)
             FROM wiki_profiles p JOIN objects ON object_id = p.profile_id
             JOIN wiki_attributes a USING (profile_id)
             JOIN wiki_attribute_defs d
               ON d.scope_id = owner_scope_id AND d.attribute_code = a.attribute_code
             LEFT JOIN wiki_attribute_options o ON o.scope_id = d.scope_id
               AND lower(hex(o.option_id)) = replace(trim(a.value, '\"'), '-', '')
             WHERE owner_scope_id = ?1 AND p.title = ?2 ORDER BY 1",
        )?
        .query_map(params![story.as_bytes(), title], |row| row.get(0))?
        .collect()
    })
}

fn check_undo(f: &Fixture, story: Uuid, merge: Uuid, before: &[Vec<String>; 2]) {
    undo_merge(&f.vault, merge, 20).unwrap();
    assert_eq!(
        [values(f, story, "Hạnh"), values(f, story, "Ông Sáu")],
        *before
    );
}

#[test]
fn a_restored_merge_undoes_in_full() {
    let (source, story, merge, before) = merged();
    let restored = Fixture::restore(&source.capture(story, &WikiCodec), &WikiCodec).unwrap();
    assert_eq!(
        values(&restored, story, "Ông Sáu"),
        values(&source, story, "Ông Sáu")
    );
    check_undo(&restored, story, merge, &before);
}

#[test]
fn a_copied_story_undoes_its_own_merge_and_leaves_the_original_alone() {
    let (f, story, merge, before) = merged();
    let package = f.capture(story, &WikiCodec);
    f.import_job(
        &package,
        Some((story, ImportDecision::Copy)),
        Uuid::new_v4(),
    )
    .unwrap();
    let other = |sql: &str, id: Uuid| {
        f.read(|db| db.query_row(sql, [id.as_bytes()], |row| row.get(0).map(Uuid::from_bytes)))
    };
    let copy = other("SELECT story_id FROM stories WHERE story_id <> ?1", story);
    let copied = other(
        "SELECT merge_id FROM wiki_merges WHERE merge_id <> ?1",
        merge,
    );
    enable(&f, copy);
    let kept = values(&f, story, "Ông Sáu");
    assert_eq!(values(&f, copy, "Ông Sáu"), kept);
    check_undo(&f, copy, copied, &before);
    assert_eq!(values(&f, story, "Ông Sáu"), kept);
    check_undo(&f, story, merge, &before);
}

#[test]
fn importing_the_same_merge_again_changes_nothing() {
    let (f, story, merge, before) = merged();
    let package = f.capture(story, &WikiCodec);
    f.import(&package, None).unwrap();
    assert_eq!(f.count("SELECT count(*) FROM wiki_merges"), 1);
    check_undo(&f, story, merge, &before);
}
