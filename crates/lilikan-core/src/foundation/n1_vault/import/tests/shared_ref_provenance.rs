//! Bộ thử nghiệm thu P-A37: dấu nguồn và tham chiếu Dùng chung qua sao lưu, nhập và dựng lại.

use std::{collections::BTreeMap, sync::atomic::AtomicBool};

use rusqlite::{Connection, OptionalExtension, params};

use super::*;
use crate::{
    common::{
        breakpoint::{is_breakpoint, with_breakpoints},
        clock::SystemClock,
    },
    foundation::n1_vault::{
        backup::{Backup, BackupPolicy, BackupRequest},
        object_registry::create_object,
        package::{PackageManifest, open_package},
        provenance::{
            NewProvenance, Provenance, ProvenanceOperation, list_provenance, record_provenance,
        },
        rebuild::{
            RestoreIdentity, RestoreRegistration, RestoreRegistry, RestoreVaultRequest,
            VerifiedWorkspace, vault_backup_restore,
        },
    },
    foundation::n2_library::shared_refs::{list_shared_refs, list_using_scopes},
};

mod moved_draft;

struct TestRegistry(PathBuf);

impl RestoreRegistry for TestRegistry {
    fn lookup(&self, _: &RestoreIdentity) -> Result<Option<RestoreRegistration>, AppError> {
        Ok(None)
    }

    fn reserve(&self, identity: &RestoreIdentity) -> Result<RestoreRegistration, AppError> {
        Ok(RestoreRegistration::Reserved(
            identity.source_vault_id.unwrap_or_else(Uuid::new_v4),
        ))
    }

    fn publish(&self, workspace: VerifiedWorkspace<'_>) -> Result<(), AppError> {
        Ok(fs::rename(workspace.directory(), &self.0)?)
    }
}

#[derive(Debug, PartialEq, Eq)]
struct ReviewRow {
    item_id: Uuid,
    scope_id: Uuid,
    source_part: String,
    item_kind: String,
    dedupe_key: String,
    target_id: Option<Uuid>,
    target_kind: Option<String>,
    state: String,
    payload: Option<String>,
    created_utc_ms: i64,
    resolved_utc_ms: Option<i64>,
}

fn library_scope(db: &Connection) -> Uuid {
    db.query_row(
        "SELECT scope_id FROM scopes WHERE scope_kind = 'library'",
        [],
        |row| row.get::<_, [u8; 16]>(0).map(Uuid::from_bytes),
    )
    .unwrap()
}

fn library_context(db: &Connection, library: Uuid) -> Uuid {
    db.query_row(
        "SELECT context_id FROM contexts WHERE scope_id = ?1 AND context_kind = 'library'",
        [library.as_bytes()],
        |row| row.get::<_, [u8; 16]>(0).map(Uuid::from_bytes),
    )
    .unwrap()
}

fn story_with_doc(vault: &Vault, now: i64) -> (Uuid, Uuid, Uuid) {
    let story = lib_story_create(vault, LibStoryCreateReq { op_id: OpId::new() }, now)
        .unwrap()
        .story_id;
    let chapter = lib_chapter_create(
        vault,
        LibChapterCreateReq {
            op_id: OpId::new(),
            story_id: story,
            context_id: None,
            volume_id: None,
        },
        now + 1,
    )
    .unwrap();
    (story.0, chapter.chapter_id.0, chapter.doc_id.0)
}

fn ensure_library(tx: &rusqlite::Transaction<'_>, now: i64) -> Result<Uuid, AppError> {
    let library = tx
        .query_row(
            "SELECT scope_id FROM scopes WHERE scope_kind = 'library'",
            [],
            |row| row.get::<_, [u8; 16]>(0).map(Uuid::from_bytes),
        )
        .optional()?;
    match library {
        Some(id) => Ok(id),
        None => {
            let id = Uuid::new_v4();
            let ctx = Uuid::new_v4();
            create_object(tx, id, "library", None, now)?;
            create_object(tx, ctx, "context", Some(id), now)?;
            tx.execute(
                "INSERT INTO scopes (scope_id, scope_kind, created_utc_ms) VALUES (?1, 'library', ?2)",
                params![id.as_bytes(), now],
            )?;
            tx.execute(
                "INSERT INTO contexts (context_id, scope_id, context_kind, name, created_utc_ms)
                 VALUES (?1, ?2, 'library', 'Library', ?3)",
                params![ctx.as_bytes(), id.as_bytes(), now],
            )?;
            Ok(id)
        }
    }
}

fn seed_library_doc(vault: &Vault, now: i64) -> (Uuid, Uuid) {
    vault
        .write(DbFile::Workspace, |tx| {
            let library = ensure_library(tx, now)?;
            let context = library_context(tx, library);
            let doc = Uuid::new_v4();
            let version = Uuid::new_v4();
            let revision = Uuid::new_v4();
            create_object(tx, doc, "doc", Some(library), now)?;
            create_object(tx, version, "doc_version", Some(library), now)?;
            let content = json!({"type": "doc", "content": []});
            let blob = ContentBlob::from_content(content.clone())?;
            crate::foundation::n4_versions::rebuild_rows::restore_blob(tx, blob.key(), &content)?;
            tx.execute(
                "INSERT INTO docs (doc_id, title, doc_kind, language_tag, created_utc_ms, updated_utc_ms)
                 VALUES (?1, 'Shared note', 'material', 'vi', ?2, ?2)",
                params![doc.as_bytes(), now],
            )?;
            tx.execute(
                "INSERT INTO doc_versions (version_id, doc_id, version_no, label, created_utc_ms)
                 VALUES (?1, ?2, 1, 'main', ?3)",
                params![version.as_bytes(), doc.as_bytes(), now],
            )?;
            tx.execute(
                "INSERT INTO doc_revisions
                     (revision_id, doc_id, version_id, context_id, content_key, save_kind,
                      is_content_write, saved_utc_ms, write_seq)
                 VALUES (?1, ?2, ?3, ?4, ?5, 'manual', 1, ?6, 1)",
                params![
                    revision.as_bytes(),
                    doc.as_bytes(),
                    version.as_bytes(),
                    context.as_bytes(),
                    blob.key(),
                    now,
                ],
            )?;
            tx.execute(
                "INSERT INTO doc_version_tips (context_id, doc_id, version_id, revision_id)
                 VALUES (?1, ?2, ?3, ?4)",
                params![
                    context.as_bytes(),
                    doc.as_bytes(),
                    version.as_bytes(),
                    revision.as_bytes(),
                ],
            )?;
            tx.execute(
                "INSERT INTO doc_heads
                     (doc_id, context_id, main_version_id, working_revision_id,
                      last_content_write_utc_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    doc.as_bytes(),
                    context.as_bytes(),
                    version.as_bytes(),
                    revision.as_bytes(),
                    now,
                ],
            )?;
            Ok((library, doc))
        })
        .unwrap()
}

pub(super) fn seed_library_asset(vault: &Vault, root: &Path, now: i64) -> Uuid {
    let bytes = b"fake-png-bytes-for-p-a37";
    let sha256 = format!("{:x}", Sha256::digest(bytes));
    let asset_dir = root.join("vault/assets").join(&sha256[..2]);
    fs::create_dir_all(&asset_dir).unwrap();
    fs::write(asset_dir.join(&sha256), bytes).unwrap();
    vault
        .write(DbFile::Workspace, |tx| {
            let library = library_scope(tx);
            let asset = Uuid::new_v4();
            create_object(tx, asset, "asset", Some(library), now)?;
            tx.execute(
                "INSERT INTO asset_objects (sha256, byte_size, mime_type, first_seen_utc_ms)
                 VALUES (?1, ?2, 'image/png', ?3)",
                params![sha256, bytes.len() as i64, now],
            )?;
            tx.execute(
                "INSERT INTO asset_items
                     (asset_id, owner_scope_id, folder, display_name, current_ver, created_utc_ms)
                 VALUES (?1, ?2, 'images', 'Shared image', 1, ?3)",
                params![asset.as_bytes(), library.as_bytes(), now],
            )?;
            tx.execute(
                "INSERT INTO asset_versions (asset_id, ver, sha256, created_utc_ms)
                 VALUES (?1, 1, ?2, ?3)",
                params![asset.as_bytes(), sha256, now],
            )?;
            Ok(asset)
        })
        .unwrap()
}

fn add_ref(vault: &Vault, story: Uuid, object_id: Uuid, kind: &str, now: i64) {
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO scope_shared_refs (using_scope_id, object_id, object_kind, added_utc_ms)
                 VALUES (?1, ?2, ?3, ?4)",
                params![story.as_bytes(), object_id.as_bytes(), kind, now],
            )?;
            Ok(())
        })
        .unwrap();
}

fn capture_story(vault: &Vault, dest: &Path, story: Uuid) -> PathBuf {
    fs::create_dir_all(dest).unwrap();
    capture_package(
        vault,
        &CaptureRequest {
            destination: dest,
            job_id: Uuid::new_v4(),
            scope: PackageScope::Story(story),
            history: HistoryPolicy::Full,
            policy_version: 1,
            config_version: 1,
        },
        &CodecRegistry::default(),
        || false,
    )
    .unwrap()
    .directory
}

fn capture_library_item(vault: &Vault, dest: &Path, doc: Uuid) -> PathBuf {
    fs::create_dir_all(dest).unwrap();
    capture_package(
        vault,
        &CaptureRequest {
            destination: dest,
            job_id: Uuid::new_v4(),
            scope: PackageScope::LibraryItem(doc),
            history: HistoryPolicy::Full,
            policy_version: 1,
            config_version: 1,
        },
        &CodecRegistry::default(),
        || false,
    )
    .unwrap()
    .directory
}

fn restore_vault(target: &Fixture, package_dir: &Path, name: &str) -> Result<Vault, AppError> {
    let dest = target.root.join(name);
    let folder = target.root.join(format!("{name}-folder"));
    let staging = target.root.join(format!("{name}-staging"));
    fs::create_dir(&folder)?;
    let registry = TestRegistry(dest.clone());
    vault_backup_restore(
        &RestoreVaultRequest {
            job_id: Uuid::new_v4(),
            package_directory: package_dir,
            vault_folder: &folder,
            staging_root: &staging,
        },
        &RestoreCodecRegistry::default(),
        &registry,
    )?;
    Vault::open(&dest)
}

fn import_into(
    vault: &Vault,
    package_dir: &Path,
    job_id: Uuid,
    decisions: BTreeMap<Uuid, ImportDecision>,
) -> Result<ImportResult, AppError> {
    let codecs = RestoreCodecRegistry::default();
    let staged = stage_import_package(vault, package_dir, job_id, &codecs)?;
    vault_import(
        vault,
        staged,
        &codecs,
        &ImportRequest {
            decisions,
            allow_partial: false,
        },
    )
}

fn read_provenance(vault: &Vault, dest: Uuid) -> Vec<Provenance> {
    vault
        .write(DbFile::Workspace, |tx| list_provenance(tx, dest))
        .unwrap()
}

fn read_reviews(vault: &Vault) -> Vec<ReviewRow> {
    vault
        .read(DbFile::Workspace, |db| {
            let mut stmt = db.prepare(
                "SELECT item_id, scope_id, source_part, item_kind, dedupe_key, target_id,
                        target_kind, state, payload, created_utc_ms, resolved_utc_ms
                 FROM review_queue ORDER BY created_utc_ms, item_id",
            )?;
            let rows = stmt
                .query_map([], |row| {
                    Ok(ReviewRow {
                        item_id: Uuid::from_bytes(row.get(0)?),
                        scope_id: Uuid::from_bytes(row.get(1)?),
                        source_part: row.get(2)?,
                        item_kind: row.get(3)?,
                        dedupe_key: row.get(4)?,
                        target_id: row.get::<_, Option<[u8; 16]>>(5)?.map(Uuid::from_bytes),
                        target_kind: row.get(6)?,
                        state: row.get(7)?,
                        payload: row.get(8)?,
                        created_utc_ms: row.get(9)?,
                        resolved_utc_ms: row.get(10)?,
                    })
                })?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            Ok(rows)
        })
        .unwrap()
}

fn shared_ref_count(vault: &Vault, scope: Uuid, object_id: Uuid) -> i64 {
    vault
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT count(*) FROM scope_shared_refs
                 WHERE using_scope_id = ?1 AND object_id = ?2",
                params![scope.as_bytes(), object_id.as_bytes()],
                |row| row.get(0),
            )?)
        })
        .unwrap()
}

fn object_state(vault: &Vault, id: Uuid) -> Option<(String, String, String)> {
    vault
        .read(DbFile::Workspace, |db| {
            Ok(db
                .query_row(
                    "SELECT kind, lifecycle, presence FROM objects WHERE object_id = ?1",
                    [id.as_bytes()],
                    |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
                )
                .optional()?)
        })
        .unwrap()
}

fn rewrite_package_records(
    package_dir: &Path,
    transform: impl FnOnce(&mut PackageManifest, &mut Vec<Value>, &mut BTreeMap<String, Value>),
) {
    let mut header: PackageManifest =
        serde_json::from_slice(&fs::read(package_dir.join("manifest.json")).unwrap()).unwrap();
    let mut records_by_file: Vec<(String, Vec<Value>)> = Vec::new();
    let mut all_records = Vec::new();
    let mut content_map = BTreeMap::new();
    for file in header.files.clone() {
        if file.kind == crate::foundation::n1_vault::package::PackageFileKind::Records {
            let text = fs::read_to_string(package_dir.join(&file.path)).unwrap();
            let rows: Vec<Value> = text
                .lines()
                .map(|line| serde_json::from_str(line).unwrap())
                .collect();
            all_records.extend(rows.clone());
            records_by_file.push((file.path, rows));
        } else if file.kind == crate::foundation::n1_vault::package::PackageFileKind::Content {
            let text = fs::read_to_string(package_dir.join(&file.path)).unwrap();
            for line in text.lines() {
                let row: Value = serde_json::from_str(line).unwrap();
                content_map.insert(row["content_key"].as_str().unwrap().to_owned(), row);
            }
        }
    }
    transform(&mut header, &mut all_records, &mut content_map);
    // Viết lại toàn bộ bản ghi vào một tệp core để gói test đơn giản và hợp lệ.
    let mut keep_files = Vec::new();
    for file in &header.files {
        match file.kind {
            crate::foundation::n1_vault::package::PackageFileKind::Records
            | crate::foundation::n1_vault::package::PackageFileKind::Content => {
                let path = package_dir.join(&file.path);
                if path.exists() {
                    fs::remove_file(path).unwrap();
                }
            }
            _ => keep_files.push(file.clone()),
        }
    }
    header.files = keep_files;
    let mut record_bytes = Vec::new();
    for row in &all_records {
        record_bytes.extend_from_slice(serde_json::to_string(row).unwrap().as_bytes());
        record_bytes.push(b'\n');
    }
    let core_path = package_dir.join(CORE);
    fs::create_dir_all(core_path.parent().unwrap()).unwrap();
    fs::write(&core_path, &record_bytes).unwrap();
    header
        .files
        .push(serde_json::from_value(entry(CORE, "records", &record_bytes)).unwrap());
    if !content_map.is_empty() {
        let mut content_bytes = Vec::new();
        for row in content_map.values() {
            content_bytes.extend_from_slice(serde_json::to_string(row).unwrap().as_bytes());
            content_bytes.push(b'\n');
        }
        let content_path = "content/000001.jsonl";
        let full = package_dir.join(content_path);
        fs::create_dir_all(full.parent().unwrap()).unwrap();
        fs::write(&full, &content_bytes).unwrap();
        header
            .files
            .push(serde_json::from_value(entry(content_path, "content", &content_bytes)).unwrap());
    }
    write_manifest(package_dir, &serde_json::to_value(&header).unwrap());
}

fn strip_doc_from_package(package_dir: &Path, doc: Uuid) {
    rewrite_package_records(package_dir, |manifest, records, content| {
        let doc_str = doc.to_string();
        let mut removed_content = BTreeSet::new();
        for row in records.iter() {
            if row["kind"] == "doc_revision"
                && row["doc_id"] == doc_str
                && let Some(key) = row["content_key"].as_str()
            {
                removed_content.insert(key.to_owned());
            }
        }
        records.retain(|row| match row["kind"].as_str() {
            Some("object") => row["object_id"] != doc_str,
            Some("doc") => row["id"] != doc_str,
            Some("doc_version" | "doc_revision" | "doc_head" | "doc_version_tip") => {
                row["doc_id"] != doc_str
            }
            _ => true,
        });
        // Chỉ bỏ content không còn revision nào trong gói trỏ tới.
        let still_used: BTreeSet<String> = records
            .iter()
            .filter(|row| row["kind"] == "doc_revision")
            .filter_map(|row| row["content_key"].as_str().map(str::to_owned))
            .collect();
        for key in removed_content {
            if !still_used.contains(&key) {
                content.remove(&key);
            }
        }
        manifest.external_endpoints.retain(|ep| ep.id != doc);
    });
}

// Nghiệm thu P-A37 ca 1 + ca B2 của PR #354: sao lưu và phục hồi thật giữ dấu nguồn copy.
#[test]
fn p_a37_01_b2_copy_provenance_roundtrips_through_backup_and_restore() {
    let source = Fixture::new();
    source.initialize_vault_id();
    let (_, _, x) = story_with_doc(source.vault(), 10);
    let (story_b, _, y) = story_with_doc(source.vault(), 20);
    let source_vault = Uuid::new_v4();
    let source_rev = Uuid::new_v4();
    let op_id = OpId::new();
    source
        .vault()
        .write(DbFile::Workspace, |tx| {
            record_provenance(
                tx,
                &NewProvenance {
                    dest_object_id: y,
                    source_object_id: x,
                    source_kind: "doc",
                    source_vault_id: Some(source_vault),
                    source_revision_id: Some(source_rev),
                    operation_kind: ProvenanceOperation::Copy,
                    operation_id: op_id,
                    recorded_utc_ms: 30,
                },
            )
        })
        .unwrap();
    let before = read_provenance(source.vault(), y);
    assert_eq!(before.len(), 1);

    let backup_dir = source.root.join("backup");
    fs::create_dir(&backup_dir).unwrap();
    let clock = SystemClock::default();
    let backup = Backup::new(source.vault(), &clock);
    let generation = backup
        .run(
            Uuid::new_v4(),
            &BackupRequest {
                destination: &backup_dir,
                scope: PackageScope::Story(story_b),
                policy: BackupPolicy::Manual,
                policy_version: 1,
                config_version: 1,
                tz_offset_min: 0,
                shared_dependencies: None,
                journal_mark: None,
            },
            &CodecRegistry::default(),
            &AtomicBool::new(false),
        )
        .unwrap();

    let pkg_dir = generation.package_directory();
    let pkg = open_package(&pkg_dir, &CodecRegistry::default()).unwrap();
    assert!(pkg.manifest.external_endpoints.iter().all(|ep| ep.id != x));

    let target = Fixture::new();
    let restored = restore_vault(&target, &pkg_dir, "restored").unwrap();
    let after = read_provenance(&restored, y);
    assert_eq!(after, before);
}

// Nghiệm thu P-A37 ca 1 (B4): nguồn X ở Thư viện ngoài gói Truyện B qua sao lưu và phục hồi thật.
#[test]
fn p_a37_01_library_source_copy_provenance_roundtrips_through_backup_and_restore() {
    let source = Fixture::new();
    source.initialize_vault_id();
    let (_, x) = seed_library_doc(source.vault(), 10);
    let (story_b, _, y) = story_with_doc(source.vault(), 20);
    let source_vault = Uuid::new_v4();
    let source_rev = Uuid::new_v4();
    let op_id = OpId::new();
    source
        .vault()
        .write(DbFile::Workspace, |tx| {
            record_provenance(
                tx,
                &NewProvenance {
                    dest_object_id: y,
                    source_object_id: x,
                    source_kind: "doc",
                    source_vault_id: Some(source_vault),
                    source_revision_id: Some(source_rev),
                    operation_kind: ProvenanceOperation::Copy,
                    operation_id: op_id,
                    recorded_utc_ms: 30,
                },
            )
        })
        .unwrap();
    let before = read_provenance(source.vault(), y);
    assert_eq!(before.len(), 1);

    let backup_dir = source.root.join("backup");
    fs::create_dir(&backup_dir).unwrap();
    let clock = SystemClock::default();
    let backup = Backup::new(source.vault(), &clock);
    let generation = backup
        .run(
            Uuid::new_v4(),
            &BackupRequest {
                destination: &backup_dir,
                scope: PackageScope::Story(story_b),
                policy: BackupPolicy::Manual,
                policy_version: 1,
                config_version: 1,
                tz_offset_min: 0,
                shared_dependencies: None,
                journal_mark: None,
            },
            &CodecRegistry::default(),
            &AtomicBool::new(false),
        )
        .unwrap();

    let pkg_dir = generation.package_directory();
    let pkg = open_package(&pkg_dir, &CodecRegistry::default()).unwrap();
    assert!(pkg.manifest.external_endpoints.iter().all(|ep| ep.id != x));
    assert!(
        pkg.records
            .iter()
            .all(|r| !(r["kind"] == "doc" && r["id"] == x.to_string()))
    );

    let target = Fixture::new();
    let restored = restore_vault(&target, &pkg_dir, "restored").unwrap();
    let after = read_provenance(&restored, y);
    assert_eq!(after, before);
}

// Nghiệm thu P-A37 ca 2: các trường NULL hợp lệ theo DDL đi qua gói giữ nguyên NULL.
#[test]
fn p_a37_02_nullable_provenance_fields_roundtrip() {
    let source = Fixture::new();
    let (story_b, _, y) = story_with_doc(source.vault(), 10);
    let prov_id = Uuid::new_v4();
    source
        .vault()
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO provenance (provenance_id, dest_object_id, operation_kind, recorded_utc_ms)
                 VALUES (?1, ?2, 'import', 42)",
                params![prov_id.as_bytes(), y.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let pkg_dir = capture_story(source.vault(), &source.root.join("pkg"), story_b);

    let target_restore = Fixture::new();
    let restored = restore_vault(&target_restore, &pkg_dir, "restored").unwrap();
    assert_eq!(
        read_provenance(&restored, y),
        vec![Provenance {
            provenance_id: prov_id,
            dest_object_id: y,
            source_object_id: None,
            source_kind: None,
            source_vault_id: None,
            source_revision_id: None,
            operation_kind: "import".into(),
            operation_id: None,
            recorded_utc_ms: 42,
        }]
    );

    let target_import = Fixture::new();
    target_import.initialize_vault_id();
    import_into(
        target_import.vault(),
        &pkg_dir,
        Uuid::new_v4(),
        BTreeMap::new(),
    )
    .unwrap();
    assert_eq!(
        read_provenance(target_import.vault(), y),
        vec![Provenance {
            provenance_id: prov_id,
            dest_object_id: y,
            source_object_id: None,
            source_kind: None,
            source_vault_id: None,
            source_revision_id: None,
            operation_kind: "import".into(),
            operation_id: None,
            recorded_utc_ms: 42,
        }]
    );
}

// Nghiệm thu P-A37 ca 3 (hồi quy, xanh trên mã cũ): tham chiếu Dùng chung có đích tại kho.
#[test]
fn p_a37_03_shared_ref_to_present_target_regression() {
    let source = Fixture::new();
    let (_, x) = seed_library_doc(source.vault(), 10);
    let (story_b, _, _) = story_with_doc(source.vault(), 20);
    add_ref(source.vault(), story_b, x, "doc", 50);

    let pkg_dir = capture_story(source.vault(), &source.root.join("pkg"), story_b);
    let target = Fixture::new();
    let restored = restore_vault(&target, &pkg_dir, "restored").unwrap();
    assert_eq!(shared_ref_count(&restored, story_b, x), 1);
    assert!(read_reviews(&restored).is_empty());
}

// Nghiệm thu P-A37 ca 4 & ca 6: gói cũ thiếu X tạo dòng giữ chỗ + việc Cần xử lý, nối lại đóng việc.
#[test]
fn p_a37_04_and_06_legacy_missing_shared_ref_and_reconnect() {
    let source = Fixture::new();
    let (_, x) = seed_library_doc(source.vault(), 10);
    let (story_b, _, _) = story_with_doc(source.vault(), 20);
    add_ref(source.vault(), story_b, x, "doc", 50);
    let story_pkg = capture_story(source.vault(), &source.root.join("story-pkg"), story_b);
    let library_item_pkg = capture_library_item(source.vault(), &source.root.join("lib-pkg"), x);
    strip_doc_from_package(&story_pkg, x);

    // Đường 1: xem trước + vault_import.
    let target = Fixture::new();
    target.initialize_vault_id();
    let preview = basic_preview(&target, &story_pkg).unwrap();
    assert!(
        preview
            .missing_endpoints
            .iter()
            .any(|ep| ep.id == x && ep.kind == "doc")
    );

    let job_id = Uuid::new_v4();
    import_into(target.vault(), &story_pkg, job_id, BTreeMap::new()).unwrap();
    assert_eq!(
        object_state(target.vault(), x),
        Some(("doc".into(), "active".into(), "outside_package".into()))
    );
    assert_eq!(shared_ref_count(target.vault(), story_b, x), 1);
    let listed = target
        .vault()
        .write(DbFile::Workspace, |tx| list_shared_refs(tx, story_b))
        .unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].object_id, x);
    assert_eq!(listed[0].lifecycle, "active");
    assert_eq!(listed[0].presence, "outside_package");
    let users = target
        .vault()
        .write(DbFile::Workspace, |tx| list_using_scopes(tx, x))
        .unwrap();
    assert_eq!(users.len(), 1);
    assert_eq!(users[0].using_scope_id, story_b);
    let reviews = read_reviews(target.vault());
    assert_eq!(reviews.len(), 1);
    let review = &reviews[0];
    assert_eq!(review.scope_id, story_b);
    assert_eq!(review.source_part, "n2");
    assert_eq!(review.item_kind, "shared_ref_missing");
    assert_eq!(review.dedupe_key, format!("shared:{story_b}:{x}"));
    assert_eq!(review.target_id, Some(story_b));
    assert_eq!(review.target_kind.as_deref(), Some("story"));
    assert_eq!(review.state, "open");
    assert!(review.resolved_utc_ms.is_none());
    let payload: Value = serde_json::from_str(review.payload.as_deref().unwrap()).unwrap();
    assert_eq!(payload["object_id"], x.to_string());
    assert_eq!(payload["reason"], "missing");

    // Thử lại cùng job_id giữ đúng 1 việc.
    import_into(target.vault(), &story_pkg, job_id, BTreeMap::new()).unwrap();
    let retried_reviews = read_reviews(target.vault());
    assert_eq!(retried_reviews.len(), 1);
    assert_eq!(retried_reviews[0].item_id, review.item_id);

    // Ca 6: nhập gói Thư viện có X thật nối lại cùng dòng giữ chỗ và đóng cùng việc một lần.
    import_into(
        target.vault(),
        &library_item_pkg,
        Uuid::new_v4(),
        BTreeMap::new(),
    )
    .unwrap();
    assert_eq!(
        object_state(target.vault(), x),
        Some(("doc".into(), "active".into(), "present".into()))
    );
    let reconnected_listed = target
        .vault()
        .write(DbFile::Workspace, |tx| list_shared_refs(tx, story_b))
        .unwrap();
    assert_eq!(reconnected_listed.len(), 1);
    assert_eq!(reconnected_listed[0].presence, "present");
    let closed_reviews = read_reviews(target.vault());
    assert_eq!(closed_reviews.len(), 1);
    assert_eq!(closed_reviews[0].item_id, review.item_id);
    assert_eq!(closed_reviews[0].state, "done");
    let resolved_at = closed_reviews[0].resolved_utc_ms.unwrap();
    // Gọi đóng lại trực tiếp không ghi đè mốc đóng của việc đã done.
    target
        .vault()
        .write(DbFile::Workspace, |tx| {
            crate::foundation::n2_library::review::resolve_shared_ref_missing(
                tx,
                x,
                resolved_at + 999,
            )
        })
        .unwrap();
    import_into(
        target.vault(),
        &library_item_pkg,
        Uuid::new_v4(),
        BTreeMap::new(),
    )
    .unwrap();
    assert_eq!(
        read_reviews(target.vault())[0].resolved_utc_ms,
        Some(resolved_at)
    );

    // Đường 2: vault_backup_restore trên kho mới.
    let restored_fixture = Fixture::new();
    let restored = restore_vault(&restored_fixture, &story_pkg, "restored").unwrap();
    assert_eq!(
        object_state(&restored, x),
        Some(("doc".into(), "active".into(), "outside_package".into()))
    );
    assert_eq!(shared_ref_count(&restored, story_b, x), 1);
    let restored_listed = restored
        .write(DbFile::Workspace, |tx| list_shared_refs(tx, story_b))
        .unwrap();
    assert_eq!(restored_listed.len(), 1);
    assert_eq!(restored_listed[0].object_id, x);
    assert_eq!(restored_listed[0].presence, "outside_package");
    let restored_reviews = read_reviews(&restored);
    assert_eq!(restored_reviews.len(), 1);
    assert_eq!(
        restored_reviews[0].dedupe_key,
        format!("shared:{story_b}:{x}")
    );
    assert_eq!(restored_reviews[0].state, "open");
    // Ca 6 trên kho đã phục hồi.
    import_into(
        &restored,
        &library_item_pkg,
        Uuid::new_v4(),
        BTreeMap::new(),
    )
    .unwrap();
    assert_eq!(
        object_state(&restored, x),
        Some(("doc".into(), "active".into(), "present".into()))
    );
    assert_eq!(
        read_reviews(&restored)[0].item_id,
        restored_reviews[0].item_id
    );
    assert_eq!(read_reviews(&restored)[0].state, "done");

    // Gói có using_scope_id là Library phải lỗi io.unreadable và tạo 0 việc.
    let bad_pkg = capture_story(source.vault(), &source.root.join("bad-pkg"), story_b);
    let lib_id = source
        .vault()
        .read(DbFile::Workspace, |db| Ok(library_scope(db)))
        .unwrap();
    rewrite_package_records(&bad_pkg, |_, records, _| {
        for row in records.iter_mut() {
            if row["kind"] == "scope_shared_ref" {
                row["using_scope_id"] = json!(lib_id);
            }
        }
    });
    let bad_target = Fixture::new();
    bad_target.initialize_vault_id();
    assert_eq!(
        basic_preview(&bad_target, &bad_pkg).unwrap_err().code,
        "io.unreadable"
    );
    assert_eq!(
        import_into(
            bad_target.vault(),
            &bad_pkg,
            Uuid::new_v4(),
            BTreeMap::new()
        )
        .unwrap_err()
        .code,
        "io.unreadable"
    );
    assert!(read_reviews(bad_target.vault()).is_empty());
    assert_eq!(
        restore_vault(&bad_target, &bad_pkg, "bad-restored")
            .err()
            .unwrap()
            .code,
        "io.unreadable"
    );
}

// Nghiệm thu P-A37 ca 4b: đích purged_stub ở nguồn hoặc kho đích không ghi tham chiếu, tạo 1 việc.
#[test]
fn p_a37_04b_purged_shared_ref_at_source_and_target() {
    let source = Fixture::new();
    let (_, x) = seed_library_doc(source.vault(), 10);
    let asset_id = seed_library_asset(source.vault(), &source.root, 15);
    let (story_b, _, _) = story_with_doc(source.vault(), 20);
    add_ref(source.vault(), story_b, x, "doc", 50);
    add_ref(source.vault(), story_b, asset_id, "asset", 55);
    // Đánh dấu purged_stub nhưng giữ nguyên hàng docs/assets để chứng minh bộ chụp không lọt thân.
    source
        .vault()
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE objects SET lifecycle = 'purged_stub' WHERE object_id IN (?1, ?2)",
                params![x.as_bytes(), asset_id.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();

    let pkg_dir = capture_story(source.vault(), &source.root.join("purged-pkg"), story_b);
    let pkg = open_package(&pkg_dir, &CodecRegistry::default()).unwrap();
    for (id, kind) in [(x, "doc"), (asset_id, "asset")] {
        let stub = pkg
            .records
            .iter()
            .find(|r| r["kind"] == "object" && r["object_id"] == id.to_string())
            .expect("missing minimal purged_stub object record");
        assert_eq!(stub["lifecycle"], "purged_stub");
        assert_eq!(stub["presence"], "outside_package");
        assert!(stub["archive_op_id"].is_null());
        assert!(
            pkg.records
                .iter()
                .any(|r| r["kind"] == "scope_shared_ref" && r["object_id"] == id.to_string())
        );
        let ep = pkg
            .manifest
            .external_endpoints
            .iter()
            .find(|ep| ep.id == id && ep.kind == kind)
            .expect("missing external_endpoint for purged target");
        assert_eq!(ep.reason, "Endpoint is outside the selected scope");
    }
    assert!(
        pkg.records
            .iter()
            .all(|r| !(r["kind"] == "doc" && r["id"] == x.to_string()))
    );
    assert!(
        pkg.records
            .iter()
            .all(|r| !(r["kind"] == "asset" && r["id"] == asset_id.to_string()))
    );
    assert!(
        !pkg.manifest
            .files
            .iter()
            .any(|f| f.kind == crate::foundation::n1_vault::package::PackageFileKind::Asset)
    );

    // Đường 1: import vào kho trống.
    let target = Fixture::new();
    target.initialize_vault_id();
    let preview = basic_preview(&target, &pkg_dir).unwrap();
    assert!(preview.missing_endpoints.iter().any(|ep| ep.id == x));
    assert!(preview.missing_endpoints.iter().any(|ep| ep.id == asset_id));
    import_into(target.vault(), &pkg_dir, Uuid::new_v4(), BTreeMap::new()).unwrap();
    assert_eq!(shared_ref_count(target.vault(), story_b, x), 0);
    assert_eq!(shared_ref_count(target.vault(), story_b, asset_id), 0);
    assert_eq!(
        object_state(target.vault(), x),
        Some(("doc".into(), "purged_stub".into(), "outside_package".into()))
    );
    assert_eq!(read_reviews(target.vault()).len(), 2);

    // Đường 2: vault_backup_restore.
    let restored_fixture = Fixture::new();
    let restored = restore_vault(&restored_fixture, &pkg_dir, "restored").unwrap();
    assert_eq!(shared_ref_count(&restored, story_b, x), 0);
    assert_eq!(shared_ref_count(&restored, story_b, asset_id), 0);
    assert_eq!(read_reviews(&restored).len(), 2);

    // Đích purged_stub ở kho đích với gói cũ thiếu X.
    let live_source = Fixture::new();
    let (_, x2) = seed_library_doc(live_source.vault(), 10);
    let (story_c, _, _) = story_with_doc(live_source.vault(), 20);
    add_ref(live_source.vault(), story_c, x2, "doc", 60);
    let legacy_pkg = capture_story(
        live_source.vault(),
        &live_source.root.join("legacy-pkg"),
        story_c,
    );
    strip_doc_from_package(&legacy_pkg, x2);

    let purged_target = Fixture::new();
    purged_target.initialize_vault_id();
    purged_target
        .vault()
        .write(DbFile::Workspace, |tx| {
            let lib = ensure_library(tx, 1)?;
            create_object(tx, x2, "doc", Some(lib), 1)?;
            tx.execute(
                "UPDATE objects SET lifecycle = 'purged_stub' WHERE object_id = ?1",
                [x2.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    assert!(
        basic_preview(&purged_target, &legacy_pkg)
            .unwrap()
            .missing_endpoints
            .iter()
            .any(|ep| ep.id == x2)
    );
    import_into(
        purged_target.vault(),
        &legacy_pkg,
        Uuid::new_v4(),
        BTreeMap::new(),
    )
    .unwrap();
    assert_eq!(shared_ref_count(purged_target.vault(), story_c, x2), 0);
    let target_reviews = read_reviews(purged_target.vault());
    assert_eq!(target_reviews.len(), 1);
    assert_eq!(
        target_reviews[0].dedupe_key,
        format!("shared:{story_c}:{x2}")
    );

    // Kho đích đã có X live trong khi gói nguồn mang stub purged_stub -> giữ X live, 0 liên kết mới, 1 việc (B3).
    let source_live_x = Fixture::new();
    let (_, x_live) = seed_library_doc(source_live_x.vault(), 10);
    let (story_d, _, _) = story_with_doc(source_live_x.vault(), 20);
    add_ref(source_live_x.vault(), story_d, x_live, "doc", 65);
    let lib_item = capture_library_item(
        source_live_x.vault(),
        &source_live_x.root.join("lib-x"),
        x_live,
    );
    source_live_x
        .vault()
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE objects SET lifecycle = 'purged_stub' WHERE object_id = ?1",
                [x_live.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let stub_pkg = capture_story(
        source_live_x.vault(),
        &source_live_x.root.join("stub-d"),
        story_d,
    );

    let live_target = Fixture::new();
    live_target.initialize_vault_id();
    import_into(
        live_target.vault(),
        &lib_item,
        Uuid::new_v4(),
        BTreeMap::new(),
    )
    .unwrap();
    assert!(
        !basic_preview(&live_target, &stub_pkg)
            .unwrap()
            .missing_endpoints
            .iter()
            .any(|ep| ep.id == x_live)
    );
    import_into(
        live_target.vault(),
        &stub_pkg,
        Uuid::new_v4(),
        BTreeMap::new(),
    )
    .unwrap();
    assert_eq!(
        object_state(live_target.vault(), x_live),
        Some(("doc".into(), "active".into(), "present".into()))
    );
    assert_eq!(shared_ref_count(live_target.vault(), story_d, x_live), 0);
    let live_reviews = read_reviews(live_target.vault());
    assert_eq!(live_reviews.len(), 1);
    assert_eq!(
        live_reviews[0].dedupe_key,
        format!("shared:{story_d}:{x_live}")
    );
    assert_eq!(live_reviews[0].state, "open");

    // Kho đích có dòng giữ chỗ active/outside_package, gói nguồn mang stub purged_stub.
    let placeholder_target = Fixture::new();
    placeholder_target.initialize_vault_id();
    placeholder_target
        .vault()
        .write(DbFile::Workspace, |tx| {
            let lib = ensure_library(tx, 1)?;
            tx.execute(
                "INSERT INTO objects
                     (object_id, kind, owner_part, owner_scope_id, lifecycle, presence,
                      created_utc_ms, updated_utc_ms)
                 VALUES (?1, 'doc', 'n3', ?2, 'active', 'outside_package', 1, 1)",
                params![x_live.as_bytes(), lib.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    import_into(
        placeholder_target.vault(),
        &stub_pkg,
        Uuid::new_v4(),
        BTreeMap::new(),
    )
    .unwrap();
    assert_eq!(
        object_state(placeholder_target.vault(), x_live),
        Some(("doc".into(), "purged_stub".into(), "outside_package".into()))
    );
    assert_eq!(
        shared_ref_count(placeholder_target.vault(), story_d, x_live),
        0
    );
    let stub_reviews = read_reviews(placeholder_target.vault());
    assert_eq!(stub_reviews.len(), 1);
    assert_eq!(stub_reviews[0].state, "open");

    // TL điểm 5: nhập lại gói Thư viện có X sống không nối lại purged_stub và không tự đóng việc.
    import_into(
        placeholder_target.vault(),
        &lib_item,
        Uuid::new_v4(),
        BTreeMap::new(),
    )
    .unwrap();
    assert_eq!(
        object_state(placeholder_target.vault(), x_live),
        Some(("doc".into(), "purged_stub".into(), "outside_package".into()))
    );
    let still_open = read_reviews(placeholder_target.vault());
    assert_eq!(still_open.len(), 1);
    assert_eq!(still_open[0].item_id, stub_reviews[0].item_id);
    assert_eq!(still_open[0].state, "open");
    assert!(still_open[0].resolved_utc_ms.is_none());
}

// Hồi quy B1: nhập gói Truyện C đã dọn X trước, rồi nhập gói Truyện B vẫn mang Doc X sống.
#[test]
fn p_a37_04b_b1_purged_target_skips_live_doc_from_out_of_order_story_package() {
    let source = Fixture::new();
    let (_, x) = seed_library_doc(source.vault(), 10);
    let (story_b, _, doc_y) = story_with_doc(source.vault(), 20);
    add_ref(source.vault(), story_b, x, "doc", 30);
    let pkg_b = capture_story(source.vault(), &source.root.join("pkg-b"), story_b);

    let (story_c, _, _) = story_with_doc(source.vault(), 40);
    add_ref(source.vault(), story_c, x, "doc", 50);
    source
        .vault()
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE objects SET lifecycle = 'purged_stub' WHERE object_id = ?1",
                [x.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let pkg_c = capture_story(source.vault(), &source.root.join("pkg-c"), story_c);

    let target = Fixture::new();
    target.initialize_vault_id();
    import_into(target.vault(), &pkg_c, Uuid::new_v4(), BTreeMap::new()).unwrap();
    assert_eq!(
        object_state(target.vault(), x),
        Some(("doc".into(), "purged_stub".into(), "outside_package".into()))
    );

    let preview = basic_preview(&target, &pkg_b).unwrap();
    assert!(
        preview
            .missing_endpoints
            .iter()
            .any(|ep| ep.id == x && ep.kind == "doc")
    );
    import_into(target.vault(), &pkg_b, Uuid::new_v4(), BTreeMap::new()).unwrap();
    assert_eq!(
        object_state(target.vault(), x),
        Some(("doc".into(), "purged_stub".into(), "outside_package".into()))
    );
    assert_eq!(
        object_state(target.vault(), doc_y),
        Some(("doc".into(), "active".into(), "present".into()))
    );
    let (docs_x, heads_x): (i64, i64) = target
        .vault()
        .read(DbFile::Workspace, |db| {
            let docs = db.query_row(
                "SELECT count(*) FROM docs WHERE doc_id = ?1",
                [x.as_bytes()],
                |row| row.get(0),
            )?;
            let heads = db.query_row(
                "SELECT count(*) FROM doc_heads WHERE doc_id = ?1",
                [x.as_bytes()],
                |row| row.get(0),
            )?;
            Ok((docs, heads))
        })
        .unwrap();
    assert_eq!((docs_x, heads_x), (0, 0));
    assert_eq!(shared_ref_count(target.vault(), story_b, x), 0);
    assert_eq!(shared_ref_count(target.vault(), story_c, x), 0);
    let reviews = read_reviews(target.vault());
    assert_eq!(reviews.len(), 2);
    assert!(
        reviews
            .iter()
            .any(|r| r.dedupe_key == format!("shared:{story_b}:{x}") && r.state == "open")
    );
    assert!(
        reviews
            .iter()
            .any(|r| r.dedupe_key == format!("shared:{story_c}:{x}") && r.state == "open")
    );
}

// Hồi quy B2: gói cũ tạo liên kết B->X qua dòng giữ chỗ, sau đó gói mới báo X purged_stub phải gỡ liên kết.
#[test]
fn p_a37_04b_b2_legacy_link_removed_when_target_becomes_purged_stub() {
    let source = Fixture::new();
    let (_, x) = seed_library_doc(source.vault(), 10);
    let (story_b, _, _) = story_with_doc(source.vault(), 20);
    add_ref(source.vault(), story_b, x, "doc", 30);
    let legacy_pkg = capture_story(source.vault(), &source.root.join("legacy-b"), story_b);
    strip_doc_from_package(&legacy_pkg, x);

    source
        .vault()
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE objects SET lifecycle = 'purged_stub' WHERE object_id = ?1",
                [x.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let purged_pkg = capture_story(source.vault(), &source.root.join("purged-b"), story_b);

    let target = Fixture::new();
    target.initialize_vault_id();
    let first_job = Uuid::new_v4();
    let point = "import.after_final_commit";
    let (result, visits) = with_breakpoints(&[(point, std::num::NonZeroUsize::MIN)], || {
        import_into(target.vault(), &legacy_pkg, first_job, BTreeMap::new())
    })
    .unwrap();
    assert!(is_breakpoint(&result.unwrap_err(), point));
    assert_eq!(visits[point], 1);
    import_into(target.vault(), &legacy_pkg, first_job, BTreeMap::new()).unwrap();
    assert_eq!(shared_ref_count(target.vault(), story_b, x), 1);
    let initial_reviews = read_reviews(target.vault());
    assert_eq!(initial_reviews.len(), 1);
    assert_eq!(initial_reviews[0].state, "open");

    import_into(target.vault(), &purged_pkg, Uuid::new_v4(), BTreeMap::new()).unwrap();
    assert_eq!(
        object_state(target.vault(), x),
        Some(("doc".into(), "purged_stub".into(), "outside_package".into()))
    );
    assert_eq!(shared_ref_count(target.vault(), story_b, x), 0);
    let after_reviews = read_reviews(target.vault());
    assert_eq!(after_reviews.len(), 1);
    assert_eq!(after_reviews[0].item_id, initial_reviews[0].item_id);
    assert_eq!(after_reviews[0].state, "open");
}

// Hồi quy R1 (kho đích còn X sống): gói B báo X đã dọn phải gỡ B→X nhưng giữ X sống và C→X.
#[test]
fn p_a37_04b_r1_live_target_removes_incoming_purged_link_and_preserves_local_x() {
    let source = Fixture::new();
    let (_, x) = seed_library_doc(source.vault(), 10);
    let (story_b, _, _) = story_with_doc(source.vault(), 20);
    let (story_c, _, _) = story_with_doc(source.vault(), 30);
    add_ref(source.vault(), story_b, x, "doc", 40);
    add_ref(source.vault(), story_c, x, "doc", 50);
    let live_b = capture_story(source.vault(), &source.root.join("live-b"), story_b);
    let live_c = capture_story(source.vault(), &source.root.join("live-c"), story_c);

    source
        .vault()
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE objects SET lifecycle = 'purged_stub' WHERE object_id = ?1",
                [x.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let purged_b = capture_story(source.vault(), &source.root.join("purged-b"), story_b);

    let target = Fixture::new();
    target.initialize_vault_id();
    import_into(target.vault(), &live_b, Uuid::new_v4(), BTreeMap::new()).unwrap();
    import_into(target.vault(), &live_c, Uuid::new_v4(), BTreeMap::new()).unwrap();
    assert_eq!(shared_ref_count(target.vault(), story_b, x), 1);
    assert_eq!(shared_ref_count(target.vault(), story_c, x), 1);

    let purge_job = Uuid::new_v4();
    let point = "import.after_final_commit";
    let (result, visits) = with_breakpoints(&[(point, std::num::NonZeroUsize::MIN)], || {
        import_into(target.vault(), &purged_b, purge_job, BTreeMap::new())
    })
    .unwrap();
    assert!(is_breakpoint(&result.unwrap_err(), point));
    assert_eq!(visits[point], 1);
    import_into(target.vault(), &purged_b, purge_job, BTreeMap::new()).unwrap();

    assert_eq!(
        object_state(target.vault(), x),
        Some(("doc".into(), "active".into(), "present".into()))
    );
    assert_eq!(shared_ref_count(target.vault(), story_b, x), 0);
    assert_eq!(shared_ref_count(target.vault(), story_c, x), 1);
    let reviews = read_reviews(target.vault());
    assert_eq!(reviews.len(), 1);
    assert_eq!(reviews[0].dedupe_key, format!("shared:{story_b}:{x}"));
    assert_eq!(reviews[0].state, "open");
    assert!(reviews[0].resolved_utc_ms.is_none());
}

// Hồi quy R1 (dòng giữ chỗ chuyển sang purged_stub): gỡ mọi liên kết còn trỏ X (kể cả khi thiếu chủ).
#[test]
fn p_a37_04b_r1_legacy_placeholder_purge_removes_all_surviving_links() {
    let source = Fixture::new();
    let (_, x) = seed_library_doc(source.vault(), 10);
    let (story_b, _, _) = story_with_doc(source.vault(), 20);
    let (story_c, _, _) = story_with_doc(source.vault(), 30);
    add_ref(source.vault(), story_b, x, "doc", 40);
    add_ref(source.vault(), story_c, x, "doc", 50);
    let legacy_b = capture_story(source.vault(), &source.root.join("legacy-b"), story_b);
    let legacy_c = capture_story(source.vault(), &source.root.join("legacy-c"), story_c);
    strip_doc_from_package(&legacy_b, x);
    strip_doc_from_package(&legacy_c, x);

    source
        .vault()
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE objects SET lifecycle = 'purged_stub' WHERE object_id = ?1",
                [x.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let purged_b = capture_story(source.vault(), &source.root.join("purged-b"), story_b);

    for clear_owner in [false, true] {
        let target = Fixture::new();
        target.initialize_vault_id();
        import_into(target.vault(), &legacy_b, Uuid::new_v4(), BTreeMap::new()).unwrap();
        import_into(target.vault(), &legacy_c, Uuid::new_v4(), BTreeMap::new()).unwrap();
        assert_eq!(shared_ref_count(target.vault(), story_b, x), 1);
        assert_eq!(shared_ref_count(target.vault(), story_c, x), 1);
        let c_review_id = read_reviews(target.vault())
            .into_iter()
            .find(|r| r.dedupe_key == format!("shared:{story_c}:{x}"))
            .unwrap()
            .item_id;
        target
            .vault()
            .write(DbFile::Workspace, |tx| {
                if clear_owner {
                    tx.execute(
                        "UPDATE objects SET owner_scope_id = NULL WHERE object_id = ?1",
                        [x.as_bytes()],
                    )?;
                }
                // Giả lập việc của C đã đóng trước khi gói B báo dòng giữ chỗ chuyển sang purged_stub.
                tx.execute(
                    "UPDATE review_queue SET state = 'done', resolved_utc_ms = 999 WHERE item_id = ?1",
                    [c_review_id.as_bytes()],
                )?;
                Ok(())
            })
            .unwrap();

        let purge_job = Uuid::new_v4();
        let point = "import.after_final_commit";
        let (result, visits) = with_breakpoints(&[(point, std::num::NonZeroUsize::MIN)], || {
            import_into(target.vault(), &purged_b, purge_job, BTreeMap::new())
        })
        .unwrap();
        assert!(is_breakpoint(&result.unwrap_err(), point));
        assert_eq!(visits[point], 1);
        import_into(target.vault(), &purged_b, purge_job, BTreeMap::new()).unwrap();

        assert_eq!(
            object_state(target.vault(), x),
            Some(("doc".into(), "purged_stub".into(), "outside_package".into()))
        );
        assert_eq!(shared_ref_count(target.vault(), story_b, x), 0);
        assert_eq!(shared_ref_count(target.vault(), story_c, x), 0);
        let reviews = read_reviews(target.vault());
        assert_eq!(reviews.len(), 2);
        assert!(
            reviews
                .iter()
                .all(|r| r.state == "open" && r.resolved_utc_ms.is_none())
        );
        assert!(reviews.iter().any(|r| r.item_id == c_review_id));
    }
}

// Hồi quy R2 (ca 4 → 6 → 4b): gói B báo X đã dọn phải mở lại việc đã done và xóa mốc đóng.
#[test]
fn p_a37_04b_r2_purged_snapshot_reopens_resolved_review_without_duplicate() {
    let source = Fixture::new();
    let (_, x) = seed_library_doc(source.vault(), 10);
    let (story_b, _, _) = story_with_doc(source.vault(), 20);
    add_ref(source.vault(), story_b, x, "doc", 30);
    let legacy_b = capture_story(source.vault(), &source.root.join("legacy-b"), story_b);
    let lib_x = capture_library_item(source.vault(), &source.root.join("lib-x"), x);
    strip_doc_from_package(&legacy_b, x);

    source
        .vault()
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE objects SET lifecycle = 'purged_stub' WHERE object_id = ?1",
                [x.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let purged_b = capture_story(source.vault(), &source.root.join("purged-b"), story_b);

    let target = Fixture::new();
    target.initialize_vault_id();
    import_into(target.vault(), &legacy_b, Uuid::new_v4(), BTreeMap::new()).unwrap();
    let initial = read_reviews(target.vault());
    assert_eq!(initial.len(), 1);
    assert_eq!(initial[0].state, "open");

    import_into(target.vault(), &lib_x, Uuid::new_v4(), BTreeMap::new()).unwrap();
    let resolved = read_reviews(target.vault());
    assert_eq!(resolved.len(), 1);
    assert_eq!(resolved[0].item_id, initial[0].item_id);
    assert_eq!(resolved[0].state, "done");
    assert!(resolved[0].resolved_utc_ms.is_some());

    let purge_job = Uuid::new_v4();
    let point = "import.after_final_commit";
    let (result, visits) = with_breakpoints(&[(point, std::num::NonZeroUsize::MIN)], || {
        import_into(target.vault(), &purged_b, purge_job, BTreeMap::new())
    })
    .unwrap();
    assert!(is_breakpoint(&result.unwrap_err(), point));
    assert_eq!(visits[point], 1);
    import_into(target.vault(), &purged_b, purge_job, BTreeMap::new()).unwrap();

    assert_eq!(
        object_state(target.vault(), x),
        Some(("doc".into(), "active".into(), "present".into()))
    );
    let reopened = read_reviews(target.vault());
    assert_eq!(reopened.len(), 1);
    assert_eq!(reopened[0].item_id, initial[0].item_id);
    assert_eq!(reopened[0].state, "open");
    assert!(reopened[0].resolved_utc_ms.is_none());
    assert_eq!(shared_ref_count(target.vault(), story_b, x), 0);

    // Nhập lại gói Thư viện X sống không tự đóng việc cần xử lý tay của ca 4b.
    import_into(target.vault(), &lib_x, Uuid::new_v4(), BTreeMap::new()).unwrap();
    let after_lib = read_reviews(target.vault());
    assert_eq!(after_lib.len(), 1);
    assert_eq!(after_lib[0].item_id, initial[0].item_id);
    assert_eq!(after_lib[0].state, "open");
    assert!(after_lib[0].resolved_utc_ms.is_none());

    // Ca kề bên: đóng tay rồi nhập lại gói cũ không mang stub purged_stub thì giữ nguyên done.
    let purged_target = Fixture::new();
    purged_target.initialize_vault_id();
    import_into(
        purged_target.vault(),
        &purged_b,
        Uuid::new_v4(),
        BTreeMap::new(),
    )
    .unwrap();
    let purged_item = read_reviews(purged_target.vault())[0].item_id;
    purged_target
        .vault()
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE review_queue SET state = 'done', resolved_utc_ms = 1234 WHERE item_id = ?1",
                [purged_item.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    import_into(
        purged_target.vault(),
        &legacy_b,
        Uuid::new_v4(),
        BTreeMap::new(),
    )
    .unwrap();
    let kept_done = read_reviews(purged_target.vault());
    assert_eq!(kept_done.len(), 1);
    assert_eq!(kept_done[0].item_id, purged_item);
    assert_eq!(kept_done[0].state, "done");
    assert_eq!(kept_done[0].resolved_utc_ms, Some(1234));
}

/// Hai gói của cùng một Truyện đang dùng chung X: gói đầu thiếu X, gói sau báo X đã dọn.
fn packages_without_x(source: &Fixture) -> [PathBuf; 2] {
    let (_, x) = seed_library_doc(source.vault(), 10);
    let (story, _, _) = story_with_doc(source.vault(), 20);
    add_ref(source.vault(), story, x, "doc", 30);
    let missing = capture_story(source.vault(), &source.root.join("missing"), story);
    strip_doc_from_package(&missing, x);
    source
        .vault()
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE objects SET lifecycle = 'purged_stub' WHERE object_id = ?1",
                [x.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let purged = capture_story(source.vault(), &source.root.join("purged"), story);
    [missing, purged]
}

/// Nhập gói như một lượt mới rồi trả trạng thái và lý do của việc duy nhất.
fn import_and_read_loss(target: &Fixture, package: &Path) -> (String, Value) {
    import_into(target.vault(), package, Uuid::new_v4(), BTreeMap::new()).unwrap();
    let mut reviews = read_reviews(target.vault());
    assert_eq!(reviews.len(), 1);
    let review = reviews.remove(0);
    let payload: Value = serde_json::from_str(review.payload.as_deref().unwrap()).unwrap();
    (review.state, payload["reason"].clone())
}

/// Tác giả bỏ qua việc; `old_row` là hàng ghi trước khi có lý do.
fn dismiss_loss(target: &Fixture, old_row: bool) {
    target
        .vault()
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE review_queue SET state='dismissed',closed_by='author',resolved_utc_ms=9,
                     payload=iif(?1,json_remove(payload,'$.reason'),payload)",
                [old_row],
            )?;
            Ok(())
        })
        .unwrap();
}

// Nghiệm thu P-F77 ca 4: việc đã bỏ qua không mở lại khi nhập lại gói cùng lý do. Hàng cũ chưa có lý do thì xét
// theo đích trong kho: đã dọn từ trước nên lý do không đổi.
#[test]
fn dismissed_purged_ref_work_stays_closed_on_the_same_package() {
    let source = Fixture::new();
    let [_, purged] = packages_without_x(&source);
    for old_row in [false, true] {
        let target = Fixture::new();
        target.initialize_vault_id();
        assert_eq!(import_and_read_loss(&target, &purged).0, "open");
        dismiss_loss(&target, old_row);
        assert_eq!(import_and_read_loss(&target, &purged).0, "dismissed");
    }
}

// Nghiệm thu P-F77 ca 4: từ «thiếu» sang «đã dọn» thì mở lại. Nhập lại đúng gói «thiếu» cũng phải nhập được, dù
// không còn gì để ghi.
#[test]
fn dismissed_ref_work_reopens_when_missing_becomes_purged() {
    let source = Fixture::new();
    let [missing, purged] = packages_without_x(&source);
    for old_row in [false, true] {
        let target = Fixture::new();
        target.initialize_vault_id();
        let bring = |package: &Path| import_and_read_loss(&target, package);
        assert_eq!(bring(&missing).0, "open");
        dismiss_loss(&target, old_row);
        assert_eq!(bring(&missing).0, "dismissed");
        assert_eq!(bring(&purged), ("open".into(), json!("purged")));
        dismiss_loss(&target, old_row);
        assert_eq!(bring(&missing).0, "dismissed");
    }
}

// Nghiệm thu TL điểm 1 & 2: dòng giữ chỗ không chủ được gán chủ Thư viện đích và nối lại đóng việc của hai Truyện.
#[test]
fn p_a37_06_reconnect_assigns_library_owner_and_closes_reviews_for_two_stories() {
    let source = Fixture::new();
    let (_, x) = seed_library_doc(source.vault(), 10);
    let (story_b1, _, _) = story_with_doc(source.vault(), 20);
    let (story_b2, _, _) = story_with_doc(source.vault(), 30);
    add_ref(source.vault(), story_b1, x, "doc", 40);
    add_ref(source.vault(), story_b2, x, "doc", 50);
    let pkg_b1 = capture_story(source.vault(), &source.root.join("pkg-b1"), story_b1);
    let pkg_b2 = capture_story(source.vault(), &source.root.join("pkg-b2"), story_b2);
    let lib_pkg = capture_library_item(source.vault(), &source.root.join("lib-x"), x);
    strip_doc_from_package(&pkg_b1, x);
    strip_doc_from_package(&pkg_b2, x);

    let target = Fixture::new();
    target.initialize_vault_id();
    let target_lib = target
        .vault()
        .write(DbFile::Workspace, |tx| ensure_library(tx, 1))
        .unwrap();
    // Tạo sẵn dòng giữ chỗ thiếu chủ (như từ codec mô-đun) để chắc đường scope_shared_ref điền chủ Thư viện đích.
    target
        .vault()
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO objects
                     (object_id, kind, owner_part, owner_scope_id, lifecycle, presence,
                      created_utc_ms, updated_utc_ms)
                 VALUES (?1, 'doc', 'n3', NULL, 'active', 'outside_package', 1, 1)",
                [x.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();

    import_into(target.vault(), &pkg_b1, Uuid::new_v4(), BTreeMap::new()).unwrap();
    import_into(target.vault(), &pkg_b2, Uuid::new_v4(), BTreeMap::new()).unwrap();
    let owner_after = target
        .vault()
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT owner_scope_id FROM objects WHERE object_id = ?1",
                [x.as_bytes()],
                |row| {
                    row.get::<_, Option<[u8; 16]>>(0)
                        .map(|b| b.map(Uuid::from_bytes))
                },
            )?)
        })
        .unwrap();
    assert_eq!(owner_after, Some(target_lib));
    let users = target
        .vault()
        .write(DbFile::Workspace, |tx| list_using_scopes(tx, x))
        .unwrap();
    assert_eq!(users.len(), 2);
    assert!(users.iter().all(|u| u.presence == "outside_package"));
    let open_reviews = read_reviews(target.vault());
    assert_eq!(open_reviews.len(), 2);
    assert!(open_reviews.iter().all(|r| r.state == "open"));

    import_into(target.vault(), &lib_pkg, Uuid::new_v4(), BTreeMap::new()).unwrap();
    assert_eq!(
        object_state(target.vault(), x),
        Some(("doc".into(), "active".into(), "present".into()))
    );
    let closed_reviews = read_reviews(target.vault());
    assert_eq!(closed_reviews.len(), 2);
    assert!(
        closed_reviews
            .iter()
            .all(|r| r.state == "done" && r.resolved_utc_ms.is_some())
    );
}

// Nghiệm thu P-A37 ca 5 (hồi quy, xanh trên mã cũ): gói v2 cũ không có dấu nguồn vẫn đọc được.
#[test]
fn p_a37_05_legacy_v2_package_without_provenance_reads_with_zero_stamps() {
    let source = Fixture::new();
    let (story_b, _, y) = story_with_doc(source.vault(), 10);
    let pkg_dir = capture_story(source.vault(), &source.root.join("pkg"), story_b);
    let pkg = open_package(&pkg_dir, &CodecRegistry::default()).unwrap();
    assert!(pkg.records.iter().all(|r| r["kind"] != "provenance"));

    let target = Fixture::new();
    let restored = restore_vault(&target, &pkg_dir, "restored").unwrap();
    assert!(read_provenance(&restored, y).is_empty());
}

// Nghiệm thu P-A37 ca 7 + Copy có ánh xạ cạnh tranh + chỉ copy X + M1 tắt.
#[test]
fn p_a37_07_provenance_follows_dest_decision_copy_and_m1_disabled() {
    let source = Fixture::new();
    source.initialize_vault_id();
    let (_, _, x) = story_with_doc(source.vault(), 10);
    let (story_b, chapter_c, y) = story_with_doc(source.vault(), 20);
    let source_vault = Uuid::new_v4();
    let source_rev = source
        .vault()
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT working_revision_id FROM doc_heads WHERE doc_id = ?1",
                [x.as_bytes()],
                |row| row.get::<_, [u8; 16]>(0).map(Uuid::from_bytes),
            )?)
        })
        .unwrap();
    let op_id = OpId::new();
    source
        .vault()
        .write(DbFile::Workspace, |tx| {
            record_provenance(
                tx,
                &NewProvenance {
                    dest_object_id: y,
                    source_object_id: x,
                    source_kind: "doc",
                    source_vault_id: Some(source_vault),
                    source_revision_id: Some(source_rev),
                    operation_kind: ProvenanceOperation::Copy,
                    operation_id: op_id,
                    recorded_utc_ms: 99,
                },
            )
        })
        .unwrap();
    let orig_stamp = read_provenance(source.vault(), y).pop().unwrap();
    let pkg_b = capture_story(source.vault(), &source.root.join("pkg-b"), story_b);
    let pkg_lib_root = source.root.join("pkg-lib");
    fs::create_dir_all(&pkg_lib_root).unwrap();
    let pkg_lib_dir = capture_package(
        source.vault(),
        &CaptureRequest {
            destination: &pkg_lib_root,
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

    // 7a: KeepLocal trực tiếp trên Y -> không thêm dấu nguồn cho Y.
    let target_direct = Fixture::new();
    target_direct.initialize_vault_id();
    import_into(
        target_direct.vault(),
        &pkg_b,
        Uuid::new_v4(),
        BTreeMap::from([(y, ImportDecision::KeepLocal)]),
    )
    .unwrap();
    assert!(read_provenance(target_direct.vault(), y).is_empty());

    // 7b: KeepLocal kế thừa từ Chương C -> không thêm dấu nguồn cho Y.
    let target_chapter = Fixture::new();
    target_chapter.initialize_vault_id();
    import_into(
        target_chapter.vault(),
        &pkg_b,
        Uuid::new_v4(),
        BTreeMap::from([(chapter_c, ImportDecision::KeepLocal)]),
    )
    .unwrap();
    assert!(read_provenance(target_chapter.vault(), y).is_empty());

    // 7c: Y đã purged_stub tại kho đích -> không thêm dấu nguồn cho Y (kể cả khi truyền Copy).
    let target_purged = Fixture::new();
    target_purged.initialize_vault_id();
    import_into(
        target_purged.vault(),
        &pkg_b,
        Uuid::new_v4(),
        BTreeMap::new(),
    )
    .unwrap();
    target_purged
        .vault()
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "DELETE FROM provenance WHERE dest_object_id = ?1",
                [y.as_bytes()],
            )?;
            tx.execute(
                "UPDATE objects SET lifecycle = 'purged_stub' WHERE object_id = ?1",
                [y.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    import_into(
        target_purged.vault(),
        &pkg_b,
        Uuid::new_v4(),
        BTreeMap::from([(y, ImportDecision::Copy)]),
    )
    .unwrap();
    assert!(read_provenance(target_purged.vault(), y).is_empty());

    // 7d: Copy X->X' và Copy Y->Y' trong cùng lượt (X có ánh xạ cạnh tranh) + thử lại cùng job_id.
    let target_vault_id = source
        .vault()
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT vault_id FROM vault_info WHERE singleton = 1",
                [],
                |row| row.get::<_, [u8; 16]>(0).map(Uuid::from_bytes),
            )?)
        })
        .unwrap();
    let target_copy = Fixture::new();
    target_copy
        .vault()
        .write(DbFile::Workspace, |tx| {
            let version: i64 = tx.pragma_query_value(None, "user_version", |row| row.get(0))?;
            tx.execute(
                "INSERT INTO vault_info (singleton, vault_id, format_version, created_utc_ms, created_app_version)
                 VALUES (1, ?1, ?2, 1, ?3)",
                params![target_vault_id.as_bytes(), version, env!("CARGO_PKG_VERSION")],
            )?;
            Ok(())
        })
        .unwrap();
    let copy_job = Uuid::new_v4();
    let decisions = BTreeMap::from([(x, ImportDecision::Copy), (y, ImportDecision::Copy)]);
    import_into(
        target_copy.vault(),
        &pkg_lib_dir,
        copy_job,
        decisions.clone(),
    )
    .unwrap();
    let copied_y: Uuid = target_copy
        .vault()
        .read(DbFile::Workspace, |db| {
            let key = format!("doc:{{\"doc_id\":\"{y}\"}}");
            Ok(db.query_row(
                "SELECT target_id FROM op_item_results WHERE job_id = ?1 AND item_key = ?2",
                params![copy_job.as_bytes(), key],
                |row| row.get::<_, [u8; 16]>(0).map(Uuid::from_bytes),
            )?)
        })
        .unwrap();
    let stamps = read_provenance(target_copy.vault(), copied_y);
    assert_eq!(stamps.len(), 1);
    assert_ne!(stamps[0].provenance_id, orig_stamp.provenance_id);
    assert_eq!(stamps[0].dest_object_id, copied_y);
    assert_eq!(stamps[0].source_object_id, Some(x));
    assert_eq!(stamps[0].source_vault_id, Some(source_vault));
    assert_eq!(stamps[0].source_revision_id, Some(source_rev));
    assert_eq!(stamps[0].operation_id, Some(op_id));
    assert!(read_provenance(target_copy.vault(), y).is_empty());

    // Thử lại cùng job_id giữ đúng 1 dấu với cùng ID.
    import_into(target_copy.vault(), &pkg_lib_dir, copy_job, decisions).unwrap();
    assert_eq!(read_provenance(target_copy.vault(), copied_y), stamps);

    // 7e: Chỉ copy X, giữ nguyên Y -> dấu của Y giữ nguyên ID dấu và source_object_id = X.
    let target_copy_x = Fixture::new();
    target_copy_x
        .vault()
        .write(DbFile::Workspace, |tx| {
            let version: i64 = tx.pragma_query_value(None, "user_version", |row| row.get(0))?;
            tx.execute(
                "INSERT INTO vault_info (singleton, vault_id, format_version, created_utc_ms, created_app_version)
                 VALUES (1, ?1, ?2, 1, ?3)",
                params![target_vault_id.as_bytes(), version, env!("CARGO_PKG_VERSION")],
            )?;
            Ok(())
        })
        .unwrap();
    import_into(
        target_copy_x.vault(),
        &pkg_lib_dir,
        Uuid::new_v4(),
        BTreeMap::from([(x, ImportDecision::Copy), (y, ImportDecision::TakeIncoming)]),
    )
    .unwrap();
    assert_eq!(read_provenance(target_copy_x.vault(), y), vec![orig_stamp]);

    // 7f: M1 tắt và source_object_id trỏ Ý tưởng vẫn nạp được bình thường (không bị refers_to_module chặn).
    let m1_idea = Uuid::new_v4();
    let m1_stamp_id = Uuid::new_v4();
    let m1_source = Fixture::new();
    let (story_m1, _, doc_m1) = story_with_doc(m1_source.vault(), 10);
    m1_source
        .vault()
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO provenance (provenance_id, dest_object_id, source_object_id, source_kind, operation_kind, recorded_utc_ms)
                 VALUES (?1, ?2, ?3, 'idea', 'copy', 77)",
                params![m1_stamp_id.as_bytes(), doc_m1.as_bytes(), m1_idea.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let pkg_m1 = capture_story(m1_source.vault(), &m1_source.root.join("pkg-m1"), story_m1);
    let target_m1 = Fixture::new();
    target_m1.initialize_vault_id();
    import_into(target_m1.vault(), &pkg_m1, Uuid::new_v4(), BTreeMap::new()).unwrap();
    let m1_stamps = read_provenance(target_m1.vault(), doc_m1);
    assert_eq!(m1_stamps.len(), 1);
    assert_eq!(m1_stamps[0].provenance_id, m1_stamp_id);
    assert_eq!(m1_stamps[0].source_object_id, Some(m1_idea));
    assert_eq!(m1_stamps[0].source_kind.as_deref(), Some("idea"));

    // Kiểm trực tiếp refers_to_module = false dù Ý tưởng nguồn có mặt trong module_records.
    let copied_rev = Uuid::new_v4();
    let header = serde_json::from_value(manifest(&target_m1.package())).unwrap();
    let source_pkg = crate::foundation::n1_vault::package::RestorePackage {
        package: crate::foundation::n1_vault::package::VerifiedPackage {
            module_ranges: Default::default(),
            manifest: header,
            records: vec![json!({
                "kind": "doc_revision",
                "id": source_rev,
                "doc_id": doc_m1,
                "version_id": Uuid::new_v4(),
                "context_id": Uuid::new_v4(),
                "content_key": "deadbeef",
                "save_kind": "manual",
                "is_content_write": 1,
                "saved_utc_ms": 1,
            })],
            content: Default::default(),
            unsupported_codecs: Vec::new(),
        },
        manifest_sha256: Default::default(),
        revision_order: Default::default(),
        module_records: [(
            "m01_idea".to_owned(),
            vec![json!({"kind": "idea", "id": m1_idea})],
        )]
        .into(),
    };
    target_m1
        .vault()
        .read(DbFile::Workspace, |db| {
            let plan = super::reconcile::Reconciliation::inspect(
                db,
                super::reconcile::ImportRows {
                    core: &source_pkg.package.records,
                    modules: &source_pkg.module_records,
                },
                &BTreeMap::from([(source_rev, ImportDecision::Copy)]),
                &mut super::records::CompareRows::default(),
                &Default::default(),
                &RestoreCodecRegistry::default(),
                &|_, _| copied_rev,
            )?;
            let stamp = json!({
                "kind": "provenance",
                "id": m1_stamp_id,
                "dest_object_id": doc_m1,
                "source_object_id": m1_idea,
                "source_revision_id": source_rev,
                "source_kind": "idea",
                "operation_kind": "copy",
                "recorded_utc_ms": 77,
            });
            assert!(!plan.refers_to_module(&stamp));
            assert!(!plan.is_copy(&stamp));
            assert_eq!(plan.remap(&stamp)["source_revision_id"], json!(source_rev));
            let doc_version = json!({
                "kind": "doc_version",
                "id": Uuid::new_v4(),
                "doc_id": doc_m1,
                "source_revision_id": source_rev,
            });
            assert!(plan.is_copy(&doc_version));
            assert_eq!(
                plan.remap(&doc_version)["source_revision_id"],
                json!(copied_rev)
            );
            Ok(())
        })
        .unwrap();
}
