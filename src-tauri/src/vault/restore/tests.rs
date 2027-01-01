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
// và mốc của nó, thì phục hồi dừng chứ không trộn vào.
#[test]
fn a_leftover_workspace_with_the_same_id_blocks_the_restore() {
    let root = tempfile::tempdir().unwrap();
    let data = root.path().join("data");
    let [directory, source_folder] = ["vault-folder", "source"].map(|name| {
        let path = root.path().join(name);
        fs::create_dir(&path).unwrap();
        path
    });
    let (vault, opened) = vault_open(VaultOpenReq {
        op_id: lilikan_core::common::id::OpId::new(),
        workspace_directory: utf8(&root.path().join("source-workspace")).unwrap(),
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
    let error =
        vault_backup_restore(&request, &RestoreCodecRegistry::default(), &registry).unwrap_err();
    assert_eq!(error.code, "conflict.state");
    assert_eq!(
        fs::read(leftover.join("index.sqlite3")).unwrap(),
        b"old index"
    );
    assert!(Registry::peek(&data).unwrap().file.vaults.is_empty());
}
