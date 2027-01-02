use std::{
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
};

use rusqlite::params;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use super::{
    ExternalSource, Fixture, SetSourceReq, SourceReference, SourceStatus, TR_CODEC_NAME,
    TrPackageCodec, list_sources, set_source,
};
use crate::{
    common::{
        error::{AppError, FieldError},
        file_ops::TempDir,
        id::{ContextId, DocId, OpId, StoryId},
    },
    foundation::{
        n1_vault::{
            import::{
                ImportDecision, ImportRequest, stage_import_package, vault_import,
                vault_import_preview,
            },
            package::{
                CaptureRequest, CodecRegistry, HistoryPolicy, PackageScope, RestoreCodecRegistry,
                capture_package, open_package,
            },
            rebuild::{
                RestoreIdentity, RestoreRegistration, RestoreRegistry, RestoreVaultRequest,
                VerifiedWorkspace, vault_backup_restore,
            },
            storage::{DbFile, Vault},
        },
        n2_library::{LibStoryCreateReq, LibStoryGetReq, lib_story_create, lib_story_get},
        n3_editor::{DocKind, DocTarget, EdDocCreateReq, EdDocOpenReq, EdDocSaveReq, SaveKind},
        n4_versions::VerListReq,
        n6_framework::configuration::ModuleLevel,
    },
};

struct StoredRow {
    id: Uuid,
    context_id: Uuid,
    translated_doc_id: Uuid,
    translated_version_id: Uuid,
    source_doc_id: Option<Uuid>,
    source_revision_id: Option<Uuid>,
    external_source_ref: Option<String>,
    active: i64,
    confirmed_utc_ms: i64,
}

struct RegistryEntry {
    job_id: Uuid,
    digest: [u8; 32],
    destination: PathBuf,
    vault_id: Uuid,
    registered: bool,
}

#[derive(Default)]
struct MemoryRegistry {
    entries: Mutex<Vec<RegistryEntry>>,
}

impl RestoreRegistry for MemoryRegistry {
    fn lookup(&self, identity: &RestoreIdentity) -> Result<Option<RestoreRegistration>, AppError> {
        let entries = self.entries.lock().unwrap();
        for entry in entries.iter() {
            if entry.job_id == identity.job_id {
                if entry.digest != identity.manifest_sha256
                    || entry.destination != identity.vault_folder
                {
                    return Err(AppError::new("conflict.state"));
                }
                return Ok(Some(if entry.registered {
                    RestoreRegistration::Registered(entry.vault_id)
                } else {
                    RestoreRegistration::Reserved(entry.vault_id)
                }));
            }
            if entry.registered
                && (entry.destination == identity.vault_folder
                    || identity.source_vault_id == Some(entry.vault_id))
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
        let vault_id = identity.source_vault_id.unwrap_or_else(Uuid::new_v4);
        self.entries.lock().unwrap().push(RegistryEntry {
            job_id: identity.job_id,
            digest: identity.manifest_sha256,
            destination: identity.vault_folder.clone(),
            vault_id,
            registered: false,
        });
        Ok(RestoreRegistration::Reserved(vault_id))
    }

    fn publish(&self, workspace: VerifiedWorkspace<'_>) -> Result<(), AppError> {
        let published = workspace
            .identity()
            .vault_folder
            .parent()
            .unwrap()
            .join("workspaces")
            .join(workspace.vault_id().to_string());
        fs::create_dir_all(published.parent().unwrap()).unwrap();
        fs::rename(workspace.directory(), published).unwrap();
        let mut entries = self.entries.lock().unwrap();
        let entry = entries
            .iter_mut()
            .find(|entry| entry.job_id == workspace.identity().job_id)
            .unwrap();
        entry.registered = true;
        Ok(())
    }
}

fn init_vault_info(vault: &Vault) {
    vault
        .write(DbFile::Workspace, |tx| {
            let format: i64 = tx.pragma_query_value(None, "user_version", |row| row.get(0))?;
            tx.execute(
                "INSERT OR IGNORE INTO vault_info
                 (singleton, vault_id, format_version, vault_folder, created_utc_ms, created_app_version)
                 VALUES (1, ?1, ?2, ?3, 1, ?4)",
                params![
                    Uuid::new_v4().as_bytes(),
                    format,
                    None::<&str>,
                    env!("CARGO_PKG_VERSION"),
                ],
            )?;
            Ok(())
        })
        .unwrap();
}

fn capture_with_m10(
    vault: &Vault,
    destination: &Path,
    scope: PackageScope,
    history: HistoryPolicy,
) -> Result<PathBuf, AppError> {
    init_vault_info(vault);
    let codec = TrPackageCodec;
    let mut codecs = CodecRegistry::default();
    codecs.register(&codec).unwrap();
    let captured = capture_package(
        vault,
        &CaptureRequest {
            job_id: Uuid::new_v4(),
            destination,
            config_version: 1,
            policy_version: 1,
            scope,
            history,
        },
        &codecs,
        || false,
    )?;
    Ok(captured.directory)
}

fn capture_without_m10(
    vault: &Vault,
    destination: &Path,
    scope: PackageScope,
    codecs: &CodecRegistry<'_>,
) -> Result<PathBuf, AppError> {
    init_vault_info(vault);
    let captured = capture_package(
        vault,
        &CaptureRequest {
            job_id: Uuid::new_v4(),
            destination,
            config_version: 1,
            policy_version: 1,
            scope,
            history: HistoryPolicy::Full,
        },
        codecs,
        || false,
    )?;
    Ok(captured.directory)
}

fn restore_with_m10(package_dir: &Path, root: &Path) -> Vault {
    let mut restore_codecs = RestoreCodecRegistry::default();
    restore_codecs.register(&TrPackageCodec).unwrap();
    restore_with(package_dir, root, &restore_codecs)
}

fn restore_with(
    package_dir: &Path,
    root: &Path,
    restore_codecs: &RestoreCodecRegistry<'_>,
) -> Vault {
    let target = root.join("restored");
    let staging = root.join("staging");
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(&staging).unwrap();
    let registry = MemoryRegistry::default();
    let restored = vault_backup_restore(
        &RestoreVaultRequest {
            job_id: Uuid::new_v4(),
            package_directory: package_dir,
            vault_folder: &target,
            staging_root: &staging,
        },
        restore_codecs,
        &registry,
    )
    .unwrap();
    Vault::open(root.join("workspaces").join(restored.vault_id.to_string())).unwrap()
}

pub(super) fn import_with_m10(
    target: &Vault,
    package_dir: &Path,
    request: &ImportRequest,
) -> Result<(), AppError> {
    init_vault_info(target);
    let codec = TrPackageCodec;
    let mut capture_codecs = CodecRegistry::default();
    capture_codecs.register(&codec).unwrap();
    let mut restore_codecs = RestoreCodecRegistry::default();
    restore_codecs.register(&codec).unwrap();
    let job_id = Uuid::new_v4();
    let _preview = vault_import_preview(target, package_dir, &capture_codecs, &restore_codecs)?;
    let staged = stage_import_package(target, package_dir, job_id, &restore_codecs)?;
    vault_import(target, staged, &restore_codecs, request)?;
    Ok(())
}

/// ID của mọi Doc có trong gói của Truyện.
pub(super) fn story_of(f: &Fixture) -> Vec<Uuid> {
    let out = TempDir::new();
    let package = reviews::story_package(f, &out);
    let mut codecs = CodecRegistry::default();
    codecs.register(&TrPackageCodec).unwrap();
    let records = open_package(&package, &codecs).unwrap().records;
    records
        .iter()
        .filter(|record| record["kind"] == "doc")
        .map(|record| serde_json::from_value(record["id"].clone()).unwrap())
        .collect()
}

/// Sao lưu cả kho rồi phục hồi sang chỗ khác.
pub(super) fn restored_copy(f: &Fixture) -> (TempDir, Vault) {
    let out = TempDir::new();
    let package = capture_with_m10(
        &f.vault,
        &out.0,
        PackageScope::Library,
        HistoryPolicy::Automatic,
    )
    .unwrap();
    let root = TempDir::new();
    let vault = restore_with_m10(&package, &root.0);
    (root, vault)
}

fn stored_rows(vault: &Vault) -> Vec<StoredRow> {
    vault
        .read(DbFile::Workspace, |conn| {
            let mut stmt = conn.prepare(
                "SELECT source_binding_id, context_id, translated_doc_id, translated_version_id,
                        source_doc_id, source_revision_id, external_source_ref, active, confirmed_utc_ms
                 FROM tr_sources ORDER BY confirmed_utc_ms, source_binding_id",
            )?;
            let rows = stmt.query_map([], |row| {
                Ok(StoredRow {
                    id: Uuid::from_bytes(row.get(0)?),
                    context_id: Uuid::from_bytes(row.get(1)?),
                    translated_doc_id: Uuid::from_bytes(row.get(2)?),
                    translated_version_id: Uuid::from_bytes(row.get(3)?),
                    source_doc_id: row.get::<_, Option<[u8; 16]>>(4)?.map(Uuid::from_bytes),
                    source_revision_id: row.get::<_, Option<[u8; 16]>>(5)?.map(Uuid::from_bytes),
                    external_source_ref: row.get(6)?,
                    active: row.get(7)?,
                    confirmed_utc_ms: row.get(8)?,
                })
            })?;
            Ok(rows.collect::<Result<Vec<_>, _>>()?)
        })
        .unwrap()
}

fn rewrite_batch(package_dir: &Path, relative: &str, records: &[Value]) {
    let mut encoded = Vec::new();
    for record in records {
        encoded.extend(serde_json::to_vec(record).unwrap());
        encoded.push(b'\n');
    }
    let path = package_dir.join(relative);
    fs::write(&path, &encoded).unwrap();
    let digest = format!("{:x}", Sha256::digest(&encoded));
    let manifest_path = package_dir.join("manifest.json");
    let mut manifest: Value = serde_json::from_slice(&fs::read(&manifest_path).unwrap()).unwrap();
    let files = manifest["files"].as_array_mut().unwrap();
    let entry = files
        .iter_mut()
        .find(|entry| entry["path"] == relative)
        .unwrap();
    entry["sha256"] = json!(digest);
    entry["bytes"] = json!(encoded.len() as u64);
    fs::write(&manifest_path, serde_json::to_vec(&manifest).unwrap()).unwrap();
}

fn read_batch(package_dir: &Path, relative: &str) -> Vec<Value> {
    let raw = fs::read_to_string(package_dir.join(relative)).unwrap();
    raw.lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

fn manifest_batch_path(package_dir: &Path, prefix: &str) -> String {
    let manifest: Value =
        serde_json::from_slice(&fs::read(package_dir.join("manifest.json")).unwrap()).unwrap();
    manifest["files"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|entry| entry["path"].as_str())
        .find(|path| path.starts_with(prefix))
        .unwrap()
        .to_owned()
}

fn seed_second_story(f: &Fixture) -> (StoryId, ContextId, DocId, Uuid, DocId, Uuid, Uuid) {
    let story_b = lib_story_create(&f.vault, LibStoryCreateReq { op_id: OpId::new() }, 100)
        .unwrap()
        .story_id;
    let ctx_b = lib_story_get(&f.vault, LibStoryGetReq { story_id: story_b })
        .unwrap()
        .context_id;
    let vi_b = f
        .editor
        .ed_doc_create(EdDocCreateReq {
            op_id: OpId::new(),
            context_id: ctx_b,
            volume_id: None,
            title: "VI B".into(),
            doc_kind: DocKind::Prose,
            language_tag: "vi".into(),
        })
        .unwrap()
        .doc_id;
    let en_b = f
        .editor
        .ed_doc_create(EdDocCreateReq {
            op_id: OpId::new(),
            context_id: ctx_b,
            volume_id: None,
            title: "EN B".into(),
            doc_kind: DocKind::Prose,
            language_tag: "en".into(),
        })
        .unwrap()
        .doc_id;
    let vi_b_rev = f
        .editor
        .ed_doc_open(EdDocOpenReq {
            continue_writing: false,
            target: DocTarget {
                context_id: ctx_b,
                doc_id: vi_b,
            },
            pane_id: "b".into(),
            is_main_pane: false,
            workspace_key: None,
        })
        .unwrap()
        .revision_id;
    let en_b_ver = crate::foundation::n4_versions::ver_list(
        &f.vault,
        VerListReq {
            context_id: ctx_b,
            doc_id: en_b,
        },
    )
    .unwrap()
    .versions[0]
        .version_id;
    let b_binding = Uuid::new_v4();
    f.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO tr_sources (source_binding_id, context_id, translated_doc_id,
                    translated_version_id, source_doc_id, source_revision_id, confirmed_utc_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, 200)",
                params![
                    b_binding.as_bytes(),
                    ctx_b.to_bytes(),
                    en_b.to_bytes(),
                    en_b_ver.as_bytes(),
                    vi_b.to_bytes(),
                    vi_b_rev.as_bytes(),
                ],
            )?;
            Ok(())
        })
        .unwrap();
    (story_b, ctx_b, vi_b, vi_b_rev, en_b, en_b_ver, b_binding)
}

fn seed_library_pair(f: &Fixture) -> (ContextId, DocId, Uuid, DocId, Uuid) {
    let lib_ctx: [u8; 16] = f
        .vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT c.context_id FROM contexts c JOIN scopes s ON s.scope_id = c.scope_id
                 WHERE s.scope_kind = 'library'",
                [],
                |row| row.get(0),
            )?)
        })
        .unwrap();
    let lib_ctx = ContextId(Uuid::from_bytes(lib_ctx));
    let vi = f
        .editor
        .ed_doc_create(EdDocCreateReq {
            op_id: OpId::new(),
            context_id: lib_ctx,
            volume_id: None,
            title: "Library VI".into(),
            doc_kind: DocKind::Prose,
            language_tag: "vi".into(),
        })
        .unwrap()
        .doc_id;
    let en = f
        .editor
        .ed_doc_create(EdDocCreateReq {
            op_id: OpId::new(),
            context_id: lib_ctx,
            volume_id: None,
            title: "Library EN".into(),
            doc_kind: DocKind::Prose,
            language_tag: "en".into(),
        })
        .unwrap()
        .doc_id;
    // Lưu revision auto để kiểm retained_revision_ids giữ lại dưới HistoryPolicy::Automatic.
    let target = DocTarget {
        context_id: lib_ctx,
        doc_id: vi,
    };
    let opened = f
        .editor
        .ed_doc_open(EdDocOpenReq {
            continue_writing: false,
            target,
            pane_id: "lib".into(),
            is_main_pane: false,
            workspace_key: None,
        })
        .unwrap();
    let token = f.editor.acquire_edit_rights(target, "lib").unwrap();
    let vi_rev = f
        .editor
        .ed_doc_save(EdDocSaveReq {
            op_id: OpId::new(),
            target,
            pane_id: "lib".into(),
            edit_token: token,
            expected_rev: opened.revision_id,
            save_kind: SaveKind::Auto,
            content: json!({"type":"doc","content":[{"type":"paragraph","content":[{"type":"text","text":"Auto VI"}]}]}),
        })
        .unwrap()
        .revision_id;
    f.editor.release_edit_rights(token).unwrap();
    let en_ver = crate::foundation::n4_versions::ver_list(
        &f.vault,
        VerListReq {
            context_id: lib_ctx,
            doc_id: en,
        },
    )
    .unwrap()
    .versions[0]
        .version_id;
    (lib_ctx, vi, vi_rev, en, en_ver)
}

fn save_story_a_scenario(f: &Fixture) -> (Uuid, Uuid, Uuid, Uuid) {
    let r1 = f.save(f.vi_doc, "Bản Việt R1");
    let en_v1 = f.versions(f.en_doc)[0].version_id;
    let en_v2 = f.add_version(f.en_doc);

    let ext_id = set_source(
        &f.vault,
        &SetSourceReq {
            op_id: OpId::new(),
            context_id: f.context_id,
            translated_doc_id: f.en_doc,
            translated_version_id: en_v1,
            source: SourceReference::External(ExternalSource {
                label: "Bản dịch nhóm X".into(),
                url: Some("https://example.org/group-x".into()),
            }),
            confirmed: false,
        },
        1_700_000_000_111,
    )
    .unwrap();
    let rev_id = set_source(
        &f.vault,
        &SetSourceReq {
            op_id: OpId::new(),
            context_id: f.context_id,
            translated_doc_id: f.en_doc,
            translated_version_id: en_v2,
            source: SourceReference::Revision {
                doc_id: f.vi_doc,
                revision_id: r1,
            },
            confirmed: false,
        },
        1_700_000_000_123,
    )
    .unwrap();
    // Tiến đầu VI v1 từ R1 sang R2 trước khi tách VI v2 để EN v2 mang needs_review.
    let r2 = f.save(f.vi_doc, "Bản Việt R2");
    assert_ne!(r1, r2);
    f.add_version(f.vi_doc);
    f.save(f.vi_doc, "Bản Việt V2");
    (ext_id, rev_id, en_v1, en_v2)
}

// Bảng ca 1 + điều kiện 1: sao lưu và phục hồi giữ đủ ID, mốc xác nhận và needs_review.
#[test]
// Nghiệm thu P-M30: hồi quy, xanh trên mã cũ khi gói chỉ có liên kết.
fn p_m38_01_backup_and_restore_preserve_bindings_timestamps_and_needs_review() {
    let f = Fixture::new();
    let (ext_id, rev_id, en_v1, en_v2) = save_story_a_scenario(&f);
    // Bản dịch trống thì không có gì để «cần rà» (P-K33 ca 5b).
    f.save(f.en_doc, "English V2");
    let _other = seed_second_story(&f);
    let out = TempDir::new();
    let package =
        capture_with_m10(&f.vault, &out.0, PackageScope::Library, HistoryPolicy::Full).unwrap();
    let restore_dir = TempDir::new();
    let restored = restore_with_m10(&package, &restore_dir.0);

    restored
        .read(DbFile::Workspace, |db| {
            assert!(super::terms(db, f.story_id)?.is_empty());
            assert!(
                !db.prepare("SELECT 1 FROM tr_context_packages")?
                    .exists([])?
            );
            Ok(())
        })
        .unwrap();
    let sources = list_sources(&restored, f.context_id, f.en_doc).unwrap();
    assert_eq!(sources.len(), 2);
    assert_eq!(sources[0].translated_version_id, en_v1);
    let first = sources[0].source.as_ref().unwrap();
    assert_eq!(first.source_binding_id, ext_id);
    assert_eq!(
        first.reference,
        SourceReference::External(ExternalSource {
            label: "Bản dịch nhóm X".into(),
            url: Some("https://example.org/group-x".into()),
        })
    );
    assert_eq!(sources[1].translated_version_id, en_v2);
    let second = sources[1].source.as_ref().unwrap();
    assert_eq!(second.source_binding_id, rev_id);
    assert_eq!(second.status, Some(SourceStatus::NeedsReview));

    let rows: Vec<_> = stored_rows(&restored)
        .into_iter()
        .filter(|row| row.translated_doc_id == f.en_doc.0)
        .collect();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].id, ext_id);
    assert_eq!(rows[0].context_id, f.context_id.0);
    assert_eq!(rows[0].translated_version_id, en_v1);
    assert_eq!(
        serde_json::from_str::<ExternalSource>(rows[0].external_source_ref.as_deref().unwrap())
            .unwrap(),
        ExternalSource {
            label: "Bản dịch nhóm X".into(),
            url: Some("https://example.org/group-x".into()),
        }
    );
    assert_eq!(rows[0].confirmed_utc_ms, 1_700_000_000_111);
    assert_eq!(rows[0].active, 1);
    assert_eq!(rows[1].id, rev_id);
    assert_eq!(rows[1].context_id, f.context_id.0);
    assert_eq!(rows[1].translated_version_id, en_v2);
    assert!(rows[1].external_source_ref.is_none());
    assert_eq!(rows[1].confirmed_utc_ms, 1_700_000_000_123);
    assert_eq!(rows[1].active, 1);
}

// Bảng ca 2: đổi nguồn EN v2 hai lần rồi sao lưu/phục hồi giữ cả 3 dòng lịch sử.
#[test]
fn p_m38_02_source_change_history_preserves_three_rows_and_single_active() {
    let f = Fixture::new();
    let r1 = f.save(f.vi_doc, "Nguồn một");
    let r2 = f.save(f.vi_doc, "Nguồn hai");
    let en_v2 = f.add_version(f.en_doc);
    let id1 = set_source(
        &f.vault,
        &SetSourceReq {
            op_id: OpId::new(),
            context_id: f.context_id,
            translated_doc_id: f.en_doc,
            translated_version_id: en_v2,
            source: SourceReference::Revision {
                doc_id: f.vi_doc,
                revision_id: r1,
            },
            confirmed: false,
        },
        10,
    )
    .unwrap();
    let id2 = set_source(
        &f.vault,
        &SetSourceReq {
            op_id: OpId::new(),
            context_id: f.context_id,
            translated_doc_id: f.en_doc,
            translated_version_id: en_v2,
            source: SourceReference::External(ExternalSource {
                label: "Nguồn giữa".into(),
                url: None,
            }),
            confirmed: true,
        },
        20,
    )
    .unwrap();
    let id3 = set_source(
        &f.vault,
        &SetSourceReq {
            op_id: OpId::new(),
            context_id: f.context_id,
            translated_doc_id: f.en_doc,
            translated_version_id: en_v2,
            source: SourceReference::Revision {
                doc_id: f.vi_doc,
                revision_id: r2,
            },
            confirmed: true,
        },
        30,
    )
    .unwrap();

    let out = TempDir::new();
    let package =
        capture_with_m10(&f.vault, &out.0, PackageScope::Library, HistoryPolicy::Full).unwrap();
    let restore_dir = TempDir::new();
    let restored = restore_with_m10(&package, &restore_dir.0);
    let rows = stored_rows(&restored);
    assert_eq!(rows.len(), 3);
    assert_eq!(
        rows.iter()
            .map(|row| (row.id, row.active, row.confirmed_utc_ms))
            .collect::<Vec<_>>(),
        vec![(id1, 0, 10), (id2, 0, 20), (id3, 1, 30)]
    );
    assert_eq!(rows.iter().filter(|row| row.active == 1).count(), 1);
}

// Bảng ca 3 + điều kiện 1: xuất LibraryItem EN tự kéo Doc VI (kể cả revision auto) và lọc Truyện ngoài gói.
#[test]
fn p_m38_03_library_item_pulls_source_doc_and_excludes_unrelated_story_rows() {
    let f = Fixture::new();
    let (lib_ctx, vi_doc, vi_rev, en_doc, en_ver) = seed_library_pair(&f);
    let lib_binding = Uuid::new_v4();
    let story_binding = Uuid::new_v4();
    let story_doc = f
        .editor
        .ed_doc_create(EdDocCreateReq {
            op_id: OpId::new(),
            context_id: f.context_id,
            volume_id: None,
            title: "Story VI".into(),
            doc_kind: DocKind::Prose,
            language_tag: "vi".into(),
        })
        .unwrap()
        .doc_id;
    let story_rev = f
        .editor
        .ed_doc_open(EdDocOpenReq {
            continue_writing: false,
            target: DocTarget {
                context_id: f.context_id,
                doc_id: story_doc,
            },
            pane_id: "s".into(),
            is_main_pane: false,
            workspace_key: None,
        })
        .unwrap()
        .revision_id;
    let en_lib_rev = f
        .editor
        .ed_doc_open(EdDocOpenReq {
            continue_writing: false,
            target: DocTarget {
                context_id: lib_ctx,
                doc_id: en_doc,
            },
            pane_id: "lib-en".into(),
            is_main_pane: false,
            workspace_key: None,
        })
        .unwrap()
        .revision_id;
    f.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO tr_sources (source_binding_id, context_id, translated_doc_id,
                    translated_version_id, source_doc_id, source_revision_id, confirmed_utc_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, 50)",
                params![
                    lib_binding.as_bytes(),
                    lib_ctx.to_bytes(),
                    en_doc.to_bytes(),
                    en_ver.as_bytes(),
                    vi_doc.to_bytes(),
                    vi_rev.as_bytes(),
                ],
            )?;
            // Đặt bản dịch trong Truyện A kèm dòng tr_reviews ngoài miền để chứng minh bộ lọc phạm vi.
            tx.execute(
                "INSERT INTO doc_placements VALUES (?1, ?2, ?3, NULL, 'z')",
                params![f.context_id.to_bytes(), en_doc.to_bytes(), f.story_id.to_bytes()],
            )?;
            tx.execute(
                "INSERT INTO doc_version_tips VALUES (?1, ?2, ?3, ?4)",
                params![f.context_id.to_bytes(), en_doc.to_bytes(), en_ver.as_bytes(), en_lib_rev.as_bytes()],
            )?;
            tx.execute(
                "INSERT INTO doc_heads (context_id, doc_id, main_version_id, main_auto, working_revision_id, last_content_write_utc_ms)
                 VALUES (?1, ?2, ?3, 1, ?4, 1)",
                params![f.context_id.to_bytes(), en_doc.to_bytes(), en_ver.as_bytes(), en_lib_rev.as_bytes()],
            )?;
            tx.execute(
                "INSERT INTO tr_sources (source_binding_id, context_id, translated_doc_id,
                    translated_version_id, source_doc_id, source_revision_id, confirmed_utc_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, 60)",
                params![
                    story_binding.as_bytes(),
                    f.context_id.to_bytes(),
                    en_doc.to_bytes(),
                    en_ver.as_bytes(),
                    story_doc.to_bytes(),
                    story_rev.as_bytes(),
                ],
            )?;
            tx.execute(
                "INSERT INTO tr_reviews (review_id, source_binding_id, source_doc_id, source_revision_id,
                    translated_doc_id, translated_revision_id, reviewed_utc_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, 70)",
                params![
                    Uuid::new_v4().as_bytes(),
                    story_binding.as_bytes(),
                    story_doc.to_bytes(),
                    story_rev.as_bytes(),
                    en_doc.to_bytes(),
                    en_lib_rev.as_bytes(),
                ],
            )?;
            Ok(())
        })
        .unwrap();

    let out = TempDir::new();
    let package = capture_with_m10(
        &f.vault,
        &out.0,
        PackageScope::LibraryItem(en_doc.0),
        HistoryPolicy::Automatic,
    )
    .unwrap();
    let empty_dir = TempDir::new();
    let empty_vault = Vault::open(&empty_dir.0).unwrap();
    import_with_m10(&empty_vault, &package, &ImportRequest::default()).unwrap();

    let rows = stored_rows(&empty_vault);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].id, lib_binding);
    assert_eq!(rows[0].source_doc_id, Some(vi_doc.0));
    assert_eq!(rows[0].source_revision_id, Some(vi_rev));
    let rev_exists: bool = empty_vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT EXISTS(SELECT 1 FROM doc_revisions WHERE doc_id = ?1 AND revision_id = ?2)",
                params![vi_doc.to_bytes(), vi_rev.as_bytes()],
                |row| row.get(0),
            )?)
        })
        .unwrap();
    assert!(rev_exists);
}

// Bảng ca 4: tắt lang.pair vẫn chụp và nạp đầy đủ.
#[test]
fn p_m38_04_pair_feature_off_still_captures_and_restores() {
    let f = Fixture::new();
    let (ext_id, rev_id, ..) = save_story_a_scenario(&f);
    f.set_level(ModuleLevel::Off);

    let out = TempDir::new();
    let package =
        capture_with_m10(&f.vault, &out.0, PackageScope::Library, HistoryPolicy::Full).unwrap();
    let restore_dir = TempDir::new();
    let restored = restore_with_m10(&package, &restore_dir.0);
    let ids: Vec<Uuid> = stored_rows(&restored)
        .into_iter()
        .map(|row| row.id)
        .collect();
    assert_eq!(ids, vec![ext_id, rev_id]);
}

// Bảng ca 5 + điều kiện 2: gói thiếu revision nguồn bị từ chối bằng io.unreadable và không ghi M10.
#[test]
fn p_m38_05_missing_source_revision_is_rejected_without_writes() {
    let f = Fixture::new();
    let r1 = f.save(f.vi_doc, "Nguồn");
    let en_v2 = f.add_version(f.en_doc);
    set_source(
        &f.vault,
        &SetSourceReq {
            op_id: OpId::new(),
            context_id: f.context_id,
            translated_doc_id: f.en_doc,
            translated_version_id: en_v2,
            source: SourceReference::Revision {
                doc_id: f.vi_doc,
                revision_id: r1,
            },
            confirmed: false,
        },
        10,
    )
    .unwrap();
    let out = TempDir::new();
    let package = capture_with_m10(
        &f.vault,
        &out.0,
        PackageScope::Story(f.story_id.0),
        HistoryPolicy::Full,
    )
    .unwrap();
    let baseline_dir = TempDir::new();
    let baseline_vault = Vault::open(&baseline_dir.0).unwrap();
    import_with_m10(&baseline_vault, &package, &ImportRequest::default()).unwrap();
    let baseline_rows = stored_rows(&baseline_vault);
    assert_eq!(baseline_rows.len(), 1);
    assert_eq!(baseline_rows[0].source_revision_id, Some(r1));

    let missing_rev = Uuid::new_v4();
    let m10_path = manifest_batch_path(&package, "records/modules/m10_tr/");
    let mut records = read_batch(&package, &m10_path);
    records[0]["source_revision_id"] = json!(missing_rev);
    rewrite_batch(&package, &m10_path, &records);

    let empty_dir = TempDir::new();
    let empty_vault = Vault::open(&empty_dir.0).unwrap();
    let error = import_with_m10(&empty_vault, &package, &ImportRequest::default()).unwrap_err();
    assert_eq!(error.code, "io.unreadable");
    assert!(
        error.detail.as_deref().is_some_and(|detail| {
            detail.contains("Missing reference source_revision_id to doc_revision")
                && detail.contains(&missing_rev.to_string())
        }),
        "unexpected error detail: {:?}",
        error.detail
    );
    assert!(stored_rows(&empty_vault).is_empty());
}

// Bảng ca 6 + điều kiện 2: url: null, trường dư, active sai, thiếu/trùng nguồn và kind lạ đều bị từ chối.
#[test]
fn p_m38_06_invalid_records_and_unknown_kind_are_rejected_without_writes() {
    let f = Fixture::new();
    let en_v1 = f.versions(f.en_doc)[0].version_id;
    let id = set_source(
        &f.vault,
        &SetSourceReq {
            op_id: OpId::new(),
            context_id: f.context_id,
            translated_doc_id: f.en_doc,
            translated_version_id: en_v1,
            source: SourceReference::External(ExternalSource {
                label: "X".into(),
                url: None,
            }),
            confirmed: false,
        },
        10,
    )
    .unwrap();
    let out = TempDir::new();
    let package = capture_with_m10(
        &f.vault,
        &out.0,
        PackageScope::Story(f.story_id.0),
        HistoryPolicy::Full,
    )
    .unwrap();
    let baseline_dir = TempDir::new();
    let baseline_vault = Vault::open(&baseline_dir.0).unwrap();
    import_with_m10(&baseline_vault, &package, &ImportRequest::default()).unwrap();
    let baseline_rows = stored_rows(&baseline_vault);
    assert_eq!(baseline_rows.len(), 1);
    assert_eq!(baseline_rows[0].id, id);

    let m10_path = manifest_batch_path(&package, "records/modules/m10_tr/");
    let base = read_batch(&package, &m10_path)[0].clone();

    let mut null_url = base.clone();
    null_url["external_source_ref"] = json!({"label": "X", "url": null});
    rewrite_batch(&package, &m10_path, &[null_url]);
    let empty_dir = TempDir::new();
    let empty_vault = Vault::open(&empty_dir.0).unwrap();
    let error = import_with_m10(&empty_vault, &package, &ImportRequest::default()).unwrap_err();
    assert_eq!(error.code, "io.unreadable");
    assert!(
        error.detail.as_deref().is_some_and(|detail| {
            detail.contains("Invalid translation record")
                && detail.contains("invalid type: null")
                && detail.contains("expected a string")
        }),
        "unexpected error detail: {:?}",
        error.detail
    );
    assert!(stored_rows(&empty_vault).is_empty());

    use crate::foundation::n1_vault::package::RestoreCodec;
    let codec = TrPackageCodec;
    let mut bad_missing_source = base.clone();
    bad_missing_source["external_source_ref"] = Value::Null;
    assert_eq!(
        codec.validate(&bad_missing_source).unwrap_err().code,
        "io.unreadable"
    );

    let mut bad_both = base.clone();
    bad_both["source_doc_id"] = json!(f.vi_doc.0);
    bad_both["source_revision_id"] = json!(Uuid::new_v4());
    assert_eq!(codec.validate(&bad_both).unwrap_err().code, "io.unreadable");

    let mut bad_half_pair = base.clone();
    bad_half_pair["external_source_ref"] = Value::Null;
    bad_half_pair["source_doc_id"] = json!(f.vi_doc.0);
    assert_eq!(
        codec.validate(&bad_half_pair).unwrap_err().code,
        "io.unreadable"
    );

    let mut bad_active = base.clone();
    bad_active["active"] = json!(2);
    assert_eq!(
        codec.validate(&bad_active).unwrap_err().code,
        "io.unreadable"
    );

    let mut bad_bool_active = base.clone();
    bad_bool_active["active"] = json!(true);
    assert_eq!(
        codec.validate(&bad_bool_active).unwrap_err().code,
        "io.unreadable"
    );

    let mut bad_extra = base.clone();
    bad_extra["extra"] = json!(1);
    assert_eq!(
        codec.validate(&bad_extra).unwrap_err().code,
        "io.unreadable"
    );

    let mut bad_version = base.clone();
    bad_version["codec_version"] = json!(2);
    assert_eq!(
        codec.validate(&bad_version).unwrap_err().code,
        "io.unreadable"
    );

    // Điểm 2 quyết định TL: kind lạ trả unsupported_table, không bỏ qua lặng lẽ.
    let mut unknown_kind = base;
    unknown_kind["id"] = json!(id);
    unknown_kind["kind"] = json!("tr_reviews");
    let unknown_error = codec.validate(&unknown_kind).unwrap_err();
    assert_eq!(unknown_error.code, "io.unreadable");
    assert_eq!(
        unknown_error.fields,
        Some(vec![FieldError {
            field: "tr_reviews".into(),
            reason_key: "unsupported_table".into(),
        }])
    );
}

// Bảng ca 7 + điều kiện 2: nhập lần đầu vào kho trống với thứ tự bản ghi đảo (active=1 trước active=0).
#[test]
fn p_m38_07_first_import_handles_shuffled_active_and_inactive_records() {
    let f = Fixture::new();
    let r1 = f.save(f.vi_doc, "Nguồn một");
    let en_v2 = f.add_version(f.en_doc);
    let id1 = set_source(
        &f.vault,
        &SetSourceReq {
            op_id: OpId::new(),
            context_id: f.context_id,
            translated_doc_id: f.en_doc,
            translated_version_id: en_v2,
            source: SourceReference::Revision {
                doc_id: f.vi_doc,
                revision_id: r1,
            },
            confirmed: false,
        },
        10,
    )
    .unwrap();
    let id2 = set_source(
        &f.vault,
        &SetSourceReq {
            op_id: OpId::new(),
            context_id: f.context_id,
            translated_doc_id: f.en_doc,
            translated_version_id: en_v2,
            source: SourceReference::External(ExternalSource {
                label: "Nguồn mới".into(),
                url: None,
            }),
            confirmed: true,
        },
        20,
    )
    .unwrap();
    let out = TempDir::new();
    let package = capture_with_m10(
        &f.vault,
        &out.0,
        PackageScope::Story(f.story_id.0),
        HistoryPolicy::Full,
    )
    .unwrap();
    let m10_path = manifest_batch_path(&package, "records/modules/m10_tr/");
    let mut records = read_batch(&package, &m10_path);
    records.sort_by_key(|row| -row["active"].as_i64().unwrap());
    assert_eq!(records[0]["active"], 1);
    assert_eq!(records[1]["active"], 0);
    rewrite_batch(&package, &m10_path, &records);

    let empty_dir = TempDir::new();
    let empty_vault = Vault::open(&empty_dir.0).unwrap();
    import_with_m10(&empty_vault, &package, &ImportRequest::default()).unwrap();
    let rows = stored_rows(&empty_vault);
    assert_eq!(
        rows.iter()
            .map(|row| (row.id, row.active, row.confirmed_utc_ms))
            .collect::<Vec<_>>(),
        vec![(id1, 0, 10), (id2, 1, 20)]
    );
}

// Bảng ca 8 + điều kiện 2: thiếu codec m10_tr trả fields[] gộp và sắp thứ tự cùng mô-đun khác.
#[test]
fn p_m38_08_missing_m10_codec_reports_sorted_deduplicated_fields() {
    let f = Fixture::new();
    save_story_a_scenario(&f);
    f.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO objects (object_id, kind, owner_part, owner_scope_id, created_utc_ms, updated_utc_ms)
                 VALUES (?1, 'idea', 'm01_idea', ?2, 1, 1)",
                params![Uuid::new_v4().as_bytes(), f.story_id.to_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let out = TempDir::new();
    let empty_codecs = CodecRegistry::default();
    let error = capture_without_m10(
        &f.vault,
        &out.0,
        PackageScope::Story(f.story_id.0),
        &empty_codecs,
    )
    .unwrap_err();
    assert_eq!(error.code, "io.unreadable");
    assert_eq!(
        error.fields,
        Some(vec![
            FieldError {
                field: "m01_idea".into(),
                reason_key: "missing_codec".into(),
            },
            FieldError {
                field: TR_CODEC_NAME.into(),
                reason_key: "missing_codec".into(),
            },
        ])
    );
}

// Điểm 1 quyết định TL: nhập lại gói vào chính kho đích theo P-A45 (TakeIncoming và KeepLocal).
#[test]
fn p_m38_reimport_into_same_vault_respects_parent_decision() {
    let f = Fixture::new();
    let r1 = f.save(f.vi_doc, "Nguồn một");
    let en_v2 = f.add_version(f.en_doc);
    let pkg_binding = set_source(
        &f.vault,
        &SetSourceReq {
            op_id: OpId::new(),
            context_id: f.context_id,
            translated_doc_id: f.en_doc,
            translated_version_id: en_v2,
            source: SourceReference::Revision {
                doc_id: f.vi_doc,
                revision_id: r1,
            },
            confirmed: false,
        },
        10,
    )
    .unwrap();
    let out = TempDir::new();
    let package = capture_with_m10(
        &f.vault,
        &out.0,
        PackageScope::Story(f.story_id.0),
        HistoryPolicy::Full,
    )
    .unwrap();

    // Nhập lại đúng ID đang hoạt động: không trùng khóa chính, không vỡ chỉ mục duy nhất.
    let take_request = ImportRequest {
        decisions: [(f.en_doc.0, ImportDecision::TakeIncoming)].into(),
        ..Default::default()
    };
    import_with_m10(&f.vault, &package, &take_request).unwrap();
    let after_same = stored_rows(&f.vault);
    assert_eq!(after_same.len(), 1);
    assert_eq!(after_same[0].id, pkg_binding);
    assert_eq!(after_same[0].active, 1);

    // Đổi nguồn cục bộ sau khi xuất gói rồi thử KeepLocal và TakeIncoming.
    let local_binding = set_source(
        &f.vault,
        &SetSourceReq {
            op_id: OpId::new(),
            context_id: f.context_id,
            translated_doc_id: f.en_doc,
            translated_version_id: en_v2,
            source: SourceReference::External(ExternalSource {
                label: "Nguồn cục bộ mới".into(),
                url: None,
            }),
            confirmed: true,
        },
        50,
    )
    .unwrap();
    let keep_request = ImportRequest {
        decisions: [(f.en_doc.0, ImportDecision::KeepLocal)].into(),
        ..Default::default()
    };
    import_with_m10(&f.vault, &package, &keep_request).unwrap();
    let after_keep = stored_rows(&f.vault);
    assert_eq!(
        after_keep
            .iter()
            .filter(|row| row.active == 1)
            .map(|row| row.id)
            .collect::<Vec<_>>(),
        vec![local_binding]
    );

    import_with_m10(&f.vault, &package, &take_request).unwrap();
    let after_take = stored_rows(&f.vault);
    assert_eq!(
        after_take
            .iter()
            .filter(|row| row.active == 1)
            .map(|row| row.id)
            .collect::<Vec<_>>(),
        vec![pkg_binding]
    );
    assert_eq!(
        after_take
            .iter()
            .filter(|row| row.active == 0)
            .map(|row| row.id)
            .collect::<Vec<_>>(),
        vec![local_binding]
    );
}

// Hồi quy R1 + ca kề: TakeIncoming hạ active mọi phiên bản cũ trong cùng ngữ cảnh nhập,
// không đụng ngữ cảnh khác và tôn trọng KeepLocal cùng lô chỉ có bản ghi inactive.
#[test]
fn p_m38_reimport_deactivates_local_only_versions_within_context() {
    let f = Fixture::new();
    let en_v1 = f.versions(f.en_doc)[0].version_id;
    let en_v2 = f.add_version(f.en_doc);
    let pkg_v2 = set_source(
        &f.vault,
        &SetSourceReq {
            op_id: OpId::new(),
            context_id: f.context_id,
            translated_doc_id: f.en_doc,
            translated_version_id: en_v2,
            source: SourceReference::External(ExternalSource {
                label: "package".into(),
                url: None,
            }),
            confirmed: false,
        },
        10,
    )
    .unwrap();
    let out = TempDir::new();
    let package = capture_with_m10(
        &f.vault,
        &out.0,
        PackageScope::Story(f.story_id.0),
        HistoryPolicy::Full,
    )
    .unwrap();

    // Sau khi xuất gói: gắn v1 chỉ có ở máy và thay v2 bằng nguồn cục bộ.
    let local_v1 = set_source(
        &f.vault,
        &SetSourceReq {
            op_id: OpId::new(),
            context_id: f.context_id,
            translated_doc_id: f.en_doc,
            translated_version_id: en_v1,
            source: SourceReference::External(ExternalSource {
                label: "local only".into(),
                url: None,
            }),
            confirmed: false,
        },
        20,
    )
    .unwrap();
    let local_v2 = set_source(
        &f.vault,
        &SetSourceReq {
            op_id: OpId::new(),
            context_id: f.context_id,
            translated_doc_id: f.en_doc,
            translated_version_id: en_v2,
            source: SourceReference::External(ExternalSource {
                label: "local".into(),
                url: None,
            }),
            confirmed: true,
        },
        30,
    )
    .unwrap();

    // Gắn cùng en_doc vào một ngữ cảnh khác ngoài gói để kiểm phạm vi theo context_id.
    let story_b = lib_story_create(&f.vault, LibStoryCreateReq { op_id: OpId::new() }, 40)
        .unwrap()
        .story_id;
    let ctx_b = lib_story_get(&f.vault, LibStoryGetReq { story_id: story_b })
        .unwrap()
        .context_id;
    let en_v1_rev: [u8; 16] = f
        .vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT revision_id FROM doc_version_tips WHERE context_id = ?1 AND doc_id = ?2 AND version_id = ?3",
                params![f.context_id.to_bytes(), f.en_doc.to_bytes(), en_v1.as_bytes()],
                |row| row.get(0),
            )?)
        })
        .unwrap();
    let other_ctx_binding = Uuid::new_v4();
    f.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO doc_placements VALUES (?1, ?2, ?3, NULL, 'z')",
                params![ctx_b.to_bytes(), f.en_doc.to_bytes(), story_b.to_bytes()],
            )?;
            tx.execute(
                "INSERT INTO doc_version_tips VALUES (?1, ?2, ?3, ?4)",
                params![
                    ctx_b.to_bytes(),
                    f.en_doc.to_bytes(),
                    en_v1.as_bytes(),
                    en_v1_rev
                ],
            )?;
            tx.execute(
                "INSERT INTO doc_heads (context_id, doc_id, main_version_id, main_auto, working_revision_id, last_content_write_utc_ms)
                 VALUES (?1, ?2, ?3, 1, ?4, 1)",
                params![
                    ctx_b.to_bytes(),
                    f.en_doc.to_bytes(),
                    en_v1.as_bytes(),
                    en_v1_rev
                ],
            )?;
            tx.execute(
                "INSERT INTO tr_sources (source_binding_id, context_id, translated_doc_id,
                    translated_version_id, external_source_ref, active, confirmed_utc_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5, 1, 45)",
                params![
                    other_ctx_binding.as_bytes(),
                    ctx_b.to_bytes(),
                    f.en_doc.to_bytes(),
                    en_v1.as_bytes(),
                    r#"{"label":"other context"}"#,
                ],
            )?;
            Ok(())
        })
        .unwrap();

    // KeepLocal: giữ nguyên toàn bộ liên kết cục bộ ở cả hai ngữ cảnh.
    let keep_request = ImportRequest {
        decisions: [(f.en_doc.0, ImportDecision::KeepLocal)].into(),
        ..Default::default()
    };
    import_with_m10(&f.vault, &package, &keep_request).unwrap();
    let active_after_keep: Vec<Uuid> = stored_rows(&f.vault)
        .into_iter()
        .filter(|row| row.active == 1)
        .map(|row| row.id)
        .collect();
    assert_eq!(active_after_keep.len(), 3);
    assert!(active_after_keep.contains(&local_v1));
    assert!(active_after_keep.contains(&local_v2));
    assert!(active_after_keep.contains(&other_ctx_binding));

    // TakeIncoming (R1): chỉ pkg_v2 còn active ở ngữ cảnh Truyện A; local_v1 và local_v2 giữ lịch sử active=0;
    // ngữ cảnh Truyện B ngoài gói không bị chạm.
    let take_request = ImportRequest {
        decisions: [(f.en_doc.0, ImportDecision::TakeIncoming)].into(),
        ..Default::default()
    };
    import_with_m10(&f.vault, &package, &take_request).unwrap();
    let rows = stored_rows(&f.vault);
    let active_by_id = |id: Uuid| rows.iter().find(|row| row.id == id).unwrap().active;
    assert_eq!(active_by_id(pkg_v2), 1);
    assert_eq!(active_by_id(local_v2), 0);
    assert_eq!(active_by_id(local_v1), 0);
    assert_eq!(active_by_id(other_ctx_binding), 1);

    // Ca kề: lô chỉ có dòng inactive của v2 vẫn hạ active=0 cho v1 cục bộ trong cùng ngữ cảnh.
    let inactive_out = TempDir::new();
    let inactive_pkg = capture_with_m10(
        &f.vault,
        &inactive_out.0,
        PackageScope::Story(f.story_id.0),
        HistoryPolicy::Full,
    )
    .unwrap();
    let m10_path = manifest_batch_path(&inactive_pkg, "records/modules/m10_tr/");
    let mut only_inactive_v2: Vec<Value> = read_batch(&inactive_pkg, &m10_path)
        .into_iter()
        .filter(|record| record["id"] == json!(pkg_v2))
        .collect();
    only_inactive_v2[0]["active"] = json!(0);
    rewrite_batch(&inactive_pkg, &m10_path, &only_inactive_v2);
    import_with_m10(&f.vault, &inactive_pkg, &take_request).unwrap();
    let after_inactive = stored_rows(&f.vault);
    let active_after = |id: Uuid| {
        after_inactive
            .iter()
            .find(|row| row.id == id)
            .unwrap()
            .active
    };
    assert_eq!(active_after(pkg_v2), 0);
    assert_eq!(active_after(local_v2), 0);
    assert_eq!(active_after(local_v1), 0);
    assert_eq!(active_after(other_ctx_binding), 1);
}

// Chốt 20/12 + điều kiện phạm vi: chặn cả 6 bảng ngoài miền khi thuộc phạm vi, bỏ qua khi ngoài phạm vi.
#[test]
fn p_m38_unsupported_tables_block_only_rows_in_package_scope() {
    let f = Fixture::new();
    let r1 = f.save(f.vi_doc, "Nguồn một");
    let en_v1 = f.versions(f.en_doc)[0].version_id;
    let binding_a = set_source(
        &f.vault,
        &SetSourceReq {
            op_id: OpId::new(),
            context_id: f.context_id,
            translated_doc_id: f.en_doc,
            translated_version_id: en_v1,
            source: SourceReference::Revision {
                doc_id: f.vi_doc,
                revision_id: r1,
            },
            confirmed: false,
        },
        10,
    )
    .unwrap();
    let (story_b, ctx_b, vi_b, vi_b_rev, en_b, _en_b_ver, binding_b) = seed_second_story(&f);
    let en_b_rev = f
        .editor
        .ed_doc_open(EdDocOpenReq {
            continue_writing: false,
            target: DocTarget {
                context_id: ctx_b,
                doc_id: en_b,
            },
            pane_id: "en-b".into(),
            is_main_pane: false,
            workspace_key: None,
        })
        .unwrap()
        .revision_id;
    let group_b = Uuid::new_v4();
    let pkg_b = Uuid::new_v4();
    f.vault
        .write(DbFile::Workspace, |tx| {
            // Dòng ngoài miền của Truyện B (kể cả tham chiếu tình cờ tới Doc của Truyện A).
            tx.execute(
                "INSERT INTO tr_terms (term_id, scope_id, profile_id, profile_kind, source_lang, source_text, target_lang, target_text)
                 VALUES (?1, ?2, ?3, 'doc', 'vi', 'a', 'en', 'b')",
                params![Uuid::new_v4().as_bytes(), story_b.to_bytes(), f.vi_doc.to_bytes()],
            )?;
            tx.execute(
                "INSERT INTO tr_alignment_groups (group_id, source_binding_id) VALUES (?1, ?2)",
                params![group_b.as_bytes(), binding_b.as_bytes()],
            )?;
            tx.execute(
                "INSERT INTO tr_alignment_members (group_id, member_no, side_code, scene_id, scene_kind)
                 VALUES (?1, 1, 'source', ?2, 'doc')",
                params![group_b.as_bytes(), f.vi_doc.to_bytes()],
            )?;
            tx.execute(
                "INSERT INTO tr_reviews (review_id, source_binding_id, source_doc_id, source_revision_id,
                    translated_doc_id, translated_revision_id, reviewed_utc_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, 1)",
                params![Uuid::new_v4().as_bytes(), binding_b.as_bytes(), vi_b.to_bytes(), vi_b_rev.as_bytes(), en_b.to_bytes(), en_b_rev.as_bytes()],
            )?;
            tx.execute(
                "INSERT INTO tr_context_packages (package_id, context_id, created_utc_ms) VALUES (?1, ?2, 1)",
                params![pkg_b.as_bytes(), ctx_b.to_bytes()],
            )?;
            tx.execute(
                "INSERT INTO tr_context_items (package_id, item_no, item_kind, source_id, source_kind, approved_snapshot)
                 VALUES (?1, 1, 'note', ?2, 'doc', '{}')",
                params![pkg_b.as_bytes(), f.en_doc.to_bytes()],
            )?;
            Ok(())
        })
        .unwrap();

    // Xuất Truyện A phải thành công dù Truyện B có cả 6 bảng ngoài miền.
    let out = TempDir::new();
    capture_with_m10(
        &f.vault,
        &out.0,
        PackageScope::Story(f.story_id.0),
        HistoryPolicy::Full,
    )
    .unwrap();

    // Thêm cả 6 bảng vào Truyện A (trỏ vào binding của Truyện A) thì chặn đủ bảng chưa có codec và
    // sắp thứ tự tên bảng. `tr_reviews` đi theo gói từ P-M74.
    let en_a_rev = f
        .editor
        .ed_doc_open(EdDocOpenReq {
            continue_writing: false,
            target: DocTarget {
                context_id: f.context_id,
                doc_id: f.en_doc,
            },
            pane_id: "en-a".into(),
            is_main_pane: false,
            workspace_key: None,
        })
        .unwrap()
        .revision_id;
    let group_a = Uuid::new_v4();
    let pkg_a = Uuid::new_v4();
    f.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO tr_terms (term_id, scope_id, source_lang, source_text, target_lang, target_text)
                 VALUES (?1, ?2, 'vi', 'x', 'en', 'y')",
                params![Uuid::new_v4().as_bytes(), f.story_id.to_bytes()],
            )?;
            tx.execute(
                "INSERT INTO tr_alignment_groups (group_id, source_binding_id) VALUES (?1, ?2)",
                params![group_a.as_bytes(), binding_a.as_bytes()],
            )?;
            tx.execute(
                "INSERT INTO tr_alignment_members (group_id, member_no, side_code, scene_id, scene_kind)
                 VALUES (?1, 1, 'source', ?2, 'doc')",
                params![group_a.as_bytes(), f.vi_doc.to_bytes()],
            )?;
            tx.execute(
                "INSERT INTO tr_reviews (review_id, source_binding_id, source_doc_id, source_revision_id,
                    translated_doc_id, translated_revision_id, reviewed_utc_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, 2)",
                params![Uuid::new_v4().as_bytes(), binding_a.as_bytes(), f.vi_doc.to_bytes(), r1.as_bytes(), f.en_doc.to_bytes(), en_a_rev.as_bytes()],
            )?;
            tx.execute(
                "INSERT INTO tr_context_packages (package_id, context_id, created_utc_ms) VALUES (?1, ?2, 2)",
                params![pkg_a.as_bytes(), f.context_id.to_bytes()],
            )?;
            tx.execute(
                "INSERT INTO tr_context_items (package_id, item_no, item_kind, approved_snapshot)
                 VALUES (?1, 1, 'note', '{}')",
                params![pkg_a.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();

    let error = capture_with_m10(
        &f.vault,
        &TempDir::new().0,
        PackageScope::Story(f.story_id.0),
        HistoryPolicy::Full,
    )
    .unwrap_err();
    assert_eq!(error.code, "io.unreadable");
    assert_eq!(
        error.fields,
        Some(
            ["tr_alignment_groups", "tr_alignment_members"]
                .into_iter()
                .map(|table| FieldError {
                    field: table.into(),
                    reason_key: "unsupported_table".into(),
                })
                .collect()
        )
    );
}

// Ca kề: missing_codec không chặn LibraryItem chỉ có liên kết trong ngữ cảnh Truyện ngoài gói.
#[test]
fn p_m38_08_missing_codec_ignores_story_binding_outside_library_item_scope() {
    let f = Fixture::new();
    let (lib_ctx, _vi_doc, _vi_rev, en_doc, en_ver) = seed_library_pair(&f);
    let story_doc = f
        .editor
        .ed_doc_create(EdDocCreateReq {
            op_id: OpId::new(),
            context_id: f.context_id,
            volume_id: None,
            title: "Story VI".into(),
            doc_kind: DocKind::Prose,
            language_tag: "vi".into(),
        })
        .unwrap()
        .doc_id;
    let story_rev = f
        .editor
        .ed_doc_open(EdDocOpenReq {
            continue_writing: false,
            target: DocTarget {
                context_id: f.context_id,
                doc_id: story_doc,
            },
            pane_id: "sv".into(),
            is_main_pane: false,
            workspace_key: None,
        })
        .unwrap()
        .revision_id;
    let en_lib_rev = f
        .editor
        .ed_doc_open(EdDocOpenReq {
            continue_writing: false,
            target: DocTarget {
                context_id: lib_ctx,
                doc_id: en_doc,
            },
            pane_id: "le".into(),
            is_main_pane: false,
            workspace_key: None,
        })
        .unwrap()
        .revision_id;
    f.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO doc_placements VALUES (?1, ?2, ?3, NULL, 'z')",
                params![f.context_id.to_bytes(), en_doc.to_bytes(), f.story_id.to_bytes()],
            )?;
            tx.execute(
                "INSERT INTO doc_version_tips VALUES (?1, ?2, ?3, ?4)",
                params![f.context_id.to_bytes(), en_doc.to_bytes(), en_ver.as_bytes(), en_lib_rev.as_bytes()],
            )?;
            tx.execute(
                "INSERT INTO doc_heads (context_id, doc_id, main_version_id, main_auto, working_revision_id, last_content_write_utc_ms)
                 VALUES (?1, ?2, ?3, 1, ?4, 1)",
                params![f.context_id.to_bytes(), en_doc.to_bytes(), en_ver.as_bytes(), en_lib_rev.as_bytes()],
            )?;
            tx.execute(
                "INSERT INTO tr_sources (source_binding_id, context_id, translated_doc_id,
                    translated_version_id, source_doc_id, source_revision_id, confirmed_utc_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, 1)",
                params![
                    Uuid::new_v4().as_bytes(),
                    f.context_id.to_bytes(),
                    en_doc.to_bytes(),
                    en_ver.as_bytes(),
                    story_doc.to_bytes(),
                    story_rev.as_bytes(),
                ],
            )?;
            Ok(())
        })
        .unwrap();
    let out = TempDir::new();
    let empty_codecs = CodecRegistry::default();
    capture_without_m10(
        &f.vault,
        &out.0,
        PackageScope::LibraryItem(en_doc.0),
        &empty_codecs,
    )
    .unwrap();
}

// Ca kề: tr_terms/tr_context_* của Thư viện không chặn gói Truyện; nhóm/rà soát trỏ binding inactive vẫn chặn.
#[test]
fn p_m38_unsupported_tables_handle_library_scope_and_inactive_bindings() {
    let f = Fixture::new();
    let r1 = f.save(f.vi_doc, "Nguồn một");
    let en_v1 = f.versions(f.en_doc)[0].version_id;
    let inactive_id = set_source(
        &f.vault,
        &SetSourceReq {
            op_id: OpId::new(),
            context_id: f.context_id,
            translated_doc_id: f.en_doc,
            translated_version_id: en_v1,
            source: SourceReference::Revision {
                doc_id: f.vi_doc,
                revision_id: r1,
            },
            confirmed: false,
        },
        10,
    )
    .unwrap();
    set_source(
        &f.vault,
        &SetSourceReq {
            op_id: OpId::new(),
            context_id: f.context_id,
            translated_doc_id: f.en_doc,
            translated_version_id: en_v1,
            source: SourceReference::External(ExternalSource {
                label: "Thay".into(),
                url: None,
            }),
            confirmed: true,
        },
        20,
    )
    .unwrap();
    let (lib_scope, lib_ctx): ([u8; 16], [u8; 16]) = f
        .vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT s.scope_id, c.context_id FROM scopes s JOIN contexts c ON c.scope_id = s.scope_id
                 WHERE s.scope_kind = 'library'",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )?)
        })
        .unwrap();
    let lib_pkg = Uuid::new_v4();
    f.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO tr_terms (term_id, scope_id, source_lang, source_text, target_lang, target_text)
                 VALUES (?1, ?2, 'vi', 'l', 'en', 'r')",
                params![Uuid::new_v4().as_bytes(), lib_scope],
            )?;
            tx.execute(
                "INSERT INTO tr_context_packages (package_id, context_id, created_utc_ms) VALUES (?1, ?2, 1)",
                params![lib_pkg.as_bytes(), lib_ctx],
            )?;
            tx.execute(
                "INSERT INTO tr_context_items (package_id, item_no, item_kind, approved_snapshot)
                 VALUES (?1, 1, 'note', '{}')",
                params![lib_pkg.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();

    // Xuất Truyện A không bị chặn bởi dữ liệu sở hữu bởi Thư viện.
    let out = TempDir::new();
    capture_with_m10(
        &f.vault,
        &out.0,
        PackageScope::Story(f.story_id.0),
        HistoryPolicy::Full,
    )
    .unwrap();

    // Gắn tr_alignment_groups vào binding đã tắt (active = 0) của Truyện A thì phải chặn.
    let group_id = Uuid::new_v4();
    f.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO tr_alignment_groups (group_id, source_binding_id) VALUES (?1, ?2)",
                params![group_id.as_bytes(), inactive_id.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let err = capture_with_m10(
        &f.vault,
        &TempDir::new().0,
        PackageScope::Story(f.story_id.0),
        HistoryPolicy::Full,
    )
    .unwrap_err();
    assert_eq!(err.code, "io.unreadable");
    assert_eq!(
        err.fields,
        Some(vec![FieldError {
            field: "tr_alignment_groups".into(),
            reason_key: "unsupported_table".into(),
        }])
    );

    // Gói Toàn Thư viện thấy cả dữ liệu Thư viện lẫn nhóm căn chỉnh của Truyện A.
    let lib_err = capture_with_m10(
        &f.vault,
        &TempDir::new().0,
        PackageScope::Library,
        HistoryPolicy::Full,
    )
    .unwrap_err();
    assert_eq!(
        lib_err.fields,
        Some(
            ["tr_alignment_groups",]
                .into_iter()
                .map(|table| FieldError {
                    field: table.into(),
                    reason_key: "unsupported_table".into(),
                })
                .collect()
        )
    );
}

// Ca kề: lô nạp chứa hai dòng active = 1 cùng (context_id, translated_version_id) bị từ chối toàn bộ.
#[test]
fn p_m38_06_load_rejects_duplicate_active_binding_and_self_source() {
    use crate::foundation::n1_vault::package::RestoreCodec;

    let f = Fixture::new();
    let en_v1 = f.versions(f.en_doc)[0].version_id;
    let first = json!({
        "id": Uuid::new_v4(),
        "kind": "tr_source",
        "codec_version": 1,
        "context_id": f.context_id.0,
        "translated_doc_id": f.en_doc.0,
        "translated_version_id": en_v1,
        "source_doc_id": Value::Null,
        "source_revision_id": Value::Null,
        "external_source_ref": {"label": "A"},
        "active": 1,
        "confirmed_utc_ms": 10,
    });
    let mut second = first.clone();
    second["id"] = json!(Uuid::new_v4());
    second["external_source_ref"] = json!({"label": "B"});
    let codec = TrPackageCodec;
    let err = f
        .vault
        .write(DbFile::Workspace, |tx| {
            codec.load(tx, &[first.clone(), second])
        })
        .unwrap_err();
    assert_eq!(err.code, "io.unreadable");
    assert!(stored_rows(&f.vault).is_empty());

    let mut self_ref = first.clone();
    self_ref["external_source_ref"] = Value::Null;
    self_ref["source_doc_id"] = json!(f.en_doc.0);
    self_ref["source_revision_id"] = json!(Uuid::new_v4());
    assert_eq!(codec.validate(&self_ref).unwrap_err().code, "io.unreadable");

    let mut string_ext = first;
    string_ext["external_source_ref"] = json!("{\"label\":\"A\"}");
    assert_eq!(
        codec.validate(&string_ext).unwrap_err().code,
        "io.unreadable"
    );
}

// Nghiệm thu P-M30: phục hồi và nhập lại theo quyết định của cha.
#[test]
fn p_m30_restore_and_reimport() {
    let f = Fixture::new();
    let rev = f.save(f.vi_doc, "Chương 3");
    let term = Uuid::new_v4();
    let package = Uuid::new_v4();
    let scope = f.story_id.0;
    let doc = f.vi_doc.0;
    let snapshot = json!({"text":"Chương 3","range":null}).to_string();
    f.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO tr_terms(term_id, scope_id, source_lang, target_lang, source_text,
            target_text, status) VALUES(?1, ?2, 'vi', 'en', 'Kiếm Tâm', 'Heart Sword', 'pending')",
                params![term.as_bytes(), scope.as_bytes()],
            )?;
            tx.execute(
                "INSERT INTO tr_context_packages VALUES(?1,?2,'A',?3,1,2)",
                params![
                    package.as_bytes(),
                    f.context_id.to_bytes(),
                    json!({"doc_id":doc,"revision_id":rev,"target_lang":"en"}).to_string()
                ],
            )?;
            tx.execute(
                "INSERT INTO tr_context_items VALUES(?1,0,'excerpt',?2,'doc',?3)",
                params![package.as_bytes(), doc.as_bytes(), snapshot],
            )?;
            Ok(())
        })
        .unwrap();
    let out = TempDir::new();
    let path = capture_with_m10(
        &f.vault,
        &out.0,
        PackageScope::Story(scope),
        HistoryPolicy::Full,
    )
    .unwrap();
    let root = TempDir::new();
    let restored = restore_with_m10(&path, &root.0);
    let check = |v: &Vault, word: &str| {
        v.read(DbFile::Workspace, |db| {
            let (text, status, source, raw): (String, String, [u8; 16], String) = db.query_row(
                "SELECT target_text, status, source_id, approved_snapshot FROM tr_terms CROSS JOIN
            tr_context_items WHERE term_id=?1 AND package_id=?2",
                params![term.as_bytes(), package.as_bytes()],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )?;
            assert_eq!(text, word);
            assert_eq!(status, "pending");
            assert_eq!(source, doc.into_bytes());
            assert_eq!(raw, snapshot);
            Ok(())
        })
        .unwrap()
    };
    check(&restored, "Heart Sword");
    f.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute("UPDATE tr_terms SET target_text='Local'", [])?;
            tx.execute("INSERT INTO tr_terms(term_id,scope_id,source_lang,source_text,target_lang,target_text)
                         VALUES(?1,?2,'vi','Một','en','One')",params![Uuid::new_v4().as_bytes(),scope.as_bytes()])?;
            tx.execute("INSERT INTO tr_context_packages(package_id,context_id,reveal_limit,created_utc_ms)
                         SELECT ?1,context_id,reveal_limit,created_utc_ms FROM tr_context_packages",
                        [Uuid::new_v4().as_bytes()])?;
            Ok(())
        })
        .unwrap();
    for (decision, doc_choice, word, packages) in [
        (
            ImportDecision::KeepLocal,
            ImportDecision::KeepLocal,
            "Local",
            2,
        ),
        (
            ImportDecision::TakeIncoming,
            ImportDecision::KeepLocal,
            "Heart Sword",
            2,
        ),
        (
            ImportDecision::KeepLocal,
            ImportDecision::TakeIncoming,
            "Heart Sword",
            1,
        ),
    ] {
        import_with_m10(
            &f.vault,
            &path,
            &ImportRequest {
                decisions: [(scope, decision), (doc, doc_choice)].into(),
                ..Default::default()
            },
        )
        .unwrap();
        check(&f.vault, word);
        f.vault
            .read(DbFile::Workspace, |db| {
                let count = if word == "Local" { 2 } else { 1 };
                assert_eq!(super::terms(db, f.story_id)?.len(), count);
                assert_eq!(
                    db.query_row("SELECT count(*) FROM tr_context_packages", [], |r| r
                        .get::<_, i64>(0))?,
                    packages
                );
                Ok(())
            })
            .unwrap();
    }

    import_with_m10(
        &f.vault,
        &path,
        &ImportRequest {
            decisions: [(doc, ImportDecision::Copy)].into(),
            ..Default::default()
        },
    )
    .unwrap();
    f.vault
        .read(DbFile::Workspace, |db| {
            let mut stmt = db.prepare(
                "SELECT package_id,reveal_limit,source_id FROM tr_context_packages
 JOIN tr_context_items USING(package_id) WHERE item_kind='excerpt'",
            )?;
            let mut rows = stmt.query([])?;
            let mut seen = vec![];
            while let Some(row) = rows.next()? {
                let original = Uuid::from_bytes(row.get(0)?) == package;
                let meta: Value = serde_json::from_str(&row.get::<_, String>(1)?).unwrap();
                let d = Uuid::from_bytes(row.get(2)?);
                let revision: Uuid = serde_json::from_value(meta["revision_id"].clone()).unwrap();
                assert_eq!(meta["doc_id"], json!(d));
                assert_eq!(d == doc, original);
                assert_eq!(revision == rev, original);
                assert!(
                    db.prepare("SELECT 1 FROM doc_revisions WHERE doc_id=?1 AND revision_id=?2")?
                        .exists(params![d.as_bytes(), revision.as_bytes()])?
                );
                seen.push(original);
            }
            seen.sort();
            assert_eq!(seen, [false, true]);
            Ok(())
        })
        .unwrap();
}
mod moved;
pub(super) mod reviews;
mod same_language;
pub(super) mod sources;

// P-A71, Chặn A. Cùng nguồn gốc nhập dở, chỉ bản ghi vắng mới được nạp tự động.
fn interrupted_term(local: Option<&str>, broken: bool) {
    use crate::common::breakpoint::{is_breakpoint, with_breakpoints};
    let f = Fixture::new();
    let term = Uuid::new_v4();
    let scope = f.story_id.0;
    let insert = |vault: &Vault, word: &str| {
        vault
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "INSERT INTO tr_terms(term_id, scope_id, source_lang, target_lang,
                    source_text, target_text, status)
                 VALUES(?1, ?2, 'vi', 'en', 'Kiếm Tâm', ?3, 'pending')",
                    params![term.as_bytes(), scope.as_bytes(), word],
                )?;
                Ok(())
            })
            .unwrap();
    };
    let terms = |vault: &Vault| {
        vault
            .read(DbFile::Workspace, |db| {
                let mut q = db.prepare(
                    "SELECT term_id, scope_id, source_lang, target_lang, source_text,
                        target_text, status FROM tr_terms",
                )?;
                let rows = q.query_map([], |r| {
                    Ok((
                        r.get::<_, [u8; 16]>(0)?,
                        r.get::<_, [u8; 16]>(1)?,
                        r.get::<_, String>(2)?,
                        r.get::<_, String>(3)?,
                        r.get::<_, String>(4)?,
                        r.get::<_, String>(5)?,
                        r.get::<_, String>(6)?,
                    ))
                })?;
                Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
            })
            .unwrap()
    };
    insert(&f.vault, "Heart Sword");
    let out = TempDir::new();
    let path = capture_with_m10(
        &f.vault,
        &out.0,
        PackageScope::Story(scope),
        HistoryPolicy::Full,
    )
    .unwrap();
    let conflict = local == Some("Local");
    for keep in [true, false] {
        if keep && !conflict {
            continue;
        }
        let root = TempDir::new();
        let target = root.0.join("target");
        let v = Vault::open(&target).unwrap();
        let request = ImportRequest::default();
        let point = "import.after_batch_commit";
        let (result, hits) = with_breakpoints(&[(point, std::num::NonZeroUsize::MIN)], || {
            import_with_m10(&v, &path, &request)
        })
        .unwrap();
        assert!(is_breakpoint(&result.unwrap_err(), point));
        assert_eq!(hits[point], 1);
        assert!(terms(&v).is_empty());
        if let Some(word) = local {
            insert(&v, word);
        }
        if broken {
            v.write(DbFile::Workspace, |tx| {
                tx.execute_batch("ALTER TABLE tr_terms RENAME TO unavailable_terms")?;
                Ok(())
            })
            .unwrap();
        }
        let mut writers = CodecRegistry::default();
        writers.register(&TrPackageCodec).unwrap();
        let mut readers = RestoreCodecRegistry::default();
        readers.register(&TrPackageCodec).unwrap();
        let preview = vault_import_preview(&v, &path, &writers, &readers);
        let staged = stage_import_package(&v, &path, Uuid::new_v4(), &readers).unwrap();
        let mut request = request;
        if keep {
            request.decisions.insert(scope, ImportDecision::KeepLocal);
        }
        let result = vault_import(&v, staged, &readers, &request);
        if broken {
            let error = preview.unwrap_err();
            assert!(
                error
                    .detail
                    .as_deref()
                    .is_some_and(|s| s.contains("tr_terms")),
                "{error:?}"
            );
            assert_eq!(result.unwrap_err().code, error.code);
            return;
        }

        let preview = preview.unwrap_or_else(|e| panic!("preview {e:?}, import {result:?}"));
        assert_eq!(
            preview
                .matches
                .iter()
                .any(|m| m.id == scope && m.conflict.is_some()),
            conflict
        );
        if conflict {
            assert!(preview.items.iter().any(|i| i.id == scope));
        }
        if conflict && !keep {
            let error = result.unwrap_err();
            assert_eq!(error.code, "conflict.state");
            assert_eq!(
                error.detail,
                Some(format!("Child records differ for story {scope}"))
            );
        } else {
            assert_eq!(
                result.unwrap().status.receipt.unwrap()["unresolved_items"],
                json!([])
            );
        }
        drop(v);
        let rows = terms(&Vault::open(&target).unwrap());
        assert_eq!(rows.len(), 1);
        if conflict {
            assert_eq!(rows[0].5, "Local");
        } else {
            let control = Vault::open(root.0.join("control")).unwrap();
            import_with_m10(&control, &path, &request).unwrap();
            assert_eq!(rows, terms(&control));
            assert_eq!(rows, terms(&f.vault));
        }
    }
}
#[test]
fn a71_missing_term() {
    interrupted_term(None, false)
}
#[test]
fn a71_changed_term() {
    interrupted_term(Some("Local"), false)
}
#[test]
fn a71_same_term() {
    interrupted_term(Some("Heart Sword"), false)
}
#[test]
fn a71_term_storage_error() {
    interrupted_term(None, true)
}

// P-A71, Chặn B. Mỗi lựa chọn khởi đầu ở một kho vừa ngắt sau lô lõi.
mod interrupted_source {
    use super::*;
    use crate::common::breakpoint::{is_breakpoint, with_breakpoints};

    struct Case {
        vault: Vault,
        path: PathBuf,
        request: SetSourceReq,
        incoming: Uuid,
        root: TempDir,
        _out: TempDir,
    }

    impl Case {
        fn new(two_versions: bool) -> Self {
            let f = Fixture::new();
            f.save(f.vi_doc, "Nguồn trong gói");
            let source = &f.versions(f.vi_doc)[0];
            let request = f.request(f.versions(f.en_doc)[0].version_id, source);
            let incoming = set_source(&f.vault, &request, 10).unwrap();
            if two_versions {
                let other = f.add_version(f.en_doc);
                set_source(&f.vault, &f.request(other, source), 11).unwrap();
            }
            let out = TempDir::new();
            let path = capture_with_m10(
                &f.vault,
                &out.0,
                PackageScope::Story(f.story_id.0),
                HistoryPolicy::Full,
            )
            .unwrap();
            let root = TempDir::new();
            let vault = Vault::open(root.0.join("target")).unwrap();
            let point = "import.after_batch_commit";
            let (result, hits) = with_breakpoints(&[(point, std::num::NonZeroUsize::MIN)], || {
                import_with_m10(&vault, &path, &ImportRequest::default())
            })
            .unwrap();
            assert!(is_breakpoint(&result.unwrap_err(), point));
            assert_eq!(hits[point], 1);
            assert!(stored_rows(&vault).is_empty());
            Self {
                vault,
                path,
                request,
                incoming,
                root,
                _out: out,
            }
        }

        fn attach(&self) -> Uuid {
            let local = set_source(
                &self.vault,
                &SetSourceReq {
                    op_id: OpId::new(),
                    context_id: self.request.context_id,
                    translated_doc_id: self.request.translated_doc_id,
                    translated_version_id: self.request.translated_version_id,
                    source: SourceReference::External(ExternalSource {
                        label: "Nguồn máy".into(),
                        url: None,
                    }),
                    confirmed: false,
                },
                20,
            )
            .unwrap();
            assert_ne!(local, self.incoming);
            local
        }

        fn retry(&self, decision: Option<ImportDecision>) -> Result<(), AppError> {
            let mut readers = RestoreCodecRegistry::default();
            readers.register(&TrPackageCodec)?;
            let staged = stage_import_package(&self.vault, &self.path, Uuid::new_v4(), &readers)?;
            let request = ImportRequest {
                decisions: decision
                    .map(|d| (self.request.translated_doc_id.0, d))
                    .into_iter()
                    .collect(),
                ..Default::default()
            };
            let result = vault_import(&self.vault, staged, &readers, &request)?;
            assert_eq!(
                result.status.receipt.unwrap()["unresolved_items"],
                json!([])
            );
            Ok(())
        }
    }

    fn bindings(v: &Vault) -> Vec<(Uuid, i64)> {
        stored_rows(v)
            .into_iter()
            .map(|r| (r.id, r.active))
            .collect()
    }

    // Ca 10. Dù khác ID, nguồn đang hiệu lực phải báo khác trên Doc dịch.
    #[test]
    fn a71_source_preview() {
        let c = Case::new(false);
        let local = c.attach();
        let mut writers = CodecRegistry::default();
        writers.register(&TrPackageCodec).unwrap();
        let mut readers = RestoreCodecRegistry::default();
        readers.register(&TrPackageCodec).unwrap();
        let preview = vault_import_preview(&c.vault, &c.path, &writers, &readers).unwrap();
        assert!(preview.matches.iter().any(|m| {
            m.id == c.request.translated_doc_id.0
                && m.conflict
                    .as_ref()
                    .is_some_and(|e| e.code == "conflict.state")
        }));
        assert_eq!(bindings(&c.vault), [(local, 1)]);
    }

    // Ca 6. Không chọn thì không ghi đè.
    #[test]
    fn a71_source_undecided() {
        let c = Case::new(false);
        let local = c.attach();
        let error = c.retry(None).unwrap_err();
        assert_eq!(error.code, "conflict.state");
        assert_eq!(
            error.detail,
            Some(format!(
                "Child records differ for doc {}",
                c.request.translated_doc_id.0
            ))
        );
        assert_eq!(bindings(&c.vault), [(local, 1)]);
    }

    #[test]
    fn a71_source_keep() {
        for two_versions in [false, true] {
            let c = Case::new(two_versions);
            let local = c.attach();
            c.retry(Some(ImportDecision::KeepLocal)).unwrap();
            assert_eq!(bindings(&c.vault), [(local, 1)]);
        }
    }

    #[test]
    fn a71_source_take() {
        let c = Case::new(false);
        let local = c.attach();
        c.retry(Some(ImportDecision::TakeIncoming)).unwrap();
        assert_eq!(bindings(&c.vault), [(c.incoming, 1), (local, 0)]);
    }

    // Hồi quy: không có nguồn hoặc chỉ còn lịch sử thì nạp thẳng.
    #[test]
    fn a71_source_empty() {
        let c = Case::new(false);
        c.retry(None).unwrap();
        let control = Vault::open(c.root.0.join("control")).unwrap();
        import_with_m10(&control, &c.path, &ImportRequest::default()).unwrap();
        assert_eq!(bindings(&c.vault), [(c.incoming, 1)]);
        assert_eq!(bindings(&c.vault), bindings(&control));
    }

    #[test]
    fn a71_source_history() {
        let c = Case::new(false);
        let old = Uuid::new_v4();
        c.vault
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "INSERT INTO tr_sources(source_binding_id, context_id, translated_doc_id,
                translated_version_id, external_source_ref, active, confirmed_utc_ms)
                VALUES(?1,?2,?3,?4,?5,0,20)",
                    params![
                        old.as_bytes(),
                        c.request.context_id.to_bytes(),
                        c.request.translated_doc_id.to_bytes(),
                        c.request.translated_version_id.as_bytes(),
                        json!({"label":"Nguồn cũ","url":null}).to_string()
                    ],
                )?;
                Ok(())
            })
            .unwrap();
        c.retry(None).unwrap();
        assert_eq!(bindings(&c.vault), [(c.incoming, 1), (old, 0)]);
    }
}
