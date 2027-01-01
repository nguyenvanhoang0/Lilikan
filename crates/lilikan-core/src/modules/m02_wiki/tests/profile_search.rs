//! Nghiệm thu P-K19: tìm hồ sơ bằng điều đã ghi trong hồ sơ.

use std::{num::NonZeroU32, sync::Arc, time::Instant};

use rusqlite::{Transaction, params};
use serde_json::{Value, json};
use uuid::Uuid;

use super::set_wiki_level;
use crate::{
    common::{
        error::AppError,
        file_ops::TempDir,
        id::{ContextId, OpId, StoryId},
    },
    foundation::{
        n1_vault::{
            archive::ArchiveOperation,
            opening::{VaultOpenReq, vault_open},
            storage::{DbFile, Vault},
        },
        n2_library::{LibStoryCreateReq, lib_story_create},
        n3_editor::{DocKind, DocTarget, EdDocCreateReq, body, create_doc},
        n5_search::{SearchIndex, SearchProjectors, run_search_index, search_status},
        n6_framework::configuration::{ModuleLevel, ScopeTarget},
    },
    modules::m02_wiki::{
        catalog::initialize_scope,
        commands::{WikiProfileSearchReq, WikiProfileSearchRes, wiki_profile_search},
        definition::{NewDefinition, ValueKind, create_definition},
        lifecycle::merge_profiles,
        profile::{
            NewProfile, add_alias, archive_profile, create_profile, rename_profile, restore_profile,
        },
        scope::reference_profile,
        search::WikiSearchProjector,
        section::{add_catalog_section, create_section_body, owner_context, set_subsection_hidden},
        summary::set_summary,
        value::{AttributeValue, SetAttribute, set_attribute},
    },
};

const NOW: i64 = 10;
const LIMIT: NonZeroU32 = NonZeroU32::new(200).unwrap();

struct Wiki {
    _directory: TempDir,
    vault: Vault,
    story: Uuid,
    library: Uuid,
    index: SearchIndex,
}

impl Wiki {
    fn new() -> Self {
        let directory = TempDir::new();
        std::fs::create_dir(directory.0.join("package")).unwrap();
        let folder = |name| directory.0.join(name).to_string_lossy().into_owned();
        let request = VaultOpenReq {
            op_id: OpId::new(),
            workspace_directory: folder("workspace"),
            vault_folder: Some(folder("package")),
        };
        let vault = vault_open(request).unwrap().0;
        let story = lib_story_create(&vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
            .unwrap()
            .story_id;
        let library = vault
            .read(DbFile::Workspace, |conn| {
                Ok(conn.query_row(
                    "SELECT scope_id FROM scopes WHERE scope_kind = 'library'",
                    [],
                    |row| row.get(0).map(Uuid::from_bytes),
                )?)
            })
            .unwrap();
        set_wiki_level(&vault, ScopeTarget::Story(story), ModuleLevel::Basic);
        for scope in [story.0, library] {
            initialize_scope(&vault, scope, 2).unwrap();
        }
        let scar = NewDefinition {
            code: "scar",
            name: "Dấu vết",
            kind: ValueKind::Text,
            unit: None,
            time_varying: false,
            sort: 1,
        };
        create_definition(&vault, story.0, &scar, &[], 2).unwrap();
        let mut projectors = SearchProjectors::default();
        projectors.register(WikiSearchProjector).unwrap();
        let index = SearchIndex::bind(&vault, projectors).unwrap();
        let wiki = Self {
            _directory: directory,
            vault,
            story: story.0,
            library,
            index,
        };
        wiki.catch_up();
        wiki
    }

    fn catch_up(&self) {
        run_search_index(&self.index, LIMIT, NOW, &Arc::default()).unwrap();
    }

    fn profile_in(&self, scope_id: Uuid, title: &str) -> Uuid {
        let request = NewProfile {
            op_id: OpId::new(),
            scope_id,
            title,
            type_codes: &["character"],
        };
        create_profile(&self.vault, &request, NOW).unwrap()
    }

    fn profile(&self, title: &str) -> Uuid {
        self.profile_in(self.story, title)
    }

    fn summary(&self, id: Uuid, old: Option<&str>, text: &str) {
        set_summary(&self.vault, OpId::new(), id, Some(text), old, NOW).unwrap();
    }

    fn section(&self, id: Uuid, code: &str) {
        add_catalog_section(&self.vault, id, code, 0).unwrap();
    }

    fn write_body(&self, id: Uuid, code: &str, paragraphs: &[&str]) {
        self.section(id, code);
        let target = create_section_body(&self.vault, OpId::new(), id, code, NOW).unwrap();
        self.vault
            .write(DbFile::Workspace, |tx| {
                let revision = body::read(tx, target)?.revision_id;
                body::save(tx, target, OpId::new(), revision, doc(paragraphs), &[], NOW)?;
                Ok(())
            })
            .unwrap();
    }

    fn field(&self, profile_id: Uuid, text: &str) {
        self.section(profile_id, "abilities");
        let request = SetAttribute {
            id: Uuid::new_v4(),
            profile_id,
            section_code: "abilities",
            attribute_code: "scar",
            position: 0,
            value: &AttributeValue::Text(text.into()),
        };
        set_attribute(&self.vault, &request, NOW).unwrap();
    }

    fn search(&self, request: Value) -> WikiProfileSearchRes {
        let request: WikiProfileSearchReq = serde_json::from_value(request).unwrap();
        wiki_profile_search(&self.vault, request).unwrap()
    }

    fn found(&self, text: &str) -> Vec<Uuid> {
        ids(&self.search(json!({ "text": text })))
    }

    /// Nơi khớp, nhãn, mục ẩn và mẩu chữ của hồ sơ duy nhất ra được.
    fn shown(&self, text: &str) -> Value {
        let result = json!(self.search(json!({ "text": text })));
        assert_eq!(result["matches"].as_array().unwrap().len(), 1, "{text}");
        let found = &result["matches"][0];
        json!([
            found["place"],
            found["label"],
            found["section_hidden"],
            found["excerpt"]
        ])
    }
}

fn doc(paragraphs: &[&str]) -> Value {
    let paragraphs: Vec<_> = (0..)
        .zip(paragraphs)
        .map(|(at, text)| {
            json!({"type": "paragraph", "attrs": {"id": format!("p{at}")},
                "content": [{"type": "text", "text": text}]})
        })
        .collect();
    json!({"type": "doc", "content": paragraphs})
}

fn ids(result: &WikiProfileSearchRes) -> Vec<Uuid> {
    result.matches.iter().map(|m| m.profile_id).collect()
}

fn operation(id: Uuid) -> ArchiveOperation<'static> {
    ArchiveOperation {
        op_id: OpId::new(),
        root_object_id: id,
        reason: None,
        now: NOW,
    }
}

// Ca 1, 1b, 3: bốn nơi đều ra, có dấu hay không; từ nằm rải ở nhiều nơi vẫn ra một lần; mục ẩn thì nói.
#[test]
fn finds_a_profile_by_what_is_written_in_it() {
    let wiki = Wiki::new();
    let summary = wiki.profile("Lão Tư");
    wiki.summary(summary, None, "Chèo đò, bị sẹo ở cổ tay.");
    let field = wiki.profile("Bà Năm");
    wiki.field(field, "Vết bỏng trên vai trái");
    let body = wiki.profile("Chị Ba");
    wiki.write_body(body, "overview", &["Bán cá ở chợ.", "Hay đeo vòng bạc."]);
    let apart = wiki.profile("Cậu Út");
    wiki.summary(apart, None, "Có nốt ruồi son.");
    wiki.write_body(apart, "overview", &["Thích thả diều."]);
    wiki.catch_up();

    for text in ["sẹo cổ tay", "seo co tay", "tay sẹo", "\"cổ tay\" sẹo"] {
        assert_eq!(
            wiki.shown(text),
            json!(["summary", null, false, "Chèo đò, bị sẹo ở cổ tay."]),
            "{text}"
        );
    }
    assert_eq!(
        wiki.shown("bỏng vai"),
        json!(["field", "Dấu vết", false, "Vết bỏng trên vai trái"])
    );
    let shown = wiki.shown("vong bac");
    assert_eq!(shown[0], "section");
    assert_eq!(shown[3], "Hay đeo vòng bạc.");
    assert!(shown[1].as_str().is_some_and(|name| !name.is_empty()));
    assert_eq!(wiki.found("ruồi diều"), [apart]);
    assert_eq!(wiki.found("út ruồi diều"), [apart]);
    for text in ["ruồi bạc", "sẹo co tay", "", " … ", "\"sẹo cổ\""] {
        assert!(wiki.found(text).is_empty(), "{text}");
    }

    set_subsection_hidden(&wiki.vault, body, "overview", true).unwrap();
    wiki.catch_up();
    assert_eq!(wiki.shown("vòng bạc")[2], true);
}

// Ca 2: khớp tên trước, khớp nội dung sau, mỗi nhóm theo tên; lọc loại và giới hạn không làm sai tổng.
#[test]
fn names_come_before_content_and_limits_keep_the_total() {
    let wiki = Wiki::new();
    let late = wiki.profile("Út Hạnh");
    let early = wiki.profile("Hạnh");
    wiki.summary(early, None, "Hạnh là cô giáo.");
    let friend = wiki.profile("An");
    wiki.summary(friend, None, "Bạn của Hạnh.");
    wiki.catch_up();
    assert_eq!(wiki.found("hạnh"), [early, late, friend]);
    let page = json!(wiki.search(json!({
        "text": "hanh", "scope_id": wiki.story, "types": ["character"], "limit": 2,
        "with_profiles": true
    })));
    assert_eq!(page["total"], 3);
    assert_eq!(page["matches"].as_array().unwrap().len(), 2);
    assert_eq!(page["matches"][0]["place"], "title");
    assert_eq!(page["matches"][0]["matches_utf16"], json!([[0, 4]]));
    assert_eq!(page["matches"][0]["profile"]["summary"], "Hạnh là cô giáo.");
    assert!(
        wiki.search(json!({ "text": "hạnh", "types": ["place"] }))
            .matches
            .is_empty()
    );
}

// Cầu mẫu của màn chạy cùng bộ ca ở `sample-wiki-search.test.js`.
#[test]
fn the_core_and_the_sample_bridge_share_their_cases() {
    let shared: Value = serde_json::from_str(include_str!(
        "../../../../../../app/tests/fixtures/p-k19/profile-search.json"
    ))
    .unwrap();
    let wiki = Wiki::new();
    let mut titles = std::collections::HashMap::new();
    for profile in shared["profiles"].as_array().unwrap() {
        let id = wiki.profile(profile["title"].as_str().unwrap());
        for alias in profile["aliases"].as_array().unwrap() {
            add_alias(&wiki.vault, OpId::new(), id, alias.as_str().unwrap(), NOW).unwrap();
        }
        if let Some(summary) = profile["summary"].as_str() {
            wiki.summary(id, None, summary);
        }
        if let Some(field) = profile["field"].as_str() {
            wiki.field(id, field);
            set_subsection_hidden(&wiki.vault, id, "abilities", profile["hidden"] == true).unwrap();
        }
        titles.insert(json!(id), profile["title"].clone());
    }
    wiki.catch_up();
    for case in shared["cases"].as_array().unwrap() {
        let mut result = json!(wiki.search(json!({ "text": case["text"] })));
        for found in result["matches"].as_array_mut().unwrap() {
            let found = found.as_object_mut().unwrap();
            let id = found.remove("profile_id").unwrap();
            found.insert("title".into(), titles[&id].clone());
        }
        let expected = json!({
            "matches": case["matches"],
            "total": case["matches"].as_array().unwrap().len(),
            "index_updating": false,
        });
        assert_eq!(result, expected, "{}", case["text"]);
    }
}

// Ca 1c: hồ sơ Dùng chung ra khi tìm trong Truyện đang dùng nó; chưa dùng thì chỉ ra ở mọi nơi.
#[test]
fn shared_profiles_are_found_in_the_stories_that_use_them() {
    let wiki = Wiki::new();
    let used = wiki.profile_in(wiki.library, "Ông Sáu");
    let unused = wiki.profile_in(wiki.library, "Ông Bảy");
    for id in [used, unused] {
        wiki.summary(id, None, "Giữ bến đò.");
    }
    reference_profile(&wiki.vault, wiki.story, used, NOW).unwrap();
    wiki.catch_up();
    let in_story = wiki.search(json!({ "text": "bến giữ", "scope_id": wiki.story }));
    assert_eq!(ids(&in_story), [used]);
    assert_eq!(wiki.found("bến giữ"), [unused, used]);
}

// Ca 4, 4b: chỉ mục chưa kịp thì không ra theo chữ cũ và có nói; Wiki tắt vẫn tìm được như danh sách.
#[test]
fn stale_rows_never_match_and_wiki_off_still_searches() {
    let wiki = Wiki::new();
    let id = wiki.profile("Hạnh");
    wiki.summary(id, None, "Áo lụa xanh.");
    wiki.write_body(id, "overview", &["Giữ chìa khóa kho."]);
    wiki.catch_up();
    assert!(!wiki.search(json!({ "text": "lụa" })).index_updating);
    wiki.summary(id, Some("Áo lụa xanh."), "Áo gấm đỏ.");
    let stale = wiki.search(json!({ "text": "lụa" }));
    assert!(stale.matches.is_empty() && stale.index_updating);
    // Phần không đổi vẫn ra trong lúc chờ.
    assert_eq!(wiki.found("hạnh chìa khóa"), [id]);
    wiki.catch_up();
    assert_eq!(wiki.found("gấm"), [id]);
    for level in [ModuleLevel::Off, ModuleLevel::Basic] {
        set_wiki_level(&wiki.vault, ScopeTarget::Story(StoryId(wiki.story)), level);
        wiki.catch_up();
        assert_eq!(wiki.found("gấm chìa"), [id]);
    }
}

// Ca 5: ở Lưu trữ hay đã gộp thì không ra; lấy lại thì ra. Tên của hồ sơ đã gộp tìm ra hồ sơ giữ lại.
#[test]
fn archived_and_merged_profiles_stay_out() {
    let wiki = Wiki::new();
    let [kept, gone] = ["Ông Sáu", "Lão đò"].map(|title| wiki.profile(title));
    for (id, text) in [(kept, "Tóc bạc."), (gone, "Tóc bạc.")] {
        wiki.summary(id, None, text);
        wiki.write_body(id, "overview", &["Ngón tay cụt."]);
    }
    wiki.catch_up();
    assert_eq!(wiki.found("bạc cụt").len(), 2);
    archive_profile(&wiki.vault, &operation(gone)).unwrap();
    assert_eq!(wiki.found("bạc cụt"), [kept]);
    wiki.catch_up();
    restore_profile(&wiki.vault, &operation(gone)).unwrap();
    wiki.catch_up();
    assert_eq!(wiki.found("bạc cụt").len(), 2);
    rename_profile(&wiki.vault, OpId::new(), gone, "Lão chèo", NOW).unwrap();
    merge_profiles(&wiki.vault, OpId::new(), gone, kept, NOW).unwrap();
    wiki.catch_up();
    assert_eq!(wiki.found("bạc cụt"), [kept]);
    assert_eq!(wiki.shown("lão chèo")[0], "alias");
}

// Ca 6: chỉ mục dựng bằng bản chỉ chiếu tên tự dựng lại đúng một lần, không cần sửa hồ sơ nào.
#[test]
fn an_index_built_by_the_old_projector_rebuilds_once() {
    let wiki = Wiki::new();
    let id = wiki.profile("Lão Tư");
    wiki.summary(id, None, "Bị sẹo ở cổ tay.");
    wiki.catch_up();
    wiki.vault
        .write(DbFile::Index, |tx| {
            tx.execute_batch(
                "DELETE FROM search_postings WHERE rowid IN (
                   SELECT fts_rowid FROM search_sources
                   WHERE source_kind = 'wiki_profile' AND segment_key <> '');
                 DELETE FROM search_sources WHERE source_kind = 'wiki_profile' AND segment_key <> '';
                 UPDATE search_meta SET projected_sources = 'm02_wiki/wiki_profile' || char(10) || 'n3/doc';",
            )?;
            Ok(())
        })
        .unwrap();
    assert!(wiki.search(json!({ "text": "sẹo cổ tay" })).index_updating);
    let before = search_status(&wiki.vault).unwrap().generation.unwrap();
    wiki.catch_up();
    assert_eq!(wiki.found("sẹo cổ tay"), [id]);
    let rebuilt = search_status(&wiki.vault).unwrap();
    assert!(!rebuilt.updating);
    assert_eq!(rebuilt.generation, Some(before + 1));
    wiki.catch_up();
    assert_eq!(search_status(&wiki.vault).unwrap(), rebuilt);
}

/// Thêm một mục có bài rỗng trong giao dịch sẵn có, để dựng kho lớn không mất một giao dịch mỗi bài.
fn add_body(
    tx: &Transaction<'_>,
    context_id: ContextId,
    id: Uuid,
    code: &str,
) -> Result<DocTarget, AppError> {
    let request = EdDocCreateReq {
        op_id: OpId::new(),
        context_id,
        volume_id: None,
        title: String::new(),
        doc_kind: DocKind::Body,
        language_tag: "vi".into(),
    };
    let doc_id = create_doc(tx, request)?.doc_id;
    tx.execute(
        "INSERT INTO wiki_sections (profile_id, section_code, body_doc_id) VALUES (?1, ?2, ?3)",
        params![id.as_bytes(), code, doc_id.to_bytes()],
    )?;
    Ok(DocTarget { context_id, doc_id })
}

// Ca 7: 5.000 hồ sơ, mỗi hồ sơ 18 bài. Chạy: cargo test --release -p lilikan-core --lib \
// measures_search_on_many_profiles -- --ignored --nocapture
#[test]
#[ignore = "đo tốc độ, chạy tay ở bản release"]
fn measures_search_on_many_profiles() {
    const PROFILES: usize = 5_000;
    const SENTENCE: &str =
        "Chiều xuống chậm trên bến, Hòa khép cửa rồi ngồi nghe mưa rơi ngoài hiên";
    let wiki = Wiki::new();
    let codes: Vec<String> = wiki
        .vault
        .read(DbFile::Workspace, |conn| {
            let mut query = conn.prepare(
                "SELECT section_code FROM wiki_section_catalog WHERE scope_id = ?1 ORDER BY 1 LIMIT 18",
            )?;
            let codes = query.query_map([wiki.story.as_bytes()], |row| row.get(0))?;
            Ok(codes.collect::<Result<_, _>>()?)
        })
        .unwrap();
    assert_eq!(codes.len(), 18);
    let context = wiki
        .vault
        .read(DbFile::Workspace, |conn| owner_context(conn, wiki.story))
        .unwrap();
    for n in 0..PROFILES {
        let id = wiki.profile(&format!("Nhân vật {n}"));
        let scar = if n % 1000 == 7 {
            "bị sẹo"
        } else {
            "áo nâu"
        };
        wiki.summary(id, None, &format!("Người thứ {n}, {scar}, sống ở bến."));
        wiki.vault
            .write(DbFile::Workspace, |tx| {
                for (at, code) in codes.iter().enumerate() {
                    let target = add_body(tx, context, id, code)?;
                    let revision = body::read(tx, target)?.revision_id;
                    let mark = if n % 1000 == 7 && at == 9 {
                        "cổ tay"
                    } else {
                        "vai"
                    };
                    let text = format!("{SENTENCE}. Mục {at}, {mark}.");
                    body::save(tx, target, OpId::new(), revision, doc(&[&text]), &[], NOW)?;
                }
                Ok(())
            })
            .unwrap();
    }
    wiki.catch_up();
    for text in [
        "sẹo cổ tay",
        "seo co tay",
        "nhân vật 4007",
        "bến",
        "mưa áo",
        "mưa",
    ] {
        let mut times: Vec<_> = (0..20)
            .map(|_| {
                let started = Instant::now();
                let found = wiki.found(text).len();
                (started.elapsed(), found)
            })
            .collect();
        times.sort_unstable();
        eprintln!(
            "{text}: {} hồ sơ, giữa {:.1?}, p95 {:.1?}",
            times[0].1, times[10].0, times[18].0
        );
    }
}
