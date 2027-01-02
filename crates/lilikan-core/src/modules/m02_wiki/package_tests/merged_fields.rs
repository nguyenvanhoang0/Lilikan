//! P-K22 ca 11: lượt gộp có lựa chọn đi theo sao lưu, phục hồi và bản sao của Truyện.
use super::super::{
    definition::{NewDefinition, ValueKind, create_definition},
    lifecycle::{
        MergeChoice, MergeField, MergePick, list_merges, merge_previewed, preview_merge, undo_merge,
    },
    section::add_catalog_section,
    value::{AttributeValue, SetAttribute, WriteAttribute, set_attribute, write_attribute},
};
use super::{
    bodies::enable,
    incoming::{choose, whole},
    *,
};

/// «Hạnh» gộp vào «Ông Sáu»: Phe lấy của nguồn, Dấu vết giữ cả hai, Nghề được bổ sung.
fn merged() -> (Fixture, Uuid, Uuid, [Vec<String>; 2]) {
    let merged = merged_with(MergePick::Source);
    assert_eq!(
        values(&merged.0, merged.1, "Ông Sáu"),
        [
            "Dấu vết (từ Hạnh)=\"cụt ngón út\"",
            "Dấu vết=\"sẹo ở cằm\"",
            "Nghề=\"Lái đò\"",
            "Phe=Ta",
        ]
    );
    merged
}

fn merged_with(side: MergePick) -> (Fixture, Uuid, Uuid, [Vec<String>; 2]) {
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
    let choices = [pick("side", side), pick("scar", MergePick::Both)];
    let stamp = preview_merge(&f.vault, H, Y, &[]).unwrap().stamp;
    let merge = merge_previewed(&f.vault, OpId::new(), H, Y, &stamp, &choices, 5, &[])
        .unwrap()
        .merge_id;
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

/// Hai máy cùng giữ một lượt gộp «Giữ cả hai» ở Phe và Dấu vết.
struct Pair {
    here: Fixture,
    there: Fixture,
    story: Uuid,
    merge: Uuid,
    before: [Vec<String>; 2],
}

/// Một trường của «Ông Sáu» ở máy kia, theo tên: hàng, mã trường, các lựa chọn theo tên.
struct Row {
    id: Uuid,
    code: String,
    options: Vec<(String, Uuid)>,
}

impl Pair {
    fn new() -> Self {
        let (here, story, merge, before) = merged_with(MergePick::Both);
        let there = Fixture::restore(&here.capture(story, &WikiCodec), &WikiCodec).unwrap();
        Self {
            here,
            there,
            story,
            merge,
            before,
        }
    }

    fn row(&self, name: &str) -> Row {
        self.there.read(|db| {
            let (id, code) = db.query_row(
                "SELECT a.attribute_id, a.attribute_code
                 FROM wiki_attributes a JOIN wiki_attribute_defs d USING (attribute_code)
                 WHERE a.profile_id = ?1 AND d.scope_id = ?2 AND d.name = ?3",
                params![Y.as_bytes(), self.story.as_bytes(), name],
                |row| Ok((Uuid::from_bytes(row.get(0)?), row.get::<_, String>(1)?)),
            )?;
            let options = db
                .prepare(
                    "SELECT name, option_id FROM wiki_attribute_options
                     WHERE scope_id = ?1 AND attribute_code = ?2",
                )?
                .query_map(params![self.story.as_bytes(), code], |row| {
                    Ok((row.get(0)?, Uuid::from_bytes(row.get(1)?)))
                })?
                .collect::<rusqlite::Result<_>>()?;
            Ok(Row { id, code, options })
        })
    }

    /// Sửa hay xóa một trường ở máy kia. Trường kiểu chọn nhận tên lựa chọn.
    fn edit(&self, name: &str, value: Option<&str>) {
        let row = self.row(name);
        let value = value.map(
            |value| match row.options.iter().find(|(name, _)| name == value) {
                Some((_, id)) => AttributeValue::Option(*id),
                None => AttributeValue::Text(value.into()),
            },
        );
        let request = WriteAttribute {
            id: row.id,
            profile_id: Y,
            section_code: "overview",
            attribute_code: &row.code,
            position: None,
            exact: false,
            value: value.as_ref(),
        };
        write_attribute(&self.there.vault, OpId::new(), &request, 9).unwrap();
    }

    /// Nhận bản «Ông Sáu» của máy kia.
    fn take(&self) {
        let package = self.there.capture(self.story, &WikiCodec);
        let choices = [(Y, ImportDecision::TakeIncoming)];
        choose(&self.here, &package, &choices, Uuid::new_v4()).unwrap();
        assert_eq!(self.values(), values(&self.there, self.story, "Ông Sáu"));
    }

    fn values(&self) -> Vec<String> {
        values(&self.here, self.story, "Ông Sáu")
    }

    fn can_undo(&self) -> bool {
        list_merges(&self.here.vault, Y).unwrap()[0].can_undo
    }
}

const COPIED_SCAR: &str = "Dấu vết (từ Hạnh)";
const COPIED_SIDE: &str = "Phe (từ Hạnh)";

#[test]
fn taking_an_edit_of_a_merged_field_blocks_undo() {
    for (name, value) in [
        (COPIED_SCAR, Some("cụt ngón áp út")),
        (COPIED_SIDE, Some("Địch")),
        ("Nghề", Some("Chài lưới")),
        (COPIED_SCAR, None),
        (COPIED_SIDE, None),
        ("Nghề", None),
    ] {
        let pair = Pair::new();
        pair.edit(name, value);
        pair.take();
        let state = whole(&pair.here);
        let error = undo_merge(&pair.here.vault, pair.merge, 20).expect_err(name);
        assert_eq!(error.code, "conflict.state", "{name} {value:?}");
        assert_eq!(whole(&pair.here), state, "{name} {value:?}");
        assert!(!pair.can_undo(), "{name} {value:?}");
    }
}

#[test]
fn a_merged_field_edited_and_put_back_by_imports_still_blocks_undo() {
    let pair = Pair::new();
    for value in ["cụt ngón áp út", "cụt ngón út"] {
        pair.edit(COPIED_SCAR, Some(value));
        pair.take();
    }
    assert!(!pair.can_undo());
    let error = undo_merge(&pair.here.vault, pair.merge, 20).unwrap_err();
    assert_eq!(error.code, "conflict.state");
}

#[test]
fn taking_a_profile_whose_merged_fields_are_unchanged_keeps_undo() {
    let mut pair = Pair::new();
    // Máy kia giữ cùng lựa chọn dưới ID khác: bước nạp đưa về ID ở máy này, nên không phải là sửa.
    let side = pair.row(COPIED_SIDE);
    for (_, id) in &side.options {
        let other = Uuid::new_v4();
        pair.there.write(|tx| {
            tx.execute(
                "UPDATE wiki_attribute_options SET option_id = ?2 WHERE option_id = ?1",
                params![id.as_bytes(), other.as_bytes()],
            )?;
            tx.execute(
                "UPDATE wiki_attributes SET value = ?2 WHERE value = ?1",
                params![json!(id).to_string(), json!(other).to_string()],
            )?;
            Ok(())
        });
    }
    // Trường của chính «Ông Sáu» không do lượt gộp chép, nên sửa nó không chặn hoàn tác.
    pair.edit("Dấu vết", Some("sẹo ở trán"));
    pair.take();
    assert!(pair.can_undo());
    for value in &mut pair.before[1] {
        *value = value.replace("sẹo ở cằm", "sẹo ở trán");
    }
    check_undo(&pair.here, pair.story, pair.merge, &pair.before);
}
