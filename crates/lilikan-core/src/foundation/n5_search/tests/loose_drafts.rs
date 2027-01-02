//! Nghiệm thu P-U04: nháp không có hàng vị trí vẫn là bản thảo. Mọi nháp ở đây tạo bằng `ed_doc_create`
//! và dời bằng `lib_draft_move`, không tự thêm hàng ở `doc_placements`.

use std::{
    collections::HashSet,
    num::NonZeroU32,
    time::{Duration, Instant},
};

use uuid::Uuid;

use crate::{
    common::id::{ContextId, DocId, OpId, StoryId, VolumeId},
    foundation::{
        n1_vault::storage::Vault,
        n2_library::{
            LibDraftListReq, LibDraftMoveReq, VaultArchiveReq, lib_draft_list, lib_draft_move,
            vault_archive,
        },
        n3_editor::{DocKind, DocTarget, EdDocCreateReq},
    },
};

use super::{
    super::{
        SearchCounts, SearchDocKind, SearchQueryReq, SearchQueryRes, SearchScope,
        SearchTargetPosition, SearchTargetStatus, SearchTargetVersion, resolve_search_target,
        search_query, search_status,
    },
    NOW,
    counts::SearchFixture,
    save,
};

const TERM: &str = "đò lật";
const DRAFT: SearchDocKind = SearchDocKind::Draft;
const CHAPTER: SearchDocKind = SearchDocKind::Chapter;

/// Bốn chỗ đứng của nháp ở Bảng ca 1.
struct Drafts {
    fixture: SearchFixture,
    volume: VolumeId,
    library: ContextId,
    loose: DocId,
    in_story: DocId,
    in_volume: DocId,
    moved: DocId,
}

impl Drafts {
    fn new() -> Self {
        let fixture = SearchFixture::new();
        let library = fixture.workspace.context;
        let volume = fixture.volume();
        let create = |context_id, volume_id, text: &str| {
            let doc = create(&fixture, context_id, volume_id, DocKind::Prose, TERM);
            save(&fixture.workspace.editor(), doc, text);
            doc.doc_id
        };
        let loose = create(library, None, "Đêm ấy đò lật ở khúc quanh");
        let in_story = create(fixture.context, None, "Người ta kể đò lật");
        let in_volume = create(fixture.context, Some(volume), "Chuyện đò lật năm xưa");
        let moved = create(library, None, "Sau hôm đò lật");
        move_to_story(&fixture, moved, fixture.story);
        fixture.index();
        Self {
            fixture,
            volume,
            library,
            loose,
            in_story,
            in_volume,
            moved,
        }
    }

    fn vault(&self) -> &Vault {
        self.fixture.workspace.vault()
    }

    fn search(&self, scope: SearchScope, kinds: Option<&[SearchDocKind]>) -> SearchQueryRes {
        self.fixture
            .query(TERM, scope, 100, kinds.map(<[SearchDocKind]>::to_vec))
    }

    fn story(&self) -> SearchScope {
        SearchScope::Context(self.fixture.context)
    }
}

fn create(
    fixture: &SearchFixture,
    context_id: ContextId,
    volume_id: Option<VolumeId>,
    doc_kind: DocKind,
    title: &str,
) -> DocTarget {
    let doc_id = fixture
        .workspace
        .editor()
        .ed_doc_create(EdDocCreateReq {
            op_id: OpId::new(),
            context_id,
            volume_id,
            title: title.into(),
            doc_kind,
            language_tag: "vi".into(),
        })
        .unwrap()
        .doc_id;
    DocTarget { context_id, doc_id }
}

fn move_to_story(fixture: &SearchFixture, doc_id: DocId, story_id: StoryId) {
    let req = LibDraftMoveReq {
        op_id: OpId::new(),
        doc_id,
        from_context_id: fixture.workspace.context,
        story_id,
        volume_id: None,
    };
    lib_draft_move(&fixture.workspace.editor(), req, NOW, &[]).unwrap();
}

/// Doc khớp ở tên (`true`) hoặc ở nội dung.
fn docs(result: &SearchQueryRes, by_title: bool) -> HashSet<Uuid> {
    let hits = result.hits.iter();
    hits.filter(|hit| hit.segment_key.is_empty() == by_title)
        .map(|hit| hit.source_id)
        .collect()
}

fn ids<const N: usize>(docs: [DocId; N]) -> HashSet<Uuid> {
    docs.map(|doc| doc.0).into()
}

// Bảng ca 1: cả bốn chỗ đứng của nháp đều ra, theo chữ và theo tên, và đếm là bản thảo.
#[test]
fn drafts_are_found_wherever_they_live() {
    let drafts = Drafts::new();
    let library = SearchScope::Context(drafts.library);
    let volume = SearchScope::Volume(drafts.fixture.context, drafts.volume);
    let in_story = ids([drafts.in_story, drafts.in_volume, drafts.moved]);
    for (scope, expected) in [
        (library, ids([drafts.loose])),
        (drafts.story(), in_story),
        (volume, ids([drafts.in_volume])),
        (
            SearchScope::Doc(drafts.library, drafts.loose),
            ids([drafts.loose]),
        ),
    ] {
        // Màn luôn gửi cả hai loại; bộ lọc ấy không được bỏ nháp nào.
        for kinds in [None, Some(&[CHAPTER, DRAFT][..]), Some(&[DRAFT][..])] {
            let result = drafts.search(scope, kinds);
            assert_eq!(docs(&result, false), expected, "{kinds:?}");
            assert_eq!(docs(&result, true), expected, "{kinds:?}");
            let counts = SearchCounts {
                segments: expected.len() as u64,
                drafts_matched: expected.len() as u64,
                ..SearchCounts::default()
            };
            assert_eq!(result.counts, counts, "{kinds:?}");
        }
    }
}

// Bảng ca 1: Tìm kiếm và danh sách bản thảo hiểu «bản thảo» như nhau.
#[test]
fn search_and_the_draft_list_agree() {
    let drafts = Drafts::new();
    let listed = |context_id, volume_id| -> HashSet<Uuid> {
        let req = LibDraftListReq {
            context_id,
            volume_id,
            offset: None,
            limit: None,
            sort: None,
        };
        let page = lib_draft_list(drafts.vault(), req).unwrap();
        page.drafts.iter().map(|draft| draft.doc_id.0).collect()
    };
    let found = |scope| docs(&drafts.search(scope, Some(&[DRAFT])), false);
    assert_eq!(
        found(SearchScope::Context(drafts.library)),
        listed(drafts.library, None)
    );
    let story = drafts.fixture.context;
    let mut in_story = listed(story, None);
    in_story.extend(listed(story, Some(drafts.volume)));
    assert_eq!(found(drafts.story()), in_story);
}

// Bảng ca 2: lọc một loại ra đúng loại và đúng số, dù loại nào chiếm đa số.
#[test]
fn kind_filters_count_loose_drafts_on_either_side() {
    for (chapters, loose) in [(6, 2), (2, 6)] {
        let fixture = SearchFixture::new();
        for _ in 0..chapters {
            fixture.save(fixture.chapter(None).doc_id, TERM, 1);
        }
        for _ in 0..loose {
            fixture.save(fixture.doc("Nháp", DocKind::Prose, None), TERM, 1);
        }
        fixture.index();
        let story = SearchScope::Context(fixture.context);
        let search = |kinds: &[SearchDocKind]| fixture.query(TERM, story, 100, Some(kinds.into()));

        let counts = |chapters_matched, drafts_matched| SearchCounts {
            segments: chapters_matched + drafts_matched,
            chapters_matched,
            chapters_in_scope: chapters,
            drafts_matched,
        };
        for (kinds, expected) in [
            (&[DRAFT][..], counts(0, loose)),
            (&[CHAPTER][..], counts(chapters, 0)),
            (&[CHAPTER, DRAFT][..], counts(chapters, loose)),
        ] {
            let result = search(kinds);
            assert_eq!(result.counts, expected, "{kinds:?}");
            assert_eq!(result.hits.len() as u64, expected.segments, "{kinds:?}");
        }
    }
}

// Bảng ca 3 · hồi quy, xanh trên mã cũ: nháp đã Lưu trữ không ra; thân của ý tưởng và hồ sơ (`body`), dàn ý,
// tư liệu không thành bản thảo.
#[test]
fn archived_drafts_and_other_docs_are_not_drafts() {
    let drafts = Drafts::new();
    let fixture = &drafts.fixture;
    let workspace = &fixture.workspace;
    let others = [DocKind::Body, DocKind::Outline, DocKind::Material].map(|kind| {
        let doc = create(fixture, drafts.library, None, kind, "Ghi chép");
        save(&workspace.editor(), doc, TERM);
        doc.doc_id
    });
    let request = VaultArchiveReq {
        op_id: OpId::new(),
        object_id: drafts.loose.0,
        undo_of_op_id: None,
        hide_turns: None,
    };
    vault_archive(drafts.vault(), &workspace.editor(), request, NOW, &[], &[]).unwrap();
    fixture.index();

    let library = SearchScope::Context(drafts.library);
    for kinds in [&[DRAFT][..], &[CHAPTER, DRAFT][..]] {
        let result = drafts.search(library, Some(kinds));
        assert!(result.hits.is_empty(), "{:?}", result.hits);
        assert_eq!(result.counts, SearchCounts::default());
    }
    let unfiltered = drafts.search(library, None);
    assert_eq!(docs(&unfiltered, false), ids(others));
    assert_eq!(unfiltered.counts, SearchCounts::default());
}

// Bảng ca 4: kết quả ở nháp rời giải được về đúng bài, đúng đoạn, đúng chữ.
#[test]
fn a_loose_draft_hit_opens_at_its_segment() {
    let drafts = Drafts::new();
    let result = drafts.search(SearchScope::Context(drafts.library), Some(&[DRAFT]));
    let hit = result.hits.iter().find(|hit| !hit.segment_key.is_empty());
    let hit = hit.expect("the loose draft matches by text");
    for version in [
        SearchTargetVersion::HitRevision,
        SearchTargetVersion::MainTip,
    ] {
        let target = resolve_search_target(drafts.vault(), hit, version).unwrap();
        assert_eq!(target.doc_id, drafts.loose);
        assert_eq!(target.status, SearchTargetStatus::Matched);
        let at_match = SearchTargetPosition::Segment {
            segment_key: "/content/0".into(),
            offset_utf16: "Đêm ấy ".encode_utf16().count(),
        };
        assert_eq!(target.position, Some(at_match));
    }
}

// Bảng ca 5: chỉ mục của kho có từ trước đã giữ chữ của nháp rời, nên mở lại là ra, không dựng lại.
#[test]
fn an_existing_vault_needs_no_rebuild() {
    let mut drafts = Drafts::new();
    let before = search_status(drafts.vault()).unwrap();
    assert!(!before.updating);
    drafts.fixture.workspace.close();
    let vault = Vault::open(&drafts.fixture.workspace.directory).unwrap();
    let result = search_query(
        &vault,
        SearchQueryReq {
            query: TERM,
            scope: SearchScope::Context(drafts.library),
            limit: NonZeroU32::new(10).unwrap(),
            doc_kinds: Some(vec![DRAFT]),
            sources: None,
        },
    )
    .unwrap();
    assert_eq!(docs(&result, false), ids([drafts.loose]));
    let after = search_status(&vault).unwrap();
    assert_eq!(after.generation, before.generation);
    assert_eq!(after.analyzer_version, before.analyzer_version);
}

// Bảng ca 9: 3.000 Chương, 500 nháp, 2.000 thân của hồ sơ. Nháp trong Quyển thì mã trước P-U04 cũng tìm ra, nên
// so được cùng một lượng việc; nháp ngoài Quyển thì mã cũ bỏ qua.
#[test]
#[ignore = "measurement, run in release"]
fn measure_kind_filters_with_drafts_in_a_volume() {
    measure_kind_filters(true);
}

#[test]
#[ignore = "measurement, run in release"]
fn measure_kind_filters_with_loose_drafts() {
    measure_kind_filters(false);
}

fn measure_kind_filters(in_volume: bool) {
    let fixture = SearchFixture::new();
    let volume = in_volume.then(|| fixture.volume());
    for index in 0..3_000 {
        let doc = fixture.chapter(None).doc_id;
        fixture.save(doc, if index % 3 == 0 { TERM } else { "bến vắng" }, 2);
    }
    for (kind, count, volume) in [(DocKind::Prose, 500, volume), (DocKind::Body, 2_000, None)] {
        for _ in 0..count {
            fixture.save(fixture.doc("Ghi chép", kind, volume), TERM, 1);
        }
    }
    fixture.index();
    let story = SearchScope::Context(fixture.context);
    for (name, kinds) in [
        ("every doc", None),
        ("both kinds", Some(vec![CHAPTER, DRAFT])),
        ("chapters", Some(vec![CHAPTER])),
        ("drafts", Some(vec![DRAFT])),
    ] {
        let mut drafts_matched = 0;
        let mut times: Vec<Duration> = (0..100)
            .map(|_| {
                let started = Instant::now();
                let result = fixture.query(TERM, story, 100, kinds.clone());
                drafts_matched = result.counts.drafts_matched;
                started.elapsed()
            })
            .collect();
        times.sort_unstable();
        eprintln!(
            "{name}: median {:.2?}, p95 {:.2?}, {drafts_matched} drafts",
            times[50], times[95]
        );
    }
}
