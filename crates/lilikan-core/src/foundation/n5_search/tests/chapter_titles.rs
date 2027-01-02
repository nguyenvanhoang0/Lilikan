//! Nghiệm thu P-G16: Tìm kiếm ra theo tên Chương, và tên trong chỉ mục theo kịp mọi lượt đổi.

use rusqlite::params;
use uuid::Uuid;

use crate::{
    common::id::{ChapterId, DocId, OpId},
    foundation::{
        n1_vault::storage::DbFile,
        n2_library::{
            LibChapterUpdateReq, LibDraftToChapterReq, VaultArchiveReq, VaultRestoreReq,
            lib_chapter_update, lib_draft_to_chapter, vault_archive, vault_restore,
        },
        n3_editor::DocKind,
    },
};

use super::super::{
    SearchHit, SearchScope, SearchTargetPosition, SearchTargetStatus, SearchTargetVersion,
    resolve_search_target,
};
use super::{NOW, counts::SearchFixture};

const TITLE: &str = "Cầu Bến Gió";

impl SearchFixture {
    fn rename_chapter(&self, chapter_id: ChapterId, title: &str) {
        lib_chapter_update(
            self.workspace.vault(),
            LibChapterUpdateReq {
                op_id: OpId::new(),
                story_id: self.story,
                chapter_id,
                title: Some(title.into()),
            },
            NOW,
        )
        .unwrap();
    }

    fn hits(&self, text: &str) -> Vec<SearchHit> {
        self.query(text, SearchScope::Context(self.context), 50, None)
            .hits
    }

    /// Số dòng tên của một Doc trong chỉ mục, kể cả dòng mà lượt tìm sẽ loại.
    fn title_rows(&self, doc_id: DocId) -> i64 {
        self.workspace
            .vault()
            .read(DbFile::Index, |index| {
                Ok(index.query_row(
                    "SELECT count(*) FROM search_sources WHERE source_id = ?1 AND segment_key = ''",
                    [doc_id.to_bytes()],
                    |row| row.get(0),
                )?)
            })
            .unwrap()
    }
}

fn places(hits: &[SearchHit]) -> Vec<(Uuid, &str)> {
    hits.iter()
        .map(|hit| (hit.source_id, hit.segment_key.as_str()))
        .collect()
}

// Nghiệm thu P-G16 ca 1: gõ tên Chương, có dấu và không dấu, thì Chương đó ra đầu tiên.
#[test]
fn chapter_is_found_by_its_title() {
    let fixture = SearchFixture::new();
    let chapter = fixture.chapter(None);
    fixture.save(chapter.doc_id, "Chiều xuống chậm", 1);
    let other = fixture.chapter(None);
    fixture.save(other.doc_id, "Qua cầu Bến Gió, cầu Bến Gió", 3);
    fixture.rename_chapter(chapter.chapter_id, TITLE);
    fixture.index();

    for query in [TITLE, "cau ben gio"] {
        let hits = fixture.hits(query);
        assert_eq!(hits.len(), 4, "{query}");
        let hit = &hits[0];
        assert_eq!(hit.source_id, chapter.doc_id.0);
        assert!(hit.segment_key.is_empty());
        assert_eq!(hit.excerpt, TITLE);
        assert_eq!(hit.match_utf16, Some(0..TITLE.encode_utf16().count()));
        assert_eq!(hit.chapter_title.as_deref(), Some(TITLE));
        assert_eq!(hit.title.as_deref(), Some(""));
    }

    let hit = &fixture.hits(TITLE)[0];
    for version in [
        SearchTargetVersion::HitRevision,
        SearchTargetVersion::MainTip,
    ] {
        let target = resolve_search_target(fixture.workspace.vault(), hit, version).unwrap();
        assert_eq!(target.doc_id, chapter.doc_id);
        assert_eq!(target.position, Some(SearchTargetPosition::Start));
        assert_eq!(target.status, SearchTargetStatus::Matched);
    }
}

// Nghiệm thu P-G16 ca 2: đổi tên và xóa tên Chương tới chỉ mục mà không cần lưu lại bài.
#[test]
fn renaming_a_chapter_reaches_the_index_without_saving_text() {
    let fixture = SearchFixture::new();
    let chapter = fixture.chapter(None);
    fixture.save(chapter.doc_id, "Chiều xuống chậm", 1);
    fixture.index();
    let title_hit = [(chapter.doc_id.0, "")];

    fixture.rename_chapter(chapter.chapter_id, TITLE);
    fixture.index();
    assert_eq!(places(&fixture.hits(TITLE)), title_hit);

    fixture.rename_chapter(chapter.chapter_id, "Đò sang sông");
    // Chỉ mục chưa theo kịp thì tên cũ đã không còn đúng, không được hiện.
    assert!(fixture.hits(TITLE).is_empty());
    fixture.index();
    assert!(fixture.hits(TITLE).is_empty());
    assert_eq!(places(&fixture.hits("do sang song")), title_hit);

    fixture.rename_chapter(chapter.chapter_id, "");
    fixture.index();
    assert!(fixture.hits("do sang song").is_empty());
    assert_eq!(fixture.title_rows(chapter.doc_id), 0);
    assert_eq!(fixture.hits("chiều xuống").len(), 1);
}

// Nghiệm thu P-G16 ca 2: bản thảo thành Chương giữ dòng khớp tên, rồi theo tên mới của Chương.
#[test]
fn draft_turned_into_a_chapter_keeps_its_title_match() {
    let fixture = SearchFixture::new();
    let draft = fixture.doc(TITLE, DocKind::Prose, None);
    fixture.save(draft, "Chiều xuống chậm", 1);
    fixture.index();
    assert_eq!(places(&fixture.hits(TITLE)), [(draft.0, "")]);

    let chapter_id = lib_draft_to_chapter(
        fixture.workspace.vault(),
        LibDraftToChapterReq {
            op_id: OpId::new(),
            context_id: fixture.context,
            doc_id: draft,
            volume_id: None,
            after_chapter_id: None,
        },
        NOW,
    )
    .unwrap()
    .chapter_id;
    fixture.index();
    let hits = fixture.hits(TITLE);
    assert_eq!(places(&hits), [(draft.0, "")]);
    assert_eq!(hits[0].chapter_title.as_deref(), Some(TITLE));
    assert_eq!(fixture.title_rows(draft), 1);

    fixture.rename_chapter(chapter_id, "Đò sang sông");
    fixture.index();
    assert!(fixture.hits(TITLE).is_empty());
    assert_eq!(places(&fixture.hits("đò sang sông")), [(draft.0, "")]);
}

// Nghiệm thu P-G16 ca 3: Chương ở Lưu trữ không ra theo tên, khôi phục thì ra lại.
#[test]
fn archived_chapter_is_not_found_by_title_until_restored() {
    let fixture = SearchFixture::new();
    let vault = fixture.workspace.vault();
    let chapter = fixture.chapter(None);
    fixture.rename_chapter(chapter.chapter_id, TITLE);
    fixture.index();
    assert_eq!(places(&fixture.hits(TITLE)), [(chapter.doc_id.0, "")]);

    let request = VaultArchiveReq {
        op_id: OpId::new(),
        object_id: chapter.chapter_id.0,
        undo_of_op_id: None,
        hide_turns: None,
    };
    vault_archive(vault, &fixture.workspace.editor(), request, NOW, &[], &[]).unwrap();
    assert!(fixture.hits(TITLE).is_empty());
    fixture.index();
    assert!(fixture.hits(TITLE).is_empty());

    let request = VaultRestoreReq {
        op_id: OpId::new(),
        object_id: chapter.chapter_id.0,
        outside_volume: false,
    };
    vault_restore(vault, request, NOW, &[], &[]).unwrap();
    fixture.index();
    assert_eq!(places(&fixture.hits(TITLE)), [(chapter.doc_id.0, "")]);
}

// Nghiệm thu P-G16 ca 7: khớp trọn tên, rồi một phần tên, rồi mới tới nội dung.
// Hồi quy: số đoạn không đếm dòng khớp tên.
#[test]
fn title_matches_come_before_every_content_match() {
    let fixture = SearchFixture::new();
    // Nội dung ngắn và đúng cả dấu nên điểm FTS và ưu tiên dấu đều hơn dòng khớp một phần tên.
    let content = fixture.chapter(None);
    fixture.save(content.doc_id, "Bến Gió", 4);
    let unaccented = fixture.chapter(None);
    fixture.save(unaccented.doc_id, "ben gio", 4);
    let partial = fixture.chapter(None);
    fixture.rename_chapter(partial.chapter_id, "Đêm mưa đi qua cây Cầu Bến Gió");
    let whole = fixture.chapter(None);
    fixture.rename_chapter(whole.chapter_id, "Bến Gió");
    let draft = fixture.doc("Nháp Bến Gió", DocKind::Prose, None);
    fixture.index();

    for (query, contents) in [("Bến Gió", 4), ("ben gio", 8)] {
        let story = SearchScope::Context(fixture.context);
        let result = fixture.query(query, story, 50, None);
        let found = places(&result.hits);
        assert_eq!(found[0], (whole.doc_id.0, ""), "{query}");
        let mut partials = found[1..3].to_vec();
        partials.sort_unstable();
        let mut expected = [(partial.doc_id.0, ""), (draft.0, "")];
        expected.sort_unstable();
        assert_eq!(partials, expected, "{query}");
        assert_eq!(found.len(), 3 + contents);
        assert!(found[3..].iter().all(|(_, segment)| !segment.is_empty()));
        assert_eq!(result.counts.segments, contents as u64);
        assert_eq!(result.counts.drafts_matched, 0);

        // Giới hạn cắt sau khi xếp, nên dòng khớp tên không bị nội dung đẩy ra.
        assert_eq!(
            places(&fixture.query(query, story, 1, None).hits),
            [(whole.doc_id.0, "")]
        );
    }
}

// Nghiệm thu P-G16 ca 7b: Chương có thêm bản phần và bản dịch vẫn chỉ một dòng khớp tên, từ bản chính.
#[test]
fn chapter_has_one_title_row_from_its_main_doc() {
    let fixture = SearchFixture::new();
    let chapter = fixture.chapter(None);
    let part = fixture.doc("Phần hai", DocKind::Prose, None);
    let translation = fixture.doc("", DocKind::Prose, None);
    fixture.attach(part, chapter.chapter_id, "part");
    fixture.attach(translation, chapter.chapter_id, "translation");
    fixture.rename_chapter(chapter.chapter_id, TITLE);
    fixture.index();

    assert_eq!(places(&fixture.hits(TITLE)), [(chapter.doc_id.0, "")]);
    assert_eq!(fixture.title_rows(translation), 0);
    // Tên riêng của bản phần vẫn tìm như trước.
    assert_eq!(places(&fixture.hits("phan hai")), [(part.0, "")]);
}

// Kề ca 2: đổi tên Quyển hay Truyện cũng phát structure.updated nhưng không đụng Doc.
#[test]
fn renaming_other_objects_projects_nothing() {
    let fixture = SearchFixture::new();
    let chapter = fixture.chapter(None);
    fixture.rename_chapter(chapter.chapter_id, TITLE);
    fixture.index();
    let row = || {
        fixture
            .workspace
            .vault()
            .read(DbFile::Index, |index| {
                Ok(index.query_row(
                    "SELECT max(fts_rowid) FROM search_sources WHERE source_id = ?1",
                    params![chapter.doc_id.to_bytes()],
                    |row| row.get::<_, i64>(0),
                )?)
            })
            .unwrap()
    };
    let before = row();
    fixture.volume();
    crate::foundation::n2_library::lib_story_update(
        fixture.workspace.vault(),
        crate::foundation::n2_library::LibStoryUpdateReq {
            op_id: OpId::new(),
            story_id: fixture.story,
            title: Some("Sông Lam".into()),
            description: None,
            cover: None,
        },
        NOW,
    )
    .unwrap();
    fixture.index();
    assert_eq!(row(), before);
}
