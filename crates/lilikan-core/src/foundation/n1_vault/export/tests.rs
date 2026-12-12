use std::{
    fs,
    num::NonZeroUsize,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
};

use rusqlite::params;
use serde_json::{Value, json};

use super::*;
use crate::{
    common::{breakpoint::with_breakpoints, id::OpId},
    foundation::{
        n1_vault::{
            archive::{ArchiveOperation, archive},
            jobs::JobPhase,
            storage::DbFile,
        },
        n2_library::{
            LibChapterCreateReq, LibChapterCreateRes, LibChapterMoveReq, LibStoryCreateReq,
            LibStoryGetReq, LibVolumeCreateReq, lib_chapter_create, lib_chapter_move,
            lib_story_create, lib_story_get, lib_volume_create,
        },
        n3_editor::{DocTarget, EdDocSaveReq, Editor, SaveKind},
        n4_versions::{VerCreateReq, VerSetMainReq, read_main_tip, ver_create, ver_set_main},
    },
};

const PUBLISHED: &str = "markdown_export.after_publish";
const STAGED: &str = "markdown_export.after_stage";
const FIXTURES: &str = include_str!("tests/expected.json");

fn expected(case: &str) -> String {
    serde_json::from_str::<Value>(FIXTURES).unwrap()[case]
        .as_str()
        .unwrap()
        .to_owned()
}

fn doc(blocks: Vec<Value>) -> Value {
    json!({"type": "doc", "content": blocks})
}

fn paragraph(id: &str, children: Vec<Value>) -> Value {
    json!({"type": "paragraph", "attrs": {"id": id}, "content": children})
}

fn text(value: &str) -> Value {
    json!({"type": "text", "text": value})
}

fn plain() -> Value {
    doc(vec![paragraph("one", vec![text("Ren trả kiếm.")])])
}

fn scene() -> Value {
    doc(vec![
        paragraph("one", vec![text("trước")]),
        json!({"type": "sceneBreak"}),
        paragraph("two", vec![text("sau")]),
    ])
}

fn unicode() -> Value {
    doc(vec![paragraph(
        "one",
        vec![text("a\u{302}\u{301} | ấ 👩‍💻\u{a0}X\u{202f}Y\u{2007}Z")],
    )])
}

fn escaped() -> Value {
    doc(vec![
        paragraph("one", vec![text("2*3 = 6_ #1 - a")]),
        paragraph(
            "two",
            vec![
                text("# đầu"),
                json!({"type": "hardBreak"}),
                text("1. mục \\ [] <> ` 👩‍💻"),
            ],
        ),
    ])
}

fn assert_markdown(case: &str, content: Value) {
    let actual = to_markdown("Ra khơi", content).unwrap();
    assert_eq!(actual.as_bytes(), expected(case).as_bytes());
    if let Some(output) = std::env::var_os("LILIKAN_EXPORT_TEST_FIXTURES") {
        fs::write(Path::new(&output).join(case), actual).unwrap();
    }
}

// Nghiệm thu P-A19, ca 1: tiêu đề và đoạn, đúng một LF cuối.
#[test]
fn exports_plain_paragraph_as_utf8() {
    assert_markdown("plain", plain());
}

// Nghiệm thu P-A19, ca 2: đậm, nghiêng và cả hai.
#[test]
fn exports_all_supported_marks() {
    assert_markdown(
        "marks",
        doc(vec![paragraph(
            "one",
            vec![
                json!({"type": "text", "text": "Ren", "marks": [{"type": "bold"}]}),
                text(" trả "),
                json!({"type": "text", "text": "kiếm", "marks": [{"type": "italic"}]}),
                text(" "),
                json!({"type": "text", "text": "thành", "marks": [{"type": "italic"}, {"type": "bold"}]}),
            ],
        )]),
    );
}

// Nghiệm thu P-A19, ca 2: các dấu sát nhau và sát dấu câu vẫn giữ đúng chữ.
#[test]
fn keeps_text_and_marks_at_inline_boundaries() {
    assert_markdown(
        "marks_adjacent",
        doc(vec![
            paragraph(
                "one",
                vec![
                    text("A"),
                    json!({"type": "text", "text": "B", "marks": [{"type": "italic"}]}),
                    json!({"type": "text", "text": "C", "marks": [{"type": "bold"}, {"type": "italic"}]}),
                    json!({"type": "text", "text": "D", "marks": [{"type": "bold"}]}),
                ],
            ),
            paragraph(
                "two",
                vec![
                    text("x"),
                    json!({"type": "text", "text": "(b)", "marks": [{"type": "bold"}]}),
                    text("z"),
                ],
            ),
        ]),
    );
}

// Nghiệm thu P-A19, ca 3: xuống dòng chủ ý ở trong đoạn.
#[test]
fn exports_hard_break_inside_paragraph() {
    assert_markdown(
        "break",
        doc(vec![paragraph(
            "one",
            vec![
                text("dòng một"),
                json!({"type": "hardBreak"}),
                text("dòng hai"),
            ],
        )]),
    );
}

// Nghiệm thu P-A19, ca 4: dấu phân cảnh cách đoạn bằng dòng trống.
#[test]
fn exports_scene_break() {
    assert_markdown("scene", scene());
}

// Nghiệm thu P-A19, ca 5: đề mục hai cấp.
#[test]
fn exports_both_heading_levels() {
    assert_markdown(
        "heading",
        doc(vec![
            json!({"type": "heading", "attrs": {"id": "a", "level": 2}, "content": [text("Cảnh đầu")]}),
            json!({"type": "heading", "attrs": {"id": "b", "level": 3}, "content": [text("Cảnh sau")]}),
        ]),
    );
}

// Nghiệm thu P-A19, ca 6: ký tự Markdown, đầu dòng và ký tự ngoài BMP.
#[test]
fn escapes_source_punctuation_for_commonmark() {
    assert_markdown("escape", escaped());
}

// Nghiệm thu P-A19, ca 7: giữ nguyên byte Unicode.
#[test]
fn preserves_both_unicode_forms_in_one_file() {
    assert_markdown("unicode", unicode());
}

struct TestDirectory(PathBuf);

impl TestDirectory {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("lilikan-export-{}", Uuid::new_v4()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for TestDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

struct StoryFixture {
    _root: TestDirectory,
    vault: Vault,
    output: PathBuf,
    story_id: StoryId,
    context_id: ContextId,
    first: LibChapterCreateRes,
    second: LibChapterCreateRes,
    third: LibChapterCreateRes,
}

impl StoryFixture {
    fn new() -> Self {
        let root = TestDirectory::new();
        let output = root.0.join("export");
        fs::create_dir(&output).unwrap();
        let vault = Vault::open(root.0.join("vault")).unwrap();
        let story_id = lib_story_create(&vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
            .unwrap()
            .story_id;
        let context_id = lib_story_get(&vault, LibStoryGetReq { story_id })
            .unwrap()
            .context_id;
        let create = |title: &str, content| {
            let chapter = lib_chapter_create(
                &vault,
                LibChapterCreateReq {
                    op_id: OpId::new(),
                    story_id,
                    context_id: None,
                    volume_id: None,
                },
                2,
            )
            .unwrap();
            vault
                .write(DbFile::Workspace, |tx| {
                    tx.execute(
                        "UPDATE chapters SET title = ?1 WHERE chapter_id = ?2",
                        params![title, chapter.chapter_id.to_bytes()],
                    )?;
                    Ok(())
                })
                .unwrap();
            save(&vault, context_id, chapter.doc_id, content);
            chapter
        };
        let second = create("Chương 2: Ra khơi?", plain());
        let first = create("Gặp lại", unicode());
        let third = create("Gặp lại", scene());
        lib_chapter_move(
            &vault,
            LibChapterMoveReq {
                op_id: OpId::new(),
                story_id,
                context_id: None,
                chapter_id: first.chapter_id,
                volume_id: None,
                before_chapter_id: Some(second.chapter_id),
            },
            3,
        )
        .unwrap();
        Self {
            _root: root,
            vault,
            output,
            story_id,
            context_id,
            first,
            second,
            third,
        }
    }

    fn request(&self) -> MarkdownExportRequest {
        MarkdownExportRequest {
            job_id: Uuid::new_v4(),
            story_id: self.story_id,
            context_id: None,
            scope: ExportScope::Story,
            include_archived: false,
            directory: self.output.clone(),
        }
    }

    fn run(&self, request: MarkdownExportRequest) -> JobStatus {
        let job = self.vault.enqueue_markdown_export(request).unwrap();
        self.vault
            .run_markdown_export(job, &AtomicBool::new(false))
            .unwrap()
    }

    fn names(&self) -> Vec<String> {
        let mut names = fs::read_dir(&self.output)
            .unwrap()
            .map(|file| file.unwrap().file_name().into_string().unwrap())
            .collect::<Vec<_>>();
        names.sort();
        names
    }
}

fn save(vault: &Vault, context_id: ContextId, doc_id: crate::common::id::DocId, content: Value) {
    let editor = Editor::new(vault.clone());
    let expected_rev = vault
        .read(DbFile::Workspace, |conn| {
            Ok(read_main_tip(conn, context_id, doc_id)?.revision_id)
        })
        .unwrap();
    let target = DocTarget { context_id, doc_id };
    let pane_id = "export-test";
    let edit_token = editor.acquire_edit_rights(target, pane_id).unwrap();
    editor
        .ed_doc_save(EdDocSaveReq {
            op_id: OpId::new(),
            target,
            pane_id: pane_id.to_owned(),
            edit_token,
            expected_rev,
            save_kind: SaveKind::Auto,
            content,
        })
        .unwrap();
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

// Nghiệm thu P-A19, ca 12: tệp 2 đã công bố, nhưng giao dịch lô 2 chưa commit.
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

// Nghiệm thu P-A19, ca 15: cắt theo đơn vị UTF-16, giữ chữ tiếng Việt và emoji.
#[test]
fn cuts_long_destination_name_at_character_boundary() {
    let fixture = StoryFixture::new();
    let title = "ế🙂".repeat(120);
    fixture
        .vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE chapters SET title = ?1 WHERE chapter_id = ?2",
                params![title, fixture.third.chapter_id.to_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let mut request = fixture.request();
    request.scope = ExportScope::Chapter(fixture.third.chapter_id);
    assert_eq!(fixture.run(request).item_count, 1);
    let name = fixture.names().pop().unwrap();
    assert!(name.starts_with("001-ế🙂"));
    assert!(name.ends_with(".md"));
    assert!(
        fixture
            .output
            .join(name)
            .to_str()
            .unwrap()
            .encode_utf16()
            .count()
            <= 240
    );
}

// Nghiệm thu P-A19, ca 16: lỗi ghi trả mã danh mục, không công bố kết quả.
#[test]
fn unwritable_destination_never_publishes_a_file() {
    let fixture = StoryFixture::new();
    let request = fixture.request();
    let job = fixture.vault.enqueue_markdown_export(request).unwrap();
    let (result, visits) = with_breakpoints(
        &[("markdown_export.before_create_temp", NonZeroUsize::MIN)],
        || {
            fixture
                .vault
                .run_markdown_export(job, &AtomicBool::new(false))
        },
    )
    .unwrap();
    assert_eq!(visits.get("markdown_export.before_create_temp"), Some(&1));
    assert_eq!(result.unwrap_err().code, "io.permission");
    assert!(fixture.names().is_empty());
    assert_eq!(fixture.vault.job_status(job).unwrap().item_count, 0);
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

// Nghiệm thu P-A19, bất biến 4: băm khác thì giữ nguyên tệp của tác giả.
#[test]
fn refuses_to_replace_an_existing_different_file() {
    let fixture = StoryFixture::new();
    let path = fixture.output.join("001-Gặp lại.md");
    fs::write(&path, "Tệp của tác giả").unwrap();
    let job = fixture
        .vault
        .enqueue_markdown_export(fixture.request())
        .unwrap();
    let error = fixture
        .vault
        .run_markdown_export(job, &AtomicBool::new(false))
        .unwrap_err();
    assert_eq!(error.code, "conflict.state");
    assert_eq!(fixture.vault.job_status(job).unwrap().item_count, 0);
    assert_eq!(fixture.names(), ["001-Gặp lại.md"]);
    assert_eq!(fs::read_to_string(path).unwrap(), "Tệp của tác giả");
}

// Nghiệm thu P-A19, bất biến 5: tệp tạm chưa đổi tên thì chưa tính tiến độ.
#[test]
fn interruption_during_staging_preserves_only_a_temporary_file() {
    let fixture = StoryFixture::new();
    let job = fixture
        .vault
        .enqueue_markdown_export(fixture.request())
        .unwrap();
    let cancel = AtomicBool::new(false);
    let (result, visits) = with_breakpoints(&[(STAGED, NonZeroUsize::MIN)], || {
        fixture.vault.run_markdown_export(job, &cancel)
    })
    .unwrap();
    assert!(result.is_err());
    assert_eq!(visits.get(STAGED), Some(&1));
    assert_eq!(fixture.names().len(), 1);
    assert!(fixture.names()[0].ends_with(".tmp"));
    assert_eq!(fixture.vault.job_status(job).unwrap().item_count, 0);
    assert_eq!(
        fixture
            .vault
            .run_markdown_export(job, &cancel)
            .unwrap()
            .item_count,
        3
    );
    assert_eq!(fixture.names().len(), 3);
}
