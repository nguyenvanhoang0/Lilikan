//! Tên tệp, thư mục và các bản phụ: ca 4, 7c, 7d, 7f.

use super::*;
use crate::foundation::n1_vault::export::{ExportScope, MarkdownExportRequest};

fn new_version(book: &Book, doc: DocId, text: Option<&str>) -> Uuid {
    let created = ver_create(
        &book.f.vault,
        VerCreateReq {
            op_id: OpId::new(),
            context_id: book.context,
            doc_id: doc,
            expected_rev: book.working_revision(doc),
            source_revision_id: None,
            label: None,
        },
        4,
    )
    .unwrap();
    if let Some(text) = text {
        book.write(doc, text);
    }
    created.version_id
}

fn set_main(book: &Book, doc: DocId, version: Uuid) {
    ver_set_main(
        &book.f.vault,
        VerSetMainReq {
            op_id: OpId::new(),
            context_id: book.context,
            doc_id: doc,
            expected_rev: book.working_revision(doc),
            version_id: Some(version),
        },
        5,
    )
    .unwrap();
}

fn main_version(book: &Book, doc: DocId) -> Uuid {
    book.head(doc, "main_version_id")
}

// Ca 4: số, dấu loại Chương và dấu Lưu trữ đúng như lượt xuất Markdown của chính Truyện đó.
#[test]
fn a94_04_chapter_names_match_the_markdown_export() {
    let book = Book::new("Truyện");
    book.chapter("Mở: đầu?", None, "a");
    let side = book.chapter("", None, "b");
    let loose = book.chapter("Lời bạt", None, "c");
    let stored = book.chapter("", None, "d");
    book.chapter("", None, "e");
    for (chapter, numbering) in [(side, "own_seq"), (loose, "none")] {
        book.f
            .vault
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "INSERT INTO chapter_kinds (story_id, kind_id, name, numbering)
                     VALUES (?1, ?2, 'Ngoại truyện', ?2)",
                    params![book.story.to_bytes(), numbering],
                )?;
                Ok(())
            })
            .unwrap();
        book.sql(
            "UPDATE chapters SET kind_id = ?2 WHERE chapter_id = ?1",
            chapter.id.0,
            numbering,
        );
    }
    book.archive(stored.id.0, &[stored.doc.0]);
    // Số đầu của Truyện cũng phải theo (P-G69).
    book.sql(
        "UPDATE story_received_defaults SET value = ?2
         WHERE story_id = ?1 AND setting_key = 'lib.first_chapter_no'",
        book.story.0,
        "0",
    );
    book.back_up();

    let output = book.f._directory.0.join("export");
    fs::create_dir(&output).unwrap();
    let job = book
        .f
        .vault
        .enqueue_markdown_export(MarkdownExportRequest {
            job_id: Uuid::new_v4(),
            story_id: book.story,
            context_id: None,
            scope: ExportScope::Story,
            include_archived: true,
            directory: output.clone(),
            replace_existing: false,
        })
        .unwrap();
    book.f
        .vault
        .run_markdown_export(job, &AtomicBool::new(false))
        .unwrap();
    let exported = tree(&output);
    assert_eq!(
        exported.keys().collect::<Vec<_>>(),
        [
            "000-Mở đầu.md",
            "001-Chương 1.md",
            "KS-Lời bạt.md",
            "LT-Chưa đặt tên.md",
            "NT-001-Ngoại truyện 1.md",
        ]
    );
    assert_eq!(tree(&shelf(&book.f).join("Truyện")), exported);
}

// Ca 4: Truyện trùng tên, chưa đặt tên, tên rất dài; Quyển ở Lưu trữ không có số.
#[test]
fn a94_04_folders_stay_apart_and_short() {
    let long = "Bến ".repeat(30);
    let book = Book::new("Trùng tên");
    let volume = book.volume(&long);
    let stored = book.volume("");
    book.chapter("Một", Some(volume), "a");
    let inside = book.chapter("Hai", Some(stored), "b");
    book.archive(stored.0, &[inside.id.0, inside.doc.0]);
    let mut others = Vec::new();
    for title in ["TRÙNG TÊN", "", "Bản thảo độc lập", "CON"] {
        let story = lib_story_create(&book.f.vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
            .unwrap()
            .story_id;
        let scope = PackageScope::Story(story.0);
        rename(&book.f, scope, title);
        lib_chapter_create(
            &book.f.vault,
            LibChapterCreateReq {
                op_id: OpId::new(),
                story_id: story,
                context_id: None,
                volume_id: None,
            },
            2,
        )
        .unwrap();
        others.push(scope);
    }
    book.back_up();
    for &scope in &others {
        publish(&book.f, &manual(&book.f.destination, scope));
    }
    let short = "Bến ".repeat(10);
    let expected = [
        "Bản thảo độc lập (2)/001-Chương 1.md".to_owned(),
        "CON_/001-Chương 1.md".to_owned(),
        "TRÙNG TÊN (2)/001-Chương 1.md".to_owned(),
        format!("Trùng tên/01-{}/001-Một.md", short.trim_end()),
        "Trùng tên/LT-Chưa đặt tên/LT-Hai.md".to_owned(),
        "Truyện chưa đặt tên/001-Chương 1.md".to_owned(),
    ];
    let mut names = book.names();
    names.sort();
    let mut expected = expected.to_vec();
    expected.sort();
    assert_eq!(names, expected);

    // Lượt sau không đổi chỗ thư mục nào.
    book.back_up();
    publish(&book.f, &manual(&book.f.destination, others[0]));
    let mut again = book.names();
    again.sort();
    assert_eq!(again, expected);
}

/// Dời nơi lưu xuống sâu tới khi đường dẫn đã phân giải dài đúng `length` đơn vị UTF-16.
fn deepen(f: &mut Fixture, length: usize) {
    let mut deep = f.destination.canonicalize().unwrap();
    loop {
        let path = deep.to_str().unwrap();
        // Dấu hiệu đường dẫn dài của Windows không tính vào trần, như `path_units`.
        let path = path.strip_prefix(r"\\?\").unwrap_or(path);
        let left = length - path.encode_utf16().count();
        if left == 0 {
            break;
        }
        // Mỗi cấp cần dấu ngăn và ít nhất một chữ, nên không để sót đúng một đơn vị.
        let part = if left == 52 { 49 } else { (left - 1).min(50) };
        deep.push("d".repeat(part));
    }
    fs::create_dir_all(&deep).unwrap();
    f.destination = deep;
}

// Hợp đồng «Nơi lưu quá dài»: bỏ riêng tệp không còn chỗ cho tên, «Đọc trước» nói rõ, sao lưu vẫn xong.
#[test]
fn a94_04_a_path_that_is_too_long_skips_only_those_files() {
    let mut f = Fixture::new();
    // Chừa chỗ cho Chương nằm thẳng trong Truyện, không đủ cho Chương trong Quyển tên dài.
    deepen(&mut f, 148);
    let book = Book::in_vault(f, "Truyện");
    let volume = book.volume(&"Quyển dài ".repeat(6));
    book.chapter("Trong", Some(volume), "a");
    book.chapter("Ngoài", None, "b");
    book.back_up();
    assert_eq!(book.names(), ["Truyện/002-Ngoài.md"]);
    assert!(guide(&book.f).contains("1 tệp .md không ghi được vì đường dẫn quá dài"));
}

// Kề bên: sâu tới mức không còn chỗ cho cả thư mục Truyện thì «Đọc trước» vẫn có dòng nói rõ. 204 còn đúng
// một chữ cho thư mục Truyện, 205 thì hết, 211 là chỗ sâu nhất còn đặt được bộ Markdown.
#[test]
fn a94_04_no_room_for_the_story_folder_is_still_reported() {
    for length in [204, 205, 211] {
        let mut f = Fixture::new();
        deepen(&mut f, length);
        let book = Book::in_vault(f, "Truyện");
        book.chapter("Một", None, "a");
        book.chapter("Hai", None, "b");
        for _ in 0..2 {
            book.back_up();
            let names = listed(&backups(&book.f));
            // Tên kho trong hai tên này cũng bị cắt cho vừa.
            let [shelf, guide] = names.as_slice() else {
                panic!("{length}: {names:?}");
            };
            assert!(shelf.starts_with("Đọc bằng Markdown - "));
            assert!(tree(&backups(&book.f).join(shelf)).is_empty());
            let text = fs::read_to_string(backups(&book.f).join(guide)).unwrap();
            assert!(text.contains("Truyện · bản lúc"), "{length}: {text}");
            assert!(
                text.contains("2 tệp .md không ghi được vì đường dẫn quá dài"),
                "{length}: {text}"
            );
        }
    }
}

// Ca 7c, 7d: bản đang viết nằm cạnh bản chính; đổi bản chính thì tệp «đang viết» mất.
#[test]
fn a94_07c_the_version_being_written_sits_next_to_the_main_one() {
    let book = Book::new("Truyện");
    let chapter = book.chapter("Cầu Bến Gió", None, "bản một");
    let first = main_version(&book, chapter.doc);
    set_main(&book, chapter.doc, first);
    let second = new_version(&book, chapter.doc, Some("bản hai"));
    assert_eq!(main_version(&book, chapter.doc), first);
    book.back_up();
    let files = book.tree();
    let working = "Truyện/001-Cầu Bến Gió (đang viết v2).md";
    assert_eq!(files.len(), 2);
    assert_eq!(
        files["Truyện/001-Cầu Bến Gió.md"],
        "# Cầu Bến Gió\n\nbản một\n"
    );
    assert_eq!(files[working], "# Cầu Bến Gió\n\nbản hai\n");
    assert!(guide(&book.f).contains("(đang viết v2)"));

    set_main(&book, chapter.doc, second);
    book.back_up();
    let files = book.tree();
    assert_eq!(files.len(), 1);
    assert_eq!(
        files["Truyện/001-Cầu Bến Gió.md"],
        "# Cầu Bến Gió\n\nbản hai\n"
    );
    assert!(!guide(&book.f).contains("đang viết"));
}

// Ca 7c kề bên: v2 mới tạo còn y như v1 thì không có tệp thứ hai.
#[test]
fn a94_07c_an_identical_version_adds_no_file() {
    let book = Book::new("Truyện");
    let chapter = book.chapter("Một", None, "như nhau");
    let first = main_version(&book, chapter.doc);
    set_main(&book, chapter.doc, first);
    new_version(&book, chapter.doc, None);
    book.back_up();
    assert_eq!(book.names(), ["Truyện/001-Một.md"]);
}

// Ca 7c: «sửa sau cùng» theo thứ tự lượt lưu. Bản chính được sửa sau cùng thì không kèm bản khác.
#[test]
fn a94_07c_the_last_edit_follows_the_write_order() {
    let book = Book::new("Truyện");
    let chapter = book.chapter("Một", None, "một");
    let first = main_version(&book, chapter.doc);
    set_main(&book, chapter.doc, first);
    new_version(&book, chapter.doc, Some("hai"));
    new_version(&book, chapter.doc, Some("ba"));
    book.back_up();
    assert_eq!(
        book.names(),
        ["Truyện/001-Một (đang viết v3).md", "Truyện/001-Một.md"]
    );
    // Giờ máy bị lùi: giờ lưu của v3 nhỏ hơn v2 mà v3 vẫn là bản sửa sau cùng.
    book.f
        .vault
        .write(DbFile::Workspace, |tx| {
            let trigger: String = tx.query_row(
                "SELECT sql FROM sqlite_schema WHERE name = 'doc_revisions_immutable'",
                [],
                |row| row.get(0),
            )?;
            tx.execute_batch("DROP TRIGGER doc_revisions_immutable")?;
            tx.execute(
                "UPDATE doc_revisions SET saved_utc_ms = 1 WHERE version_id =
                   (SELECT version_id FROM doc_versions WHERE version_no = 3 AND doc_id = ?1)",
                [chapter.doc.to_bytes()],
            )?;
            tx.execute_batch(&trigger)?;
            Ok(())
        })
        .unwrap();
    book.back_up();
    assert!(
        book.names()
            .contains(&"Truyện/001-Một (đang viết v3).md".to_owned())
    );
}

// Ca 7f: bản dịch nằm cạnh bản gốc; hai bản cùng tiếng thì đánh số; bản chưa có chữ thì bỏ.
#[test]
fn a94_07f_translations_sit_next_to_the_original() {
    let book = Book::new("Truyện");
    let chapter = book.chapter("Cầu Bến Gió", None, "gốc");
    book.back_up();
    assert!(!guide(&book.f).contains("(EN)"));
    let first = book.translate(chapter, "en", Some("one"));
    book.translate(chapter, "en", Some("two"));
    book.translate(chapter, "ja", None);
    book.sql(
        "UPDATE docs SET title = ?2 WHERE doc_id = ?1",
        first.0,
        "Wind Bridge",
    );
    book.back_up();
    let files = book.tree();
    assert_eq!(
        files.keys().collect::<Vec<_>>(),
        [
            "Truyện/001-Cầu Bến Gió (EN) (2).md",
            "Truyện/001-Cầu Bến Gió (EN).md",
            "Truyện/001-Cầu Bến Gió.md",
        ]
    );
    assert_eq!(
        files["Truyện/001-Cầu Bến Gió (EN).md"],
        "# Wind Bridge\n\none\n"
    );
    assert_eq!(
        files["Truyện/001-Cầu Bến Gió (EN) (2).md"],
        "# Cầu Bến Gió\n\ntwo\n"
    );
    assert!(guide(&book.f).contains("(EN)"));
}
