//! P-K13 · Định nghĩa trường qua `wiki.v1`, trên từ điển mẫu và từ điển tạo bằng ca dùng thật.

use std::cell::Cell;

use rusqlite::trace::{TraceEvent, TraceEventCodes};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{WikiReadProvider, add_story, provider, validate_output, vault};
use crate::{
    common::{
        error::AppError,
        id::{LibraryId, StoryId},
    },
    contracts::{fixture::FixtureProvider, wiki::v1::*},
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n6_framework::configuration::{ModuleLevel, ScopeTarget},
    },
    modules::m02_wiki::{
        definition::{
            NewDefinition, ValueKind, add_option, change_definition_kind, create_definition,
            set_definition_hidden, set_option_hidden,
        },
        tests::{STORY, sample_vault, set_wiki_level},
    },
};

const FIELDS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/phat-trien/sqlite/du_lieu_mau/wiki_truong.sql"
));
const LIBRARY: Uuid = Uuid::from_u128(1);

fn ask<C: AsRef<str>>(
    vault: &Vault,
    scope_id: Uuid,
    codes: &[C],
) -> Result<AttributeDefinitionsResult, AppError> {
    let codes = codes.iter().map(|code| code.as_ref().to_owned()).collect();
    vault.read(DbFile::Workspace, |conn| {
        WikiReadProvider
            .attribute_definitions(conn, AttributeDefinitionsRequest { scope_id, codes })
    })
}

fn define(vault: &Vault, scope: Uuid, code: &str, name: &str, kind: ValueKind) -> Vec<Uuid> {
    let definition = NewDefinition {
        code,
        name,
        kind,
        unit: None,
        time_varying: false,
        sort: 0,
    };
    let options: &[&str] = if kind == ValueKind::Option {
        &["Lam", "Đỏ"]
    } else {
        &[]
    };
    create_definition(vault, scope, &definition, options, 2).unwrap()
}

fn codes(result: &AttributeDefinitionsResult) -> Vec<&str> {
    result.items.iter().map(|item| item.code.as_str()).collect()
}

#[test]
fn matches_the_published_fixture_on_the_sample_dictionary() {
    // Ca 1, 3, 6, 7: bên thật (cả hai loại kết nối), bản giả Rust và bản tham chiếu Python
    // đọc cùng một tệp mẫu, ra cùng kết quả.
    let (dir, vault) = sample_vault();
    dir.workspace().execute_batch(FIELDS).unwrap();
    let fixtures: Value = serde_json::from_str(include_str!(
        "../../../../../../../docs/phat-trien/hop-dong/gia/wiki.v1.json"
    ))
    .unwrap();
    let cases: Vec<_> = fixtures["ca"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|case| case["phuong_thuc"] == "attribute_definitions")
        .collect();
    assert_eq!(cases.len(), 3);
    for case in cases {
        let request: AttributeDefinitionsRequest =
            serde_json::from_value(case["tham_so"].clone()).unwrap();
        let actual = ask(&vault, request.scope_id, &request.codes).unwrap();
        assert_eq!(json!(actual), case["ket_qua"], "{}", case["tham_so"]);
        validate_output(
            json!({"$ref":"#/$defs/AttributeDefinitionsResult"}),
            &json!(actual),
        );
        let in_transaction = vault
            .write(DbFile::Workspace, |tx| {
                provider().attribute_definitions(tx, request.clone())
            })
            .unwrap();
        assert_eq!(in_transaction, actual);
        let fixture = FixtureProvider::new()
            .unwrap()
            .attribute_definitions(&(), request)
            .unwrap();
        assert_eq!(fixture, actual);
    }
}

#[test]
fn one_unknown_code_does_not_spoil_the_batch() {
    // Ca 2: mười mã, một mã lạ đứng giữa; giữ thứ tự hỏi chứ không theo thứ tự lưu.
    let (_dir, vault) = vault();
    let mut asked: Vec<_> = (0..9).map(|i| format!("field_{i}")).collect();
    for code in &asked {
        define(&vault, STORY, code, code, ValueKind::Text);
    }
    asked.reverse();
    asked.insert(4, "unknown".into());
    let result = ask(&vault, STORY, &asked).unwrap();
    assert_eq!(result.missing, ["unknown"]);
    asked.remove(4);
    assert_eq!(codes(&result), asked);
}

#[test]
fn hidden_fields_and_options_are_returned_with_their_flag() {
    // Ca 3: ẩn bằng ca dùng thật, chỉ đúng mục bị ẩn đổi cờ.
    let (_dir, vault) = vault();
    let options = define(&vault, STORY, "color", "Màu", ValueKind::Option);
    let flags = || {
        let result = ask(&vault, STORY, &["color"]).unwrap();
        let [field] = result.items.as_slice() else {
            panic!("Expected one field, got {result:?}")
        };
        let options: Vec<_> = field
            .options
            .iter()
            .map(|o| (o.option_id, o.hidden))
            .collect();
        (field.hidden, options)
    };
    set_option_hidden(&vault, options[0], true).unwrap();
    let expected = vec![(options[0], true), (options[1], false)];
    assert_eq!(flags(), (false, expected.clone()));
    set_definition_hidden(&vault, STORY, "color", true).unwrap();
    assert_eq!(flags(), (true, expected));
}

#[test]
fn reads_only_the_dictionary_of_the_requested_scope() {
    // Ca 4, 7: hai Truyện và Thư viện dùng cùng mã và tên, mỗi nơi một kiểu và tùy chọn riêng.
    let (_dir, vault) = sample_vault();
    let other = Uuid::from_u128(0x401);
    add_story(&vault, other);
    let here = define(&vault, STORY, "rank", "Cấp bậc", ValueKind::Option);
    let there = define(&vault, other, "rank", "Cấp bậc", ValueKind::Option);
    define(&vault, LIBRARY, "rank", "Cấp bậc", ValueKind::Number);
    define(&vault, LIBRARY, "homeland", "Quê quán", ValueKind::Text);
    for (scope, kind, options) in [
        (STORY, AttributeKind::Option, here),
        (other, AttributeKind::Option, there),
        (LIBRARY, AttributeKind::Number, vec![]),
    ] {
        let result = ask(&vault, scope, &["rank"]).unwrap();
        assert_eq!(result.items[0].kind, kind);
        let ids: Vec<_> = result.items[0]
            .options
            .iter()
            .map(|o| o.option_id)
            .collect();
        assert_eq!(ids, options);
    }
    let from_story = ask(&vault, STORY, &["homeland"]).unwrap();
    assert_eq!(
        (from_story.items, from_story.missing),
        (vec![], vec!["homeland".into()])
    );
    let from_library = ask(&vault, LIBRARY, &["homeland"]).unwrap();
    assert_eq!(codes(&from_library), ["homeland"]);
}

#[test]
fn disabled_wiki_and_unknown_scope_are_refused() {
    // Ca 5: tắt Wiki ở Truyện, kể cả khi không mã nào có trong từ điển. Wiki của Thư viện luôn bật (P-F62 hàng 11).
    let (_dir, vault) = sample_vault();
    define(&vault, STORY, "rank", "Cấp bậc", ValueKind::Text);
    set_wiki_level(&vault, ScopeTarget::Story(StoryId(STORY)), ModuleLevel::Off);
    let library = ScopeTarget::Library(LibraryId(LIBRARY));
    set_wiki_level(&vault, library, ModuleLevel::Off);
    for (scope, code, expected) in [
        (STORY, "rank", "contract.provider_off"),
        (STORY, "unknown", "contract.provider_off"),
        (Uuid::from_u128(0x999), "rank", "notfound.object"),
    ] {
        let error = ask(&vault, scope, &[code]).unwrap_err();
        assert_eq!(error.code, expected, "{scope} {code}");
    }
    assert_eq!(ask(&vault, LIBRARY, &["rank"]).unwrap().missing, ["rank"]);
}

#[test]
fn checks_batch_bounds_and_repeats_repeated_codes() {
    // Ca 8: 0 và 201 mã sai ở `codes`, 1 và 200 mã đạt; mã lặp trả lặp ở cả hai danh sách.
    let (_dir, vault) = vault();
    define(&vault, STORY, "age", "Tuổi", ValueKind::Number);
    for count in [0, 201] {
        let error = ask(&vault, STORY, &vec!["age"; count]).unwrap_err();
        assert_eq!(error.code, "input.invalid", "{count} codes");
        assert_eq!(error.fields.unwrap()[0].field, "codes");
    }
    for count in [1, 200] {
        let result = ask(&vault, STORY, &vec!["age"; count]).unwrap();
        assert_eq!(codes(&result), vec!["age"; count]);
    }
    let result = ask(&vault, STORY, &["", "age", "Age", "age", ""]).unwrap();
    assert_eq!(codes(&result), ["age", "age"]);
    assert_eq!(result.missing, ["", "Age", ""]);
}

#[test]
fn options_kept_from_an_earlier_kind_are_not_returned() {
    // Đổi kiểu giữ tùy chọn đã lưu; trường chữ không có tùy chọn, đổi lại thì tùy chọn trở lại.
    let (_dir, vault) = vault();
    let mut options = define(&vault, STORY, "color", "Màu", ValueKind::Option);
    options.push(add_option(&vault, STORY, "color", "Tím", 9).unwrap());
    let read = || {
        let field = ask(&vault, STORY, &["color"]).unwrap().items.remove(0);
        let ids: Vec<_> = field.options.iter().map(|o| o.option_id).collect();
        (field.kind, ids)
    };
    assert_eq!(read(), (AttributeKind::Option, options.clone()));
    change_definition_kind(&vault, STORY, "color", ValueKind::Text).unwrap();
    assert_eq!(read(), (AttributeKind::Text, vec![]));
    change_definition_kind(&vault, STORY, "color", ValueKind::Option).unwrap();
    assert_eq!(read(), (AttributeKind::Option, options));
}

thread_local! {
    static STATEMENTS: Cell<(usize, usize)> = const { Cell::new((0, 0)) };
}

#[test]
fn reads_the_dictionary_in_two_statements_for_any_batch_size() {
    // Bất biến 1 trong miền 500 trường: hai câu đọc từ điển, tổng số câu không theo cỡ lô.
    let (_dir, vault) = vault();
    let all: Vec<_> = (0..500).map(|i| format!("field_{i}")).collect();
    vault
        .write(DbFile::Workspace, |tx| {
            for code in &all {
                tx.execute(
                    "INSERT INTO wiki_attribute_defs (scope_id, attribute_code, name, value_kind, created_utc_ms)
                     VALUES (?1, ?2, ?2, 'option', 1)",
                    rusqlite::params![STORY.as_bytes(), code],
                )?;
                tx.execute(
                    "INSERT INTO wiki_attribute_options (option_id, scope_id, attribute_code, name)
                     VALUES (randomblob(16), ?1, ?2, ?2)",
                    rusqlite::params![STORY.as_bytes(), code],
                )?;
            }
            Ok(())
        })
        .unwrap();
    let count = |codes: &[String]| {
        vault
            .read_transaction(DbFile::Workspace, |tx| {
                STATEMENTS.set((0, 0));
                tx.trace_v2(
                    TraceEventCodes::SQLITE_TRACE_STMT,
                    Some(|event| {
                        if let TraceEvent::Stmt(_, sql) = event {
                            let (total, dictionary) = STATEMENTS.get();
                            let hit = sql.contains("wiki_attribute_");
                            STATEMENTS.set((total + 1, dictionary + usize::from(hit)));
                        }
                    }),
                );
                let request = AttributeDefinitionsRequest {
                    scope_id: STORY,
                    codes: codes.to_vec(),
                };
                let result = provider().attribute_definitions(tx, request);
                tx.trace_v2(TraceEventCodes::empty(), None);
                let options: usize = result?.items.iter().map(|item| item.options.len()).sum();
                Ok((options, STATEMENTS.get()))
            })
            .unwrap()
    };
    let (one, few) = count(&all[..1]);
    let (many, same) = count(&all[300..]);
    assert_eq!((one, many), (1, 200));
    assert_eq!(few.1, 2);
    assert_eq!(few, same);
}
