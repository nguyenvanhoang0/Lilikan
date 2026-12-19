use std::num::NonZeroUsize;

use rusqlite::{Connection, Transaction, params};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::*;
use crate::{
    common::{
        breakpoint::{is_breakpoint, with_breakpoints},
        id::OpId,
    },
    foundation::{
        n1_vault::{
            import::{ImportDecision, ImportRequest, stage_import_package, vault_import},
            package::{
                CaptureRequest, CodecRegistry, HistoryPolicy, ModuleRecords, PackageCodec,
                PackageScope, PackageSelection, capture_package, open_package,
            },
        },
        n2_library::{
            LibChapterCreateReq, LibStoryCreateReq, lib_chapter_create, lib_story_create,
        },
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

// Nghiệm thu P-A43 ca 2: Copy qua vùng tạm và kiểm tham chiếu thân đã đổi.
#[test]
fn p_a43_copies_the_idea_and_body_revision_to_distinct_ids() {
    let root = Fixture::new();
    let source = Source::new(&root);
    let idea = source.idea(source.revision, source.revision);
    let path = source.capture(&root, &writers(&idea)).unwrap();
    let target_path = root.0.join("receiver");
    let target = Vault::open(&target_path).unwrap();
    target.write(DbFile::Workspace, |tx| {
        let version: i64 = tx.pragma_query_value(None, "user_version", |row| row.get(0))?;
        tx.execute(
            "INSERT INTO vault_info (singleton, vault_id, format_version, created_utc_ms, created_app_version)
             VALUES (1, ?1, ?2, 1, ?3)",
            params![Uuid::new_v4().as_bytes(), version, env!("CARGO_PKG_VERSION")],
        )?;
        Ok(())
    }).unwrap();
    let codecs = readers(&idea);
    let job = Uuid::new_v4();
    let request = ImportRequest {
        decisions: [
            (idea.id, ImportDecision::Copy),
            (source.doc, ImportDecision::Copy),
        ]
        .into(),
        ..Default::default()
    };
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
