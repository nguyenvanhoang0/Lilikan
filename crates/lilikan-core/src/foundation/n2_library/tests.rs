use std::{env, fs, path::PathBuf};

use rusqlite::params;
use serde_json::{Value, json};
use uuid::Uuid;

use super::*;
use crate::{
    common::id::{ChapterId, OpId, StoryId, VolumeId},
    foundation::n1_vault::storage::{DbFile, Vault},
};

pub(super) struct TestVault(Option<Vault>, pub(super) PathBuf);

impl TestVault {
    pub(super) fn asset_path(&self, hash: &str) -> PathBuf {
        self.1.join("assets").join(&hash[..2]).join(hash)
    }

    pub(super) fn new() -> Self {
        let path = env::temp_dir().join(format!("lilikan-n2-{}", Uuid::new_v4()));
        fs::create_dir(&path).unwrap();
        Self(Some(Vault::open(&path).unwrap()), path)
    }

    pub(super) fn vault(&self) -> &Vault {
        self.0.as_ref().unwrap()
    }

    pub(super) fn reopen(&mut self) -> &Vault {
        drop(self.0.take());
        self.0 = Some(Vault::open(&self.1).unwrap());
        self.vault()
    }
}

impl Drop for TestVault {
    fn drop(&mut self) {
        // Giải phóng kết nối trước khi xóa thư mục trên Windows.
        drop(self.0.take());
        fs::remove_dir_all(&self.1).unwrap();
    }
}

pub(super) fn story(vault: &Vault) -> StoryId {
    create_story_fixture(vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
        .unwrap()
        .story_id
}

pub(super) fn volume(vault: &Vault, story_id: StoryId) -> VolumeId {
    lib_volume_create(
        vault,
        LibVolumeCreateReq {
            op_id: OpId::new(),
            story_id,
        },
        2,
    )
    .unwrap()
    .volume_id
}

fn chapter(vault: &Vault, story_id: StoryId, volume_id: Option<VolumeId>) -> ChapterId {
    create_chapter_fixture(
        vault,
        LibChapterCreateReq {
            op_id: OpId::new(),
            story_id,
            volume_id,
            context_id: None,
        },
        3,
    )
    .unwrap()
    .chapter_id
}

fn chapters(vault: &Vault, story_id: StoryId, volume_id: Option<VolumeId>) -> Vec<Chapter> {
    lib_chapter_list(
        vault,
        LibChapterListReq {
            story_id,
            context_id: None,
            scope: if volume_id.is_some() {
                ChapterListScope::Volume
            } else {
                ChapterListScope::Story
            },
            volume_id,
        },
    )
    .unwrap()
    .chapters
}

// Nghiệm thu P-A03: Truyện có ngay tên rỗng và dấu dùng bìa mặc định.
#[test]
fn creates_empty_story_visible_on_the_shelf() {
    let test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    let res = lib_story_get(vault, LibStoryGetReq { story_id }).unwrap();
    assert_eq!(res.story.title, "");
    assert_eq!(res.story.cover_asset_id, None);
    assert_eq!(res.story.description, None);
    assert!(res.volumes.is_empty());
    assert_eq!(res.chapter_count, 0);
    assert_eq!(
        vault
            .read_object(res.context_id.0)
            .unwrap()
            .unwrap()
            .owner_scope_id,
        Some(story_id.0)
    );
    assert_eq!(
        lib_shelf_list(vault, LibShelfListReq::default())
            .unwrap()
            .stories
            .into_iter()
            .map(|card| card.story)
            .collect::<Vec<_>>(),
        [res.story]
    );
}

#[test]
fn filters_and_pages_stories_and_rejects_out_of_range_integers() {
    let test = TestVault::new();
    let vault = test.vault();
    let ids = [story(vault), story(vault), story(vault)];
    vault
        .write(DbFile::Workspace, |tx| {
            for (id, title) in ids.into_iter().zip(["B", "A 2", "A 1"]) {
                tx.execute(
                    "UPDATE stories SET title = ?2 WHERE story_id = ?1",
                    params![id.to_bytes(), title],
                )?;
            }
            Ok(())
        })
        .unwrap();
    let req = LibShelfListReq {
        offset: Some(1),
        limit: Some(1),
        title_filter: Some("A".into()),
        sort: Some(ShelfSort::Title),
    };
    let results = lib_shelf_list(vault, req).unwrap().stories;
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].story.story_id, ids[1]);
    for offset in [-1, 1 << f64::MANTISSA_DIGITS] {
        let req = LibShelfListReq {
            offset: Some(offset),
            ..Default::default()
        };
        assert_eq!(
            lib_shelf_list(vault, req).unwrap_err().code,
            "input.invalid"
        );
    }
}

// Nghiệm thu P-A03: gửi lại cùng op_id qua lần mở kho khác giữ nguyên ID và số dòng.
#[test]
fn creation_replays_across_reopen() {
    let mut test = TestVault::new();
    let vault = test.vault();
    let story_req = LibStoryCreateReq { op_id: OpId::new() };
    let story_id = lib_story_create(vault, story_req, 1).unwrap().story_id;
    let volume_req = LibVolumeCreateReq {
        op_id: OpId::new(),
        story_id,
    };
    let volume_id = lib_volume_create(vault, volume_req, 2).unwrap().volume_id;
    let chapter_req = LibChapterCreateReq {
        op_id: OpId::new(),
        story_id,
        volume_id: Some(volume_id),
        context_id: None,
    };
    let chapter_id = lib_chapter_create(vault, chapter_req, 3)
        .unwrap()
        .chapter_id;
    let reopened = test.reopen();
    assert_eq!(
        lib_story_create(reopened, story_req, 4).unwrap().story_id,
        story_id
    );
    assert_eq!(
        lib_volume_create(reopened, volume_req, 5)
            .unwrap()
            .volume_id,
        volume_id
    );
    assert_eq!(
        lib_chapter_create(reopened, chapter_req, 6)
            .unwrap()
            .chapter_id,
        chapter_id
    );
    assert_eq!(
        lib_shelf_list(reopened, LibShelfListReq::default())
            .unwrap()
            .stories
            .len(),
        1
    );
    let res = lib_story_get(reopened, LibStoryGetReq { story_id }).unwrap();
    assert_eq!(res.volumes.len(), 1);
    assert_eq!(res.chapter_count, 1);
}

// Nghiệm thu P-A03: Chương cuối + 1 cho cả Truyện, lọc Quyển vẫn giữ số 1 và 3.
#[test]
fn numbers_interleaved_chapters_before_filtering_by_volume() {
    let test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    let volume_id = volume(vault, story_id);
    let first = chapter(vault, story_id, Some(volume_id));
    let outside = chapter(vault, story_id, None);
    let last = chapter(vault, story_id, Some(volume_id));
    let empty = volume(vault, story_id);

    let numbers = |chapters: Vec<Chapter>| {
        chapters
            .into_iter()
            .map(|c| (c.chapter_id, c.position_no, c.chapter_no))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        numbers(chapters(vault, story_id, None)),
        [
            (first, Some(1), Some(1)),
            (last, Some(2), Some(2)),
            (outside, Some(3), Some(3)),
        ]
    );
    assert_eq!(
        numbers(chapters(vault, story_id, Some(volume_id))),
        [(first, Some(1), Some(1)), (last, Some(2), Some(2)),]
    );
    assert!(chapters(vault, story_id, Some(empty)).is_empty());
}

#[test]
fn chapter_kind_can_have_its_own_numbers_or_no_number() {
    let test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    let first = chapter(vault, story_id, None);
    let second = chapter(vault, story_id, None);
    let third = chapter(vault, story_id, None);
    let fourth = chapter(vault, story_id, None);
    let last = chapter(vault, story_id, None);
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO chapter_kinds (story_id, kind_id, name, counts_in_order, numbering)
             VALUES (?1, 'extra', '', 0, 'own_seq'), (?1, 'insert', '', 1, 'none')",
                [story_id.to_bytes()],
            )?;
            tx.execute(
                "UPDATE chapters SET kind_id = 'extra' WHERE chapter_id IN (?1, ?2)",
                params![second.to_bytes(), fourth.to_bytes()],
            )?;
            tx.execute(
                "UPDATE chapters SET kind_id = 'insert' WHERE chapter_id = ?1",
                [third.to_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let result: Vec<_> = chapters(vault, story_id, None)
        .into_iter()
        .map(|c| (c.chapter_id, c.position_no, c.chapter_no))
        .collect();
    assert_eq!(
        result,
        [
            (first, Some(1), Some(1)),
            (second, None, Some(1)),
            (third, Some(2), None),
            (fourth, None, Some(2)),
            (last, Some(3), Some(2)),
        ]
    );
}

// Nghiệm thu P-A03: thứ tự mới và số thay đổi cùng nhật ký dời, ghi đúng một lượt.
#[test]
fn move_records_placement_and_changed_numbers_once() {
    let test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    let volume_id = volume(vault, story_id);
    let first = chapter(vault, story_id, None);
    let middle = chapter(vault, story_id, None);
    let moved = chapter(vault, story_id, None);
    let req = LibChapterMoveReq {
        op_id: OpId::new(),
        story_id,
        context_id: None,
        chapter_id: moved,
        volume_id: Some(volume_id),
        before_chapter_id: Some(first),
    };
    assert_eq!(
        lib_chapter_move(vault, req, 4).unwrap(),
        lib_chapter_move(vault, req, 5).unwrap()
    );
    let result = chapters(vault, story_id, None);
    assert_eq!(
        result
            .iter()
            .map(|chapter| (chapter.chapter_id, chapter.chapter_no))
            .collect::<Vec<_>>(),
        [(moved, Some(1)), (first, Some(2)), (middle, Some(3)),]
    );
    let log = vault
        .read(DbFile::Workspace, |db| {
            let mut stmt = db.prepare(
            "SELECT i.before, i.after FROM structure_ops s JOIN structure_op_items i USING (op_id)
             WHERE s.operation_id = ?1 AND s.op_kind = 'move' ORDER BY i.item_no"
        )?;
            let log = stmt.query_map([req.op_id.to_bytes()], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })?;
            Ok(log.collect::<Result<Vec<_>, _>>()?)
        })
        .unwrap();
    assert_eq!(log.len(), 3);
    let (before, after) = &log[0];
    assert_eq!(
        serde_json::from_str::<Value>(before).unwrap()["chapter_no"],
        json!(3)
    );
    let after: Value = serde_json::from_str(after).unwrap();
    assert_eq!(after["chapter_no"], json!(1));
    assert_eq!(after["volume_id"], json!(volume_id));
    assert_eq!(after["sort_key"], json!(result[0].sort_key));
    let event_count = vault.read(DbFile::Workspace, |db| {
        Ok(db.query_row(
            "SELECT COUNT(*) FROM core_events WHERE event_kind = 'structure.moved' AND object_id = ?1",
            [moved.to_bytes()],
            |row| row.get::<_, i64>(0),
        )?)
    }).unwrap();
    assert_eq!(event_count, 1);
}

#[test]
fn rejects_invalid_targets_without_creating_objects_or_structure_ops() {
    let test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    let other_story = story(vault);
    let other_volume = volume(vault, other_story);
    let op_id = OpId::new();
    let req = LibChapterCreateReq {
        op_id,
        story_id,
        context_id: None,
        volume_id: Some(other_volume),
    };
    assert_eq!(
        lib_chapter_create(vault, req, 4).unwrap_err().code,
        "input.invalid"
    );
    assert_eq!(vault.read_object(op_id.0).unwrap(), None);
    let chapter_id = chapter(vault, story_id, None);
    let req = LibChapterMoveReq {
        op_id,
        story_id,
        context_id: None,
        chapter_id,
        volume_id: None,
        before_chapter_id: Some(ChapterId::new()),
    };
    let expected = chapters(vault, story_id, None);
    assert_eq!(
        lib_chapter_move(vault, req, 4).unwrap_err().code,
        "notfound.object"
    );
    assert_eq!(chapters(vault, story_id, None), expected);
    let op_count = vault
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT COUNT(*) FROM structure_ops WHERE operation_id = ?1",
                [op_id.to_bytes()],
                |row| row.get::<_, i64>(0),
            )?)
        })
        .unwrap();
    assert_eq!(op_count, 0);
}

#[test]
fn fractional_keys_leave_room_on_both_sides() {
    use super::storage::sort_key_between;

    let lower = "a";
    let mut upper = "b".to_string();
    for _ in 0..128 {
        let key = sort_key_between(Some(lower), Some(&upper)).unwrap();
        assert!(lower < key.as_str() && key < upper);
        upper = key;
    }
}

mod chapter_moves;
mod chapter_place;
mod chapter_stages;
mod creation;
mod doc_id;
mod empty_items;
mod empty_volume;
mod shared_refs;
mod shelf;
mod volume;
mod volume_chapters_move;
mod volume_drafts_lifecycle;
mod volume_order;

fn seed_shelf(vault: &Vault) -> Vec<(StoryId, String)> {
    let sample: Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../app/src/lib/samples/workspace.json"
    )))
    .unwrap();
    sample["stories"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| {
            let story_id = story(vault);
            let title = entry["title"].as_str().unwrap().to_owned();
            vault
                .write(DbFile::Workspace, |tx| {
                    tx.execute(
                        "UPDATE stories SET title = ?2 WHERE story_id = ?1",
                        params![story_id.to_bytes(), title],
                    )?;
                    Ok(())
                })
                .unwrap();
            (story_id, title)
        })
        .collect()
}

// Nghiệm thu P-A03 · C1: cỡ mặc định và tổng tính trước khi cắt trang.
#[test]
fn review_default_shelf_pages_report_the_filtered_total() {
    let test = TestVault::new();
    let vault = test.vault();
    let sample = seed_shelf(vault);
    let first = lib_shelf_list(vault, LibShelfListReq::default()).unwrap();
    let second = lib_shelf_list(
        vault,
        LibShelfListReq {
            offset: Some(24),
            ..Default::default()
        },
    )
    .unwrap();

    assert_eq!(first.stories.len(), 24);
    assert_eq!(second.stories.len(), 1);
    assert!(
        !first
            .stories
            .iter()
            .any(|card| card.story.story_id == second.stories[0].story.story_id)
    );
    for page in [first, second] {
        assert_eq!(
            serde_json::to_value(page).unwrap()["total_stories"],
            json!(sample.len())
        );
    }
    let filtered = lib_shelf_list(
        vault,
        LibShelfListReq {
            title_filter: Some(sample[0].1.clone()),
            offset: Some(1),
            limit: Some(1),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(filtered.stories.is_empty());
    assert_eq!(serde_json::to_value(filtered).unwrap()["total_stories"], 1);
}

// Nghiệm thu P-A03 · C2: tìm được tên tiếng Việt NFC và NFD, xếp trước khi cắt trang.
#[test]
fn review_shelf_matches_vietnamese_titles_and_sorts_before_paging() {
    let test = TestVault::new();
    let vault = test.vault();
    let sample = seed_shelf(vault);
    let req = LibShelfListReq {
        title_filter: Some("  BẾN GIÓ  ".to_owned()),
        ..Default::default()
    };
    let matches = lib_shelf_list(vault, req).unwrap();
    assert_eq!(matches.stories.len(), 2);

    for (offset, expected) in [(0, &sample[1]), (1, &sample[2])] {
        let req: LibShelfListReq = serde_json::from_value(json!({
            "offset": offset,
            "limit": 1,
            "title_filter": "BẾN GIÓ",
            "sort": "title_desc",
        }))
        .unwrap();
        let page = lib_shelf_list(vault, req).unwrap();
        assert_eq!(page.stories.len(), 1);
        let result = &page.stories[0].story;
        assert_eq!((result.story_id, &result.title), (expected.0, &expected.1));
    }
}

// Nghiệm thu P-A03 · C3: v0 biểu diễn thiếu nguồn dữ liệu bằng null.
#[test]
fn review_story_details_include_unavailable_genre_and_word_count() {
    let test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    for count in [0, 1] {
        let details =
            serde_json::to_value(lib_story_get(vault, LibStoryGetReq { story_id }).unwrap())
                .unwrap();
        assert_eq!(details["chapter_count"], count);
        assert_eq!(details.get("genre"), Some(&Value::Null));
        assert_eq!(details.get("word_count"), Some(&Value::Null));
        if count == 0 {
            chapter(vault, story_id, None);
        }
    }
}

// Nghiệm thu P-A03 · C4: phạm vi ngoài Quyển giữ số của toàn Truyện.
#[test]
fn review_named_chapter_scopes_keep_story_numbers() {
    let test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    let volume_id = volume(vault, story_id);
    let inside = chapter(vault, story_id, Some(volume_id));
    let outside = chapter(vault, story_id, None);
    for (scope, volume_id, ids) in [
        ("outside_volume", None, vec![outside]),
        ("volume", Some(volume_id), vec![inside]),
        ("story", None, vec![inside, outside]),
    ] {
        let req = serde_json::from_value(json!({
            "story_id": story_id, "context_id": null, "scope": scope, "volume_id": volume_id,
        }))
        .unwrap();
        let list = lib_chapter_list(vault, req).unwrap();
        assert_eq!(
            list.chapters
                .iter()
                .map(|item| item.chapter_id)
                .collect::<Vec<_>>(),
            ids
        );
        let chapters = serde_json::to_value(list).unwrap();
        for item in chapters["chapters"].as_array().unwrap() {
            let expected = if item["chapter_id"] == json!(inside) {
                1
            } else {
                2
            };
            assert_eq!(item["position_no"], expected);
            assert_eq!(item["chapter_no"], expected);
        }
    }
}

// Nghiệm thu P-A03 · C5: lịch sử có mốc vị trí cũ và đích của Chương được dời.
#[test]
fn review_move_records_neighbors_at_both_positions() {
    let test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    let volume_id = volume(vault, story_id);
    let first = chapter(vault, story_id, Some(volume_id));
    let second = chapter(vault, story_id, Some(volume_id));
    let moved = chapter(vault, story_id, None);
    let op_id = OpId::new();
    lib_chapter_move(
        vault,
        LibChapterMoveReq {
            op_id,
            story_id,
            context_id: None,
            chapter_id: moved,
            volume_id: Some(volume_id),
            before_chapter_id: Some(second),
        },
        4,
    )
    .unwrap();
    assert_eq!(
        chapters(vault, story_id, None)
            .iter()
            .map(|c| c.chapter_id)
            .collect::<Vec<_>>(),
        [first, moved, second]
    );
    let neighbors: Option<String> = vault
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT neighbors FROM structure_op_items WHERE op_id = ?1 AND item_no = 0",
                [op_id.to_bytes()],
                |row| row.get(0),
            )?)
        })
        .unwrap();
    let neighbors: Value =
        serde_json::from_str(neighbors.as_deref().expect("Missing move neighbors")).unwrap();
    assert_eq!(
        neighbors,
        json!({
            "before": { "previous_chapter_id": second, "next_chapter_id": null },
            "after": { "previous_chapter_id": first, "next_chapter_id": second },
        })
    );
}

// Nghiệm thu P-A03 · Q1/MHT-06: một sự kiện tạo cho mỗi đối tượng, kể cả khi gửi lại.
#[test]
fn review_creates_emit_one_event_per_operation() {
    let test = TestVault::new();
    let vault = test.vault();
    let story_req = LibStoryCreateReq { op_id: OpId::new() };
    let story_id = lib_story_create(vault, story_req, 1).unwrap().story_id;
    assert_eq!(
        lib_story_create(vault, story_req, 2).unwrap().story_id,
        story_id
    );
    let volume_req = LibVolumeCreateReq {
        op_id: OpId::new(),
        story_id,
    };
    let volume_id = lib_volume_create(vault, volume_req, 3).unwrap().volume_id;
    assert_eq!(
        lib_volume_create(vault, volume_req, 4).unwrap().volume_id,
        volume_id
    );
    let chapter_req = LibChapterCreateReq {
        op_id: OpId::new(),
        story_id,
        context_id: None,
        volume_id: Some(volume_id),
    };
    let chapter_id = lib_chapter_create(vault, chapter_req, 5)
        .unwrap()
        .chapter_id;
    assert_eq!(
        lib_chapter_create(vault, chapter_req, 6)
            .unwrap()
            .chapter_id,
        chapter_id
    );

    let events = vault.read(DbFile::Workspace, |db| {
        let mut stmt = db.prepare(
            "SELECT object_kind, object_id, context_id, json_extract(payload, '$.op_id'), committed_utc_ms
             FROM core_events WHERE event_kind = 'structure.created' AND scope_id = ?1 ORDER BY seq"
        )?;
        let rows = stmt.query_map([story_id.to_bytes()], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, [u8; 16]>(1)?, row.get::<_, [u8; 16]>(2)?, row.get::<_, String>(3)?, row.get::<_, i64>(4)?))
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }).unwrap();
    let context_id = lib_story_get(vault, LibStoryGetReq { story_id })
        .unwrap()
        .context_id
        .to_bytes();
    assert_eq!(
        events,
        [
            (
                "story".into(),
                story_id.to_bytes(),
                context_id,
                story_req.op_id.0.to_string(),
                1
            ),
            (
                "volume".into(),
                volume_id.to_bytes(),
                context_id,
                volume_req.op_id.0.to_string(),
                3
            ),
            (
                "chapter".into(),
                chapter_id.to_bytes(),
                context_id,
                chapter_req.op_id.0.to_string(),
                5
            ),
        ]
    );
}
#[test]
fn shelf_returns_library_id_matching_library_context_id() {
    // Nghiệm thu P-C26: kho trống trả library_id và library_context_id rỗng; có phạm vi Thư viện thì khớp scopes.
    let test = TestVault::new();
    let vault = test.vault();
    let empty = lib_shelf_list(vault, LibShelfListReq::default()).unwrap();
    assert_eq!(empty.library_context_id, None);
    assert_eq!(empty.library_id, None);

    story(vault);
    let expected: [u8; 16] = vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT scope_id FROM scopes WHERE scope_kind = 'library'",
                [],
                |row| row.get(0),
            )?)
        })
        .unwrap();
    let filled = lib_shelf_list(vault, LibShelfListReq::default()).unwrap();
    assert!(filled.library_context_id.is_some());
    assert_eq!(filled.library_id.map(|id| id.to_bytes()), Some(expected));

    // Khi hàng contexts của Thư viện không còn, library_id cùng rỗng với library_context_id.
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute("DELETE FROM contexts WHERE context_kind = 'library'", [])?;
            Ok(())
        })
        .unwrap();
    let missing_context = lib_shelf_list(vault, LibShelfListReq::default()).unwrap();
    assert_eq!(missing_context.library_context_id, None);
    assert_eq!(missing_context.library_id, None);
}

mod draft_language;
mod drafts;
mod first_number;
mod images;
mod narrative;
mod narrative_before;
mod progress_batch;
mod review_commands;
mod undo_steps;
mod updates;
