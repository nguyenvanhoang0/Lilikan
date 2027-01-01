//! Ca 1, 13, 13b, 14: hoàn tác đọc lại từng bảng, và điều kiện được hoàn tác.
use super::fixture::*;

/// Mỗi nửa 3 cảnh, 20 liên kết tên, 5 ý, 4 ghi chú, cùng trích đoạn.
pub fn full_book() -> Book {
    let book = Book::new();
    for half in [0, 6] {
        for scene in 0..3 {
            let start = half + scene * 2;
            book.scene(((start, 0), (start + 1, 32)));
        }
        for n in 0..20 {
            let at = half + n % 6;
            let from = (n / 6) as i64 * 4;
            book.link(((at, from), (at, from + 4)));
        }
        for n in 0..5 {
            book.idea_use(((half + n, 3), (half + n, 9)));
        }
        for n in 0..2 {
            book.doc_note(((half + n, 0), (half + n, 5)));
            book.chapter_note(((half + n, 8), (half + n, 12)));
        }
        book.citation(((half, 0), (half + 1, 10)));
    }
    book
}

// Ca 1: như Mục tiêu, và hoàn tác một lần là như cũ ở mọi bảng.
#[test]
fn splits_a_full_chapter_and_returns_every_row() {
    let book = full_book();
    let (revision, before_text) = book.open(book.target);
    let before = book.dump();
    let preview = book.preview(6, 0);
    assert_eq!(
        preview.counts,
        SplitCounts {
            scenes_moved: 3,
            links_moved: 21,
            ideas_moved: 5,
            notes_moved: 4,
            ..SplitCounts::default()
        }
    );
    assert_eq!(preview.renumbered_count, 1);
    assert_eq!(preview.first_words, preview.second_words);

    let (op, res) = book.split(6, 0);
    let chapters = lib_chapter_list(
        &book.vault,
        LibChapterListReq {
            story_id: book.story,
            context_id: None,
            scope: ChapterListScope::Story,
            volume_id: None,
        },
    )
    .unwrap()
    .chapters;
    let numbers: Vec<_> = chapters
        .iter()
        .map(|c| (c.chapter_id, c.chapter_no))
        .collect();
    assert_eq!(numbers[1], (book.first, Some(2)));
    assert_eq!(numbers[2], (res.second_chapter_id, Some(3)));
    assert_eq!(numbers[3], (book.next, Some(4)));
    assert_eq!(chapters[2].title, "");

    let second = DocTarget {
        doc_id: res.second_doc_id,
        ..book.target
    };
    let texts = [book.open(book.target).1, book.open(second).1];
    assert_eq!(
        texts.each_ref().map(text_of).concat(),
        text_of(&before_text)
    );
    for (sql, expected) in [
        (
            "SELECT count(*) FROM text_anchors a JOIN wiki_text_links USING (anchor_id)",
            20,
        ),
        (
            "SELECT count(*) FROM text_anchors a JOIN wiki_citations USING (anchor_id)",
            1,
        ),
        (
            "SELECT count(*) FROM text_anchors a JOIN idea_uses USING (anchor_id)",
            5,
        ),
        (
            "SELECT count(*) FROM text_anchors a JOIN doc_notes USING (anchor_id)",
            2,
        ),
        (
            "SELECT count(*) FROM text_anchors a JOIN chapter_notes USING (anchor_id)",
            2,
        ),
        (
            "SELECT count(*) FROM text_anchors a JOIN tl_scene_parts ON prose_anchor_id = anchor_id",
            3,
        ),
    ] {
        for doc in [res.first_doc_id, res.second_doc_id] {
            let doc = doc.0.simple();
            assert_eq!(
                book.count(&format!("{sql} WHERE a.doc_id = x'{doc}'")),
                expected,
                "{sql}"
            );
        }
    }
    let chapter = res.second_chapter_id.0.simple();
    assert_eq!(
        book.count(&format!(
            "SELECT count(*) FROM chapter_notes WHERE chapter_id = x'{chapter}'"
        )),
        2
    );
    assert_eq!(
        book.count(&format!(
            "SELECT count(*) FROM idea_uses WHERE target_id = x'{chapter}'"
        )),
        5
    );
    assert_eq!(
        book.count("SELECT count(*) FROM anchor_revisions WHERE attachment_code = 'lost'"),
        0
    );

    let undone = book.undo(op).unwrap();
    assert_eq!(
        (undone.chapter_id, undone.doc_id),
        (book.first, book.target.doc_id)
    );
    assert_eq!(book.open(book.target), (undone.revision_id, before_text));
    assert_ne!(undone.revision_id, revision);
    book.assert_same(&before);
}

// Ca 11 của mô-đun thật: bỏ giữa chừng không để lại gì. Điểm ngắt từng chỗ ở bộ thử trong `src`.
struct Refuses;

impl TextMoveHook for Refuses {
    fn part(&self) -> &'static str {
        "m09_pub"
    }
    fn survey(
        &self,
        _: &Connection,
        _: &lilikan_core::contracts::text_move::SplitPreview<'_>,
        _: &mut SplitCounts,
    ) -> Result<(), AppError> {
        Ok(())
    }
    fn apply(
        &self,
        _: &Transaction<'_>,
        _: &lilikan_core::contracts::text_move::TextMove<'_>,
    ) -> Result<Value, AppError> {
        Err(AppError::new("db.busy"))
    }
    fn undo(&self, _: &Transaction<'_>, _: &Value) -> Result<(), AppError> {
        Err(AppError::new("db.busy"))
    }
}

#[test]
fn one_refusing_module_rolls_everything_back() {
    let book = full_book();
    let before = (book.dump(), book.open(book.target));
    let hooks: Vec<&dyn TextMoveHook> = HOOKS.iter().copied().chain([&Refuses as _]).collect();
    let req = LibChapterSplitReq {
        op_id: OpId::new(),
        point: book.point(6, 7),
    };
    let error = lib_chapter_split(&book.editor, &req, 50, &hooks, &narrative()).unwrap_err();
    assert_eq!(error.code, "db.busy");
    assert_eq!((book.dump(), book.open(book.target)), before);
}

// Ca 13, 13b: gõ thêm, gắn thêm hay dời thì không hoàn tác được; đổi tên thì vẫn được.
#[test]
fn refuses_to_undo_after_any_later_work() {
    type Later = fn(&Book, &LibChapterSplitRes);
    let later: [(&str, Later); 7] = [
        ("typing in the first chapter", |book, _| {
            let mut content = book.open(book.target).1;
            content["content"][0]["content"][0]["text"] = json!("Mưa");
            book.write(content);
        }),
        ("typing in the second chapter", |book, res| {
            let target = DocTarget {
                doc_id: res.second_doc_id,
                ..book.target
            };
            let mut content = book.open(target).1;
            content["content"][0]["content"][0]["text"] = json!("Mưa");
            book.save(target, content);
        }),
        ("a new link", |book, _| {
            book.link(((0, 20), (0, 24)));
        }),
        ("a new idea on the second chapter", |book, res| {
            let id = Uuid::new_v4();
            book.sql(
                "INSERT INTO idea_uses (use_id, idea_id, context_id, target_id, target_kind,
                     use_code, operation_id, created_utc_ms)
                 VALUES (?1, ?2, ?3, ?4, 'chapter', 'planned', ?1, 1)",
                params![
                    id.as_bytes(),
                    book.idea.as_bytes(),
                    book.context.to_bytes(),
                    res.second_chapter_id.to_bytes()
                ],
            );
        }),
        ("removing a note", |book, _| {
            book.tx(|tx| {
                tx.execute("DELETE FROM doc_notes", [])?;
                Ok(())
            });
        }),
        ("moving the second chapter", |book, res| {
            lib_chapter_move(
                &book.vault,
                LibChapterMoveReq {
                    op_id: OpId::new(),
                    story_id: book.story,
                    context_id: None,
                    chapter_id: res.second_chapter_id,
                    volume_id: None,
                    before_chapter_id: None,
                },
                55,
            )
            .unwrap();
        }),
        ("archiving the second chapter", |book, res| {
            archive_chapter(
                &book.vault,
                LifecycleReq {
                    op_id: OpId::new(),
                    story_id: book.story,
                    context_id: None,
                    id: res.second_chapter_id,
                },
                55,
                &[],
            )
            .unwrap();
        }),
    ];
    for (name, change) in later {
        let book = full_book();
        let (op, res) = book.split(6, 7);
        change(&book, &res);
        let before = book.dump();
        assert_eq!(book.undo(op).unwrap_err().code, "conflict.state", "{name}");
        book.assert_same(&before);
    }
}

#[test]
fn renaming_either_chapter_still_allows_undo() {
    let book = full_book();
    let before = book.dump();
    let (op, res) = book.split(6, 7);
    for (chapter_id, title) in [(res.second_chapter_id, "Bến vắng"), (book.first, "Lá thư")] {
        lib_chapter_update(
            &book.vault,
            LibChapterUpdateReq {
                op_id: OpId::new(),
                story_id: book.story,
                chapter_id,
                title: Some(title.into()),
            },
            55,
        )
        .unwrap();
    }
    book.undo(op).unwrap();
    let mut after = book.dump();
    assert!(format!("{:?}", after.remove("chapters")).contains("Lá thư"));
    assert!(!format!("{after:?}").contains("Bến vắng"));
    let mut before = before;
    before.remove("chapters");
    assert_eq!(after, before);
    assert_eq!(
        book.count("SELECT count(*) FROM objects WHERE lifecycle = 'archived'"),
        0
    );
    assert_eq!(book.undo(op).unwrap_err().code, "conflict.state");
}
