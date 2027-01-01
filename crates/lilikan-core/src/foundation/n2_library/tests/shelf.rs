//! Số Quyển, số Chương và lần sửa cuối của Truyện trên Kệ (P-E73 phần 2, từ P-A91).
use std::cell::Cell;

use rusqlite::trace::{TraceEvent, TraceEventCodes};

use super::{empty_items::archive_item, updates::inherited_branch, *};
use crate::{
    common::{
        UtcMs,
        id::{ContextId, DocId},
    },
    foundation::n3_editor::{
        DocKind, DocTarget, EdDocCreateReq, EdDocOpenReq, EdDocSaveReq, Editor, SaveKind,
    },
};

fn shelf(vault: &Vault, req: Value) -> LibShelfListRes {
    lib_shelf_list(vault, serde_json::from_value(req).unwrap()).unwrap()
}

fn card(vault: &Vault, story_id: StoryId) -> ShelfStory {
    let stories = shelf(vault, json!({"limit": 1000})).stories;
    stories
        .into_iter()
        .find(|card| card.story.story_id == story_id)
        .unwrap()
}

fn main_context(vault: &Vault, story_id: StoryId) -> ContextId {
    lib_story_get(vault, LibStoryGetReq { story_id })
        .unwrap()
        .context_id
}

fn doc_of(vault: &Vault, story_id: StoryId, chapter_id: ChapterId) -> DocId {
    chapters(vault, story_id, None)
        .into_iter()
        .find(|chapter| chapter.chapter_id == chapter_id)
        .and_then(|chapter| chapter.doc_id)
        .unwrap()
}

fn draft(vault: &Vault, context_id: ContextId, volume_id: Option<VolumeId>) -> DocId {
    Editor::new(vault.clone())
        .ed_doc_create(EdDocCreateReq {
            op_id: OpId::new(),
            context_id,
            volume_id,
            title: "Bản thảo".into(),
            doc_kind: DocKind::Prose,
            language_tag: "vi".into(),
        })
        .unwrap()
        .doc_id
}

fn execute(vault: &Vault, sql: &str, values: impl rusqlite::Params) {
    let changed = vault
        .write(DbFile::Workspace, |tx| Ok(tx.execute(sql, values)?))
        .unwrap();
    assert!(changed > 0, "{sql}");
}

fn rename_chapter(vault: &Vault, chapter_id: ChapterId, title: &str) {
    execute(
        vault,
        "UPDATE chapters SET title = ?2 WHERE chapter_id = ?1",
        params![chapter_id.to_bytes(), title],
    );
}

// Mốc sửa cố định, để so hai Doc cùng mốc mà không phụ thuộc đồng hồ máy.
fn edited_at(vault: &Vault, doc_id: DocId, at: UtcMs) {
    execute(
        vault,
        "UPDATE doc_heads SET last_content_write_utc_ms = ?2 WHERE doc_id = ?1",
        params![doc_id.to_bytes(), at],
    );
}

fn open(editor: &Editor, target: DocTarget) -> Uuid {
    editor
        .ed_doc_open(EdDocOpenReq {
            continue_writing: false,
            target,
            pane_id: "shelf".into(),
            is_main_pane: true,
            workspace_key: None,
        })
        .unwrap()
        .revision_id
}

fn save(vault: &Vault, target: DocTarget, text: &str) {
    let editor = Editor::new(vault.clone());
    let edit_token = editor.acquire_edit_rights(target, "shelf").unwrap();
    let expected_rev = open(&editor, target);
    editor
        .ed_doc_save(EdDocSaveReq {
            op_id: OpId::new(),
            target,
            pane_id: "shelf".into(),
            edit_token,
            expected_rev,
            save_kind: SaveKind::Manual,
            content: json!({"type":"doc","content":[{"type":"paragraph","attrs":{"id":"p"},
                "content":[{"type":"text","text":text}]}]}),
        })
        .unwrap();
}

fn last_write(vault: &Vault, doc_id: DocId) -> UtcMs {
    vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT last_content_write_utc_ms FROM doc_heads WHERE doc_id = ?1",
                [doc_id.to_bytes()],
                |row| row.get(0),
            )?)
        })
        .unwrap()
}

// «Mùa gió chướng»: 2 Quyển, 16 Chương, Chương 12 tên «Cầu Bến Gió».
fn sixteen_chapters(vault: &Vault) -> (StoryId, Vec<ChapterId>, [VolumeId; 2]) {
    let story_id = story(vault);
    let mut ids = Vec::new();
    // Quyển trống được mở lại thay vì tạo thêm, nên thêm Chương vào Quyển trước rồi mới tạo Quyển sau.
    let volumes = [(); 2].map(|()| {
        let volume_id = volume(vault, story_id);
        ids.extend((0..8).map(|_| chapter(vault, story_id, Some(volume_id))));
        volume_id
    });
    rename_chapter(vault, ids[11], "Cầu Bến Gió");
    (story_id, ids, volumes)
}

fn edited(number: i64, title: &str) -> Option<ShelfChapter> {
    Some(ShelfChapter {
        chapter_no: Some(number),
        title: title.into(),
    })
}

// Nghiệm thu P-E73 phần 2, ca 1: đủ ba điều trong một lượt đọc, và Truyện vừa viết đứng đầu.
#[test]
fn shelf_card_counts_and_names_the_chapter_just_saved() {
    let test = TestVault::new();
    let vault = test.vault();
    let (story_id, ids, _) = sixteen_chapters(vault);
    let other = story(vault);
    execute(
        vault,
        "UPDATE stories SET updated_utc_ms = 1000 WHERE story_id = ?1",
        [other.to_bytes()],
    );
    let doc_id = doc_of(vault, story_id, ids[11]);
    let context_id = main_context(vault, story_id);
    save(vault, DocTarget { context_id, doc_id }, "Gió chướng về");

    let page = shelf(vault, json!({"sort": "edited_utc_ms"}));
    let first = &page.stories[0];
    assert_eq!(first.story.story_id, story_id);
    assert_eq!((first.volume_count, first.chapter_count), (2, 16));
    assert_eq!(first.last_edited.utc_ms, last_write(vault, doc_id));
    assert_eq!(first.last_edited.chapter, edited(12, "Cầu Bến Gió"));
    assert_eq!(page.stories[1].story.story_id, other);
}

// Nghiệm thu P-E73 phần 2, ca 2: mục ở Lưu trữ không đếm và không là lần sửa cuối.
#[test]
fn shelf_card_skips_archived_chapters_and_volumes() {
    let test = TestVault::new();
    let vault = test.vault();
    let (story_id, ids, volumes) = sixteen_chapters(vault);
    let docs: Vec<_> = ids.iter().map(|&id| doc_of(vault, story_id, id)).collect();
    edited_at(vault, docs[0], 500);
    edited_at(vault, docs[1], 900);
    edited_at(vault, docs[12], 800);
    vault
        .write(DbFile::Workspace, |tx| archive_item(tx, ids[1].0))
        .unwrap();
    let one_gone = card(vault, story_id);
    assert_eq!((one_gone.volume_count, one_gone.chapter_count), (2, 15));
    assert_eq!(one_gone.last_edited.utc_ms, 800);

    execute(
        vault,
        "UPDATE volumes SET detached = 1 WHERE volume_id = ?1",
        [volumes[1].to_bytes()],
    );
    let volume_gone = card(vault, story_id);
    assert_eq!(
        (volume_gone.volume_count, volume_gone.chapter_count),
        (1, 7)
    );
    assert_eq!(volume_gone.last_edited.utc_ms, 500);
    assert_eq!(volume_gone.last_edited.chapter, edited(1, ""));
}

// Nghiệm thu P-E73 phần 2, ca 3: bản thảo sửa sau cùng thì phần Chương để trống; cùng mốc thì Chương đi trước.
#[test]
fn shelf_card_leaves_the_chapter_empty_for_a_draft() {
    let test = TestVault::new();
    let vault = test.vault();
    let (story_id, ids, volumes) = sixteen_chapters(vault);
    let context_id = main_context(vault, story_id);
    let chapter_doc = doc_of(vault, story_id, ids[11]);
    edited_at(vault, chapter_doc, 700);
    for volume_id in [None, Some(volumes[0])] {
        let doc_id = draft(vault, context_id, volume_id);
        edited_at(vault, doc_id, 701);
        let newer = card(vault, story_id).last_edited;
        assert_eq!((newer.utc_ms, newer.chapter), (701, None));
        edited_at(vault, doc_id, 700);
        let tied = card(vault, story_id).last_edited;
        assert_eq!(tied.chapter, edited(12, "Cầu Bến Gió"));
    }
}

// Nghiệm thu P-E73 phần 2, ca 4: chưa có Doc, hoặc có Chương mà chưa viết, thì lấy mốc của Truyện.
#[test]
fn shelf_card_without_writing_uses_the_story_time() {
    let test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    let bare = card(vault, story_id);
    assert_eq!((bare.volume_count, bare.chapter_count), (0, 0));
    assert_eq!(bare.last_edited.utc_ms, bare.story.updated_utc_ms);
    assert_eq!(bare.last_edited.chapter, None);

    chapter(vault, story_id, None);
    let unwritten = card(vault, story_id);
    assert_eq!((unwritten.volume_count, unwritten.chapter_count), (0, 1));
    assert_eq!(unwritten.last_edited, bare.last_edited);
}

// Nghiệm thu P-F43, hàng 1: Tìm kiếm lấy phạm vi của từng Truyện ngay từ Kệ.
#[test]
fn shelf_card_carries_the_main_context_of_its_story() {
    let test = TestVault::new();
    let vault = test.vault();
    let (first, ..) = sixteen_chapters(vault);
    let (second, ..) = sixteen_chapters(vault);
    assert_eq!(card(vault, first).context_id, main_context(vault, first));
    assert_eq!(card(vault, second).context_id, main_context(vault, second));
    assert_ne!(
        card(vault, first).context_id,
        card(vault, second).context_id
    );
}

// Quyết định TL 31/12 trên #1564: Truyện chưa có bài nào đứng sau mọi Truyện đã viết, kể cả khi vừa đổi bìa.
#[test]
fn edited_sort_puts_unwritten_stories_after_written_ones() {
    let test = TestVault::new();
    let vault = test.vault();
    let [older_empty, empty, written] = [0; 3].map(|_| story(vault));
    let chapter_id = chapter(vault, written, None);
    edited_at(vault, doc_of(vault, written, chapter_id), 100);
    for (story_id, at) in [(older_empty, 200), (empty, 300)] {
        execute(
            vault,
            "UPDATE stories SET updated_utc_ms = ?2 WHERE story_id = ?1",
            params![story_id.to_bytes(), at],
        );
    }
    let order: Vec<_> = shelf(vault, json!({"sort": "edited_utc_ms"}))
        .stories
        .iter()
        .map(|card| card.story.story_id)
        .collect();
    assert_eq!(order, [written, empty, older_empty]);
}

// Cầu mẫu chạy cùng tệp này ở `app/src/lib/bridge/sample-shelf.test.js` (duyệt vòng 1 #1564): hai bên cùng cách sắp
// và cùng lần sửa cuối.
#[test]
fn edited_sort_matches_the_cases_shared_with_the_sample() {
    let test = TestVault::new();
    let vault = test.vault();
    let cases: Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/hop-dong/mau-ke/shelf_edited_sort.json"
    )))
    .unwrap();
    for entry in cases["stories"].as_array().unwrap() {
        let story_id = story(vault);
        let context_id = main_context(vault, story_id);
        for at in entry["chapters"].as_array().unwrap() {
            let chapter_id = chapter(vault, story_id, None);
            if let Some(at) = at.as_i64() {
                edited_at(vault, doc_of(vault, story_id, chapter_id), at);
            }
        }
        for at in entry["drafts"].as_array().unwrap() {
            edited_at(vault, draft(vault, context_id, None), at.as_i64().unwrap());
        }
        execute(
            vault,
            "UPDATE stories SET title = ?2, updated_utc_ms = ?3 WHERE story_id = ?1",
            params![
                story_id.to_bytes(),
                entry["title"].as_str(),
                entry["updated"].as_i64()
            ],
        );
    }
    let sorted: Vec<_> = shelf(vault, json!({"sort": "edited_utc_ms"}))
        .stories
        .into_iter()
        .map(|card| {
            json!({
                "title": card.story.title,
                "utc_ms": card.last_edited.utc_ms,
                "chapter_no": card.last_edited.chapter.and_then(|chapter| chapter.chapter_no),
                "chapter_count": card.chapter_count,
            })
        })
        .collect();
    assert_eq!(json!(sorted), cases["sorted"]);
}

// Nghiệm thu P-E73 phần 2, ca 5, phần mở Chương: mở mà không sửa thì mốc không đổi.
#[test]
fn shelf_card_ignores_opening_a_chapter() {
    let test = TestVault::new();
    let vault = test.vault();
    let (story_id, ids, _) = sixteen_chapters(vault);
    let context_id = main_context(vault, story_id);
    let docs = [0, 11].map(|index| doc_of(vault, story_id, ids[index]));
    edited_at(vault, docs[1], 700);
    let before = card(vault, story_id);
    let doc_id = docs[0];
    open(
        &Editor::new(vault.clone()),
        DocTarget { context_id, doc_id },
    );
    assert_eq!(card(vault, story_id), before);
    assert_eq!(before.last_edited.utc_ms, 700);
}

// Nghiệm thu P-E73 phần 2, ca 6: cùng mốc thì theo ID, đọc từng trang không sót, không lặp.
#[test]
fn edited_sort_is_stable_across_pages() {
    let test = TestVault::new();
    let vault = test.vault();
    let mut expected: Vec<_> = (0..5).map(|_| story(vault)).collect();
    expected.sort();
    let newest = expected.remove(3);
    execute(
        vault,
        "UPDATE stories SET updated_utc_ms = 9 WHERE story_id = ?1",
        [newest.to_bytes()],
    );
    expected.insert(0, newest);
    let mut seen = Vec::new();
    for offset in [0, 2, 4] {
        let page = shelf(
            vault,
            json!({"offset": offset, "limit": 2, "sort": "edited_utc_ms"}),
        );
        assert_eq!(page.total_stories, 5);
        seen.extend(page.stories.iter().map(|card| card.story.story_id));
    }
    assert_eq!(seen, expected);
}

thread_local! { static STATEMENTS: Cell<usize> = const { Cell::new(0) }; }

// Nghiệm thu P-E73 phần 2, ca 7: số câu SQL như nhau ở 1 và 500 Truyện.
#[test]
fn shelf_statement_count_does_not_grow_with_stories() {
    let test = TestVault::new();
    let vault = test.vault();
    let source = story(vault);
    let chapter_id = chapter(vault, source, None);
    edited_at(vault, doc_of(vault, source, chapter_id), 700);
    let count = |sort: Option<&str>| {
        let req = serde_json::from_value(json!({"limit": 500, "sort": sort})).unwrap();
        vault
            .read_transaction(DbFile::Workspace, |tx| {
                STATEMENTS.set(0);
                tx.trace_v2(
                    TraceEventCodes::SQLITE_TRACE_STMT,
                    Some(|event| {
                        if let TraceEvent::Stmt(..) = event {
                            STATEMENTS.set(STATEMENTS.get() + 1);
                        }
                    }),
                );
                let page = super::super::story::shelf_page(tx, &req, 0, 500);
                tx.trace_v2(TraceEventCodes::empty(), None);
                Ok((page?.stories.len(), STATEMENTS.get()))
            })
            .unwrap()
    };
    let sorts = [None, Some("edited_utc_ms")];
    let few = sorts.map(&count);
    seed_stories(vault, 499, 4);
    let many = sorts.map(&count);
    for (few, many) in few.into_iter().zip(many) {
        assert_eq!((few.0, many.0), (1, 500));
        assert!(few.1 > 0);
        assert_eq!(few.1, many.1);
    }
    let page = shelf(vault, json!({"limit": 500, "sort": "edited_utc_ms"}));
    let full = page.stories.iter().filter(|card| card.chapter_count == 4);
    assert_eq!(full.count(), 499);
}

// Ghi thẳng các hàng: tạo 500 Truyện qua ca dùng thì bộ thử chạy quá lâu.
fn seed_stories(vault: &Vault, stories: usize, per_story: usize) {
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute_batch("PRAGMA defer_foreign_keys = ON")?;
            let mut object = tx.prepare(
                "INSERT INTO objects (object_id, kind, owner_part, owner_scope_id, created_utc_ms, updated_utc_ms)
                 VALUES (?1, ?2, 'n2', ?3, 1, 1)",
            )?;
            for _ in 0..stories {
                let story = StoryId::new().to_bytes();
                let context = ContextId::new().to_bytes();
                object.execute(params![story, "story", story])?;
                object.execute(params![context, "context", story])?;
                tx.execute(
                    "INSERT INTO scopes (scope_id, scope_kind, created_utc_ms) VALUES (?1, 'story', 1)",
                    [story],
                )?;
                tx.execute(
                    "INSERT INTO stories (story_id, title, created_utc_ms, updated_utc_ms) VALUES (?1, '', 1, 1)",
                    [story],
                )?;
                tx.execute(
                    "INSERT INTO contexts (context_id, scope_id, context_kind, created_utc_ms) VALUES (?1, ?2, 'main', 1)",
                    [context, story],
                )?;
                tx.execute(
                    "INSERT INTO chapter_kinds (story_id, kind_id, name, builtin) VALUES (?1, 'main', '', 1)",
                    [story],
                )?;
                for index in 0..per_story {
                    let chapter = ChapterId::new().to_bytes();
                    object.execute(params![chapter, "chapter", story])?;
                    tx.prepare_cached(
                        "INSERT INTO chapters (chapter_id, story_id, title, created_utc_ms) VALUES (?1, ?2, '', 1)",
                    )?
                    .execute([chapter, story])?;
                    tx.prepare_cached(
                        "INSERT INTO chapter_placements (context_id, chapter_id, story_id, sort_key) VALUES (?1, ?2, ?3, ?4)",
                    )?
                    .execute(params![context, chapter, story, format!("a{index:04}")])?;
                }
            }
            Ok(())
        })
        .unwrap();
}

// Nghiệm thu P-E73 phần 2, ca 8: không gửi `sort` thì vẫn là thứ tự Kệ.
#[test]
fn shelf_order_ignores_editing_without_a_sort() {
    let test = TestVault::new();
    let vault = test.vault();
    let ids = [story(vault), story(vault)];
    for (id, key) in ids.iter().zip(["b", "a"]) {
        execute(
            vault,
            "UPDATE stories SET sort_key = ?2 WHERE story_id = ?1",
            params![id.to_bytes(), key],
        );
    }
    let chapter_id = chapter(vault, ids[0], None);
    edited_at(vault, doc_of(vault, ids[0], chapter_id), 700);
    let order: Vec<_> = shelf(vault, json!({}))
        .stories
        .iter()
        .map(|card| card.story.story_id)
        .collect();
    assert_eq!(order, [ids[1], ids[0]]);
}

// Nghiệm thu P-E73 phần 2, ca 9: bài của hồ sơ không tính; bản dịch tính cho Chương của nó.
#[test]
fn shelf_card_skips_bodies_and_credits_translations_to_the_chapter() {
    let test = TestVault::new();
    let vault = test.vault();
    let (story_id, ids, _) = sixteen_chapters(vault);
    let context_id = main_context(vault, story_id);
    edited_at(vault, doc_of(vault, story_id, ids[0]), 700);
    let body = draft(vault, context_id, None);
    execute(
        vault,
        "UPDATE docs SET doc_kind = 'body' WHERE doc_id = ?1",
        [body.to_bytes()],
    );
    edited_at(vault, body, 900);
    let after_profile = card(vault, story_id).last_edited;
    assert_eq!(after_profile.utc_ms, 700);
    assert_eq!(after_profile.chapter, edited(1, ""));

    let translation = draft(vault, context_id, None);
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "DELETE FROM doc_placements WHERE doc_id = ?1",
                [translation.to_bytes()],
            )?;
            tx.execute(
                "INSERT INTO chapter_docs (context_id, chapter_id, doc_id, role_code)
                 VALUES (?1, ?2, ?3, 'translation')",
                params![
                    context_id.to_bytes(),
                    ids[11].to_bytes(),
                    translation.to_bytes()
                ],
            )?;
            Ok(())
        })
        .unwrap();
    edited_at(vault, translation, 800);
    let translated = card(vault, story_id).last_edited;
    assert_eq!(translated.utc_ms, 800);
    assert_eq!(translated.chapter, edited(12, "Cầu Bến Gió"));
}

// Ca kề: sửa ở nhánh vẫn là sửa Truyện, còn số Quyển và Chương theo mạch chính.
#[test]
fn shelf_card_counts_the_main_line_and_sees_branch_edits() {
    let test = TestVault::new();
    let vault = test.vault();
    let (story_id, ids, _) = sixteen_chapters(vault);
    let doc_id = doc_of(vault, story_id, ids[11]);
    edited_at(vault, doc_id, 700);
    let branch = inherited_branch(vault, story_id, main_context(vault, story_id), doc_id);
    let shared = card(vault, story_id);
    assert_eq!(shared.chapter_count, 16);
    assert_eq!(shared.last_edited.chapter, edited(12, "Cầu Bến Gió"));
    execute(
        vault,
        "UPDATE doc_heads SET last_content_write_utc_ms = 900 WHERE context_id = ?1 AND doc_id = ?2",
        params![branch.to_bytes(), doc_id.to_bytes()],
    );
    let in_branch = card(vault, story_id);
    assert_eq!(in_branch.last_edited.utc_ms, 900);
    assert_eq!(in_branch.last_edited.chapter, edited(12, "Cầu Bến Gió"));
}

// Nghiệm thu P-E73, Mục tiêu: gõ «gio» ra «Mùa gió chướng»; gõ có dấu thì không ra tên khác dấu.
#[test]
fn shelf_filter_without_accents_finds_accented_titles() {
    let test = TestVault::new();
    let vault = test.vault();
    for title in ["Mùa gió chướng", "Đồ ma lệnh", "Giờ thứ 25"] {
        execute(
            vault,
            "UPDATE stories SET title = ?2 WHERE story_id = ?1",
            params![story(vault).to_bytes(), title],
        );
    }
    let titles = |filter: &str| -> Vec<String> {
        shelf(vault, json!({"title_filter": filter, "sort": "title_asc"}))
            .stories
            .into_iter()
            .map(|card| card.story.title)
            .collect()
    };
    assert_eq!(titles("gio"), ["Giờ thứ 25", "Mùa gió chướng"]);
    assert_eq!(titles("Do Ma"), ["Đồ ma lệnh"]);
    assert_eq!(titles("gió"), ["Mùa gió chướng"]);
    assert_eq!(titles("đo"), [""; 0]);
}
