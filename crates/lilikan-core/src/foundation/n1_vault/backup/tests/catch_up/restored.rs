//! Nghiệm thu P-A53 B1: phục hồi có thể lặp lại mốc trong lịch sử khác.
use super::*;
use crate::common::id::StoryId;
use crate::foundation::n1_vault::{
    package::RestoreCodecRegistry,
    rebuild::{
        RestoreIdentity, RestoreRegistration, RestoreRegistry, RestoreVaultRequest,
        VerifiedWorkspace, vault_backup_restore,
    },
};

struct FreshInstall(PathBuf);
impl RestoreRegistry for FreshInstall {
    fn lookup(&self, _: &RestoreIdentity) -> Result<Option<RestoreRegistration>, AppError> {
        Ok(None)
    }
    fn reserve(&self, id: &RestoreIdentity) -> Result<RestoreRegistration, AppError> {
        Ok(RestoreRegistration::Reserved(id.source_vault_id.unwrap()))
    }
    fn publish(&self, w: VerifiedWorkspace<'_>) -> Result<(), AppError> {
        fs::rename(w.directory(), &self.0)?;
        Ok(())
    }
}

#[test]
fn restored_marker() {
    reused_counter(true);
}
#[test]
fn restored_manifest() {
    reused_counter(false);
}

fn reused_counter(marker: bool) {
    let mut f = Fixture::new();
    let b = story(&f, "B", 0);
    let PackageScope::Story(id) = b else {
        unreachable!()
    };
    let first = publish(&f, &auto(&f, b));
    let full = publish(
        &f,
        &BackupRequest {
            policy: BackupPolicy::FullLibrary,
            ..manual(&f.destination, PackageScope::Library)
        },
    );
    if marker {
        lib_story_create(&f.vault, LibStoryCreateReq { op_id: OpId::new() }, 1).unwrap();
        assert_eq!(publish(&f, &auto(&f, b)), first);
    }
    let seq = f.mark();
    if !marker {
        // Tạo thế hệ tại mốc kế sau gói phục hồi, không đổi B.
        lib_story_create(&f.vault, LibStoryCreateReq { op_id: OpId::new() }, 1).unwrap();
        publish(&f, &manual(&f.destination, b));
    }
    let expected = if marker { seq } else { seq + 1 };
    drop(f.vault);
    f.workspace = f._directory.0.join("restored");
    let staging = f._directory.0.join("staging");
    fs::create_dir(&staging).unwrap();
    // Thư mục có gói cũ không nhận kho mới (P-G43); các lượt sao lưu dưới vẫn ghi vào thư mục đó.
    let folder = f._directory.0.join("restored-folder");
    // Phục hồi từ bản chép đứng rời: lượt dựng không thấy nơi sao lưu cũ nên mốc mới được lặp lại (P-G72, ca 6b).
    let package = f._directory.0.join("loose");
    super::super::discovery::copy_tree(&full.package_directory(), &package);
    vault_backup_restore(
        &RestoreVaultRequest {
            job_id: Uuid::new_v4(),
            package_directory: &package,
            vault_folder: &folder,
            staging_root: &staging,
        },
        &RestoreCodecRegistry::default(),
        &FreshInstall(f.workspace.clone()),
    )
    .unwrap();
    f.vault = vault_open_with_clock(
        VaultOpenReq {
            op_id: OpId::new(),
            workspace_directory: f.workspace.to_str().unwrap().into(),
            vault_folder: None,
        },
        f.clock.clone(),
    )
    .unwrap()
    .0;
    let chapter = lib_chapter_create(
        &f.vault,
        LibChapterCreateReq {
            op_id: OpId::new(),
            story_id: StoryId(id),
            context_id: None,
            volume_id: None,
        },
        3,
    )
    .unwrap();
    assert_eq!(f.mark(), expected);
    let state = status(&f, b).state;
    let (next, count) = worker(&f, b);
    let package = open_package(&next.package_directory(), &CodecRegistry::default()).unwrap();
    let found = package
        .records
        .iter()
        .any(|r| r["kind"] == "chapter" && r["id"] == chapter.chapter_id.0.to_string());
    assert_eq!((state, count, found), (BackupState::Pending, 1, true));
    assert_eq!(worker(&f, b), (next, 0));
}
