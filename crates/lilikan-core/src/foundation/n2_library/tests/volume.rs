use super::{TestVault, chapter, chapters, story, volume};
use crate::{
    common::id::{OpId, StoryId, VolumeId},
    foundation::{
        n1_vault::{
            archive::{ArchiveOperation, archive, restore},
            storage::DbFile,
        },
        n2_library::{
            LibChapterListReq, LibStoryGetReq, LibVolumeDeleteReq, VolumeDeleteMode,
            lib_chapter_list, lib_story_get, lib_volume_delete,
        },
    },
};

fn delete_req(story_id: StoryId, volume_id: VolumeId) -> LibVolumeDeleteReq {
    LibVolumeDeleteReq {
        op_id: OpId::new(),
        story_id,
        volume_id,
        mode: None,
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
    let test = TestVault::new();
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
    assert!(!lib_volume_delete(vault, req, 4).unwrap().archived);
    assert_eq!(chapters(vault, story_id, None), expected);
    assert_eq!(
        lib_chapter_list(
            vault,
            LibChapterListReq {
                story_id,
                context_id: None,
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
