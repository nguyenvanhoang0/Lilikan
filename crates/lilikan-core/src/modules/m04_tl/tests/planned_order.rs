//! Nghiệm thu P-G89 ở Timeline: thứ tự cảnh dự kiến khi Quyển rời đi, và công tắc của cảnh đã viết.
use rusqlite::params;

use super::super::parts;
use super::reader::save_paragraphs;
use super::*;
use crate::{
    common::error::AppError,
    foundation::{
        n1_vault::archive::{ArchiveOperation, archive},
        n2_library::{
            LibVolumeDeleteReq, MoveChapters, MoveVolume, VaultRestoreReq, VolumeDeleteMode,
            VolumeLifecycleHook, lib_volume_delete_with_hooks, move_chapters, narrative_stamp,
            undo_volume_delete, vault_restore,
        },
        n3_editor::anchor::{AnchorRange, Boundary},
    },
};

const HOOKS: &[&dyn VolumeLifecycleHook] = &[&TimelineVolumeLifecycle];

/// Hai cảnh «Chưa phân bổ» và hai cảnh của Quyển 2, cùng dãy khóa như mục Mục tiêu.
struct Shelf {
    f: Fixture,
    key: TimelineKey,
    volume: VolumeId,
    waiting: [Uuid; 2],
    inside: [Uuid; 2],
}

impl Shelf {
    fn new() -> Self {
        let f = Fixture::new();
        let key = f.timeline();
        let volume = f.volume();
        let waiting = ["Chờ 1", "Chờ 2"].map(|title| f.scene(key, title));
        let inside = ["Quyển 1", "Quyển 2"].map(|title| f.scene_in(key, title, volume));
        Self {
            f,
            key,
            volume,
            waiting,
            inside,
        }
    }

    /// Xóa hẳn Quyển, hoặc cất Quyển khi `archive`.
    fn leave(&self, archive: bool) -> OpId {
        let op_id = OpId::new();
        if archive {
            self.f.chapter(Some(self.volume));
        }
        let req = LibVolumeDeleteReq {
            op_id,
            story_id: self.f.story,
            volume_id: self.volume,
            context_id: Some(self.f.context),
            mode: archive.then_some(VolumeDeleteMode::Archive),
            hide_turns: None,
        };
        let result = lib_volume_delete_with_hooks(&self.f.vault, req, NOW, HOOKS).unwrap();
        assert_eq!(result.archived, archive);
        op_id
    }

    fn take_back(&self, archive: bool, left: OpId) {
        let (vault, op_id) = (&self.f.vault, OpId::new());
        if archive {
            let request = VaultRestoreReq {
                op_id,
                object_id: self.volume.0,
                outside_volume: false,
            };
            vault_restore(vault, request, NOW, HOOKS, &[]).unwrap();
        } else {
            undo_volume_delete(vault, op_id, left, NOW, HOOKS).unwrap();
        }
    }

    fn waiting(&self) -> Vec<Uuid> {
        scene_ids(&self.f.view(self.key).unallocated)
    }

    fn inside(&self) -> Vec<Uuid> {
        let volumes = self.f.view(self.key).volumes;
        let volume = volumes.iter().find(|v| v.volume_id == self.volume);
        scene_ids(&volume.unwrap().planned_scenes)
    }

    fn put_before(&self, scene: Uuid, before: Uuid) -> Result<(), AppError> {
        let position = ScenePosition {
            volume_id: None,
            before_scene_id: Some(before),
        };
        move_scene(&self.f.vault, self.f.context, scene, position)
    }

    /// Kho trước phiếu này: Quyển rời đi mà cảnh giữ khóa cũ.
    fn tie_keys(&self) {
        let [a, b] = self.waiting;
        let [c, d] = self.inside;
        self.f.run(|tx| {
            for (scene, key, created) in [(a, "O", 1), (c, "O", 2), (b, "g", 3), (d, "g", 4)] {
                tx.execute(
                    "UPDATE tl_scenes SET volume_id = NULL, plan_sort_key = ?2, created_utc_ms = ?3
                     WHERE scene_id = ?1",
                    params![scene.as_bytes(), key, created],
                )
                .unwrap();
            }
        });
    }
}

// Ca 1: bốn cảnh nằm nối nhau, và chèn được vào giữa hai cảnh nào cũng được.
#[test]
fn scenes_of_a_leaving_volume_queue_after_the_waiting_ones() {
    for archive in [false, true] {
        let s = Shelf::new();
        s.leave(archive);
        let [a, b] = s.waiting;
        let [c, d] = s.inside;
        assert_eq!(s.waiting(), [a, b, c, d], "archive: {archive}");
        s.put_before(d, b).unwrap();
        assert_eq!(s.waiting(), [a, d, b, c], "archive: {archive}");
        s.put_before(b, d).unwrap();
        assert_eq!(s.waiting(), [a, b, d, c], "archive: {archive}");
    }
}

// Ca 1: nhiều Quyển rời đi lần lượt, khóa vẫn ngắn.
#[test]
fn leaving_volumes_queue_in_the_order_they_left_with_short_keys() {
    let f = Fixture::new();
    let key = f.timeline();
    let mut expected = vec![];
    for _ in 0..4 {
        let volume = f.volume();
        let scenes: Vec<_> = (0..40)
            .map(|_| f.scene_in(key, "Dự kiến", volume))
            .collect();
        let req = LibVolumeDeleteReq {
            op_id: OpId::new(),
            story_id: f.story,
            volume_id: volume,
            context_id: Some(f.context),
            mode: None,
            hide_turns: None,
        };
        lib_volume_delete_with_hooks(&f.vault, req, NOW, HOOKS).unwrap();
        expected.extend(scenes);
    }
    let waiting = f.view(key).unallocated;
    assert!(scene_ids(&waiting) == expected, "scenes changed order");
    let longest = waiting.iter().map(|scene| scene.plan_sort_key.len()).max();
    assert!(longest.unwrap() < 20, "{longest:?}");
}

// Ca 2: kho đã có khóa trùng; cảnh ở Lưu trữ giữ chỗ tương đối.
#[test]
fn inserting_between_tied_scenes_renews_the_group() {
    let s = Shelf::new();
    s.tie_keys();
    let [a, b] = s.waiting;
    let [c, d] = s.inside;
    assert_eq!(s.waiting(), [a, c, b, d]);
    archive_scene(&s.f.vault, s.f.context, b, OpId::new(), NOW).unwrap();
    s.put_before(d, c).unwrap();
    assert_eq!(s.waiting(), [a, d, c]);
    restore_scene(&s.f.vault, s.f.context, b, OpId::new(), NOW).unwrap();
    assert_eq!(s.waiting(), [a, d, c, b]);
}

// Ca 2, ngắt giữa lượt ghi: cấp lại khóa và chèn cùng thành hoặc cùng không.
#[test]
fn interrupting_a_renewal_keeps_every_old_key() {
    let s = Shelf::new();
    s.tie_keys();
    let [_, b] = s.waiting;
    let [c, d] = s.inside;
    let before = s.f.view(s.key);
    // Chỉ ngắt khi đã có cảnh khác nhận khóa mới.
    s.f.run(|tx| {
        tx.execute_batch(
            "CREATE TRIGGER g89_abort BEFORE UPDATE OF plan_sort_key ON tl_scenes
             WHEN (SELECT count(*) FROM tl_scenes WHERE plan_sort_key NOT IN ('O', 'g')) >= 2
             BEGIN SELECT RAISE(ABORT, 'P-G89 interrupted'); END;",
        )
        .unwrap();
    });
    let error = s.put_before(d, c).unwrap_err();
    assert_eq!(error.detail.as_deref(), Some("P-G89 interrupted"));
    assert_eq!(s.f.view(s.key), before);
    s.f.run(|tx| tx.execute_batch("DROP TRIGGER g89_abort").unwrap());
    s.put_before(d, c).unwrap();
    assert_eq!(s.waiting(), [s.waiting[0], d, c, b]);
}

// Ca 3, hồi quy, xanh trên mã cũ: cả nhóm về đúng thứ tự trong Quyển.
#[test]
fn returning_scenes_keep_their_order_in_the_volume() {
    for archive in [false, true] {
        let s = Shelf::new();
        let left = s.leave(archive);
        s.take_back(archive, left);
        assert_eq!(s.inside(), s.inside, "archive: {archive}");
        assert_eq!(s.waiting(), s.waiting, "archive: {archive}");
    }
}

// Ca 3b: xếp lại ở «Chưa phân bổ» không làm cảnh mất chỗ về, dù ở đó có sẵn cảnh khác hay không.
#[test]
fn reordered_scenes_return_in_the_order_last_seen() {
    for (archive, alone) in [(false, true), (true, true), (false, false), (true, false)] {
        let s = Shelf::new();
        let [c, d] = s.inside;
        let mut waiting = s.waiting.to_vec();
        if alone {
            let position = ScenePosition {
                volume_id: Some(s.f.volume()),
                before_scene_id: None,
            };
            for scene in waiting.drain(..) {
                move_scene(&s.f.vault, s.f.context, scene, position).unwrap();
            }
        }
        let left = s.leave(archive);
        s.put_before(d, c).unwrap();
        s.take_back(archive, left);
        assert_eq!(s.inside(), [d, c], "archive: {archive}, alone: {alone}");
        assert_eq!(s.waiting(), waiting, "archive: {archive}, alone: {alone}");
    }
}

/// Chương có ba cảnh đã viết, hai Quyển và một cảnh dự kiến ở mỗi Quyển.
struct Moved {
    f: Fixture,
    volumes: [VolumeId; 2],
    chapter: ChapterId,
    written: [Uuid; 3],
    planned: [Uuid; 2],
}

impl Moved {
    fn new() -> Self {
        let f = Fixture::new();
        let key = f.timeline();
        let volumes = [f.volume(), f.volume()];
        // Chương giữ chỗ để hai Quyển không thành Quyển trống khi dời Chương đi.
        for volume in volumes {
            f.chapter(Some(volume));
        }
        let chapter = f.chapter(Some(volumes[0]));
        let target = f.prose(chapter);
        let paragraphs = [
            ("p1", "Hạnh gặp ông lái đò."),
            ("p2", "Hạnh lên cầu."),
            ("p3", "Gió."),
        ];
        let revision_id = save_paragraphs(&f, target, &paragraphs);
        let written = ["p1", "p2", "p3"].map(|paragraph| {
            let boundary = |offset| Boundary {
                paragraph_id: paragraph.into(),
                offset,
            };
            let range = AnchorRange {
                revision_id,
                start: boundary(0),
                end: boundary(3),
            };
            let op = OpId::new();
            let name = "Tuyến kể";
            let (vault, context) = (&f.vault, f.context);
            create_scene_from_text(
                vault,
                context,
                op,
                name,
                fields(paragraph),
                target,
                range,
                NOW,
            )
            .unwrap()
        });
        let planned = volumes.map(|volume| f.scene_in(key, "Dự kiến", volume));
        Self {
            f,
            volumes,
            chapter,
            written,
            planned,
        }
    }

    fn move_to(&self, volume: MoveVolume) {
        let f = &self.f;
        let stamp = f
            .vault
            .read(DbFile::Workspace, |db| narrative_stamp(db, f.context))
            .unwrap();
        let req = MoveChapters {
            op_id: OpId::new(),
            story_id: f.story,
            context_id: f.context,
            stamp,
            volume,
            moves: vec![(self.chapter, None)],
        };
        move_chapters(&f.vault, req, NOW, &[]).unwrap();
    }

    fn switch(&self, volume: usize, on: bool) {
        set_feature(&self.f.vault, ScopeTarget::Volume(self.volumes[volume]), on);
    }

    /// Mã lỗi của ba thao tác trên một cảnh: sửa, thêm phần, cất rồi lấy lại.
    fn edits(&self, scene: Uuid) -> [Option<String>; 3] {
        let (vault, context) = (&self.f.vault, self.f.context);
        let code = |result: Result<(), AppError>| result.err().map(|error| error.code);
        let update = update_scene(vault, context, scene, fields("Đổi tên"));
        let part = vault.write(DbFile::Workspace, |tx| {
            parts::append(tx, context, scene, Some("Thêm"), None, NOW)
        });
        let shelved = archive_scene(vault, context, scene, OpId::new(), NOW)
            .and_then(|()| restore_scene(vault, context, scene, OpId::new(), NOW));
        [code(update), code(part.map(|_| ())), code(shelved)]
    }
}

const OFF: &str = "module.off";

// Ca 9: cảnh đã viết theo công tắc của Quyển đang chứa Chương, cảnh dự kiến theo nhóm của nó.
#[test]
fn a_written_scene_follows_the_volume_that_holds_its_chapter() {
    for (from_on, to_on) in [(false, true), (true, false)] {
        let m = Moved::new();
        m.move_to(MoveVolume::Existing(m.volumes[1]));
        m.switch(0, from_on);
        m.switch(1, to_on);
        let expected = |on: bool| [(); 3].map(|()| (!on).then(|| OFF.to_owned()));
        for scene in m.written {
            assert_eq!(m.edits(scene), expected(to_on), "written, {to_on}");
        }
        assert_eq!(m.edits(m.planned[0]), expected(from_on));
        assert_eq!(m.edits(m.planned[1]), expected(to_on));
    }
}

// Ca 9, kề bên: cảnh cất khi công tắc bật thì không lấy lại được lúc nơi mới đang tắt, và ngược lại.
#[test]
fn restoring_a_written_scene_asks_the_new_volume() {
    let m = Moved::new();
    let (vault, context, scene) = (&m.f.vault, m.f.context, m.written[1]);
    archive_scene(vault, context, scene, OpId::new(), NOW).unwrap();
    let op = OpId::new();
    m.move_to(MoveVolume::Existing(m.volumes[1]));
    m.switch(1, false);
    let refused = restore_scene(vault, context, scene, op, NOW).unwrap_err();
    assert_eq!(refused.code, OFF);
    m.switch(1, true);
    m.switch(0, false);
    restore_scene(vault, context, scene, op, NOW).unwrap();
}

// Ca 9, kề bên: ngoài Quyển thì theo Truyện; Chương hay Quyển ở Lưu trữ không làm hỏng thao tác.
#[test]
fn a_written_scene_outside_an_open_volume_follows_the_story() {
    let m = Moved::new();
    let story = ScopeTarget::Story(m.f.story);
    m.move_to(MoveVolume::None);
    m.switch(0, false);
    assert_eq!(m.edits(m.written[0]), [None, None, None]);
    set_feature(&m.f.vault, story, false);
    m.switch(0, true);
    assert_eq!(m.edits(m.written[0])[0].as_deref(), Some(OFF));

    let m = Moved::new();
    m.move_to(MoveVolume::Existing(m.volumes[1]));
    m.switch(0, false);
    for archived in [m.chapter.0, m.volumes[1].0] {
        m.f.run(|tx| {
            let request = ArchiveOperation {
                op_id: OpId::new(),
                root_object_id: archived,
                reason: None,
                now: NOW,
            };
            archive(tx, &request, &[]).unwrap();
        });
        assert_eq!(m.edits(m.written[2]), [None, None, None]);
    }
}
