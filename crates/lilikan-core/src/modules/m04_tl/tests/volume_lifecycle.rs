use std::cell::Cell;

use rusqlite::{Transaction, params};

use super::*;
use crate::common::error::AppError;
use crate::foundation::{
    n1_vault::archive::{ArchiveOperation, restore},
    n2_library::{
        LibVolumeDeleteReq, LibVolumeDeleteRes, VolumeDeleteMode, VolumeLifecycleHook,
        VolumeLifecycleOperation, VolumePlacement, lib_volume_delete_with_hooks,
        undo_volume_delete,
    },
};

mod taking_back;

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
        let arc = create_arc(
            &fixture.vault,
            fixture.context,
            OpId::new(),
            "Arc",
            None,
            NOW,
        )
        .unwrap();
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
            hide_turns: None,
        }
    }

    fn delete(&self, req: LibVolumeDeleteReq) -> Result<LibVolumeDeleteRes, AppError> {
        lib_volume_delete_with_hooks(&self.fixture.vault, req, NOW, &[&TimelineVolumeLifecycle])
    }

    fn undo(&self, op_id: OpId, deletion_op_id: OpId) -> Result<VolumeId, AppError> {
        undo_volume_delete(
            &self.fixture.vault,
            op_id,
            deletion_op_id,
            NOW,
            &[&TimelineVolumeLifecycle],
        )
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

    fn archive_restore(&self) -> Result<(), AppError> {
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
    let request = story.request(None);
    let result = story.delete(request).unwrap();
    assert!(!result.archived);
    assert_eq!(story.placements(), before.map(|(_, key)| (None, key)));
    let view = story.fixture.view(story.timeline);
    assert!(view.volumes.is_empty());
    assert_eq!(scene_ids(&view.unallocated), story.scenes);
    for scene in &view.unallocated {
        assert_eq!(scene.arc_ids, [story.arc]);
    }
    let logged = story
        .fixture
        .vault
        .read(DbFile::Workspace, |conn| {
            let mut stmt = conn.prepare(
                "SELECT object_id FROM structure_op_items
             WHERE op_id = ?1 AND object_kind = 'tl_scene'
               AND json_extract(before, '$.volume_id') = ?2
               AND json_type(after, '$.volume_id') = 'null'",
            )?;
            let ids = stmt.query_map(
                params![request.op_id.to_bytes(), story.volume.0.to_string()],
                |row| row.get::<_, [u8; 16]>(0).map(Uuid::from_bytes),
            )?;
            Ok(ids.collect::<Result<std::collections::BTreeSet<_>, _>>()?)
        })
        .unwrap();
    assert_eq!(logged, std::collections::BTreeSet::from(story.scenes));
}

#[test]
fn archiving_volume_moves_scenes_but_keeps_its_chapter() {
    // Nghiệm thu P-A32 ca 2 và B2: Chương đi cùng Quyển, cảnh về Truyện.
    let story = VolumeScenes::new();
    let chapter = story.fixture.chapter(Some(story.volume));
    let before = story.placements();
    let request = story.request(Some(VolumeDeleteMode::Archive));
    assert!(story.delete(request).unwrap().archived);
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
fn explicit_archive_does_not_delete_a_volume_containing_only_scenes() {
    // Đặc tả 02/12 §3: Quyển có cảnh dự kiến vẫn là Quyển có nội dung.
    let story = VolumeScenes::new();
    let request = story.request(Some(VolumeDeleteMode::Archive));
    assert!(story.delete(request).unwrap().archived);
    let stored = story
        .fixture
        .vault
        .read_object(story.volume.0)
        .unwrap()
        .unwrap();
    assert_eq!(stored.lifecycle, "archived");
    assert_eq!(
        scene_ids(&story.fixture.view(story.timeline).unallocated),
        story.scenes
    );
    story.archive_restore().unwrap();
    assert_eq!(
        story.fixture.view(story.timeline).volumes[0].volume_id,
        story.volume
    );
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
    let error = story.delete(request).unwrap_err();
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
    struct CountCalls(Cell<u32>);
    impl VolumeLifecycleHook for CountCalls {
        fn apply(
            &self,
            _tx: &Transaction<'_>,
            _operation: &VolumeLifecycleOperation<'_>,
        ) -> Result<Vec<VolumePlacement>, AppError> {
            self.0.set(self.0.get() + 1);
            Ok(Vec::new())
        }
    }
    let calls = CountCalls(Cell::new(0));
    let send = || {
        lib_volume_delete_with_hooks(
            &story.fixture.vault,
            request,
            NOW,
            &[&calls, &TimelineVolumeLifecycle],
        )
    };
    let scene_updates = || {
        story
            .fixture
            .vault
            .read(DbFile::Workspace, |conn| {
                Ok(
                    conn.query_row("SELECT COUNT(*) FROM a32_scene_updates", [], |row| {
                        row.get::<_, i64>(0)
                    })?,
                )
            })
            .unwrap()
    };
    let committed = send().expect("the first delete must commit before its reply is lost");
    assert_eq!(scene_updates(), 2);
    assert_eq!(story.receipts(request.op_id), (1, 1));
    assert_eq!(calls.0.get(), 1);
    let replayed = send().unwrap();
    assert_eq!(replayed, committed);
    assert_eq!(calls.0.get(), 1);
    assert_eq!(story.receipts(request.op_id), (1, 1));
    assert_eq!(scene_updates(), 2);
}

#[test]
fn undo_delete_returns_only_the_scene_that_has_not_moved_again() {
    // Nghiệm thu P-A32 ca 5: hoàn tác cấu trúc dùng đúng op_id của lượt xóa.
    let story = VolumeScenes::new();
    let destination = story.fixture.volume();
    let request = story.request(None);
    let before = story.placements();
    story.delete(request).unwrap();
    story.move_to(story.scenes[1], Some(destination));
    let moved_position = story.placements()[1].clone();
    let undo = OpId::new();
    assert_eq!(story.undo(undo, request.op_id).unwrap(), story.volume);
    assert_eq!(story.undo(undo, request.op_id).unwrap(), story.volume);
    assert_eq!(story.receipts(undo), (1, 1));
    let object = story
        .fixture
        .vault
        .read_object(story.volume.0)
        .unwrap()
        .unwrap();
    assert_eq!(object.lifecycle, "active");
    assert_eq!(story.placements(), [before[0].clone(), moved_position]);
    for scene in story
        .fixture
        .view(story.timeline)
        .volumes
        .iter()
        .flat_map(|volume| &volume.planned_scenes)
    {
        assert_eq!(scene.arc_ids, [story.arc]);
    }
}

#[test]
fn undo_skips_a_scene_moved_back_to_the_same_unallocated_position() {
    // Lịch sử phải phân biệt được lượt dời tiếp dù vị trí hiện hành giống hệt.
    let story = VolumeScenes::new();
    let destination = story.fixture.volume();
    let request = story.request(None);
    story.delete(request).unwrap();
    let after_delete = story.placements();
    story.move_to(story.scenes[1], Some(destination));
    story.move_to(story.scenes[1], None);
    assert_eq!(story.placements(), after_delete);
    story.undo(OpId::new(), request.op_id).unwrap();
    assert_eq!(
        story.placements().map(|(volume, _)| volume),
        [Some(story.volume), None]
    );
}

#[test]
fn undo_rolls_back_volume_and_scene_placements_if_returning_a_scene_fails() {
    // Một cảnh phải đã về Quyển trước khi ngắt ở cảnh thứ hai.
    let story = VolumeScenes::new();
    let request = story.request(None);
    story.delete(request).unwrap();
    let after_delete = story.placements();
    story.sql(
        "CREATE TRIGGER a32_abort_return BEFORE UPDATE OF volume_id ON tl_scenes
         WHEN NEW.volume_id IS NOT NULL
          AND (SELECT COUNT(*) FROM tl_scenes WHERE volume_id = NEW.volume_id) = 1
         BEGIN SELECT RAISE(ABORT, 'P-A32 interrupted while returning scenes'); END;",
    );
    let undo = OpId::new();
    let error = story.undo(undo, request.op_id).unwrap_err();
    assert_eq!(error.code, "db.integrity");
    assert_eq!(
        error.detail.as_deref(),
        Some("P-A32 interrupted while returning scenes")
    );
    assert_eq!(story.placements(), after_delete);
    assert_eq!(story.receipts(undo), (0, 0));
    assert_eq!(
        story
            .fixture
            .vault
            .read_object(story.volume.0)
            .unwrap()
            .unwrap()
            .lifecycle,
        "purged_stub"
    );
    story.sql("DROP TRIGGER a32_abort_return");
    assert_eq!(story.undo(undo, request.op_id).unwrap(), story.volume);
}

#[test]
fn restoring_archived_volume_does_not_return_scenes() {
    // Nghiệm thu P-A32 ca 6: khôi phục thông thường mở Quyển và Chương, cảnh vẫn ở Truyện.
    let story = VolumeScenes::new();
    let chapter = story.fixture.chapter(Some(story.volume));
    let request = story.request(Some(VolumeDeleteMode::Archive));
    story.delete(request).unwrap();
    assert_eq!(
        story.undo(OpId::new(), request.op_id).unwrap_err().code,
        "conflict.state"
    );
    story.archive_restore().unwrap();
    let view = story.fixture.view(story.timeline);
    assert_eq!(view.volumes[0].volume_id, story.volume);
    assert_eq!(view.chapters[0].chapter_id, chapter);
    assert_eq!(view.chapters[0].volume_id, Some(story.volume));
    assert_eq!(scene_ids(&view.unallocated), story.scenes);
}

#[test]
fn volume_delete_moves_scenes_even_if_story_timeline_is_disabled() {
    // Nghiệm thu P-A32 ca 7: vòng đời Quyển giữ dữ liệu khi Truyện tắt tl.lin.
    let story = VolumeScenes::new();
    set_feature(
        &story.fixture.vault,
        ScopeTarget::Story(story.fixture.story),
        false,
    );
    set_feature(
        &story.fixture.vault,
        ScopeTarget::Volume(story.volume),
        true,
    );
    let request = story.request(None);
    let before_positions = story.placements();
    assert!(!story.delete(request).unwrap().archived);
    let after_delete = story.fixture.view(story.timeline);
    assert_eq!(scene_ids(&after_delete.unallocated), story.scenes);
    assert_eq!(
        story.placements(),
        before_positions.clone().map(|(_, key)| (None, key))
    );
    for scene in &after_delete.unallocated {
        assert_eq!(scene.arc_ids, [story.arc]);
    }
    let error = create_scene(
        &story.fixture.vault,
        story.timeline,
        OpId::new(),
        fields("Cảnh mới"),
        ScenePosition {
            volume_id: None,
            before_scene_id: None,
        },
        NOW,
    )
    .unwrap_err();
    assert_eq!(error.code, "module.off");
    let update = update_scene(
        &story.fixture.vault,
        story.fixture.context,
        story.scenes[0],
        fields("Đổi tên cảnh"),
    );
    assert_eq!(update.unwrap_err().code, "module.off");
    let moved = move_scene(
        &story.fixture.vault,
        story.fixture.context,
        story.scenes[1],
        ScenePosition {
            volume_id: None,
            before_scene_id: Some(story.scenes[0]),
        },
    );
    assert_eq!(moved.unwrap_err().code, "module.off");
    assert_eq!(story.fixture.view(story.timeline), after_delete);
    assert_eq!(
        story.undo(OpId::new(), request.op_id).unwrap(),
        story.volume
    );
    assert_eq!(story.placements(), before_positions);
    let restored = story.fixture.view(story.timeline);
    assert!(restored.unallocated.is_empty());
    assert_eq!(scene_ids(&restored.volumes[0].planned_scenes), story.scenes);
    for scene in &restored.volumes[0].planned_scenes {
        assert_eq!(scene.arc_ids, [story.arc]);
    }
}

// Nghiệm thu P-A65 ca 19: cảnh dự kiến, kể cả đang Lưu trữ, giữ Quyển mới lại khi hoàn tác dời.
#[test]
fn undoing_a_gather_keeps_a_volume_with_planned_scenes() {
    use crate::foundation::n2_library::{
        MoveChapters, MoveVolume, move_chapters, narrative_stamp, undo_move_chapters,
    };
    for archived in [None, Some(false), Some(true)] {
        let f = Fixture::new();
        let timeline = f.timeline();
        let chapter = f.chapter(None);
        let stamp = f
            .vault
            .read(DbFile::Workspace, |db| narrative_stamp(db, f.context))
            .unwrap();
        let req = MoveChapters {
            op_id: OpId::new(),
            story_id: f.story,
            context_id: f.context,
            stamp,
            volume: MoveVolume::New,
            moves: vec![(chapter, None)],
        };
        let volume = move_chapters(&f.vault, req.clone(), NOW, &[])
            .unwrap()
            .volume_id;
        if let Some(archived) = archived {
            let position = ScenePosition {
                volume_id: volume,
                before_scene_id: None,
            };
            let scene = create_scene(
                &f.vault,
                timeline,
                OpId::new(),
                fields("Dự kiến"),
                position,
                NOW,
            )
            .unwrap();
            if archived {
                archive_scene(&f.vault, f.context, scene, OpId::new(), NOW).unwrap();
            }
        }
        undo_move_chapters(
            &f.vault,
            OpId::new(),
            req.op_id,
            NOW,
            &[],
            &[&TimelineVolumeLifecycle],
        )
        .unwrap();
        let (kept, scenes, inside): (bool, i64, i64) = f
            .vault
            .read(DbFile::Workspace, |db| {
                Ok(db.query_row(
                    "SELECT EXISTS (SELECT 1 FROM volumes WHERE volume_id = ?1),
                            (SELECT count(*) FROM tl_scenes WHERE volume_id = ?1),
                            (SELECT count(*) FROM chapter_placements WHERE volume_id = ?1)",
                    [volume.unwrap().to_bytes()],
                    |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
                )?)
            })
            .unwrap();
        assert_eq!(
            (kept, scenes, inside),
            (archived.is_some(), i64::from(archived.is_some()), 0)
        );
    }
}
