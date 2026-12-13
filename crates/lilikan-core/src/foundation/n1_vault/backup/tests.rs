use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
    sync::Arc,
};

use rusqlite::params;
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::common::{clock::TestClock, error::AppError, file_ops::TempDir, id::OpId};
use crate::foundation::n1_vault::{
    assets::AssetInput,
    opening::{VaultOpenReq, vault_open_with_clock},
    package::{
        CaptureRequest, CodecRegistry, HistoryPolicy, PackageScope, capture_package, open_package,
    },
    storage::{DbFile, Vault, workspace_commit_seq},
};

mod interruption;

struct Fixture {
    vault: Vault,
    workspace: PathBuf,
    destination: PathBuf,
    _directory: TempDir,
}

impl Fixture {
    fn new() -> Self {
        let directory = TempDir::new();
        let workspace = directory.0.join("workspace");
        let destination = directory.0.join("Bộ tệp");
        fs::create_dir(&destination).unwrap();
        let (vault, _) = vault_open_with_clock(
            VaultOpenReq {
                op_id: OpId::new(),
                workspace_directory: workspace.to_str().unwrap().into(),
                vault_folder: Some(destination.to_str().unwrap().into()),
            },
            Arc::new(TestClock::new(100)),
        )
        .unwrap();
        vault
            .write(DbFile::Workspace, |tx| {
                tx.execute("UPDATE workspace_marks SET commit_seq = 41", [])?;
                Ok(())
            })
            .unwrap();
        Self {
            vault,
            workspace,
            destination,
            _directory: directory,
        }
    }

    fn request(&self, job_id: Uuid) -> CaptureRequest<'_> {
        request(&self.destination, job_id)
    }

    fn mark(&self) -> i64 {
        self.vault
            .read_transaction(DbFile::Workspace, workspace_commit_seq)
            .unwrap()
    }

    fn add_assets(&self) -> Vec<Uuid> {
        let assets: Vec<Uuid> = (0..3).map(|_| Uuid::new_v4()).collect();
        for (index, id) in assets.iter().enumerate() {
            let bytes = vec![u8::try_from(index + 1).unwrap(); 1000];
            let staged = self
                .vault
                .stage_asset(
                    &bytes[..],
                    AssetInput {
                        byte_size: bytes.len() as u64,
                        mime_type: "image/png",
                        sha256: None,
                    },
                    |_, _| Ok(()),
                )
                .unwrap();
            self.vault.write(DbFile::Workspace, |tx| {
                let asset = self.vault.publish_asset(tx, staged)?;
                tx.execute("INSERT INTO objects (object_id, kind, owner_part, owner_scope_id, created_utc_ms, updated_utc_ms)
                    SELECT ?1, 'asset', 'n2', scope_id, 1, 1 FROM scopes WHERE scope_kind = 'library'", [id.as_bytes()])?;
                tx.execute("INSERT INTO asset_items (asset_id, owner_scope_id, display_name, created_utc_ms)
                    SELECT ?1, owner_scope_id, 'Ảnh', 1 FROM objects WHERE object_id = ?1", [id.as_bytes()])?;
                tx.execute("INSERT INTO asset_versions (asset_id, ver, sha256, created_utc_ms) VALUES (?1, 1, ?2, 1)",
                    params![id.as_bytes(), asset.sha256])?;
                Ok(())
            }).unwrap();
        }
        self.vault
            .write(DbFile::Workspace, |tx| {
                tx.execute("UPDATE workspace_marks SET commit_seq = 41", [])?;
                Ok(())
            })
            .unwrap();
        assets
    }
}

fn request(destination: &Path, job_id: Uuid) -> CaptureRequest<'_> {
    CaptureRequest {
        job_id,
        destination,
        scope: PackageScope::Library,
        history: HistoryPolicy::Automatic,
        policy_version: 1,
        config_version: 1,
    }
}

fn child_test(module_path: &str, name: &str) -> Command {
    let (_, module) = module_path.split_once("::").unwrap();
    let mut child = Command::new(env::current_exe().unwrap());
    child.args(["--exact", &format!("{module}::{name}")]);
    child
}

fn complete_staged_assets(stage: &Path) -> usize {
    let assets = stage.join("assets");
    if !assets.exists() {
        return 0;
    }
    fs::read_dir(assets)
        .unwrap()
        .map(|prefix| {
            fs::read_dir(prefix.unwrap().path())
                .unwrap()
                .filter(|entry| entry.as_ref().unwrap().metadata().unwrap().len() == 1000)
                .count()
        })
        .sum()
}

fn coverage(vault: &Vault) -> Vec<i64> {
    vault
        .read(DbFile::Workspace, |conn| {
            let mut statement = conn.prepare(
                "SELECT snapshot_commit_seq FROM backup_publications ORDER BY snapshot_commit_seq",
            )?;
            Ok(statement
                .query_map([], |row| row.get(0))?
                .collect::<Result<Vec<_>, _>>()?)
        })
        .unwrap()
}

fn seed_publication_40(fixture: &Fixture) -> PathBuf {
    fixture.vault.write(DbFile::Workspace, |tx| {
        tx.execute("INSERT INTO core_events (seq, event_kind, committed_utc_ms) VALUES (40, 'doc.created', 1)", [])?;
        tx.execute("UPDATE workspace_marks SET commit_seq = 40", [])?;
        Ok(())
    }).unwrap();
    let capture = capture_package(
        &fixture.vault,
        &fixture.request(Uuid::new_v4()),
        &CodecRegistry::default(),
        || false,
    )
    .unwrap();
    assert_eq!(capture.manifest.snapshot_commit_seq, 40);
    let published = fixture.destination.join("40");
    fs::rename(capture.directory, &published).unwrap();
    let manifest = fs::read(published.join("manifest.json")).unwrap();
    let hash = format!("{:x}", Sha256::digest(manifest));
    fixture
        .vault
        .write(DbFile::Workspace, |tx| {
            assert_eq!(
                tx.execute(
                    "INSERT INTO backup_publications (generation_id, scope_id, source_vault_id,
               snapshot_commit_seq, manifest_hash, policy_code, published_utc_ms)
             SELECT ?1, scope_id, vault_id, 40, ?2, 'full_library', 1
             FROM scopes CROSS JOIN vault_info WHERE scopes.scope_kind = 'library'",
                    params![capture.manifest.package_id.as_bytes(), hash],
                )?,
                1
            );
            Ok(())
        })
        .unwrap();
    published
}

// Nghiệm thu P-A16 ca 1: biên ngắt đầu tiên phải nằm trước mọi lần ghi.
#[test]
fn c01_first_stop_precedes_any_destination_write() {
    let fixture = Fixture::new();
    let previous = seed_publication_40(&fixture);
    fixture
        .vault
        .write(DbFile::Workspace, |tx| {
            tx.execute("UPDATE workspace_marks SET commit_seq = 41", [])?;
            Ok(())
        })
        .unwrap();
    let mut visits = 0;
    let mut entries_at_stop = None;
    let result = capture_package(
        &fixture.vault,
        &fixture.request(Uuid::new_v4()),
        &CodecRegistry::default(),
        || {
            visits += 1;
            entries_at_stop = Some(fs::read_dir(&fixture.destination).unwrap().count());
            true
        },
    );
    assert_eq!(visits, 1);
    assert!(matches!(result, Err(error) if error.code == "op.cancelled"));
    assert_eq!(coverage(&fixture.vault), [40]);
    assert!(open_package(&previous, &CodecRegistry::default()).is_ok());
    assert_eq!(entries_at_stop, Some(1));
}

// Nghiệm thu P-A16 bước nối mốc: giao dịch chụp đọc dấu Workspace, kể cả khi sự kiện còn chậm.
#[test]
fn captures_the_durable_workspace_mark_with_lagging_events() {
    let fixture = Fixture::new();
    let capture = capture_package(
        &fixture.vault,
        &fixture.request(Uuid::new_v4()),
        &CodecRegistry::default(),
        || false,
    )
    .unwrap();
    assert_eq!(fixture.mark(), 41);
    assert_eq!(capture.manifest.snapshot_commit_seq, 41);
}

// Nghiệm thu P-A16 ca 4: hồi quy khóa kho của tiến trình thứ hai.
#[test]
fn c04_second_process_cannot_open_workspace() {
    const CHILD_WORKSPACE: &str = "LILIKAN_A16_LOCKED_WORKSPACE";
    if let Some(workspace) = env::var_os(CHILD_WORKSPACE) {
        let error = Vault::open(Path::new(&workspace)).err().unwrap();
        assert_eq!(error.code, "vault.locked");
        return;
    }

    let fixture = Fixture::new();
    let result = child_test(module_path!(), "c04_second_process_cannot_open_workspace")
        .env(CHILD_WORKSPACE, &fixture.workspace)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stdout)
    );
    assert!(String::from_utf8_lossy(&result.stdout).contains("1 passed"));
    assert_eq!(fs::read_dir(&fixture.destination).unwrap().count(), 0);
}

// Nghiệm thu P-A16 ca 12: đổi tập ảnh sau mốc chụp và không phát sự kiện.
#[test]
fn c12_uses_mark_41_after_commit_42_during_asset_copy() {
    let fixture = Fixture::new();
    let assets = fixture.add_assets();
    let job = Uuid::new_v4();
    let stage = fixture.destination.join(format!(".tmp-{job}"));
    let mut committed = false;
    let capture = capture_package(
        &fixture.vault,
        &fixture.request(job),
        &CodecRegistry::default(),
        || {
            if !committed && complete_staged_assets(&stage) == 1 {
                fixture
                    .vault
                    .write(DbFile::Workspace, |tx| {
                        tx.execute(
                            "DELETE FROM asset_versions WHERE asset_id = ?1",
                            [assets[1].as_bytes()],
                        )?;
                        tx.execute(
                            "DELETE FROM asset_items WHERE asset_id = ?1",
                            [assets[1].as_bytes()],
                        )?;
                        Ok(())
                    })
                    .unwrap();
                committed = true;
            }
            false
        },
    )
    .unwrap();
    assert!(committed);
    assert_eq!(fixture.mark(), 42);
    assert_eq!(complete_staged_assets(&capture.directory), 3);
    assert_eq!(capture.manifest.snapshot_commit_seq, 41);
}

// Nghiệm thu P-A16 ca 9: SQLite báo đầy tại lần ghi thật trước commit.
#[test]
fn c09_workspace_full_preserves_mark_and_pending_text() {
    let fixture = Fixture::new();
    let mut pending_text = Some("văn mới".repeat(65_536));
    let result = fixture.vault.write(DbFile::Workspace, |tx| {
        let pages: i64 = tx.pragma_query_value(None, "page_count", |row| row.get(0))?;
        let maximum: i64 =
            tx.pragma_update_and_check(None, "max_page_count", pages, |row| row.get(0))?;
        assert_eq!(maximum, pages);
        let error = tx
            .execute(
                "UPDATE vault_info SET vault_folder = ?1",
                [pending_text.as_deref()],
            )
            .unwrap_err();
        assert_eq!(
            error.sqlite_error_code(),
            Some(rusqlite::ErrorCode::DiskFull)
        );
        Err::<(), AppError>(error.into())
    });
    if result.is_ok() {
        pending_text.take();
    }
    assert_eq!(result.unwrap_err().code, "db.disk_full");
    assert_eq!(fixture.mark(), 41);
    assert!(pending_text.is_some());
    assert_eq!(fs::read_dir(&fixture.destination).unwrap().count(), 0);
}
