use std::{
    num::NonZeroU32,
    sync::{Arc, atomic::AtomicBool},
};

use rusqlite::params;
use serde_json::json;

use crate::{
    common::id::{ChapterId, ContextId, DocId, OpId, StoryId, VolumeId},
    foundation::{
        n1_vault::storage::DbFile,
        n2_library::{
            LibChapterCreateReq, LibChapterCreateRes, LibStoryCreateReq, LibVolumeCreateReq,
            create_chapter_fixture, create_story_fixture, lib_volume_create,
        },
        n3_editor::{DocKind, DocTarget, EdDocCreateReq},
    },
};

use super::super::{
    SearchCounts, SearchDocKind, SearchQueryReq, SearchQueryRes, SearchScope, run_search_index,
    search_query,
};
use super::{BATCH_LIMIT, NOW, Workspace, save_content};

const TERM: &str = "chim";
const FOLDED_MATCH: &str = "chìm";

pub(super) struct SearchFixture {
    pub(super) workspace: Workspace,
    pub(super) story: StoryId,
    pub(super) context: ContextId,
}

impl SearchFixture {
    pub(super) fn new() -> Self {
        let workspace = Workspace::new();
        let story = create_story_fixture(
            workspace.vault(),
            LibStoryCreateReq { op_id: OpId::new() },
            NOW,
        )
        .unwrap()
        .story_id;
        let context = workspace
            .vault()
            .read(DbFile::Workspace, |conn| {
                Ok(conn.query_row(
                    "SELECT context_id FROM contexts WHERE scope_id = ?1 AND context_kind = 'main'",
                    [story.to_bytes()],
                    |row| row.get(0).map(ContextId::from_bytes),
                )?)
            })
            .unwrap();
        Self {
            workspace,
            story,
            context,
        }
    }

    pub(super) fn volume(&self) -> VolumeId {
        lib_volume_create(
            self.workspace.vault(),
            LibVolumeCreateReq {
                op_id: OpId::new(),
                story_id: self.story,
            },
            NOW,
        )
        .unwrap()
        .volume_id
    }

    pub(super) fn chapter(&self, volume_id: Option<VolumeId>) -> LibChapterCreateRes {
        create_chapter_fixture(
            self.workspace.vault(),
            LibChapterCreateReq {
                op_id: OpId::new(),
                story_id: self.story,
                context_id: Some(self.context),
                volume_id,
            },
            NOW,
        )
        .unwrap()
    }

    pub(super) fn doc(&self, title: &str, doc_kind: DocKind, volume_id: Option<VolumeId>) -> DocId {
        self.workspace
            .editor()
            .ed_doc_create(EdDocCreateReq {
                op_id: OpId::new(),
                context_id: self.context,
                volume_id,
                title: title.into(),
                doc_kind,
                language_tag: "vi".into(),
            })
            .unwrap()
            .doc_id
    }

    pub(super) fn attach(&self, doc: DocId, chapter: ChapterId, role: &str) {
        self.workspace
            .vault()
            .write(DbFile::Workspace, |tx| {
                let context_id = self.context.to_bytes();
                let doc_id = doc.to_bytes();
                tx.execute(
                    "DELETE FROM doc_placements WHERE context_id = ?1 AND doc_id = ?2",
                    params![context_id, doc_id],
                )?;
                tx.execute(
                    "INSERT INTO chapter_docs (context_id, chapter_id, doc_id, role_code)
                 VALUES (?1, ?2, ?3, ?4)",
                    params![context_id, chapter.to_bytes(), doc_id, role],
                )?;
                Ok(())
            })
            .unwrap();
    }

    pub(super) fn save(&self, doc_id: DocId, term: &str, segments: usize) {
        let paragraphs = (0..segments)
            .map(|i| {
                json!({
                    "type": "paragraph",
                    "attrs": { "id": format!("p{i}") },
                    "content": [{ "type": "text", "text": term }],
                })
            })
            .collect();
        save_content(
            &self.workspace.editor(),
            DocTarget {
                context_id: self.context,
                doc_id,
            },
            serde_json::Value::Array(paragraphs),
        );
    }

    pub(super) fn archive_chapter_only(&self, chapter: ChapterId) {
        // Giữ Doc và posting đang hoạt động để buộc truy vấn loại theo Chương trong Workspace.
        self.workspace
            .vault()
            .write(DbFile::Workspace, |tx| {
                let op_id = OpId::new().to_bytes();
                tx.execute(
                    "INSERT INTO archive_ops
                    (op_id, op_kind, root_object_id, requested_utc_ms, done_utc_ms)
                 VALUES (?1, 'archive', ?2, ?3, ?3)",
                    params![op_id, chapter.to_bytes(), NOW],
                )?;
                assert_eq!(
                    tx.execute(
                        "UPDATE objects SET lifecycle = 'archived', archive_op_id = ?2
                 WHERE object_id = ?1 AND lifecycle = 'active'",
                        params![chapter.to_bytes(), op_id],
                    )?,
                    1
                );
                Ok(())
            })
            .unwrap();
    }

    pub(super) fn index(&self) {
        run_search_index(
            self.workspace.search(),
            BATCH_LIMIT,
            NOW,
            &Arc::new(AtomicBool::new(false)),
        )
        .unwrap();
    }

    pub(super) fn query(
        &self,
        text: &str,
        scope: SearchScope,
        limit: u32,
        doc_kinds: Option<Vec<SearchDocKind>>,
    ) -> SearchQueryRes {
        search_query(
            self.workspace.vault(),
            SearchQueryReq {
                query: text,
                scope,
                limit: NonZeroU32::new(limit).unwrap(),
                doc_kinds,
                sources: None,
            },
        )
        .unwrap()
    }

    pub(super) fn all(&self, limit: u32, kinds: Option<Vec<SearchDocKind>>) -> SearchQueryRes {
        self.query(TERM, SearchScope::Context(self.context), limit, kinds)
    }
}

// Nghiệm thu P-C18: 120 đoạn, 40 Chương, chỉ trả tối đa 50 hit sau lọc.
#[test]
fn counts_all_matching_segments_past_the_limit() {
    let fixture = SearchFixture::new();
    for i in 0..40 {
        let chapter = fixture.chapter(None);
        if i < 7 {
            fixture.save(chapter.doc_id, FOLDED_MATCH, 15);
        }
    }
    let volume = fixture.volume();
    let drafts: Vec<_> = (0..3)
        .map(|_| fixture.doc("Nháp", DocKind::Prose, Some(volume)))
        .collect();
    for draft in &drafts {
        fixture.save(*draft, TERM, 5);
    }
    fixture.index();

    let all = fixture.all(120, None);
    assert_eq!(all.hits.len(), 120);
    assert!(
        drafts.iter().any(|draft| draft.0 == all.hits[0].source_id),
        "A draft should rank before chapters"
    );
    let filtered = fixture.all(50, Some(vec![SearchDocKind::Chapter]));
    assert_eq!(filtered.hits.len(), 50);
    assert!(
        !filtered
            .hits
            .iter()
            .any(|hit| drafts.iter().any(|draft| draft.0 == hit.source_id))
    );
    assert_eq!(
        filtered.counts,
        SearchCounts {
            segments: 105,
            chapters_matched: 7,
            chapters_in_scope: 40,
            drafts_matched: 0,
        }
    );
    assert_eq!(
        fixture.all(50, None).counts,
        SearchCounts {
            segments: 120,
            chapters_matched: 7,
            chapters_in_scope: 40,
            drafts_matched: 3,
        }
    );
}

// Nghiệm thu P-C18: 60 hit Chương xếp trước Nháp nhưng lọc Nháp vẫn trả đủ.
#[test]
fn filters_drafts_before_applying_the_limit() {
    let fixture = SearchFixture::new();
    let chapter = fixture.chapter(None);
    let draft = fixture.doc("Nháp", DocKind::Prose, Some(fixture.volume()));
    fixture.save(chapter.doc_id, TERM, 60);
    fixture.save(draft, FOLDED_MATCH, 2);
    fixture.index();

    let unfiltered = fixture.all(62, None);
    assert_eq!(unfiltered.hits.len(), 62);
    assert!(
        unfiltered.hits[..60]
            .iter()
            .all(|hit| hit.source_id == chapter.doc_id.0)
    );
    let filtered = fixture.all(2, Some(vec![SearchDocKind::Draft]));
    assert_eq!(
        filtered
            .hits
            .iter()
            .map(|hit| hit.source_id)
            .collect::<Vec<_>>(),
        [draft.0; 2]
    );
    assert_eq!(
        filtered.counts,
        SearchCounts {
            segments: 2,
            chapters_matched: 0,
            chapters_in_scope: 1,
            drafts_matched: 1,
        }
    );
}

// Nghiệm thu P-C18: mẫu số của Quyển loại Chương đã Lưu trữ và Chương ngoài Quyển.
#[test]
fn counts_active_chapters_only_within_the_volume() {
    let fixture = SearchFixture::new();
    let volume = fixture.volume();
    let chapter = fixture.chapter(Some(volume));
    let archived = fixture.chapter(Some(volume));
    fixture.chapter(None);
    fixture.save(chapter.doc_id, TERM, 1);
    fixture.index();
    fixture.archive_chapter_only(archived.chapter_id);

    let result = fixture.query(TERM, SearchScope::Volume(fixture.context, volume), 10, None);
    assert_eq!(result.hits.len(), 1);
    assert_eq!(result.counts.chapters_in_scope, 1);
    assert_eq!(fixture.all(10, None).counts.chapters_in_scope, 2);
}

// Nghiệm thu P-C18: loại posting của Chương đã Lưu trữ kể cả khi Doc còn active.
#[test]
fn drops_postings_of_archived_chapters_while_their_docs_are_active() {
    let fixture = SearchFixture::new();
    let chapter = fixture.chapter(None);
    fixture.save(chapter.doc_id, TERM, 1);
    fixture.index();
    assert_eq!(fixture.all(10, None).hits.len(), 1);
    fixture.archive_chapter_only(chapter.chapter_id);

    let result = fixture.all(10, None);
    assert!(result.hits.is_empty());
    assert_eq!(result.counts, SearchCounts::default());
}

// Nghiệm thu P-C18: dàn ý, tư liệu chỉ hiện khi không lọc và không vào số đếm. Từ P-G25 ca 10b, bản dịch
// là kết quả ở Chương của nó, kèm ngôn ngữ, và có vào số đếm. Từ P-U04, nháp chưa có vị trí cũng là bản thảo.
#[test]
fn counts_only_prose_in_chapter_roles() {
    let fixture = SearchFixture::new();
    let main = fixture.chapter(None);
    let second = fixture.chapter(None);
    let part = fixture.doc("Phần", DocKind::Prose, None);
    let outline = fixture.doc("Dàn ý", DocKind::Outline, None);
    let translation = fixture.doc("Bản dịch", DocKind::Prose, None);
    let material = fixture.doc("Tư liệu", DocKind::Material, None);
    let unplaced = fixture.doc("Chưa đặt", DocKind::Prose, None);
    fixture.attach(part, main.chapter_id, "part");
    fixture.attach(outline, second.chapter_id, "part");
    fixture.attach(translation, second.chapter_id, "translation");
    for doc in [main.doc_id, part, outline, translation, material, unplaced] {
        fixture.save(doc, TERM, 1);
    }
    fixture.index();

    let filtered = fixture.all(10, Some(vec![SearchDocKind::Chapter]));
    assert_eq!(filtered.hits.len(), 3);
    assert!(
        filtered
            .hits
            .iter()
            .all(|hit| [main.doc_id.0, part.0, translation.0].contains(&hit.source_id))
    );
    for hit in &filtered.hits {
        assert_eq!(hit.language_tag.is_some(), hit.source_id == translation.0);
    }
    let counts = |segments, drafts_matched| SearchCounts {
        segments,
        chapters_matched: 2,
        chapters_in_scope: 2,
        drafts_matched,
    };
    assert_eq!(filtered.counts, counts(3, 0));
    let unfiltered = fixture.all(10, None);
    assert_eq!(unfiltered.hits.len(), 6);
    assert_eq!(unfiltered.counts, counts(4, 1));
}

// Nghiệm thu P-C18: hồi quy, mã cũ trả danh sách rỗng; số đếm mới cũng phải bằng 0.
#[test]
fn blank_query_returns_no_hits_and_zero_counts() {
    let fixture = SearchFixture::new();
    let chapter = fixture.chapter(None);
    fixture.save(chapter.doc_id, TERM, 1);
    fixture.index();

    let result = fixture.query(" \n", SearchScope::Context(fixture.context), 10, None);
    assert!(result.hits.is_empty());
    assert_eq!(result.counts, SearchCounts::default());
}

// Nghiệm thu P-C18: khớp riêng tiêu đề vẫn có hit, nhưng chưa có đoạn khớp.
#[test]
fn does_not_count_a_title_only_hit_as_a_segment() {
    let fixture = SearchFixture::new();
    let draft = fixture.doc(TERM, DocKind::Prose, Some(fixture.volume()));
    fixture.index();

    let result = fixture.all(10, Some(vec![SearchDocKind::Draft]));
    assert_eq!(result.hits.len(), 1);
    assert_eq!(result.hits[0].source_id, draft.0);
    assert!(result.hits[0].segment_key.is_empty());
    assert_eq!(result.counts, SearchCounts::default());
}

// Nghiệm thu P-C33 dòng 11 (P-C18): đoạn của bản cũ đứng sau chỗ đủ hit không được đếm thẳng
// từ chỉ mục, vì chữ ở bản hiện hành đã khác.
#[test]
fn does_not_count_changed_text_before_the_index_catches_up() {
    let fixture = SearchFixture::new();
    let current = fixture.chapter(None);
    let changed = fixture.chapter(None);
    fixture.save(current.doc_id, TERM, 1);
    fixture.save(changed.doc_id, FOLDED_MATCH, 2);
    fixture.index();
    assert_eq!(fixture.all(1, None).counts.segments, 3);

    fixture.save(changed.doc_id, "mây", 2);
    let result = fixture.all(1, None);
    assert_eq!(result.hits[0].source_id, current.doc_id.0);
    assert_eq!(
        result.counts,
        SearchCounts {
            segments: 1,
            chapters_matched: 1,
            chapters_in_scope: 2,
            drafts_matched: 0,
        }
    );
}

// Nghiệm thu P-C33 dòng 11 (P-C18): giới hạn cũng là cỡ bộ nhớ đệm nội dung. Ở mức 1, mỗi bản
// thảo sau bản đầu đều phải đọc lại mà không mất số đếm.
#[test]
fn counts_the_whole_scope_when_only_one_hit_is_returned() {
    let fixture = SearchFixture::new();
    // Số đoạn khác nhau để mỗi bản một nội dung. Trùng nội dung thì chung một ô nhớ đệm.
    for segments in 1..=3 {
        fixture.save(fixture.chapter(None).doc_id, TERM, segments);
    }
    let volume = fixture.volume();
    let draft = fixture.doc("Nháp", DocKind::Prose, Some(volume));
    fixture.save(draft, TERM, 4);
    fixture.index();

    let result = fixture.all(1, None);
    assert_eq!(result.hits.len(), 1);
    assert_eq!(
        result.counts,
        SearchCounts {
            segments: 10,
            chapters_matched: 3,
            chapters_in_scope: 3,
            drafts_matched: 1,
        }
    );
}
