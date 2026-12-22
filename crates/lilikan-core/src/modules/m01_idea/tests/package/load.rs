use rusqlite::Connection;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{fs, path::Path};
use uuid::Uuid;

use super::super::{fixture, set_quick};
use super::{IdeaPackageCodec, idea_mark, quick_settings, restore};
use crate::{
    common::{error::AppError, file_ops::TempDir, id::LibraryId},
    foundation::{
        n1_vault::{
            object_registry::create_object,
            package::{
                CaptureRequest, CodecRegistry, HistoryPolicy, ModuleRecords, PackageCodec,
                PackageManifest, PackageScope, PackageSelection, RestoreCodec, capture_package,
            },
            storage::{DbFile, Vault},
        },
        n6_framework::configuration::ScopeTarget,
    },
};

// Nghiệm thu P-M32 ca 3: loader đã đăng ký chạy với lô hợp lệ và cấu hình tắt ở đích.
#[test]
fn registered_loader_keeps_disabled_settings() {
    let (root, vault, library, story) = fixture();
    set_quick(&vault, ScopeTarget::Story(story), false);
    set_quick(&vault, ScopeTarget::Library(LibraryId(library)), false);
    let expected = quick_settings(&vault);
    let id = Uuid::new_v4();
    vault
        .write(DbFile::Workspace, |tx| {
            create_object(tx, id, "idea", Some(story.0), 3)
        })
        .unwrap();
    let path = package_fixture(&vault, &root.0, record(id, story.0));
    let dest = TempDir::new();
    let restored = restore(&path, &dest.0).unwrap();
    assert_eq!(quick_settings(&restored), expected);
    assert_eq!(idea_mark(&restored, id), Some(7));
}

fn record(id: Uuid, scope: Uuid) -> Value {
    json!({
        "kind": "idea",
        "codec_version": 1,
        "id": id,
        "owner_scope_id": scope,
        "title": "Ý tưởng gói",
        "body_doc_id": null,
        "lifecycle_code": "new",
        "created_utc_ms": 3,
        "updated_utc_ms": 7,
        "tags": [],
        "placements": [],
        "usages": []
    })
}

struct RecordFixture(Value);

impl PackageCodec for RecordFixture {
    fn name(&self) -> &str {
        "m01_idea"
    }

    fn capture(&self, _: &Connection, _: &PackageSelection) -> Result<ModuleRecords, AppError> {
        Ok(ModuleRecords {
            records: vec![self.0.clone()],
            ..ModuleRecords::default()
        })
    }
}

fn package_fixture(vault: &Vault, root: &Path, row: Value) -> std::path::PathBuf {
    let adapter = RecordFixture(row);
    let mut codecs = CodecRegistry::default();
    codecs.register(&adapter).unwrap();
    capture_package(
        vault,
        &CaptureRequest {
            destination: root,
            job_id: Uuid::new_v4(),
            scope: PackageScope::Library,
            history: HistoryPolicy::Automatic,
            policy_version: 1,
            config_version: 1,
        },
        &codecs,
        || false,
    )
    .unwrap()
    .directory
}

// Nghiệm thu P-M32 ca 4: gói có hash thật và sai trường phải bị từ chối trước công bố.
#[test]
fn rejects_wrong_idea_field_in_a_well_formed_package() {
    let (root, vault, library, _) = fixture();
    let id = Uuid::new_v4();
    vault
        .write(DbFile::Workspace, |tx| {
            create_object(tx, id, "idea", Some(library), 3)
        })
        .unwrap();
    let mut row = record(id, library);
    row["updated_utc_ms"] = json!("7");
    let path = package_fixture(&vault, &root.0, row);
    let dest = TempDir::new();
    assert_eq!(
        restore(&path, &dest.0).err().map(|error| error.code),
        Some("io.unreadable".into())
    );
    assert!(!dest.0.join("published").exists());
}

// Nghiệm thu P-M32 ca 5: cùng loại, cùng phạm vi thì giữ nguyên hàng sổ N1 đã nạp.
#[test]
fn reuses_the_matching_foundation_object() {
    let (_root, vault, library, _) = fixture();
    let id = Uuid::new_v4();
    vault
        .write(DbFile::Workspace, |tx| {
            create_object(tx, id, "idea", Some(library), 11)?;
            RestoreCodec::load(&IdeaPackageCodec, tx, &[record(id, library)])
        })
        .unwrap();
    assert_eq!(vault.read_object(id).unwrap().unwrap().created_utc_ms, 11);
    assert_eq!(idea_mark(&vault, id), Some(7));
}

// Nghiệm thu P-M32 ca 6: loại sai và phạm vi sai đều hủy cả giao dịch gọi loader.
#[test]
fn rolls_back_seeded_objects_on_kind_mismatch() {
    exercise_mismatched_object(true);
}

#[test]
fn rolls_back_seeded_objects_on_scope_mismatch() {
    exercise_mismatched_object(false);
}

fn exercise_mismatched_object(wrong_kind: bool) {
    let (_root, vault, library, story) = fixture();
    let (kind, scope) = if wrong_kind {
        ("chapter", library)
    } else {
        ("idea", story.0)
    };
    {
        let id = Uuid::new_v4();
        let sentinel = Uuid::new_v4();
        let err = vault
            .write(DbFile::Workspace, |tx| {
                create_object(tx, sentinel, "idea", Some(library), 3)?;
                create_object(tx, id, kind, Some(scope), 3)?;
                RestoreCodec::load(&IdeaPackageCodec, tx, &[record(id, library)])
            })
            .unwrap_err();
        assert_eq!(err.code, "db.integrity");
        assert!(vault.read_object(sentinel).unwrap().is_none());
        assert!(vault.read_object(id).unwrap().is_none());
    }
}

// Nghiệm thu P-M32 ca 13: ngữ cảnh đúng vẫn không cho nạp Quyển của Truyện khác.
#[test]
fn rejects_placement_with_volume_from_another_story() {
    exercise_mismatched_placement(false);
}

// Nghiệm thu P-M32 ca 13: Quyển đúng vẫn không cho nạp ngữ cảnh của Truyện khác.
#[test]
fn rejects_placement_with_context_from_another_story() {
    exercise_mismatched_placement(true);
}

fn exercise_mismatched_placement(wrong_context: bool) {
    use super::super::super::root_context;
    use super::super::create;
    use crate::{
        common::id::OpId,
        foundation::n2_library::{
            LibStoryCreateReq, LibVolumeCreateReq, lib_story_create, lib_volume_create,
        },
    };

    let (_root, vault, _, story) = fixture();
    let sentinel = create(&vault, story.0, None, "Ý tưởng đã có trong kho");
    let other = lib_story_create(&vault, LibStoryCreateReq { op_id: OpId::new() }, 7)
        .unwrap()
        .story_id;
    assert_ne!(story, other);
    let (context_story, volume_story) = if wrong_context {
        (other, story)
    } else {
        (story, other)
    };
    let context = vault
        .read(DbFile::Workspace, |db| root_context(db, context_story.0))
        .unwrap()
        .unwrap();
    let volume = lib_volume_create(
        &vault,
        LibVolumeCreateReq {
            op_id: OpId::new(),
            story_id: volume_story,
        },
        7,
    )
    .unwrap()
    .volume_id;
    let id = Uuid::new_v4();
    let mut row = record(id, story.0);
    row["placements"] = json!([{ "context_id": context, "volume_id": volume }]);

    let error = vault
        .write(DbFile::Workspace, |tx| {
            RestoreCodec::load(&IdeaPackageCodec, tx, &[row])
        })
        .unwrap_err();
    assert_eq!(error.code, "db.integrity");
    assert!(vault.read_object(id).unwrap().is_none());
    assert_eq!(idea_mark(&vault, id), None);
    assert!(idea_mark(&vault, sentinel).is_some());
}

// Nghiệm thu P-M32 ca 6: biên phục hồi ánh xạ lỗi sổ thành lỗi gói và không công bố kho.
#[test]
fn mismatched_foundation_object_is_unreadable_at_restore_boundary() {
    let (root, vault, library, story) = fixture();
    let id = Uuid::new_v4();
    vault
        .write(DbFile::Workspace, |tx| {
            create_object(tx, id, "idea", Some(story.0), 3)
        })
        .unwrap();
    let path = package_fixture(&vault, &root.0, record(id, library));
    append_core_record(
        &path,
        &json!({
            "kind": "object", "codec_version": 1, "object_id": id, "object_kind": "idea",
            "owner_part": "m01_idea", "owner_scope_id": story.0, "lifecycle": "active",
            "archive_op_id": null, "presence": "present", "created_utc_ms": 3, "updated_utc_ms": 3
        }),
    );
    let dest = TempDir::new();
    let error = restore(&path, &dest.0).err().unwrap();
    assert_eq!(error.code, "io.unreadable");
    assert!(
        error
            .detail
            .unwrap()
            .contains("different kind or owner scope")
    );
    assert!(!dest.0.join("published").exists());
}

fn append_core_record(path: &Path, record: &Value) {
    let manifest_file = path.join("manifest.json");
    let mut manifest: PackageManifest =
        serde_json::from_slice(&fs::read(&manifest_file).unwrap()).unwrap();
    let batch = manifest
        .files
        .iter_mut()
        .find(|file| file.path.starts_with("records/core/"))
        .unwrap();
    let batch_file = path.join(&batch.path);
    let mut data = fs::read(&batch_file).unwrap();
    serde_json::to_writer(&mut data, record).unwrap();
    data.push(b'\n');
    batch.bytes = data.len().try_into().unwrap();
    batch.sha256 = format!("{:x}", Sha256::digest(&data));
    fs::write(batch_file, data).unwrap();
    fs::write(manifest_file, serde_json::to_vec(&manifest).unwrap()).unwrap();
}
