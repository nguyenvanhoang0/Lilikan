use super::{
    backup, capture_codecs, create_use, exchange_idea, open_package, read_shared_count,
    read_usages, restore,
};
use crate::{
    common::{file_ops::TempDir, id::OpId},
    foundation::{
        n1_vault::{object_registry::create_object, package::PackageScope, storage::DbFile},
        n2_library::{LibStoryCreateReq, lib_story_create, shared_refs::add_shared_ref},
    },
};
use rusqlite::params;
use uuid::Uuid;

use super::super::super::{create_tag, link_tag, read_idea, tags_for_idea};
use super::super::fixture;

// Nghiệm thu P-M32 ca 8: gói B chỉ có lượt dùng thuộc ngữ cảnh B và giữ thẻ của Thư viện.
#[test]
fn story_package_only_captures_its_own_contexts_for_a_shared_idea() {
    let (root, vault, library, story) = fixture();
    exchange_idea(&vault, story.0, None, "Riêng của Truyện B");
    let other = lib_story_create(&vault, LibStoryCreateReq { op_id: OpId::new() }, 7)
        .unwrap()
        .story_id;
    assert_ne!(story, other);
    let idea = exchange_idea(&vault, library, None, "Ý tưởng chung");
    let tag = create_tag(&vault, OpId::new(), library, "Thẻ Thư viện").unwrap();
    link_tag(&vault, OpId::new(), idea, tag.id, true, 7).unwrap();
    let local_use = create_use(&vault, idea, story.0);
    let other_use = create_use(&vault, idea, other.0);
    vault
        .write(DbFile::Workspace, |tx| {
            add_shared_ref(tx, story.0, idea, "idea", 7)?;
            add_shared_ref(tx, other.0, idea, "idea", 7)
        })
        .unwrap();

    let path = backup(&vault, &root.0, PackageScope::Story(story.0)).unwrap();
    let package = open_package(&path, &capture_codecs()).unwrap();
    let record = package
        .records
        .iter()
        .find(|row| row["kind"] == "idea" && row["id"] == idea.to_string())
        .unwrap();
    let usages = record["usages"].as_array().unwrap();
    assert_eq!(usages.len(), 1);
    assert_eq!(usages[0]["use_id"], local_use.to_string());
    assert_ne!(usages[0]["use_id"], other_use.to_string());
    assert!(
        package
            .manifest
            .external_endpoints
            .iter()
            .all(|end| end.id != other.0)
    );
    let destination = TempDir::new();
    let restored = restore(&path, &destination.0).unwrap();
    assert_eq!(read_idea(&restored, idea).unwrap().body, "Ý tưởng chung");
    assert_eq!(tags_for_idea(&restored, idea).unwrap(), vec![tag]);
    assert_eq!(read_usages(&restored, idea), vec![(local_use, story.0)]);
    assert_eq!(read_shared_count(&restored, story.0, idea), 1);
}

// Nghiệm thu P-M32 ca 9: hồi quy, xanh trên mã cũ. Đối tượng đã dọn hoặc vắng không có bản ghi Idea.
#[test]
fn story_backup_succeeds_with_unavailable_shared_ideas() {
    let (root, vault, library, story) = fixture();
    let purged = Uuid::new_v4();
    let absent = Uuid::new_v4();
    vault
        .write(DbFile::Workspace, |tx| {
            for id in [purged, absent] {
                create_object(tx, id, "idea", Some(library), 3)?;
                add_shared_ref(tx, story.0, id, "idea", 7)?;
            }
            tx.execute(
                "UPDATE objects SET lifecycle='purged_stub' WHERE object_id=?1",
                params![purged.as_bytes()],
            )?;
            tx.execute(
                "UPDATE objects SET presence='outside_package' WHERE object_id=?1",
                params![absent.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();

    let path = backup(&vault, &root.0, PackageScope::Story(story.0)).unwrap();
    let package = open_package(&path, &capture_codecs()).unwrap();
    assert!(!package.manifest.module_codecs.contains_key("m01_idea"));
    assert!(package.records.iter().all(|row| row["kind"] != "idea"));
}

// Nghiệm thu P-M32 ca 10: lượt dùng trong Truyện phải kéo theo Ý tưởng Thư viện.
#[test]
fn story_usage_includes_a_library_idea_without_a_shared_reference() {
    let (root, vault, library, story) = fixture();
    let idea = exchange_idea(&vault, library, Some("Ý đã dùng"), "Nội dung của Thư viện");
    let usage = create_use(&vault, idea, story.0);
    assert_eq!(read_shared_count(&vault, story.0, idea), 0);
    let path = backup(&vault, &root.0, PackageScope::Story(story.0)).unwrap();
    let destination = TempDir::new();
    let restored = restore(&path, &destination.0).unwrap();
    assert_eq!(
        read_idea(&restored, idea).unwrap().body,
        "Nội dung của Thư viện"
    );
    assert_eq!(read_usages(&restored, idea), vec![(usage, story.0)]);
    assert_eq!(read_shared_count(&restored, story.0, idea), 0);
}

// Nghiệm thu P-M32 ca 10: lượt dùng còn gắn kéo theo cả nhóm Lưu trữ của ý.
#[test]
fn archived_library_idea_round_trips_with_attached_use_only() {
    round_trip_archived_library_idea(None);
}

// Nghiệm thu P-M32 ca 10: lượt đã gỡ cũng giữ nhóm Lưu trữ và mốc gỡ.
#[test]
fn archived_library_idea_round_trips_with_detached_use_only() {
    round_trip_archived_library_idea(Some(101));
}

fn round_trip_archived_library_idea(detached_at: Option<crate::common::UtcMs>) {
    use super::super::super::{
        archive_idea, attach_idea_use, detach_idea_use, idea_target, list_idea_uses, restore_idea,
        root_context,
    };
    use super::super::{create, set_quick};
    use crate::{
        common::id::LibraryId,
        foundation::{
            n1_vault::archive::ArchiveOperation,
            n2_library::shared_refs::remove_shared_ref,
            n3_editor::{DocKind, EdDocCreateReq, create_doc},
            n6_framework::configuration::ScopeTarget,
        },
    };

    let (root, vault, library, story) = fixture();
    let idea = create(&vault, library, None, "Nội dung đã lưu trữ");
    let body_doc = vault
        .read(DbFile::Workspace, |db| {
            Ok(idea_target(db, idea)?.doc_id.unwrap().0)
        })
        .unwrap();
    let target = vault
        .write(DbFile::Workspace, |tx| {
            Ok(create_doc(
                tx,
                EdDocCreateReq {
                    op_id: OpId::new(),
                    context_id: root_context(tx, story.0)?.unwrap(),
                    volume_id: None,
                    title: "Bản thảo của Truyện B".into(),
                    doc_kind: DocKind::Prose,
                    language_tag: "vi".into(),
                },
            )?
            .doc_id
            .0)
        })
        .unwrap();
    let usage = attach_idea_use(&vault, OpId::new(), idea, target, 100).unwrap();
    assert_eq!(read_shared_count(&vault, story.0, idea), 1);
    if let Some(now) = detached_at {
        detach_idea_use(&vault, OpId::new(), usage, now).unwrap();
    }
    vault
        .write(DbFile::Workspace, |tx| remove_shared_ref(tx, story.0, idea))
        .unwrap();
    assert_eq!(read_shared_count(&vault, story.0, idea), 0);
    let archive = ArchiveOperation {
        op_id: OpId::new(),
        root_object_id: idea,
        reason: None,
        now: 102,
    };
    archive_idea(&vault, &archive).unwrap();
    assert!(read_idea(&vault, idea).unwrap().archived);
    assert_eq!(
        vault.read_object(body_doc).unwrap().unwrap().lifecycle,
        "archived"
    );

    let path = backup(&vault, &root.0, PackageScope::Story(story.0)).unwrap();
    let package = open_package(&path, &capture_codecs()).unwrap();
    let ops: Vec<_> = package
        .records
        .iter()
        .filter(|row| row["kind"] == "archive_op")
        .collect();
    assert_eq!(
        ops.len(),
        1,
        "Package must contain the Idea archive operation"
    );
    assert_eq!(ops[0]["op_id"], archive.op_id.0.to_string());
    assert_eq!(ops[0]["root_object_id"], idea.to_string());

    let destination = TempDir::new();
    let restored = restore(&path, &destination.0).unwrap();
    let saved = read_idea(&restored, idea).unwrap();
    assert!(saved.archived);
    assert_eq!(saved.body, "Nội dung đã lưu trữ");
    for id in [idea, body_doc] {
        let object = restored.read_object(id).unwrap().unwrap();
        assert_eq!(object.lifecycle, "archived");
        assert_eq!(object.archive_op_id, Some(archive.op_id.0));
    }
    let usages = list_idea_uses(&restored, idea).unwrap();
    assert_eq!(usages.len(), 1);
    assert_eq!(
        (usages[0].id, usages[0].target_id, usages[0].detached_utc_ms),
        (usage, target, detached_at)
    );
    assert_eq!(read_shared_count(&restored, story.0, idea), 0);

    set_quick(&restored, ScopeTarget::Library(LibraryId(library)), true);
    restore_idea(
        &restored,
        &ArchiveOperation {
            op_id: OpId::new(),
            now: 103,
            ..archive
        },
    )
    .unwrap();
    assert!(!read_idea(&restored, idea).unwrap().archived);
    assert_eq!(
        restored.read_object(body_doc).unwrap().unwrap().lifecycle,
        "active"
    );
    assert_eq!(read_shared_count(&restored, story.0, idea), 0);
}

// Nghiệm thu P-M32: sao lưu Toàn Thư viện rồi dựng một Workspace mới.
#[test]
fn full_library_package_restores_all_idea_usage_contexts_into_a_new_workspace() {
    let (root, vault, library, story) = fixture();
    exchange_idea(&vault, story.0, None, "Riêng của Truyện B");
    let other = lib_story_create(&vault, LibStoryCreateReq { op_id: OpId::new() }, 7)
        .unwrap()
        .story_id;
    assert_ne!(story, other);
    let idea = exchange_idea(&vault, library, None, "Có ở cả hai Truyện");
    let mut expected = vec![
        (create_use(&vault, idea, story.0), story.0),
        (create_use(&vault, idea, other.0), other.0),
    ];
    expected.sort_unstable();
    let path = backup(&vault, &root.0, PackageScope::Library).unwrap();
    let destination = TempDir::new();
    let restored = restore(&path, &destination.0).unwrap();
    assert!(destination.0.join("published/workspace.sqlite3").is_file());
    assert_eq!(
        read_idea(&restored, idea).unwrap().body,
        "Có ở cả hai Truyện"
    );
    assert_eq!(read_usages(&restored, idea), expected);
}

// Nghiệm thu P-M32 ca 13: «Để sau», Quyển 2 và lịch sử lượt đã gỡ cùng đi qua gói.
#[test]
fn round_trips_lifecycle_placement_and_detached_use_history() {
    use super::super::super::{
        attach_idea_use, detach_idea_use, idea_volume, list_idea_uses, place_idea_in_volume,
        root_context, set_idea_lifecycle, set_idea_use_code,
    };
    use crate::foundation::{
        n2_library::{
            LibChapterCreateReq, LibVolumeCreateReq, lib_chapter_create, lib_volume_create,
        },
        n6_framework::configuration::{CfgModuleSetReq, ModuleChange, ScopeTarget, cfg_module_set},
    };

    let (root, vault, _, story) = fixture();
    let idea = super::super::create(&vault, story.0, Some("Để sau"), "Nội dung để sau");
    cfg_module_set(
        &vault,
        CfgModuleSetReq {
            op_id: OpId::new(),
            target: ScopeTarget::Story(story),
            change: ModuleChange::Feature {
                feature_key: "idea.review".into(),
                enabled: true.into(),
            },
        },
        7,
    )
    .unwrap();
    set_idea_lifecycle(&vault, OpId::new(), idea, "later", 8).unwrap();
    let context = vault
        .read(DbFile::Workspace, |db| root_context(db, story.0))
        .unwrap()
        .unwrap();
    let first = lib_volume_create(
        &vault,
        LibVolumeCreateReq {
            op_id: OpId::new(),
            story_id: story,
        },
        7,
    )
    .unwrap()
    .volume_id;
    let chapter = lib_chapter_create(
        &vault,
        LibChapterCreateReq {
            op_id: OpId::new(),
            story_id: story,
            context_id: Some(context),
            volume_id: Some(first),
        },
        7,
    )
    .unwrap()
    .chapter_id;
    let second = lib_volume_create(
        &vault,
        LibVolumeCreateReq {
            op_id: OpId::new(),
            story_id: story,
        },
        7,
    )
    .unwrap()
    .volume_id;
    assert_ne!(first, second);
    place_idea_in_volume(&vault, OpId::new(), idea, context, second, 9).unwrap();
    let usage = attach_idea_use(&vault, OpId::new(), idea, chapter.0, 10).unwrap();
    set_idea_use_code(&vault, OpId::new(), usage, "used", 11).unwrap();
    set_idea_use_code(&vault, OpId::new(), usage, "planned", 12).unwrap();
    detach_idea_use(&vault, OpId::new(), usage, 13).unwrap();
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE ideas SET status_code = 'used' WHERE idea_id = ?1",
                [idea.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();

    let path = backup(&vault, &root.0, PackageScope::Story(story.0)).unwrap();
    let destination = TempDir::new();
    let restored = restore(&path, &destination.0).unwrap();
    let usages = list_idea_uses(&restored, idea).unwrap();
    assert_eq!(usages.len(), 1);
    let saved = &usages[0];
    assert_eq!(
        (
            read_idea(&restored, idea).unwrap().lifecycle_code.as_str(),
            idea_volume(&restored, idea, context).unwrap(),
            saved.id,
            saved.use_code.as_str(),
            saved.was_used,
            saved.detached_utc_ms
        ),
        ("later", Some(second), usage, "planned", true, Some(13))
    );
    let status: String = restored
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT status_code FROM ideas WHERE idea_id = ?1",
                [idea.as_bytes()],
                |row| row.get(0),
            )?)
        })
        .unwrap();
    assert_eq!(status, "unused");
    let package = open_package(&path, &capture_codecs()).unwrap();
    assert!(
        package
            .records
            .iter()
            .find(|row| row["kind"] == "idea")
            .unwrap()
            .get("status_code")
            .is_none()
    );
}
