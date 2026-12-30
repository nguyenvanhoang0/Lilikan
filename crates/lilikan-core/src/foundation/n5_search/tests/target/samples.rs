use std::collections::HashMap;
use std::sync::atomic::AtomicBool;

use serde::Deserialize;
use serde_json::Value;
use uuid::Uuid;

use crate::foundation::n3_editor::{DocTarget, Editor};
use crate::foundation::n4_versions::{VerCreateReq, ver_create};

use super::super::super::{
    SearchQueryReq, SearchScope, SearchTargetStatus, SearchTargetVersion, resolve_search_target,
    run_search_index, search_query, start_search_rebuild,
};
use super::super::{
    BATCH_LIMIT, NOW, OpId, Workspace, rebuild_jobs::wait_until_idle, scopes::StoryContext,
};
use super::{exact, paragraph, position, save_content};

#[derive(Deserialize)]
struct Corpus {
    #[serde(rename = "truyen")]
    stories: Vec<Story>,
}

#[derive(Deserialize)]
struct Story {
    id: Uuid,
    #[serde(rename = "chuong")]
    chapters: Vec<Chapter>,
}

#[derive(Deserialize)]
struct Chapter {
    #[serde(rename = "doc")]
    docs: Vec<SampleDoc>,
}

#[derive(Deserialize)]
struct SampleDoc {
    id: Uuid,
    #[serde(rename = "ten")]
    title: String,
    #[serde(rename = "doan")]
    paragraphs: Vec<String>,
    #[serde(rename = "nhanh_cu")]
    old: Option<SampleVersion>,
    #[serde(rename = "ban_cho_chi_muc")]
    pending: Option<Vec<String>>,
    #[serde(rename = "da_doi")]
    moved: Option<Move>,
}

#[derive(Deserialize)]
struct SampleVersion {
    #[serde(rename = "ten")]
    title: String,
    #[serde(rename = "doan")]
    paragraphs: Vec<String>,
}

#[derive(Deserialize)]
struct Move {
    #[serde(rename = "tu")]
    from: Uuid,
    #[serde(rename = "chi_muc_bat_kip")]
    indexed: bool,
}

#[derive(Deserialize)]
struct Queries {
    #[serde(rename = "cac_truy_van")]
    queries: Vec<Query>,
}

#[derive(Deserialize)]
struct Query {
    id: String,
    #[serde(rename = "truy_van")]
    text: String,
    #[serde(rename = "pham_vi")]
    scope: Scope,
    #[serde(rename = "ket_qua_mong_doi")]
    expected: Vec<Expected>,
}

#[derive(Deserialize)]
struct Scope {
    #[serde(flatten)]
    kind: ScopeKind,
    #[serde(rename = "trang_thai", default)]
    stage: Stage,
}

#[derive(Deserialize)]
#[serde(tag = "loai", content = "id")]
enum ScopeKind {
    #[serde(rename = "kho")]
    Vault,
    #[serde(rename = "truyen")]
    Story(Uuid),
    #[serde(rename = "doc")]
    Doc(Uuid),
}

#[derive(Clone, Copy, Default, Deserialize, PartialEq, Eq)]
enum Stage {
    #[default]
    Current,
    #[serde(rename = "truoc_doi")]
    BeforeMove,
    #[serde(rename = "truoc_luu")]
    BeforeSave,
    #[serde(rename = "sau_lap_chi_muc")]
    Indexed,
}

#[derive(Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
struct Expected {
    doc_id: Uuid,
    #[serde(rename = "doan")]
    paragraph: usize,
    offset_utf16: usize,
}

struct LoadedDoc {
    sample: SampleDoc,
    target: DocTarget,
    revision: Uuid,
    story: Uuid,
    current_story: Uuid,
}

fn save_paragraphs(editor: &Editor, target: DocTarget, paragraphs: &[String]) -> Uuid {
    let nodes = paragraphs
        .iter()
        .enumerate()
        .map(|(index, text)| paragraph(&format!("p{index}"), text))
        .collect::<Vec<Value>>();
    save_content(editor, target, Value::Array(nodes))
}

fn load_doc(
    workspace: &Workspace,
    stories: &HashMap<Uuid, StoryContext>,
    story: Uuid,
    sample: SampleDoc,
) -> LoadedDoc {
    let current_story = sample.moved.as_ref().map_or(story, |moved| moved.from);
    let editor = workspace.editor();
    let target = stories[&current_story].doc(&editor, &sample.title);
    if let Some(old) = &sample.old {
        let revision = save_paragraphs(&editor, target, &old.paragraphs);
        ver_create(
            workspace.vault(),
            VerCreateReq {
                op_id: OpId::new(),
                context_id: target.context_id,
                doc_id: target.doc_id,
                expected_rev: revision,
                source_revision_id: None,
                label: Some(old.title.clone()),
            },
            NOW,
        )
        .unwrap();
    }
    let revision = save_paragraphs(&editor, target, &sample.paragraphs);
    LoadedDoc {
        sample,
        target,
        revision,
        story,
        current_story,
    }
}

fn run_queries(workspace: &Workspace, queries: &[Query], docs: &[LoadedDoc], stage: Stage) {
    for query in queries.iter().filter(|query| query.scope.stage == stage) {
        let mut resolved = Vec::new();
        for doc in docs.iter().filter(|doc| match query.scope.kind {
            ScopeKind::Vault => true,
            ScopeKind::Story(id) => doc.current_story == id,
            ScopeKind::Doc(id) => doc.sample.id == id,
        }) {
            let hits = search_query(
                workspace.vault(),
                SearchQueryReq {
                    query: &query.text,
                    scope: SearchScope::Doc(doc.target.context_id, doc.target.doc_id),
                    limit: BATCH_LIMIT,
                    doc_kinds: None,
                    source_parts: None,
                },
            )
            .unwrap()
            .hits;
            for hit in hits {
                let opened = exact(workspace, &hit);
                assert_eq!(opened.status, SearchTargetStatus::Matched, "{}", query.id);
                assert_eq!(opened.revision_id, Some(doc.revision), "{}", query.id);
                assert_eq!(opened.doc_id, doc.target.doc_id, "{}", query.id);
                let index: usize = hit
                    .segment_key
                    .strip_prefix("/content/")
                    .unwrap()
                    .parse()
                    .unwrap();
                let range = hit.match_utf16.unwrap();
                let paragraphs = match (stage, &doc.sample.pending) {
                    (Stage::Indexed, Some(pending)) => pending,
                    _ => &doc.sample.paragraphs,
                };
                assert_eq!(hit.excerpt, paragraphs[index], "{}", query.id);
                assert_eq!(
                    opened.position,
                    position(&hit.segment_key, range.start),
                    "{}",
                    query.id
                );
                resolved.push(Expected {
                    doc_id: doc.sample.id,
                    paragraph: index,
                    offset_utf16: range.start,
                });
            }
        }
        resolved.sort();
        let mut expected: Vec<_> = query.expected.iter().collect();
        expected.sort();
        // P-C15 so đích đã mở; thứ tự xếp hạng vẫn được kiểm ở P-C12/P-D04.
        assert_eq!(
            resolved.iter().collect::<Vec<_>>(),
            expected,
            "{}",
            query.id
        );
    }
}

fn move_docs(
    workspace: &Workspace,
    stories: &HashMap<Uuid, StoryContext>,
    docs: &mut [LoadedDoc],
    indexed: bool,
) {
    for doc in docs.iter_mut().filter(|doc| {
        doc.sample
            .moved
            .as_ref()
            .is_some_and(|moved| moved.indexed == indexed)
    }) {
        let to = &stories[&doc.story];
        stories[&doc.current_story].move_doc_to(workspace, doc.target, to);
        doc.target.context_id = to.context;
        doc.current_story = doc.story;
    }
}

fn update(workspace: &Workspace) {
    run_search_index(
        workspace.search(),
        BATCH_LIMIT,
        NOW,
        &AtomicBool::new(false),
    )
    .unwrap();
}

// Nghiệm thu P-C15: dùng cả hai JSON của P-D04, tìm thật rồi mở từng hit trong đúng mốc.
#[test]
fn opens_all_d04_sample_query_destinations() {
    let corpus: Corpus = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/hop-dong/mau-tim/kho_mau.json"
    )))
    .unwrap();
    let queries: Queries = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/hop-dong/mau-tim/truy_van_mau.json"
    )))
    .unwrap();
    let workspace = Workspace::new();
    let stories = corpus
        .stories
        .iter()
        .map(|story| (story.id, StoryContext::new(&workspace)))
        .collect::<HashMap<_, _>>();
    let mut docs = Vec::new();
    for story in corpus.stories {
        for doc in story.chapters.into_iter().flat_map(|chapter| chapter.docs) {
            docs.push(load_doc(&workspace, &stories, story.id, doc));
        }
    }
    update(&workspace);
    run_queries(&workspace, &queries.queries, &docs, Stage::BeforeMove);

    let moved = docs
        .iter()
        .find(|doc| doc.sample.moved.as_ref().is_some_and(|m| m.indexed))
        .unwrap();
    let stale = search_query(
        workspace.vault(),
        SearchQueryReq {
            query: &moved.sample.paragraphs[0],
            scope: SearchScope::Doc(moved.target.context_id, moved.target.doc_id),
            limit: BATCH_LIMIT,
            doc_kinds: None,
            source_parts: None,
        },
    )
    .unwrap()
    .hits
    .remove(0);
    move_docs(&workspace, &stories, &mut docs, true);
    assert_eq!(
        resolve_search_target(workspace.vault(), &stale, SearchTargetVersion::HitRevision)
            .unwrap_err()
            .code,
        "notfound.object"
    );
    start_search_rebuild(workspace.search(), BATCH_LIMIT, NOW).unwrap();
    wait_until_idle(workspace.search());
    move_docs(&workspace, &stories, &mut docs, false);
    run_queries(&workspace, &queries.queries, &docs, Stage::BeforeSave);

    let editor = workspace.editor();
    for doc in &mut docs {
        if let Some(pending) = &doc.sample.pending {
            doc.revision = save_paragraphs(&editor, doc.target, pending);
        }
    }
    run_queries(&workspace, &queries.queries, &docs, Stage::Current);
    update(&workspace);
    run_queries(&workspace, &queries.queries, &docs, Stage::Indexed);
}
