use rusqlite::{Transaction, params};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{HANH, OTHER_PROFILE, PLACE, STORY, TestDirectory, set_wiki_level};
use crate::{
    common::{
        error::AppError,
        id::{OpId, StoryId},
    },
    contracts::wiki::v1::*,
    foundation::{
        n1_vault::{
            archive::ArchiveOperation,
            storage::{DbFile, Vault},
        },
        n2_library::{LibStoryCreateReq, lib_story_create},
        n6_framework::configuration::{
            CfgModuleSetReq, ModuleChange, ModuleLevel, ScopeTarget, cfg_module_set,
        },
    },
    modules::m02_wiki::{
        WikiReadProvider,
        lifecycle::{merge_profiles, undo_merge},
        profile::{NewProfile, add_alias, archive_profile, create_profile, rename_profile},
    },
};

mod attribute_definitions;
mod fact_fields;
mod linked_profiles;

fn provider() -> impl for<'a> WikiProvider<Transaction<'a>> {
    WikiReadProvider
}

fn vault() -> (TestDirectory, Vault) {
    let dir = TestDirectory::new();
    let vault = dir.open();
    add_story(&vault, STORY);
    (dir, vault)
}

fn add_story(vault: &Vault, id: Uuid) {
    let story = lib_story_create(vault, LibStoryCreateReq { op_id: OpId(id) }, 1).unwrap();
    assert_eq!(story.story_id.0, id);
    set_wiki_level(
        vault,
        ScopeTarget::Story(story.story_id),
        ModuleLevel::Basic,
    );
}

fn create(vault: &Vault, scope_id: Uuid, id: Uuid, title: &str, types: &[&str]) {
    let request = NewProfile {
        op_id: OpId(id),
        scope_id,
        title,
        type_codes: types,
    };
    assert_eq!(create_profile(vault, &request, 2).unwrap(), id);
}

fn get(ids: Vec<Uuid>) -> ProfileGetRequest {
    ProfileGetRequest { ids }
}

fn find(text: &str) -> FindByNameRequest {
    FindByNameRequest {
        scope_id: STORY,
        text: text.into(),
        language_tag: None,
        limit: None,
    }
}

fn page(after: Option<String>, limit: Option<u32>) -> ProfilesListRequest {
    ProfilesListRequest {
        scope_id: STORY,
        types: None,
        after,
        limit,
    }
}

fn validate_output(mut result_schema: Value, actual: &Value) {
    let schema: Value = serde_json::from_str(include_str!(
        "../../../../../../docs/phat-trien/hop-dong/json/wiki.v1.schema.json"
    ))
    .unwrap();
    result_schema["$defs"] = schema["$defs"].clone();
    jsonschema::validator_for(&result_schema)
        .unwrap()
        .validate(actual)
        .unwrap();
}

#[test]
fn matches_wiki_fixture_and_reads_the_callers_transaction() {
    // Nghiệm thu P-M19: so từng kết quả công bố trên dữ liệu tạo bằng ca dùng thật.
    let (_dir, vault) = vault();
    create(&vault, STORY, HANH, "Hạnh", &["character"]);
    create(&vault, STORY, OTHER_PROFILE, "Ông Sáu", &["character"]);
    create(&vault, STORY, PLACE, "Bến Gió", &["place"]);
    add_alias(&vault, OpId::new(), OTHER_PROFILE, "ông lái đò", 3).unwrap();
    let fixture: Value = serde_json::from_str(include_str!(
        "../../../../../../docs/phat-trien/hop-dong/gia/wiki.v1.json"
    ))
    .unwrap();
    let reader = provider();

    let rollback = vault
        .write(DbFile::Workspace, |tx| {
            for case in fixture["ca"].as_array().unwrap() {
                let request = case["tham_so"].clone();
                let (actual, result_schema) = match case["phuong_thuc"].as_str().unwrap() {
                    "profile_get" => (
                        json!(reader.profile_get(tx, serde_json::from_value(request).unwrap())?),
                        json!({"$ref":"#/$defs/ProfileGetResult"}),
                    ),
                    "find_by_name" => (
                        json!(reader.find_by_name(tx, serde_json::from_value(request).unwrap())?),
                        json!({"type":"array","items":{"$ref":"#/$defs/NameMatch"}}),
                    ),
                    "profiles_list" => (
                        json!(reader.profiles_list(tx, serde_json::from_value(request).unwrap())?),
                        json!({"$ref":"#/$defs/ProfilePage"}),
                    ),
                    "resolve" => (
                        json!(reader.resolve(tx, serde_json::from_value(request).unwrap())?),
                        json!({"$ref":"#/$defs/Id"}),
                    ),
                    // Ca liên kết dùng kho mẫu có neo và revision riêng trong linked_profiles;
                    // ca đưa ý vào Wiki cần ý và bản ghi nguồn, so ở tests/adoption.rs;
                    // ca định nghĩa trường cần từ điển mẫu, so ở attribute_definitions;
                    // hai hàm cho dữ kiện theo mốc cần Truyện mẫu thứ hai, so ở fact_fields.
                    "linked_profiles"
                    | "idea_adoptions"
                    | "attribute_definitions"
                    | "many_value_codes"
                    | "base_values" => continue,
                    method => panic!("Unknown Wiki fixture method: {method}"),
                };
                validate_output(result_schema, &actual);
                assert_eq!(actual, case["ket_qua"], "Wiki fixture: {case}");
            }

            let default_find = find("ong lai do");
            let mut explicit_find = default_find.clone();
            explicit_find.limit = Some(20);
            assert_eq!(
                reader.find_by_name(tx, default_find)?,
                reader.find_by_name(tx, explicit_find)?
            );
            assert_eq!(
                reader.profiles_list(tx, page(None, None))?,
                reader.profiles_list(tx, page(None, Some(50)))?
            );

            tx.execute(
                "UPDATE wiki_profiles SET summary = ?1 WHERE profile_id = ?2",
                params!["Uncommitted", HANH.as_bytes()],
            )?;
            let original: ProfileGetRequest =
                serde_json::from_value(fixture["ca"][0]["tham_so"].clone()).unwrap();
            let actual = reader.profile_get(tx, original)?;
            assert_eq!(actual.profiles[1].summary.as_deref(), Some("Uncommitted"));
            Err::<(), _>(AppError::new("conflict.state").with_detail("Intentional caller rollback"))
        })
        .expect_err("caller rolls back");
    assert_eq!(
        rollback.detail.as_deref(),
        Some("Intentional caller rollback")
    );
    vault
        .read(DbFile::Workspace, |conn| {
            let actual = WikiReadProvider.profile_get(conn, get(vec![HANH]))?;
            assert_eq!(actual.profiles[0].summary, None);
            Ok(())
        })
        .unwrap();
}

#[test]
fn checks_batch_bounds_and_reads_redirects_missing_and_archived_cards() {
    // Nghiệm thu P-M19: đọc đúng đích sau gộp và giữ ID lạ trong missing.
    let (_dir, vault) = vault();
    create(&vault, STORY, HANH, "Hạnh", &["character"]);
    create(&vault, STORY, OTHER_PROFILE, "Ông Bẩy", &["character"]);
    add_alias(&vault, OpId::new(), HANH, "Bảy Chậu", 3)
        .unwrap()
        .unwrap();
    rename_profile(&vault, OpId::new(), OTHER_PROFILE, "Ông Bảy", 3).unwrap();
    merge_profiles(&vault, OpId::new(), HANH, OTHER_PROFILE, 4).unwrap();
    archive_profile(
        &vault,
        &ArchiveOperation {
            op_id: OpId::new(),
            root_object_id: OTHER_PROFILE,
            reason: None,
            now: 5,
        },
    )
    .unwrap();
    let unknown = Uuid::from_u128(0x99);
    let reader = provider();
    vault
        .write(DbFile::Workspace, |tx| {
            for ids in [vec![], vec![HANH; 501]] {
                assert_eq!(
                    reader.profile_get(tx, get(ids)).unwrap_err().code,
                    "input.invalid"
                );
            }
            let result = reader.profile_get(tx, get(vec![HANH, unknown])).unwrap();
            assert_eq!(result.missing, [unknown]);
            validate_output(json!({"$ref":"#/$defs/ProfileGetResult"}), &json!(result));
            let [card] = result.profiles.as_slice() else {
                panic!("Expected one card")
            };
            assert_eq!(
                (card.id, card.redirected_from, card.lifecycle),
                (OTHER_PROFILE, Some(HANH), Lifecycle::Archived)
            );
            assert_eq!(card.title, "Ông Bảy");
            assert_eq!(
                card.names,
                [Name {
                    text: "Ông Bẩy".into(),
                    language_tag: "vi".into(),
                    role: NameRole::Alias
                }]
            );
            assert_eq!(
                reader.resolve(tx, ResolveRequest { id: HANH })?,
                OTHER_PROFILE
            );
            assert!(reader.find_by_name(tx, find("ong bay"))?.is_empty());
            assert!(reader.profiles_list(tx, page(None, None))?.items.is_empty());
            Ok(())
        })
        .unwrap();
}

#[test]
fn a_search_without_accents_finds_both_names_and_marks_the_exact_one() {
    // Nghiệm thu P-G47 ca 10, Bất biến 3. Hồi quy, xanh trên mã cũ.
    let (_dir, vault) = vault();
    create(&vault, STORY, HANH, "Thanh", &["character"]);
    create(&vault, STORY, OTHER_PROFILE, "Thành", &["character"]);
    let reader = provider();
    vault
        .write(DbFile::Workspace, |tx| {
            for (text, exact) in [
                ("thanh", vec![(HANH, true), (OTHER_PROFILE, false)]),
                ("thành", vec![(OTHER_PROFILE, true), (HANH, false)]),
            ] {
                let found = reader.find_by_name(tx, find(text))?;
                let found: Vec<_> = found.iter().map(|m| (m.profile_id, m.exact)).collect();
                assert_eq!(found, exact);
            }
            Ok(())
        })
        .unwrap();
}

#[test]
fn returns_both_alex_profiles_and_resolves_confirmed_names_without_duplicates() {
    // Nghiệm thu P-M19: một ứng viên cho mỗi hồ sơ khớp, kể cả tên qua gộp.
    let (_dir, vault) = vault();
    create(&vault, STORY, HANH, "Alex", &["character"]);
    create(&vault, STORY, OTHER_PROFILE, "Alex", &["character"]);
    let other_story = Uuid::from_u128(0x40);
    add_story(&vault, other_story);
    create(&vault, other_story, PLACE, "Alex", &["character"]);
    let alias = add_alias(&vault, OpId::new(), HANH, "Bảy Chậu", 3)
        .unwrap()
        .unwrap();
    let reader = provider();
    let matches = |text: &str| {
        vault
            .write(DbFile::Workspace, |tx| reader.find_by_name(tx, find(text)))
            .unwrap()
    };
    assert_eq!(
        matches("alex")
            .iter()
            .map(|item| item.profile_id)
            .collect::<Vec<_>>(),
        [HANH, OTHER_PROFILE]
    );
    assert!(matches("ale").is_empty());
    let merged = merge_profiles(&vault, OpId::new(), HANH, OTHER_PROFILE, 4).unwrap();
    assert_eq!(
        matches("Alex"),
        [NameMatch {
            profile_id: OTHER_PROFILE,
            matched_text: "Alex".into(),
            role: NameRole::Primary,
            exact: true
        }]
    );
    assert_eq!(matches("bay chau")[0].profile_id, OTHER_PROFILE);
    undo_merge(&vault, merged, 5).unwrap();
    assert_eq!(matches("Bảy Chậu")[0].profile_id, HANH);
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE wiki_names SET review_code = 'pending' WHERE name_id = ?1",
                [alias.as_bytes()],
            )?;
            assert!(reader.find_by_name(tx, find("bay chau"))?.is_empty());
            let mut request = find("Alex");
            request.language_tag = Some("en".into());
            assert!(reader.find_by_name(tx, request)?.is_empty());
            Ok(())
        })
        .unwrap();
}

#[test]
fn cursor_keeps_every_existing_profile_when_an_earlier_row_is_inserted() {
    // Nghiệm thu P-M19: chèn và commit giữa hai lượt đọc, cùng tiêu đề ở ranh giới trang.
    let (_dir, vault) = vault();
    let original = [
        HANH,
        OTHER_PROFILE,
        PLACE,
        Uuid::from_u128(0x24),
        Uuid::from_u128(0x25),
    ];
    for (id, title) in original.into_iter().zip(["B", "D", "D", "F", "H"]) {
        create(&vault, STORY, id, title, &["character"]);
    }
    let reader = provider();
    let next = |after| {
        vault
            .write(DbFile::Workspace, |tx| {
                reader.profiles_list(tx, page(after, Some(2)))
            })
            .unwrap()
    };
    let first = next(None);
    assert_eq!(first.items.len(), 2);
    create(&vault, STORY, Uuid::from_u128(0x26), "A", &["character"]);
    let second = next(Some(first.next.unwrap()));
    let third = next(Some(second.next.unwrap()));
    assert!(third.next.is_none());
    let ids: Vec<_> = [first.items, second.items, third.items]
        .into_iter()
        .flatten()
        .map(|item| item.id)
        .collect();
    assert_eq!(ids, original);
    vault
        .write(DbFile::Workspace, |tx| {
            assert_eq!(
                reader
                    .profiles_list(tx, page(None, Some(501)))
                    .unwrap_err()
                    .code,
                "input.invalid"
            );
            Ok(())
        })
        .unwrap();
}

#[test]
fn disabled_wiki_returns_provider_off_on_all_four_methods() {
    // Nghiệm thu P-M19: tắt wiki.prof sau khi tạo dữ liệu bằng ca dùng thật.
    let (_dir, vault) = vault();
    create(&vault, STORY, HANH, "Hạnh", &["character"]);
    cfg_module_set(
        &vault,
        CfgModuleSetReq {
            op_id: OpId::new(),
            target: ScopeTarget::Story(StoryId(STORY)),
            change: ModuleChange::Feature {
                feature_key: "wiki.prof".into(),
                enabled: false.into(),
            },
        },
        3,
    )
    .unwrap();
    let reader = provider();
    vault
        .write(DbFile::Workspace, |tx| {
            let unknown = Uuid::from_u128(0x99);
            let absent = reader.profile_get(tx, get(vec![unknown]))?;
            assert_eq!(absent.profiles, []);
            assert_eq!(absent.missing, [unknown]);
            assert_eq!(reader.resolve(tx, ResolveRequest { id: unknown })?, unknown);
            let errors = [
                reader
                    .profile_get(tx, get(vec![unknown, HANH]))
                    .err()
                    .map(|error| error.code),
                reader
                    .find_by_name(tx, find("Hạnh"))
                    .err()
                    .map(|error| error.code),
                reader
                    .profiles_list(tx, page(None, None))
                    .err()
                    .map(|error| error.code),
                reader
                    .resolve(tx, ResolveRequest { id: HANH })
                    .err()
                    .map(|error| error.code),
            ];
            assert_eq!(
                errors.each_ref().map(|code| code.as_deref()),
                [Some("contract.provider_off"); 4]
            );
            Ok(())
        })
        .unwrap();
}

#[test]
fn pages_vietnamese_titles_in_folded_order() {
    // B2: thứ tự trang và ranh giới dùng cùng một khóa bỏ dấu, chữ gốc và ID.
    let (_dir, vault) = vault();
    create(&vault, STORY, HANH, "Ánh", &[]);
    create(&vault, STORY, OTHER_PROFILE, "Bến", &[]);
    create(&vault, STORY, PLACE, "Alex", &[]);
    let list = |after| {
        vault
            .read(DbFile::Workspace, |conn| {
                WikiReadProvider.profiles_list(conn, page(after, Some(2)))
            })
            .unwrap()
    };
    let first = list(None);
    assert_eq!(
        first.items.iter().map(|item| item.id).collect::<Vec<_>>(),
        [PLACE, HANH]
    );
    let next = first.next.unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(&next).unwrap(),
        json!(["anh", "Ánh", HANH])
    );
    // Cùng khóa bỏ dấu, chữ gốc đứng trước ranh giới đã trả.
    create(&vault, STORY, Uuid::from_u128(0x24), "Anh", &[]);
    let last = list(Some(next));
    assert_eq!(
        last.items.iter().map(|item| item.id).collect::<Vec<_>>(),
        [OTHER_PROFILE]
    );
    assert_eq!(last.next, None);
}

#[test]
fn empty_label_selection_has_the_same_page_as_no_filter() {
    // B3: chỉ lọc khi có nhãn được chọn, khớp bất kỳ nhãn nào trong danh sách.
    let (_dir, vault) = vault();
    create(&vault, STORY, HANH, "Ánh", &["character"]);
    create(&vault, STORY, OTHER_PROFILE, "Bến", &["place"]);
    create(&vault, STORY, PLACE, "Alex", &[]);
    let list = |types: Option<Vec<String>>| {
        let mut request = page(None, Some(500));
        request.types = types;
        vault
            .read(DbFile::Workspace, |conn| {
                WikiReadProvider.profiles_list(conn, request)
            })
            .unwrap()
    };
    let unfiltered = list(None);
    assert_eq!(unfiltered.items.len(), 3);
    assert_eq!(list(Some(vec![])), unfiltered);
    assert_eq!(list(Some(vec!["place".into()])).items[0].id, OTHER_PROFILE);
    let selected = list(Some(vec!["place".into(), "character".into()]));
    assert_eq!(
        selected
            .items
            .iter()
            .map(|item| item.id)
            .collect::<Vec<_>>(),
        [HANH, OTHER_PROFILE]
    );
}

#[test]
fn ranks_distinct_profiles_by_exactness_and_id_before_limiting_names() {
    // B4: vai trò chỉ giúp chọn tên trong một hồ sơ, không xếp hạng giữa hồ sơ.
    let (_dir, vault) = vault();
    create(&vault, STORY, HANH, "Ánh", &[]);
    create(&vault, STORY, PLACE, "Alex", &[]);
    let lower = Uuid::from_u128(0x20);
    create(&vault, STORY, lower, "Àlex", &[]);
    add_alias(&vault, OpId::new(), HANH, "Alex", 3)
        .unwrap()
        .unwrap();
    let lookup = |limit| {
        let mut request = find("Alex");
        request.limit = Some(limit);
        vault
            .read(DbFile::Workspace, |conn| {
                WikiReadProvider.find_by_name(conn, request)
            })
            .unwrap()
    };
    let alias = NameMatch {
        profile_id: HANH,
        matched_text: "Alex".into(),
        role: NameRole::Alias,
        exact: true,
    };
    assert_eq!(lookup(1), [alias]);
    let both = lookup(2);
    assert_eq!(
        both.iter().map(|item| item.profile_id).collect::<Vec<_>>(),
        [HANH, PLACE]
    );
    assert_eq!(both[1].role, NameRole::Primary);
    assert!(both[1].exact);
    let all = lookup(3);
    assert_eq!(all[2].profile_id, lower);
    assert!(!all[2].exact);
}

#[test]
fn page_limit_rejects_zero_and_accepts_both_inclusive_bounds() {
    // Quyết định TL: trang rỗng hợp lệ nghĩa là đã hết kết quả.
    let (_dir, vault) = vault();
    create(&vault, STORY, HANH, "Ánh", &[]);
    create(&vault, STORY, OTHER_PROFILE, "Bến", &[]);
    vault
        .read(DbFile::Workspace, |conn| {
            for limit in [0, 501] {
                let error = WikiReadProvider
                    .profiles_list(conn, page(None, Some(limit)))
                    .unwrap_err();
                assert_eq!(error.code, "input.invalid");
                assert_eq!(error.fields.unwrap()[0].field, "limit");
            }
            let first = WikiReadProvider.profiles_list(conn, page(None, Some(1)))?;
            assert_eq!(first.items.len(), 1);
            let last = WikiReadProvider.profiles_list(conn, page(first.next, Some(1)))?;
            assert_eq!(last.items.len(), 1);
            assert!(last.next.is_none());
            let all = WikiReadProvider.profiles_list(conn, page(None, Some(500)))?;
            assert_eq!(all.items.len(), 2);
            assert!(all.next.is_none());
            Ok(())
        })
        .unwrap();
}
mod scope;
