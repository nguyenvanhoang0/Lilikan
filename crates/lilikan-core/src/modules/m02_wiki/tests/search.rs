//! Nghiệm thu P-K19: tìm hồ sơ bằng điều đã ghi trong hồ sơ.

use std::{num::NonZeroU32, sync::Arc};

use rusqlite::{Connection, params};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{STORY, TestDirectory, sample_vault, set_wiki_level, summary::open_read_only};
use crate::{
    common::id::{ContextId, OpId, StoryId},
    foundation::{
        n1_vault::{
            archive::ArchiveOperation,
            storage::{DbFile, Vault},
        },
        n3_editor::{DocKind, DocTarget, EdDocCreateReq, body, create_doc},
        n5_search::{SearchIndex, SearchProjectors, run_search_index, search_status},
        n6_framework::configuration::{ModuleLevel, ScopeTarget},
    },
    modules::m02_wiki::{
        catalog::initialize_scope,
        commands::{
            WikiAliasAddReq, WikiProfileShareReq, WikiProfileSummarySetReq, wiki_alias_add,
            wiki_profile_share, wiki_profile_summary_set,
        },
        definition::{NewDefinition, ValueKind, create_definition, set_definition_hidden},
        lifecycle::{merge_profiles, undo_merge},
        profile::{
            NewProfile, archive_profile, create_profile, emit_profile_changed, insert_profile,
            restore_profile,
        },
        search::{
            WikiMatchPlace, WikiProfileMatch, WikiProfileSearchReq, WikiProfileSearchRes,
            WikiSearchProjector, wiki_profile_search,
        },
        section::{add_catalog_section, create_section_body, set_subsection_hidden},
        value::{AttributeValue, SetAttribute, set_attribute},
    },
};

const LIBRARY: Uuid = Uuid::from_u128(1);

struct Fixture {
    directory: TestDirectory,
    vault: Vault,
    index: SearchIndex,
}

fn projectors() -> SearchProjectors {
    let mut projectors = SearchProjectors::default();
    projectors.register(WikiSearchProjector).unwrap();
    projectors
}

impl Fixture {
    fn new() -> Self {
        let (directory, vault) = sample_vault();
        for scope in [STORY, LIBRARY] {
            initialize_scope(&vault, scope, 2).unwrap();
        }
        // Doc của kho mẫu chỉ có siêu dữ liệu, không có nội dung để chiếu.
        vault
            .write(DbFile::Workspace, |tx| {
                tx.execute("DELETE FROM doc_heads", [])?;
                Ok(())
            })
            .unwrap();
        let index = SearchIndex::bind(&vault, projectors()).unwrap();
        let fixture = Self {
            directory,
            vault,
            index,
        };
        fixture.sync();
        fixture
    }

    fn sync(&self) {
        run_search_index(
            &self.index,
            NonZeroU32::new(200).unwrap(),
            20,
            &Arc::default(),
        )
        .unwrap();
    }

    fn profile(&self, scope_id: Uuid, title: &str) -> Uuid {
        let request = NewProfile {
            op_id: OpId::new(),
            scope_id,
            title,
            type_codes: &["character"],
        };
        create_profile(&self.vault, &request, 2).unwrap()
    }

    fn summary(&self, profile_id: Uuid, text: &str) {
        let expected_summary = self
            .workspace()
            .query_row(
                "SELECT summary FROM wiki_profiles WHERE profile_id = ?1",
                [profile_id.as_bytes()],
                |row| row.get(0),
            )
            .unwrap();
        let request = WikiProfileSummarySetReq {
            op_id: OpId::new(),
            profile_id,
            summary: Some(text.into()),
            expected_summary,
        };
        wiki_profile_summary_set(&self.vault, request, 3).unwrap();
    }

    fn body(&self, profile: Uuid, section: &str, paragraphs: &[&str]) -> DocTarget {
        add_catalog_section(&self.vault, profile, section, 0).unwrap();
        let target = create_section_body(&self.vault, OpId::new(), profile, section, 3).unwrap();
        self.write(target, paragraphs);
        target
    }

    fn write(&self, target: DocTarget, paragraphs: &[&str]) {
        let blocks: Vec<_> = paragraphs
            .iter()
            .enumerate()
            .map(|(index, text)| paragraph(index, text))
            .collect();
        self.vault
            .write(DbFile::Workspace, |tx| {
                let current = body::read(tx, target)?.revision_id;
                let content = json!({"type": "doc", "content": blocks});
                body::save(tx, target, OpId::new(), current, content, &[], 4)?;
                Ok(())
            })
            .unwrap();
    }

    /// Đặt trường `name` ở một mục của hồ sơ và trả mã trường.
    fn field(&self, profile: Uuid, section: &str, name: &str, text: &str) -> String {
        let definition = NewDefinition {
            code: name,
            name,
            kind: ValueKind::Text,
            unit: None,
            time_varying: false,
            sort: 0,
        };
        create_definition(&self.vault, STORY, &definition, &[], 2).unwrap();
        add_catalog_section(&self.vault, profile, section, 0).unwrap();
        let request = SetAttribute {
            id: Uuid::new_v4(),
            profile_id: profile,
            section_code: section,
            attribute_code: name,
            position: 0,
            value: &AttributeValue::Text(text.into()),
        };
        set_attribute(&self.vault, &request, 3).unwrap();
        name.into()
    }

    fn workspace(&self) -> Connection {
        self.directory.workspace()
    }

    fn run(&self, scope_id: Option<Uuid>, text: &str) -> WikiProfileSearchRes {
        let request = WikiProfileSearchReq {
            scope_id,
            text: text.into(),
            types: None,
            limit: None,
        };
        wiki_profile_search(&self.vault, &request).unwrap()
    }

    fn find(&self, text: &str) -> Vec<WikiProfileMatch> {
        self.run(Some(STORY), text).items
    }

    fn ids(&self, scope: Uuid, text: &str) -> Vec<Uuid> {
        let items = self.run(Some(scope), text).items;
        items.into_iter().map(|item| item.profile_id).collect()
    }

    /// Hồ sơ duy nhất tìm được, với chữ được tô sáng.
    fn only(&self, text: &str) -> (WikiProfileMatch, String) {
        let mut items = self.find(text);
        assert_eq!(items.len(), 1, "{text}");
        let item = items.remove(0);
        let [start, end] = item.match_utf16;
        let units: Vec<_> = item.excerpt.encode_utf16().collect();
        let marked = String::from_utf16(&units[start..end]).unwrap();
        (item, marked)
    }
}

fn paragraph(index: usize, text: &str) -> Value {
    json!({
        "type": "paragraph",
        "attrs": {"id": format!("p{index}")},
        "content": [{"type": "text", "text": text}],
    })
}

fn body_of(section: &str) -> WikiMatchPlace {
    WikiMatchPlace::Body {
        section: Some(section.into()),
    }
}

#[test]
fn finds_a_profile_by_what_its_section_says() {
    // Nghiệm thu P-K19 ca 1, cả không dấu. Câu đứng trước và sau không vào mẩu chữ.
    let f = Fixture::new();
    let wanted = f.profile(STORY, "Ông Bảy");
    f.body(
        wanted,
        "overview",
        &[
            "Chèo đò thuê.",
            "Người gầy. Có vết sẹo ở cổ tay trái. Ít nói.",
        ],
    );
    f.body(
        f.profile(STORY, "Ông Tám"),
        "overview",
        &["Áo cổ tròn, tay dài."],
    );
    f.sync();
    for (text, marked) in [
        ("sẹo cổ tay", "sẹo"),
        ("seo co tay", "sẹo"),
        ("\"cổ tay\"", "cổ tay"),
    ] {
        let (item, found) = f.only(text);
        assert_eq!(item.profile_id, wanted);
        assert_eq!(item.title, "Ông Bảy");
        assert_eq!(item.types, ["character"]);
        assert_eq!(item.place, body_of("Tổng quan"));
        assert_eq!(item.excerpt, "Có vết sẹo ở cổ tay trái.");
        assert_eq!(found, marked, "{text}");
        assert!(!item.hidden);
    }
    // Có dấu hay không xét theo cả ô, như tìm Ý tưởng.
    assert!(f.find("sẹo co tay").is_empty());
    assert!(f.find("\"sẹo cổ tay\"").is_empty());
    assert!(f.find("  ").is_empty());
}

#[test]
fn counts_the_words_over_the_whole_profile() {
    // Nghiệm thu P-K19 ca 1b: mỗi từ ở một nơi, hồ sơ ra đúng một lần.
    let f = Fixture::new();
    let wanted = f.profile(STORY, "Ông Bảy");
    f.summary(wanted, "Người có sẹo");
    f.body(wanted, "overview", &["Vết ở cổ tay trái."]);
    f.sync();
    let (item, _) = f.only("sẹo cổ tay");
    assert_eq!(item.profile_id, wanted);
    assert_eq!(item.place, body_of("Tổng quan"), "the row with most words");
    assert_eq!(f.only("Bảy sẹo").0.place, WikiMatchPlace::Summary);
}

#[test]
fn finds_shared_profiles_only_where_they_are_used() {
    // Nghiệm thu P-K19 ca 1c, cả chữ trong bài, vốn nằm ở ngữ cảnh Thư viện.
    let f = Fixture::new();
    let shared = f.profile(LIBRARY, "Ông Bảy");
    f.summary(shared, "Người có sẹo");
    f.body(shared, "overview", &["Vết ở cổ tay trái."]);
    f.sync();
    assert!(f.find("sẹo cổ tay").is_empty());
    let request = WikiProfileShareReq {
        profile_id: shared,
        story_id: STORY,
        op_id: OpId::new(),
    };
    wiki_profile_share(&f.vault, request, 5).unwrap();
    assert_eq!(f.ids(STORY, "sẹo cổ tay"), [shared]);
    assert_eq!(f.ids(LIBRARY, "sẹo cổ tay"), [shared]);
    let everywhere = f.run(None, "sẹo cổ tay").items;
    assert_eq!(everywhere.len(), 1, "once, not once per Story");
}

#[test]
fn puts_name_matches_before_content_matches() {
    // Nghiệm thu P-K19 ca 2: hai nhóm, trong mỗi nhóm theo tên.
    let f = Fixture::new();
    let content = f.profile(STORY, "An");
    f.summary(content, "Cháu của ông Tư");
    let title = f.profile(STORY, "Ông Tư");
    f.summary(title, "Ông Tư chèo đò");
    let alias = f.profile(STORY, "Lái đò");
    let request = WikiAliasAddReq {
        op_id: OpId::new(),
        profile_id: alias,
        text: "ông Tư Bến Gió".into(),
    };
    wiki_alias_add(&f.vault, request, 3).unwrap();
    f.sync();
    let items = f.find("ông Tư");
    let found: Vec<_> = items.iter().map(|i| (i.profile_id, &i.place)).collect();
    assert_eq!(
        found,
        [
            (alias, &WikiMatchPlace::OtherName),
            (title, &WikiMatchPlace::Title),
            (content, &WikiMatchPlace::Summary),
        ]
    );
    assert_eq!(items[0].excerpt, "ông Tư Bến Gió");
    assert_eq!(items[0].match_utf16, [0, 6], "the whole phrase");
    assert_eq!(items[0].other_names[0].text, "ông Tư Bến Gió");

    let limited = WikiProfileSearchReq {
        scope_id: Some(STORY),
        text: "ông Tư".into(),
        types: Some(vec!["character".into()]),
        limit: Some(2),
    };
    let page = wiki_profile_search(&f.vault, &limited).unwrap();
    assert_eq!((page.items.len(), page.total), (2, 3));
    let other = WikiProfileSearchReq {
        types: Some(vec!["place".into()]),
        ..limited
    };
    assert_eq!(wiki_profile_search(&f.vault, &other).unwrap().total, 0);
}

#[test]
fn tells_where_the_words_are() {
    // Nghiệm thu P-K19 ca 3: bốn nơi, và cờ của mục, mục cha hay trường đang ẩn.
    let f = Fixture::new();
    let id = f.profile(STORY, "Ông Bảy");
    f.summary(id, "Người chèo đò");
    let field = f.field(id, "overview", "Dấu riêng", "Sẹo dài ở cổ tay");
    f.body(id, "personality", &["Tóc bạc trắng."]);
    f.sync();
    let place = |text: &str| {
        let (item, _) = f.only(text);
        (item.place, item.hidden)
    };
    assert_eq!(place("chèo"), (WikiMatchPlace::Summary, false));
    let in_field = || WikiMatchPlace::Field {
        name: "Dấu riêng".into(),
    };
    assert_eq!(place("sẹo"), (in_field(), false));
    let (body, hidden) = place("tóc bạc");
    assert!(matches!(body, WikiMatchPlace::Body { section: Some(_) }));
    assert!(!hidden);

    set_subsection_hidden(&f.vault, id, "personality", true).unwrap();
    f.sync();
    assert_eq!(place("tóc bạc"), (body, true));
    set_definition_hidden(&f.vault, STORY, &field, true).unwrap();
    assert_eq!(place("sẹo"), (in_field(), true));
    // Có ở cả mục đang hiện thì dẫn tới mục đang hiện.
    f.body(id, "overview", &["Tóc bạc từ trẻ."]);
    f.sync();
    assert_eq!(place("tóc bạc"), (body_of("Tổng quan"), false));
}

#[test]
fn never_answers_from_old_words() {
    // Nghiệm thu P-K19 ca 4: sửa xong mà chỉ mục chưa kịp thì nói, không ra theo chữ cũ.
    let f = Fixture::new();
    let id = f.profile(STORY, "Ông Bảy");
    f.summary(id, "Có sẹo ở cổ tay");
    let target = f.body(id, "overview", &["Hay hút thuốc."]);
    f.sync();
    assert!(!f.run(Some(STORY), "sẹo").index_updating);

    f.summary(id, "Có nốt ruồi");
    f.write(target, &["Đã bỏ thuốc lào."]);
    assert!(f.run(Some(STORY), "sẹo").index_updating);
    assert!(f.find("sẹo").is_empty());
    assert!(f.find("hút").is_empty());
    // Đoạn không đổi vẫn tìm được trong lúc chờ.
    assert_eq!(f.ids(STORY, "Bảy"), [id]);
    f.sync();
    assert!(!f.run(Some(STORY), "ruồi").index_updating);
    assert_eq!(f.ids(STORY, "nốt ruồi"), [id]);
    assert_eq!(f.ids(STORY, "thuốc lào"), [id]);
    assert!(f.find("sẹo").is_empty());
}

#[test]
fn a_read_only_vault_never_says_it_is_catching_up() {
    // Góp ý vòng 1 ở #1887: kho chỉ đọc không bao giờ bắt kịp chỉ mục, nên màn không được hỏi lại mãi.
    let f = Fixture::new();
    let id = f.profile(STORY, "Ông Bảy");
    f.summary(id, "Có sẹo ở cổ tay");
    f.sync();
    f.profile(STORY, "Ông Tám");
    assert!(f.run(Some(STORY), "sẹo").index_updating);
    let Fixture {
        directory,
        vault,
        index,
    } = f;
    drop((vault, index));

    let vault = open_read_only(&directory);
    assert!(search_status(&vault).unwrap().updating);
    let request = WikiProfileSearchReq {
        scope_id: Some(STORY),
        text: "sẹo".into(),
        types: None,
        limit: None,
    };
    let found = wiki_profile_search(&vault, &request).unwrap();
    assert!(!found.index_updating);
    assert_eq!(found.items.len(), 1);
}

#[test]
fn leaves_out_archived_and_merged_profiles() {
    // Nghiệm thu P-K19 ca 5, rồi khôi phục và hoàn tác gộp đưa hồ sơ trở lại.
    let f = Fixture::new();
    let id = f.profile(STORY, "Ông Bảy");
    f.summary(id, "Có sẹo");
    let kept = f.profile(STORY, "Ông Tám");
    f.sync();
    let operation = ArchiveOperation {
        op_id: OpId::new(),
        root_object_id: id,
        reason: None,
        now: 5,
    };
    archive_profile(&f.vault, &operation).unwrap();
    assert!(f.find("sẹo").is_empty(), "before the index catches up");
    f.sync();
    assert!(f.find("sẹo").is_empty());
    let operation = ArchiveOperation {
        op_id: OpId::new(),
        now: 6,
        ..operation
    };
    restore_profile(&f.vault, &operation).unwrap();
    f.sync();
    assert_eq!(f.ids(STORY, "sẹo"), [id]);

    let merge = merge_profiles(&f.vault, OpId::new(), id, kept, 7).unwrap();
    f.sync();
    assert!(f.find("sẹo").is_empty());
    assert_eq!(
        f.ids(STORY, "Bảy"),
        [kept],
        "the old name leads to the kept profile"
    );
    undo_merge(&f.vault, merge, 8).unwrap();
    f.sync();
    assert_eq!(f.ids(STORY, "sẹo"), [id]);
}

#[test]
fn answers_while_wiki_is_off() {
    // Nghiệm thu P-K19 ca 4b: lệnh không lọc theo mô-đun, như danh sách hồ sơ.
    let f = Fixture::new();
    let id = f.profile(STORY, "Ông Bảy");
    f.summary(id, "Có sẹo");
    f.sync();
    set_wiki_level(
        &f.vault,
        ScopeTarget::Story(StoryId(STORY)),
        ModuleLevel::Off,
    );
    assert_eq!(f.ids(STORY, "sẹo"), [id]);

    let unknown = WikiProfileSearchReq {
        scope_id: Some(Uuid::from_u128(0xdead)),
        text: "sẹo".into(),
        types: None,
        limit: None,
    };
    let error = wiki_profile_search(&f.vault, &unknown).err().unwrap();
    assert_eq!(error.code, "notfound.object");
}

#[test]
fn shared_cases_match_the_core() {
    // Nghiệm thu P-K19: cầu mẫu chạy cùng bộ ca ở `app/src/lib/bridge/sample-wiki-search.test.js`.
    let cases: Value = serde_json::from_str(include_str!(
        "../../../../../../app/tests/fixtures/p-k19/profile-search.json"
    ))
    .unwrap();
    let list = |value: &Value| value.as_array().unwrap().clone();
    let word = |value: &Value| value.as_str().unwrap().to_owned();
    let f = Fixture::new();
    let mut keys = std::collections::HashMap::new();
    for profile in list(&cases["profiles"]) {
        let id = f.profile(STORY, &word(&profile["title"]));
        keys.insert(id, profile["key"].clone());
        for text in list(&profile["aliases"]) {
            let request = WikiAliasAddReq {
                op_id: OpId::new(),
                profile_id: id,
                text: word(&text),
            };
            wiki_alias_add(&f.vault, request, 3).unwrap();
        }
        if let Some(text) = profile["summary"].as_str() {
            f.summary(id, text);
        }
        for field in list(&profile["fields"]) {
            let section = word(&field["section"]);
            f.field(id, &section, &word(&field["name"]), &word(&field["text"]));
            if field["hidden"] == true {
                set_subsection_hidden(&f.vault, id, &section, true).unwrap();
            }
        }
    }
    f.sync();
    for case in list(&cases["cases"]) {
        let items = json!(f.find(case["text"].as_str().unwrap()));
        let found: Vec<_> = list(&items)
            .iter()
            .filter_map(|item| {
                let id: Uuid = serde_json::from_value(item["profile_id"].clone()).unwrap();
                // Kho mẫu có sẵn vài hồ sơ ngoài bộ ca.
                let key = keys.get(&id)?;
                let excerpt = word(&item["excerpt"]);
                let units: Vec<_> = excerpt.encode_utf16().collect();
                let at = |index: usize| item["match_utf16"][index].as_u64().unwrap() as usize;
                Some(json!({
                    "key": key,
                    "place": item["place"],
                    "hidden": item["hidden"],
                    "excerpt": excerpt,
                    "match": String::from_utf16(&units[at(0)..at(1)]).unwrap(),
                }))
            })
            .collect();
        assert_eq!(json!(found), case["expected"], "{}", case["text"]);
    }
}

#[test]
fn rebuilds_an_index_made_before_the_contents_were_indexed() {
    // Nghiệm thu P-K19 ca 6: chỉ mục của bản trước, không sửa hồ sơ nào; dựng lại đúng một lần.
    let f = Fixture::new();
    let id = f.profile(STORY, "Ông Bảy");
    f.summary(id, "Có sẹo ở cổ tay");
    f.sync();
    let Fixture {
        directory,
        vault,
        index,
    } = f;
    drop((vault, index));
    Connection::open(directory.0.join("index.sqlite3"))
        .unwrap()
        .execute_batch(
            "DELETE FROM search_postings WHERE rowid IN
               (SELECT fts_rowid FROM search_sources WHERE segment_key = 'summary');
             DELETE FROM search_sources WHERE segment_key = 'summary';
             UPDATE search_meta
             SET projected_sources = replace(projected_sources, 'wiki_profile@2', 'wiki_profile');",
        )
        .unwrap();
    let vault = Vault::open(&directory.0).unwrap();
    let index = SearchIndex::bind(&vault, projectors()).unwrap();
    let f = Fixture {
        directory,
        vault,
        index,
    };
    let generation = || search_status(&f.vault).unwrap().generation;
    let before = generation();
    let old = f.run(Some(STORY), "sẹo cổ tay");
    assert!(old.items.is_empty() && old.index_updating);
    f.sync();
    let rebuilt = generation();
    assert_ne!(rebuilt, before);
    assert_eq!(f.ids(STORY, "sẹo cổ tay"), [id]);
    f.sync();
    assert_eq!(generation(), rebuilt);
}

/// Số đo của phiếu, chạy tay: `cargo test --release -p lilikan-core --lib -- --ignored --nocapture
/// measures_a_search_of_5000`.
#[test]
#[ignore = "số đo, chạy tay"]
fn measures_a_search_of_5000_profiles() {
    // Nghiệm thu P-K19 ca 7: 5.000 hồ sơ, mỗi hồ sơ 18 mục có bài.
    let f = Fixture::new();
    let sections: Vec<String> = f
        .workspace()
        .prepare("SELECT section_code FROM wiki_section_catalog WHERE scope_id = ?1")
        .unwrap()
        .query_map([STORY.as_bytes()], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert!(sections.len() >= 18);
    f.vault
        .write(DbFile::Workspace, |tx| {
            let context_id = tx.query_row(
                "SELECT context_id FROM contexts WHERE scope_id = ?1 AND context_kind = 'main'",
                [STORY.as_bytes()],
                |row| row.get(0).map(ContextId::from_bytes),
            )?;
            for number in 0..5_000 {
                let profile = NewProfile {
                    op_id: OpId::new(),
                    scope_id: STORY,
                    title: &format!("Người thứ {number}"),
                    type_codes: &[],
                };
                insert_profile(&f.vault, tx, &profile, None, 2)?;
                emit_profile_changed(tx, OpId::new(), STORY, profile.op_id.0, 2)?;
                tx.execute(
                    "UPDATE wiki_profiles SET summary = ?2 WHERE profile_id = ?1",
                    params![
                        profile.op_id.0.as_bytes(),
                        format!("Sống ở bến số {number}, và hay đi chợ.")
                    ],
                )?;
                for (place, section) in sections[..18].iter().enumerate() {
                    let doc = EdDocCreateReq {
                        op_id: OpId::new(),
                        context_id,
                        volume_id: None,
                        title: String::new(),
                        doc_kind: DocKind::Body,
                        language_tag: "vi".into(),
                    };
                    let doc_id = create_doc(tx, doc)?.doc_id;
                    tx.execute(
                        "INSERT INTO wiki_sections (profile_id, section_code, body_doc_id)
                         VALUES (?1, ?2, ?3)",
                        params![profile.op_id.0.as_bytes(), section, doc_id.to_bytes()],
                    )?;
                    let target = DocTarget { context_id, doc_id };
                    let empty = body::read(tx, target)?.revision_id;
                    let scar = if number % 500 == 7 && place == 3 {
                        "Bị sẹo ở cổ tay. "
                    } else {
                        ""
                    };
                    let text = format!(
                        "{scar}Người {number} ở mục {place} chèo đò qua bến Gió mỗi sớm và về muộn."
                    );
                    let content = json!({"type": "doc", "content": [paragraph(0, &text)]});
                    body::save(tx, target, OpId::new(), empty, content, &[], 4)?;
                }
            }
            Ok(())
        })
        .unwrap();
    f.sync();
    for (text, expected) in [
        ("sẹo cổ tay", 10),
        ("seo co tay", 10),
        ("người thứ 4321", 1),
        ("bến 4321", 1),
        ("chèo đò", 5_000),
        ("và", 5_000),
    ] {
        let mut times: Vec<_> = (0..20)
            .map(|_| {
                let started = std::time::Instant::now();
                assert_eq!(f.find(text).len(), expected, "{text}");
                started.elapsed().as_micros()
            })
            .collect();
        times.sort_unstable();
        eprintln!("{text}: p50 {} us, p95 {} us", times[10], times[18]);
    }
}
