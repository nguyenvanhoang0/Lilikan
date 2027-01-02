use std::{fs, path::Path};

use rusqlite::params;
use serde_json::json;

use super::{create, fixture, set_quick};
use crate::{
    common::{
        clock::SystemClock,
        error::AppError,
        file_ops::TempDir,
        id::{LibraryId, OpId},
    },
    foundation::{
        n1_vault::{
            backup::{Backup, BackupPolicy, BackupRequest},
            object_registry::create_object,
            package::{CodecRegistry, PackageScope, RestoreCodecRegistry, open_package},
            rebuild::{
                RestoreIdentity, RestoreRegistration, RestoreRegistry, RestoreVaultRequest,
                VerifiedWorkspace, vault_backup_restore,
            },
            storage::{DbFile, Vault},
        },
        n2_library::{LibStoryCreateReq, lib_story_create, shared_refs::add_shared_ref},
        n3_editor::{DocKind, DocTarget, EdDocCreateReq, body, create_doc},
        n6_framework::configuration::ScopeTarget,
    },
};
use std::sync::atomic::AtomicBool;
use uuid::Uuid;

use super::super::IdeaPackageCodec;

pub(super) fn capture_codecs() -> CodecRegistry<'static> {
    let mut codecs = CodecRegistry::default();
    codecs.register(&IdeaPackageCodec).unwrap();
    codecs
}

pub(super) fn restore_codecs() -> RestoreCodecRegistry<'static> {
    let mut codecs = RestoreCodecRegistry::default();
    codecs.register(&IdeaPackageCodec).unwrap();
    codecs
}

struct Registry<'a>(&'a Path);

impl RestoreRegistry for Registry<'_> {
    fn lookup(&self, _: &RestoreIdentity) -> Result<Option<RestoreRegistration>, AppError> {
        Ok(None)
    }

    fn reserve(&self, identity: &RestoreIdentity) -> Result<RestoreRegistration, AppError> {
        Ok(RestoreRegistration::Reserved(
            identity.source_vault_id.unwrap_or_else(Uuid::new_v4),
        ))
    }

    fn publish(&self, workspace: VerifiedWorkspace<'_>) -> Result<(), AppError> {
        fs::rename(workspace.directory(), self.0)?;
        Ok(())
    }
}

fn restore(source: &Path, root: &Path) -> Result<Vault, AppError> {
    let destination = root.join("destination");
    fs::create_dir(&destination).unwrap();
    let published = root.join("published");
    vault_backup_restore(
        &RestoreVaultRequest {
            job_id: Uuid::new_v4(),
            package_directory: source,
            vault_folder: &destination,
            staging_root: &root.join("staging"),
        },
        &restore_codecs(),
        &Registry(&published),
    )?;
    Vault::open(published)
}

pub(super) fn backup(
    vault: &Vault,
    root: &Path,
    scope: PackageScope,
) -> Result<std::path::PathBuf, AppError> {
    let destination = root.join("backup");
    fs::create_dir_all(&destination).unwrap();
    Ok(Backup::new(vault, &SystemClock::default())
        .run(
            Uuid::new_v4(),
            &BackupRequest {
                destination: &destination,
                scope,
                policy: BackupPolicy::Manual,
                policy_version: 1,
                config_version: 1,
                tz_offset_min: 0,
                shared_dependencies: None,
                journal_mark: None,
            },
            &capture_codecs(),
            &AtomicBool::new(false),
        )?
        .package_directory())
}

fn read_usages(vault: &Vault, idea: Uuid) -> Vec<(Uuid, Uuid)> {
    vault
        .read(DbFile::Workspace, |db| {
            let mut statement = db.prepare(
                "SELECT use_id, target_id FROM idea_uses WHERE idea_id=?1 ORDER BY use_id",
            )?;
            let rows = statement.query_map([idea.as_bytes()], |row| {
                Ok((Uuid::from_bytes(row.get(0)?), Uuid::from_bytes(row.get(1)?)))
            })?;
            Ok(rows.collect::<Result<Vec<_>, _>>()?)
        })
        .unwrap()
}

fn create_use(vault: &Vault, idea: Uuid, story: Uuid) -> Uuid {
    create_use_in(vault, idea, story, story, "story")
}

fn create_use_in(vault: &Vault, idea: Uuid, context_story: Uuid, target: Uuid, kind: &str) -> Uuid {
    let id = Uuid::new_v4();
    vault.write(DbFile::Workspace, |tx| {
        tx.execute(
            "INSERT INTO idea_uses
             (use_id, idea_id, context_id, target_id, target_kind, use_code, operation_id, created_utc_ms)
             SELECT ?1, ?2, context_id, ?3, ?4, 'planned', ?5, 7
             FROM contexts WHERE scope_id=?6 AND parent_context_id IS NULL",
            params![id.as_bytes(), idea.as_bytes(), target.as_bytes(), kind, Uuid::new_v4().as_bytes(), context_story.as_bytes()],
        ).map(|rows| assert_eq!(rows, 1)).map_err(Into::into)
    }).unwrap();
    id
}

fn read_shared_count(vault: &Vault, story: Uuid, idea: Uuid) -> i64 {
    vault
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT count(*) FROM scope_shared_refs WHERE using_scope_id=?1 AND object_id=?2",
                params![story.as_bytes(), idea.as_bytes()],
                |row| row.get(0),
            )?)
        })
        .unwrap()
}

// Tạo riêng ID Ý tưởng và revision để kiểm ca nạp hợp lệ qua nền hiện tại.
fn exchange_idea(vault: &Vault, scope: Uuid, title: Option<&str>, text: &str) -> Uuid {
    let id = Uuid::new_v4();
    vault
        .write(DbFile::Workspace, |tx| {
            create_object(tx, id, "idea", Some(scope), 3)?;
            let context_id = super::super::root_context(tx, scope)?.unwrap();
            let doc = create_doc(
                tx,
                EdDocCreateReq {
                    op_id: OpId::new(),
                    context_id,
                    volume_id: None,
                    title: String::new(),
                    doc_kind: DocKind::Body,
                    language_tag: "vi".into(),
                },
            )?;
            let target = DocTarget {
                context_id,
                doc_id: doc.doc_id,
            };
            let rev = body::read(tx, target)?.revision_id;
            body::save(
                tx,
                target,
                OpId::new(),
                rev,
                json!({
                    "type": "doc",
                    "content": [{
                        "type": "paragraph", "attrs": { "id": id.to_string() },
                        "content": [{ "type": "text", "text": text }]
                    }]
                }),
                &[],
                3,
            )?;
            tx.execute(
                "INSERT INTO ideas (idea_id, title, body_doc_id, created_utc_ms, updated_utc_ms)
             VALUES (?1, ?2, ?3, 3, 3)",
                params![
                    id.as_bytes(),
                    title.unwrap_or_default(),
                    doc.doc_id.to_bytes()
                ],
            )?;
            Ok(())
        })
        .unwrap();
    id
}

// Nghiệm thu P-M32 ca 1 và B1 #354: giữ cả ID Idea và revision tạo từ thao tác thật.
#[test]
fn backups_of_ideas_created_through_m1_round_trip() {
    round_trip_shared_idea(create);
}

// Nghiệm thu P-M32 ca 1: qua sao lưu và phục hồi với Doc có ID revision độc lập.
#[test]
fn backup_and_restore_library_idea_shared_by_story() {
    round_trip_shared_idea(exchange_idea);
}

fn round_trip_shared_idea(make: fn(&Vault, Uuid, Option<&str>, &str) -> Uuid) {
    let (root, vault, library, story) = fixture();
    let idea = make(
        &vault,
        library,
        Some("Ý tưởng chung"),
        "Giữ nguyên nội dung.",
    );
    let source = super::super::read_idea(&vault, idea).unwrap();
    assert!(source.revision_id.is_some());
    backup(&vault, &root.0, PackageScope::Story(story.0)).unwrap();
    vault
        .write(DbFile::Workspace, |tx| {
            add_shared_ref(tx, story.0, idea, "idea", 7)
        })
        .unwrap();
    let path = backup(&vault, &root.0, PackageScope::Story(story.0)).unwrap();
    let package = open_package(&path, &capture_codecs()).unwrap();
    assert!(
        package
            .records
            .iter()
            .any(|row| row["kind"] == "idea" && row["id"] == idea.to_string())
    );
    let dest = TempDir::new();
    let restored = restore(&path, &dest.0).unwrap();
    let restored_idea = super::super::read_idea(&restored, idea).unwrap();
    assert_eq!(restored_idea.id, source.id);
    assert_eq!(restored_idea.revision_id, source.revision_id);
    assert_eq!(restored_idea.body, source.body);
    assert_eq!(read_shared_count(&restored, story.0, idea), 1);
}

// Nghiệm thu P-M32 ca 2: giữ nội dung, ID, thẻ dùng chung và lượt dùng của ba ý tưởng.
#[test]
fn round_trips_three_story_ideas_with_tags_and_usages() {
    let (root, vault, _, story) = fixture();
    let tag = super::super::create_tag(&vault, OpId::new(), story.0, "Bản thảo").unwrap();
    let samples = ["Một", "Hai", "Ba"].map(|body| {
        let idea = exchange_idea(&vault, story.0, None, body);
        super::super::link_tag(&vault, OpId::new(), idea, tag.id, true, 7).unwrap();
        (idea, body, create_use(&vault, idea, story.0))
    });
    let path = backup(&vault, &root.0, PackageScope::Story(story.0)).unwrap();
    let dest = TempDir::new();
    let restored = restore(&path, &dest.0).unwrap();
    for (idea, body, usage) in samples {
        assert_eq!(super::super::read_idea(&restored, idea).unwrap().body, body);
        assert_eq!(
            super::super::tags_for_idea(&restored, idea).unwrap()[0].id,
            tag.id
        );
        assert_eq!(read_usages(&restored, idea), vec![(usage, story.0)]);
    }
    assert_eq!(
        super::super::list_tags(&restored, story.0).unwrap().len(),
        1
    );
}

fn quick_settings(vault: &Vault) -> Vec<(String, String, i64)> {
    vault.read(DbFile::Workspace, |db| {
        let mut q = db.prepare("SELECT hex(target_id), target_kind, enabled FROM feature_overrides WHERE feature_key='idea.quick' ORDER BY target_id")?;
        let rows = q.query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }).unwrap()
}

// Nghiệm thu P-M32 ca 3: tắt Ý tưởng rồi sao lưu và phục hồi, giữ cấu hình của tác giả.
#[test]
fn captures_and_restores_while_idea_is_disabled() {
    let (root, vault, library, story) = fixture();
    let idea = exchange_idea(&vault, story.0, None, "Khi đã tắt");
    set_quick(&vault, ScopeTarget::Story(story), false);
    set_quick(&vault, ScopeTarget::Library(LibraryId(library)), false);
    let expected = quick_settings(&vault);
    assert!(!expected.is_empty() && expected.iter().all(|row| row.2 == 0));
    let path = backup(&vault, &root.0, PackageScope::Library).unwrap();
    let dest = TempDir::new();
    let restored = restore(&path, &dest.0).unwrap();
    assert_eq!(
        super::super::read_idea(&restored, idea).unwrap().body,
        "Khi đã tắt"
    );
    assert_eq!(quick_settings(&vault), expected);
    assert_eq!(quick_settings(&restored), expected);
}

fn idea_mark(vault: &Vault, id: Uuid) -> Option<i64> {
    use rusqlite::OptionalExtension;
    vault
        .read(DbFile::Workspace, |db| {
            Ok(db
                .query_row(
                    "SELECT updated_utc_ms FROM ideas WHERE idea_id=?1",
                    [id.as_bytes()],
                    |row| row.get(0),
                )
                .optional()?)
        })
        .unwrap()
}

// Nghiệm thu P-M32 ca 14: khôi phục lượt dùng với Doc giữ chỗ, rồi nhập Doc thật.
#[test]
fn external_usage_keeps_its_document_placeholder_until_import() {
    use crate::foundation::n1_vault::import::{ImportRequest, stage_import_package, vault_import};

    let (root, vault, library, story) = fixture();
    let idea = create(&vault, library, None, "Chung");
    exchange_idea(&vault, story.0, None, "Riêng của Truyện B");
    let other = lib_story_create(&vault, LibStoryCreateReq { op_id: OpId::new() }, 7)
        .unwrap()
        .story_id;
    assert_ne!(story, other);
    let doc = vault
        .write(DbFile::Workspace, |tx| {
            Ok(create_doc(
                tx,
                EdDocCreateReq {
                    op_id: OpId::new(),
                    context_id: super::super::root_context(tx, other.0)?.unwrap(),
                    volume_id: None,
                    title: "Doc ngoài gói".into(),
                    doc_kind: DocKind::Prose,
                    language_tag: "vi".into(),
                },
            )?
            .doc_id
            .0)
        })
        .unwrap();
    let local_use = create_use(&vault, idea, story.0);
    let external_use = create_use_in(&vault, idea, story.0, doc, "doc");
    vault
        .write(DbFile::Workspace, |tx| {
            add_shared_ref(tx, story.0, idea, "idea", 7)
        })
        .unwrap();
    let path = backup(&vault, &root.0, PackageScope::Story(story.0)).unwrap();
    let package = open_package(&path, &capture_codecs()).unwrap();
    assert!(
        package
            .manifest
            .external_endpoints
            .iter()
            .any(|end| end.id == doc && end.kind == "doc")
    );

    let dest = TempDir::new();
    let restored = restore(&path, &dest.0).unwrap();
    let mut usages = vec![(local_use, story.0), (external_use, doc)];
    usages.sort_unstable();
    assert_eq!(read_usages(&restored, idea), usages);
    let placeholder = restored.read_object(doc).unwrap().unwrap();
    assert_eq!(placeholder.kind, "doc");
    assert_eq!(placeholder.presence, "outside_package");
    assert_eq!(placeholder.owner_scope_id, None);
    assert!(restored.read_object(other.0).unwrap().is_none());

    let path = backup(&vault, &root.0, PackageScope::Story(other.0)).unwrap();
    let codecs = restore_codecs();
    let staged = stage_import_package(&restored, &path, Uuid::new_v4(), &codecs).unwrap();
    vault_import(&restored, staged, &codecs, &ImportRequest::default()).unwrap();
    let linked = restored.read_object(doc).unwrap().unwrap();
    assert_eq!(linked.presence, "present");
    assert_eq!(linked.owner_scope_id, Some(other.0));
    assert_eq!(read_usages(&restored, idea), usages);
}

mod capture;
mod incoming;
mod load;
mod reconciliation;
mod single_copy;
