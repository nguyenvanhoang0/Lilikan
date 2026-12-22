//! Nghiệm thu P-A50 trên kho tạm riêng của từng ca.
use super::*;
use crate::foundation::n1_vault::package::RestoreCodecRegistry;
use crate::{
    common::error::AppError,
    foundation::n1_vault::{
        assets::AssetInput,
        object_registry::create_object,
        opening::{VaultOpenReq, vault_open},
        package::{CaptureRequest, CodecRegistry, HistoryPolicy, PackageScope, capture_package},
        rebuild::{
            RestoreIdentity, RestoreRegistration, RestoreRegistry, RestoreVaultRequest,
            VerifiedWorkspace, vault_backup_restore,
        },
    },
};
use std::io::Read;

struct Registry(PathBuf, Uuid);
impl RestoreRegistry for Registry {
    fn lookup(&self, _: &RestoreIdentity) -> Result<Option<RestoreRegistration>, AppError> {
        Ok(None)
    }
    fn reserve(&self, _: &RestoreIdentity) -> Result<RestoreRegistration, AppError> {
        Ok(RestoreRegistration::Reserved(self.1))
    }
    fn publish(&self, w: VerifiedWorkspace<'_>) -> Result<(), AppError> {
        fs::rename(w.directory(), &self.0)?;
        Ok(())
    }
}

fn library(v: &Vault) -> Uuid {
    v.read(DbFile::Workspace, |db| {
        Ok(Uuid::from_bytes(db.query_row(
            "SELECT scope_id FROM scopes WHERE scope_kind='library'",
            [],
            |r| r.get(0),
        )?))
    })
    .unwrap()
}

const JPEG: &[u8] = include_bytes!("../../n1_vault/package/tests/asset-version.jpg");

fn seed(v: &Vault, id: Uuid) -> String {
    let owner = library(v);
    let staged = v
        .stage_asset(
            JPEG,
            AssetInput {
                byte_size: JPEG.len() as u64,
                mime_type: "image/jpeg",
                sha256: None,
            },
            |_, _| Ok(()),
        )
        .unwrap();
    v.write(DbFile::Workspace, |tx| {
        let obj = v.publish_asset(tx, staged)?;
        create_object(tx, id, "asset", Some(owner), 10)?;
        tx.execute(
            "INSERT INTO asset_items(asset_id,owner_scope_id,display_name,created_utc_ms)
             VALUES(?1,?2,'Cover',10)",
            params![id.as_bytes(), owner.as_bytes()],
        )?;
        tx.execute(
            "INSERT INTO asset_versions(asset_id,ver,sha256,created_utc_ms)
             VALUES(?1,1,?2,10)",
            params![id.as_bytes(), obj.sha256],
        )?;
        Ok(obj.sha256)
    })
    .unwrap()
}

// Nghiệm thu P-A50 ca 9, hồi quy đường gói Truyện với bìa cấp Thư viện.
#[test]
fn story_restores_library_cover() {
    let root = TestVault::new();
    let folder = |name: &str| {
        let p = root.1.join(name);
        fs::create_dir(&p).unwrap();
        p
    };
    let (v, _) = vault_open(VaultOpenReq {
        op_id: OpId::new(),
        workspace_directory: root.1.join("source").display().to_string(),
        vault_folder: Some(folder("folder").display().to_string()),
    })
    .unwrap();
    let story = story(&v);
    let id = Uuid::new_v4();
    let hash = seed(&v, id);
    v.write(DbFile::Workspace, |tx| {
        assert_eq!(
            tx.execute(
                "UPDATE stories SET cover_asset_id=? WHERE story_id=?",
                params![id.as_bytes(), story.to_bytes()]
            )?,
            1
        );
        Ok(())
    })
    .unwrap();
    let package = capture_package(
        &v,
        &CaptureRequest {
            destination: &folder("snapshots"),
            job_id: Uuid::new_v4(),
            scope: PackageScope::Story(story.0),
            history: HistoryPolicy::Full,
            policy_version: 1,
            config_version: 1,
        },
        &CodecRegistry::default(),
        || false,
    )
    .unwrap();
    let registry = Registry(root.1.join("result"), Uuid::new_v4());
    vault_backup_restore(
        &RestoreVaultRequest {
            job_id: Uuid::new_v4(),
            package_directory: &package.directory,
            vault_folder: &folder("target"),
            staging_root: &folder("staging"),
        },
        &RestoreCodecRegistry::default(),
        &registry,
    )
    .unwrap();
    let restored = Vault::open(&registry.0).unwrap();
    let (cover, digest): ([u8; 16], String) = restored
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT s.cover_asset_id, v.sha256 FROM stories s
             JOIN asset_items i ON i.asset_id=s.cover_asset_id
             JOIN asset_versions v ON v.asset_id=i.asset_id AND v.ver=i.current_ver
             WHERE s.story_id=?",
                [story.to_bytes()],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )?)
        })
        .unwrap();
    assert_eq!(cover, *id.as_bytes());
    assert_eq!(digest, hash);
    let mut bytes = vec![];
    restored
        .read_asset(&digest)
        .unwrap()
        .1
        .read_to_end(&mut bytes)
        .unwrap();
    assert_eq!(bytes, JPEG);
}

fn asset_path(root: &TestVault, hash: &str) -> PathBuf {
    root.1.join("assets").join(&hash[..2]).join(hash)
}

// Nghiệm thu P-A50 ca 10, đối chứng hồi quy N1 trước khi kiểm đường đọc theo ID.
#[test]
fn missing_registered_bytes_are_unreadable() {
    let root = TestVault::new();
    story(root.vault());
    let hash = seed(root.vault(), Uuid::new_v4());
    fs::remove_file(asset_path(&root, &hash)).unwrap();
    assert_eq!(
        root.vault().read_asset(&hash).unwrap_err().code,
        "io.unreadable"
    );
}

mod baseline;
