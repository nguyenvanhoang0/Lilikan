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
