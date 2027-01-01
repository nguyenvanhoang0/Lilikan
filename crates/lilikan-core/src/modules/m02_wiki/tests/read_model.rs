//! Nghiệm thu P-M73: danh sách và trang hồ sơ trả đủ dữ liệu cho giao diện.

use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

use rusqlite::{
    Connection,
    hooks::{AuthAction, AuthContext, Authorization},
    params,
};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{HANH, OTHER_PROFILE, PLACE, STORY, TestDirectory, sample_vault, set_wiki_level};
use crate::{
    common::id::{OpId, StoryId},
    foundation::{
        n1_vault::{archive::ArchiveOperation, storage::Vault},
        n6_framework::configuration::{ModuleLevel, ScopeTarget},
    },
    modules::m02_wiki::{
        catalog::initialize_scope,
        commands::{
            WikiProfileGetReq, WikiProfileListReq, read_profile_list, wiki_profile_get,
            wiki_profile_list,
        },
        definition::{
            NewDefinition, ValueKind, create_definition, rename_option, set_definition_hidden,
            set_option_hidden,
        },
        lifecycle::{merge_profiles, purge_profile, undo_merge},
        profile::{NewProfile, add_alias, archive_profile, create_profile},
        scope::reference_profile,
        section::{add_catalog_section, create_subsection, set_subsection_hidden},
        value::{AttributeValue, SetAttribute, set_attribute},
    },
};

const LIBRARY: Uuid = Uuid::from_u128(1);
const ELDER: Uuid = Uuid::from_u128(0x201);
const FERRYMAN: Uuid = Uuid::from_u128(0x202);
const THIRD: Uuid = Uuid::from_u128(0x203);

fn vault() -> (TestDirectory, Vault) {
    let (directory, vault) = sample_vault();
    initialize_scope(&vault, STORY, 2).unwrap();
    (directory, vault)
}

fn create(vault: &Vault, scope_id: Uuid, id: Uuid, title: &str) {
    let request = NewProfile {
        op_id: OpId(id),
        scope_id,
        title,
        type_codes: &["character"],
    };
    create_profile(vault, &request, 10).unwrap();
}

fn define(
    vault: &Vault,
    code: &str,
    kind: ValueKind,
    unit: Option<&str>,
    options: &[&str],
) -> Vec<Uuid> {
    let definition = NewDefinition {
        code,
        name: &format!("Trường {code}"),
        kind,
        unit,
        time_varying: false,
        sort: 0,
    };
    create_definition(vault, STORY, &definition, options, 2).unwrap()
}

fn assign(vault: &Vault, section: &str, code: &str, position: i64, value: &AttributeValue) -> Uuid {
    let id = Uuid::new_v4();
    let request = SetAttribute {
        id,
        profile_id: HANH,
        section_code: section,
        attribute_code: code,
        position,
        value,
    };
    set_attribute(vault, &request, 20).unwrap();
    id
}

fn text(value: &str) -> AttributeValue {
    AttributeValue::Text(value.into())
}

fn request(scope_id: Uuid) -> WikiProfileListReq {
    WikiProfileListReq {
        scope_id: Some(scope_id),
        volume_id: None,
        types: None,
        after: None,
        limit: None,
    }
}

fn list(vault: &Vault, scope_id: Uuid) -> Value {
    json!(wiki_profile_list(vault, request(scope_id)).unwrap())
}

fn get(vault: &Vault, id: Uuid) -> Value {
    json!(wiki_profile_get(vault, WikiProfileGetReq { profile_id: id }).unwrap())
}

/// Dòng của hồ sơ trong danh sách, `Null` khi không có.
fn row(vault: &Vault, scope_id: Uuid, id: Uuid) -> Value {
    find(&list(vault, scope_id)["items"], "id", &id.to_string())
}

fn find(items: &Value, key: &str, wanted: &str) -> Value {
    items
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item[key] == wanted)
        .cloned()
        .unwrap_or_default()
}

fn section(vault: &Vault, code: &str) -> Value {
    find(&get(vault, HANH)["sections"], "code", code)
}

fn field(vault: &Vault, code: &str) -> Value {
    find(&section(vault, "overview")["fields"], "code", code)
}

fn archive(vault: &Vault, id: Uuid) {
    let operation = ArchiveOperation {
        op_id: OpId::new(),
        root_object_id: id,
        reason: None,
        now: 30,
    };
    archive_profile(vault, &operation).unwrap();
}

fn purge(vault: &Vault, id: Uuid) {
    archive(vault, id);
    let operation = ArchiveOperation {
        op_id: OpId::new(),
        root_object_id: id,
        reason: None,
        now: 31,
    };
    purge_profile(vault, &operation).unwrap();
}

#[test]
fn list_and_page_carry_everything_the_author_sees() {
    // Nghiệm thu P-M73 ca 1: đúng ví dụ ở Mục tiêu.
    let (directory, vault) = vault();
    create(&vault, STORY, ELDER, "Ông Sáu bến cũ");
    create(&vault, STORY, FERRYMAN, "Sáu lái đò");
    add_alias(&vault, OpId::new(), ELDER, "chú Sáu", 11).unwrap();
    merge_profiles(&vault, OpId::new(), FERRYMAN, ELDER, 12).unwrap();
    directory
        .workspace()
        .execute(
            "UPDATE wiki_profiles SET summary = 'Người lái đò ở Bến Gió' WHERE profile_id = ?1",
            [ELDER.as_bytes()],
        )
        .unwrap();
    define(&vault, "nature", ValueKind::Text, None, &[]);
    add_catalog_section(&vault, ELDER, "personality", 0).unwrap();
    let attribute = Uuid::new_v4();
    let value = text("Ít nói");
    let request = SetAttribute {
        id: attribute,
        profile_id: ELDER,
        section_code: "personality",
        attribute_code: "nature",
        position: 0,
        value: &value,
    };
    set_attribute(&vault, &request, 40).unwrap();

    assert_eq!(
        row(&vault, STORY, ELDER),
        json!({
            "scope_id": STORY,"story_title":"Mùa gió chướng",
            "id": ELDER, "title": "Ông Sáu bến cũ", "types": ["character"],
            "summary": "Người lái đò ở Bến Gió", "updated_utc_ms": 40, "shared": false,
            "other_names": [
                {"text": "Sáu lái đò", "merged": true},
                {"text": "chú Sáu", "merged": false}
            ],
            "tags": []
        })
    );
    let profile = get(&vault, FERRYMAN);
    assert_eq!(
        profile["other_names"],
        row(&vault, STORY, ELDER)["other_names"]
    );
    assert_eq!(profile["id"], json!(ELDER));
    assert_eq!(
        profile["redirected_from"],
        json!({"id": FERRYMAN, "title": "Sáu lái đò"})
    );
    assert_eq!(profile["summary"], "Người lái đò ở Bến Gió");
    assert_eq!(profile["updated_utc_ms"], 40);
    assert_eq!(profile["shared"], false);
    assert_eq!(profile["type_codes"], json!(["character"]));
    assert_eq!(
        profile["sections"],
        json!([{
            "code": "personality", "name": "Tính cách và động cơ", "parent_code": null,
            "position": 0, "collapsed": false, "hidden": false, "on_page": true,
            "fields": [{
                "attribute_id": attribute, "code": "nature", "name": "Trường nature",
                "kind": "text", "unit": null, "hidden": false, "position": 0,
                "updated_utc_ms": 40, "unreadable": false,
                "value": {"kind": "text", "text": "Ít nói"}
            }]
        }])
    );
    // Mục đã có trên trang vẫn nằm trong gợi ý; giao diện tự lọc.
    assert_eq!(
        find(&profile["suggestions"], "code", "personality")["name"],
        "Tính cách và động cơ"
    );
    assert_eq!(get(&vault, ELDER)["redirected_from"], Value::Null);
}

#[test]
fn new_profile_has_no_content() {
    // Nghiệm thu P-M73 ca 2.
    let (_directory, vault) = vault();
    create(&vault, STORY, ELDER, "Hồ sơ mới");
    let item = row(&vault, STORY, ELDER);
    assert_eq!(item["summary"], Value::Null);
    assert_eq!(item["other_names"], json!([]));
    assert_eq!(item["updated_utc_ms"], 10);
    let profile = get(&vault, ELDER);
    assert_eq!(profile["summary"], Value::Null);
    assert_eq!(profile["sections"], json!([]));
    assert_eq!(profile["updated_utc_ms"], 10);
}

#[test]
fn merged_chain_keeps_every_name_until_undone() {
    // Nghiệm thu P-M73 ca 3, 4.
    let (_directory, vault) = vault();
    for (id, title) in [(ELDER, "A"), (FERRYMAN, "B"), (THIRD, "C")] {
        create(&vault, STORY, id, title);
    }
    merge_profiles(&vault, OpId::new(), ELDER, FERRYMAN, 11).unwrap();
    let second = merge_profiles(&vault, OpId::new(), FERRYMAN, THIRD, 12).unwrap();
    let profile = get(&vault, ELDER);
    assert_eq!(profile["id"], json!(THIRD));
    assert_eq!(
        profile["redirected_from"],
        json!({"id": ELDER, "title": "A"})
    );
    assert_eq!(
        row(&vault, STORY, THIRD)["other_names"],
        json!([{"text": "A", "merged": true}, {"text": "B", "merged": true}])
    );
    assert_eq!(row(&vault, STORY, ELDER), Value::Null);

    undo_merge(&vault, second, 13).unwrap();
    assert_eq!(row(&vault, STORY, THIRD)["other_names"], json!([]));
    assert_eq!(
        row(&vault, STORY, FERRYMAN)["other_names"],
        json!([{"text": "A", "merged": true}])
    );
}

#[test]
fn equal_names_are_listed_once_and_the_title_is_left_out() {
    // Nghiệm thu P-M73 ca 5, kèm tên chưa xác nhận và tên khác hoa thường.
    let (directory, vault) = vault();
    create(&vault, STORY, ELDER, "Sáu");
    create(&vault, STORY, FERRYMAN, "Tư Đò");
    create(&vault, STORY, THIRD, "Sáu");
    for alias in ["Tư Đò", "Lão Sáu"] {
        add_alias(&vault, OpId::new(), ELDER, alias, 11).unwrap();
    }
    let conn = directory.workspace();
    for (name, review) in [
        ("tư đò", "confirmed"),
        ("Chưa duyệt", "pending"),
        ("Bị bỏ", "rejected"),
    ] {
        conn.execute(
            "INSERT INTO wiki_names (name_id, profile_id, language_tag, name_text, name_role, review_code)
             VALUES (?1, ?2, 'vi', ?3, 'nickname', ?4)",
            params![Uuid::new_v4().as_bytes(), ELDER.as_bytes(), name, review],
        )
        .unwrap();
    }
    merge_profiles(&vault, OpId::new(), FERRYMAN, ELDER, 12).unwrap();
    merge_profiles(&vault, OpId::new(), THIRD, ELDER, 13).unwrap();
    assert_eq!(
        row(&vault, STORY, ELDER)["other_names"],
        json!([
            {"text": "Lão Sáu", "merged": false},
            {"text": "Tư Đò", "merged": true},
            {"text": "tư đò", "merged": false}
        ])
    );
}

#[test]
fn library_profile_is_shared_in_both_lists() {
    // Nghiệm thu P-M73 ca 6.
    let (_directory, vault) = vault();
    create(&vault, LIBRARY, ELDER, "Dùng chung");
    reference_profile(&vault, STORY, ELDER, 11).unwrap();
    for scope in [STORY, LIBRARY] {
        assert_eq!(row(&vault, scope, ELDER)["shared"], true);
    }
    assert_eq!(row(&vault, STORY, HANH)["shared"], false);
    assert_eq!(get(&vault, ELDER)["shared"], true);
}

#[test]
fn the_first_page_reports_how_many_profiles_match() {
    // Nghiệm thu P-E73 phần 3: số trên tab Wiki bằng số hàng, không phải số hàng của trang đầu.
    let (_directory, vault) = vault();
    create(&vault, STORY, ELDER, "Ông Sáu");
    create(&vault, LIBRARY, THIRD, "Dùng chung");
    let everywhere = |after: Option<String>| WikiProfileListReq {
        scope_id: None,
        after,
        limit: Some(2),
        ..request(STORY)
    };
    let mut page = wiki_profile_list(&vault, everywhere(None)).unwrap();
    let total = page.total;
    let mut seen = page.items.len();
    while page.next.is_some() {
        page = wiki_profile_list(&vault, everywhere(page.next)).unwrap();
        assert_eq!(page.total, None);
        seen += page.items.len();
    }
    assert!(seen > 2);
    assert_eq!(total, Some(seen));
}

#[test]
fn hidden_and_missing_sections_are_returned_with_flags() {
    // Nghiệm thu P-M73 ca 7: mục con, mục ẩn, trường ẩn, giá trị ở mục không có trên trang.
    let (directory, vault) = vault();
    define(&vault, "note", ValueKind::Text, None, &[]);
    let child = create_subsection(&vault, HANH, "overview", "Túi đồ", 3).unwrap();
    let hidden_value = assign(&vault, &child, "note", 0, &text("Con dao"));
    set_subsection_hidden(&vault, HANH, &child, true).unwrap();
    set_definition_hidden(&vault, STORY, "note", true).unwrap();
    let conn = directory.workspace();
    for (code, attribute) in [("trail", "note"), ("lost_section", "lost_field")] {
        conn.execute(
            "INSERT INTO wiki_attributes VALUES (?1, ?2, ?3, ?4, '\"Còn đây\"', 0, 3)",
            params![Uuid::new_v4().as_bytes(), HANH.as_bytes(), code, attribute],
        )
        .unwrap();
    }

    let sections = get(&vault, HANH)["sections"].clone();
    let order: Vec<_> = sections
        .as_array()
        .unwrap()
        .iter()
        .map(|item| (item["code"].as_str().unwrap(), item["on_page"] == true))
        .collect();
    assert_eq!(
        order,
        [
            ("overview", true),
            (child.as_str(), true),
            ("lost_section", false),
            ("trail", false)
        ]
    );
    let subsection = find(&sections, "code", &child);
    assert_eq!(subsection["name"], "Túi đồ");
    assert_eq!(subsection["parent_code"], "overview");
    assert_eq!(subsection["hidden"], true);
    assert_eq!(subsection["fields"][0]["attribute_id"], json!(hidden_value));
    assert_eq!(subsection["fields"][0]["hidden"], true);
    assert_eq!(subsection["fields"][0]["value"]["text"], "Con dao");
    let trail = find(&sections, "code", "trail");
    assert_eq!(trail["name"], "Hành trình và dấu vết");
    assert_eq!(trail["fields"][0]["value"]["text"], "Còn đây");
    // Không còn định nghĩa thì không biết kiểu để đọc, nhưng hàng vẫn hiện ra.
    let lost = find(&sections, "code", "lost_section");
    assert_eq!(lost["name"], Value::Null);
    assert_eq!(lost["fields"][0]["name"], Value::Null);
    assert_eq!(lost["fields"][0]["kind"], Value::Null);
    assert_eq!(lost["fields"][0]["unreadable"], true);
}

#[test]
fn every_kind_reads_its_value_in_field_order() {
    // Nghiệm thu P-M73 ca 8, kèm giá trị trống.
    let (_directory, vault) = vault();
    let options = define(&vault, "color", ValueKind::Option, None, &["Lam"]);
    define(&vault, "height", ValueKind::Number, Some("cm"), &[]);
    define(&vault, "born", ValueKind::Date, None, &[]);
    define(&vault, "friends", ValueKind::Ref, None, &[]);
    define(&vault, "blank", ValueKind::Text, None, &[]);
    define(&vault, "nobody", ValueKind::Ref, None, &[]);
    let number = AttributeValue::Number(serde_json::from_str("165.5").unwrap());
    assign(
        &vault,
        "overview",
        "friends",
        4,
        &AttributeValue::Ref(vec![PLACE, OTHER_PROFILE]),
    );
    assign(
        &vault,
        "overview",
        "color",
        3,
        &AttributeValue::Option(options[0]),
    );
    assign(&vault, "overview", "height", 1, &number);
    assign(
        &vault,
        "overview",
        "born",
        1,
        &AttributeValue::Date("1990-02-03".into()),
    );
    assign(&vault, "overview", "blank", 5, &text(""));
    assign(
        &vault,
        "overview",
        "nobody",
        6,
        &AttributeValue::Ref(Vec::new()),
    );

    let fields = section(&vault, "overview")["fields"].clone();
    let codes: Vec<_> = fields
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["code"].as_str().unwrap())
        .collect();
    assert_eq!(
        codes,
        [
            "role", "born", "height", "color", "friends", "blank", "nobody"
        ]
    );
    let value = |code| find(&fields, "code", code)["value"].clone();
    assert_eq!(
        value("role"),
        json!({"kind": "text", "text": "nhân vật chính"})
    );
    assert_eq!(value("height"), json!({"kind": "number", "number": 165.5}));
    assert_eq!(find(&fields, "code", "height")["unit"], "cm");
    assert_eq!(value("born"), json!({"kind": "date", "date": "1990-02-03"}));
    assert_eq!(
        value("color"),
        json!({"kind": "option", "id": options[0], "name": "Lam", "hidden": false})
    );
    assert_eq!(
        value("friends"),
        json!({"kind": "ref", "targets": [
            {"id": PLACE, "title": "Bến Gió", "types": ["place"], "archived": false, "purged": false},
            {"id": OTHER_PROFILE, "title": "Ông Sáu", "types": ["character"], "archived": false, "purged": false}
        ]})
    );
    for code in ["blank", "nobody"] {
        assert_eq!(value(code), Value::Null);
        assert_eq!(find(&fields, "code", code)["unreadable"], false);
    }
}

#[test]
fn option_uses_its_current_name_even_when_hidden() {
    // Nghiệm thu P-M73 ca 9.
    let (_directory, vault) = vault();
    let option = define(&vault, "color", ValueKind::Option, None, &["Lam"])[0];
    assign(
        &vault,
        "overview",
        "color",
        1,
        &AttributeValue::Option(option),
    );
    rename_option(&vault, option, "Chàm").unwrap();
    set_option_hidden(&vault, option, true).unwrap();
    assert_eq!(
        field(&vault, "color")["value"],
        json!({"kind": "option", "id": option, "name": "Chàm", "hidden": true})
    );
}

#[test]
fn reference_targets_follow_their_lifecycle() {
    // Nghiệm thu P-M73 ca 10: Lưu trữ, gộp rồi mới trỏ tới ID cũ, xóa vĩnh viễn.
    let (_directory, vault) = vault();
    define(&vault, "friends", ValueKind::Ref, None, &[]);
    for (id, title) in [(ELDER, "Cũ"), (FERRYMAN, "Giữ lại"), (THIRD, "Sẽ xóa")] {
        create(&vault, STORY, id, title);
    }
    merge_profiles(&vault, OpId::new(), ELDER, FERRYMAN, 11).unwrap();
    let targets = AttributeValue::Ref(vec![PLACE, ELDER, THIRD]);
    assign(&vault, "overview", "friends", 1, &targets);
    archive(&vault, PLACE);
    purge(&vault, THIRD);
    let friends = field(&vault, "friends");
    assert_eq!(friends["unreadable"], false);
    assert_eq!(
        friends["value"]["targets"],
        json!([
            {"id": PLACE, "title": "Bến Gió", "types": ["place"], "archived": true, "purged": false},
            {"id": FERRYMAN, "title": "Giữ lại", "types": ["character"], "archived": false, "purged": false},
            {"id": THIRD, "title": null, "types": [], "archived": false, "purged": true}
        ])
    );
}

#[test]
fn broken_values_do_not_hide_the_profile() {
    // Nghiệm thu P-M73 ca 11: sai kiểu JSON, lựa chọn mất, kiểu trường lạ, tham chiếu sai dạng hoặc thành vòng.
    let (directory, vault) = vault();
    let conn = directory.workspace();
    define(&vault, "number", ValueKind::Number, None, &[]);
    define(&vault, "option", ValueKind::Option, None, &["Lam"]);
    define(&vault, "strange", ValueKind::Text, None, &[]);
    define(&vault, "shape", ValueKind::Ref, None, &[]);
    define(&vault, "cycle", ValueKind::Ref, None, &[]);
    for (code, json) in [
        ("number", "{\"sai\":1}"),
        ("option", "\"00000000-0000-0000-0000-0000000000ff\""),
        ("strange", "\"chữ\""),
        ("shape", "[1]"),
    ] {
        conn.execute(
            "INSERT INTO wiki_attributes VALUES (?1, ?2, 'overview', ?3, ?4, 1, 3)",
            params![Uuid::new_v4().as_bytes(), HANH.as_bytes(), code, json],
        )
        .unwrap();
    }
    conn.execute(
        "UPDATE wiki_attribute_defs SET value_kind = 'future' WHERE attribute_code = 'strange'",
        [],
    )
    .unwrap();
    create(&vault, STORY, ELDER, "A");
    create(&vault, STORY, FERRYMAN, "B");
    assign(
        &vault,
        "overview",
        "cycle",
        1,
        &AttributeValue::Ref(vec![FERRYMAN]),
    );
    let merge = merge_profiles(&vault, OpId::new(), ELDER, FERRYMAN, 11).unwrap();
    conn.execute(
        "INSERT INTO wiki_redirects VALUES (?1, ?2, ?3)",
        params![FERRYMAN.as_bytes(), ELDER.as_bytes(), merge.as_bytes()],
    )
    .unwrap();

    for code in ["number", "option", "strange", "shape", "cycle"] {
        let broken = field(&vault, code);
        assert_eq!(broken["unreadable"], true, "{code}");
        assert_eq!(broken["value"], Value::Null, "{code}");
    }
    assert_eq!(field(&vault, "strange")["kind"], Value::Null);
    assert_eq!(field(&vault, "number")["kind"], "number");
    let role = field(&vault, "role");
    assert_eq!(role["unreadable"], false);
    assert_eq!(role["value"]["text"], "nhân vật chính");
}

#[test]
fn editing_a_field_moves_the_last_edit() {
    // Nghiệm thu P-M73 ca 12, và ca kề: sửa hồ sơ sau khi sửa trường.
    let (_directory, vault) = vault();
    let updated = || row(&vault, STORY, HANH)["updated_utc_ms"].clone();
    define(&vault, "note", ValueKind::Text, None, &[]);
    assert_eq!(updated(), 1);
    assign(&vault, "overview", "note", 1, &text("mới"));
    assert_eq!(updated(), 20);
    assert_eq!(get(&vault, HANH)["updated_utc_ms"], 20);
    add_alias(&vault, OpId::new(), HANH, "Bé Hạnh", 50).unwrap();
    assert_eq!(updated(), 50);
}

#[test]
fn type_catalog_joins_defaults_with_the_scope_rows() {
    // Nghiệm thu P-M73 ca 13.
    let (directory, vault) = vault();
    let conn = directory.workspace();
    conn.execute("DELETE FROM wiki_type_catalog", []).unwrap();
    let defaults = list(&vault, STORY)["types"].clone();
    let codes: Vec<_> = defaults
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["code"].as_str().unwrap())
        .collect();
    assert_eq!(
        codes,
        [
            "character",
            "creature",
            "item",
            "place",
            "organization",
            "term",
            "system"
        ]
    );
    assert_eq!(
        defaults[6],
        json!({"code": "system", "name": "Hệ thống, quy tắc", "builtin": true, "hidden": false})
    );

    conn.execute(
        "INSERT INTO wiki_type_catalog (scope_id, type_code, name, builtin, hidden)
         VALUES (?1, 'item', 'Bảo vật', 1, 0), (?1, 'place', 'Địa điểm', 1, 1), (?1, 'wind', 'Gió', 0, 0)",
        [STORY.as_bytes()],
    )
    .unwrap();
    let types = list(&vault, STORY)["types"].clone();
    assert_eq!(types.as_array().unwrap().len(), 8);
    assert_eq!(types[2]["name"], "Bảo vật");
    assert_eq!(types[3]["hidden"], true);
    assert_eq!(
        types[7],
        json!({"code": "wind", "name": "Gió", "builtin": false, "hidden": false})
    );
    assert_eq!(get(&vault, HANH)["types"], types);
    // Hàng của Truyện không lẫn sang Thư viện.
    assert_eq!(list(&vault, LIBRARY)["types"], defaults);
}

#[test]
fn filtered_pages_keep_order_and_carry_types_once() {
    // Nghiệm thu P-M73 ca 14: thứ tự và lọc là hồi quy, danh mục chỉ ở trang đầu là phần mới.
    let (_directory, vault) = vault();
    let request = |after| WikiProfileListReq {
        types: Some(vec!["character".into()]),
        after,
        limit: Some(1),
        ..request(STORY)
    };
    let first = wiki_profile_list(&vault, request(None)).unwrap();
    assert_eq!(first.items[0].id, HANH);
    assert!(first.types.is_some());
    let second = wiki_profile_list(&vault, request(first.next)).unwrap();
    assert_eq!(second.items[0].id, OTHER_PROFILE);
    assert!(second.next.is_none());
    assert!(json!(second).get("types").is_none());
}

/// Số `SELECT` SQLite biên dịch khi đọc một trang.
fn count_selects(conn: &Connection, limit: u32) -> usize {
    let count = Arc::new(AtomicUsize::new(0));
    let seen = Arc::clone(&count);
    conn.authorizer(Some(move |context: AuthContext<'_>| {
        if matches!(context.action, AuthAction::Select) {
            seen.fetch_add(1, Ordering::Relaxed);
        }
        Authorization::Allow
    }))
    .unwrap();
    let page = read_profile_list(
        conn,
        WikiProfileListReq {
            limit: Some(limit),
            ..request(STORY)
        },
    )
    .unwrap();
    conn.authorizer(None::<fn(AuthContext<'_>) -> Authorization>)
        .unwrap();
    assert_eq!(page.items.len(), limit as usize);
    count.load(Ordering::Relaxed)
}

#[test]
fn large_page_does_not_query_per_profile() {
    // Nghiệm thu P-M73 ca 15.
    let (directory, vault) = vault();
    for index in 0..300 {
        create(
            &vault,
            STORY,
            Uuid::from_u128(0x1000 + index),
            &format!("Hồ sơ {index:03}"),
        );
    }
    let conn = directory.workspace();
    assert_eq!(count_selects(&conn, 200), count_selects(&conn, 2));
}

#[test]
fn page_is_readable_while_wiki_is_off() {
    // Nghiệm thu P-M73, Bất biến 8: cả danh sách và hồ sơ vẫn đọc được (P-B47).
    let (_directory, vault) = vault();
    set_wiki_level(&vault, ScopeTarget::Story(StoryId(STORY)), ModuleLevel::Off);
    assert!(
        !wiki_profile_list(&vault, request(STORY))
            .unwrap()
            .items
            .is_empty()
    );
    let profile = get(&vault, HANH);
    assert_eq!(profile["suggestions"], json!([]));
    assert_eq!(
        find(&profile["sections"][0]["fields"], "code", "role")["value"]["text"],
        "nhân vật chính"
    );
}

#[test]
fn purged_source_leaves_no_name_behind() {
    // Ca kề Bất biến 2: tên của hồ sơ đã gộp rồi xóa vĩnh viễn thì trống, không thành tên khác rỗng.
    let (directory, vault) = vault();
    create(&vault, STORY, ELDER, "A");
    create(&vault, STORY, FERRYMAN, "B");
    merge_profiles(&vault, OpId::new(), ELDER, FERRYMAN, 11).unwrap();
    // Chưa có ca dùng xóa riêng hồ sơ đã gộp, nên đặt thẳng trạng thái sau khi dọn.
    let conn = directory.workspace();
    conn.execute(
        "UPDATE objects SET lifecycle = 'purged_stub' WHERE object_id = ?1",
        [ELDER.as_bytes()],
    )
    .unwrap();
    conn.execute(
        "UPDATE wiki_profiles SET title = '' WHERE profile_id = ?1",
        [ELDER.as_bytes()],
    )
    .unwrap();
    assert_eq!(
        get(&vault, ELDER)["redirected_from"],
        json!({"id": ELDER, "title": null})
    );
    assert_eq!(row(&vault, STORY, FERRYMAN)["other_names"], json!([]));
}

fn merge_ferryman(vault: &Vault, alias: &str) -> Uuid {
    create(vault, STORY, ELDER, "Ông Sáu");
    create(vault, STORY, FERRYMAN, "Sáu lái đò");
    add_alias(vault, OpId::new(), FERRYMAN, alias, 11).unwrap();
    merge_profiles(vault, OpId::new(), FERRYMAN, ELDER, 12).unwrap()
}

#[test]
fn m77_merged_alias_survives_reopen_until_undo() {
    // Nghiệm thu P-M77 ca 1.
    let (directory, vault) = vault();
    let merge_id = merge_ferryman(&vault, "Tư Đò");
    drop(vault);
    let vault = directory.open();
    assert_eq!(
        row(&vault, STORY, ELDER)["other_names"],
        json!([{"text": "Sáu lái đò", "merged": true}, {"text": "Tư Đò", "merged": true}])
    );
    undo_merge(&vault, merge_id, 13).unwrap();
    assert_eq!(row(&vault, STORY, ELDER)["other_names"], json!([]));
    assert_eq!(
        row(&vault, STORY, FERRYMAN)["other_names"],
        json!([{"text": "Tư Đò", "merged": false}])
    );
}

fn insert_name(conn: &Connection, profile: Uuid, name: &str, review: &str) {
    conn.execute(
        "INSERT INTO wiki_names (name_id, profile_id, language_tag, name_text, name_role, review_code)
         VALUES (?1, ?2, 'vi', ?3, 'nickname', ?4)",
        params![Uuid::new_v4().as_bytes(), profile.as_bytes(), name, review],
    )
    .unwrap();
}

#[test]
fn m77_aliases_follow_the_entire_chain() {
    // Nghiệm thu P-M77 ca 2.
    let (directory, vault) = vault();
    for (id, title) in [(ELDER, "A"), (FERRYMAN, "B"), (THIRD, "C")] {
        create(&vault, STORY, id, title);
    }
    // add_alias bỏ qua tên chỉ khác hoa thường với tên chính.
    let conn = directory.workspace();
    for (id, alias) in [(ELDER, "a"), (FERRYMAN, "b")] {
        insert_name(&conn, id, alias, "confirmed");
    }
    merge_profiles(&vault, OpId::new(), ELDER, FERRYMAN, 12).unwrap();
    merge_profiles(&vault, OpId::new(), FERRYMAN, THIRD, 13).unwrap();
    assert_eq!(
        row(&vault, STORY, THIRD)["other_names"],
        json!([
            {"text": "A", "merged": true}, {"text": "B", "merged": true},
            {"text": "a", "merged": true}, {"text": "b", "merged": true}
        ])
    );
}

#[test]
fn m77_merged_alias_wins_over_local_alias() {
    // Nghiệm thu P-M77 ca 3.
    let (_directory, vault) = vault();
    merge_ferryman(&vault, "Tư Đò");
    add_alias(&vault, OpId::new(), ELDER, "Tư Đò", 13).unwrap();
    assert_eq!(
        row(&vault, STORY, ELDER)["other_names"],
        json!([{"text": "Sáu lái đò", "merged": true}, {"text": "Tư Đò", "merged": true}])
    );
}

#[test]
fn m77_target_title_and_unconfirmed_aliases_are_excluded() {
    // Nghiệm thu P-M77 ca 4, 5 (hồi quy, xanh trên mã cũ).
    let (directory, vault) = vault();
    merge_ferryman(&vault, "Ông Sáu");
    let conn = directory.workspace();
    for (name, review) in [("Chưa duyệt", "pending"), ("Bị bỏ", "rejected")] {
        insert_name(&conn, FERRYMAN, name, review);
    }
    assert_eq!(
        row(&vault, STORY, ELDER)["other_names"],
        json!([{"text": "Sáu lái đò", "merged": true}])
    );
}

#[test]
fn m77_purged_alias_is_hidden_even_before_names_are_cleared() {
    // Nghiệm thu P-M77 ca 6 (hồi quy, xanh trên mã cũ).
    for keep_names in [false, true] {
        let (directory, vault) = vault();
        merge_ferryman(&vault, "Tư Đò");
        if keep_names {
            directory
                .workspace()
                .execute(
                    "UPDATE objects SET lifecycle = 'purged_stub' WHERE object_id = ?1",
                    [FERRYMAN.as_bytes()],
                )
                .unwrap();
        } else {
            // archive_profile đi theo chuyển hướng, nên lưu trữ đúng nguồn qua N1.
            use crate::foundation::n1_vault::{archive::archive, storage::DbFile};
            let mut operation = ArchiveOperation {
                op_id: OpId::new(),
                root_object_id: FERRYMAN,
                reason: None,
                now: 30,
            };
            vault
                .write(DbFile::Workspace, |tx| archive(tx, &operation, &[]))
                .unwrap();
            operation.op_id = OpId::new();
            operation.now = 31;
            purge_profile(&vault, &operation).unwrap();
        }
        assert_eq!(row(&vault, STORY, ELDER)["other_names"], json!([]));
    }
}

#[test]
fn m77_two_sources_share_one_alias() {
    // Nghiệm thu P-M77 ca 7.
    let (_directory, vault) = vault();
    merge_ferryman(&vault, "Tư Đò");
    create(&vault, STORY, THIRD, "B");
    add_alias(&vault, OpId::new(), THIRD, "Tư Đò", 13).unwrap();
    merge_profiles(&vault, OpId::new(), THIRD, ELDER, 14).unwrap();
    assert_eq!(
        row(&vault, STORY, ELDER)["other_names"],
        json!([
            {"text": "B", "merged": true}, {"text": "Sáu lái đò", "merged": true},
            {"text": "Tư Đò", "merged": true}
        ])
    );
}

// Nghiệm thu P-B47: một khóa toàn kho, hồ sơ dùng chung đúng cuối trang đầu.
#[test]
fn shared_at_page_boundary_and_active_catalog() {
    let (directory, vault) = vault();
    let conn = directory.workspace();
    let second = Uuid::new_v4();
    conn.execute_batch("BEGIN").unwrap();
    conn.execute("INSERT INTO objects(object_id,kind,owner_part,owner_scope_id,created_utc_ms,updated_utc_ms) VALUES(?1,'story','n2',?1,1,1)",[second.as_bytes()]).unwrap();
    conn.execute(
        "INSERT INTO scopes VALUES(?1,'story',1)",
        [second.as_bytes()],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO stories(story_id,title,created_utc_ms,updated_utc_ms) VALUES(?1,'Hai',1,1)",
        [second.as_bytes()],
    )
    .unwrap();
    conn.execute_batch("COMMIT").unwrap();
    set_wiki_level(
        &vault,
        ScopeTarget::Story(StoryId(second)),
        ModuleLevel::Basic,
    );
    create(&vault, LIBRARY, ELDER, "A");
    for scope in [STORY, second] {
        reference_profile(&vault, scope, ELDER, 11).unwrap();
    }
    create(&vault, second, FERRYMAN, "Á");
    conn.execute("DELETE FROM wiki_type_catalog", []).unwrap();
    conn.execute("INSERT INTO wiki_type_catalog(scope_id,type_code,name,builtin,hidden) VALUES(?1,'place','Ẩn',1,1),(?1,'wind','Gió',0,1),(?2,'wind','Khác',0,0),(?2,'rain','Mưa',0,0)",params![STORY.as_bytes(),second.as_bytes()]).unwrap();
    let page = |after: Option<String>| {
        wiki_profile_list(
            &vault,
            serde_json::from_value(json!({"limit":1,"after":after})).unwrap(),
        )
        .unwrap()
    };
    let first = page(None);
    assert_eq!(first.items[0].id, ELDER);
    let types = json!(first.types);
    assert_eq!(
        find(&types, "code", "place"),
        json!({"code":"place","name":"Địa điểm","hidden":false,"builtin":true})
    );
    let wind = find(&types, "code", "wind");
    assert_eq!(wind["hidden"], false);
    assert_eq!(wind["name"], if STORY < second { "Gió" } else { "Khác" });
    let mut next = first.next;
    let mut ids = vec![ELDER];
    while next.is_some() {
        let p = page(next);
        assert!(p.types.is_none());
        assert!(!ids.contains(&p.items[0].id));
        ids.push(p.items[0].id);
        next = p.next;
    }
    assert_eq!(ids[1], FERRYMAN);
    assert!(ids.contains(&HANH) && ids.contains(&PLACE) && ids.contains(&OTHER_PROFILE));
    conn.execute(
        "INSERT INTO archive_ops VALUES(?1,'archive',?1,NULL,NULL,1,1)",
        [second.as_bytes()],
    )
    .unwrap();
    conn.execute(
        "UPDATE objects SET lifecycle='archived',archive_op_id=?1 WHERE object_id=?1",
        [second.as_bytes()],
    )
    .unwrap();
    for target in [
        ScopeTarget::Library(super::LibraryId(LIBRARY)),
        ScopeTarget::Story(StoryId(STORY)),
    ] {
        set_wiki_level(&vault, target, ModuleLevel::Off);
    }
    assert!(
        !list(&vault, LIBRARY)["items"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    let all = json!(wiki_profile_list(&vault, serde_json::from_value(json!({})).unwrap()).unwrap());
    assert_eq!(find(&all["types"], "code", "rain"), Value::Null);
    assert_eq!(find(&all["types"], "code", "wind")["hidden"], true);
    assert_eq!(
        find(&all["items"], "id", &FERRYMAN.to_string()),
        Value::Null
    );
    assert_eq!(
        find(&all["items"], "id", &ELDER.to_string())["scope_id"],
        json!(LIBRARY)
    );
    assert_eq!(
        find(&all["items"], "id", &HANH.to_string())["story_title"],
        "Mùa gió chướng"
    );
}
