use rusqlite::params;

use super::*;
use crate::foundation::{
    n1_vault::archive::{ArchiveOperation, restore},
    n2_library::{LibVolumeDeleteReq, VolumeDeleteMode, lib_volume_delete},
};

struct VolumeScenes {
    fixture: Fixture,
    timeline: TimelineKey,
    volume: VolumeId,
    scenes: [Uuid; 2],
    arc: Uuid,
}

impl VolumeScenes {
    fn new() -> Self {
        let fixture = Fixture::new();
        let timeline = fixture.timeline();
        let volume = fixture.volume();
        let scenes = ["Mở đầu", "Đổi hướng"].map(|title| {
            create_scene(
                &fixture.vault,
                timeline,
                OpId::new(),
                fields(title),
                ScenePosition {
                    volume_id: Some(volume),
                    before_scene_id: None,
                },
                NOW,
            )
            .unwrap()
        });
        let arc = create_arc(&fixture.vault, fixture.context, OpId::new(), "Arc", None).unwrap();
        for scene in scenes {
            add_arc_member(
                &fixture.vault,
                fixture.context,
                arc,
                OpId::new(),
                ArcTarget::Scene(scene),
            )
            .unwrap();
        }
        Self {
            fixture,
            timeline,
            volume,
            scenes,
            arc,
        }
    }

    fn request(&self, mode: Option<VolumeDeleteMode>) -> LibVolumeDeleteReq {
        LibVolumeDeleteReq {
            op_id: OpId::new(),
            story_id: self.fixture.story,
            volume_id: self.volume,
            context_id: Some(self.fixture.context),
            mode,
        }
    }

    fn placements(&self) -> [(Option<VolumeId>, String); 2] {
        self.scenes.map(|scene| {
            self.fixture
                .vault
                .read(DbFile::Workspace, |conn| {
                    Ok(conn.query_row(
                        "SELECT volume_id, plan_sort_key FROM tl_scenes
                         WHERE context_id = ?1 AND scene_id = ?2",
                        params![self.fixture.context.to_bytes(), scene.as_bytes()],
                        |row| {
                            Ok((
                                row.get::<_, Option<[u8; 16]>>(0)?.map(VolumeId::from_bytes),
                                row.get(1)?,
                            ))
                        },
                    )?)
                })
                .unwrap()
        })
    }

    fn receipts(&self, op_id: OpId) -> (i64, i64) {
        self.fixture
            .vault
            .read(DbFile::Workspace, |conn| {
                Ok(conn.query_row(
                    "SELECT (SELECT COUNT(*) FROM archive_ops WHERE op_id = ?1),
                            (SELECT COUNT(*) FROM structure_ops WHERE op_id = ?1)",
                    [op_id.to_bytes()],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )?)
            })
            .unwrap()
    }

    fn sql(&self, statement: &str) {
        self.fixture
            .vault
            .write(DbFile::Workspace, |tx| Ok(tx.execute_batch(statement)?))
            .unwrap();
    }

    fn move_to(&self, scene: Uuid, volume_id: Option<VolumeId>) {
        move_scene(
            &self.fixture.vault,
            self.fixture.context,
            scene,
            ScenePosition {
                volume_id,
                before_scene_id: None,
            },
        )
        .unwrap();
    }

    fn archive_restore(&self) -> Result<(), crate::common::error::AppError> {
        self.fixture.vault.write(DbFile::Workspace, |tx| {
            let restore_request = ArchiveOperation {
                op_id: OpId::new(),
                root_object_id: self.volume.0,
                reason: None,
                now: NOW,
            };
            restore(tx, &restore_request, |_, _| Ok(()))
        })
    }
}

#[test]
fn deleting_volume_with_only_scenes_moves_them_to_story() {
    // Nghiệm thu P-A32 ca 1 và B2: xóa Quyển chỉ có cảnh qua đường gọi N2.
    let story = VolumeScenes::new();
    let before = story.placements();
    let result = lib_volume_delete(&story.fixture.vault, story.request(None), NOW).unwrap();
    assert!(!result.archived);
    assert_eq!(story.placements(), before.map(|(_, key)| (None, key)));
    let view = story.fixture.view(story.timeline);
    assert!(view.volumes.is_empty());
    assert_eq!(scene_ids(&view.unallocated), story.scenes);
    for scene in &view.unallocated {
        assert_eq!(scene.arc_ids, [story.arc]);
    }
}

#[test]
fn archiving_volume_moves_scenes_but_keeps_its_chapter() {
    // Nghiệm thu P-A32 ca 2 và B2: Chương đi cùng Quyển, cảnh về Truyện.
    let story = VolumeScenes::new();
    let chapter = story.fixture.chapter(Some(story.volume));
    let before = story.placements();
    let request = story.request(Some(VolumeDeleteMode::Archive));
    assert!(
        lib_volume_delete(&story.fixture.vault, request, NOW)
            .unwrap()
            .archived
    );
    let view = story.fixture.view(story.timeline);
    assert!(view.volumes.is_empty());
    assert!(view.chapters.is_empty());
    let chapter = story.fixture.vault.read_object(chapter.0).unwrap().unwrap();
    assert_eq!(chapter.archive_op_id, Some(request.op_id.0));
    assert_eq!(story.placements(), before.map(|(_, key)| (None, key)));
    assert_eq!(scene_ids(&view.unallocated), story.scenes);
    for scene in &view.unallocated {
        assert_eq!(scene.arc_ids, [story.arc]);
    }
}

#[test]
fn interruption_after_scene_moves_rolls_back_volume_and_scenes() {
    // Nghiệm thu P-A32 ca 3: dấu lỗi chỉ xuất hiện sau khi hai cảnh đã được dời.
    let story = VolumeScenes::new();
    let request = story.request(None);
    let before_view = story.fixture.view(story.timeline);
    let before_positions = story.placements();
    story.sql(
        "CREATE TRIGGER a32_abort_volume_delete BEFORE DELETE ON volumes
         WHEN (SELECT COUNT(*) FROM tl_scenes WHERE volume_id IS NULL) = 2
         BEGIN SELECT RAISE(ABORT, 'P-A32 interrupted after scene move'); END;",
    );
    let error = lib_volume_delete(&story.fixture.vault, request, NOW).unwrap_err();
    assert_eq!(error.code, "db.integrity");
    assert_eq!(
        error.detail.as_deref(),
        Some("P-A32 interrupted after scene move")
    );
    assert_eq!(story.fixture.view(story.timeline), before_view);
    assert_eq!(story.placements(), before_positions);
    assert_eq!(story.receipts(request.op_id), (0, 0));
}

#[test]
fn losing_the_delete_reply_replays_receipt_without_moving_scenes_twice() {
    // Nghiệm thu P-A32 ca 4: mất hồi đáp đã chốt, gửi lại ngay trong cùng kho.
    let story = VolumeScenes::new();
    let request = story.request(None);
    story.sql(
        "CREATE TABLE a32_scene_updates (scene_id BLOB NOT NULL);
         CREATE TRIGGER a32_count_moves AFTER UPDATE OF volume_id ON tl_scenes
         BEGIN INSERT INTO a32_scene_updates VALUES (NEW.scene_id); END;",
    );
    let committed = lib_volume_delete(&story.fixture.vault, request, NOW);
    let committed = committed.expect("the first delete must commit before its reply is lost");
    let replayed = lib_volume_delete(&story.fixture.vault, request, NOW).unwrap();
    assert_eq!(replayed, committed);
    assert_eq!(story.receipts(request.op_id), (1, 1));
    let updates: i64 = story
        .fixture
        .vault
        .read(DbFile::Workspace, |conn| {
            Ok(
                conn.query_row("SELECT COUNT(*) FROM a32_scene_updates", [], |row| {
                    row.get(0)
                })?,
            )
        })
        .unwrap();
    assert_eq!(updates, 2);
}

#[test]
fn undo_delete_returns_only_the_scene_that_has_not_moved_again() {
    // Nghiệm thu P-A32 ca 5: cô lập hoàn tác bằng trạng thái sau xóa trên mã cũ.
    let story = VolumeScenes::new();
    let destination = story.fixture.volume();
    let request = story.request(None);
    for scene in story.scenes {
        story.move_to(scene, None);
    }
    lib_volume_delete(&story.fixture.vault, request, NOW).unwrap();
    assert_eq!(story.receipts(request.op_id), (1, 1));
    story.move_to(story.scenes[1], Some(destination));
    story
        .archive_restore()
        .expect("the deleted volume must reopen under its original ID");
    assert_eq!(
        story.placements().map(|(volume, _)| volume),
        [Some(story.volume), Some(destination)]
    );
}

#[test]
fn restoring_archived_volume_does_not_return_scenes() {
    // Nghiệm thu P-A32 ca 6: khôi phục thông thường mở Quyển và Chương, cảnh vẫn ở Truyện.
    let story = VolumeScenes::new();
    let chapter = story.fixture.chapter(Some(story.volume));
    let request = story.request(Some(VolumeDeleteMode::Archive));
    lib_volume_delete(&story.fixture.vault, request, NOW).unwrap();
    story.archive_restore().unwrap();
    let view = story.fixture.view(story.timeline);
    assert_eq!(view.volumes[0].volume_id, story.volume);
    assert_eq!(view.chapters[0].chapter_id, chapter);
    assert_eq!(view.chapters[0].volume_id, Some(story.volume));
    assert_eq!(scene_ids(&view.unallocated), story.scenes);
}
