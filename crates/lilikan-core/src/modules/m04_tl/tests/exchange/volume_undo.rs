//! Nghiệm thu P-F77 ca 5: nhập gói dời cảnh sang Quyển khác thì «Lấy lại cả Quyển» không dùng chỗ cũ.
use super::*;
use crate::foundation::n2_library::{
    LibVolumeDeleteReq, VaultRestoreReq, VolumeDeleteMode, VolumeLifecycleHook,
    lib_volume_delete_with_hooks, vault_restore,
};

const HOOKS: &[&dyn VolumeLifecycleHook] = &[&TimelineVolumeLifecycle];

struct Shelf {
    case: Case,
    volume: VolumeId,
}
impl Shelf {
    fn new() -> Self {
        let case = Case::new();
        let volume = case.f.volume();
        Self { case, volume }
    }
    fn place(&self, volume_id: Option<VolumeId>) {
        move_scene(
            &self.case.f.vault,
            self.case.f.context,
            self.case.scene,
            ScenePosition {
                volume_id,
                before_scene_id: None,
            },
        )
        .unwrap();
    }
    fn shelve(&self) {
        let req = LibVolumeDeleteReq {
            op_id: OpId::new(),
            story_id: self.case.f.story,
            volume_id: self.volume,
            context_id: Some(self.case.f.context),
            mode: Some(VolumeDeleteMode::Archive),
            hide_turns: None,
        };
        lib_volume_delete_with_hooks(&self.case.f.vault, req, NOW, HOOKS).unwrap();
        assert_eq!(self.home(), None);
    }
    fn take_back(&self) {
        let req = VaultRestoreReq {
            op_id: OpId::new(),
            object_id: self.volume.0,
            outside_volume: false,
        };
        vault_restore(&self.case.f.vault, req, NOW, HOOKS, &[]).unwrap();
    }
    fn home(&self) -> Option<VolumeId> {
        self.case.write(|tx| {
            Ok(tx
                .query_row(
                    "SELECT volume_id FROM tl_scenes WHERE scene_id=?1",
                    [self.case.scene.as_bytes()],
                    |r| r.get::<_, Option<[u8; 16]>>(0),
                )?
                .map(VolumeId::from_bytes))
        })
    }
    /// Nhập gói, lấy bản gói của cảnh, giữ Quyển ở máy.
    fn import_scene(&self, package: &Path) {
        import(
            &self.case.f.vault,
            package,
            &[
                (self.case.scene, ImportDecision::TakeIncoming),
                (self.volume.0, ImportDecision::KeepLocal),
            ],
        );
    }
}

#[test]
fn an_import_that_moves_the_scene_retires_its_old_volume() {
    let shelf = Shelf::new();
    let other = shelf.case.f.volume();
    shelf.place(Some(other));
    let package = shelf.case.package();
    shelf.place(Some(shelf.volume));
    shelf.shelve();
    shelf.import_scene(&package);
    assert_eq!(shelf.home(), Some(other));
    shelf.place(None);
    shelf.take_back();
    assert_eq!(shelf.home(), None);
}

// Hồi quy, xanh trên mã cũ: gói chỉ đổi tên cảnh thì Quyển vẫn lấy lại đủ cảnh.
#[test]
fn an_import_that_keeps_the_volume_leaves_the_undo_alone() {
    let shelf = Shelf::new();
    shelf.place(Some(shelf.volume));
    shelf.shelve();
    let package = shelf.case.package();
    shelf.case.write(|tx| {
        tx.execute("UPDATE tl_scenes SET title='Tên ở máy'", [])?;
        Ok(())
    });
    shelf.import_scene(&package);
    assert_eq!(
        count(
            &shelf.case.f.vault,
            "SELECT count(*) FROM tl_scenes WHERE title='Tên ở máy'"
        ),
        0
    );
    shelf.take_back();
    assert_eq!(shelf.home(), Some(shelf.volume));
}
