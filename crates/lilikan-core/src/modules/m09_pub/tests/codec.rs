use super::*;
use crate::foundation::n1_vault::package::RestoreCodec;
use crate::foundation::n1_vault::{
    import::{
        ImportDecision, ImportRequest, stage_import_package, vault_import, vault_import_preview,
    },
    package::{
        CaptureRequest, CodecRegistry, HistoryPolicy, PackageScope, RestoreCodecRegistry,
        capture_package,
    },
    rebuild::{
        RestoreIdentity, RestoreRegistration, RestoreRegistry, RestoreVaultRequest,
        VerifiedWorkspace, vault_backup_restore,
    },
    storage::{DbFile, Vault},
};
use serde_json::Value;
use std::{
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
};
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

fn capture_with_pub(
    vault: &Vault,
    destination: &Path,
    scope: PackageScope,
    history: HistoryPolicy,
) -> Result<PathBuf, AppError> {
    init_vault_info(vault);
    let codec = PubPackageCodec;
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

fn restore_with_pub(package_dir: &Path, root: &Path) -> Vault {
    let codec = PubPackageCodec;
    let mut restore_codecs = RestoreCodecRegistry::default();
    restore_codecs.register(&codec).unwrap();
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
        &restore_codecs,
        &registry,
    )
    .unwrap();
    Vault::open(root.join("workspaces").join(restored.vault_id.to_string())).unwrap()
}

fn import_with_pub(
    target: &Vault,
    package_dir: &Path,
    request: &ImportRequest,
) -> Result<Vec<(Uuid, bool)>, AppError> {
    init_vault_info(target);
    let codec = PubPackageCodec;
    let mut capture_codecs = CodecRegistry::default();
    capture_codecs.register(&codec).unwrap();
    let mut restore_codecs = RestoreCodecRegistry::default();
    let probe = Probe::default();
    restore_codecs.register(&probe).unwrap();
    let job_id = Uuid::new_v4();
    let _preview = vault_import_preview(target, package_dir, &capture_codecs, &restore_codecs)?;
    let staged = stage_import_package(target, package_dir, job_id, &restore_codecs)?;
    vault_import(target, staged, &restore_codecs, request)?;
    Ok(probe.0.into_inner().unwrap())
}

fn sample() -> (Fixture, Uuid, ChapterId, PublishedRevision) {
    let f = Fixture::new();
    let t = create_target(&f.vault, f.story_id, "T1", 3).unwrap();
    let (ch, r) = f.chapter();
    (f, t, ch, r)
}
fn export(f: &Fixture, out: &TempDir) -> PathBuf {
    capture_with_pub(
        &f.vault,
        &out.0,
        PackageScope::Story(f.story_id.0),
        HistoryPolicy::Full,
    )
    .unwrap()
}
fn count(v: &Vault, sql: &str) -> i64 {
    v.read(DbFile::Workspace, |c| {
        Ok(c.query_row(sql, [], |r| r.get(0))?)
    })
    .unwrap()
}
fn roundtrip(library: bool, off: bool) {
    let (f, t, ch, r) = sample();
    let s = f.scope(ch, t, "vi");
    let mut published = r;
    for i in 3..=5 {
        published = f.save(r.doc_id, &format!("Bản {i}"));
    }
    f.append_publication(s, 1, None, "publish", 8, Some(published));
    f.append_publication(s, 2, None, "publish", 9, None);
    if off {
        f.set_enabled(ScopeTarget::Story(f.story_id), false);
    }
    let out = TempDir::new();
    let p = capture_with_pub(
        &f.vault,
        &out.0,
        if library {
            PackageScope::Library
        } else {
            PackageScope::Story(f.story_id.0)
        },
        HistoryPolicy::Full,
    )
    .unwrap();
    let v = restore_with_pub(&p, &out.0);
    assert_eq!(
        default_target(&v, f.story_id).unwrap().unwrap().target_id,
        t
    );
    assert_eq!(count(&v, "SELECT count(*) FROM pub_records"), 2);
    assert_eq!(
        count(
            &v,
            "SELECT count(*) FROM pub_records WHERE unbound=1 AND published_utc_ms=9"
        ),
        1
    );
    v.read(DbFile::Workspace, |c| {
        let id: [u8; 16] =
            c.query_row("SELECT revision_id FROM pub_record_revisions", [], |r| {
                r.get(0)
            })?;
        assert_eq!(id, *published.revision_id.as_bytes());
        Ok(())
    })
    .unwrap();
}
// Nghiệm thu P-M36: 1, 2, 3.
#[test]
fn story() {
    roundtrip(false, false)
}
#[test]
fn library() {
    roundtrip(true, false)
}
#[test]
fn disabled() {
    roundtrip(false, true)
}

fn publication(f: &Fixture, t: Uuid, ch: ChapterId, r: PublishedRevision) -> Value {
    json!({
        "kind":"pub_record", "codec_version":1, "id":Uuid::new_v4(),
        "target_id":t, "chapter_id":ch.0, "context_id":f.context_id.0,
        "edition_id":null, "language_tag":"vi", "record_kind":"publish",
        "replaces_publication_id":null, "published_utc_ms":7,
        "published_link":null, "unbound":0,
        "revisions":[{"position":0,"doc_id":r.doc_id.0,"revision_id":r.revision_id}]
    })
}
fn load(f: &Fixture, rows: &[Value]) -> Result<(), AppError> {
    f.vault
        .write(DbFile::Workspace, |tx| PubPackageCodec.load(tx, rows))
}
// Nghiệm thu P-M36: 4.
#[test]
fn positions() {
    let (f, t, ch, r) = sample();
    let mut row = publication(&f, t, ch, r);
    let b = f.save(r.doc_id, "b");
    let c = f.save(r.doc_id, "c");
    row["revisions"] = json!([
        {"position":2,"doc_id":r.doc_id.0,"revision_id":c.revision_id},
        {"position":0,"doc_id":r.doc_id.0,"revision_id":r.revision_id},
        {"position":1,"doc_id":r.doc_id.0,"revision_id":b.revision_id}
    ]);
    load(&f, &[row]).unwrap();
    let out = TempDir::new();
    let v = restore_with_pub(&export(&f, &out), &out.0);
    v.read(DbFile::Workspace, |db| {
        let ids = db
            .prepare("SELECT revision_id FROM pub_record_revisions ORDER BY position")?
            .query_map([], |r| r.get::<_, [u8; 16]>(0))?
            .collect::<Result<Vec<_>, _>>()?;
        assert_eq!(ids, [r, b, c].map(|x| *x.revision_id.as_bytes()));
        Ok(())
    })
    .unwrap();
}
fn invalid_row(key: &str, value: Value) {
    let (f, t, ch, r) = sample();
    let mut row = publication(&f, t, ch, r);
    row[key] = value;
    assert_eq!(
        RestoreCodec::validate(&PubPackageCodec, &row)
            .unwrap_err()
            .code,
        "io.unreadable"
    );
    assert_eq!(load(&f, &[row]).unwrap_err().code, "io.unreadable");
    assert_eq!(count(&f.vault, "SELECT count(*) FROM pub_records"), 0);
}
// Nghiệm thu P-M36: 5, 10.
#[test]
fn bad_time() {
    invalid_row("published_utc_ms", json!("7"))
}
#[test]
fn unbound_revision() {
    invalid_row("unbound", json!(1))
}
#[test]
fn unpublish_revision() {
    invalid_row("record_kind", json!("unpublish"))
}
// Nghiệm thu P-M36: 6.
#[test]
fn edition_schedule() {
    let (f, t, ch, r) = sample();
    let mut row = publication(&f, t, ch, r);
    let e = Uuid::new_v4();
    row["edition_id"] = json!(e);
    f.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO pub_editions VALUES(?1,?2,'a','vi')",
                params![e.as_bytes(), t.as_bytes()],
            )?;
            tx.execute(
                "INSERT INTO pub_schedule VALUES(?1,?2,?3,'2026-12-21',NULL,'planned')",
                params![Uuid::new_v4().as_bytes(), t.as_bytes(), ch.to_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    load(&f, &[row]).unwrap();
    let out = TempDir::new();
    let v = restore_with_pub(&export(&f, &out), &out.0);
    assert_eq!(
        count(
            &v,
            "SELECT count(*) FROM pub_records JOIN pub_editions USING(edition_id) JOIN pub_schedule USING(target_id)"
        ),
        1
    );
}
// Nghiệm thu P-M36: 7.
#[test]
fn reversed_chain() {
    let (f, t, ch, r) = sample();
    let a = publication(&f, t, ch, r);
    let mut b = publication(&f, t, ch, r);
    let mut c = publication(&f, t, ch, r);
    b["record_kind"] = json!("unpublish");
    b["revisions"] = json!([]);
    b["replaces_publication_id"] = a["id"].clone();
    c["record_kind"] = json!("republish");
    c["replaces_publication_id"] = b["id"].clone();
    load(&f, &[c, b, a]).unwrap();
    let out = TempDir::new();
    let v = restore_with_pub(&export(&f, &out), &out.0);
    assert_eq!(
        count(
            &v,
            "SELECT count(*) FROM pub_records a JOIN pub_records b ON b.replaces_publication_id=a.publication_id JOIN pub_records c ON c.replaces_publication_id=b.publication_id WHERE a.record_kind='publish' AND b.record_kind='unpublish' AND c.record_kind='republish'"
        ),
        1
    );
}
#[test]
fn predecessor() {
    let (f, t, ch, r) = sample();
    let mut a = publication(&f, t, ch, r);
    a["replaces_publication_id"] = json!(Uuid::from_u128(1));
    assert_eq!(load(&f, &[a.clone()]).unwrap_err().code, "io.unreadable");
    f.append_publication(f.scope(ch, t, "vi"), 1, None, "publish", 7, Some(r));
    load(&f, &[a]).unwrap();
    assert_eq!(count(&f.vault, "SELECT count(*) FROM pub_records"), 2);
}
use crate::foundation::n1_vault::import::ImportLoadContext;
use rusqlite::Transaction;
use std::collections::BTreeSet;
#[derive(Default)]
struct Probe(Mutex<Vec<(Uuid, bool)>>);
impl RestoreCodec for Probe {
    fn supports_incoming(
        &self,
        db: &Connection,
        row: &Value,
        group: &[Value],
    ) -> Result<crate::foundation::n1_vault::package::IncomingSupport, AppError> {
        PubPackageCodec.supports_incoming(db, row, group)
    }
    fn parent_copy_block_reason(&self, row: &Value) -> Option<&'static str> {
        PubPackageCodec.parent_copy_block_reason(row)
    }
    fn optional_reference_targets(&self, row: &Value) -> &'static [(&'static str, &'static str)] {
        PubPackageCodec.optional_reference_targets(row)
    }
    fn matches_existing(
        &self,
        db: &Connection,
        row: &Value,
    ) -> Result<crate::foundation::n1_vault::import::ImportComparison, AppError> {
        PubPackageCodec.matches_existing(db, row)
    }
    fn name(&self) -> &str {
        "m09_pub"
    }
    fn validate(&self, r: &Value) -> Result<(), AppError> {
        RestoreCodec::validate(&PubPackageCodec, r)
    }
    fn reference_targets(&self, r: &Value) -> &'static [(&'static str, &'static str)] {
        RestoreCodec::reference_targets(&PubPackageCodec, r)
    }
    fn import_parent(&self, r: &Value) -> Option<(&'static str, &'static str)> {
        PubPackageCodec.import_parent(r)
    }
    fn verify(&self, c: &Connection, r: &[Value]) -> Result<(), AppError> {
        PubPackageCodec.verify(c, r)
    }
    fn load(&self, c: &Transaction<'_>, r: &[Value]) -> Result<(), AppError> {
        PubPackageCodec.load(c, r)
    }
    fn load_import(
        &self,
        c: &Transaction<'_>,
        r: &[Value],
        ctx: &ImportLoadContext,
    ) -> Result<(), AppError> {
        // N1 có thể hoãn kiểm khóa ngoại tới commit. Đo thứ tự ngay khi chèn.
        c.execute_batch(
            "CREATE TEMP TRIGGER require_target_before_publication
          BEFORE INSERT ON pub_records
          WHEN NOT EXISTS(SELECT 1 FROM pub_targets WHERE target_id=NEW.target_id)
          BEGIN SELECT RAISE(ABORT,'Publication before target'); END;",
        )?;
        PubPackageCodec.load_import(c, r, ctx)
    }
    fn load_import_with_replacements(
        &self,
        c: &Transaction<'_>,
        r: &[Value],
        ids: &BTreeSet<Uuid>,
        ctx: &ImportLoadContext,
    ) -> Result<(), AppError> {
        for &id in ids {
            self.0.lock().unwrap().push((id, ctx.takes_incoming(id)));
        }
        PubPackageCodec.load_import_with_replacements(c, r, ids, ctx)
    }
}
fn reimport(take_first: bool, take_second: bool) {
    use ImportDecision::*;
    let (f, t, ch, r) = sample();
    let u = create_target(&f.vault, f.story_id, "T2", 4).unwrap();
    for (i, id) in [(1, t), (2, u)] {
        f.append_publication(f.scope(ch, id, "vi"), i, None, "publish", 7, Some(r));
    }
    let out = TempDir::new();
    let p = export(&f, &out);
    set_default_target(&f.vault, u).unwrap();
    rename_target(&f.vault, u, "local").unwrap();
    f.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute("UPDATE pub_records SET published_link='local'", [])?;
            Ok(())
        })
        .unwrap();
    let request = ImportRequest {
        decisions: [
            (t, if take_first { TakeIncoming } else { KeepLocal }),
            (u, if take_second { TakeIncoming } else { KeepLocal }),
        ]
        .into(),
        ..Default::default()
    };
    let seen = import_with_pub(&f.vault, &p, &request).unwrap();
    assert_eq!(seen.contains(&(t, true)), take_first);
    assert_eq!(seen.contains(&(u, true)), take_second);
    assert_eq!(f.default_target(), Some(if take_first { t } else { u }));
    assert_eq!(
        count(
            &f.vault,
            "SELECT count(*) FROM pub_targets WHERE is_default=1"
        ),
        1
    );
    assert_eq!(
        count(
            &f.vault,
            "SELECT count(*) FROM pub_records WHERE published_link='local'"
        ),
        i64::from(!take_second) + i64::from(!take_first)
    );
    assert_eq!(
        count(
            &f.vault,
            "SELECT count(*) FROM pub_records JOIN pub_targets USING(target_id) WHERE name='local' AND published_link='local'"
        ),
        i64::from(!take_second)
    );
}
// Nghiệm thu P-M36: 8, 13 và đối chứng.
#[test]
fn both_incoming() {
    reimport(true, true)
}
#[test]
fn mixed() {
    reimport(true, false)
}
#[test]
fn local_survives() {
    reimport(false, true)
}
// Nghiệm thu P-M36: 9.
#[test]
fn readiness() {
    let (f, t, ch, r) = sample();
    let s = f.scope(ch, t, "vi");
    f.confirm(s, "draft_done", r);
    f.confirm(s, "edited", r);
    confirm_readiness(&f.vault, s, r, 15).unwrap();
    let out = TempDir::new();
    let v = restore_with_pub(&export(&f, &out), &out.0);
    assert_eq!(
        count(
            &v,
            "SELECT count(*) FROM pub_readiness JOIN work_progress USING(progress_id) WHERE stage_code='ready'"
        ),
        1
    );
}
// Nghiệm thu P-M36: 11 và 15.
fn outside(probe: bool) {
    let (mut f, t, ch, r) = sample();
    let rev = f.save_as(r.doc_id, "auto", SaveKind::Auto);
    f.save(r.doc_id, "head");
    f.append_publication(f.scope(ch, t, "vi"), 1, None, "publish", 8, Some(rev));
    let story = f.story_id;
    let other = lib_story_create(&f.vault, LibStoryCreateReq { op_id: OpId::new() }, 10)
        .unwrap()
        .story_id;
    f.story_id = other;
    f.context_id = lib_story_get(&f.vault, LibStoryGetReq { story_id: other })
        .unwrap()
        .context_id;
    let (_, other_rev) = f.chapter();
    let capture = |d: &TempDir| {
        capture_with_pub(
            &f.vault,
            &d.0,
            PackageScope::Story(story.0),
            HistoryPolicy::Automatic,
        )
    };
    let ok = TempDir::new();
    let restored = restore_with_pub(&capture(&ok).unwrap(), &ok.0);
    assert_eq!(
        count(&restored, "SELECT count(*) FROM pub_record_revisions"),
        1
    );
    f.vault
        .write(DbFile::Workspace, |tx| {
            if probe {
                tx.execute_batch("CREATE TABLE pub_probe(story_id BLOB)")?;
                tx.execute("INSERT INTO pub_probe VALUES(?1)", [other.to_bytes()])?;
            } else {
                tx.execute(
                    "UPDATE pub_record_revisions SET doc_id=?1,revision_id=?2",
                    params![
                        other_rev.doc_id.to_bytes(),
                        other_rev.revision_id.as_bytes()
                    ],
                )?;
            }
            Ok(())
        })
        .unwrap();
    let out = TempDir::new();
    let err = capture(&out).unwrap_err();
    assert_eq!(err.code, "io.unreadable");
    assert!(
        !out.0
            .read_dir()
            .unwrap()
            .any(|p| p.unwrap().path().join("manifest.json").exists())
    );
    if probe {
        let fields = err.fields.unwrap();
        assert_eq!(fields[0].field, "pub_probe");
        assert_eq!(fields[0].reason_key, "unsupported_table");
    } else {
        assert!(err.detail.is_some());
    }
}
#[test]
fn outside_revision() {
    outside(false)
}
#[test]
fn unknown_table() {
    outside(true)
}
// Nghiệm thu P-M36: 12, 14.
fn import_story(copy: bool) {
    let (f, t, ch, r) = sample();
    f.save(r.doc_id, "later");
    f.append_publication(f.scope(ch, t, "vi"), 1, None, "publish", 7, Some(r));
    let out = TempDir::new();
    let p = export(&f, &out);
    let rows = read_batch(&p, &manifest_batch_path(&p, "records/modules/m09_pub/"));
    assert_eq!(rows[0]["kind"], "pub_record");
    assert_eq!(rows[1]["kind"], "pub_target");
    let dest = TempDir::new();
    let v = if copy {
        f.vault.clone()
    } else {
        Vault::open(&dest.0).unwrap()
    };
    let mut req = ImportRequest::default();
    if copy {
        f.save(r.doc_id, "local");
        rename_target(&v, t, "local").unwrap();
        req.decisions.insert(r.doc_id.0, ImportDecision::Copy);
        req.decisions.insert(t, ImportDecision::TakeIncoming);
    }
    import_with_pub(&v, &p, &req).unwrap();
    assert_eq!(
        count(
            &v,
            "SELECT count(*) FROM pub_records JOIN pub_targets USING(target_id)"
        ),
        1
    );
    if copy {
        v.read(DbFile::Workspace, |db| {
            let n: i64 = db.query_row(
                "SELECT count(*) FROM pub_record_revisions p
 JOIN doc_revisions d USING(doc_id,revision_id) JOIN doc_heads h USING(doc_id)
 WHERE p.doc_id<>?1 AND p.revision_id<>?2 AND p.revision_id<>h.working_revision_id
 AND d.content_key=(SELECT content_key FROM doc_revisions WHERE revision_id=?2)",
                params![r.doc_id.to_bytes(), r.revision_id.as_bytes()],
                |x| x.get(0),
            )?;
            assert_eq!(n, 1);
            Ok(())
        })
        .unwrap();
    }
}
#[test]
fn first_import() {
    import_story(false)
}
#[test]
fn copied_history() {
    import_story(true)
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

// Nghiệm thu P-M36: 7, vòng lặp không có gốc và không ghi dở nhóm.
#[test]
fn cyclic_chain_is_rejected_before_writes() {
    let (f, t, ch, r) = sample();
    let mut a = publication(&f, t, ch, r);
    let mut b = publication(&f, t, ch, r);
    a["replaces_publication_id"] = b["id"].clone();
    b["replaces_publication_id"] = a["id"].clone();
    let edition = json!({"kind":"pub_edition","codec_version":1,"id":Uuid::new_v4(),"target_id":t,"name":"A","language_tag":"vi"});
    f.vault
        .write(DbFile::Workspace, |tx| {
            assert_eq!(
                PubPackageCodec.load(tx, &[edition, a, b]).unwrap_err().code,
                "io.unreadable"
            );
            assert_eq!(
                tx.query_row("SELECT count(*) FROM pub_editions", [], |row| row
                    .get::<_, i64>(0))?,
                0
            );
            Ok(())
        })
        .unwrap();
}
// Nghiệm thu P-M36: không sử dụng dòng sổ sai loại.
#[test]
fn mismatched_registry() {
    let (f, _, ch, _) = sample();
    let row = json!({"kind":"pub_target","codec_version":1,"id":ch.0,"story_id":f.story_id.0,"name":"T","platform_code":null,"is_default":1,"created_utc_ms":3});
    assert_eq!(load(&f, &[row]).unwrap_err().code, "db.integrity");
}

// Nghiệm thu P-M36: quyết định TL 22/12, một đích không con chỉ khác cờ.
#[test]
fn single_target_flag_requires_choice_and_keeps_local_default() {
    let f = Fixture::new();
    let id = create_target(&f.vault, f.story_id, "T1", 3).unwrap();
    f.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute("UPDATE pub_targets SET is_default=0", [])?;
            Ok(())
        })
        .unwrap();
    let out = TempDir::new();
    let p = export(&f, &out);
    let rebuilt = restore_with_pub(&p, &out.0);
    assert_eq!(
        count(
            &rebuilt,
            "SELECT count(*) FROM pub_targets WHERE is_default=0"
        ),
        1
    );
    set_default_target(&f.vault, id).unwrap();
    let mut capture = CodecRegistry::default();
    capture.register(&PubPackageCodec).unwrap();
    let mut restore = RestoreCodecRegistry::default();
    restore.register(&PubPackageCodec).unwrap();
    let preview = vault_import_preview(&f.vault, &p, &capture, &restore).unwrap();
    let item = preview.matches.iter().find(|m| m.id == id).unwrap();
    assert!(!item.can_reuse);
    assert_eq!(item.conflict.as_ref().unwrap().code, "conflict.state");
    let err = import_with_pub(&f.vault, &p, &ImportRequest::default()).unwrap_err();
    assert_eq!(err.code, "conflict.state");
    let request = ImportRequest {
        decisions: [(id, ImportDecision::TakeIncoming)].into(),
        ..Default::default()
    };
    let seen = import_with_pub(&f.vault, &p, &request).unwrap();
    assert_eq!(seen.iter().map(|x| x.0).collect::<Vec<_>>(), [id]);
    assert_eq!(f.default_target(), Some(id));
    assert_eq!(
        count(
            &f.vault,
            "SELECT count(*) FROM pub_targets WHERE is_default=1"
        ),
        1
    );
}

// Nghiệm thu P-M36: phát hiện ngay trong giao dịch khi ghi cờ không có hiệu lực.
#[test]
fn import_checks_selected_default_before_returning() {
    let f = Fixture::new();
    let id = create_target(&f.vault, f.story_id, "T1", 3).unwrap();
    let row = json!({"kind":"pub_target","codec_version":1,"id":id,"story_id":f.story_id.0,"name":"Incoming","platform_code":null,"is_default":0,"created_utc_ms":3});
    let result=f.vault.write(DbFile::Workspace,|tx|{
 tx.execute_batch("CREATE TEMP TRIGGER skip_default BEFORE UPDATE OF is_default ON pub_targets WHEN NEW.is_default=1 BEGIN SELECT RAISE(IGNORE); END;")?;
 PubPackageCodec.load_import_with_replacements(tx,&[row],&[id].into(),&ImportLoadContext::default())
 });
    assert!(result.is_err());
    assert_eq!(
        default_target(&f.vault, f.story_id).unwrap().unwrap().name,
        "T1"
    );
}

// Nghiệm thu P-M36: chụp sổ cha đúng một lần, không kéo theo đích Truyện khác.
#[test]
fn story_ledger_contains_only_selected_parent() {
    let (mut f, target, chapter, revision) = sample();
    let scope = f.scope(chapter, target, "vi");
    f.append_publication(scope, 1, None, "publish", 7, Some(revision));
    f.append_publication(scope, 2, None, "publish", 8, None);
    let selected = f.story_id;
    let other = lib_story_create(&f.vault, LibStoryCreateReq { op_id: OpId::new() }, 10)
        .unwrap()
        .story_id;
    f.set_enabled(ScopeTarget::Story(other), true);
    let outside = create_target(&f.vault, other, "Other", 11).unwrap();
    f.story_id = other;
    f.context_id = lib_story_get(&f.vault, LibStoryGetReq { story_id: other })
        .unwrap()
        .context_id;
    let (ch, r) = f.chapter();
    f.append_publication(f.scope(ch, outside, "vi"), 3, None, "publish", 12, Some(r));
    let out = TempDir::new();
    let p = capture_with_pub(
        &f.vault,
        &out.0,
        PackageScope::Story(selected.0),
        HistoryPolicy::Full,
    )
    .unwrap();
    let core = read_batch(&p, &manifest_batch_path(&p, "records/core/"));
    let parents: Vec<_> = core
        .iter()
        .filter(|v| v["object_kind"] == "pub_target")
        .collect();
    assert_eq!(parents.len(), 1);
    assert_eq!(parents[0]["object_id"], json!(target));
    assert_eq!(parents[0]["owner_scope_id"], json!(selected.0));
    assert_eq!(parents[0]["lifecycle"], "active");
    let restored = restore_with_pub(&p, &out.0);
    assert_eq!(count(&restored, "SELECT count(*) FROM pub_targets"), 1);
    assert_eq!(count(&restored, "SELECT count(*) FROM pub_records"), 2);
}
mod decisions;
mod g22_package;
mod g24_package;
mod g61_package;
mod g88_package;
mod m80_package;
