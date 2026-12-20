use std::{
    num::NonZeroUsize,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
};

use rusqlite::{Connection, Transaction, params};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::*;
use crate::{
    common::{
        breakpoint::{is_breakpoint, with_breakpoints},
        id::{ContextId, DocId, OpId},
    },
    foundation::{
        n1_vault::{
            import::{
                ImportDecision, ImportRequest, stage_import_package, vault_import,
                vault_import_with_cancel,
            },
            jobs::JobPhase,
            package::{
                CaptureRequest, CodecRegistry, HistoryPolicy, ModuleRecords, PackageCodec,
                PackageScope, PackageSelection, capture_package, open_package,
            },
        },
        n2_library::{
            LibChapterCreateReq, LibStoryCreateReq, lib_chapter_create, lib_story_create,
        },
        n3_editor::Editor,
        n4_versions::{VerCreateReq, VerRestoreReq, prune_history, ver_create, ver_restore},
    },
};

const IDEA_REFERENCES: &[(&str, &str)] = &[
    ("owner_scope_id", "story"),
    ("doc_id", "doc"),
    ("body_revision_id", "doc_revision"),
];

struct Idea {
    id: Uuid,
    story: Uuid,
    doc: Uuid,
    revision: Uuid,
}

impl PackageCodec for Idea {
    fn name(&self) -> &str {
        "test_idea"
    }

    fn reference_targets(&self, _: &Value) -> &'static [(&'static str, &'static str)] {
        IDEA_REFERENCES
    }

    fn capture(&self, _: &Connection, _: &PackageSelection) -> Result<ModuleRecords, AppError> {
        Ok(ModuleRecords {
            records: vec![json!({
                "codec_version": 1, "kind": "idea", "id": self.id,
                "owner_scope_id": self.story, "doc_id": self.doc, "body_revision_id": self.revision,
            })],
            document_ids: [self.doc].into(),
            ..Default::default()
        })
    }
}

impl RestoreCodec for Idea {
    fn name(&self) -> &str {
        PackageCodec::name(self)
    }

    fn reference_targets(&self, _: &Value) -> &'static [(&'static str, &'static str)] {
        IDEA_REFERENCES
    }

    fn validate(&self, _: &Value) -> Result<(), AppError> {
        Ok(())
    }

    fn load(&self, tx: &Transaction<'_>, records: &[Value]) -> Result<(), AppError> {
        tx.execute_batch(
            "CREATE TABLE IF NOT EXISTS test_ideas (
                id BLOB PRIMARY KEY REFERENCES objects(object_id),
                doc_id BLOB NOT NULL REFERENCES docs(doc_id),
                revision_id BLOB NOT NULL REFERENCES doc_revisions(revision_id)
            )",
        )?;
        for row in records {
            let id = uuid(row, "id");
            let exists: bool = tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM objects WHERE object_id = ?1)",
                [id.as_bytes()],
                |row| row.get(0),
            )?;
            if !exists {
                create_object(tx, id, "idea", Some(uuid(row, "owner_scope_id")), 3)?;
            }
            tx.execute(
                "INSERT INTO test_ideas VALUES (?1, ?2, ?3)",
                params![
                    uuid(row, "id").as_bytes(),
                    uuid(row, "doc_id").as_bytes(),
                    uuid(row, "body_revision_id").as_bytes(),
                ],
            )?;
        }
        Ok(())
    }

    fn verify(&self, _: &Connection, _: &[Value]) -> Result<(), AppError> {
        Ok(())
    }
}

struct Source {
    vault: Vault,
    story: Uuid,
    doc: Uuid,
    revision: Uuid,
}

impl Source {
    fn new(root: &Fixture) -> Self {
        let vault = Vault::open(root.0.join("source")).unwrap();
        let story = lib_story_create(&vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
            .unwrap()
            .story_id;
        lib_chapter_create(
            &vault,
            LibChapterCreateReq {
                op_id: OpId::new(),
                story_id: story,
                context_id: None,
                volume_id: None,
            },
            2,
        )
        .unwrap();
        let (doc, revision) = vault
            .read(DbFile::Workspace, |db| {
                Ok(db.query_row(
                    "SELECT doc_id, working_revision_id FROM doc_heads",
                    [],
                    |row| Ok((Uuid::from_bytes(row.get(0)?), Uuid::from_bytes(row.get(1)?))),
                )?)
            })
            .unwrap();
        Self {
            vault,
            story: story.0,
            doc,
            revision,
        }
    }

    fn idea(&self, id: Uuid, revision: Uuid) -> Idea {
        self.vault
            .write(DbFile::Workspace, |tx| {
                create_object(tx, id, "idea", Some(self.story), 3)
            })
            .unwrap();
        Idea {
            id,
            story: self.story,
            doc: self.doc,
            revision,
        }
    }

    fn capture(&self, root: &Fixture, codecs: &CodecRegistry<'_>) -> Result<PathBuf, AppError> {
        Ok(capture_package(
            &self.vault,
            &CaptureRequest {
                destination: &root.0,
                job_id: Uuid::new_v4(),
                scope: PackageScope::Story(self.story),
                history: HistoryPolicy::Full,
                policy_version: 1,
                config_version: 1,
            },
            codecs,
            || false,
        )?
        .directory)
    }
}

fn writers(idea: &Idea) -> CodecRegistry<'_> {
    let mut codecs = CodecRegistry::default();
    codecs.register(idea).unwrap();
    codecs
}

fn readers(idea: &Idea) -> RestoreCodecRegistry<'_> {
    let mut codecs = RestoreCodecRegistry::default();
    codecs.register(idea).unwrap();
    codecs
}

fn stored_idea(vault: &Vault) -> (Uuid, Uuid, Uuid, String) {
    vault
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT i.id, i.doc_id, i.revision_id, r.content_key
             FROM test_ideas i JOIN doc_revisions r
               ON r.doc_id = i.doc_id AND r.revision_id = i.revision_id
             JOIN doc_heads h ON h.doc_id = i.doc_id AND h.working_revision_id = i.revision_id
             JOIN objects o ON o.object_id = i.id AND o.kind = 'idea'",
                [],
                |row| {
                    Ok((
                        Uuid::from_bytes(row.get(0)?),
                        Uuid::from_bytes(row.get(1)?),
                        Uuid::from_bytes(row.get(2)?),
                        row.get(3)?,
                    ))
                },
            )?)
        })
        .unwrap()
}

fn content_key(source: &Source) -> String {
    source
        .vault
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT content_key FROM doc_revisions WHERE revision_id = ?1",
                [source.revision.as_bytes()],
                |row| row.get(0),
            )?)
        })
        .unwrap()
}

// Nghiệm thu P-A43 ca 1: sao lưu và phục hồi cùng UUID ở hai bảng đích.
#[test]
fn p_a43_restores_an_idea_and_body_revision_with_the_same_uuid() {
    let root = Fixture::new();
    let source = Source::new(&root);
    let idea = source.idea(source.revision, source.revision);
    let mut restore = RestoreFixture::new("goi-truyen");
    restore.source = source.capture(&root, &writers(&idea)).unwrap();
    let result =
        vault_backup_restore(&restore.request(), &readers(&idea), &restore.registry()).unwrap();
    assert_eq!(
        stored_idea(&restore.registry().opened(result.vault_id)),
        (idea.id, source.doc, source.revision, content_key(&source)),
    );
}

fn receiver(path: &Path) -> Vault {
    let target = Vault::open(path).unwrap();
    target.write(DbFile::Workspace, |tx| {
        let version: i64 = tx.pragma_query_value(None, "user_version", |row| row.get(0))?;
        tx.execute(
            "INSERT INTO vault_info (singleton, vault_id, format_version, created_utc_ms, created_app_version)
             VALUES (1, ?1, ?2, 1, ?3)",
            params![Uuid::new_v4().as_bytes(), version, env!("CARGO_PKG_VERSION")],
        )?;
        Ok(())
    }).unwrap();
    target
}

fn copy_request(idea: Uuid, doc: Uuid) -> ImportRequest {
    ImportRequest {
        decisions: [(idea, ImportDecision::Copy), (doc, ImportDecision::Copy)].into(),
        ..Default::default()
    }
}

// Nghiệm thu P-A43 ca 2: Copy qua vùng tạm và kiểm tham chiếu thân đã đổi.
#[test]
fn p_a43_copies_the_idea_and_body_revision_to_distinct_ids() {
    let root = Fixture::new();
    let source = Source::new(&root);
    let idea = source.idea(source.revision, source.revision);
    let path = source.capture(&root, &writers(&idea)).unwrap();
    let target_path = root.0.join("receiver");
    let target = receiver(&target_path);
    let codecs = readers(&idea);
    let job = Uuid::new_v4();
    let request = copy_request(idea.id, source.doc);
    let first_module_item = open_package(&path, &CodecRegistry::default())
        .unwrap()
        .records
        .len()
        + 1;
    let point = "import.after_item_result";
    let staged = stage_import_package(&target, &path, job, &codecs).unwrap();
    let (interrupted, visits) = with_breakpoints(
        &[(point, NonZeroUsize::new(first_module_item).unwrap())],
        || vault_import(&target, staged, &codecs, &request),
    )
    .unwrap();
    assert!(is_breakpoint(&interrupted.unwrap_err(), point));
    assert_eq!(visits[point], first_module_item);
    let committed = target
        .read(DbFile::Workspace, |db| {
            Ok(
                db.query_row("SELECT working_revision_id FROM doc_heads", [], |row| {
                    Ok(Uuid::from_bytes(row.get(0)?))
                })?,
            )
        })
        .unwrap();
    drop(target);
    let target = Vault::open(target_path).unwrap();
    let staged = stage_import_package(&target, &path, job, &codecs).unwrap();
    vault_import(&target, staged, &codecs, &request).unwrap();
    let (copy, doc, revision, key) = stored_idea(&target);
    assert_ne!(copy, idea.id);
    assert_ne!(doc, source.doc);
    assert_ne!(revision, source.revision);
    assert_ne!(copy, revision);
    assert_eq!(revision, committed);
    assert_eq!(key, content_key(&source));
}

fn assert_duplicate(path: &Path, codecs: &CodecRegistry<'_>) {
    let error = open_package(path, codecs).unwrap_err();
    assert_eq!(error.code, "io.unreadable");
    assert!(error.detail.unwrap().contains("Duplicate ID"));
}

// Nghiệm thu P-A43 ca 3: hồi quy, xanh trên mã cũ.
#[test]
fn p_a43_rejects_duplicate_revisions_of_the_same_kind() {
    let root = Fixture::new();
    let source = Source::new(&root);
    let codecs = CodecRegistry::default();
    let path = source.capture(&root, &codecs).unwrap();
    let manifest_path = path.join("manifest.json");
    let mut manifest: Value = serde_json::from_slice(&fs::read(&manifest_path).unwrap()).unwrap();
    for entry in manifest["files"].as_array_mut().unwrap() {
        if entry["kind"] != "records" {
            continue;
        }
        let batch_path = path.join(entry["path"].as_str().unwrap());
        let mut batch = fs::read_to_string(&batch_path).unwrap();
        let Some(revision) = batch
            .lines()
            .find(|line| serde_json::from_str::<Value>(line).unwrap()["kind"] == "doc_revision")
            .map(str::to_owned)
        else {
            continue;
        };
        batch.push_str(&revision);
        batch.push('\n');
        fs::write(batch_path, &batch).unwrap();
        entry["bytes"] = batch.len().into();
        entry["sha256"] = format!("{:x}", Sha256::digest(batch.as_bytes())).into();
        fs::write(manifest_path, serde_json::to_vec(&manifest).unwrap()).unwrap();
        assert_duplicate(&path, &codecs);
        return;
    }
    panic!("Missing revision batch");
}

// Nghiệm thu P-A43 ca 4: hồi quy, xanh trên mã cũ.
#[test]
fn p_a43_rejects_an_idea_using_a_documents_object_id() {
    let root = Fixture::new();
    let source = Source::new(&root);
    let idea = source.idea(Uuid::new_v4(), source.revision);
    let codecs = writers(&idea);
    let path = source.capture(&root, &codecs).unwrap();
    super::package_fixture::rewrite_records(&path, |row| {
        if row["kind"] == "idea" {
            row["id"] = json!(source.doc);
        }
    });
    assert_duplicate(&path, &codecs);
}

// Nghiệm thu P-A43 ca 5: Idea có UUID cần tra, nhưng bảng revision không có.
#[test]
fn p_a43_rejects_a_body_reference_to_an_idea_instead_of_a_revision() {
    let root = Fixture::new();
    let source = Source::new(&root);
    let id = Uuid::new_v4();
    let mut idea = source.idea(id, id);
    let error = source.capture(&root, &writers(&idea)).unwrap_err();
    assert_eq!(error.code, "io.unreadable");
    assert!(error.detail.unwrap().contains("doc_revision"));

    idea.revision = source.revision;
    let mut restore = RestoreFixture::new("goi-truyen");
    restore.source = source.capture(&root, &writers(&idea)).unwrap();
    super::package_fixture::rewrite_records(&restore.source, |record| {
        if record["kind"] == "idea" {
            record["body_revision_id"] = json!(id);
        }
    });
    let error = vault_backup_restore(&restore.request(), &readers(&idea), &restore.registry())
        .err()
        .unwrap();
    assert_eq!(error.code, "io.unreadable");
    assert!(error.detail.unwrap().contains("doc_revision"));
    assert_eq!(restore.registry().registered(), 0);
}

fn context_id(vault: &Vault, doc: Uuid) -> ContextId {
    vault
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT context_id FROM doc_heads WHERE doc_id = ?1",
                [doc.as_bytes()],
                |row| Ok(ContextId::from_bytes(row.get(0)?)),
            )?)
        })
        .unwrap()
}

fn restore_revision(
    vault: &Vault,
    doc: Uuid,
    expected: Uuid,
    source: Uuid,
    op_id: OpId,
    now: i64,
) -> Uuid {
    let editor = Editor::new(Vault::open(vault.directory()).unwrap());
    ver_restore(
        &editor,
        VerRestoreReq {
            op_id,
            context_id: context_id(vault, doc),
            doc_id: DocId(doc),
            expected_rev: expected,
            source_revision_id: source,
        },
        now,
    )
    .unwrap()
    .revision_id
}

fn version_source_pins(vault: &Vault) -> Vec<Uuid> {
    vault.read(DbFile::Workspace, |db| {
        let mut stmt = db.prepare(
            "SELECT reason_ref FROM doc_pins WHERE reason_part = 'n4' AND reason_code = 'version_source' ORDER BY reason_ref",
        )?;
        let pins = stmt.query_map([], |row| Ok(Uuid::from_bytes(row.get(0)?)))?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(pins)
    }).unwrap()
}

fn copy_with_committed_module_cancellation(
    target: Vault,
    path: &Path,
    job: Uuid,
    codecs: &RestoreCodecRegistry<'_>,
    request: &ImportRequest,
) -> Vault {
    let staged = stage_import_package(&target, path, job, codecs).unwrap();
    let cancel = Arc::new(AtomicBool::new(false));
    let cancel_at_commit = Arc::clone(&cancel);
    let commits = AtomicUsize::new(0);
    target
        .write(DbFile::Workspace, |tx| {
            tx.execute("CREATE TEMP TABLE cancel_pin_import (value INTEGER)", [])?;
            tx.commit_hook(Some(move || {
                // Cài hook, đưa job vào hàng, bắt đầu, lô lõi, rồi lô mô-đun.
                if commits.fetch_add(1, Ordering::SeqCst) == 4 {
                    cancel_at_commit.store(true, Ordering::SeqCst);
                }
                false
            }))?;
            Ok(())
        })
        .unwrap();
    let error = vault_import_with_cancel(&target, staged, codecs, request, &cancel).unwrap_err();
    assert_eq!(error.code, "op.cancelled");
    assert_eq!(target.job_status(job).unwrap().phase, JobPhase::Cancelled);
    let before = stored_idea(&target);
    let destination = target.directory().to_owned();
    drop(target);
    let target = Vault::open(destination).unwrap();
    let staged = stage_import_package(&target, path, job, codecs).unwrap();
    assert_eq!(
        vault_import(&target, staged, codecs, request)
            .unwrap()
            .status
            .phase,
        JobPhase::Done
    );
    assert_eq!(stored_idea(&target), before);
    target
}

fn assert_copied_restore_pin(shared: bool, cancel: bool) {
    let root = Fixture::new();
    let source = Source::new(&root);
    let revision = restore_revision(
        &source.vault,
        source.doc,
        source.revision,
        source.revision,
        OpId::new(),
        3,
    );
    let id = if shared { revision } else { Uuid::new_v4() };
    let idea = source.idea(id, revision);
    let path = source.capture(&root, &writers(&idea)).unwrap();
    let codecs = readers(&idea);
    let target = receiver(&root.0.join("receiver"));
    let request = copy_request(id, source.doc);
    let job = Uuid::new_v4();
    let target = if cancel {
        copy_with_committed_module_cancellation(target, &path, job, &codecs, &request)
    } else {
        let staged = stage_import_package(&target, &path, job, &codecs).unwrap();
        assert_eq!(
            vault_import(&target, staged, &codecs, &request)
                .unwrap()
                .status
                .phase,
            JobPhase::Done
        );
        target
    };
    let (_, doc, restored, _) = stored_idea(&target);
    assert_ne!(restored, revision);
    prune_history(&target, 4).unwrap();
    let active = version_source_pins(&target);
    let next = restore_revision(&target, doc, restored, restored, OpId::new(), 5);
    prune_history(&target, 6).unwrap();
    assert_eq!(
        (active, version_source_pins(&target)),
        (vec![restored], vec![next])
    );
}

// Nghiệm thu P-A43 vòng 1, B1: hủy sau lô mô-đun đã commit rồi nhập tiếp.
#[test]
fn p_a43_review_copies_and_releases_restore_pin_after_resume() {
    assert_copied_restore_pin(true, true);
}

// Nghiệm thu P-A43 vòng 1, B1: nhập liền mạch và đối chứng ID khác nhau.
#[test]
fn p_a43_review_copies_and_releases_restore_pin_without_interruption() {
    assert_copied_restore_pin(false, false);
    assert_copied_restore_pin(true, false);
}

// Nghiệm thu P-A43 vòng 1: phiên bản và revision khôi phục chia UUID nhưng ghim có nguồn khác nhau.
#[test]
fn p_a43_review_keeps_version_source_pin_when_restore_pin_is_released() {
    let root = Fixture::new();
    let source = Source::new(&root);
    let op_id = OpId::new();
    let version = ver_create(
        &source.vault,
        VerCreateReq {
            op_id,
            context_id: context_id(&source.vault, source.doc),
            doc_id: DocId(source.doc),
            expected_rev: source.revision,
            source_revision_id: None,
            label: None,
        },
        3,
    )
    .unwrap();
    let restore = restore_revision(
        &source.vault,
        source.doc,
        version.revision_id,
        version.revision_id,
        op_id,
        4,
    );
    assert_eq!(version.version_id, restore);
    let idea = source.idea(Uuid::new_v4(), restore);
    let path = source.capture(&root, &writers(&idea)).unwrap();
    let target = receiver(&root.0.join("receiver"));
    let codecs = readers(&idea);
    let staged = stage_import_package(&target, &path, Uuid::new_v4(), &codecs).unwrap();
    vault_import(&target, staged, &codecs, &copy_request(idea.id, source.doc)).unwrap();
    let (_, doc, restored, _) = stored_idea(&target);
    let copied_version = target
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT version_id FROM doc_revisions WHERE revision_id = ?1",
                [restored.as_bytes()],
                |row| Ok(Uuid::from_bytes(row.get(0)?)),
            )?)
        })
        .unwrap();
    assert_ne!(copied_version, restored);
    let before = version_source_pins(&target);
    let next = restore_revision(&target, doc, restored, restored, OpId::new(), 5);
    prune_history(&target, 6).unwrap();
    let mut expected_before = vec![copied_version, restored];
    expected_before.sort();
    let mut expected_after = vec![copied_version, next];
    expected_after.sort();
    assert_eq!(
        (before, version_source_pins(&target)),
        (expected_before, expected_after)
    );
}
