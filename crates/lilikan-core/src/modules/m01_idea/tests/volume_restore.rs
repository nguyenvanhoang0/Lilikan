//! Nghiệm thu P-G33: lấy lại Quyển thì ý do đúng lượt cất đó dời về lại Quyển.
use super::*;
use crate::{
    common::id::VolumeId,
    foundation::{
        n2_library::{
            LibVolumeCreateReq, LibVolumeDeleteReq, LibVolumeUpdateReq, VaultArchiveReq,
            VaultRestoreReq, VolumeDeleteMode, VolumeLifecycleHook, lib_volume_create,
            lib_volume_delete_with_hooks, lib_volume_update, vault_archive, vault_restore,
        },
        n3_editor::Editor,
    },
};

const HOOKS: &[&dyn VolumeLifecycleHook] = &[&IdeaVolumeLifecycle];

struct Shelf {
    vault: Vault,
    story: StoryId,
    context: ContextId,
    volume: VolumeId,
    ideas: [Uuid; 3],
    _dir: TempDir,
}

impl Shelf {
    fn new() -> Self {
        let (dir, vault, _, story) = fixture();
        let context = vault
            .read(DbFile::Workspace, |db| {
                Ok(root_context(db, story.0)?.unwrap())
            })
            .unwrap();
        let volume = new_volume(&vault, story);
        let ideas = ["Một", "Hai", "Ba"].map(|body| create(&vault, story.0, None, body));
        let shelf = Self {
            vault,
            story,
            context,
            volume,
            ideas,
            _dir: dir,
        };
        for idea in ideas {
            shelf.place(idea, volume);
        }
        shelf
    }

    fn place(&self, idea: Uuid, volume: VolumeId) {
        place_idea_in_volume(&self.vault, OpId::new(), idea, self.context, volume, NOW).unwrap();
    }

    fn shelve(&self, volume: VolumeId) {
        let request = LibVolumeDeleteReq {
            op_id: OpId::new(),
            story_id: self.story,
            volume_id: volume,
            context_id: None,
            mode: Some(VolumeDeleteMode::Archive),
            hide_turns: None,
        };
        lib_volume_delete_with_hooks(&self.vault, request, NOW, HOOKS).unwrap();
    }

    fn take_back(&self) -> OpId {
        let op_id = OpId::new();
        let request = VaultRestoreReq {
            op_id,
            object_id: self.volume.0,
            outside_volume: false,
        };
        for _ in 0..2 {
            vault_restore(&self.vault, request, NOW, HOOKS, &[]).unwrap();
        }
        op_id
    }

    fn homes(&self) -> [Option<VolumeId>; 3] {
        self.ideas
            .map(|idea| idea_volume(&self.vault, idea, self.context).unwrap())
    }
}

// Đặt tên ngay, vì lệnh Thêm Quyển mở lại Quyển trống chưa có tên.
fn new_volume(vault: &Vault, story_id: StoryId) -> VolumeId {
    let op_id = OpId::new();
    let volume_id = lib_volume_create(vault, LibVolumeCreateReq { op_id, story_id }, NOW)
        .unwrap()
        .volume_id;
    let request = LibVolumeUpdateReq {
        op_id: OpId::new(),
        story_id,
        volume_id,
        title: Some("Quyển".into()),
        cover: None,
    };
    lib_volume_update(vault, request, NOW).unwrap();
    volume_id
}

// Ca 1, 2, 2b, 7: ý đã vào Lưu trữ vẫn về Quyển; ý tác giả đã tự đặt chỗ thì giữ chỗ đó.
#[test]
fn ideas_return_unless_the_author_moved_them() {
    let shelf = Shelf::new();
    let [archived, moved, back] = shelf.ideas;
    shelf.shelve(shelf.volume);
    assert_eq!(shelf.homes(), [None; 3]);
    archive_idea(
        &shelf.vault,
        &ArchiveOperation {
            op_id: OpId::new(),
            root_object_id: archived,
            reason: None,
            now: NOW,
        },
    )
    .unwrap();
    // Ý chưa có lệnh gỡ khỏi Quyển: cất Quyển đích là đường duy nhất để ý trở về Truyện.
    let passing = new_volume(&shelf.vault, shelf.story);
    shelf.place(back, passing);
    shelf.shelve(passing);
    let other = new_volume(&shelf.vault, shelf.story);
    shelf.place(moved, other);
    set_quick(&shelf.vault, ScopeTarget::Story(shelf.story), false);
    shelf.take_back();
    assert_eq!(shelf.homes(), [Some(shelf.volume), Some(other), None]);
    assert!(read_idea(&shelf.vault, archived).unwrap().archived);
}

// Ca 4, 4b: ý dời đi không chặn hoàn tác lượt khôi phục, và mỗi lượt trả đúng tập của nó.
#[test]
fn each_round_returns_its_own_ideas() {
    let shelf = Shelf::new();
    let volume = Some(shelf.volume);
    shelf.shelve(shelf.volume);
    let restored = shelf.take_back();
    assert_eq!(shelf.homes(), [volume; 3]);
    let other = new_volume(&shelf.vault, shelf.story);
    shelf.place(shelf.ideas[2], other);
    let request = VaultArchiveReq {
        op_id: OpId::new(),
        object_id: shelf.volume.0,
        undo_of_op_id: Some(restored),
        hide_turns: None,
    };
    let editor = Editor::new(shelf.vault.clone());
    vault_archive(&shelf.vault, &editor, request, NOW, HOOKS, &[]).unwrap();
    assert_eq!(shelf.homes(), [None, None, Some(other)]);
    shelf.take_back();
    assert_eq!(shelf.homes(), [volume, volume, Some(other)]);
    shelf.shelve(shelf.volume);
    shelf.take_back();
    assert_eq!(shelf.homes(), [volume, volume, Some(other)]);
}
