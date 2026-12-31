use std::{
    fs,
    num::NonZeroU32,
    path::{Path, PathBuf},
};

use rusqlite::params;
use uuid::Uuid;

use super::{RebuildFolderRequest, vault_folder_relink, vault_rebuild_folder};
use crate::{
    common::id::{ContextId, OpId},
    foundation::{
        n1_vault::{
            assets::AssetInput,
            backup::{Backup, BackupGeneration, BackupPolicy, BackupRequest},
            object_registry::create_object,
            opening::{VaultOpenReq, VaultStatusReq, vault_open, vault_status},
            package::{CodecRegistry, PackageScope, open_package},
            storage::{DbFile, Vault},
        },
        n3_editor::{DocKind, EdDocCreateReq, create_doc},
        n5_search::{SearchIndex, SearchProjectors, update_search_index},
    },
};

mod file_ops;
mod relink;
mod restore;
pub(crate) use restore::revision_order;

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("lilikan-rebuild-{}", Uuid::new_v4()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn folder(&self, name: &str) -> PathBuf {
        let path = self.0.join(name);
        fs::create_dir(&path).unwrap();
        path
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn workspace_request(root: &Path, directory: &str, folder: Option<&Path>) -> VaultOpenReq {
    VaultOpenReq {
        op_id: OpId::new(),
        workspace_directory: root.join(directory).to_str().unwrap().to_owned(),
        vault_folder: folder.map(|folder| folder.to_str().unwrap().to_owned()),
    }
}

fn request(destination: &Path) -> RebuildFolderRequest<'_> {
    RebuildFolderRequest {
        destination,
        job_id: Uuid::new_v4(),
        policy_version: 1,
        config_version: 1,
    }
}

fn publish_library(vault: &Vault, destination: &Path) -> BackupGeneration {
    Backup::new(vault, &crate::common::clock::TestClock::new(1))
        .run(
            Uuid::new_v4(),
            &BackupRequest {
                destination,
                scope: PackageScope::Library,
                policy: BackupPolicy::FullLibrary,
                policy_version: 1,
                config_version: 1,
                tz_offset_min: 0,
                shared_dependencies: None,
                journal_last_write: None,
            },
            &CodecRegistry::default(),
            &std::sync::atomic::AtomicBool::new(false),
        )
        .unwrap()
}

fn rebuilt_generation(vault: &Vault, req: &RebuildFolderRequest<'_>, vault_id: Uuid) -> PathBuf {
    req.destination
        .join("backup")
        .join(vault_id.to_string())
        .join("library")
        .join(library_scope(vault).to_string())
        .join(format!("1-{}", req.job_id))
}

fn publish_for_relink(vault: &Vault, destination: &Path, rebuild: bool) -> PathBuf {
    if !rebuild {
        return publish_library(vault, destination).directory;
    }
    let req = request(destination);
    let manifest = vault_rebuild_folder(vault, &req, &CodecRegistry::default()).unwrap();
    rebuilt_generation(vault, &req, manifest.vault_id.unwrap())
}

fn library_scope(vault: &Vault) -> Uuid {
    vault
        .read(DbFile::Workspace, |conn| {
            Ok(Uuid::from_bytes(conn.query_row(
                "SELECT scope_id FROM scopes WHERE scope_kind = 'library'",
                [],
                |row| row.get(0),
            )?))
        })
        .unwrap()
}

fn add_images(vault: &Vault) -> Vec<(String, Vec<u8>)> {
    let scope = library_scope(vault);
    (1..=3)
        .map(|index| {
            let bytes = vec![index; 250];
            let staged = vault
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
            let hash = vault
                .write(DbFile::Workspace, |tx| {
                    let image = vault.publish_asset(tx, staged)?;
                    let id = Uuid::new_v4();
                    create_object(tx, id, "asset", Some(scope), 1)?;
                    tx.execute(
                "INSERT INTO asset_items (asset_id, owner_scope_id, display_name, created_utc_ms)
                 VALUES (?1, ?2, 'Ảnh', 1)", params![id.as_bytes(), scope.as_bytes()],
            )?;
                    tx.execute(
                        "INSERT INTO asset_versions (asset_id, ver, sha256, created_utc_ms)
                 VALUES (?1, 1, ?2, 1)",
                        params![id.as_bytes(), image.sha256],
                    )?;
                    Ok(image.sha256)
                })
                .unwrap();
            (hash, bytes)
        })
        .collect()
}

fn add_draft(vault: &Vault) -> (Uuid, Uuid) {
    vault
        .write(DbFile::Workspace, |tx| {
            let context_id = ContextId::from_bytes(tx.query_row(
                "SELECT context_id FROM contexts WHERE context_kind = 'library'",
                [],
                |row| row.get(0),
            )?);
            let doc_id = create_doc(
                tx,
                EdDocCreateReq {
                    op_id: OpId::new(),
                    context_id,
                    volume_id: None,
                    title: "Bản thảo".to_owned(),
                    doc_kind: DocKind::Prose,
                    language_tag: "vi".to_owned(),
                },
            )?
            .doc_id;
            let head = Uuid::from_bytes(tx.query_row(
                "SELECT working_revision_id FROM doc_heads WHERE doc_id = ?1",
                [doc_id.to_bytes()],
                |row| row.get(0),
            )?);
            Ok((doc_id.0, head))
        })
        .unwrap()
}

fn cursor(vault: &Vault) -> (String, i64) {
    vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT state, last_seq FROM event_consumers WHERE consumer_key = 'search'",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )?)
        })
        .unwrap()
}

fn index_generation(vault: &Vault) -> i64 {
    vault
        .read(DbFile::Index, |conn| {
            Ok(conn.query_row(
                "SELECT generation FROM search_meta WHERE singleton = 1",
                [],
                |row| row.get(0),
            )?)
        })
        .unwrap()
}

fn assert_no_staging(root: &Path) {
    assert!(fs::read_dir(root).unwrap().all(|entry| {
        !entry
            .unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with(".tmp-")
    }));
}

// Nghiệm thu P-A17, ca 8: chỉ đổi đích và để N5 bắt kịp đầu đã lưu.
#[test]
fn relinks_a_moved_folder_and_schedules_the_index() {
    let fixture = Fixture::new();
    let old = fixture.folder("old");
    let new = fixture.0.join("new");
    let (vault, opened) =
        vault_open(workspace_request(&fixture.0, "workspace", Some(&old))).unwrap();
    let (_, expected_head) = add_draft(&vault);
    let index = SearchIndex::bind(&vault, SearchProjectors::default()).unwrap();
    let limit = NonZeroU32::MIN;
    update_search_index(&index, limit, 1).unwrap();
    let (state, last_seq) = cursor(&vault);
    assert_eq!(state, "running");
    assert!(last_seq > 0);
    let generation = index_generation(&vault);
    let codecs = CodecRegistry::default();
    let earlier = publish_library(&vault, &old);
    let pointer = earlier.directory.parent().unwrap().join("current.json");
    let earlier_pointer = fs::read(&pointer).unwrap();
    add_images(&vault);
    let published = publish_library(&vault, &old);
    assert!(published.commit_seq > earlier.commit_seq);
    // Ngắt giữa công bố tên thế hệ và cập nhật chỉ dấu: tên mới đã công bố.
    fs::write(&pointer, &earlier_pointer).unwrap();
    let manifest = published.package_directory().join("manifest.json");
    let canonical_old = old.canonicalize().unwrap();
    let relative = manifest.strip_prefix(&canonical_old).unwrap();
    let pointer = pointer.strip_prefix(&canonical_old).unwrap();
    let original_bytes = fs::read(&manifest).unwrap();
    drop((index, vault));
    fs::rename(&old, &new).unwrap();

    let (vault, opened_again) =
        vault_open(workspace_request(&fixture.0, "workspace", None)).unwrap();
    assert!(!opened_again.status.folder_exists);
    let read = Backup::new(&vault, &crate::common::clock::TestClock::new(1))
        .published_library_manifest(&new, &codecs)
        .unwrap()
        .unwrap();
    assert_eq!(read.snapshot_commit_seq, published.commit_seq);
    assert_eq!(
        vault_folder_relink(&vault, &new, &codecs).unwrap(),
        opened.vault_id.unwrap()
    );
    assert!(!old.exists());
    assert_eq!(fs::read(new.join(relative)).unwrap(), original_bytes);
    assert_eq!(fs::read(new.join(pointer)).unwrap(), earlier_pointer);
    let status = vault_status(&vault, VaultStatusReq { path: None }).unwrap();
    assert_eq!(status.vault_folder.as_deref(), new.to_str());
    assert!(status.folder_exists);
    assert_eq!(cursor(&vault), ("rebuild_needed".to_owned(), last_seq));
    let index = SearchIndex::bind(&vault, SearchProjectors::default()).unwrap();
    update_search_index(&index, limit, 2).unwrap();
    assert_eq!(cursor(&vault), ("running".to_owned(), last_seq));
    assert_eq!(index_generation(&vault), generation + 1);
    let actual_head = vault
        .read(DbFile::Workspace, |conn| {
            Ok(Uuid::from_bytes(conn.query_row(
                "SELECT working_revision_id FROM doc_heads",
                [],
                |row| row.get(0),
            )?))
        })
        .unwrap();
    assert_eq!(actual_head, expected_head);
    vault_folder_relink(&vault, &new, &codecs).unwrap();
    assert_eq!(cursor(&vault), ("running".to_owned(), last_seq));
}

// Nghiệm thu P-A17, ca 9: bộ tệp hợp lệ của kho khác không cập nhật đường dẫn hay con trỏ.
#[test]
fn rejects_a_different_vault_id_without_changes() {
    let fixture = Fixture::new();
    let original = fixture.folder("old");
    let archived = fixture.folder("archived");
    let other = fixture.folder("other");
    let (vault, _) =
        vault_open(workspace_request(&fixture.0, "workspace", Some(&original))).unwrap();
    let (foreign, _) = vault_open(workspace_request(&fixture.0, "foreign", Some(&other))).unwrap();
    vault.register_event_consumer("search", 1).unwrap();
    let before = cursor(&vault);
    let codecs = CodecRegistry::default();
    for (destination, rebuild) in [(&archived, false), (&other, true)] {
        let generation = publish_for_relink(&foreign, destination, rebuild);
        let manifest = generation.join("package").join("manifest.json");
        let bytes = fs::read(&manifest).unwrap();

        assert_eq!(
            vault_folder_relink(&vault, destination, &codecs)
                .unwrap_err()
                .code,
            "vault.id_mismatch"
        );
        assert_eq!(cursor(&vault), before);
        let status = vault_status(&vault, VaultStatusReq { path: None }).unwrap();
        assert_eq!(status.vault_folder.as_deref(), original.to_str());
        assert_eq!(fs::read(manifest).unwrap(), bytes);
    }
}

#[test]
fn rejects_a_folder_with_only_an_unpublished_generation() {
    let fixture = Fixture::new();
    let original = fixture.folder("old");
    let destination = fixture.folder("new");
    let rebuilt = fixture.folder("rebuilt");
    let (vault, _) =
        vault_open(workspace_request(&fixture.0, "workspace", Some(&original))).unwrap();
    vault.register_event_consumer("search", 1).unwrap();
    let before = cursor(&vault);
    for (directory, rebuild) in [(&destination, false), (&rebuilt, true)] {
        let published = publish_for_relink(&vault, directory, rebuild);
        let unpublished = published.with_file_name(format!(".tmp-{}", Uuid::new_v4()));
        fs::rename(published, &unpublished).unwrap();
        assert_eq!(
            vault_folder_relink(&vault, directory, &CodecRegistry::default())
                .unwrap_err()
                .code,
            "io.unreadable"
        );
        assert_eq!(cursor(&vault), before);
        let status = vault_status(&vault, VaultStatusReq { path: None }).unwrap();
        assert_eq!(status.vault_folder.as_deref(), original.to_str());
        assert!(unpublished.join("package").join("manifest.json").is_file());
    }
}

// Nghiệm thu P-A17, ca 10: mở lại bằng bộ đọc và đối chiếu các byte ảnh gốc.
#[test]
fn rebuilds_a_complete_folder_from_workspace() {
    let fixture = Fixture::new();
    let original = fixture.folder("old");
    let destination = fixture.folder("new");
    let (vault, opened) =
        vault_open(workspace_request(&fixture.0, "workspace", Some(&original))).unwrap();
    let (id, head) = add_draft(&vault);
    let expected = add_images(&vault);
    let codecs = CodecRegistry::default();
    let workspace_marks = || {
        vault
            .read(DbFile::Workspace, |db| {
                db.query_row(
            "SELECT commit_seq, (SELECT count(*) FROM backup_publications) FROM workspace_marks",
            [],
            |row| Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?)),
        ).map_err(Into::into)
            })
            .unwrap()
    };
    let marks = workspace_marks();

    let req = request(&destination);
    let manifest = vault_rebuild_folder(&vault, &req, &codecs).unwrap();
    let generation = rebuilt_generation(&vault, &req, opened.vault_id.unwrap());
    let package = generation.join("package");
    let verified = open_package(&package, &codecs).unwrap();
    assert_eq!(manifest, verified.manifest);
    assert_eq!(manifest.vault_id, opened.vault_id);
    let current: serde_json::Value =
        serde_json::from_slice(&fs::read(generation.with_file_name("current.json")).unwrap())
            .unwrap();
    assert_eq!(current, serde_json::json!({"number": 1, "id": req.job_id}));
    assert_eq!(workspace_marks(), marks);
    for uuid in [id, head] {
        assert!(
            verified
                .records
                .iter()
                .any(|row| row["id"] == uuid.to_string())
        );
    }
    for (hash, bytes) in expected {
        let entry = manifest
            .files
            .iter()
            .find(|entry| entry.sha256 == hash)
            .unwrap();
        assert_eq!(fs::read(package.join(&entry.path)).unwrap(), bytes);
        assert_eq!(
            fs::read(vault.directory().join(&entry.path)).unwrap(),
            bytes
        );
    }
    assert_no_staging(&fixture.0);
}

#[test]
fn rebuild_keeps_an_unrelated_sibling_named_like_old_staging() {
    let fixture = Fixture::new();
    let original = fixture.folder("old");
    let destination = fixture.folder("Drafts");
    let unrelated = fixture.folder(".tmp-Drafts~");
    fs::write(unrelated.join("keep.txt"), b"draft by the author").unwrap();
    let (vault, _) =
        vault_open(workspace_request(&fixture.0, "workspace", Some(&original))).unwrap();

    vault_rebuild_folder(&vault, &request(&destination), &CodecRegistry::default()).unwrap();
    assert_eq!(fs::read_dir(&unrelated).unwrap().count(), 1);
    assert_eq!(
        fs::read(unrelated.join("keep.txt")).unwrap(),
        b"draft by the author"
    );
}

#[test]
fn relinks_a_folder_rebuilt_from_the_same_workspace_after_moving_it() {
    let fixture = Fixture::new();
    let old = fixture.folder("old");
    let rebuilt = fixture.folder("rebuilt");
    let moved = fixture.0.join("moved");
    let (vault, opened) =
        vault_open(workspace_request(&fixture.0, "workspace", Some(&old))).unwrap();
    let (doc, head) = add_draft(&vault);
    let index = SearchIndex::bind(&vault, SearchProjectors::default()).unwrap();
    update_search_index(&index, NonZeroU32::MIN, 1).unwrap();
    let (_, last_seq) = cursor(&vault);
    let codecs = CodecRegistry::default();
    let manifest = vault_rebuild_folder(&vault, &request(&rebuilt), &codecs).unwrap();
    assert_eq!(manifest.vault_id, opened.vault_id);
    drop((index, vault));
    fs::rename(old, fixture.0.join("old-retained")).unwrap();
    fs::rename(rebuilt, &moved).unwrap();

    let (vault, _) = vault_open(workspace_request(&fixture.0, "workspace", None)).unwrap();
    assert_eq!(
        vault_folder_relink(&vault, &moved, &codecs).unwrap(),
        opened.vault_id.unwrap()
    );
    assert_eq!(cursor(&vault), ("rebuild_needed".to_owned(), last_seq));
    let status = vault_status(&vault, VaultStatusReq { path: None }).unwrap();
    assert_eq!(status.vault_folder.as_deref(), moved.to_str());
    let actual_head = vault
        .read(DbFile::Workspace, |db| {
            Ok(Uuid::from_bytes(db.query_row(
                "SELECT working_revision_id FROM doc_heads WHERE doc_id = ?1",
                [doc.as_bytes()],
                |row| row.get(0),
            )?))
        })
        .unwrap();
    assert_eq!(actual_head, head);
    assert!(fixture.0.join("old-retained").is_dir());
}

// Nghiệm thu P-A17, ca 11: đích có nội dung bị từ chối trước khi dựng vùng tạm.
#[test]
fn rejects_a_nonempty_destination_before_staging() {
    let fixture = Fixture::new();
    let original = fixture.folder("old");
    let destination = fixture.folder("new");
    fs::write(destination.join("keep.txt"), b"keep").unwrap();
    let (vault, _) =
        vault_open(workspace_request(&fixture.0, "workspace", Some(&original))).unwrap();
    let error = vault_rebuild_folder(&vault, &request(&destination), &CodecRegistry::default())
        .err()
        .unwrap();
    assert_eq!(error.code, "conflict.state");
    // Nghiệm thu P-E90, ca 6: nói rõ là thư mục đã có tệp.
    assert_eq!(error.fields.unwrap()[0].reason_key, "folder_not_empty");
    assert_eq!(fs::read(destination.join("keep.txt")).unwrap(), b"keep");
    assert_eq!(fs::read_dir(&destination).unwrap().count(), 1);
    assert_no_staging(&fixture.0);
}
