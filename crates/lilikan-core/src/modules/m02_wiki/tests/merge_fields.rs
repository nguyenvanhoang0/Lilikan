//! Nghiệm thu P-K22: gộp mang đủ trường, hai bên khác nhau thì tác giả chọn, hoàn tác trả đúng cả hai.

use rusqlite::params;
use serde_json::json;
use uuid::Uuid;

use super::{STORY, TestDirectory, sample_vault};
use crate::{
    common::{error::AppError, id::OpId},
    foundation::n1_vault::{
        archive::ArchiveOperation,
        storage::{DbFile, Vault},
    },
    modules::m02_wiki::{
        catalog::initialize_scope,
        definition::{
            NewDefinition, ValueKind, create_definition, set_definition_hidden, set_definition_many,
        },
        lifecycle::{
            MergeChoice, MergeConflict, MergeField, MergeOutcome, MergePick, MergePreview,
            count_ref_uses, list_merges, merge_previewed, merge_profiles, preview_merge,
            purge_profile, undo_merge,
        },
        profile::{NewProfile, archive_profile, create_profile, set_profile_types},
        read_model::{WikiFieldValue, WikiProfileField, read_page},
        section::{add_catalog_section, create_subsection, set_subsection_hidden},
        summary::set_summary,
        value::{AttributeValue, SetAttribute, WriteAttribute, set_attribute, write_attribute},
    },
};
use MergePick::{Both, Destination, Source};

struct Case {
    directory: TestDirectory,
    vault: Vault,
    /// «Ông lái đò», bị gộp.
    from: Uuid,
    /// «Ông Sáu», giữ lại.
    to: Uuid,
}

fn text(value: &str) -> AttributeValue {
    AttributeValue::Text(value.into())
}

fn age(value: i64) -> AttributeValue {
    AttributeValue::Number(value.into())
}

fn field(code: &str) -> MergeField {
    MergeField::Attribute {
        section_code: "overview".into(),
        attribute_code: code.into(),
    }
}

fn choose(code: &str, pick: MergePick) -> MergeChoice {
    MergeChoice {
        field: field(code),
        pick,
    }
}

fn shown(field: &WikiProfileField) -> String {
    match field.value.as_ref().unwrap() {
        WikiFieldValue::Text { text } => text.clone(),
        WikiFieldValue::Date { date } => date.clone(),
        WikiFieldValue::Number { number } => number.to_string(),
        WikiFieldValue::Option { name, .. } => name.clone(),
        WikiFieldValue::Ref { targets } => targets
            .iter()
            .map(|target| target.title.clone().unwrap())
            .collect::<Vec<_>>()
            .join(", "),
    }
}

impl Case {
    fn new() -> Self {
        let (directory, vault) = sample_vault();
        initialize_scope(&vault, STORY, 2).unwrap();
        let mut case = Self {
            directory,
            vault,
            from: Uuid::nil(),
            to: Uuid::nil(),
        };
        case.from = case.profile("Ông lái đò");
        case.to = case.profile("Ông Sáu");
        for (code, name, kind) in [
            ("age", "Tuổi", ValueKind::Number),
            ("job", "Nghề", ValueKind::Text),
            ("foe", "Kẻ thù", ValueKind::Ref),
        ] {
            case.define(code, name, kind, &[]);
        }
        case
    }

    /// Ca ở Mục tiêu. Trả hàng Nghề của nguồn.
    fn goal() -> (Self, Uuid) {
        let case = Self::new();
        case.set(case.from, "age", 0, &age(61));
        let job = case.set(case.from, "job", 1, &text("Lái đò"));
        case.set(case.to, "age", 0, &age(58));
        (case, job)
    }

    fn profile(&self, title: &str) -> Uuid {
        let request = NewProfile {
            op_id: OpId::new(),
            scope_id: STORY,
            title,
            type_codes: &[],
        };
        let id = create_profile(&self.vault, &request, 3).unwrap();
        add_catalog_section(&self.vault, id, "overview", 0).unwrap();
        id
    }

    fn define(&self, code: &str, name: &str, kind: ValueKind, options: &[&str]) -> Vec<Uuid> {
        let definition = NewDefinition {
            code,
            name,
            kind,
            unit: None,
            time_varying: false,
            sort: 0,
        };
        create_definition(&self.vault, STORY, &definition, options, 3).unwrap()
    }

    fn set(&self, profile: Uuid, code: &str, position: i64, value: &AttributeValue) -> Uuid {
        self.set_in(profile, "overview", code, position, value)
    }

    fn set_in(
        &self,
        profile_id: Uuid,
        section_code: &str,
        attribute_code: &str,
        position: i64,
        value: &AttributeValue,
    ) -> Uuid {
        let id = Uuid::new_v4();
        let request = SetAttribute {
            id,
            profile_id,
            section_code,
            attribute_code,
            position,
            value,
        };
        set_attribute(&self.vault, &request, 4).unwrap();
        id
    }

    fn edit(&self, id: Uuid, profile_id: Uuid, code: &str, value: Option<&AttributeValue>) {
        let request = WriteAttribute {
            id,
            profile_id,
            section_code: "overview",
            attribute_code: code,
            position: None,
            exact: false,
            value,
        };
        write_attribute(&self.vault, OpId::new(), &request, 7).unwrap();
    }

    fn preview(&self) -> MergePreview {
        preview_merge(&self.vault, self.from, self.to, &[]).unwrap()
    }

    fn try_merge(&self, op: OpId, choices: &[MergeChoice]) -> Result<MergeOutcome, AppError> {
        let stamp = self.preview().stamp;
        merge_previewed(&self.vault, op, self.from, self.to, &stamp, choices, 5, &[])
    }

    fn merge(&self, choices: &[MergeChoice]) -> Uuid {
        self.try_merge(OpId::new(), choices).unwrap().merge_id
    }

    /// Mục, tên trường và giá trị trên trang.
    fn page(&self, profile: Uuid) -> Vec<(String, String, String)> {
        let sections = self
            .vault
            .read(DbFile::Workspace, |conn| read_page(conn, STORY, profile))
            .unwrap();
        let rows = sections.iter().flat_map(|section| {
            section.fields.iter().map(|field| {
                let name = field.name.clone().unwrap();
                (section.code.clone(), name, shown(field))
            })
        });
        rows.collect()
    }

    /// Tên trường và giá trị ở mục Tổng quan, bỏ thứ tự.
    fn values(&self, profile: Uuid) -> Vec<(String, String)> {
        let mut rows: Vec<_> = self
            .page(profile)
            .into_iter()
            .map(|(_, name, value)| (name, value))
            .collect();
        rows.sort();
        rows
    }

    fn row(&self, profile: Uuid, code: &str) -> Uuid {
        let sql = "SELECT attribute_id FROM wiki_attributes WHERE profile_id = ?1
                   AND attribute_code = ?2";
        self.directory
            .workspace()
            .query_row(sql, params![profile.as_bytes(), code], |row| row.get(0))
            .map(Uuid::from_bytes)
            .unwrap()
    }

    /// Mọi hàng Wiki trừ nhật ký gộp, để so trước khi gộp và sau khi hoàn tác.
    fn state(&self) -> Vec<String> {
        let conn = self.directory.workspace();
        let mut rows = Vec::new();
        for sql in [
            "SELECT json_array(hex(profile_id), title, summary, hex(cover_asset_id))
             FROM wiki_profiles",
            "SELECT json_array(hex(profile_id), type_code) FROM wiki_profile_types",
            "SELECT json_array(hex(attribute_id), hex(profile_id), section_code, attribute_code,
                               value, position, updated_utc_ms) FROM wiki_attributes",
            "SELECT json_array(hex(attribute_id), position, hex(target_id))
             FROM wiki_attribute_refs",
            "SELECT json_array(attribute_code, name, hidden, many) FROM wiki_attribute_defs",
            "SELECT json_array(hex(option_id), attribute_code, name) FROM wiki_attribute_options",
            "SELECT json_array(hex(profile_id), section_code, name, hidden) FROM wiki_sections",
            "SELECT json_array(hex(from_profile_id)) FROM wiki_redirects",
        ] {
            let mut query = conn.prepare(&format!("{sql} ORDER BY 1")).unwrap();
            let found = query.query_map([], |row| row.get::<_, String>(0)).unwrap();
            rows.extend(found.map(Result::unwrap));
        }
        rows
    }

    fn undo(&self, merge: Uuid) -> Result<(), AppError> {
        undo_merge(&self.vault, merge, 9)
    }

    fn log(&self, column: &str, merge: Uuid) -> serde_json::Value {
        let sql = format!("SELECT {column} FROM wiki_merges WHERE merge_id = ?1");
        let raw: String = self
            .directory
            .workspace()
            .query_row(&sql, [merge.as_bytes()], |row| row.get(0))
            .unwrap();
        serde_json::from_str(&raw).unwrap()
    }
}

fn pairs(rows: &[(&str, &str)]) -> Vec<(String, String)> {
    let mut rows: Vec<_> = rows
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
        .collect();
    rows.sort();
    rows
}

fn code<T>(result: Result<T, AppError>) -> String {
    result.err().expect("call should fail").code
}

#[test]
fn a_field_only_in_the_source_is_added_and_the_author_picks_the_rest() {
    // Ca 1, với cả ba lựa chọn.
    for (pick, expected) in [
        (Source, vec![("Nghề", "Lái đò"), ("Tuổi", "61")]),
        (Destination, vec![("Nghề", "Lái đò"), ("Tuổi", "58")]),
        (
            Both,
            vec![
                ("Nghề", "Lái đò"),
                ("Tuổi", "58"),
                ("Tuổi (từ Ông lái đò)", "61"),
            ],
        ),
    ] {
        let (case, _) = Case::goal();
        let before = case.state();
        let seen = case.preview();
        let [added] = <[_; 1]>::try_from(seen.added).unwrap();
        assert_eq!(
            (added.field, added.name.as_deref()),
            (field("job"), Some("Nghề"))
        );
        let [conflict] = <[MergeConflict; 1]>::try_from(seen.conflicts).unwrap();
        assert_eq!(conflict.field, field("age"));
        assert!(conflict.can_keep_both);
        assert_eq!(seen.fields_left, 1);

        let merge = case.merge(&[choose("age", pick)]);
        assert_eq!(case.values(case.to), pairs(&expected));
        // Bất biến 1: giá trị không được chọn nằm trong nhật ký.
        let dropped = case.log("dropped", merge);
        let lost = match pick {
            Source => json!("58"),
            Destination => json!("61"),
            Both => json!(null),
        };
        assert_eq!(dropped[0]["value"]["json"], lost);
        assert_eq!(
            case.log("field_choices", merge),
            json!({"choices": [choose("age", pick)]})
        );
        assert!(list_merges(&case.vault, case.to).unwrap()[0].can_undo);
        case.undo(merge).unwrap();
        assert_eq!(case.state(), before);
    }
}

#[test]
fn equal_values_are_kept_once_without_asking() {
    // Ca 2: khoảng trắng đầu cuối không tính, ô để trống không phải là một giá trị.
    let case = Case::new();
    case.set(case.from, "job", 0, &text(" Lái đò "));
    case.set(case.from, "age", 1, &age(61));
    case.set(case.to, "job", 0, &text("Lái đò"));
    case.define("note", "Ghi chú", ValueKind::Text, &[]);
    case.set(case.from, "note", 2, &text("  "));
    case.set(case.to, "note", 3, &text("Sợ nước lớn"));
    case.define("home", "Quê", ValueKind::Text, &[]);
    case.set(case.from, "home", 4, &text("Bến Gió"));
    case.set(case.to, "home", 4, &text(""));
    let before = case.state();
    assert_eq!(case.preview().conflicts, []);
    let merge = merge_profiles(&case.vault, OpId::new(), case.from, case.to, 5).unwrap();
    assert_eq!(
        case.values(case.to),
        pairs(&[
            ("Nghề", "Lái đò"),
            ("Tuổi", "61"),
            ("Ghi chú", "Sợ nước lớn"),
            ("Quê", "Bến Gió"),
        ])
    );
    case.undo(merge).unwrap();
    assert_eq!(case.state(), before);
}

#[test]
fn lists_of_profiles_are_joined_without_repeats() {
    // Ca 3 và 8: trỏ tới hồ sơ thứ ba, và trỏ tới chính hồ sơ kia.
    let case = Case::new();
    let [hai, tu] = ["Hai Đò", "Tư Ghe"].map(|title| case.profile(title));
    case.set(case.from, "foe", 0, &AttributeValue::Ref(vec![hai, tu]));
    let kept = case.set(
        case.to,
        "foe",
        0,
        &AttributeValue::Ref(vec![hai, case.from]),
    );
    let before = case.state();
    let seen = case.preview();
    assert_eq!(seen.conflicts, []);
    let content = serde_json::to_value(&seen.added[0].content).unwrap();
    let targets = content["items"][0]["value"]["targets"].as_array().unwrap();
    assert_eq!(targets.len(), 1);
    assert_eq!(targets[0]["title"], "Tư Ghe");

    let done = case.try_merge(OpId::new(), &[]).unwrap();
    assert_eq!(
        case.values(case.to),
        pairs(&[("Kẻ thù", "Hai Đò, Ông Sáu, Tư Ghe")])
    );
    // Trường trỏ về chính nó vào danh sách cần đối chiếu.
    assert_eq!(
        json!(done.needs_review),
        json!([{"kind": "self_field", "id": kept}])
    );
    // Hàng gốc và phần đã nối nói cùng một điều nên chỉ tính một.
    assert_eq!(count_ref_uses(&case.vault, tu).unwrap(), 1);
    case.undo(done.merge_id).unwrap();
    assert_eq!(case.state(), before);
}

#[test]
fn a_field_holding_many_things_keeps_both() {
    // Ca 4b.
    let case = Case::new();
    case.define("health", "Sức khỏe", ValueKind::Text, &[]);
    set_definition_many(&case.vault, STORY, "health", true).unwrap();
    for (position, value) in [(0, "yếu tim"), (1, "mù một mắt")] {
        case.set(case.from, "health", position, &text(value));
    }
    case.set(case.to, "health", 0, &text("mù một mắt"));
    let before = case.state();
    assert_eq!(case.preview().conflicts, []);
    let merge = case.merge(&[]);
    assert_eq!(
        case.values(case.to),
        pairs(&[("Sức khỏe", "mù một mắt"), ("Sức khỏe", "yếu tim")])
    );
    case.undo(merge).unwrap();
    assert_eq!(case.state(), before);
}

#[test]
fn a_missing_choice_is_refused_by_name_and_nothing_is_written() {
    // Ca 5.
    let (case, _) = Case::goal();
    case.define("home", "Quê", ValueKind::Text, &[]);
    case.set(case.from, "home", 5, &text("Bến Gió"));
    case.set(case.to, "home", 5, &text("Bến Lở"));
    let before = case.state();
    let error = case
        .try_merge(OpId::new(), &[choose("age", Source)])
        .unwrap_err();
    assert_eq!(error.code, "input.invalid");
    assert_eq!(
        json!(error.fields),
        json!([{"field": "overview/home", "reason_key": "required"}])
    );
    let extra = [
        choose("age", Source),
        choose("home", Source),
        choose("job", Source),
    ];
    let twice = [
        choose("age", Source),
        choose("home", Source),
        choose("age", Both),
    ];
    for choices in [&extra, &twice] {
        assert_eq!(code(case.try_merge(OpId::new(), choices)), "input.invalid");
    }
    let plain = merge_profiles(&case.vault, OpId::new(), case.from, case.to, 5);
    assert_eq!(code(plain), "input.invalid");
    assert_eq!(case.state(), before);
}

#[test]
fn a_choice_made_on_an_old_preview_is_refused() {
    let (case, _) = Case::goal();
    let stamp = case.preview().stamp;
    // Cờ «nhiều điều» đổi thì trường phải hỏi cũng đổi.
    set_definition_many(&case.vault, STORY, "job", true).unwrap();
    let choices = [choose("age", Source)];
    let stale = merge_previewed(
        &case.vault,
        OpId::new(),
        case.from,
        case.to,
        &stamp,
        &choices,
        5,
        &[],
    );
    assert_eq!(code(stale), "conflict.stale");
}

#[test]
fn the_summary_fills_a_blank_or_waits_for_a_choice() {
    // Ca 6b.
    let write = |case: &Case, profile, text| {
        set_summary(&case.vault, OpId::new(), profile, Some(text), None, 4).unwrap();
    };
    let case = Case::new();
    write(&case, case.from, "Người chèo đò ở Bến Gió");
    let summary = |case: &Case| {
        case.directory
            .workspace()
            .query_row(
                "SELECT summary FROM wiki_profiles WHERE profile_id = ?1",
                [case.to.as_bytes()],
                |row| row.get::<_, Option<String>>(0),
            )
            .unwrap()
    };
    let before = case.state();
    let merge = case.merge(&[]);
    assert_eq!(summary(&case).as_deref(), Some("Người chèo đò ở Bến Gió"));
    case.undo(merge).unwrap();
    assert_eq!(case.state(), before);

    write(&case, case.to, "Ông già ven sông");
    let before = case.state();
    let pick = |pick| {
        [MergeChoice {
            field: MergeField::Summary,
            pick,
        }]
    };
    let refused = case.try_merge(OpId::new(), &[]).unwrap_err();
    assert_eq!(refused.fields.unwrap()[0].field, "summary");
    assert!(!case.preview().conflicts[0].can_keep_both);
    assert_eq!(
        code(case.try_merge(OpId::new(), &pick(Both))),
        "input.invalid"
    );
    for (side, expected) in [
        (Source, "Người chèo đò ở Bến Gió"),
        (Destination, "Ông già ven sông"),
    ] {
        let merge = case.merge(&pick(side));
        assert_eq!(summary(&case).as_deref(), Some(expected));
        case.undo(merge).unwrap();
        assert_eq!(case.state(), before);
    }
    let merge = case.merge(&pick(Source));
    set_summary(
        &case.vault,
        OpId::new(),
        case.to,
        Some("Khác"),
        Some("Người chèo đò ở Bến Gió"),
        6,
    )
    .unwrap();
    assert_eq!(code(case.undo(merge)), "conflict.state");
    assert!(!list_merges(&case.vault, case.to).unwrap()[0].can_undo);
}

#[test]
fn types_are_joined_and_undone() {
    // Ca 6c. Kỹ năng đi theo loại: `tests/profile_merge/preview.rs`.
    let case = Case::new();
    set_profile_types(
        &case.vault,
        OpId::new(),
        case.from,
        &["character", "creature"],
        4,
    )
    .unwrap();
    set_profile_types(&case.vault, OpId::new(), case.to, &["character"], 4).unwrap();
    let before = case.state();
    let merge = case.merge(&[]);
    let types = crate::modules::m02_wiki::profile::get_profile(&case.vault, case.to)
        .unwrap()
        .type_codes;
    assert_eq!(types, ["character", "creature"]);
    case.undo(merge).unwrap();
    assert_eq!(case.state(), before);
}

#[test]
fn fields_of_one_name_and_hidden_fields_get_their_own_place() {
    // Ca 7. Hai trường cùng tên khác mã chỉ có ở gói nhập hoặc sau khi đổi tên.
    let case = Case::new();
    case.define("build", "Vóc dáng", ValueKind::Text, &[]);
    case.define("u_build", "Vóc", ValueKind::Number, &[]);
    case.directory
        .workspace()
        .execute(
            "UPDATE wiki_attribute_defs SET name = 'Vóc dáng' WHERE attribute_code = 'u_build'",
            [],
        )
        .unwrap();
    case.set(case.from, "build", 0, &text("Gầy"));
    case.set(case.to, "u_build", 0, &age(3));
    case.set(case.from, "job", 1, &text("Lái đò"));
    set_definition_hidden(&case.vault, STORY, "job", true).unwrap();
    // Mục nhỏ đang ẩn chỉ có ở nguồn.
    let secret = create_subsection(&case.vault, case.from, "overview", "Bí mật", 0).unwrap();
    case.set_in(case.from, &secret, "age", 0, &age(61));
    set_subsection_hidden(&case.vault, case.from, &secret, true).unwrap();
    let before = case.state();
    let seen = case.preview();
    assert_eq!(seen.conflicts, []);
    let names: Vec<_> = seen.added.iter().map(|a| a.name.as_deref()).collect();
    assert!(names.contains(&Some("Vóc dáng (từ Ông lái đò)")));

    let merge = case.merge(&[]);
    assert_eq!(
        case.values(case.to),
        pairs(&[
            ("Nghề", "Lái đò"),
            ("Tuổi", "61"),
            ("Vóc dáng", "3"),
            ("Vóc dáng (từ Ông lái đò)", "Gầy"),
        ])
    );
    let hidden = format!("\"{secret}\",\"Bí mật\",1]");
    let rows = case.state();
    assert_eq!(rows.iter().filter(|row| row.ends_with(&hidden)).count(), 2);
    case.undo(merge).unwrap();
    assert_eq!(case.state(), before);
}

#[test]
fn keeping_both_copies_the_choices_of_an_option_field_and_numbers_a_taken_name() {
    // Ca 4 và Hợp đồng: trùng tên thì thêm số, trường kiểu chọn chép cả danh sách.
    let case = Case::new();
    let options = case.define("side", "Phe", ValueKind::Option, &["Ta", "Địch"]);
    case.define("taken", "Phe (từ Ông lái đò)", ValueKind::Text, &[]);
    case.set(case.from, "side", 0, &AttributeValue::Option(options[0]));
    case.set(case.to, "side", 0, &AttributeValue::Option(options[1]));
    let before = case.state();
    let merge = case.merge(&[choose("side", Both)]);
    assert_eq!(
        case.values(case.to),
        pairs(&[("Phe", "Địch"), ("Phe (từ Ông lái đò) (2)", "Ta")])
    );
    let copied = case.log("moved_links", merge)["profile"]["created_fields"][0]
        .as_str()
        .unwrap()
        .to_owned();
    // Hồ sơ khác đã dùng trường mới thì hoàn tác để trường lại.
    let option: [u8; 16] = case
        .directory
        .workspace()
        .query_row(
            "SELECT option_id FROM wiki_attribute_options WHERE attribute_code = ?1 AND name = 'Ta'",
            [&copied],
            |row| row.get(0),
        )
        .unwrap();
    let other = case.profile("Hai Đò");
    let used = case.set(
        other,
        &copied,
        0,
        &AttributeValue::Option(Uuid::from_bytes(option)),
    );
    case.undo(merge).unwrap();
    assert_eq!(
        case.values(other),
        pairs(&[("Phe (từ Ông lái đò) (2)", "Ta")])
    );
    assert_eq!(case.values(case.to), pairs(&[("Phe", "Địch")]));
    case.edit(used, other, &copied, None);
    // Lượt gộp sau dùng lại được tên, và không ai dùng thì gỡ sạch.
    let again = case.merge(&[choose("side", Both)]);
    case.undo(again).unwrap();
    let left = case.state();
    assert!(before.iter().all(|row| left.contains(row)));
}

#[test]
fn several_rows_of_one_field_keep_their_order() {
    let jobs = [
        "Lái đò",
        "Chài lưới",
        "Đan lát",
        "Thợ mộc",
        "Gác cổng",
        "Bốc vác",
    ];
    for pick in [Source, Both] {
        let case = Case::new();
        for (position, job) in (0..).zip(jobs) {
            case.set(case.from, "job", position, &text(job));
        }
        case.set(case.to, "job", 0, &text("Dạy học"));
        let before = case.state();
        let merge = case.merge(&[choose("job", pick)]);
        let shown = case.page(case.to).into_iter().map(|(_, _, value)| value);
        let copied = shown.filter(|value| value != "Dạy học");
        assert_eq!(copied.collect::<Vec<_>>(), jobs, "{pick:?}");
        case.undo(merge).unwrap();
        let left = case.state();
        assert!(before.iter().all(|row| left.contains(row)), "{pick:?}");
    }
}

#[test]
fn a_field_changed_after_the_merge_blocks_undo() {
    // Bất biến 2.
    for remove in [false, true] {
        let (case, _) = Case::goal();
        let merge = case.merge(&[choose("age", Source)]);
        let job = case.row(case.to, "job");
        let value = text("Chèo đò");
        case.edit(job, case.to, "job", (!remove).then_some(&value));
        let changed = case.state();
        assert!(!list_merges(&case.vault, case.to).unwrap()[0].can_undo);
        assert_eq!(code(case.undo(merge)), "conflict.state");
        assert_eq!(case.state(), changed);
    }
    // Trường lượt gộp không đụng thì sửa thoải mái.
    let (case, _) = Case::goal();
    let merge = case.merge(&[choose("age", Destination)]);
    case.edit(case.row(case.to, "age"), case.to, "age", Some(&age(59)));
    case.undo(merge).unwrap();
    assert_eq!(case.values(case.to), pairs(&[("Tuổi", "59")]));
}

#[test]
fn chained_merges_undo_from_the_last() {
    // Ca 9.
    let (case, _) = Case::goal();
    let before = case.state();
    let first = case.merge(&[choose("age", Both)]);
    let middle = case.state();
    let last_profile = case.profile("Sáu lái đò");
    let chained = Case {
        from: case.to,
        to: last_profile,
        directory: TestDirectory::new(),
        vault: case.vault.clone(),
    };
    let start = case.state();
    let second = chained.merge(&[]);
    assert_eq!(
        case.values(last_profile),
        pairs(&[
            ("Nghề", "Lái đò"),
            ("Tuổi", "58"),
            ("Tuổi (từ Ông lái đò)", "61"),
        ])
    );
    assert_eq!(code(case.undo(first)), "conflict.state");
    case.undo(second).unwrap();
    assert_eq!(case.state(), start);
    case.undo(first).unwrap();
    let left = case.state();
    assert!(before.iter().all(|row| left.contains(row)));
    assert!(middle.len() > before.len());
}

#[test]
fn references_follow_merges_of_their_target() {
    // Ca 8: hồ sơ được trỏ tới cũng bị gộp, trước và sau lượt này; hoàn tác theo thứ tự nào cũng đúng.
    let case = Case::new();
    let [hai, tu] = ["Hai Đò", "Tư Ghe"].map(|title| case.profile(title));
    case.set(case.from, "foe", 0, &AttributeValue::Ref(vec![hai]));
    let foes = |expected: &str| {
        assert_eq!(case.values(case.to), pairs(&[("Kẻ thù", expected)]));
    };
    let target = || merge_profiles(&case.vault, OpId::new(), hai, tu, 5).unwrap();
    let start = case.state();

    let earlier = target();
    let merge = case.merge(&[]);
    foes("Tư Ghe");
    case.undo(earlier).unwrap();
    foes("Hai Đò");
    case.undo(merge).unwrap();
    assert_eq!(case.state(), start);

    let merge = case.merge(&[]);
    let later = target();
    foes("Tư Ghe");
    case.undo(merge).unwrap();
    case.undo(later).unwrap();
    assert_eq!(case.state(), start);
}

#[test]
fn a_repeated_merge_is_one_merge_and_an_old_log_still_undoes() {
    // Ca 10.
    let (case, _) = Case::goal();
    let op = OpId::new();
    let first = case.try_merge(op, &[choose("age", Source)]).unwrap();
    let state = case.state();
    let again = merge_previewed(&case.vault, op, case.from, case.to, "stamp", &[], 8, &[]).unwrap();
    assert_eq!((again, case.state()), (first, state));

    // Nhật ký trước P-K22: không có `profile`, `field_choices` rỗng, trường còn ở nguồn.
    let case = Case::new();
    let merge = case.merge(&[]);
    case.directory
        .workspace()
        .execute(
            "UPDATE wiki_merges SET field_choices = '{}', dropped = '[]',
               moved_links = '{\"wiki_attribute_refs\":[]}'",
            [],
        )
        .unwrap();
    assert!(list_merges(&case.vault, case.to).unwrap()[0].can_undo);
    case.undo(merge).unwrap();
}

#[test]
fn purging_either_side_leaves_no_dropped_value_behind() {
    let (case, _) = Case::goal();
    let merge = case.merge(&[choose("age", Source)]);
    assert_eq!(case.log("dropped", merge).as_array().unwrap().len(), 1);
    let operation = |now| ArchiveOperation {
        op_id: OpId::new(),
        root_object_id: case.to,
        reason: None,
        now,
    };
    archive_profile(&case.vault, &operation(6)).unwrap();
    purge_profile(&case.vault, &operation(7)).unwrap();
    assert_eq!(case.log("dropped", merge), json!([]));
}

#[test]
fn two_hundred_fields_merge() {
    // Miền hỗ trợ.
    let case = Case::new();
    for n in 0..200 {
        let code = format!("f{n}");
        case.define(&code, &format!("Trường {n}"), ValueKind::Text, &[]);
        case.set(case.from, &code, n, &text(&format!("a{n}")));
        if n % 2 == 0 {
            case.set(case.to, &code, n, &text(&format!("b{n}")));
        }
    }
    let before = case.state();
    let seen = case.preview();
    assert_eq!((seen.added.len(), seen.conflicts.len()), (100, 100));
    let picks = [Source, Destination, Both];
    let choices: Vec<_> = seen
        .conflicts
        .into_iter()
        .enumerate()
        .map(|(n, conflict)| MergeChoice {
            field: conflict.field,
            pick: picks[n % 3],
        })
        .collect();
    let merge = case.merge(&choices);
    assert_eq!(case.page(case.to).len(), 233);
    case.undo(merge).unwrap();
    assert_eq!(case.state(), before);
}
