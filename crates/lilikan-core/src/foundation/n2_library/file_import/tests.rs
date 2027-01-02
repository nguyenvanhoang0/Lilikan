//! Nghiệm thu P-G35: ghi bản thảo vào kho. Tệp nguồn là `.md`, `.txt` dựng ngay trong ca; phần đọc
//! Word có bộ thử riêng ở `n1_vault/manuscript/`.

use std::{fs, num::NonZeroUsize, path::PathBuf, sync::atomic::AtomicBool};

use serde_json::Value;
use uuid::Uuid;

use super::*;
use crate::{
    common::{breakpoint::with_breakpoints, id::DocId},
    foundation::{
        n1_vault::{
            archive::{ArchiveOperation, archive},
            storage::DbFile,
        },
        n2_library::{
            Chapter, ChapterListScope, LibChapterCreateReq, LibChapterListReq, LibStoryGetReq,
            LibVolumeUpdateReq, lib_chapter_create, lib_chapter_list, lib_story_get,
            lib_volume_update,
            tests::{TestVault, story, volume},
        },
        n3_editor::{DocTarget, Editor},
        n4_versions::{revision_content, write_fixture_revisions},
        n6_framework::configuration::{CfgScopeGetReq, ScopeSource, ScopeTarget, cfg_scope_get},
    },
};

mod discard;
mod storage;

const NOW: UtcMs = 1_000;

struct Case {
    vault: TestVault,
}

impl Case {
    fn new() -> Self {
        let case = Self {
            vault: TestVault::new(),
        };
        fs::create_dir(case.folder()).unwrap();
        case
    }

    fn vault(&self) -> &Vault {
        self.vault.vault()
    }

    fn folder(&self) -> PathBuf {
        self.vault.1.join("nguon")
    }

    fn file(&self, name: &str, text: &str) -> String {
        let path = self.folder().join(name);
        fs::write(&path, text).unwrap();
        path.to_str().unwrap().to_owned()
    }

    fn preview(
        &self,
        paths: &[String],
        destination: Option<FileImportDestination>,
    ) -> FileImportPreview {
        let req = FileImportPreviewReq {
            paths: paths.to_vec(),
            split: None,
            drop_blank_paragraphs: None,
            skip_volumes: false,
            destination,
        };
        vault_file_import_preview(self.vault(), &req).unwrap()
    }

    /// Yêu cầu nhập đúng như bản xem trước đề sẵn.
    fn request(&self, paths: &[String], destination: FileImportDestination) -> VaultFileImportReq {
        let preview = self.preview(paths, Some(destination.clone()));
        VaultFileImportReq {
            op_id: OpId::new(),
            files: preview.files,
            split: preview.split,
            drop_blank_paragraphs: preview.drop_blank_paragraphs,
            skip_volumes: false,
            edits: Vec::new(),
            order: Vec::new(),
            volume_titles: Vec::new(),
            destination,
        }
    }

    fn run(&self, request: &VaultFileImportReq) -> Result<Value, AppError> {
        vault_file_import(self.vault(), request, &AtomicBool::new(false), NOW)
            .map(|status| status.receipt.unwrap())
    }

    fn chapters(&self, story_id: StoryId) -> Vec<Chapter> {
        let req = LibChapterListReq {
            story_id,
            context_id: None,
            scope: ChapterListScope::Story,
            volume_id: None,
        };
        lib_chapter_list(self.vault(), req).unwrap().chapters
    }

    fn titles(&self, story_id: StoryId) -> Vec<(Option<i64>, String)> {
        let chapters = self.chapters(story_id).into_iter();
        chapters
            .map(|chapter| (chapter.chapter_no, chapter.title))
            .collect()
    }

    fn text(&self, doc: DocId) -> String {
        let content = self
            .vault()
            .read(DbFile::Workspace, |conn| {
                let (context, revision) = conn.query_row(
                    "SELECT context_id, working_revision_id FROM doc_heads WHERE doc_id = ?1",
                    [doc.to_bytes()],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )?;
                revision_content(
                    conn,
                    crate::common::id::ContextId::from_bytes(context),
                    doc,
                    Uuid::from_bytes(revision),
                )
            })
            .unwrap();
        let blocks = content["content"].as_array().unwrap().iter();
        let lines = blocks.map(|block| {
            let inline = block["content"].as_array().into_iter().flatten();
            inline
                .filter_map(|node| node["text"].as_str())
                .collect::<String>()
        });
        lines.collect::<Vec<_>>().join("\n")
    }

    /// Số hàng của mọi bảng mà lượt nhập chạm tới.
    fn rows(&self) -> Vec<i64> {
        let tables = [
            "objects",
            "stories",
            "volumes",
            "chapters",
            "chapter_kinds",
            "chapter_placements",
            "chapter_docs",
            "docs",
            "doc_placements",
            "doc_versions",
            "doc_revisions",
            "doc_heads",
            "content_blobs",
            "core_events",
            "structure_ops",
            "scope_settings",
            "import_receipts",
        ];
        self.vault()
            .read(DbFile::Workspace, |conn| {
                tables
                    .iter()
                    .map(|table| {
                        let sql = format!("SELECT count(*) FROM {table}");
                        Ok(conn.query_row(&sql, [], |row| row.get(0))?)
                    })
                    .collect()
            })
            .unwrap()
    }

    fn lifecycles(&self, kind: &str) -> Vec<String> {
        self.vault()
            .read(DbFile::Workspace, |conn| {
                Ok(conn
                    .prepare("SELECT lifecycle FROM objects WHERE kind = ?1 ORDER BY lifecycle")?
                    .query_map([kind], |row| row.get(0))?
                    .collect::<Result<_, _>>()?)
            })
            .unwrap()
    }

    fn edit(&self, doc_id: DocId) {
        let context_id = self
            .vault()
            .read(DbFile::Workspace, |conn| {
                Ok(conn.query_row(
                    "SELECT context_id FROM doc_heads WHERE doc_id = ?1",
                    [doc_id.to_bytes()],
                    |row| row.get(0).map(crate::common::id::ContextId::from_bytes),
                )?)
            })
            .unwrap();
        let target = DocTarget { context_id, doc_id };
        write_fixture_revisions(
            self.vault(),
            target,
            &[(Uuid::new_v4(), "auto", NOW)],
            false,
        );
    }

    fn discard(&self, import_id: OpId, op_id: OpId) -> Result<(), AppError> {
        let editor = Editor::new(self.vault().clone());
        let req = VaultFileImportDiscardReq { op_id, import_id };
        vault_file_import_discard(&editor, req, NOW + 1, &[], &[]).map(|_| ())
    }
}

fn book(chapters: std::ops::RangeInclusive<usize>) -> String {
    chapters
        .map(|number| format!("# Chương {number}: Bến {number}\n\nGió về bến {number}.\n\n"))
        .collect()
}

fn new_story() -> FileImportDestination {
    FileImportDestination::NewStory {
        title: None,
        language_tag: None,
        first_chapter_no: None,
        quote_style: None,
    }
}

fn story_of(receipt: &Value) -> StoryId {
    serde_json::from_value(receipt["story_id"].clone()).unwrap()
}

fn edit(chapter: u32) -> FileImportEdit {
    FileImportEdit {
        chapter,
        ..FileImportEdit::default()
    }
}

// Nghiệm thu P-G35, ca 1, 13: đủ 60 Chương theo thứ tự, tên Truyện từ tên tệp, mốc đầu có nhãn.
#[test]
fn imports_sixty_chapters_into_a_new_story() {
    let case = Case::new();
    let path = case.file("Mùa gió chướng.md", &book(1..=60));
    let request = case.request(
        &[path],
        FileImportDestination::NewStory {
            title: Some(" ".into()),
            language_tag: Some("en".into()),
            first_chapter_no: None,
            quote_style: None,
        },
    );
    let receipt = case.run(&request).unwrap();
    let story_id = story_of(&receipt);
    let chapters = case.chapters(story_id);
    assert_eq!(chapters.len(), 60);
    for (index, chapter) in chapters.iter().enumerate() {
        assert_eq!(chapter.chapter_no, Some(index as i64 + 1));
        assert_eq!(chapter.title, format!("Bến {}", index + 1));
    }
    assert!(chapters.iter().all(|chapter| chapter.sort_key.len() < 6));
    assert_eq!(
        receipt["first_chapter_id"],
        serde_json::json!(chapters[0].chapter_id)
    );
    assert_eq!(case.text(chapters[39].doc_id.unwrap()), "Gió về bến 40.");
    let found = lib_story_get(case.vault(), LibStoryGetReq { story_id }).unwrap();
    assert_eq!(found.story.title, "Mùa gió chướng");

    let first: (String, String, bool, String, Option<i64>) = case
        .vault()
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT v.label, r.save_kind, r.is_content_write, d.language_tag,
                        h.last_content_write_utc_ms
                 FROM doc_versions v JOIN doc_revisions r USING (version_id)
                 JOIN docs d ON d.doc_id = v.doc_id JOIN doc_heads h ON h.doc_id = v.doc_id
                 WHERE v.doc_id = ?1",
                [chapters[0].doc_id.unwrap().to_bytes()],
                |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                    ))
                },
            )?)
        })
        .unwrap();
    let label = "Nhập từ Mùa gió chướng.md".to_owned();
    assert_eq!(
        first,
        (label, "import".into(), true, "en".into(), Some(NOW))
    );
    // Chương tạo sau lượt nhập cũng theo ngôn ngữ đã chọn.
    let later = lib_chapter_create(
        case.vault(),
        LibChapterCreateReq {
            op_id: OpId::new(),
            story_id,
            context_id: None,
            volume_id: None,
        },
        NOW,
    )
    .unwrap();
    assert_eq!(later.chapter_no, Some(61));
    let language: String = case
        .vault()
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT language_tag FROM docs WHERE doc_id = ?1",
                [later.doc_id.to_bytes()],
                |row| row.get(0),
            )?)
        })
        .unwrap();
    assert_eq!(language, "en");
}

// Báo cáo vòng 1 của #1797: tên tệp ở dạng tách dấu thì tên Truyện vẫn là NFC, như tên Chương.
#[test]
fn names_the_story_in_composed_form() {
    let case = Case::new();
    let path = case.file("Be\u{302}\u{301}n.md", &book(1..=2));
    let story_id = story_of(&case.run(&case.request(&[path], new_story())).unwrap());
    let found = lib_story_get(case.vault(), LibStoryGetReq { story_id }).unwrap();
    assert_eq!(found.story.title, "B\u{1ebf}n");
}

// Nghiệm thu P-G35, ca 2, 3, 6: Quyển mới, Quyển đang có ở giữa Truyện, cuối Truyện.
#[test]
fn places_chapters_at_every_destination() {
    let case = Case::new();
    let story_id = story(case.vault());
    let old = volume(case.vault(), story_id);
    let create = |volume_id| {
        let req = LibChapterCreateReq {
            op_id: OpId::new(),
            story_id,
            context_id: None,
            volume_id,
        };
        crate::foundation::n2_library::create_chapter_fixture(case.vault(), req, 1).unwrap()
    };
    create(Some(old));
    let outside = create(None).chapter_id;

    let path = case.file("Thêm.md", &book(1..=2));
    let into_old = FileImportDestination::Volume {
        story_id,
        volume_id: old,
    };
    case.run(&case.request(std::slice::from_ref(&path), into_old))
        .unwrap();
    let chapters = case.chapters(story_id);
    let places: Vec<_> = chapters.iter().map(|chapter| chapter.volume_id).collect();
    assert_eq!(places, [Some(old), Some(old), Some(old), None]);
    assert_eq!(chapters[3].chapter_id, outside);
    assert_eq!(chapters[3].chapter_no, Some(4));

    let into_new = FileImportDestination::NewVolume {
        story_id,
        title: Some("Quyển thêm".into()),
    };
    // Trùng tên với hai Chương vừa nhập: đánh dấu, vẫn thêm mới.
    let preview = case.preview(std::slice::from_ref(&path), Some(into_new.clone()));
    assert!(preview.chapters.iter().all(|chapter| chapter.title_exists));
    let request = case.request(std::slice::from_ref(&path), into_new);
    let receipt = case.run(&request).unwrap();
    let end = FileImportDestination::StoryEnd { story_id };
    case.run(&case.request(&[path], end)).unwrap();
    let chapters = case.chapters(story_id);
    assert_eq!(chapters.len(), 8);
    let added: VolumeId = serde_json::from_value(receipt["volume_ids"][0].clone()).unwrap();
    assert!(
        chapters[4..6]
            .iter()
            .all(|chapter| chapter.volume_id == Some(added))
    );
    assert!(
        chapters[6..]
            .iter()
            .all(|chapter| chapter.volume_id.is_none())
    );
    let found = lib_story_get(case.vault(), LibStoryGetReq { story_id }).unwrap();
    assert_eq!(found.volumes.last().unwrap().title, "Quyển thêm");
}

// Nghiệm thu P-G74, ca 9: cả lượt vào Quyển trống đứng trước Chương của Quyển sau, đúng thứ tự tệp.
#[test]
fn imports_into_an_empty_volume_before_a_written_one() {
    let case = Case::new();
    let story_id = story(case.vault());
    let empty = volume(case.vault(), story_id);
    rename(&case, story_id, empty);
    let written = volume(case.vault(), story_id);
    let req = LibChapterCreateReq {
        op_id: OpId::new(),
        story_id,
        context_id: None,
        volume_id: Some(written),
    };
    let old = lib_chapter_create(case.vault(), req, 1).unwrap().chapter_id;
    let path = case.file("Thêm.md", &book(1..=60));
    let destination = FileImportDestination::Volume {
        story_id,
        volume_id: empty,
    };
    case.run(&case.request(&[path], destination)).unwrap();
    let chapters = case.chapters(story_id);
    assert_eq!(chapters.len(), 61);
    for (index, chapter) in chapters[..60].iter().enumerate() {
        assert_eq!(chapter.volume_id, Some(empty));
        assert_eq!(chapter.title, format!("Bến {}", index + 1));
    }
    assert_eq!(chapters[60].chapter_id, old);
    assert_eq!(chapters[60].chapter_no, Some(61));
}

// Quyển có tên thì lượt thêm Quyển sau không mở lại nó.
fn rename(case: &Case, story_id: StoryId, volume_id: VolumeId) {
    let req = LibVolumeUpdateReq {
        op_id: OpId::new(),
        story_id,
        volume_id,
        title: Some("Quyển đầu".into()),
        cover: None,
    };
    lib_volume_update(case.vault(), req, 1).unwrap();
}

// Nghiệm thu P-G69, ca 7, 7b: Truyện mới nhận số đầu và kiểu ngoặc cùng giao dịch nhập; số ngoài
// khoảng thì không để lại gì.
#[test]
fn a_new_story_takes_the_first_number_and_the_quote_style() {
    let case = Case::new();
    let path = case.file("Tiếp.md", &book(41..=60));
    let run = |first_chapter_no, quote_style| {
        let destination = FileImportDestination::NewStory {
            title: None,
            language_tag: None,
            first_chapter_no,
            quote_style,
        };
        case.run(&case.request(std::slice::from_ref(&path), destination))
    };
    let settings = |receipt: &Value| {
        let req = CfgScopeGetReq {
            target: ScopeTarget::Story(story_of(receipt)),
        };
        let settings = cfg_scope_get(case.vault(), req).unwrap().settings;
        ["lib.first_chapter_no", "ed.quote_style"].map(|key| {
            let found = &settings[key];
            (
                found.value.clone(),
                matches!(found.source, ScopeSource::Scope(_)),
            )
        })
    };
    let receipt = run(Some(41), Some(FileImportQuoteStyle::Straight)).unwrap();
    let numbers: Vec<_> = case
        .titles(story_of(&receipt))
        .into_iter()
        .map(|(number, _)| number)
        .collect();
    assert_eq!(numbers, (41..=60).map(Some).collect::<Vec<_>>());
    assert_eq!(
        settings(&receipt),
        [(41.into(), true), ("straight".into(), true)]
    );

    let receipt = run(Some(0), None).unwrap();
    assert_eq!(case.titles(story_of(&receipt))[0].0, Some(0));
    let receipt = run(None, None).unwrap();
    assert_eq!(case.titles(story_of(&receipt))[0].0, Some(1));
    assert!(settings(&receipt).iter().all(|(_, own)| !own));

    let before = case.rows();
    for number in [-1, 100_000] {
        assert_eq!(run(Some(number), None).unwrap_err().code, "input.invalid");
    }
    assert_eq!(case.rows(), before);
}

const VOLUMES: &str = "Lời thưa của người viết.\n\n# Quyển 1: Mưa\n\n## Chương 1: Một\n\nA.\n\n## Chương 2: Hai\n\nB.\n\n# Quyển 2: Nắng\n\n## Chương 3: Ba\n\nC.\n";

// Nghiệm thu P-G35, ca 4, 4b, 4c: Quyển của tệp và «Phần đầu».
#[test]
fn keeps_or_drops_the_volumes_of_the_file() {
    let case = Case::new();
    let path = case.file("Ba quyển.md", VOLUMES);
    let mut request = case.request(std::slice::from_ref(&path), new_story());
    let receipt = case.run(&request).unwrap();
    let story_id = story_of(&receipt);
    let found = lib_story_get(case.vault(), LibStoryGetReq { story_id }).unwrap();
    let names: Vec<_> = found
        .volumes
        .iter()
        .map(|volume| volume.title.as_str())
        .collect();
    assert_eq!(names, ["Mưa", "Nắng"]);
    let places: Vec<_> = case
        .chapters(story_id)
        .iter()
        .map(|c| c.volume_id)
        .collect();
    let ids: Vec<_> = found
        .volumes
        .iter()
        .map(|volume| Some(volume.volume_id))
        .collect();
    assert_eq!(places, [ids[0], ids[0], ids[1]]);
    // «Phần đầu» là bản thảo của Truyện.
    let draft: [u8; 16] = case
        .vault()
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT doc_id FROM doc_placements WHERE scope_id = ?1 AND volume_id IS NULL",
                [story_id.to_bytes()],
                |row| row.get(0),
            )?)
        })
        .unwrap();
    assert_eq!(
        case.text(DocId::from_bytes(draft)),
        "Lời thưa của người viết."
    );

    // Bỏ cấp Quyển, và «Phần đầu» thành Chương.
    request.op_id = OpId::new();
    request.skip_volumes = true;
    request.edits = vec![FileImportEdit {
        kind: Some(FileImportKind::Main),
        title: Some("Lời thưa".into()),
        ..edit(0)
    }];
    let receipt = case.run(&request).unwrap();
    assert_eq!(receipt["volume_ids"], serde_json::json!([]));
    let flat = story_of(&receipt);
    let titles: Vec<_> = case
        .titles(flat)
        .into_iter()
        .map(|(_, title)| title)
        .collect();
    assert_eq!(titles, ["Lời thưa", "Một", "Hai", "Ba"]);

    let end = FileImportDestination::StoryEnd { story_id: flat };
    assert!(
        case.preview(std::slice::from_ref(&path), Some(end.clone()))
            .volumes_dropped
    );
    let receipt = case.run(&case.request(&[path], end)).unwrap();
    assert_eq!(receipt["volume_ids"], serde_json::json!([]));
}

// Nghiệm thu P-G35, ca 5, 7, 7b: nhập đúng như đã chỉnh; «Mở đầu» không lấy số.
#[test]
fn writes_what_the_author_changed() {
    let case = Case::new();
    let text = "Mở đầu\n\nTối.\n\nChương 1: Một\n\nA.\n\nChương 2: Hai\n\nB.\n\nChương 3: Ba\n\nC.\n\nChương 4: Bốn\n\nD.\n\nNgoại truyện: Hội\n\nE.\n";
    let path = case.file("Sửa.txt", text);
    let mut request = case.request(&[path], new_story());
    let story_id = story_of(&case.run(&request).unwrap());
    let titles = case.titles(story_id);
    let expected = [
        (None, "Mở đầu"),
        (Some(1), "Một"),
        (Some(2), "Hai"),
        (Some(3), "Ba"),
        (Some(4), "Bốn"),
        (Some(5), "Hội"),
    ];
    assert_eq!(
        titles,
        expected.map(|(number, title)| (number, title.to_owned()))
    );
    let first = &case.chapters(story_id)[0];
    assert_eq!(
        (first.kind_id.as_str(), first.position_no),
        ("unnumbered", Some(1))
    );

    request.op_id = OpId::new();
    request.edits = vec![
        FileImportEdit {
            kind: Some(FileImportKind::Main),
            ..edit(0)
        },
        FileImportEdit {
            title: Some("Khởi đầu".into()),
            ..edit(1)
        },
        FileImportEdit {
            merge_into_previous: true,
            ..edit(2)
        },
        FileImportEdit {
            selected: Some(false),
            ..edit(3)
        },
        FileImportEdit {
            kind: Some(FileImportKind::Unnumbered),
            ..edit(4)
        },
    ];
    let story_id = story_of(&case.run(&request).unwrap());
    let expected = [
        (Some(1), "Mở đầu"),
        (Some(2), "Khởi đầu"),
        (None, "Bốn"),
        (Some(3), "Hội"),
    ];
    assert_eq!(
        case.titles(story_id),
        expected.map(|(number, title)| (number, title.to_owned()))
    );
    // Gộp giữ cả dòng tên của Chương bị gộp.
    let merged = case.text(case.chapters(story_id)[1].doc_id.unwrap());
    assert_eq!(merged, "A.\nChương 2: Hai\nB.");

    // Gộp vào Chương đã bỏ thì từ chối, không lặng lẽ mất chữ.
    request.op_id = OpId::new();
    request.edits = vec![
        FileImportEdit {
            selected: Some(false),
            ..edit(1)
        },
        FileImportEdit {
            merge_into_previous: true,
            ..edit(2)
        },
    ];
    let before = case.rows();
    assert_eq!(case.run(&request).unwrap_err().code, "input.invalid");
    assert_eq!(case.rows(), before);
}

// Nghiệm thu P-F66, ca 3b: «Lên một chỗ», «Xuống một chỗ» ở bản xem trước; gộp theo thứ tự đã xếp.
#[test]
fn writes_the_order_the_author_chose() {
    let case = Case::new();
    let paths = ["A.txt", "B.txt", "C.txt"].map(|name| case.file(name, &format!("Chữ {name}.")));
    let mut request = case.request(&paths, new_story());
    request.order = vec![2, 0, 1];
    request.edits = vec![FileImportEdit {
        merge_into_previous: true,
        ..edit(0)
    }];
    let story_id = story_of(&case.run(&request).unwrap());
    let titles = [(Some(1), "C".to_owned()), (Some(2), "B".to_owned())];
    assert_eq!(case.titles(story_id), titles);
    let merged = case.text(case.chapters(story_id)[0].doc_id.unwrap());
    assert!(merged.find("C.txt") < merged.find("A.txt"), "{merged}");

    let before = case.rows();
    for order in [vec![0, 1], vec![0, 1, 1], vec![0, 1, 3], vec![0, 1, 2, 2]] {
        request.op_id = OpId::new();
        request.order = order;
        let error = case.run(&request).unwrap_err();
        assert_eq!(error.code, "input.invalid");
        assert_eq!(error.fields.unwrap()[0].field, "order");
    }
    assert_eq!(case.rows(), before);
}

// Ca 3b: còn cấp Quyển thì mục chỉ đổi chỗ trong Quyển; bỏ cấp Quyển thì đổi được khắp lượt.
#[test]
fn keeps_every_chapter_in_its_volume_when_reordered() {
    let case = Case::new();
    let text = "# Quyển 1\n\n## Một\n\nA.\n\n## Hai\n\nB.\n\n# Quyển 2\n\n## Ba\n\nC.\n";
    let mut request = case.request(&[case.file("Sách.md", text)], new_story());
    request.order = vec![1, 0, 2];
    let story_id = story_of(&case.run(&request).unwrap());
    let titles = |story_id| -> Vec<String> {
        let chapters = case.titles(story_id).into_iter();
        chapters.map(|(_, title)| title).collect()
    };
    assert_eq!(titles(story_id), ["Hai", "Một", "Ba"]);

    request.op_id = OpId::new();
    request.order = vec![2, 0, 1];
    assert_eq!(case.run(&request).unwrap_err().code, "input.invalid");
    request.op_id = OpId::new();
    request.skip_volumes = true;
    let story_id = story_of(&case.run(&request).unwrap());
    assert_eq!(titles(story_id), ["Ba", "Một", "Hai"]);
}

// Nghiệm thu P-F66, ca 4b: nhập năm Chương rồi nhập lại cả tệp. Chương không tên nhận ra bằng số và dòng
// đầu; Chương đã đặt tên mang số đó thì không.
#[test]
fn marks_the_chapters_the_story_may_already_have() {
    let case = Case::new();
    let text = "# Chương 1\n\nA.\n\n# Chương 2: Hai\n\nB.\n\n# Chương 3\n\nC.\n\n# Chương 4: Bốn\n\nD.\n\n# Chương 5-6\n\nE.\n";
    let path = case.file("Sách.md", text);
    let mut request = case.request(std::slice::from_ref(&path), new_story());
    request.edits = vec![
        FileImportEdit {
            title: Some("Đã đặt tên".into()),
            ..edit(2)
        },
        FileImportEdit {
            selected: Some(false),
            ..edit(3)
        },
    ];
    let story_id = story_of(&case.run(&request).unwrap());
    let end = FileImportDestination::StoryEnd { story_id };
    let marks = |destination| -> Vec<bool> {
        let preview = case.preview(std::slice::from_ref(&path), destination);
        let chapters = preview.chapters.iter();
        assert!(preview.chapters.iter().all(|chapter| chapter.selected));
        chapters.map(|chapter| chapter.title_exists).collect()
    };
    assert_eq!(marks(Some(end)), [true, true, false, false, false]);
    assert_eq!(marks(Some(new_story())), [false; 5]);

    case.vault()
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO chapter_kinds (story_id, kind_id, name, counts_in_order, numbering)
                 VALUES (?1, 'side', 'Ngoại truyện', 0, 'own_seq')",
                [story_id.to_bytes()],
            )?;
            tx.execute("UPDATE chapters SET kind_id = 'side' WHERE title = ''", [])?;
            Ok(())
        })
        .unwrap();
    let end = FileImportDestination::StoryEnd { story_id };
    assert_eq!(marks(Some(end)), [false, true, false, false, false]);
}

// Nghiệm thu P-F66, ca 4c: Quyển sau cũng đánh từ Chương 1 không phải là Quyển trước. Chỉ Chương trùng cả
// dòng đầu mới có dấu, tính theo bản đang viết; Chương trống không có gì để so.
#[test]
fn the_same_number_alone_does_not_mark_a_chapter() {
    let case = Case::new();
    let untitled = |body: &dyn Fn(usize) -> String| -> String {
        (1..=30)
            .map(|number| format!("# Chương {number}\n\n{}\n\n", body(number)))
            .collect()
    };
    let first = case.file(
        "Một.md",
        &untitled(&|number| match number {
            30 => String::new(),
            _ => format!("Gió về bến {number}.\n\nNước lên."),
        }),
    );
    let story_id = story_of(&case.run(&case.request(&[first], new_story())).unwrap());
    let marks = |name: &str, text: &str| -> Vec<usize> {
        let end = FileImportDestination::StoryEnd { story_id };
        let chapters = case.preview(&[case.file(name, text)], Some(end)).chapters;
        assert_eq!(chapters.len(), 30);
        let marked = chapters.iter().enumerate();
        marked
            .filter_map(|(index, chapter)| chapter.title_exists.then_some(index + 1))
            .collect()
    };
    let second = |number| match number {
        30 => String::new(),
        _ => format!("Nắng lên đồi {number}.\n\nNước lên."),
    };
    assert_eq!(marks("Hai.md", &untitled(&second)), [0; 0]);

    // Sửa phần sau của Chương thì vẫn là Chương đó; dòng trống trên đầu không tính.
    let third = |number| match number {
        7 => "Gió về bến 7.\n\nĐã viết lại.".to_owned(),
        8 => "Gió về bến 9.".to_owned(),
        _ => second(number),
    };
    assert_eq!(marks("Ba.md", &untitled(&third)), [7]);
}

// Nghiệm thu P-F66, ca 6c: một tệp hỏng trong mười hai tệp. Lỗi nói vị trí của tệp, ở cả bản xem trước lẫn
// lượt ghi, và phần chẩn đoán không có tên tệp.
#[test]
fn a_broken_file_is_named_by_its_position() {
    let case = Case::new();
    let paths: Vec<String> = (1..=12)
        .map(|number| case.file(&format!("Bến {number}.txt"), "Nước lên."))
        .collect();
    let request = case.request(&paths, new_story());
    let preview = || {
        let req = FileImportPreviewReq {
            paths: paths.clone(),
            split: None,
            drop_blank_paragraphs: None,
            skip_volumes: false,
            destination: None,
        };
        vault_file_import_preview(case.vault(), &req).unwrap_err()
    };
    let position = |error: &AppError| {
        let fields = error.fields.as_ref().unwrap();
        assert_eq!(fields.len(), 1);
        fields[0].field.clone()
    };
    fs::write(&paths[3], [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1]).unwrap();
    for error in [preview(), case.run(&request).unwrap_err()] {
        assert_eq!(error.code, "io.unreadable");
        assert_eq!(position(&error), "files:3");
        let detail = error.detail.unwrap();
        assert!(detail.contains("reason"), "{detail}");
        assert!(!detail.contains("Bến"), "{detail}");
    }
    fs::remove_file(&paths[0]).unwrap();
    assert_eq!(position(&preview()), "files:0");
}

// Nghiệm thu P-F66, ca 2d: hai tệp, mỗi tệp một Quyển; tên Quyển sửa ở bản xem trước được ghi cùng lượt.
#[test]
fn writes_the_volume_titles_the_author_changed() {
    let case = Case::new();
    let text = "# Chương 1\n\nA.\n\n# Chương 2\n\nB.\n";
    let paths = ["1 Mùa mưa.md", "2 Mùa nắng.md"].map(|name| case.file(name, text));
    let mut request = case.request(&paths, new_story());
    request.volume_titles = vec![None, Some("Mùa gặt".into())];
    let story_id = story_of(&case.run(&request).unwrap());
    let story = lib_story_get(case.vault(), LibStoryGetReq { story_id }).unwrap();
    let titles: Vec<_> = story.volumes.iter().map(|volume| &volume.title).collect();
    assert_eq!(titles, ["1 Mùa mưa", "Mùa gặt"]);

    request.op_id = OpId::new();
    request.volume_titles = vec![None];
    let error = case.run(&request).unwrap_err();
    assert_eq!(error.fields.unwrap()[0].field, "volume_titles");
}

// Nghiệm thu P-G35, ca 5c: đổi ô dòng trống rồi nhập, kho giống bản xem trước.
#[test]
fn blank_lines_follow_the_preview() {
    let case = Case::new();
    let path = case.file(
        "Thưa.txt",
        "Chương 1\n\nA.\n\n\nB.\n\nChương 2\n\nC.\n\n\nD.\n",
    );
    for drop in [true, false] {
        let preview = vault_file_import_preview(
            case.vault(),
            &FileImportPreviewReq {
                paths: vec![path.clone()],
                split: Some(FileImportSplit::ChapterLine),
                drop_blank_paragraphs: Some(drop),
                skip_volumes: false,
                destination: None,
            },
        )
        .unwrap();
        let mut request = case.request(std::slice::from_ref(&path), new_story());
        request.split = preview.split.clone();
        request.drop_blank_paragraphs = drop;
        let story_id = story_of(&case.run(&request).unwrap());
        let chapters = case.chapters(story_id);
        assert_eq!(chapters.len(), 2);
        for (chapter, shown) in chapters.iter().zip(&preview.chapters) {
            assert_eq!(case.text(chapter.doc_id.unwrap()), shown.excerpt);
        }
    }
}

// Nghiệm thu P-G35, MD-360: kiểu ngoặc kép có nhiều hơn, tính chung mọi tệp; không rõ thì để trống.
#[test]
fn tells_which_quotes_the_files_use() {
    let case = Case::new();
    let straight = case.file("1.txt", "\"Về đi!\" Sáu nói. \"Khuya rồi.\"\n");
    let curly = case.file("2.txt", "“Chưa.” Hạnh ngồi yên.\n");
    let more_curly = case.file("3.txt", "“Một.” “Hai.”\n");
    let none = case.file("4.txt", "Nước ròng, 'lặng' và «êm».\n");
    let style = |paths: &[&String]| {
        let paths: Vec<_> = paths.iter().map(|path| (*path).clone()).collect();
        case.preview(&paths, None).quote_style
    };
    assert_eq!(
        style(&[&straight, &curly]),
        Some(FileImportQuoteStyle::Straight)
    );
    assert_eq!(style(&[&curly, &none]), Some(FileImportQuoteStyle::Curly));
    assert_eq!(style(&[&straight, &more_curly]), None);
    assert_eq!(style(&[&none]), None);
}

// Nghiệm thu P-G35, ca 8, 9: ngắt ở đâu kho cũng như trước; gửi lại cùng mã thì đúng một lượt.
#[test]
fn an_interrupted_import_leaves_nothing_behind() {
    let case = Case::new();
    let path = case.file("Ngắt.md", &book(1..=5));
    let request = case.request(std::slice::from_ref(&path), new_story());
    let before = case.rows();
    for (point, at) in [
        ("file_import.before", 1),
        ("file_import.chapter", 3),
        ("file_import.after", 1),
    ] {
        let at = NonZeroUsize::new(at).unwrap();
        let (result, _) = with_breakpoints(&[(point, at)], || case.run(&request)).unwrap();
        assert!(result.is_err(), "{point}");
        assert_eq!(case.rows(), before, "{point}");
    }
    let cancelled = vault_file_import(case.vault(), &request, &AtomicBool::new(true), NOW);
    assert_eq!(cancelled.unwrap_err().code, "op.cancelled");
    assert_eq!(case.rows(), before);

    let receipt = case.run(&request).unwrap();
    let after = case.rows();
    fs::remove_file(&path).unwrap();
    assert_eq!(case.run(&request).unwrap(), receipt);
    assert_eq!(case.rows(), after);
    // Tệp mất trước khi đọc.
    let missing = VaultFileImportReq {
        op_id: OpId::new(),
        ..request
    };
    assert!(case.run(&missing).unwrap_err().code.starts_with("io."));
    assert_eq!(case.rows(), after);
    // Tệp thứ hai mất sau khi tệp thứ nhất đã đọc xong.
    let paths = [
        case.file("1.md", &book(1..=2)),
        case.file("2.md", &book(3..=4)),
    ];
    let request = case.request(&paths, new_story());
    fs::remove_file(&paths[1]).unwrap();
    assert!(case.run(&request).unwrap_err().code.starts_with("io."));
    assert_eq!(case.rows(), after);
}

// Hủy trong vòng ghi: cờ bật sau khi giao dịch đã mở vẫn quay lui hết.
#[test]
fn cancelling_between_chapters_rolls_back() {
    let case = Case::new();
    let path = case.file("Hủy.md", &book(1..=5));
    let request = case.request(std::slice::from_ref(&path), new_story());
    let batch = Batch::read(&[Path::new(&path)], &AtomicBool::new(false)).unwrap();
    let prepared = batch.prepare(&request, &AtomicBool::new(false)).unwrap();
    let before = case.rows();
    let result = case.vault().write(DbFile::Workspace, |tx| {
        write::write(tx, &request, &prepared, &AtomicBool::new(true), NOW).map(|_| ())
    });
    assert_eq!(result.unwrap_err().code, "op.cancelled");
    assert_eq!(case.rows(), before);
}

// Nghiệm thu P-G35, bất biến 3 và ca 10: tệp đổi sau khi xem trước; đích ở Lưu trữ.
#[test]
fn refuses_a_changed_file_and_an_archived_story() {
    let case = Case::new();
    let path = case.file("Đổi.md", &book(1..=3));
    let request = case.request(std::slice::from_ref(&path), new_story());
    case.file("Đổi.md", &book(1..=4));
    let before = case.rows();
    assert_eq!(case.run(&request).unwrap_err().code, "conflict.stale");

    let story_id = story(case.vault());
    let request = case.request(&[path], FileImportDestination::StoryEnd { story_id });
    case.vault()
        .write(DbFile::Workspace, |tx| {
            let operation = ArchiveOperation {
                op_id: OpId::new(),
                root_object_id: story_id.0,
                reason: None,
                now: NOW,
            };
            archive(tx, &operation, &[])
        })
        .unwrap();
    assert_eq!(case.run(&request).unwrap_err().code, "notfound.archived");
    assert_eq!(before.last(), case.rows().last());
}

// Nghiệm thu P-G35, ca 12: chạy tay ở bản phát hành, in thời gian giữ khóa ghi.
// cargo test --release -p lilikan-core three_thousand -- --ignored --nocapture
#[test]
#[ignore = "manual release measurement"]
fn writes_three_thousand_chapters() {
    let case = Case::new();
    let body = "Gió chướng về sớm, nước ròng kéo theo mùi bùn non. ".repeat(60);
    let text: String = (1..=3_000)
        .map(|number| format!("# Chương {number}: Bến {number}\n\n{body}{number}\n\n{body}\n\n"))
        .collect();
    let path = case.file("Dài.md", &text);
    let request = case.request(std::slice::from_ref(&path), new_story());
    let started = std::time::Instant::now();
    let idle = AtomicBool::new(false);
    let batch = Batch::read(&[Path::new(&path)], &idle).unwrap();
    let prepared = batch.prepare(&request, &idle).unwrap();
    let ready = started.elapsed();
    case.vault()
        .write(DbFile::Workspace, |tx| {
            // Biên nhận trỏ tới hàng việc.
            tx.execute(
                "INSERT INTO op_jobs (job_id, job_kind, item_count, requested_utc_ms) VALUES (?1, 'vault_file_import', 0, 0)",
                [request.op_id.to_bytes()],
            )?;
            write::write(tx, &request, &prepared, &idle, NOW).map(|_| ())
        })
        .unwrap();
    let total = started.elapsed();
    eprintln!("read and pack {ready:?}, write lock {:?}", total - ready);
    assert!(total - ready < std::time::Duration::from_secs(5));
}
