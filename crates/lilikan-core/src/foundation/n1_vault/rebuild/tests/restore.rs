use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::Fixture;
use crate::{
    common::error::AppError,
    foundation::n1_vault::{
        object_registry::create_object,
        package::{RestoreCodec, RestoreCodecRegistry},
        rebuild::{
            RestoreIdentity, RestoreRegistration, RestoreRegistry, RestoreVaultRequest,
            VerifiedWorkspace, vault_backup_restore,
        },
        storage::{DbFile, Vault},
    },
};

// Thay riêng điểm nối M2 cho các ca điều phối. Chỉ có đối tượng cần cho FK
// ảnh chân dung. Ca đối chiếu bảng hồ sơ phải dùng triển khai P-M13 thật.
struct FixtureWiki;

impl RestoreCodec for FixtureWiki {
    fn name(&self) -> &str {
        "wiki"
    }

    fn validate(&self, row: &serde_json::Value) -> Result<(), AppError> {
        assert_eq!(row["kind"], "wiki_profile");
        assert_eq!(row["profile_type"], "character");
        Ok(())
    }

    fn load(
        &self,
        tx: &rusqlite::Transaction<'_>,
        rows: &[serde_json::Value],
    ) -> Result<(), AppError> {
        for row in rows {
            create_object(
                tx,
                uuid(row, "id"),
                "wiki_profile",
                Some(uuid(row, "owner_scope_id")),
                row["created_utc_ms"].as_i64().unwrap(),
            )?;
        }
        Ok(())
    }

    fn verify(
        &self,
        db: &rusqlite::Connection,
        rows: &[serde_json::Value],
    ) -> Result<(), AppError> {
        for row in rows {
            let kind: String = db.query_row(
                "SELECT kind FROM objects WHERE object_id = ?1",
                [uuid(row, "id").as_bytes()],
                |row| row.get(0),
            )?;
            assert_eq!(kind, "wiki_profile");
        }
        Ok(())
    }
}

fn uuid(row: &serde_json::Value, field: &str) -> Uuid {
    Uuid::parse_str(row[field].as_str().unwrap()).unwrap()
}

fn fixture_codecs() -> RestoreCodecRegistry<'static> {
    let mut codecs = RestoreCodecRegistry::default();
    codecs.register(&FixtureWiki).unwrap();
    codecs
}

const D03: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/phat-trien/hop-dong/mau-bo-tep"
);

#[derive(Serialize, Deserialize)]
struct Entry {
    job: Uuid,
    digest: [u8; 32],
    destination: PathBuf,
    vault: Uuid,
    registered: bool,
}

struct Registry<'a>(&'a Path);

impl Registry<'_> {
    fn entries(&self) -> Vec<Entry> {
        match fs::read(self.0.join("vaults.json")) {
            Ok(bytes) => serde_json::from_slice(&bytes).unwrap(),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Vec::new(),
            Err(error) => panic!("{error}"),
        }
    }

    fn save(&self, entries: &[Entry]) -> Result<(), AppError> {
        let temporary = self.0.join("vaults.json.tmp");
        let mut file = fs::File::create(&temporary)?;
        file.write_all(&serde_json::to_vec(entries).unwrap())?;
        // Windows cần quyền ghi trên chính handle dùng để flush.
        file.sync_all()?;
        drop(file);
        fs::rename(temporary, self.0.join("vaults.json"))?;
        Ok(())
    }

    fn opened(&self, id: Uuid) -> Vault {
        Vault::open(self.0.join("workspaces").join(id.to_string())).unwrap()
    }

    fn registered(&self) -> usize {
        self.entries()
            .into_iter()
            .filter(|entry| entry.registered)
            .count()
    }
}

impl RestoreRegistry for Registry<'_> {
    fn lookup(&self, identity: &RestoreIdentity) -> Result<Option<RestoreRegistration>, AppError> {
        for entry in self.entries() {
            if entry.job == identity.job_id {
                if entry.digest != identity.manifest_sha256
                    || entry.destination != identity.vault_folder
                {
                    return Err(AppError::new("conflict.state"));
                }
                return Ok(Some(if entry.registered {
                    RestoreRegistration::Registered(entry.vault)
                } else {
                    RestoreRegistration::Reserved(entry.vault)
                }));
            }
            if entry.registered
                && (entry.destination == identity.vault_folder
                    || identity.source_vault_id == Some(entry.vault))
            {
                return Err(AppError::new("conflict.state"));
            }
        }
        Ok(None)
    }

    fn reserve(&self, identity: &RestoreIdentity) -> Result<RestoreRegistration, AppError> {
        if let Some(state) = self.lookup(identity)? {
            return Ok(state);
        }
        let mut entries = self.entries();
        let vault = identity.source_vault_id.unwrap_or_else(Uuid::new_v4);
        if entries
            .iter()
            .any(|entry| entry.vault == vault || entry.destination == identity.vault_folder)
        {
            return Err(AppError::new("conflict.state"));
        }
        entries.push(Entry {
            job: identity.job_id,
            digest: identity.manifest_sha256,
            destination: identity.vault_folder.clone(),
            vault,
            registered: false,
        });
        self.save(&entries)?;
        Ok(RestoreRegistration::Reserved(vault))
    }

    fn publish(&self, workspace: VerifiedWorkspace<'_>) -> Result<(), AppError> {
        let mut entries = self.entries();
        let entry = entries
            .iter_mut()
            .find(|entry| entry.job == workspace.identity().job_id)
            .unwrap();
        assert!(!entry.registered);
        assert_eq!(entry.vault, workspace.vault_id());
        assert_eq!(entry.digest, workspace.identity().manifest_sha256);
        let parent = self.0.join("workspaces");
        fs::create_dir_all(&parent)?;
        fs::rename(workspace.directory(), parent.join(entry.vault.to_string()))?;
        entry.registered = true;
        self.save(&entries)
    }
}

struct RestoreFixture {
    root: Fixture,
    source: PathBuf,
    destination: PathBuf,
    staging: PathBuf,
    job: Uuid,
}

impl RestoreFixture {
    fn new(package: &str) -> Self {
        let root = Fixture::new();
        let destination = root.folder("destination");
        let staging = root.0.join("staging");
        Self {
            root,
            source: Path::new(D03).join(package),
            destination,
            staging,
            job: Uuid::new_v4(),
        }
    }

    fn request(&self) -> RestoreVaultRequest<'_> {
        RestoreVaultRequest {
            job_id: self.job,
            package_directory: &self.source,
            vault_folder: &self.destination,
            staging_root: &self.staging,
        }
    }

    fn registry(&self) -> Registry<'_> {
        Registry(&self.root.0)
    }

    fn stage(&self) -> PathBuf {
        self.staging.join(self.job.to_string())
    }
}

fn count(vault: &Vault, table: &str) -> i64 {
    assert!(matches!(
        table,
        "stories" | "doc_revisions" | "content_blobs" | "asset_versions" | "vault_info"
    ));
    vault
        .read(DbFile::Workspace, |db| {
            Ok(
                db.query_row(&format!("SELECT count(*) FROM {table}"), [], |row| {
                    row.get(0)
                })?,
            )
        })
        .unwrap()
}

fn assert_d03(vault: &Vault) {
    assert_eq!(count(vault, "doc_revisions"), 4);
    assert_eq!(count(vault, "content_blobs"), 3);
    assert_eq!(count(vault, "asset_versions"), 3);
    vault
        .read(DbFile::Workspace, |db| {
            let revisions = [
                (
                    "00000000-0000-0000-0000-000000000016",
                    "65b3c2c75d353c2166c9776751aecbafba47ba62cbbf2d88c164ed63fc481604",
                ),
                (
                    "66587c41-95b0-4240-8e35-000000000116",
                    "65b3c2c75d353c2166c9776751aecbafba47ba62cbbf2d88c164ed63fc481604",
                ),
                (
                    "66587c41-95b0-4240-8e35-000000000216",
                    "97894dbf60d50ca194f53a08f368858a69553d1dcea8424c7a948e2f7c5c83ea",
                ),
                (
                    "66587c41-95b0-4240-8e35-000000000316",
                    "e2945f4b58d296df1c0a1106521b81f94ef063f29168a778a8aa07a270724333",
                ),
            ];
            for (id, hash) in revisions {
                let id = Uuid::parse_str(id).unwrap();
                let key: String = db.query_row(
                    "SELECT content_key FROM doc_revisions WHERE revision_id = ?1",
                    [id.as_bytes()],
                    |row| row.get(0),
                )?;
                assert_eq!(key, format!("1:{hash}"));
            }
            let assets = [
                (
                    "00000000-0000-0000-0000-000000000018",
                    "d3f71b3bc10f9c97954f448e565def1c1424392ad2a9254a74b744da18490feb",
                ),
                (
                    "66587c41-95b0-4240-8e35-000000000118",
                    "f6b793f87dadea3db49ecd6b7377796dc4d742ea72282a3a1895f12e61e3bc35",
                ),
                (
                    "66587c41-95b0-4240-8e35-000000000218",
                    "6d5bade090ea0673f2e7e911e0453234d7b300cbcf94c3829dcc6ca865adef93",
                ),
            ];
            for (id, expected) in assets {
                let id = Uuid::parse_str(id).unwrap();
                let hash: String = db.query_row(
                    "SELECT sha256 FROM asset_versions WHERE asset_id = ?1",
                    [id.as_bytes()],
                    |row| row.get(0),
                )?;
                assert_eq!(hash, expected);
            }
            let (seq, shared): (i64, [u8; 16]) = db.query_row(
                "SELECT commit_seq, object_id FROM workspace_marks, scope_shared_refs",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )?;
            assert_eq!(seq, 3);
            assert_eq!(
                Uuid::from_bytes(shared),
                Uuid::parse_str("66587c41-95b0-4240-8e35-000000000218").unwrap()
            );
            Ok(())
        })
        .unwrap();
}

// Nghiệm thu P-A17, ca 7. Bộ đọc phải giữ codec lạ và nạp được Truyện vào SQLite mới.
#[test]
fn restores_known_rows_with_an_unknown_codec() {
    let fixture = RestoreFixture::new("goi-codec-la");
    let relative = "records/modules/xyz/000001.jsonl";
    let original = fs::read(fixture.source.join(relative)).unwrap();
    let result =
        vault_backup_restore(&fixture.request(), &fixture_codecs(), &fixture.registry()).unwrap();
    assert_eq!(result.unsupported_codecs, ["xyz"]);
    assert_eq!(fixture.registry().registered(), 1);
    assert_eq!(
        count(&fixture.registry().opened(result.vault_id), "stories"),
        1
    );
    assert_eq!(fs::read(fixture.source.join(relative)).unwrap(), original);
}

// Nghiệm thu P-A43 ca 6: hồi quy, xanh trên mã cũ. Kiểm phần N1–N4 của D03.
#[test]
fn restores_sample_core_records_and_snapshot_mark() {
    let fixture = RestoreFixture::new("goi-truyen");
    let result =
        vault_backup_restore(&fixture.request(), &fixture_codecs(), &fixture.registry()).unwrap();
    assert!(result.unsupported_codecs.is_empty());
    let restored = fixture.registry().opened(result.vault_id);
    assert_d03(&restored);
    let path = "assets/d3/d3f71b3bc10f9c97954f448e565def1c1424392ad2a9254a74b744da18490feb";
    assert_eq!(
        fs::read(restored.directory().join(path)).unwrap(),
        fs::read(fixture.source.join(path)).unwrap()
    );
    restored
        .write(DbFile::Workspace, |tx| {
            tx.execute("UPDATE stories SET title = title || '!'", [])?;
            Ok(())
        })
        .unwrap();
    let mark = restored
        .read(DbFile::Workspace, |db| {
            Ok(
                db.query_row("SELECT commit_seq FROM workspace_marks", [], |row| {
                    row.get::<_, i64>(0)
                })?,
            )
        })
        .unwrap();
    assert_eq!(mark, 4);
}

mod file_ops;
mod identity;
mod images;
mod interruptions;
mod journal;
mod library;
mod package_fixture;
pub(crate) mod revision_order;
