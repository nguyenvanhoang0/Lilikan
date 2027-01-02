//! Ca 3–4 P-A17 qua sổ thật, dừng đúng biên lõi trao bản đã đọc kiểm cho adapter.

use lilikan_core::foundation::n1_vault::{
    opening::{VaultOpenReq, vault_open},
    package::{
        CaptureRequest, CodecRegistry, HistoryPolicy, PackageScope, RestoreCodecRegistry,
        capture_package,
    },
    rebuild::{
        NewerPackages, RestoreVaultRequest, vault_backup_restore, vault_backup_restore_latest,
    },
};

use super::*;

struct InterruptPublish<'a> {
    registry: RegistryRestore<'a>,
    after_commit: bool,
    tripped: std::cell::Cell<bool>,
}

impl RestoreRegistry for InterruptPublish<'_> {
    fn damaged_folder(
        &self,
        job_id: Uuid,
        folder: &Path,
        source: Option<Uuid>,
    ) -> Result<Option<PathBuf>, AppError> {
        self.registry.damaged_folder(job_id, folder, source)
    }

    fn lookup(&self, identity: &RestoreIdentity) -> Result<Option<RestoreRegistration>, AppError> {
        self.registry.lookup(identity)
    }

    fn reserve(&self, identity: &RestoreIdentity) -> Result<RestoreRegistration, AppError> {
        self.registry.reserve(identity)
    }

    fn publish(&self, workspace: VerifiedWorkspace<'_>) -> Result<(), AppError> {
        if self.after_commit {
            self.registry.publish(workspace)?;
        }
        self.tripped.set(true);
        Err(AppError::new("internal.bug").with_detail("Interrupted at publish"))
    }
}

// Ca 8 P-G72: ngắt lúc đang dựng, hay sau khi kho đã vào sổ, khi có gói Truyện mới hơn.
#[test]
fn an_interrupted_restore_with_later_packages_ends_with_one_vault() {
    use lilikan_core::foundation::n2_library::{LibStoryCreateReq, lib_story_create};

    for after_commit in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let [data, directory, source_folder, packages] =
            ["data", "vault-folder", "source", "packages"].map(|name| root.path().join(name));
        for folder in [&directory, &source_folder, &packages] {
            fs::create_dir(folder).unwrap();
        }
        let (vault, _) = vault_open(VaultOpenReq {
            op_id: lilikan_core::common::id::OpId::new(),
            workspace_directory: utf8(&root.path().join("source-workspace")).unwrap(),
            vault_folder: Some(utf8(&source_folder).unwrap()),
        })
        .unwrap();
        let capture = |scope| {
            let request = CaptureRequest {
                destination: &packages,
                job_id: Uuid::new_v4(),
                scope,
                history: HistoryPolicy::Full,
                policy_version: 1,
                config_version: 1,
            };
            let codecs = CodecRegistry::default();
            capture_package(&vault, &request, &codecs, || false)
                .unwrap()
                .directory
        };
        let library = capture(PackageScope::Library);
        let op_id = lilikan_core::common::id::OpId::new();
        let story = lib_story_create(&vault, LibStoryCreateReq { op_id }, 2)
            .unwrap()
            .story_id;
        let scope = PackageScope::Story(story.0);
        let newer = [NewerPackages {
            scope,
            generations: vec![capture(scope)],
        }];

        let registry = RegistryRestore(&data);
        let staging = registry.staging_root();
        let job_id = Uuid::new_v4();
        let request = RestoreVaultRequest {
            job_id,
            package_directory: &library,
            vault_folder: &directory,
            staging_root: &staging,
        };
        let interrupt = InterruptPublish {
            registry,
            after_commit,
            tripped: std::cell::Cell::new(false),
        };
        let codecs = RestoreCodecRegistry::default();
        vault_backup_restore_latest(&request, &newer, &codecs, &interrupt).unwrap_err();
        assert!(interrupt.tripped.get());
        let vaults = |data| Registry::peek(data).unwrap().file.vaults.len();
        assert_eq!(vaults(&data), usize::from(after_commit));
        if !after_commit {
            // Tệp dựng dở còn lại khi app bị tắt ngang: lượt sau dựng lại từ đầu.
            fs::write(
                staging.join(job_id.to_string()).join("workspace.sqlite3"),
                "x",
            )
            .unwrap();
        }

        let registry = RegistryRestore(&data);
        vault_backup_restore_latest(&request, &newer, &codecs, &registry).unwrap();
        assert_eq!(vaults(&data), 1);
        let job = registry.registered_job(job_id).unwrap().unwrap();
        assert_eq!(job.later.merged.len(), 1);
        assert!(job.later.skipped.is_empty());
        let restored = Vault::open(registry.workspace(job.vault_id)).unwrap();
        let clock = SystemClock::default();
        Backup::new(&restored, &clock).scope_title(scope).unwrap();
        assert!(!staging.join(job_id.to_string()).exists());
    }
}

#[test]
fn retry_across_publish_boundaries_keeps_one_id() {
    // Nghiệm thu P-B24: sau khi mở sổ lại, thử cùng gói và đích, sau đó đổi gói.
    let fixtures =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/phat-trien/hop-dong/mau-bo-tep");
    for after_commit in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let data = root.path().join("data");
        let directory = root.path().join("vault-folder");
        let source_folder = root.path().join("source");
        fs::create_dir(&directory).unwrap();
        fs::create_dir(&source_folder).unwrap();
        let workspace = root.path().join("source-workspace");
        crate::tests::template::seed(&workspace);
        let (vault, _) = vault_open(VaultOpenReq {
            op_id: lilikan_core::common::id::OpId::new(),
            workspace_directory: utf8(&workspace).unwrap(),
            vault_folder: Some(utf8(&source_folder).unwrap()),
        })
        .unwrap();
        let registry = RegistryRestore(&data);
        let job_id = Uuid::new_v4();
        let package = capture_package(
            &vault,
            &CaptureRequest {
                destination: &source_folder,
                job_id,
                scope: PackageScope::Library,
                history: HistoryPolicy::Full,
                policy_version: 1,
                config_version: 1,
            },
            &CodecRegistry::default(),
            || false,
        )
        .unwrap();
        let staging = registry.staging_root();
        let mut request = RestoreVaultRequest {
            job_id,
            package_directory: &package.directory,
            vault_folder: &directory,
            staging_root: &staging,
        };
        let interrupt = InterruptPublish {
            registry,
            after_commit,
            tripped: std::cell::Cell::new(false),
        };
        let codecs = RestoreCodecRegistry::default();
        let failed = vault_backup_restore(&request, &codecs, &interrupt).unwrap_err();
        assert_eq!(failed.detail.as_deref(), Some("Interrupted at publish"));
        assert!(interrupt.tripped.get());

        let reopened = RegistryRestore(&data);
        let before_retry = reopened.registered_job(job_id).unwrap().unwrap();
        assert_eq!(before_retry.vault_folder.is_some(), after_commit);
        assert_eq!(
            Registry::peek(&data).unwrap().file.vaults.len(),
            usize::from(after_commit)
        );

        let restored = vault_backup_restore(&request, &codecs, &reopened).unwrap();
        assert_eq!(restored.vault_id, before_retry.vault_id);
        let changed_package = fixtures.join("goi-hai-lo");
        let changed_folder = root.path().join("different-vault-folder");
        fs::create_dir(&changed_folder).unwrap();
        let book_path = data.join("vaults.json");
        let workspace_path = reopened
            .workspace(restored.vault_id)
            .join("workspace.sqlite3");
        let book_bytes = fs::read(&book_path).unwrap();
        let workspace_bytes = fs::read(&workspace_path).unwrap();
        for (candidate_package, candidate_folder) in [
            (changed_package.as_path(), directory.as_path()),
            (package.directory.as_path(), changed_folder.as_path()),
        ] {
            request.package_directory = candidate_package;
            request.vault_folder = candidate_folder;
            assert_eq!(
                vault_backup_restore(&request, &codecs, &reopened)
                    .unwrap_err()
                    .code,
                "conflict.state"
            );
            assert!(
                fs::read(&book_path).unwrap() == book_bytes,
                "Restore changed the registry"
            );
            assert!(
                fs::read(&workspace_path).unwrap() == workspace_bytes,
                "Restore changed the Workspace"
            );
        }
        let book = Registry::peek(&data).unwrap();
        assert_eq!(book.file.vaults.len(), 1);
        assert_eq!(book.file.vaults[0].open_seq, 0);
        assert_eq!(
            fs::read_dir(data.join(VAULTS_DIRECTORY)).unwrap().count(),
            1
        );
    }
}

// Nghiệm thu P-G16 Phần 2 ca 6: gói Toàn Thư viện giữ ID kho, nên bản làm việc cũ còn nằm ở đó, kèm chỉ mục
// và mốc của nó, thì được cất riêng chứ không trộn vào kho mới (từ P-C47; trước đó lượt phục hồi dừng).
#[test]
fn a_leftover_workspace_with_the_same_id_is_set_aside() {
    let root = tempfile::tempdir().unwrap();
    let data = root.path().join("data");
    let [directory, source_folder] = ["vault-folder", "source"].map(|name| {
        let path = root.path().join(name);
        fs::create_dir(&path).unwrap();
        path
    });
    let workspace = root.path().join("source-workspace");
    crate::tests::template::seed(&workspace);
    let (vault, opened) = vault_open(VaultOpenReq {
        op_id: lilikan_core::common::id::OpId::new(),
        workspace_directory: utf8(&workspace).unwrap(),
        vault_folder: Some(utf8(&source_folder).unwrap()),
    })
    .unwrap();
    let job_id = Uuid::new_v4();
    let package = capture_package(
        &vault,
        &CaptureRequest {
            destination: &source_folder,
            job_id,
            scope: PackageScope::Library,
            history: HistoryPolicy::Full,
            policy_version: 1,
            config_version: 1,
        },
        &CodecRegistry::default(),
        || false,
    )
    .unwrap();
    let registry = RegistryRestore(&data);
    let leftover = registry.workspace(opened.vault_id.unwrap());
    fs::create_dir_all(&leftover).unwrap();
    fs::write(leftover.join("index.sqlite3"), "old index").unwrap();
    let staging = registry.staging_root();
    let request = RestoreVaultRequest {
        job_id,
        package_directory: &package.directory,
        vault_folder: &directory,
        staging_root: &staging,
    };
    vault_backup_restore(&request, &RestoreCodecRegistry::default(), &registry).unwrap();
    assert_ne!(
        fs::read(leftover.join("index.sqlite3")).ok().as_deref(),
        Some(b"old index".as_slice())
    );
    let job = registry.registered_job(job_id).unwrap().unwrap();
    let kept = replaced::kept_directory(&data, job.vault_id, &job.replacement.unwrap().kept);
    assert_eq!(fs::read(kept.join("index.sqlite3")).unwrap(), b"old index");
    assert_eq!(Registry::peek(&data).unwrap().file.vaults.len(), 1);
}

/// Một kho đã đăng ký có gói Toàn Thư viện, rồi bản làm việc bị ghi đè.
struct Damaged {
    root: tempfile::TempDir,
    folder: PathBuf,
    package: PathBuf,
    vault_id: Uuid,
}

const WRECKED: [u8; 8192] = [0xA5; 8192];

impl Damaged {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let base = root.path().canonicalize().unwrap();
        let folder = base.join("Truyện của tôi");
        let snapshots = base.join("snapshots");
        fs::create_dir(&folder).unwrap();
        fs::create_dir(&snapshots).unwrap();
        let key = utf8(&folder).unwrap();
        let entry = Registry::lock(&base.join("data"))
            .unwrap()
            .create(key.clone(), key, lilikan_core::common::id::OpId::new())
            .unwrap();
        let workspace = entry.workspace_directory(&base.join("data"));
        let vault = Vault::open(&workspace).unwrap();
        let package = capture_package(
            &vault,
            &CaptureRequest {
                destination: &snapshots,
                job_id: Uuid::new_v4(),
                scope: PackageScope::Library,
                history: HistoryPolicy::Full,
                policy_version: 1,
                config_version: 1,
            },
            &CodecRegistry::default(),
            || false,
        )
        .unwrap()
        .directory;
        drop(vault);
        fs::write(workspace.join("workspace.sqlite3"), WRECKED).unwrap();
        Self {
            root,
            folder,
            package,
            vault_id: entry.vault_id,
        }
    }

    fn data(&self) -> PathBuf {
        self.root.path().canonicalize().unwrap().join("data")
    }

    fn workspace(&self) -> PathBuf {
        RegistryRestore(&self.data()).workspace(self.vault_id)
    }

    fn lose_registry(&self) {
        for name in ["vaults.json", "vaults.json.bak"] {
            fs::write(self.data().join(name), b"").unwrap();
        }
    }

    fn restore(&self, job_id: Uuid) -> Result<(), AppError> {
        let data = self.data();
        let registry = RegistryRestore(&data);
        vault_backup_restore(
            &RestoreVaultRequest {
                job_id,
                package_directory: &self.package,
                vault_folder: &self.folder,
                staging_root: &registry.staging_root(),
            },
            &RestoreCodecRegistry::default(),
            &registry,
        )
        .map(|_| ())
    }

    fn is_wrecked(&self, workspace: &Path) -> bool {
        fs::read(workspace.join("workspace.sqlite3")).is_ok_and(|bytes| bytes == WRECKED)
    }

    fn kept(&self) -> Vec<PathBuf> {
        fs::read_dir(
            self.data()
                .join("vaults.replaced")
                .join(self.vault_id.to_string()),
        )
        .map(|entries| entries.map(|entry| entry.unwrap().path()).collect())
        .unwrap_or_default()
    }

    fn staged(&self) -> usize {
        fs::read_dir(RegistryRestore(&self.data()).staging_root())
            .unwrap()
            .filter(|entry| entry.as_ref().unwrap().path().is_dir())
            .count()
    }
}

// P-G11 ca 5, bất biến 3: ngắt sau từng bước thay kho, lần khóa sổ kế tiếp làm nốt thành kho mới, kể cả khi sổ từng mất
// mục của kho (P-C47).
#[test]
fn an_interrupted_replacement_is_finished_on_the_next_start() {
    for (step, registered) in [
        (ReplaceStep::Verified, true),
        (ReplaceStep::OldKept, true),
        (ReplaceStep::Placed, true),
        (ReplaceStep::Verified, false),
        (ReplaceStep::OldKept, false),
        (ReplaceStep::Placed, false),
    ] {
        let desk = Damaged::new();
        if !registered {
            desk.lose_registry();
        }
        let job = Uuid::new_v4();
        CRASH_AFTER.with(|crash| crash.set(Some(step)));
        assert_eq!(desk.restore(job).unwrap_err().code, "internal.bug");
        assert_eq!(CRASH_AFTER.with(std::cell::Cell::get), None, "{step:?}");
        // Chưa làm nốt thì chưa cho mở: thư mục có thể đang trống.
        let registry = Registry::peek(&desk.data()).unwrap();
        let refused = registry.check_not_replacing(desk.vault_id, |_| false);
        assert_eq!(refused.unwrap_err().code, "vault.locked", "{step:?}");
        drop(registry);

        let registry = Registry::lock(&desk.data()).unwrap();
        registry
            .check_not_replacing(desk.vault_id, |_| false)
            .unwrap();
        assert_eq!(registry.file.vaults.len(), 1);
        drop(registry);
        assert!(
            Vault::is_usable(&desk.workspace(), desk.vault_id),
            "{step:?}"
        );
        assert!(!desk.is_wrecked(&desk.workspace()));
        let [kept] = desk.kept().try_into().unwrap();
        assert!(desk.is_wrecked(&kept), "{step:?}");
        // Gửi lại đúng lượt đó nhận ra kết quả cũ.
        desk.restore(job).unwrap();
        assert_eq!(desk.kept().len(), 1);
    }
}

// P-G11 ca 5: ngắt lúc đang dựng thì chưa có gì bị dời; lượt sau bỏ phần dành chỗ rồi dựng lại được.
#[test]
fn an_interrupted_build_leaves_the_old_workspace_alone() {
    let desk = Damaged::new();
    let data = desk.data();
    let registry = RegistryRestore(&data);
    let staging = registry.staging_root();
    let interrupt = InterruptPublish {
        registry: RegistryRestore(&data),
        after_commit: false,
        tripped: std::cell::Cell::new(false),
    };
    vault_backup_restore(
        &RestoreVaultRequest {
            job_id: Uuid::new_v4(),
            package_directory: &desk.package,
            vault_folder: &desk.folder,
            staging_root: &staging,
        },
        &RestoreCodecRegistry::default(),
        &interrupt,
    )
    .unwrap_err();
    assert!(interrupt.tripped.get());
    drop(Registry::lock(&data).unwrap());
    assert!(desk.is_wrecked(&desk.workspace()));
    assert!(desk.kept().is_empty());
    registry.release(|_| false).unwrap();
    assert_eq!(desk.staged(), 0);
    desk.restore(Uuid::new_v4()).unwrap();
    assert!(Vault::is_usable(&desk.workspace(), desk.vault_id));
}

// P-G11 ca 6: không dời được bản cũ thì báo, kho cũ còn nguyên, và lượt sau vẫn chạy được.
#[test]
fn a_held_old_workspace_stays_where_it_was() {
    let desk = Damaged::new();
    // Tệp chiếm đúng chỗ của thư mục cất: mọi lần đổi tên đều hỏng, ở mọi hệ điều hành.
    let blocked = desk.data().join("vaults.replaced");
    fs::write(&blocked, b"").unwrap();
    refused_until_released(&desk, || fs::remove_file(&blocked).unwrap());
}

// P-G11 ca 6 đúng như phần mềm diệt virus: một tệp trong bản cũ đang mở, cho đọc nhưng không cho đổi tên.
#[cfg(windows)]
#[test]
fn a_file_held_without_delete_sharing_keeps_the_old_workspace_in_place() {
    use std::os::windows::fs::OpenOptionsExt;

    const FILE_SHARE_READ_WRITE: u32 = 3;
    let desk = Damaged::new();
    let held = fs::OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ_WRITE)
        .open(desk.workspace().join("workspace.sqlite3"))
        .unwrap();
    refused_until_released(&desk, || drop(held));
}

/// Không dời được bản cũ thì lượt bị bỏ, không để lại gì; hết vướng thì lượt sau chạy tới cùng.
fn refused_until_released(desk: &Damaged, release: impl FnOnce()) {
    desk.restore(Uuid::new_v4()).unwrap_err();
    assert!(desk.is_wrecked(&desk.workspace()));
    assert_eq!(desk.staged(), 0);
    Registry::lock(&desk.data())
        .unwrap()
        .check_not_replacing(desk.vault_id, |_| false)
        .unwrap();

    release();
    desk.restore(Uuid::new_v4()).unwrap();
    assert_eq!(desk.kept().len(), 1);
}

// P-G11 bất biến 4: kho lành trở lại trong lúc đang dựng thì không bị thay.
#[test]
fn a_workspace_that_recovers_meanwhile_is_not_replaced() {
    struct Recover<'a> {
        registry: RegistryRestore<'a>,
        workspace: PathBuf,
        sound: Vec<u8>,
    }
    impl RestoreRegistry for Recover<'_> {
        fn damaged_folder(
            &self,
            job_id: Uuid,
            folder: &Path,
            source: Option<Uuid>,
        ) -> Result<Option<PathBuf>, AppError> {
            self.registry.damaged_folder(job_id, folder, source)
        }
        fn lookup(
            &self,
            identity: &RestoreIdentity,
        ) -> Result<Option<RestoreRegistration>, AppError> {
            self.registry.lookup(identity)
        }
        fn reserve(&self, identity: &RestoreIdentity) -> Result<RestoreRegistration, AppError> {
            self.registry.reserve(identity)
        }
        fn publish(&self, workspace: VerifiedWorkspace<'_>) -> Result<(), AppError> {
            fs::write(self.workspace.join("workspace.sqlite3"), &self.sound).unwrap();
            self.registry.publish(workspace)
        }
    }
    let desk = Damaged::new();
    let data = desk.data();
    desk.restore(Uuid::new_v4()).unwrap();
    let file = desk.workspace().join("workspace.sqlite3");
    let sound = fs::read(&file).unwrap();
    fs::write(&file, WRECKED).unwrap();
    let registry = Recover {
        registry: RegistryRestore(&data),
        workspace: desk.workspace(),
        sound: sound.clone(),
    };
    let error = vault_backup_restore(
        &RestoreVaultRequest {
            job_id: Uuid::new_v4(),
            package_directory: &desk.package,
            vault_folder: &desk.folder,
            staging_root: &registry.registry.staging_root(),
        },
        &RestoreCodecRegistry::default(),
        &registry,
    )
    .unwrap_err();
    assert_eq!(error.code, "conflict.state");
    assert_eq!(fs::read(&file).unwrap(), sound);
    assert_eq!(desk.kept().len(), 1);
}
