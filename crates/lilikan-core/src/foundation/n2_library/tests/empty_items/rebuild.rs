use std::{fs, path::PathBuf};

use uuid::Uuid;

use super::{TestVault, assert_reused, story, volume, volume_req, volume_state};
use crate::{
    common::{error::AppError, id::OpId},
    foundation::{
        n1_vault::{
            opening::{VaultOpenReq, vault_open},
            package::{CodecRegistry, RestoreCodecRegistry},
            rebuild::{
                RebuildFolderRequest, RestoreIdentity, RestoreRegistration, RestoreRegistry,
                RestoreVaultRequest, VerifiedWorkspace, vault_backup_restore, vault_rebuild_folder,
            },
            storage::{DbFile, Vault},
        },
        n2_library::lib_volume_create,
    },
};

struct TestPublication(PathBuf);

impl RestoreRegistry for TestPublication {
    fn lookup(&self, _: &RestoreIdentity) -> Result<Option<RestoreRegistration>, AppError> {
        Ok(None)
    }

    fn reserve(&self, identity: &RestoreIdentity) -> Result<RestoreRegistration, AppError> {
        Ok(RestoreRegistration::Reserved(
            identity.source_vault_id.unwrap(),
        ))
    }

    fn publish(&self, workspace: VerifiedWorkspace<'_>) -> Result<(), AppError> {
        fs::rename(workspace.directory(), &self.0)?;
        Ok(())
    }
}

pub(in crate::foundation::n2_library::tests) fn restore_from_files<T>(
    test: &TestVault,
    prepare: impl FnOnce(&Vault) -> T,
) -> (Vault, T) {
    let original = test.1.join("original-files");
    fs::create_dir(&original).unwrap();
    let (source, opened) = vault_open(VaultOpenReq {
        op_id: OpId::new(),
        workspace_directory: test.1.join("source").to_str().unwrap().to_owned(),
        vault_folder: Some(original.to_str().unwrap().to_owned()),
    })
    .unwrap();
    let fixture = prepare(&source);
    let library_id: Uuid = source
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT scope_id FROM scopes WHERE scope_kind = 'library'",
                [],
                |row| row.get(0).map(Uuid::from_bytes),
            )?)
        })
        .unwrap();
    let destination = test.1.join("rebuilt-files");
    fs::create_dir(&destination).unwrap();
    let job_id = Uuid::new_v4();
    vault_rebuild_folder(
        &source,
        &RebuildFolderRequest {
            destination: &destination,
            job_id,
            policy_version: 1,
            config_version: 1,
        },
        &CodecRegistry::default(),
    )
    .unwrap();
    let package = destination
        .join("backup")
        .join(opened.vault_id.unwrap().to_string())
        .join("library")
        .join(library_id.to_string())
        .join(format!("1-{job_id}"))
        .join("package");
    drop(source);

    let restored_path = test.1.join("restored");
    vault_backup_restore(
        &RestoreVaultRequest {
            job_id: Uuid::new_v4(),
            package_directory: &package,
            // Thư mục có gói không nhận kho mới (P-G43).
            vault_folder: &test.1.join("restored-folder"),
            staging_root: &test.1.join("staging"),
        },
        &RestoreCodecRegistry::default(),
        &TestPublication(restored_path.clone()),
    )
    .unwrap();
    (Vault::open(restored_path).unwrap(), fixture)
}

// Nghiệm thu P-A29: ca 19 dựng lại qua P-A17, sau đó Thêm nhận đúng Quyển từ bộ tệp.
#[test]
fn reuses_empty_volume_in_a_workspace_restored_from_files() {
    let test = TestVault::new();
    let (restored, (story_id, expected)) = restore_from_files(&test, |source| {
        let story_id = story(source);
        (story_id, volume(source, story_id))
    });
    let before = volume_state(&restored, story_id, expected);
    assert_eq!(before.0, 1);
    let result = lib_volume_create(&restored, volume_req(story_id), 30).unwrap();
    assert_eq!(result.volume_id, expected);
    assert_eq!(volume_state(&restored, story_id, expected), before);
    assert_reused(&result, true);
}
