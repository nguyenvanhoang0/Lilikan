//! Nghiệm thu P-C35: từ hay gặp không phải đọc cả bản thảo mà kết quả vẫn đúng như cách cũ.

use std::{cell::Cell, num::NonZeroU32};

use rusqlite::trace::{TraceEvent, TraceEventCodes};

use crate::{
    common::id::VolumeId,
    foundation::{n1_vault::storage::DbFile, n3_editor::DocKind},
};

use super::{
    super::{
        SearchCounts, SearchDocKind, SearchQueryReq, SearchQueryRes, SearchScope, SearchSources,
        index::DOC_PART,
        matches::Pattern,
        query::{COUNT_CAP, search_in},
        search_query,
    },
    counts::SearchFixture,
    row_by_row::search_every_row,
};

const LIMIT: u32 = 100;

thread_local! {
    static DOC_LOOKUPS: Cell<usize> = const { Cell::new(0) };
    static CONTENT_READS: Cell<usize> = const { Cell::new(0) };
}

fn request(query: &str, scope: SearchScope, limit: u32) -> SearchQueryReq<'_> {
    SearchQueryReq {
        query,
        scope,
        limit: NonZeroU32::new(limit).unwrap(),
        doc_kinds: None,
        sources: None,
    }
}

/// Chạy một lượt tìm, trả thêm số lần tra Doc và số bản văn phải đọc.
fn traced(fixture: &SearchFixture, req: &SearchQueryReq<'_>) -> (SearchQueryRes, usize, usize) {
    let vault = fixture.workspace.vault();
    vault
        .read_transaction(DbFile::Workspace, |tx| {
            DOC_LOOKUPS.set(0);
            CONTENT_READS.set(0);
            tx.trace_v2(
                TraceEventCodes::SQLITE_TRACE_STMT,
                Some(|event| {
                    if let TraceEvent::Stmt(_, sql) = event {
                        if sql.contains("JOIN doc_revisions") {
                            DOC_LOOKUPS.set(DOC_LOOKUPS.get() + 1);
                        } else if sql.contains("FROM content_blobs") {
                            CONTENT_READS.set(CONTENT_READS.get() + 1);
                        }
                    }
                }),
            );
            let result = search_in(vault, tx, req, &Pattern::new(req.query));
            tx.trace_v2(TraceEventCodes::empty(), None);
            Ok((result?, DOC_LOOKUPS.get(), CONTENT_READS.get()))
        })
        .unwrap()
}

/// Hơn 4.000 đoạn có «va», đủ kiểu dấu và độ dài để điểm xếp hạng khác nhau, xen các bản phải loại.
fn crowded() -> (SearchFixture, VolumeId) {
    let fixture = SearchFixture::new();
    let volume = fixture.volume();
    let words = [
        "và",
        "vá áo",
        "Và mưa, và gió",
        "va phải bờ đá rồi thôi",
        "Vả lại và",
    ];
    for index in 0..40 {
        let chapter = fixture.chapter((index % 13 == 0).then_some(volume));
        let filler = "chiều xuống trên bến ".repeat(index % 7);
        fixture.save(
            chapter.doc_id,
            &format!("{filler}{}", words[index % words.len()]),
            101 + index,
        );
    }
    let stale = fixture.chapter(None);
    fixture.save(stale.doc_id, "và rồi", 30);
    let archived = fixture.chapter(Some(volume));
    fixture.save(archived.doc_id, "và rồi", 30);
    for (title, kind, segments) in [
        ("Va", DocKind::Prose, 3),
        ("Và rồi", DocKind::Prose, 120),
        ("Dàn ý", DocKind::Outline, 5),
    ] {
        let doc = fixture.doc(title, kind, Some(volume));
        fixture.save(doc, "đi và về", segments);
    }
    fixture.index();
    // Hai bản này còn hàng trong chỉ mục nhưng không còn thuộc kết quả.
    fixture.save(stale.doc_id, "đã bỏ chữ cũ", 30);
    fixture.archive_chapter_only(archived.chapter_id);
    (fixture, volume)
}

// Bảng ca 2, 4 · hồi quy: kết quả đầu giống từng byte cách cũ ở mọi phạm vi và bộ lọc.
#[test]
fn first_hits_equal_the_row_by_row_search() {
    let (fixture, volume) = crowded();
    let vault = fixture.workspace.vault();
    let long_chapter = search_query(
        vault,
        request("va phải", SearchScope::Context(fixture.context), 1),
    )
    .unwrap()
    .hits[0]
        .source_id;
    let scopes = [
        SearchScope::Context(fixture.context),
        SearchScope::Volume(fixture.context, volume),
        SearchScope::Doc(fixture.context, crate::common::id::DocId(long_chapter)),
    ];
    let kinds = [
        None,
        Some(vec![]),
        Some(vec![SearchDocKind::Chapter]),
        Some(vec![SearchDocKind::Draft]),
        Some(vec![SearchDocKind::Chapter, SearchDocKind::Draft]),
    ];
    let mut capped = 0;
    for query in ["và", "va", "vá áo", "bến và", "không có"] {
        for scope in scopes {
            for doc_kinds in &kinds {
                for limit in [1, LIMIT, 10_000] {
                    let build = || SearchQueryReq {
                        doc_kinds: doc_kinds.clone(),
                        ..request(query, scope, limit)
                    };
                    let expected = search_every_row(vault, build()).unwrap();
                    let actual = search_query(vault, build()).unwrap();
                    let case = format!("{query:?}, {doc_kinds:?}, limit {limit}");
                    assert_eq!(actual.hits, expected.hits, "{case}");
                    assert_eq!(
                        actual.counts_capped,
                        expected.counts.segments > COUNT_CAP,
                        "{case}"
                    );
                    if actual.counts_capped {
                        capped += 1;
                        assert_eq!(actual.counts.segments, COUNT_CAP, "{case}");
                    } else {
                        assert_eq!(actual.counts, expected.counts, "{case}");
                    }
                }
            }
        }
    }
    assert!(capped > 0, "no case went over the cap");
}

// Bảng ca 1, 6: số bản văn phải đọc theo số kết quả trả về, không theo số đoạn khớp.
// Cách cũ đọc lại bản văn cho gần như từng đoạn.
#[test]
fn common_word_reads_each_manuscript_once_and_stops_at_the_cap() {
    let (fixture, _) = crowded();
    let story = SearchScope::Context(fixture.context);
    let (result, lookups, reads) = traced(&fixture, &request("va", story, 10));
    assert_eq!(result.hits.len(), 10);
    assert!(result.counts_capped);
    // Mỗi bản từ 101 đoạn trở lên, nên 10 bản đã đủ vượt trần sau 10 kết quả đầu.
    assert!((1..=20).contains(&reads), "{reads} manuscripts read");
    assert!(lookups <= 22, "{lookups} doc lookups");

    // Đọc hết vẫn chỉ một lần cho mỗi bản. Bộ nhớ đệm đủ chỗ cho cả 42 bản còn thuộc kết quả.
    let (_, lookups, reads) = traced(&fixture, &request("va", story, 10_000));
    assert!(reads <= 43, "{reads} manuscripts read");
    assert!(lookups <= 46, "{lookups} doc lookups");
}

// Bảng ca 4: bộ lọc hẹp loại Doc ngay trong chỉ mục, không tra từng Chương ngoài phạm vi.
#[test]
fn narrow_filters_never_look_up_docs_outside_the_scope() {
    let fixture = SearchFixture::new();
    let volume = fixture.volume();
    for index in 0..30 {
        let chapter = fixture.chapter((index == 0).then_some(volume));
        fixture.save(chapter.doc_id, "và", 5);
    }
    let draft = fixture.doc("Nháp", DocKind::Prose, Some(volume));
    fixture.save(draft, "mây", 5);
    fixture.index();

    let story = SearchScope::Context(fixture.context);
    let drafts = SearchQueryReq {
        doc_kinds: Some(vec![SearchDocKind::Draft]),
        ..request("và", story, LIMIT)
    };
    let (result, lookups, reads) = traced(&fixture, &drafts);
    assert!(result.hits.is_empty());
    assert_eq!((lookups, reads), (0, 0));

    let small = request("và", SearchScope::Volume(fixture.context, volume), LIMIT);
    let (result, lookups, reads) = traced(&fixture, &small);
    assert_eq!(result.hits.len(), 5);
    assert_eq!((lookups, reads), (1, 1));
}

// Bảng ca 4: Truyện nhiều nháp hơn Chương thì lọc Chương cũng loại nháp ngay trong chỉ mục,
// còn lọc loại chiếm đa số vẫn bỏ đúng loại kia.
#[test]
fn kind_filters_work_when_drafts_outnumber_chapters() {
    let fixture = SearchFixture::new();
    let volume = fixture.volume();
    let chapter = fixture.chapter(None);
    fixture.save(chapter.doc_id, "và", 2);
    for _ in 0..6 {
        let draft = fixture.doc("Nháp", DocKind::Prose, Some(volume));
        fixture.save(draft, "và", 2);
    }
    fixture.index();

    let story = SearchScope::Context(fixture.context);
    let only = |kind| SearchQueryReq {
        doc_kinds: Some(vec![kind]),
        ..request("và", story, LIMIT)
    };
    let (chapters, lookups, _) = traced(&fixture, &only(SearchDocKind::Chapter));
    assert_eq!(
        (chapters.hits.len(), chapters.counts.drafts_matched),
        (2, 0)
    );
    assert_eq!(lookups, 1);
    let (drafts, ..) = traced(&fixture, &only(SearchDocKind::Draft));
    assert_eq!((drafts.hits.len(), drafts.counts.chapters_matched), (12, 0));
}

// Bảng ca 7: 999, 1.000 và 1.001 đoạn trong phạm vi đang lọc; Quyển khác còn nhiều đoạn nữa.
#[test]
fn counts_up_to_the_cap_and_then_says_more() {
    let fixture = SearchFixture::new();
    let outside = fixture.chapter(None);
    fixture.save(outside.doc_id, "và", 1_200);
    let volumes = [999, 1_000, 1_001].map(|segments| {
        let volume = fixture.volume();
        let chapter = fixture.chapter(Some(volume));
        fixture.save(chapter.doc_id, "và", segments - 400);
        let draft = fixture.doc("Nháp", DocKind::Prose, Some(volume));
        fixture.save(draft, "và", 400);
        (volume, segments as u64)
    });
    fixture.index();

    for (volume, segments) in volumes {
        let scope = SearchScope::Volume(fixture.context, volume);
        for limit in [1, LIMIT, 5_000] {
            let result = search_query(fixture.workspace.vault(), request("va", scope, limit));
            let result = result.unwrap();
            assert_eq!(result.counts_capped, segments > COUNT_CAP);
            // Vượt trần thì không để lại số Chương hay số nháp đếm dở.
            let matched = u64::from(!result.counts_capped);
            assert_eq!(
                result.counts,
                SearchCounts {
                    segments: segments.min(COUNT_CAP),
                    chapters_matched: matched,
                    chapters_in_scope: 1,
                    drafts_matched: matched,
                },
                "{segments} segments, limit {limit}"
            );
        }
    }
}

// Bảng ca 7: đoạn không còn đúng với kho không được đẩy số đếm qua trần.
#[test]
fn outdated_segments_do_not_push_the_count_over_the_cap() {
    let fixture = SearchFixture::new();
    let kept = fixture.chapter(None);
    let changed = fixture.chapter(None);
    fixture.save(kept.doc_id, "và", 1_000);
    fixture.save(changed.doc_id, "và", 50);
    fixture.index();
    let story = SearchScope::Context(fixture.context);
    let search = || search_query(fixture.workspace.vault(), request("và", story, LIMIT)).unwrap();
    assert!(search().counts_capped);

    fixture.save(changed.doc_id, "mây", 50);
    let result = search();
    assert!(!result.counts_capped);
    assert_eq!(result.counts.segments, 1_000);
    assert_eq!(result.counts.chapters_matched, 1);
}

// Bảng ca 5 · hồi quy: lượt tìm giữ ảnh chụp lúc bắt đầu, lượt sau theo bản vừa lưu.
#[test]
fn saving_during_a_search_does_not_change_its_result() {
    let fixture = SearchFixture::new();
    let chapter = fixture.chapter(None);
    fixture.save(chapter.doc_id, "và", 3);
    fixture.index();
    let story = SearchScope::Context(fixture.context);
    let req = request("và", story, LIMIT);
    let vault = fixture.workspace.vault();
    vault
        .read(DbFile::Workspace, |snapshot| {
            // Câu đọc đầu tiên chốt ảnh chụp; bản lưu sau đó thuộc về lượt tìm kế.
            let before = search_in(vault, snapshot, &req, &Pattern::new("và"))?;
            fixture.save(chapter.doc_id, "mây", 3);
            let during = search_in(vault, snapshot, &req, &Pattern::new("và"))?;
            assert_eq!(before.hits.len(), 3);
            assert_eq!(during.hits, before.hits);
            assert_eq!(during.counts, before.counts);
            Ok(())
        })
        .unwrap();
    assert!(search_query(vault, req).unwrap().hits.is_empty());
}

// Hợp đồng: lọc nguồn nhận các nguồn đã nêu cộng danh sách Doc, và đi cùng phạm vi, loại bản thảo.
#[test]
fn source_filter_keeps_named_parts_and_listed_docs() {
    let fixture = SearchFixture::new();
    let volume = fixture.volume();
    let listed = fixture.chapter(Some(volume));
    let other = fixture.chapter(None);
    for chapter in [&listed, &other] {
        fixture.save(chapter.doc_id, "và", 2);
    }
    fixture.index();
    let story = SearchScope::Context(fixture.context);
    let found = |scope, sources| {
        let req = SearchQueryReq {
            sources: Some(sources),
            ..request("và", scope, LIMIT)
        };
        let result = search_query(fixture.workspace.vault(), req).unwrap();
        assert_eq!(result.counts.segments, result.hits.len() as u64);
        result.hits.len()
    };
    let only = |docs: &[_]| SearchSources {
        parts: Vec::new(),
        docs: docs.to_vec(),
    };
    let manuscripts = || SearchSources {
        parts: vec![DOC_PART.into()],
        docs: Vec::new(),
    };
    assert_eq!(found(story, SearchSources::default()), 0);
    assert_eq!(found(story, only(&[listed.doc_id])), 2);
    assert_eq!(found(story, manuscripts()), 4);
    let volume = SearchScope::Volume(fixture.context, volume);
    assert_eq!(found(volume, manuscripts()), 2);
    assert_eq!(found(volume, only(&[listed.doc_id])), 2);
    assert_eq!(found(volume, only(&[other.doc_id])), 0);
}

#[test]
fn count_cap_matches_the_defaults_table() {
    let defaults: toml::Value = toml::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/sqlite/tham_so_mac_dinh.toml"
    )))
    .unwrap();
    assert_eq!(
        defaults["hieu_nang"]["tim_tran_dem"]["gia_tri"].as_integer(),
        Some(i64::try_from(COUNT_CAP).unwrap())
    );
}
