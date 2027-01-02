//! Phép đo ca 11 của P-G72: phục hồi kho lớn kèm gói mới hơn của từng Truyện.

use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
};

use lilikan_core::{
    common::{clock::SystemClock, error::AppError},
    foundation::{
        n1_vault::{
            backup::{Backup, BackupPolicy, BackupRequest, newer_packages},
            package::{CodecRegistry, PackageScope, RestoreCodecRegistry},
            rebuild::{
                NewerPackages, RestoreIdentity, RestoreRegistration, RestoreRegistry,
                RestoreVaultRequest, RestoredVault, VerifiedWorkspace, vault_backup_restore_latest,
            },
            storage::Vault,
        },
        n3_editor::{EdDocOpenReq, Editor},
    },
};
use uuid::Uuid;

use super::{
    measure::{mark, timed},
    report::{Group, Groups},
    vault::{LargeVault, folder_bytes},
    words::SAVE_MARK,
};

/// Nơi nhận kho vừa dựng, thay cho sổ kho của app.
struct Destination(PathBuf);

impl RestoreRegistry for Destination {
    fn lookup(&self, _: &RestoreIdentity) -> Result<Option<RestoreRegistration>, AppError> {
        Ok(None)
    }

    fn reserve(&self, _: &RestoreIdentity) -> Result<RestoreRegistration, AppError> {
        Ok(RestoreRegistration::Reserved(Uuid::new_v4()))
    }

    fn publish(&self, workspace: VerifiedWorkspace<'_>) -> Result<(), AppError> {
        Ok(fs::rename(workspace.directory(), &self.0)?)
    }
}

/// Đặt lại đỉnh bộ nhớ của tiến trình; chỉ Linux có.
fn reset_peak_memory() {
    let _ = fs::write("/proc/self/clear_refs", "5");
}

fn memory_megabytes(field: &str) -> Option<u64> {
    let status = fs::read_to_string("/proc/self/status").ok()?;
    let line = status.lines().find(|line| line.starts_with(field))?;
    let kilobytes: u64 = line.split_whitespace().nth(1)?.parse().ok()?;
    Some(kilobytes / 1_024)
}

fn back_up(large: &LargeVault, destination: &Path, scope: PackageScope) -> PathBuf {
    let request = BackupRequest {
        destination,
        scope,
        policy: BackupPolicy::CatchUp,
        policy_version: 1,
        config_version: 1,
        tz_offset_min: 0,
        shared_dependencies: None,
        journal_mark: None,
    };
    let clock = SystemClock::default();
    let codecs = CodecRegistry::default();
    Backup::new(large.vault(), &clock)
        .run(Uuid::new_v4(), &request, &codecs, &AtomicBool::new(false))
        .unwrap()
        .package_directory()
}

/// Một lượt phục hồi vào thư mục riêng, kèm đỉnh bộ nhớ của riêng lượt đó.
fn restore(
    large: &LargeVault,
    name: &str,
    library: &Path,
    newer: &[NewerPackages],
) -> (Group, RestoredVault, PathBuf) {
    let root = large.folder().join(name);
    let folder = root.join("files");
    fs::create_dir_all(&folder).unwrap();
    let request = RestoreVaultRequest {
        job_id: Uuid::new_v4(),
        package_directory: library,
        vault_folder: &folder,
        staging_root: &root.join("staging"),
    };
    let workspace = root.join("workspace");
    let destination = Destination(workspace.clone());
    let codecs = RestoreCodecRegistry::default();
    reset_peak_memory();
    let before = memory_megabytes("VmRSS:");
    let (elapsed, restored) =
        timed(|| vault_backup_restore_latest(&request, newer, &codecs, &destination).unwrap());
    let memory = before
        .zip(memory_megabytes("VmHWM:"))
        .map_or("memory unknown".into(), |(before, peak)| {
            format!("peak {peak} MB, {before} MB before")
        });
    let group = Group::new(format!("restore {name}"), vec![elapsed]).note(memory);
    (group, restored, workspace)
}

/// Sao lưu cả kho, sửa một Chương của từng Truyện trừ Truyện đầu rồi sao lưu Truyện đó, sau đó phục
/// hồi ba lượt: không kèm gói nào, kèm mọi gói, và kèm mọi gói khi gói chụp sau cùng bị hỏng.
pub fn later_packages(large: &LargeVault) -> Groups {
    let destination = large.folder().join("later");
    fs::create_dir(&destination).unwrap();
    let library = back_up(large, &destination, PackageScope::Library);
    let mut groups = Groups::default();
    let mut packages = Vec::new();
    let edited = &large.stories[1..];
    for story in edited {
        large.edit(story.target(0), mark);
        let scope = PackageScope::Story(story.story_id.0);
        packages.push(back_up(large, &destination, scope));
    }
    let megabytes = |folder: &Path| folder_bytes(folder) as f64 / 1e6;
    let sizes: Vec<_> = packages.iter().map(|path| megabytes(path)).collect();
    let (elapsed, newer) = timed(|| newer_packages(&library, &SystemClock::default()).unwrap());
    assert_eq!(newer.len(), edited.len());
    groups.push(
        Group::new("find later packages", vec![elapsed]).note(format!(
            "library {:.1} MB, {} later packages {:.1} MB, largest {:.1} MB",
            megabytes(&library),
            sizes.len(),
            sizes.iter().sum::<f64>(),
            sizes.iter().copied().fold(0.0, f64::max),
        )),
    );

    let (group, restored, _) = restore(large, "library only", &library, &[]);
    assert!(restored.merged.is_empty());
    groups.push(group);

    let (group, restored, workspace) = restore(large, "with every later package", &library, &newer);
    assert_eq!(restored.merged.len(), edited.len());
    assert!(restored.skipped.is_empty());
    groups.push(group);
    let editor = Editor::new(Vault::open(&workspace).unwrap());
    for story in edited {
        let opened = editor
            .ed_doc_open(EdDocOpenReq {
                target: story.target(0),
                pane_id: "large-vault".into(),
                is_main_pane: false,
                workspace_key: None,
                continue_writing: false,
            })
            .unwrap();
        assert!(opened.content.to_string().contains(SAVE_MARK));
    }

    // Gói chụp sau cùng đọc sau cùng, nên hỏng ở đó là lượt phải đọc lại nhiều nhất.
    let last = packages.last().unwrap();
    fs::remove_dir_all(last.join("records")).unwrap();
    let (group, restored, _) = restore(large, "with a damaged package", &library, &newer);
    assert_eq!(restored.merged.len(), edited.len() - 1);
    assert_eq!(restored.skipped.len(), 1);
    groups.push(group);
    groups
}
