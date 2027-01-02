//! Nghiệm thu P-G33: lấy lại Quyển thì cảnh dự kiến do đúng lượt cất đó dời về lại Quyển.
use super::*;
use crate::foundation::{
    n2_library::{
        VaultArchiveReq, VaultRestoreReq, invalidate_volume_undo_placement, vault_archive,
        vault_restore,
    },
    n3_editor::Editor,
};

const HOOKS: &[&dyn VolumeLifecycleHook] = &[&TimelineVolumeLifecycle];

/// Điểm nối đứng sau Timeline và luôn lỗi, để thấy phần Timeline đã ghi cũng quay lui.
struct Fail;
impl VolumeLifecycleHook for Fail {
    fn apply(
        &self,
        _: &Transaction<'_>,
        _: &VolumeLifecycleOperation<'_>,
    ) -> Result<Vec<VolumePlacement>, AppError> {
        Err(AppError::new("db.busy"))
    }
}

impl VolumeScenes {
    fn shelve(&self) -> OpId {
        let request = self.request(Some(VolumeDeleteMode::Archive));
        assert!(self.delete(request).unwrap().archived);
        assert_eq!(self.homes(), [None, None]);
        request.op_id
    }

    fn restore_as(&self, op_id: OpId, hooks: &[&dyn VolumeLifecycleHook]) -> Result<(), AppError> {
        let request = VaultRestoreReq {
            op_id,
            object_id: self.volume.0,
            outside_volume: false,
        };
        vault_restore(&self.fixture.vault, request, NOW, hooks, &[]).map(|_| ())
    }

    fn take_back(&self) -> OpId {
        let op_id = OpId::new();
        self.restore_as(op_id, HOOKS).unwrap();
        assert_eq!(self.lifecycle(), "active");
        op_id
    }

    /// Hoàn tác lượt khôi phục `restored`, đưa Quyển về lại Lưu trữ.
    fn put_away_again(&self, restored: OpId) {
        let vault = &self.fixture.vault;
        let request = VaultArchiveReq {
            op_id: OpId::new(),
            object_id: self.volume.0,
            undo_of_op_id: Some(restored),
            hide_turns: None,
        };
        vault_archive(vault, &Editor::new(vault.clone()), request, NOW, HOOKS, &[]).unwrap();
        assert_eq!(self.lifecycle(), "archived");
    }

    fn homes(&self) -> [Option<VolumeId>; 2] {
        self.placements().map(|(volume, _)| volume)
    }

    fn lifecycle(&self) -> String {
        let vault = &self.fixture.vault;
        vault.read_object(self.volume.0).unwrap().unwrap().lifecycle
    }
}

// Ca 1, 7: cảnh về đủ, giữ khóa xếp và Arc, kể cả khi Timeline đang tắt.
#[test]
fn scenes_return_with_their_key_and_arc() {
    for off in [false, true] {
        let story = VolumeScenes::new();
        let before = story.placements();
        story.shelve();
        let target = ScopeTarget::Story(story.fixture.story);
        if off {
            set_feature(&story.fixture.vault, target, false);
        }
        story.take_back();
        assert_eq!(story.placements(), before, "off: {off}");
        if off {
            set_feature(&story.fixture.vault, target, true);
        }
        let view = story.fixture.view(story.timeline);
        assert!(view.unallocated.is_empty());
        let planned: Vec<_> = view
            .volumes
            .iter()
            .flat_map(|volume| &volume.planned_scenes)
            .collect();
        assert_eq!(planned.len(), 2);
        assert!(planned.iter().all(|scene| scene.arc_ids == [story.arc]));
    }
}

// Ca 2, 2b: cảnh tác giả đã tự đặt chỗ giữ chỗ đó, kể cả khi chỗ mới lại là Truyện.
#[test]
fn a_scene_placed_by_the_author_keeps_its_place() {
    for back_to_story in [false, true] {
        let story = VolumeScenes::new();
        let other = story.fixture.volume();
        story.shelve();
        story.move_to(story.scenes[1], Some(other));
        if back_to_story {
            story.move_to(story.scenes[1], None);
        }
        story.take_back();
        let expected = (!back_to_story).then_some(other);
        assert_eq!(story.homes(), [Some(story.volume), expected]);
    }
}

// Ca 3: chưa có lệnh đổi `planning_code`, nên dựng bằng SQL. Lệnh gắn cảnh vào bản văn sau này
// báo qua `invalidate_volume_undo_placement`.
#[test]
fn a_scene_no_longer_planned_or_attached_elsewhere_stays() {
    for attached in [false, true] {
        let story = VolumeScenes::new();
        story.shelve();
        let scene = story.scenes[1];
        story
            .fixture
            .vault
            .write(DbFile::Workspace, |tx| {
                if attached {
                    return invalidate_volume_undo_placement(tx, story.fixture.context, scene);
                }
                tx.execute(
                    "UPDATE tl_scenes SET planning_code = 'written' WHERE scene_id = ?1",
                    [scene.as_bytes()],
                )?;
                Ok(())
            })
            .unwrap();
        story.take_back();
        assert_eq!(
            story.homes(),
            [Some(story.volume), None],
            "attached: {attached}"
        );
    }
}

// Ca 4: lượt cất sau chỉ mang cảnh còn ở Quyển lúc đó, không kéo theo cảnh của lượt trước.
#[test]
fn each_round_returns_its_own_scenes() {
    let story = VolumeScenes::new();
    let volume = Some(story.volume);
    story.shelve();
    story.take_back();
    assert_eq!(story.homes(), [volume, volume]);
    story.move_to(story.scenes[1], None);
    story.shelve();
    story.take_back();
    assert_eq!(story.homes(), [volume, None]);
    story.move_to(story.scenes[1], volume);
    story.shelve();
    story.take_back();
    assert_eq!(story.homes(), [volume, volume]);
}

// Ca 4b: hoàn tác lượt khôi phục cũng là một lượt cất, có dấu dời tiếp riêng.
#[test]
fn undoing_a_restore_and_restoring_again_returns_the_scenes() {
    let story = VolumeScenes::new();
    let volume = Some(story.volume);
    let other = story.fixture.volume();
    let before = story.placements();
    story.shelve();
    let first = story.take_back();
    story.put_away_again(first);
    assert_eq!(story.homes(), [None, None]);
    let second = story.take_back();
    assert_eq!(story.placements(), before);

    // Cảnh dời đi sau khi khôi phục không chặn hoàn tác.
    story.move_to(story.scenes[1], Some(other));
    story.put_away_again(second);
    assert_eq!(story.homes(), [None, Some(other)]);
    let third = story.take_back();
    assert_eq!(story.homes(), [volume, Some(other)]);

    story.put_away_again(third);
    story.move_to(story.scenes[0], Some(other));
    story.move_to(story.scenes[0], None);
    story.take_back();
    assert_eq!(story.homes(), [None, Some(other)]);
}

// Ca 5, hồi quy, xanh trên mã cũ: lượt cất trước phiếu này không có dấu, cảnh ở lại Truyện.
#[test]
fn an_archive_from_before_this_change_leaves_scenes_in_the_story() {
    let story = VolumeScenes::new();
    story.shelve();
    story.sql("UPDATE structure_op_items SET after = json_remove(after, '$.moved_again')");
    story.take_back();
    assert_eq!(story.homes(), [None, None]);
}

// Ca 8: gửi lại cùng mã lượt không trả thêm lần nữa.
#[test]
fn repeating_a_restore_returns_scenes_once() {
    let story = VolumeScenes::new();
    let before = story.placements();
    story.shelve();
    let restored = story.take_back();
    assert_eq!(story.placements(), before);
    story.move_to(story.scenes[1], None);
    story.restore_as(restored, HOOKS).unwrap();
    assert_eq!(story.homes(), [Some(story.volume), None]);
    assert_eq!(story.receipts(restored), (1, 1));
}

// Ca 8: lỗi giữa lúc trả cảnh, hoặc ở điểm nối đứng sau, để nguyên Quyển trong Lưu trữ.
#[test]
fn a_failure_while_returning_keeps_the_volume_archived() {
    let story = VolumeScenes::new();
    let before = story.placements();
    story.shelve();
    let restored = OpId::new();
    let error = story
        .restore_as(restored, &[&TimelineVolumeLifecycle, &Fail])
        .unwrap_err();
    assert_eq!(error.code, "db.busy");
    story.sql(
        "CREATE TRIGGER g33_abort_return BEFORE UPDATE OF volume_id ON tl_scenes
         WHEN NEW.volume_id IS NOT NULL
          AND (SELECT COUNT(*) FROM tl_scenes WHERE volume_id = NEW.volume_id) = 1
         BEGIN SELECT RAISE(ABORT, 'P-G33 interrupted while returning scenes'); END;",
    );
    let error = story.restore_as(restored, HOOKS).unwrap_err();
    assert_eq!(
        error.detail.as_deref(),
        Some("P-G33 interrupted while returning scenes")
    );
    assert_eq!(story.homes(), [None, None]);
    assert_eq!(story.lifecycle(), "archived");
    assert_eq!(story.receipts(restored), (0, 0));
    story.sql("DROP TRIGGER g33_abort_return");
    story.restore_as(restored, HOOKS).unwrap();
    assert_eq!(story.placements(), before);
}
