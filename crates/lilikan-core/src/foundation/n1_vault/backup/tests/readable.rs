//! Bảng ca P-A94: bộ Markdown và tệp «Đọc trước» ở nơi lưu.

use std::{collections::BTreeMap, num::NonZeroUsize, sync::atomic::Ordering};

use super::{
    catch_up::{rename, save},
    *,
};
use crate::{
    common::{
        file_ops::{Fault, with_faults},
        id::{ChapterId, DocId, StoryId, VolumeId},
    },
    foundation::{
        n1_vault::archive::{ArchiveOperation, archive},
        n2_library::{
            LibChapterCreateReq, LibChapterMoveReq, LibDraftMoveReq, LibStoryCreateReq,
            LibStoryGetReq, LibVolumeCreateReq, attach_translation, lib_chapter_create,
            lib_chapter_move, lib_draft_move, lib_story_create, lib_story_get, lib_volume_create,
        },
        n4_versions::{VerCreateReq, VerSetMainReq, ver_create, ver_set_main},
    },
};

mod guide;
mod names;
mod ownership;

const LEDGER: &str = ".lilikan.json";
const SHELF: &str = "Đọc bằng Markdown - Bộ tệp";
const GUIDE: &str = "Đọc trước - Bộ tệp.txt";

/// Một Truyện trong kho thử, kèm các thao tác tác giả làm giữa hai lượt sao lưu.
struct Book {
    f: Fixture,
    editor: Editor,
    story: StoryId,
    context: ContextId,
}

#[derive(Clone, Copy)]
struct Chapter {
    id: ChapterId,
    doc: DocId,
}

impl Book {
    fn new(title: &str) -> Self {
        Self::in_vault(Fixture::new(), title)
    }

    fn in_vault(f: Fixture, title: &str) -> Self {
        let story = lib_story_create(&f.vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
            .unwrap()
            .story_id;
        let context = lib_story_get(&f.vault, LibStoryGetReq { story_id: story })
            .unwrap()
            .context_id;
        rename(&f, PackageScope::Story(story.0), title);
        let editor = Editor::new(f.vault.clone());
        Self {
            f,
            editor,
            story,
            context,
        }
    }

    fn scope(&self) -> PackageScope {
        PackageScope::Story(self.story.0)
    }

    fn chapter(&self, title: &str, volume: Option<VolumeId>, text: &str) -> Chapter {
        let created = lib_chapter_create(
            &self.f.vault,
            LibChapterCreateReq {
                op_id: OpId::new(),
                story_id: self.story,
                context_id: None,
                volume_id: volume,
            },
            2,
        )
        .unwrap();
        let chapter = Chapter {
            id: created.chapter_id,
            doc: created.doc_id,
        };
        self.retitle(chapter, title);
        self.write(chapter.doc, text);
        chapter
    }

    fn retitle(&self, chapter: Chapter, title: &str) {
        self.sql(
            "UPDATE chapters SET title = ?2 WHERE chapter_id = ?1",
            chapter.id.0,
            title,
        );
    }

    fn write(&self, doc: DocId, text: &str) {
        let target = DocTarget {
            context_id: self.context,
            doc_id: doc,
        };
        // Mỗi lượt một bộ soạn thảo, như mở lại Chương: một khung chỉ giữ quyền sửa một Doc.
        let editor = Editor::new(self.f.vault.clone());
        let edit_token = editor.acquire_edit_rights(target, "primary").unwrap();
        editor
            .ed_doc_save(EdDocSaveReq {
                op_id: OpId::new(),
                target,
                pane_id: "primary".into(),
                edit_token,
                expected_rev: self.working_revision(doc),
                save_kind: SaveKind::SessionEnd,
                content: serde_json::json!({
                    "type": "doc",
                    "content": [{
                        "type": "paragraph", "attrs": {"id": "paragraph-1"},
                        "content": [{"type": "text", "text": text}]
                    }]
                }),
            })
            .unwrap();
    }

    fn working_revision(&self, doc: DocId) -> Uuid {
        self.head(doc, "working_revision_id")
    }

    fn head(&self, doc: DocId, column: &str) -> Uuid {
        self.f
            .vault
            .read(DbFile::Workspace, |conn| {
                Ok(conn.query_row(
                    &format!(
                        "SELECT {column} FROM doc_heads WHERE context_id = ?1 AND doc_id = ?2"
                    ),
                    params![self.context.to_bytes(), doc.to_bytes()],
                    |row| row.get(0).map(Uuid::from_bytes),
                )?)
            })
            .unwrap()
    }

    fn volume(&self, title: &str) -> VolumeId {
        let volume = lib_volume_create(
            &self.f.vault,
            LibVolumeCreateReq {
                op_id: OpId::new(),
                story_id: self.story,
            },
            2,
        )
        .unwrap()
        .volume_id;
        self.sql(
            "UPDATE volumes SET title = ?2 WHERE volume_id = ?1",
            volume.0,
            title,
        );
        volume
    }

    fn place(&self, chapter: Chapter, volume: Option<VolumeId>, before: Option<Chapter>) {
        lib_chapter_move(
            &self.f.vault,
            LibChapterMoveReq {
                op_id: OpId::new(),
                story_id: self.story,
                context_id: None,
                chapter_id: chapter.id,
                volume_id: volume,
                before_chapter_id: before.map(|chapter| chapter.id),
            },
            3,
        )
        .unwrap();
    }

    fn archive(&self, root: Uuid, members: &[Uuid]) {
        let operation = ArchiveOperation {
            op_id: OpId::new(),
            root_object_id: root,
            reason: None,
            now: 4,
        };
        self.f
            .vault
            .write(DbFile::Workspace, |tx| archive(tx, &operation, members))
            .unwrap();
    }

    /// Bản thảo độc lập ở Thư viện, rồi đưa vào Truyện.
    fn draft_in_story(&self, title: &str, text: &str) -> DocId {
        let draft = standalone(&self.f, title, text);
        self.adopt(draft);
        draft.doc_id
    }

    fn adopt(&self, draft: DocTarget) {
        lib_draft_move(
            &self.editor,
            LibDraftMoveReq {
                op_id: OpId::new(),
                doc_id: draft.doc_id,
                from_context_id: draft.context_id,
                story_id: self.story,
                volume_id: None,
            },
            20,
            &[],
        )
        .unwrap();
    }

    fn translate(&self, chapter: Chapter, language: &str, text: Option<&str>) -> DocId {
        let doc = standalone(&self.f, "", text.unwrap_or_default()).doc_id;
        self.sql(
            "UPDATE docs SET language_tag = ?2 WHERE doc_id = ?1",
            doc.0,
            language,
        );
        self.adopt(DocTarget {
            context_id: library_context(&self.f),
            doc_id: doc,
        });
        self.f
            .vault
            .write(DbFile::Workspace, |tx| {
                attach_translation(tx, OpId::new(), self.context, chapter.id, doc, 21)
            })
            .unwrap();
        doc
    }

    fn sql(&self, statement: &str, id: Uuid, value: &str) {
        sql(&self.f, statement, id, value);
    }

    fn back_up(&self) -> BackupGeneration {
        publish(&self.f, &manual(&self.f.destination, self.scope()))
    }

    fn tree(&self) -> BTreeMap<String, String> {
        tree(&shelf(&self.f))
    }

    fn names(&self) -> Vec<String> {
        self.tree().into_keys().collect()
    }
}

fn sql(f: &Fixture, statement: &str, id: Uuid, value: &str) {
    f.vault
        .write(DbFile::Workspace, |tx| {
            assert_eq!(tx.execute(statement, params![id.as_bytes(), value])?, 1);
            Ok(())
        })
        .unwrap();
}

fn library_context(f: &Fixture) -> ContextId {
    f.vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT context_id FROM contexts WHERE context_kind = 'library'",
                [],
                |row| row.get(0).map(ContextId::from_bytes),
            )?)
        })
        .unwrap()
}

/// Bản thảo độc lập có chữ; `text` trống thì để trắng.
fn standalone(f: &Fixture, title: &str, text: &str) -> DocTarget {
    let (editor, target) = independent_doc(&f.vault);
    sql(
        f,
        "UPDATE docs SET title = ?2 WHERE doc_id = ?1",
        target.doc_id.0,
        title,
    );
    if !text.is_empty() {
        save(&editor, target, text);
    }
    target
}

/// Đổi tên kho như tác giả thấy, giữ nguyên nơi lưu: tên bộ đọc được theo thư mục kho.
fn name_vault(f: &Fixture, name: &str) {
    let folder = f._directory.0.join(name);
    f.vault
        .write(DbFile::Workspace, |tx| {
            let updated = tx.execute(
                "UPDATE vault_info SET vault_folder = ?1 WHERE singleton = 1",
                [folder.to_str().unwrap()],
            )?;
            assert_eq!(updated, 1);
            Ok(())
        })
        .unwrap();
}

/// Tên các mục của Lilikan hay tác giả trong `backup`, trừ thư mục gói.
fn listed(backup: &Path) -> Vec<String> {
    let mut names: Vec<_> = fs::read_dir(backup)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| Uuid::parse_str(name).is_err())
        .collect();
    names.sort();
    names
}

fn backups(f: &Fixture) -> PathBuf {
    f.destination.join("backup")
}

fn shelf(f: &Fixture) -> PathBuf {
    backups(f).join(SHELF)
}

fn guide(f: &Fixture) -> String {
    fs::read_to_string(backups(f).join(GUIDE)).unwrap()
}

/// Mọi tệp trừ tệp kê, theo đường dẫn tương đối.
fn tree(directory: &Path) -> BTreeMap<String, String> {
    fn visit(directory: &Path, prefix: &str, files: &mut BTreeMap<String, String>) {
        for entry in fs::read_dir(directory).unwrap() {
            let entry = entry.unwrap();
            let name = format!("{prefix}{}", entry.file_name().to_str().unwrap());
            if entry.path().is_dir() {
                visit(&entry.path(), &format!("{name}/"), files);
            } else if name != LEDGER {
                files.insert(name, fs::read_to_string(entry.path()).unwrap());
            }
        }
    }
    let mut files = BTreeMap::new();
    visit(directory, "", &mut files);
    files
}

fn automatic(f: &Fixture, scope: PackageScope) -> BackupRequest<'_> {
    BackupRequest {
        policy: BackupPolicy::SessionEnd,
        ..manual(&f.destination, scope)
    }
}

fn first(point: &'static str, fault: Fault) -> [(&'static str, NonZeroUsize, Fault); 1] {
    [(point, NonZeroUsize::MIN, fault)]
}

// Ca 1, 4: cây theo Truyện, Quyển; số và tên theo trang Truyện; Chương ngoài Quyển và bản thảo có chỗ riêng.
#[test]
fn a94_01_the_folder_mirrors_the_story() {
    let book = Book::new("Mùa gió chướng");
    let one = book.volume("");
    book.chapter("Gặp lại", Some(one), "Chữ một.");
    let two = book.volume("Gió: chướng?");
    book.chapter("Cầu Bến Gió", Some(two), "Chữ hai.");
    book.chapter("", None, "Chữ ba.");
    book.draft_in_story("Ý rời", "Chữ nháp.");
    book.back_up();

    let expected = [
        ("Mùa gió chướng/003-Chương 3.md", "# Chương 3\n\nChữ ba.\n"),
        (
            "Mùa gió chướng/01-Quyển 1/001-Gặp lại.md",
            "# Gặp lại\n\nChữ một.\n",
        ),
        (
            "Mùa gió chướng/02-Gió chướng/002-Cầu Bến Gió.md",
            "# Cầu Bến Gió\n\nChữ hai.\n",
        ),
        ("Mùa gió chướng/Bản thảo/Ý rời.md", "# Ý rời\n\nChữ nháp.\n"),
    ];
    let expected = expected.map(|(path, body)| (path.to_owned(), body.to_owned()));
    assert_eq!(book.tree(), BTreeMap::from(expected));
}

// Ca 2: chỉ tệp của Chương đã sửa bị ghi lại.
#[test]
fn a94_02_editing_one_chapter_rewrites_one_file() {
    let book = Book::new("Truyện");
    book.chapter("Một", None, "Cũ.");
    let second = book.chapter("Hai", None, "Cũ.");
    book.back_up();
    let before = book.tree();

    book.write(second.doc, "Mới.");
    let untouched = shelf(&book.f).join("Truyện/001-Một.md");
    let written = || fs::metadata(&untouched).unwrap().modified().unwrap();
    let time = written();
    book.back_up();
    assert_eq!(written(), time);
    let after = book.tree();
    assert_eq!(after["Truyện/001-Một.md"], before["Truyện/001-Một.md"]);
    assert_eq!(after["Truyện/002-Hai.md"], "# Hai\n\nMới.\n");
}

// Ca 3: đổi tên, dời, lưu trữ Chương và đổi tên Truyện không để lại tệp cũ.
#[test]
fn a94_03_renames_and_moves_leave_nothing_behind() {
    let book = Book::new("Tên cũ");
    let volume = book.volume("Một");
    let first = book.chapter("A", Some(volume), "a");
    let second = book.chapter("B", Some(volume), "b");
    let third = book.chapter("C", None, "c");
    book.back_up();

    book.retitle(first, "A mới");
    book.place(second, None, None);
    book.archive(third.id.0, &[third.doc.0]);
    rename(&book.f, book.scope(), "Tên mới");
    book.back_up();
    assert_eq!(
        book.names(),
        [
            "Tên mới/002-B.md",
            "Tên mới/01-Một/001-A mới.md",
            "Tên mới/LT-C.md",
        ]
    );
    assert!(!shelf(&book.f).join("Tên cũ").exists());
}

// Ca 6 và Bất biến 1: ngắt ở từng lần đổi tên đều không để lại tệp dở, và lượt sau chỉ còn một bộ.
#[test]
fn a94_06_an_interrupted_rewrite_is_finished_by_the_next_backup() {
    for visit in 1.. {
        let book = Book::new("Truyện");
        let one = book.chapter("Một", None, "cũ 1");
        let two = book.chapter("Hai", None, "cũ 2");
        book.back_up();
        book.write(one.doc, "mới 1");
        book.write(two.doc, "mới 2");
        book.place(two, None, Some(one));
        let fault = (
            "readable.rename",
            NonZeroUsize::new(visit).unwrap(),
            Fault::DiskFull { bytes_written: 0 },
        );
        if with_faults(&[fault], || book.back_up()).is_err() {
            // Lượt không có lần đổi tên thứ `visit`: đã thử đủ mọi điểm.
            assert!(visit > 6, "{visit}");
            return;
        }
        for name in book.names() {
            assert!(name.ends_with(".md"), "{visit}: {name}");
        }

        // Nội dung không đổi nên lượt này không công bố thế hệ mới (ca 6b).
        let generation = publish(&book.f, &automatic(&book.f, book.scope()));
        assert!(generation.directory.is_dir());
        let expected = [
            ("Truyện/001-Hai.md", "# Hai\n\nmới 2\n"),
            ("Truyện/002-Một.md", "# Một\n\nmới 1\n"),
        ]
        .map(|(path, body)| (path.to_owned(), body.to_owned()));
        assert_eq!(book.tree(), BTreeMap::from(expected), "visit {visit}");
    }
}

// Ca 6, đóng app: từ một lần đổi tên trở đi không ghi được gì nữa, kể cả tệp kê ghi lại kết quả. Lượt sau
// vẫn nhận ra tệp đã ghi là của mình.
#[test]
fn a94_06_nothing_written_after_the_app_closes() {
    let edited = || {
        let book = Book::new("Truyện");
        let one = book.chapter("Một", None, "cũ 1");
        let two = book.chapter("Hai", None, "cũ 2");
        book.back_up();
        book.write(one.doc, "giữa 1");
        book.write(two.doc, "giữa 2");
        (book, one, two)
    };
    let (book, ..) = edited();
    let (_, visits) = with_faults(&[], || book.back_up()).unwrap();
    let renames = visits["readable.rename"];
    assert!(renames >= 4, "{renames}");
    for closed_at in 1..=renames {
        let (book, one, two) = edited();
        let faults: Vec<_> = (closed_at..closed_at + 50)
            .map(|visit| {
                (
                    "readable.rename",
                    NonZeroUsize::new(visit).unwrap(),
                    Fault::DiskFull { bytes_written: 0 },
                )
            })
            .collect();
        // Lịch dài hơn số lần ghi thật nên luôn còn lượt chưa chạm.
        assert!(with_faults(&faults, || book.back_up()).is_err());

        book.write(one.doc, "mới 1");
        book.write(two.doc, "mới 2");
        book.back_up();
        let expected = [
            ("Truyện/001-Một.md", "# Một\n\nmới 1\n"),
            ("Truyện/002-Hai.md", "# Hai\n\nmới 2\n"),
        ]
        .map(|(path, body)| (path.to_owned(), body.to_owned()));
        assert_eq!(
            book.tree(),
            BTreeMap::from(expected),
            "closed at {closed_at}"
        );
    }
}

// Ca 6c: Truyện đã có gói từ trước, không đổi gì, vẫn được dựng bộ Markdown.
#[test]
fn a94_06c_an_unchanged_story_with_an_older_backup_gets_its_folder() {
    let book = Book::new("Truyện");
    book.chapter("Một", None, "a");
    let old = book.back_up();
    fs::remove_dir_all(shelf(&book.f)).unwrap();
    fs::remove_file(backups(&book.f).join(GUIDE)).unwrap();

    let reused = publish(&book.f, &automatic(&book.f, book.scope()));
    assert_eq!(reused.id, old.id);
    assert_eq!(book.names(), ["Truyện/001-Một.md"]);
    assert!(guide(&book.f).contains("Truyện · bản lúc"));
}

// Bất biến 3: hủy lúc đang dựng bộ đọc được thì cả lượt là hủy, gói đã công bố vẫn dùng được ở lượt sau.
#[test]
fn a94_cancelling_while_the_folder_is_rewritten_is_still_a_cancellation() {
    let book = Book::new("Truyện");
    book.chapter("Một", None, "a");
    let cancel = AtomicBool::new(false);
    let backup = Backup::new(&book.f.vault, book.f.clock.as_ref());
    let error = backup
        .run_observed(
            Uuid::new_v4(),
            &manual(&book.f.destination, book.scope()),
            &CodecRegistry::default(),
            &cancel,
            &mut |boundary| {
                if matches!(boundary, Boundary::AfterRename) {
                    cancel.store(true, Ordering::Relaxed);
                }
                Ok(())
            },
            |path| fs2::available_space(path),
        )
        .unwrap_err();
    assert_eq!(error.code, "op.cancelled");
    assert!(!shelf(&book.f).exists());
    publish(&book.f, &automatic(&book.f, book.scope()));
    assert_eq!(book.names(), ["Truyện/001-Một.md"]);
}

// Ca 9: hết chỗ hoặc không ghi được thì bỏ phần này, sao lưu vẫn thành công.
#[test]
fn a94_09_a_full_or_read_only_disk_never_fails_the_backup() {
    for fault in [
        Fault::DiskFull { bytes_written: 0 },
        Fault::PermissionDenied,
        Fault::SharingViolation,
    ] {
        for point in ["readable.create", "readable.write", "readable.sync"] {
            let book = Book::new("Truyện");
            book.chapter("Một", None, "a");
            let (generation, visits) =
                with_faults(&first(point, fault.clone()), || book.back_up()).unwrap();
            assert!(visits[point] > 0);
            assert!(
                generation
                    .package_directory()
                    .join("manifest.json")
                    .is_file()
            );
            book.back_up();
            assert_eq!(book.names(), ["Truyện/001-Một.md"], "{point}");
        }
    }
}

// Ca 7, 7b, 8: bản thảo độc lập có thư mục riêng; chỉ lượt Toàn Thư viện dọn mục đã xóa hay đã vào Truyện.
#[test]
fn a94_07_the_library_backup_clears_what_no_longer_exists() {
    let book = Book::new("Truyện");
    book.chapter("Một", None, "a");
    let draft = standalone(&book.f, "Ý đầu", "nháp");
    let untitled = standalone(&book.f, "", "nháp khác");
    let draft_scope = PackageScope::LibraryItem(draft.doc_id.0);
    book.back_up();
    publish(&book.f, &manual(&book.f.destination, draft_scope));
    let untitled_scope = PackageScope::LibraryItem(untitled.doc_id.0);
    publish(&book.f, &manual(&book.f.destination, untitled_scope));
    let second = lib_story_create(&book.f.vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
        .unwrap()
        .story_id;
    let second_scope = PackageScope::Story(second.0);
    rename(&book.f, second_scope, "Bỏ đi");
    lib_chapter_create(
        &book.f.vault,
        LibChapterCreateReq {
            op_id: OpId::new(),
            story_id: second,
            context_id: None,
            volume_id: None,
        },
        2,
    )
    .unwrap();
    publish(&book.f, &manual(&book.f.destination, second_scope));
    assert_eq!(
        book.names(),
        [
            "Bản thảo độc lập/Chưa đặt tên.md",
            "Bản thảo độc lập/Ý đầu.md",
            "Bỏ đi/001-Chương 1.md",
            "Truyện/001-Một.md",
        ]
    );

    book.adopt(draft);
    sql(
        &book.f,
        "UPDATE objects SET lifecycle = ?2 WHERE object_id = ?1",
        second.0,
        "purged_stub",
    );
    book.archive(book.story.0, &[]);
    book.back_up();
    assert!(book.names().contains(&"Bỏ đi/001-Chương 1.md".to_owned()));
    let library = manual(&book.f.destination, PackageScope::Library);
    publish(&book.f, &library);
    // Truyện ở Lưu trữ thì giữ.
    assert_eq!(
        book.names(),
        [
            "Bản thảo độc lập/Chưa đặt tên.md",
            "Truyện/001-Một.md",
            "Truyện/Bản thảo/Ý đầu.md",
        ]
    );
    let text = guide(&book.f);
    assert!(text.contains("Cả Thư viện · bản lúc"));
    assert!(!text.contains("Bỏ đi") && !text.contains("Bản thảo: Ý đầu"));
}

// Bất biến 5: chữ gõ sau mốc chụp không lẫn vào bộ đọc được.
#[test]
fn a94_the_text_is_the_one_in_the_package() {
    let book = Book::new("Truyện");
    let chapter = book.chapter("Một", None, "lúc chụp");
    let backup = Backup::new(&book.f.vault, book.f.clock.as_ref());
    backup
        .run_observed(
            Uuid::new_v4(),
            &manual(&book.f.destination, book.scope()),
            &CodecRegistry::default(),
            &AtomicBool::new(false),
            &mut |boundary| {
                if matches!(boundary, Boundary::AfterRename) {
                    book.write(chapter.doc, "gõ sau");
                    book.retitle(chapter, "Tên sau");
                }
                Ok(())
            },
            |path| fs2::available_space(path),
        )
        .unwrap();
    assert_eq!(book.tree()["Truyện/001-Một.md"], "# Một\n\nlúc chụp\n");
}
