use std::{
    fs,
    num::NonZeroUsize,
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
};

use serde_json::{Value, json};

use super::{test_support::*, *};
use crate::{
    common::{breakpoint::with_breakpoints, id::OpId},
    foundation::{
        n1_vault::{
            archive::{ArchiveOperation, archive},
            jobs::JobPhase,
            storage::DbFile,
        },
        n2_library::{LibChapterMoveReq, LibVolumeCreateReq, lib_chapter_move, lib_volume_create},
        n4_versions::{VerCreateReq, VerSetMainReq, read_main_tip, ver_create, ver_set_main},
    },
};

mod replacement;

const PUBLISHED: &str = "markdown_export.after_publish";

fn assert_published_markdown(case: &str, content: Value) {
    let fixture = StoryFixture::new();
    let chapter = fixture.second;
    save(&fixture.vault, fixture.context_id, chapter.doc_id, content);
    let mut request = fixture.request();
    request.scope = ExportScope::Chapter(chapter.chapter_id);
    assert_eq!(fixture.run(request).item_count, 1);
    let bytes = fs::read(fixture.output.join("001-Chương 2 Ra khơi.md")).unwrap();
    if let Some(output) = std::env::var_os("LILIKAN_EXPORT_TEST_FIXTURES") {
        fs::write(Path::new(&output).join(case), &bytes).unwrap();
    }
    assert_eq!(String::from_utf8(bytes).unwrap(), expected(case));
}

// Duyệt P-A19 vòng 1, B1: giữ tiêu đề và mọi vị trí xuống dòng trong cùng khối.
#[test]
fn review_preserves_breaks_at_block_boundaries() {
    let line_break = || json!({"type": "hardBreak"});
    assert_published_markdown(
        "review_breaks",
        doc(vec![
            json!({"type": "heading", "attrs": {"id": "h2", "level": 2},
            "content": [text("Đầu"), line_break(), text("Sau")]}),
            json!({"type": "heading", "attrs": {"id": "h3", "level": 3},
            "content": [line_break(), text("Giữa"), line_break()]}),
            paragraph(
                "start",
                vec![
                    line_break(),
                    text("Trước"),
                    line_break(),
                    line_break(),
                    text("Sau"),
                ],
            ),
            paragraph("only", vec![line_break()]),
            paragraph("source", vec![text("<br>")]),
            paragraph("end", vec![text("Dòng cuối"), line_break()]),
        ]),
    );
}

// Duyệt P-A19 vòng 1, B2: chữ NFD, dấu nghiêng và dấu câu sát cả hai biên.
#[test]
fn review_preserves_nfd_next_to_emphasis() {
    let nfd = "a\u{302}\u{301}";
    let italic = || json!({"type": "text", "text": "!", "marks": [{"type": "italic"}]});
    assert_published_markdown(
        "review_nfd",
        doc(vec![
            paragraph("right", vec![text(nfd), italic()]),
            paragraph("left", vec![italic(), text(nfd)]),
            paragraph("both", vec![text("ấ"), italic(), text(nfd)]),
            paragraph("punctuation", vec![text("。"), italic(), text("。")]),
        ]),
    );
}

// Duyệt P-A19 vòng 2: ký hiệu Unicode sát hai biên dấu nghiêng trên cả hai bộ đọc.
#[test]
fn review_preserves_emoji_next_to_emphasis() {
    let emoji = "👩‍💻";
    let italic = |value| json!({"type": "text", "text": value, "marks": [{"type": "italic"}]});
    assert_published_markdown(
        "review_emoji",
        doc(vec![
            paragraph("emoji-right", vec![text("a"), italic(emoji)]),
            paragraph("emoji-left", vec![italic(emoji), text("a")]),
            paragraph("punctuation-right", vec![text(emoji), italic("!")]),
            paragraph("punctuation-left", vec![italic("!"), text(emoji)]),
            paragraph("spaced", vec![text("a "), italic(emoji), text(" a")]),
        ]),
    );
}

// Quyết định chủ dự án: bảo toàn tab và dấu cách có nghĩa ở đầu và cuối dòng.
#[test]
fn review_preserves_edge_whitespace_when_read_back() {
    let line_break = || json!({"type": "hardBreak"});
    let marked_space = json!({"type": "text", "text": " ", "marks": [{"type": "bold"}]});
    assert_published_markdown(
        "review_whitespace",
        doc(vec![
            paragraph("editor", vec![text("\tRen trả kiếm.  ")]),
            paragraph(
                "edges",
                vec![
                    text("    a\u{302}\u{301} "),
                    marked_space,
                    line_break(),
                    text("  B\t"),
                ],
            ),
            paragraph("spaces", vec![text(" \t ")]),
            paragraph("entity", vec![text("&#32; x  y")]),
        ]),
    );
}

// Nghiệm thu P-A19, ca 8: thứ tự kể khác thứ tự tạo, và cả ba đáp án độc lập.
#[test]
fn exports_story_in_display_order() {
    let fixture = StoryFixture::new();
    let status = fixture.run(fixture.request());
    assert_eq!((status.phase, status.item_count), (JobPhase::Done, 3));
    let names = [
        "001-Gặp lại.md",
        "002-Chương 2 Ra khơi.md",
        "003-Gặp lại.md",
    ];
    assert_eq!(fixture.names(), names);
    for name in names {
        let bytes = fs::read(fixture.output.join(name)).unwrap();
        assert_eq!(bytes, expected(name).as_bytes());
        if let Some(output) = std::env::var_os("LILIKAN_EXPORT_TEST_FIXTURES") {
            fs::write(Path::new(&output).join(name), bytes).unwrap();
        }
    }
}

// Nghiệm thu P-A19, ca 8: phạm vi Quyển đánh số riêng theo thứ tự kể.
#[test]
fn volume_export_stays_within_the_selected_volume() {
    let fixture = StoryFixture::new();
    let volume = lib_volume_create(
        &fixture.vault,
        LibVolumeCreateReq {
            op_id: OpId::new(),
            story_id: fixture.story_id,
        },
        4,
    )
    .unwrap();
    for chapter in [fixture.second.chapter_id, fixture.first.chapter_id] {
        lib_chapter_move(
            &fixture.vault,
            LibChapterMoveReq {
                op_id: OpId::new(),
                story_id: fixture.story_id,
                context_id: Some(fixture.context_id),
                chapter_id: chapter,
                volume_id: Some(volume.volume_id),
                before_chapter_id: None,
            },
            5,
        )
        .unwrap();
    }
    let mut request = fixture.request();
    request.scope = ExportScope::Volume(volume.volume_id);
    assert_eq!(fixture.run(request).item_count, 2);
    assert_eq!(
        fixture.names(),
        ["001-Chương 2 Ra khơi.md", "002-Gặp lại.md"]
    );
}

// Nghiệm thu P-A19, ca 9: Lưu trữ bị bỏ qua trừ khi được chọn.
#[test]
fn includes_archived_chapters_only_on_request() {
    let fixture = StoryFixture::new();
    fixture
        .vault
        .write(DbFile::Workspace, |tx| {
            archive(
                tx,
                &ArchiveOperation {
                    op_id: OpId::new(),
                    root_object_id: fixture.second.chapter_id.0,
                    reason: None,
                    now: 4,
                },
                &[fixture.second.doc_id.0],
            )
        })
        .unwrap();
    assert_eq!(fixture.run(fixture.request()).item_count, 2);
    assert_eq!(fixture.names(), ["001-Gặp lại.md", "002-Gặp lại.md"]);

    let mut request = fixture.request();
    request.directory = fixture._root.0.join("include-archived");
    fs::create_dir(&request.directory).unwrap();
    let archived = request.directory.join("002-Chương 2 Ra khơi.md");
    request.include_archived = true;
    assert_eq!(fixture.run(request).item_count, 3);
    assert_eq!(
        fs::read(archived).unwrap(),
        expected("002-Chương 2 Ra khơi.md").as_bytes()
    );
}

// Nghiệm thu P-A19, ca 10: bỏ ký tự cấm trong tên tệp, giữ tên gốc trong nội dung.
#[test]
fn strips_forbidden_windows_characters_from_name() {
    let fixture = StoryFixture::new();
    fixture.run(fixture.request());
    assert!(
        fixture
            .names()
            .contains(&"002-Chương 2 Ra khơi.md".to_owned())
    );
}

// Nghiệm thu P-A19, ca 11: tên trùng giữ được hai nội dung.
#[test]
fn disambiguates_duplicate_titles_by_position() {
    let fixture = StoryFixture::new();
    fixture.run(fixture.request());
    let body = |name| fs::read(fixture.output.join(name)).unwrap();
    assert_ne!(body("001-Gặp lại.md"), body("003-Gặp lại.md"));
}

// Nghiệm thu P-A19, ca 12, và P-A39, ca 4 (hồi quy, xanh trên mã cũ).
// Tệp 2 đã công bố, nhưng giao dịch lô 2 chưa commit.
#[test]
fn resumes_after_publish_ahead_of_progress() {
    let fixture = StoryFixture::new();
    let request = fixture.request();
    let job = fixture.vault.enqueue_markdown_export(request).unwrap();
    let cancelled = AtomicBool::new(false);
    let (failure, visits) = with_breakpoints(&[(PUBLISHED, NonZeroUsize::new(2).unwrap())], || {
        fixture.vault.run_markdown_export(job, &cancelled)
    })
    .unwrap();
    assert!(failure.is_err());
    assert_eq!(visits.get(PUBLISHED), Some(&2));
    let first_two = fixture.names();
    assert_eq!(first_two, ["001-Gặp lại.md", "002-Chương 2 Ra khơi.md"]);
    assert_eq!(fixture.vault.job_status(job).unwrap().item_count, 1);
    let read = |name| fs::read(fixture.output.join(name)).unwrap();
    let old: Vec<_> = first_two.iter().map(read).collect();

    let (status, visits) = with_breakpoints(&[], || {
        fixture.vault.run_markdown_export(job, &cancelled).unwrap()
    })
    .unwrap();
    assert_eq!(visits.get(PUBLISHED), Some(&1));
    assert_eq!((status.phase, status.item_count), (JobPhase::Done, 3));
    assert_eq!(fixture.names().len(), 3);
    assert_eq!(first_two.iter().map(read).collect::<Vec<_>>(), old);
}

// Nghiệm thu P-A19, ca 13: thay bản chính sau khi đã chốt việc, trước tệp đầu.
#[test]
fn holds_main_revision_even_after_main_version_changes() {
    let fixture = StoryFixture::new();
    let context_id = fixture.context_id;
    let doc_id = fixture.first.doc_id;
    let tip = || {
        fixture
            .vault
            .read(DbFile::Workspace, |conn| {
                read_main_tip(conn, context_id, doc_id)
            })
            .unwrap()
    };
    let old_id = tip().revision_id;
    let new = ver_create(
        &fixture.vault,
        VerCreateReq {
            op_id: OpId::new(),
            context_id,
            doc_id,
            expected_rev: old_id,
            source_revision_id: None,
            label: None,
        },
        4,
    )
    .unwrap();
    let job = fixture
        .vault
        .enqueue_markdown_export(fixture.request())
        .unwrap();
    assert!(fixture.names().is_empty());
    assert_eq!(
        fixture.vault.job_status(job).unwrap().phase,
        JobPhase::Queued
    );
    ver_set_main(
        &fixture.vault,
        VerSetMainReq {
            op_id: OpId::new(),
            context_id,
            doc_id,
            expected_rev: new.revision_id,
            version_id: Some(new.version_id),
        },
        5,
    )
    .unwrap();
    save(&fixture.vault, context_id, doc_id, plain());
    assert_ne!(tip().revision_id, old_id);
    fixture
        .vault
        .run_markdown_export(job, &AtomicBool::new(false))
        .unwrap();
    assert_eq!(
        fs::read(fixture.output.join("001-Gặp lại.md")).unwrap(),
        expected("001-Gặp lại.md").as_bytes()
    );
}

// Nghiệm thu P-A19, ca 14: hủy ở biên đã ghi lô trước, sau đó chạy tiếp.
#[test]
fn cancels_at_file_boundary_and_resumes() {
    let fixture = StoryFixture::new();
    let job = fixture
        .vault
        .enqueue_markdown_export(fixture.request())
        .unwrap();
    let cancel = AtomicBool::new(false);
    let boundary = "markdown_export.cancel_at_boundary";
    let (result, visits) = with_breakpoints(&[(boundary, NonZeroUsize::MIN)], || {
        fixture.vault.run_markdown_export(job, &cancel)
    })
    .unwrap();
    assert_eq!(visits.get(boundary), Some(&1));
    assert_eq!(result.unwrap_err().code, "op.cancelled");
    let status = fixture.vault.job_status(job).unwrap();
    assert_eq!((status.phase, status.item_count), (JobPhase::Cancelled, 1));
    assert_eq!(fixture.names(), ["001-Gặp lại.md"]);
    cancel.store(false, Ordering::Relaxed);
    assert_eq!(
        fixture
            .vault
            .run_markdown_export(job, &cancel)
            .unwrap()
            .item_count,
        3
    );
}

// Nghiệm thu P-A19, bất biến 4: mục đã commit nhưng thiếu tệp ở lượt thử lại.
#[test]
fn restores_a_missing_published_file_during_retry() {
    let fixture = StoryFixture::new();
    let job = fixture
        .vault
        .enqueue_markdown_export(fixture.request())
        .unwrap();
    let cancel = AtomicBool::new(false);
    let (result, _) = with_breakpoints(
        &[("markdown_export.cancel_at_boundary", NonZeroUsize::MIN)],
        || fixture.vault.run_markdown_export(job, &cancel),
    )
    .unwrap();
    assert_eq!(result.unwrap_err().code, "op.cancelled");
    assert_eq!(fixture.vault.job_status(job).unwrap().item_count, 1);

    let path = fixture.output.join("001-Gặp lại.md");
    fs::remove_file(&path).unwrap();
    assert_eq!(
        fixture
            .vault
            .run_markdown_export(job, &AtomicBool::new(false))
            .unwrap()
            .item_count,
        3
    );
    assert_eq!(
        fs::read(&path).unwrap(),
        expected("001-Gặp lại.md").as_bytes()
    );
}

// Nghiệm thu P-B51: trùng byte với xuất tệp, chỉ chọn Doc chính theo (position, doc_id),
// hỗ trợ Lưu trữ chỉ đọc và chặn revision sai context_id/doc_id hoặc Doc đã gỡ.
#[test]
fn chapter_markdown_matches_export_and_handles_edge_cases() {
    use rusqlite::params;

    let fixture = StoryFixture::new();
    let chapter = fixture.second;
    let content = doc(vec![
        json!({"type": "heading", "attrs": {"id": "h2", "level": 2}, "content": [text("Đầu"), json!({"type": "hardBreak"}), text("Sau")]}),
        paragraph(
            "p1",
            vec![
                text("a\u{302}\u{301} "),
                json!({"type": "text", "text": "nhấn", "marks": [{"type": "italic"}]}),
            ],
        ),
        json!({"type": "sceneBreak"}),
        paragraph("p2", vec![text("Hết")]),
    ]);
    save(&fixture.vault, fixture.context_id, chapter.doc_id, content);
    let rev = fixture
        .vault
        .read(DbFile::Workspace, |conn| {
            Ok(read_main_tip(conn, fixture.context_id, chapter.doc_id)?.revision_id)
        })
        .unwrap();

    let mut request = fixture.request();
    request.scope = ExportScope::Chapter(chapter.chapter_id);
    assert_eq!(fixture.run(request).item_count, 1);
    let exported = fs::read(fixture.output.join("001-Chương 2 Ra khơi.md")).unwrap();

    let md = fixture
        .vault
        .chapter_markdown(fixture.context_id, chapter.doc_id, rev)
        .unwrap();
    assert_eq!(md.markdown.as_bytes(), exported.as_slice());
    assert_eq!(md.revision_id, rev);
    assert_eq!(md.title, "Chương 2: Ra khơi?");
    assert_eq!(md.story_id, Some(fixture.story_id));
    assert_eq!(md.chapter_id, Some(chapter.chapter_id));

    // Sai context_id hoặc doc_id đều trả notfound.object.
    assert_eq!(
        fixture
            .vault
            .chapter_markdown(
                ContextId::from_bytes(*Uuid::new_v4().as_bytes()),
                chapter.doc_id,
                rev
            )
            .unwrap_err()
            .code,
        "notfound.object"
    );
    assert_eq!(
        fixture
            .vault
            .chapter_markdown(fixture.context_id, fixture.first.doc_id, rev)
            .unwrap_err()
            .code,
        "notfound.object"
    );

    // Hai dòng main trong cùng Chương: chỉ dòng đầu theo (position, doc_id) trả story_id/chapter_id.
    let second_doc = fixture.first.doc_id;
    let second_rev = fixture
        .vault
        .read(DbFile::Workspace, |conn| {
            Ok(read_main_tip(conn, fixture.context_id, second_doc)?.revision_id)
        })
        .unwrap();
    fixture
        .vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE docs SET title = 'Bản main phụ' WHERE doc_id = ?1",
                [second_doc.to_bytes()],
            )?;
            tx.execute(
                "DELETE FROM chapter_docs WHERE context_id = ?1 AND doc_id = ?2",
                params![fixture.context_id.to_bytes(), second_doc.to_bytes()],
            )?;
            tx.execute(
                "UPDATE chapter_docs SET position = 0 WHERE context_id = ?1 AND doc_id = ?2",
                params![fixture.context_id.to_bytes(), chapter.doc_id.to_bytes()],
            )?;
            tx.execute(
                "INSERT INTO chapter_docs (context_id, chapter_id, doc_id, role_code, position)
                 VALUES (?1, ?2, ?3, 'main', 1)",
                params![
                    fixture.context_id.to_bytes(),
                    chapter.chapter_id.to_bytes(),
                    second_doc.to_bytes()
                ],
            )?;
            Ok(())
        })
        .unwrap();
    let secondary = fixture
        .vault
        .chapter_markdown(fixture.context_id, second_doc, second_rev)
        .unwrap();
    assert_eq!(secondary.story_id, None);
    assert_eq!(secondary.chapter_id, None);
    assert_eq!(secondary.title, "Bản main phụ");

    // Doc đứng ngoài chapter_docs: trả docs.title và không có story_id/chapter_id.
    fixture
        .vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "DELETE FROM chapter_docs WHERE context_id = ?1 AND doc_id = ?2",
                params![fixture.context_id.to_bytes(), second_doc.to_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let standalone = fixture
        .vault
        .chapter_markdown(fixture.context_id, second_doc, second_rev)
        .unwrap();
    assert_eq!(standalone.story_id, None);
    assert_eq!(standalone.chapter_id, None);
    assert_eq!(standalone.title, "Bản main phụ");

    // Chương và Doc chính đã Lưu trữ vẫn đọc được kèm story_id/chapter_id và chapters.title.
    fixture
        .vault
        .write(DbFile::Workspace, |tx| {
            archive(
                tx,
                &ArchiveOperation {
                    op_id: OpId::new(),
                    root_object_id: chapter.chapter_id.0,
                    reason: None,
                    now: 9,
                },
                &[chapter.doc_id.0],
            )
        })
        .unwrap();
    let archived = fixture
        .vault
        .chapter_markdown(fixture.context_id, chapter.doc_id, rev)
        .unwrap();
    assert_eq!(archived.markdown.as_bytes(), exported.as_slice());
    assert_eq!(archived.story_id, Some(fixture.story_id));
    assert_eq!(archived.chapter_id, Some(chapter.chapter_id));

    // Doc không còn present trả notfound.object.
    fixture
        .vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE objects SET presence = 'missing' WHERE object_id = ?1",
                [second_doc.to_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    assert_eq!(
        fixture
            .vault
            .chapter_markdown(fixture.context_id, second_doc, second_rev)
            .unwrap_err()
            .code,
        "notfound.object"
    );
}
