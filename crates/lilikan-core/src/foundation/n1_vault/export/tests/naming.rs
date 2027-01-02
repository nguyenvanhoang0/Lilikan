//! Bảng ca của P-G29: tên tệp mang số Chương của Truyện, không phụ thuộc phạm vi xuất.

use rusqlite::params;

use super::*;
use crate::{
    common::id::{ChapterId, VolumeId},
    foundation::n2_library::LibChapterCreateRes,
};

impl StoryFixture {
    fn rename(&self, chapter: ChapterId, title: &str) {
        self.sql(
            "UPDATE chapters SET title = ?2 WHERE chapter_id = ?1",
            chapter,
            title,
        );
    }

    /// Thêm loại Chương với cách đánh số riêng rồi gán cho một Chương.
    fn set_kind(&self, chapter: ChapterId, name: &str, numbering: &str) {
        self.vault
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "INSERT OR IGNORE INTO chapter_kinds (story_id, kind_id, name, numbering)
                     VALUES (?1, ?2, ?3, ?4)",
                    params![self.story_id.to_bytes(), numbering, name, numbering],
                )?;
                Ok(())
            })
            .unwrap();
        self.sql(
            "UPDATE chapters SET kind_id = ?2 WHERE chapter_id = ?1",
            chapter,
            numbering,
        );
    }

    fn sql(&self, statement: &str, chapter: ChapterId, value: &str) {
        self.vault
            .write(DbFile::Workspace, |tx| {
                assert_eq!(
                    tx.execute(statement, params![chapter.to_bytes(), value])?,
                    1
                );
                Ok(())
            })
            .unwrap();
    }

    fn archive(&self, root: Uuid, members: &[Uuid]) {
        self.vault
            .write(DbFile::Workspace, |tx| {
                archive(
                    tx,
                    &ArchiveOperation {
                        op_id: OpId::new(),
                        root_object_id: root,
                        reason: None,
                        now: 4,
                    },
                    members,
                )
            })
            .unwrap();
    }

    fn volume(&self) -> VolumeId {
        lib_volume_create(
            &self.vault,
            LibVolumeCreateReq {
                op_id: OpId::new(),
                story_id: self.story_id,
            },
            4,
        )
        .unwrap()
        .volume_id
    }

    fn place(&self, chapter: ChapterId, volume: Option<VolumeId>, before: Option<ChapterId>) {
        lib_chapter_move(
            &self.vault,
            LibChapterMoveReq {
                op_id: OpId::new(),
                story_id: self.story_id,
                context_id: None,
                chapter_id: chapter,
                volume_id: volume,
                before_chapter_id: before,
            },
            5,
        )
        .unwrap();
    }

    fn export(&self, scope: ExportScope, include_archived: bool, replace: bool) -> JobStatus {
        let mut request = self.request();
        request.scope = scope;
        request.include_archived = include_archived;
        request.replace_existing = replace;
        self.run(request)
    }

    fn body(&self, name: &str) -> String {
        fs::read_to_string(self.output.join(name)).unwrap()
    }
}

// Ca 1: hai Quyển xuất riêng vào cùng thư mục giữ số của Truyện và không báo tệp của nhau là thừa.
#[test]
fn g29_01_volumes_share_a_folder_without_mixing_numbers() {
    let fixture = StoryFixture::new();
    let (one, two) = (fixture.volume(), fixture.volume());
    fixture.place(fixture.first.chapter_id, Some(one), None);
    fixture.place(fixture.second.chapter_id, Some(two), None);
    fixture.place(fixture.third.chapter_id, Some(two), None);

    fixture.export(ExportScope::Volume(one), false, false);
    let status = fixture.export(ExportScope::Volume(two), false, false);
    assert_eq!(
        fixture.names(),
        [
            "001-Gặp lại.md",
            "002-Chương 2 Ra khơi.md",
            "003-Gặp lại.md"
        ]
    );
    assert_eq!(status.receipt, None);

    // Xuất riêng một Chương cũng ra đúng số đó.
    let directory = fixture._root.0.join("one");
    fs::create_dir(&directory).unwrap();
    let mut request = fixture.request();
    request.scope = ExportScope::Chapter(fixture.third.chapter_id);
    request.directory = directory.clone();
    fixture.run(request);
    assert!(directory.join("003-Gặp lại.md").is_file());
}

// Ca 2: Chương chưa tên có số ở tên tệp và ở dòng đầu; «Sao chép Markdown» ra cùng nội dung.
#[test]
fn g29_02_untitled_chapter_is_named_by_its_number() {
    let fixture = StoryFixture::new();
    for (chapter, title) in [(&fixture.second, ""), (&fixture.third, " \t")] {
        fixture.rename(chapter.chapter_id, title);
    }
    // Xuất riêng từng Chương vào một thư mục: không đè nhau.
    for chapter in [&fixture.second, &fixture.third] {
        fixture.export(ExportScope::Chapter(chapter.chapter_id), false, false);
    }
    assert_eq!(fixture.names(), ["002-Chương 2.md", "003-Chương 3.md"]);
    let file = fixture.body("002-Chương 2.md");
    let revision = main_revision(&fixture, &fixture.second);
    assert!(file.starts_with("# Chương 2\n"), "{file}");
    assert_eq!(copied(&fixture, &fixture.second, revision), file);
}

fn main_revision(fixture: &StoryFixture, chapter: &LibChapterCreateRes) -> Uuid {
    fixture
        .vault
        .read(DbFile::Workspace, |conn| {
            Ok(read_main_tip(conn, fixture.context_id, chapter.doc_id)?.revision_id)
        })
        .unwrap()
}

fn copied(fixture: &StoryFixture, chapter: &LibChapterCreateRes, revision: Uuid) -> String {
    fixture
        .vault
        .chapter_markdown(fixture.context_id, chapter.doc_id, revision)
        .unwrap()
        .markdown
}

// Ca 3: đổi thứ tự rồi xuất lại thì nêu tệp cũ nay thừa, không xóa, không nhắc tệp tác giả đã sửa.
#[test]
fn g29_03_reordered_story_reports_leftover_files() {
    let fixture = StoryFixture::new();
    fixture.export(ExportScope::Story, false, false);
    fixture.place(
        fixture.third.chapter_id,
        None,
        Some(fixture.first.chapter_id),
    );
    fixture.rename(fixture.third.chapter_id, "Đêm hội");
    fs::write(fixture.output.join("001-Lạ.md"), "x").unwrap();

    let status = fixture.export(ExportScope::Story, false, false);
    assert_eq!(
        status.receipt,
        Some(json!({ "leftover_files": [
            "001-Gặp lại.md", "002-Chương 2 Ra khơi.md", "003-Gặp lại.md",
        ] }))
    );
    assert_eq!(fixture.names().len(), 7, "nothing is deleted");

    // Tệp tác giả đã sửa và tệp đã xóa không còn trong danh sách.
    fs::write(fixture.output.join("001-Gặp lại.md"), "sửa").unwrap();
    fs::remove_file(fixture.output.join("003-Gặp lại.md")).unwrap();
    assert_eq!(
        fixture.export(ExportScope::Story, false, false).receipt,
        Some(json!({ "leftover_files": ["002-Chương 2 Ra khơi.md"] }))
    );
}

// Ca 3, phạm vi: xuất cả Truyện so mọi lượt; một Chương chỉ so lượt của chính nó; thư mục khác không tính.
#[test]
fn g29_03_leftovers_follow_the_export_scope() {
    let fixture = StoryFixture::new();
    let chapter = |id: ChapterId| {
        fixture
            .export(ExportScope::Chapter(id), false, false)
            .receipt
    };
    chapter(fixture.first.chapter_id);
    chapter(fixture.second.chapter_id);
    fixture.rename(fixture.first.chapter_id, "Mới");
    assert_eq!(
        chapter(fixture.first.chapter_id),
        Some(json!({ "file_name": "001-Mới.md", "leftover_files": ["001-Gặp lại.md"] }))
    );
    fixture.rename(fixture.second.chapter_id, "Hai");
    assert_eq!(
        fixture.export(ExportScope::Story, false, false).receipt,
        Some(json!({ "leftover_files": ["001-Gặp lại.md", "002-Chương 2 Ra khơi.md"] }))
    );

    let mut request = fixture.request();
    request.directory = fixture._root.0.join("elsewhere");
    fs::create_dir(&request.directory).unwrap();
    assert_eq!(fixture.run(request).receipt, None);
}

// Ca 4: loại đánh số riêng và loại không số có tiền tố riêng, không lấn số của dãy chính.
#[test]
fn g29_04_side_story_and_unnumbered_kinds() {
    let fixture = StoryFixture::new();
    fixture.set_kind(fixture.first.chapter_id, "Ngoại truyện", "own_seq");
    fixture.set_kind(fixture.second.chapter_id, "Phụ lục", "none");
    fixture.rename(fixture.first.chapter_id, "Đêm hội đèn");
    fixture.export(ExportScope::Story, false, false);
    assert_eq!(
        fixture.names(),
        [
            "001-Gặp lại.md",
            "KS-Chương 2 Ra khơi.md",
            "NT-001-Đêm hội đèn.md"
        ]
    );

    fixture.rename(fixture.first.chapter_id, "");
    fixture.rename(fixture.second.chapter_id, "");
    fixture.export(ExportScope::Story, false, false);
    let side = fixture.body("NT-001-Ngoại truyện 1.md");
    assert!(side.starts_with("# Ngoại truyện 1\n"), "{side}");
    let revision = main_revision(&fixture, &fixture.first);
    assert_eq!(copied(&fixture, &fixture.first, revision), side);
    let unnumbered = fixture.body("KS-Chưa đặt tên.md");
    assert!(unnumbered.starts_with("# Chưa đặt tên\n"), "{unnumbered}");
}

// Ca 5: tên trùng (kể cả chỉ khác chữ hoa, vì Windows coi là một tệp) hay bị cắt giống nhau thì thêm số,
// và số không đổi theo phạm vi xuất.
#[test]
fn g29_05_colliding_names_get_a_suffix_in_every_scope() {
    let fixture = StoryFixture::new();
    let chapters = [&fixture.first, &fixture.second, &fixture.third];
    for (chapter, title) in chapters.into_iter().zip(["Phụ lục", "PHỤ LỤC", "Phụ lục?"])
    {
        fixture.set_kind(chapter.chapter_id, "Phụ lục", "none");
        fixture.rename(chapter.chapter_id, title);
    }
    for chapter in chapters.into_iter().rev() {
        fixture.export(ExportScope::Chapter(chapter.chapter_id), false, false);
    }
    let names = ["KS-PHỤ LỤC (2).md", "KS-Phụ lục (3).md", "KS-Phụ lục.md"];
    assert_eq!(fixture.names(), names);
    fixture.export(ExportScope::Story, false, false);
    assert_eq!(fixture.names(), names);

    let long = "dài ".repeat(200);
    for chapter in chapters {
        fixture.rename(chapter.chapter_id, &long);
    }
    let directory = fixture._root.0.join("long");
    fs::create_dir(&directory).unwrap();
    let mut request = fixture.request();
    request.directory = directory.clone();
    assert_eq!(fixture.run(request).item_count, 3);
    let files = fs::read_dir(&directory).unwrap().map(|entry| {
        let path = entry.unwrap().path();
        assert!(path.to_str().unwrap().encode_utf16().count() <= 240);
        path.file_name().unwrap().to_str().unwrap().to_owned()
    });
    let mut suffixes = files
        .map(|name| {
            ["(2).md", "(3).md"]
                .into_iter()
                .find(|suffix| name.ends_with(suffix))
        })
        .collect::<Vec<_>>();
    suffixes.sort();
    assert_eq!(suffixes, [None, Some("(2).md"), Some("(3).md")]);
}

// Ca 6: từ Chương 1000 thì tiền tố có bốn chữ số; ký tự cấm được bỏ như trước.
#[test]
fn g29_06_four_digits_from_chapter_one_thousand() {
    let fixture = StoryFixture::new();
    fixture
        .vault
        .write(DbFile::Workspace, |tx| {
            // Chương chỉ có vị trí, đủ để đẩy số; không xuất nên không cần Doc.
            for index in 0..998_u32 {
                let id = Uuid::new_v4();
                tx.execute(
                    "INSERT INTO objects (object_id, kind, owner_part, owner_scope_id, created_utc_ms, updated_utc_ms)
                     SELECT ?1, kind, owner_part, owner_scope_id, created_utc_ms, updated_utc_ms FROM objects
                     WHERE object_id = ?2",
                    params![id.as_bytes(), fixture.first.chapter_id.to_bytes()],
                )?;
                tx.execute(
                    "INSERT INTO chapters (chapter_id, story_id, title, created_utc_ms)
                     VALUES (?1, ?2, '', 1)",
                    params![id.as_bytes(), fixture.story_id.to_bytes()],
                )?;
                tx.execute(
                    "INSERT INTO chapter_placements (context_id, chapter_id, sort_key, story_id)
                     VALUES (?1, ?2, ?3, ?4)",
                    params![
                        fixture.context_id.to_bytes(),
                        id.as_bytes(),
                        format!("!{index:04}"),
                        fixture.story_id.to_bytes()
                    ],
                )?;
            }
            Ok(())
        })
        .unwrap();
    for chapter in [&fixture.first, &fixture.second] {
        fixture.export(ExportScope::Chapter(chapter.chapter_id), false, false);
    }
    assert_eq!(
        fixture.names(),
        ["1000-Chương 2 Ra khơi.md", "999-Gặp lại.md"]
    );
}

// Ca 7: Chương ở Lưu trữ không có số, kể cả Chương đang dùng nằm trong Quyển ở Lưu trữ.
#[test]
fn g29_07_archived_chapters_have_no_number() {
    let fixture = StoryFixture::new();
    let volume = fixture.volume();
    fixture.place(fixture.third.chapter_id, Some(volume), None);
    fixture.rename(fixture.second.chapter_id, "");
    fixture.rename(fixture.third.chapter_id, "");
    let revision = main_revision(&fixture, &fixture.second);
    fixture.archive(fixture.second.chapter_id.0, &[fixture.second.doc_id.0]);
    fixture.archive(volume.0, &[]);

    let status = fixture.export(ExportScope::Story, true, false);
    assert_eq!(
        fixture.names(),
        [
            "001-Gặp lại.md",
            "LT-Chưa đặt tên (2).md",
            "LT-Chưa đặt tên.md"
        ]
    );
    assert_eq!(status.receipt, Some(json!({ "archived_count": 2 })));
    let file = fixture.body("LT-Chưa đặt tên.md");
    assert!(file.starts_with("# Chưa đặt tên\n"), "{file}");
    assert_eq!(copied(&fixture, &fixture.second, revision), file);
}

// Ca 9: thư mục đích mất trước hay giữa lượt xuất đều nêu đúng lý do, không phải «tệp hỏng».
#[test]
fn g29_09_lost_destination_keeps_its_reason() {
    let lost = |error: AppError| {
        assert_eq!(error.code, "io.unreadable");
        let detail: Value = serde_json::from_str(error.detail.as_deref().unwrap()).unwrap();
        assert_eq!(detail["reason"], "target_lost");
    };
    let fixture = StoryFixture::new();
    let job = fixture
        .vault
        .enqueue_markdown_export(fixture.request())
        .unwrap();
    fs::remove_dir(&fixture.output).unwrap();
    lost(
        fixture
            .vault
            .run_markdown_export(job, &AtomicBool::new(false))
            .err()
            .unwrap(),
    );
    lost(
        fixture
            .vault
            .enqueue_markdown_export(fixture.request())
            .err()
            .unwrap(),
    );

    let mut request = fixture.request();
    request.directory = PathBuf::from("bad\0path");
    let rejected = fixture
        .vault
        .enqueue_markdown_export(request)
        .err()
        .unwrap();
    assert_eq!(rejected.code, "input.invalid");
    assert_eq!(rejected.fields.unwrap()[0].reason_key, "path_rejected");
}

// Nghiệm thu P-U06 ca 6: số, đầu tên tệp và dòng đầu theo ngôn ngữ của từng bài, kể cả khi Truyện tiếng Việt.
#[test]
fn u06_06_added_words_follow_the_language_of_the_chapter() {
    let fixture = StoryFixture::new();
    let first = &fixture.first;
    let speak = |doc: crate::common::id::DocId| {
        fixture.sql(
            "UPDATE docs SET language_tag = ?2 WHERE doc_id = ?1",
            ChapterId(doc.0),
            "en-US",
        );
    };
    for chapter in [first, &fixture.second, &fixture.third] {
        fixture.rename(chapter.chapter_id, "");
    }
    speak(fixture.second.doc_id);
    fixture.export(ExportScope::Story, false, false);
    assert_eq!(
        fixture.names(),
        ["001-Chương 1.md", "002-Chapter 2.md", "003-Chương 3.md"]
    );
    let file = fixture.body("002-Chapter 2.md");
    assert!(file.starts_with("# Chapter 2\n"), "{file}");
    let revision = main_revision(&fixture, &fixture.second);
    assert_eq!(copied(&fixture, &fixture.second, revision), file);

    // Ngoại truyện, Chương không số, Chương ở Lưu trữ và tên toàn ký tự Windows cấm.
    for chapter in [first, &fixture.third] {
        speak(chapter.doc_id);
    }
    fixture.set_kind(first.chapter_id, "Side story", "own_seq");
    fixture.set_kind(fixture.second.chapter_id, "Appendix", "none");
    fixture.rename(first.chapter_id, "???");
    fixture.archive(fixture.third.chapter_id.0, &[fixture.third.doc_id.0]);
    fixture.export(ExportScope::Story, true, false);
    let names = fixture.names();
    for name in ["SS-001-Chapter.md", "UN-Untitled.md", "AR-Untitled.md"] {
        assert!(names.iter().any(|known| known == name), "{name}: {names:?}");
    }
}

// Nghiệm thu P-U06 ca 6: tên gợi ý của gói theo ngôn ngữ của Truyện.
#[test]
fn u06_06_package_name_follows_the_language_of_the_story() {
    let fixture = StoryFixture::new();
    fixture
        .vault
        .write(DbFile::Workspace, |tx| {
            tx.execute("UPDATE stories SET title = ''", [])?;
            Ok(())
        })
        .unwrap();
    let name = || {
        fixture
            .vault
            .package_file_name(fixture.story_id, 0)
            .unwrap()
    };
    assert_eq!(name(), "Chưa đặt tên · 1970-01-01.lilikan");
    fixture
        .vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO scope_settings (target_id, target_kind, setting_key, value, updated_utc_ms)
                 VALUES (?1, 'story', 'lang.default', '\"en\"', 1)",
                [fixture.story_id.to_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    assert_eq!(name(), "Untitled · 1970-01-01.lilikan");
}
