//! P-G79 · Cờ «nhiều điều» và giá trị chung theo lô qua `wiki.v1`, cho dữ kiện theo mốc.
use serde_json::{Value, json};
use uuid::Uuid;

use super::{WikiReadProvider, provider, validate_output};
use crate::{
    common::{error::AppError, id::StoryId},
    contracts::wiki::v1::*,
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n6_framework::configuration::{ModuleLevel, ScopeTarget},
    },
    modules::m02_wiki::{
        definition::{NewDefinition, ValueKind, create_definition, set_definition_many},
        tests::{HANH, OTHER_PROFILE, STORY, sample_vault, set_wiki_level},
    },
};

const FIELDS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/phat-trien/sqlite/du_lieu_mau/wiki_truong.sql"
));
const SCENES: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/phat-trien/sqlite/du_lieu_mau/moc_nhieu_canh.sql"
));

fn many(vault: &Vault, codes: &[&str]) -> Result<Vec<String>, AppError> {
    let request = ManyValueCodesRequest {
        scope_id: STORY,
        codes: codes.iter().map(|code| (*code).into()).collect(),
    };
    vault.read(DbFile::Workspace, |conn| {
        WikiReadProvider.many_value_codes(conn, request)
    })
}

fn bases(vault: &Vault, ids: &[Uuid], codes: &[&str]) -> Result<Vec<BaseValue>, AppError> {
    let request = BaseValuesRequest {
        profile_ids: ids.to_vec(),
        codes: codes.iter().map(|code| (*code).into()).collect(),
    };
    vault.read(DbFile::Workspace, |conn| {
        WikiReadProvider.base_values(conn, request)
    })
}

fn define(vault: &Vault, code: &str, holds_many: bool) {
    let definition = NewDefinition {
        code,
        name: code,
        kind: ValueKind::Text,
        unit: None,
        time_varying: false,
        sort: 0,
    };
    create_definition(vault, STORY, &definition, &[], 2).unwrap();
    set_definition_many(vault, STORY, code, holds_many).unwrap();
}

#[test]
fn matches_the_published_cases_on_the_second_sample_story() {
    let (dir, vault) = sample_vault();
    dir.workspace().execute_batch(FIELDS).unwrap();
    dir.workspace().execute_batch(SCENES).unwrap();
    let fixtures: Value = serde_json::from_str(include_str!(
        "../../../../../../../docs/phat-trien/hop-dong/gia/wiki.v1.json"
    ))
    .unwrap();
    let mut seen = 0;
    vault
        .write(DbFile::Workspace, |tx| {
            for case in fixtures["ca"].as_array().unwrap() {
                let request = case["tham_so"].clone();
                let (actual, item) = match case["phuong_thuc"].as_str().unwrap() {
                    "many_value_codes" => {
                        let request = serde_json::from_value(request).unwrap();
                        let found = provider().many_value_codes(tx, request)?;
                        (json!(found), "AttributeCode")
                    }
                    "base_values" => {
                        let request = serde_json::from_value(request).unwrap();
                        (json!(provider().base_values(tx, request)?), "BaseValue")
                    }
                    _ => continue,
                };
                let item = json!({"$ref": format!("#/$defs/{item}")});
                validate_output(json!({"type": "array", "items": item}), &actual);
                assert_eq!(actual, case["ket_qua"], "{}", case["tham_so"]);
                seen += 1;
            }
            Ok(())
        })
        .unwrap();
    assert_eq!(seen, 3);
}

// Ca 9: gộp hồ sơ và xét lại mốc chạy cả khi Wiki tắt, nên hai hàm này vẫn trả đúng.
#[test]
fn both_answer_while_wiki_is_off() {
    let (_dir, vault) = sample_vault();
    define(&vault, "health", true);
    define(&vault, "job", false);
    set_wiki_level(&vault, ScopeTarget::Story(StoryId(STORY)), ModuleLevel::Off);
    assert_eq!(many(&vault, &["job", "health"]).unwrap(), ["health"]);
    let found = bases(&vault, &[HANH, OTHER_PROFILE], &["role"]).unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].value, "nhân vật chính");
}

#[test]
fn checks_both_batch_bounds() {
    let (_dir, vault) = sample_vault();
    let field = |error: AppError| (error.code, error.fields.unwrap()[0].field.clone());
    for count in [0, 201] {
        let codes = vec!["role"; count];
        let expected = ("input.invalid".to_owned(), "codes".to_owned());
        assert_eq!(field(many(&vault, &codes).unwrap_err()), expected);
        assert_eq!(field(bases(&vault, &[HANH], &codes).unwrap_err()), expected);
    }
    for count in [0, 501] {
        let error = bases(&vault, &vec![HANH; count], &["role"]).unwrap_err();
        let expected = ("input.invalid".to_owned(), "profile_ids".to_owned());
        assert_eq!(field(error), expected);
    }
    let found = bases(&vault, &[HANH; 500], &["role"; 200]).unwrap();
    assert_eq!(found.len(), 1, "repeated questions get one answer");
}

// Trường hiện ở hai mục của hồ sơ: lấy hàng đầu, như màn hồ sơ xếp.
#[test]
fn the_first_row_of_a_field_is_its_value() {
    let (dir, vault) = sample_vault();
    dir.workspace()
        .execute_batch(
            "INSERT INTO wiki_attributes VALUES
             (randomblob(16), X'00000000000000000000000000000021', 'abilities', 'role', '\"trước\"', 5, 1),
             (randomblob(16), X'00000000000000000000000000000021', 'abilities', 'role', '\"sau\"', 6, 1);",
        )
        .unwrap();
    let found = bases(&vault, &[HANH], &["role"]).unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].value, "trước");
}
