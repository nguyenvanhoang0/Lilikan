use super::{TestVault, chapter, chapters, story, volume};
use crate::{
    common::{
        error::AppError,
        id::{OpId, StoryId, VolumeId},
    },
    foundation::{
        n1_vault::{
            archive::{ArchiveOperation, archive, restore},
            storage::DbFile,
        },
        n2_library::{
            ChapterListScope, LibChapterListReq, LibStoryGetReq, LibVolumeDeleteReq,
            VolumeDeleteMode, VolumeLifecycleAction, VolumeLifecycleHook, VolumeLifecycleOperation,
            VolumePlacement, lib_chapter_list, lib_story_get, lib_volume_delete,
            lib_volume_delete_with_hooks, undo_volume_delete,
        },
    },
};

struct WriteThenCheckTitle(bool);

impl VolumeLifecycleHook for WriteThenCheckTitle {
    fn apply(
        &self,
        tx: &rusqlite::Transaction<'_>,
        operation: &VolumeLifecycleOperation<'_>,
    ) -> Result<Vec<VolumePlacement>, AppError> {
        assert!(matches!(operation.action, VolumeLifecycleAction::Delete));
        let volume = operation.volume_id.to_bytes();
        if self.0 {
            tx.execute(
                "UPDATE volumes SET title = 'Changed' WHERE volume_id = ?1",
                [volume],
            )?;
            return Ok(Vec::new());
        }
        let title: String = tx.query_row(
            "SELECT title FROM volumes WHERE volume_id = ?1",
            [volume],
            |row| row.get(0),
        )?;
        assert_eq!(title, "Changed");
        Err(AppError::new("conflict.state"))
    }
}

#[test]
fn volume_hook_error_rolls_back_previous_hooks() {
    // Nghiệm thu P-A32: điểm nối sau nhìn thấy lượt ghi của điểm nối trước.
    let test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    let volume_id = volume(vault, story_id);
    let read_title = || {
        vault
            .read(DbFile::Workspace, |conn| {
                Ok(conn.query_row(
                    "SELECT title FROM volumes WHERE volume_id = ?1",
                    [volume_id.to_bytes()],
                    |row| row.get::<_, String>(0),
                )?)
            })
            .unwrap()
    };
    let title = read_title();
    let req = delete_req(story_id, volume_id);
    let error = lib_volume_delete_with_hooks(
        vault,
        req,
        4,
        &[&WriteThenCheckTitle(true), &WriteThenCheckTitle(false)],
    )
    .unwrap_err();
    assert_eq!(error.code, "conflict.state");
    assert_eq!(read_title(), title);
    assert!(!lib_volume_delete(vault, req, 5).unwrap().archived);
}

#[test]
fn volume_undo_restores_unmoved_main_chapters_in_place() {
    // §5.5: hoàn tác cấu trúc giữ nguyên khóa thứ tự Chương ở nhánh chính.
    let test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    let volume_id = volume(vault, story_id);
    chapter(vault, story_id, Some(volume_id));
    chapter(vault, story_id, None);
    let before = chapters(vault, story_id, None);
    let deletion = delete_req(story_id, volume_id);
    assert!(!lib_volume_delete(vault, deletion, 4).unwrap().archived);
    assert!(
        chapters(vault, story_id, None)
            .iter()
            .all(|chapter| chapter.volume_id.is_none())
    );
    assert_eq!(
        undo_volume_delete(vault, OpId::new(), deletion.op_id, 5, &[]).unwrap(),
        volume_id
    );
    assert_eq!(chapters(vault, story_id, None), before);
}

fn delete_req(story_id: StoryId, volume_id: VolumeId) -> LibVolumeDeleteReq {
    LibVolumeDeleteReq {
        op_id: OpId::new(),
        story_id,
        volume_id,
        context_id: None,
        mode: None,
        hide_turns: None,
    }
}

// Nghiệm thu P-A03: Quyển trống đi thẳng vào purged_stub, không tạo lượt Lưu trữ.
#[test]
fn deletes_empty_volume_directly_and_replays() {
    let test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    let volume_id = volume(vault, story_id);
    let req = delete_req(story_id, volume_id);
    let result = lib_volume_delete(vault, req, 4).unwrap();
    assert!(!result.archived);
    assert_eq!(lib_volume_delete(vault, req, 5).unwrap(), result);

    let object = vault.read_object(volume_id.0).unwrap().unwrap();
    assert_eq!(object.lifecycle, "purged_stub");
    assert_eq!(object.archive_op_id, None);
    let actions = vault
        .read(DbFile::Workspace, |db| {
            let mut stmt =
                db.prepare("SELECT op_kind FROM archive_ops WHERE root_object_id = ?1")?;
            let actions = stmt.query_map([volume_id.to_bytes()], |row| row.get::<_, String>(0))?;
            Ok(actions.collect::<Result<Vec<_>, _>>()?)
        })
        .unwrap();
    assert_eq!(actions, ["purge"]);
    assert!(
        lib_story_get(vault, LibStoryGetReq { story_id })
            .unwrap()
            .volumes
            .is_empty()
    );
}

// Nghiệm thu P-A03: bỏ nhóm giữ ID, vị trí và số của cả Chương trong lẫn ngoài Quyển.
#[test]
fn deleting_nonempty_volume_moves_chapters_to_story_in_place() {
    let mut test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    let volume_id = volume(vault, story_id);
    chapter(vault, story_id, Some(volume_id));
    chapter(vault, story_id, None);
    chapter(vault, story_id, Some(volume_id));
    let mut expected = chapters(vault, story_id, None);
    for chapter in &mut expected {
        chapter.volume_id = None;
    }
    let req = delete_req(story_id, volume_id);
    let result = lib_volume_delete(vault, req, 4).unwrap();
    assert!(!result.archived);
    let vault = test.reopen();
    assert_eq!(lib_volume_delete(vault, req, 5).unwrap(), result);
    assert_eq!(chapters(vault, story_id, None), expected);
    let counts: (i64, i64, i64) = vault
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT (SELECT COUNT(*) FROM archive_ops WHERE op_id = ?1),
                        (SELECT COUNT(*) FROM structure_ops WHERE operation_id = ?1),
                        (SELECT COUNT(*) FROM core_events WHERE json_extract(payload, '$.op_id') = ?2)",
                rusqlite::params![req.op_id.to_bytes(), req.op_id.0.to_string()],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )?)
        })
        .unwrap();
    assert_eq!(counts, (1, 1, 2));
    assert_eq!(
        lib_chapter_list(
            vault,
            LibChapterListReq {
                story_id,
                context_id: None,
                scope: ChapterListScope::Volume,
                volume_id: Some(volume_id)
            }
        )
        .unwrap_err()
        .code,
        "notfound.object"
    );
}

#[test]
fn archiving_volume_retains_sort_keys_and_skips_separately_archived_chapter() {
    let test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    let volume_id = volume(vault, story_id);
    let grouped = chapter(vault, story_id, Some(volume_id));
    let separate = chapter(vault, story_id, Some(volume_id));
    let outside = chapter(vault, story_id, None);
    let separate_op = ArchiveOperation {
        op_id: OpId::new(),
        root_object_id: separate.0,
        reason: None,
        now: 4,
    };
    vault
        .write(DbFile::Workspace, |tx| archive(tx, &separate_op, &[]))
        .unwrap();
    let expected = chapters(vault, story_id, None);
    let req = LibVolumeDeleteReq {
        mode: Some(VolumeDeleteMode::Archive),
        ..delete_req(story_id, volume_id)
    };
    assert!(lib_volume_delete(vault, req, 5).unwrap().archived);
    assert!(lib_volume_delete(vault, req, 6).unwrap().archived);
    assert_eq!(
        vault
            .read_object(separate.0)
            .unwrap()
            .unwrap()
            .archive_op_id,
        Some(separate_op.op_id.0)
    );
    assert_eq!(
        vault.read_object(grouped.0).unwrap().unwrap().archive_op_id,
        Some(req.op_id.0)
    );
    let active = chapters(vault, story_id, None);
    assert_eq!(
        (active[0].chapter_id, active[0].chapter_no),
        (outside, Some(1))
    );
    let restored = ArchiveOperation {
        op_id: OpId::new(),
        root_object_id: volume_id.0,
        reason: None,
        now: 7,
    };
    vault
        .write(DbFile::Workspace, |tx| {
            restore(tx, &restored, |_, _| Ok(()))
        })
        .unwrap();
    assert_eq!(chapters(vault, story_id, None), expected);
}

pub(super) fn load_workspace_sample(vault: &super::Vault) {
    let sample = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/sqlite/du_lieu_mau/workspace.sql"
    ));
    // Kho đã mở giao dịch ghi cho fixture, nên bỏ hai dấu biên trong tệp SQL.
    let statements = sample
        .lines()
        .filter(|line| !matches!(*line, "BEGIN;" | "COMMIT;"))
        .collect::<Vec<_>>()
        .join("\n");
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute_batch(&statements)?;
            Ok(())
        })
        .unwrap();
}

// Nghiệm thu P-A03 · C6: xóa Quyển vừa rỗng giữ dữ liệu của Quyển trong lịch sử.
#[test]
fn review_empty_volume_purge_preserves_its_snapshot() {
    use super::{ChapterId, LibChapterMoveReq, Uuid, json, lib_chapter_move};

    let test = TestVault::new();
    let vault = test.vault();
    load_workspace_sample(vault);
    let story_id = StoryId(Uuid::from_u128(0x10));
    let volume_id = VolumeId(Uuid::from_u128(0x12));
    lib_chapter_move(
        vault,
        LibChapterMoveReq {
            op_id: OpId::new(),
            story_id,
            context_id: None,
            chapter_id: ChapterId(Uuid::from_u128(0x13)),
            volume_id: None,
            before_chapter_id: None,
        },
        9,
    )
    .unwrap();
    let req = delete_req(story_id, volume_id);
    assert!(!lib_volume_delete(vault, req, 10).unwrap().archived);
    assert_eq!(
        vault.read_object(volume_id.0).unwrap().unwrap().lifecycle,
        "purged_stub"
    );
    let (exists, before, after): (bool, Option<String>, Option<String>) = vault.read(DbFile::Workspace, |db| {
        Ok(db.query_row(
            "SELECT EXISTS(SELECT 1 FROM volumes WHERE volume_id = ?2), i.before, i.after
             FROM (SELECT 1) LEFT JOIN structure_op_items i ON i.op_id = ?1 AND i.item_no = 0 AND i.object_id = ?2",
            [req.op_id.to_bytes(), volume_id.to_bytes()], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )?)
    }).unwrap();
    assert!(!exists);
    let before: serde_json::Value =
        serde_json::from_str(before.as_deref().expect("Missing volume snapshot")).unwrap();
    assert_eq!(before["title"], "Quyển 2");
    assert_eq!(before["sort_key"], "b");
    assert_eq!(before["story_id"], json!(story_id));
    let after: serde_json::Value = serde_json::from_str(after.as_deref().unwrap()).unwrap();
    assert_eq!(after["lifecycle"], "purged_stub");
}

// Nghiệm thu P-A03 · C7: thử Lưu trữ từ nhánh phụ giữ nguyên cả hai nhánh.
#[test]
fn review_archiving_from_a_branch_leaves_both_contexts_unchanged() {
    use super::{LibChapterCreateReq, Uuid, json, lib_chapter_create};
    use crate::common::id::ContextId;

    let test = TestVault::new();
    let vault = test.vault();
    load_workspace_sample(vault);
    let story_id = StoryId(Uuid::from_u128(0x10));
    let volume_id = VolumeId(Uuid::from_u128(0x12));
    let context_id = ContextId(Uuid::from_u128(0x40));
    lib_chapter_create(
        vault,
        LibChapterCreateReq {
            op_id: OpId::new(),
            story_id,
            context_id: Some(context_id),
            volume_id: Some(volume_id),
        },
        9,
    )
    .unwrap();
    let list =
        |context_id| {
            lib_chapter_list(vault, serde_json::from_value(json!({
        "story_id": story_id, "context_id": context_id, "scope": "story", "volume_id": null,
    })).unwrap()).unwrap()
        };
    let op_id = OpId::new();
    let before = [list(None), list(Some(context_id))];
    assert_eq!([before[0].chapters.len(), before[1].chapters.len()], [1, 1]);
    let req = serde_json::from_value(json!({
        "op_id": op_id, "story_id": story_id, "volume_id": volume_id, "context_id": context_id, "mode": "archive",
    })).unwrap();
    let result = lib_volume_delete(vault, req, 10);
    assert_eq!(
        [list(None), list(Some(context_id))],
        before,
        "Archiving from a branch modified chapter placement"
    );
    assert_eq!(result.unwrap_err().code, "conflict.state");
    let recorded: bool = vault
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT EXISTS (SELECT 1 FROM archive_ops WHERE op_id = ?1)
                 OR EXISTS (SELECT 1 FROM structure_ops WHERE operation_id = ?1)",
                [op_id.to_bytes()],
                |row| row.get(0),
            )?)
        })
        .unwrap();
    assert!(!recorded);
}
