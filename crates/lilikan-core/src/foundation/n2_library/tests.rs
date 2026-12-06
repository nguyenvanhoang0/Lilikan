use std::{env, fs, path::PathBuf};

use rusqlite::params;
use serde_json::{Value, json};
use uuid::Uuid;

use super::*;
use crate::{
    common::id::{ChapterId, OpId, StoryId, VolumeId},
    foundation::n1_vault::storage::{DbFile, Vault},
};

struct TestVault(Option<Vault>, PathBuf);

impl TestVault {
    fn new() -> Self {
        let path = env::temp_dir().join(format!("lilikan-n2-{}", Uuid::new_v4()));
        fs::create_dir(&path).unwrap();
        Self(Some(Vault::open(&path).unwrap()), path)
    }

    fn vault(&self) -> &Vault {
        self.0.as_ref().unwrap()
    }
}

impl Drop for TestVault {
    fn drop(&mut self) {
        // Giải phóng kết nối trước khi xóa thư mục trên Windows.
        drop(self.0.take());
        fs::remove_dir_all(&self.1).unwrap();
    }
}

fn story(vault: &Vault) -> StoryId {
    lib_story_create(vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
        .unwrap()
        .story_id
}

fn volume(vault: &Vault, story_id: StoryId) -> VolumeId {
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
    lib_chapter_create(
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
            .stories,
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
    assert_eq!(results[0].story_id, ids[1]);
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
    let test = TestVault::new();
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
    let path = test.1.clone();
    let mut test = test;
    drop(test.0.take());

    let reopened = Vault::open(path).unwrap();
    assert_eq!(
        lib_story_create(&reopened, story_req, 4).unwrap().story_id,
        story_id
    );
    assert_eq!(
        lib_volume_create(&reopened, volume_req, 5)
            .unwrap()
            .volume_id,
        volume_id
    );
    assert_eq!(
        lib_chapter_create(&reopened, chapter_req, 6)
            .unwrap()
            .chapter_id,
        chapter_id
    );
    assert_eq!(
        lib_shelf_list(&reopened, LibShelfListReq::default())
            .unwrap()
            .stories
            .len(),
        1
    );
    let res = lib_story_get(&reopened, LibStoryGetReq { story_id }).unwrap();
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
            .map(|c| (c.chapter_id, c.position, c.chapter_no))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        numbers(chapters(vault, story_id, None)),
        [
            (first, Some(1), Some(1)),
            (outside, Some(2), Some(2)),
            (last, Some(3), Some(3)),
        ]
    );
    assert_eq!(
        numbers(chapters(vault, story_id, Some(volume_id))),
        [(first, Some(1), Some(1)), (last, Some(3), Some(3)),]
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
        .map(|c| (c.chapter_id, c.position, c.chapter_no))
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

mod volume;
