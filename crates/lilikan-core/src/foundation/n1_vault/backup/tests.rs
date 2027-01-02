use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
    sync::{Arc, atomic::AtomicBool},
};

use rusqlite::params;
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::common::{
    clock::TestClock,
    error::AppError,
    file_ops::TempDir,
    id::{ContextId, OpId},
};
use crate::foundation::n1_vault::{
    assets::AssetInput,
    opening::{VaultOpenReq, vault_open_with_clock},
    package::{
        CaptureRequest, CodecRegistry, HistoryPolicy, PackageScope, capture_package, open_package,
    },
    storage::{DbFile, Vault, workspace_commit_seq},
};

use super::{
    Backup, BackupGeneration, BackupPolicy, BackupRequest, BackupState, BackupStatus, Boundary,
    publications, support,
};
use crate::foundation::n1_vault::package::{BACKUP_PACKAGE, Phase, StagingIo};
use crate::foundation::n3_editor::{
    DocKind, DocTarget, EdDocCreateReq, EdDocOpenReq, EdDocSaveReq, Editor, SaveKind,
};

mod catch_up;
mod daily;
mod discovery;
mod failures;
mod interruption;
mod journal;
mod library;
mod publication_time;
mod readable;
mod reading;
mod unreadable;
mod workflow;

struct Fixture {
    vault: Vault,
    workspace: PathBuf,
    destination: PathBuf,
    clock: Arc<TestClock>,
    _directory: TempDir,
}

impl Fixture {
    fn new() -> Self {
        let directory = TempDir::new();
        let workspace = directory.0.join("workspace");
        let destination = directory.0.join("Bộ tệp");
        fs::create_dir(&destination).unwrap();
        let clock = Arc::new(TestClock::new(100));
        let (vault, _) = vault_open_with_clock(
            VaultOpenReq {
                op_id: OpId::new(),
                workspace_directory: workspace.to_str().unwrap().into(),
                vault_folder: Some(destination.to_str().unwrap().into()),
            },
            clock.clone(),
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
            clock,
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

fn set_mark(vault: &Vault, mark: i64) {
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute("UPDATE workspace_marks SET commit_seq = ?1", [mark])?;
            Ok(())
        })
        .unwrap();
}

fn manual(destination: &Path, scope: PackageScope) -> BackupRequest<'_> {
    BackupRequest {
        destination,
        scope,
        policy: BackupPolicy::Manual,
        policy_version: 1,
        config_version: 1,
        tz_offset_min: 0,
        shared_dependencies: None,
        journal_mark: None,
    }
}

fn seed_publication_40(fixture: &Fixture) -> BackupGeneration {
    set_mark(&fixture.vault, 40);
    let published = publish(
        fixture,
        &manual(&fixture.destination, PackageScope::Library),
    );
    assert_eq!(published.commit_seq, 40);
    set_mark(&fixture.vault, 41);
    published
}

fn publish(fixture: &Fixture, req: &BackupRequest<'_>) -> BackupGeneration {
    Backup::new(&fixture.vault, fixture.clock.as_ref())
        .run(
            Uuid::new_v4(),
            req,
            &CodecRegistry::default(),
            &AtomicBool::new(false),
        )
        .unwrap()
}

/// Phần đầu của lượt sao lưu kế: kiểm đủ các bản, hòa giải chỉ dấu, độ phủ và dọn; chưa chụp gì. Lượt hỏi
/// trạng thái không làm việc này (P-G59).
fn recover(
    vault: &Vault,
    clock: &TestClock,
    req: &BackupRequest<'_>,
) -> Result<BackupStatus, AppError> {
    let backup = Backup::new(vault, clock);
    let source = support::source(vault, req.scope)?;
    let inventory = backup.recover(
        &backup_root(vault, req),
        source,
        &CodecRegistry::default(),
        StagingIo(Some(clock)),
        |_| Ok(()),
    )?;
    Ok(inventory.status(source, backup.settled_state(req, &inventory)?))
}

fn backup_root(vault: &Vault, req: &BackupRequest<'_>) -> PathBuf {
    let base = req.destination.canonicalize().unwrap();
    support::root(
        StagingIo(None),
        &base,
        support::source(vault, req.scope).unwrap(),
    )
    .unwrap()
}

// Nghiệm thu P-A16 ca 1: biên ngắt đầu tiên phải nằm trước mọi lần ghi.
#[test]
fn c01_first_stop_precedes_any_destination_write() {
    let fixture = Fixture::new();
    let previous = seed_publication_40(&fixture);
    let req = manual(&fixture.destination, PackageScope::Library);
    let root = backup_root(&fixture.vault, &req);
    let backup = Backup::new(&fixture.vault, fixture.clock.as_ref());
    let cancel = AtomicBool::new(true);
    let job = Uuid::new_v4();
    let before = fs::read_dir(&root).unwrap().count();
    let error = backup
        .run(job, &req, &CodecRegistry::default(), &cancel)
        .unwrap_err();
    assert_eq!(error.code, "op.cancelled");
    assert_eq!(
        fixture.vault.job_status(job).unwrap_err().code,
        "notfound.object"
    );
    assert_eq!(fs::read_dir(&root).unwrap().count(), before);
    assert_eq!(coverage(&fixture.vault), [40]);
    assert_eq!(backup.status(&req).unwrap().generations, [previous]);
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
    let req = manual(&fixture.destination, PackageScope::Library);
    let backup = Backup::new(&fixture.vault, fixture.clock.as_ref());
    let mut committed = false;
    let generation = backup
        .run_observed(
            Uuid::new_v4(),
            &req,
            &CodecRegistry::default(),
            &AtomicBool::new(false),
            &mut |boundary| {
                if matches!(boundary, Boundary::Capture(Phase::AfterAsset)) && !committed {
                    fixture.vault.write(DbFile::Workspace, |tx| {
                        tx.execute(
                            "DELETE FROM asset_versions WHERE asset_id = ?1",
                            [assets[1].as_bytes()],
                        )?;
                        tx.execute(
                            "DELETE FROM asset_items WHERE asset_id = ?1",
                            [assets[1].as_bytes()],
                        )?;
                        Ok(())
                    })?;
                    committed = true;
                }
                Ok(())
            },
            |path| fs2::available_space(path),
        )
        .unwrap();
    assert!(committed);
    assert_eq!(fixture.mark(), 42);
    assert_eq!(
        complete_staged_assets(&generation.directory.join(BACKUP_PACKAGE)),
        3
    );
    assert_eq!(generation.commit_seq, 41);
    assert_eq!(coverage(&fixture.vault), [41]);
    assert_eq!(backup.status(&req).unwrap().state, BackupState::Pending);
}

fn independent_doc(vault: &Vault) -> (Editor, DocTarget) {
    let editor = Editor::new(vault.clone());
    let context_id = vault
        .read(DbFile::Workspace, |conn| {
            let id: [u8; 16] = conn.query_row(
                "SELECT context_id FROM contexts WHERE context_kind='library'",
                [],
                |row| row.get(0),
            )?;
            Ok(ContextId(Uuid::from_bytes(id)))
        })
        .unwrap();
    let created = editor
        .ed_doc_create(EdDocCreateReq {
            op_id: OpId::new(),
            context_id,
            volume_id: None,
            title: "Bản thảo".into(),
            doc_kind: DocKind::Prose,
            language_tag: "vi".into(),
        })
        .unwrap();
    (
        editor,
        DocTarget {
            doc_id: created.doc_id,
            context_id,
        },
    )
}

fn open_doc(target: DocTarget) -> EdDocOpenReq {
    EdDocOpenReq {
        continue_writing: false,
        target,
        pane_id: "primary".into(),
        is_main_pane: true,
        workspace_key: Some("writing".into()),
    }
}

// Nghiệm thu P-A16 ca 9: lần chốt Doc thật gặp đầy đĩa trước commit 42.
#[test]
fn c09_workspace_full_preserves_mark_and_pending_text() {
    let fixture = Fixture::new();
    let (editor, target) = independent_doc(&fixture.vault);
    let previous = seed_publication_40(&fixture);
    let request = open_doc(target);
    let initial = editor.ed_doc_open(open_doc(target)).unwrap();
    let token = editor
        .acquire_edit_rights(target, &request.pane_id)
        .unwrap();
    fixture
        .vault
        .write(DbFile::Workspace, |tx| {
            let pages: i64 = tx.pragma_query_value(None, "page_count", |row| row.get(0))?;
            let maximum: i64 =
                tx.pragma_update_and_check(None, "max_page_count", pages, |row| row.get(0))?;
            assert_eq!(maximum, pages);
            Ok(())
        })
        .unwrap();
    // Mở Doc chính đã có thể ghi hoạt động; gieo mốc ngay trước lượt lưu cần thử.
    set_mark(&fixture.vault, 41);
    let new_text = (0_u32..16_384)
        .map(|index| format!("{:x}", Sha256::digest(index.to_le_bytes())))
        .collect::<String>();
    let mut pending_text = Some(serde_json::json!({
        "type": "doc",
        "content": [{
            "type": "paragraph",
            "attrs": {"id": "paragraph-1"},
            "content": [{"type": "text", "text": new_text}]
        }]
    }));
    let result = editor.ed_doc_save(EdDocSaveReq {
        op_id: OpId::new(),
        target,
        pane_id: request.pane_id,
        edit_token: token,
        expected_rev: initial.revision_id,
        save_kind: SaveKind::SessionEnd,
        content: pending_text.as_ref().unwrap().clone(),
    });
    let backup = Backup::new(&fixture.vault, fixture.clock.as_ref());
    let error = backup
        .after_save(result, || {
            pending_text.take();
            panic!("Backup scheduled before durable save");
        })
        .unwrap_err();
    assert_eq!(error.code, "db.disk_full");
    assert_eq!(fixture.mark(), 41);
    assert_eq!(
        editor
            .ed_doc_open(EdDocOpenReq {
                continue_writing: false,
                is_main_pane: false,
                ..open_doc(target)
            })
            .unwrap()
            .revision_id,
        initial.revision_id
    );
    assert!(pending_text.is_some());
    let req = manual(&fixture.destination, PackageScope::Library);
    assert_eq!(backup.status(&req).unwrap().generations, [previous]);
    assert_eq!(coverage(&fixture.vault), [40]);
}
