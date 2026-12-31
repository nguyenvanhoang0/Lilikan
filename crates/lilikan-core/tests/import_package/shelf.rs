//! Lần sửa cuối trên Kệ sau khi nhập gói và phục hồi bản sao lưu (P-E73 phần 2, ca 5).
use lilikan_core::foundation::n2_library::{LibShelfListReq, ShelfStory, lib_shelf_list};

use super::*;

fn card(fixture: &Fixture) -> ShelfStory {
    let req: LibShelfListReq = serde_json::from_value(json!({})).unwrap();
    let mut shelf = lib_shelf_list(&fixture.vault, req).unwrap();
    assert_eq!(shelf.stories.len(), 1);
    shelf.stories.remove(0)
}

fn written() -> (Fixture, ChapterPackage, ShelfStory) {
    let source = Fixture::new();
    let mut package = ChapterPackage::capture(&source);
    package.edit_text(&source, SaveKind::Auto, "Nước lên chậm.");
    package.path = source.package(package.story, &CodecRegistry::default());
    let edited = card(&source);
    // Mốc phải là lượt lưu, khác hẳn mốc 1 và 2 lúc tạo Truyện và Chương.
    assert!(edited.last_edited.utc_ms > 2);
    assert!(edited.last_edited.chapter.is_some());
    (source, package, edited)
}

#[test]
fn an_imported_story_keeps_the_time_it_was_written() {
    let (_source, package, edited) = written();
    let target = Fixture::new();
    target
        .import(&package.path, &CodecRegistry::default(), &[], false)
        .unwrap();
    assert_eq!(card(&target).last_edited, edited.last_edited);
}

#[test]
fn a_restored_backup_keeps_the_time_it_was_written() {
    let (source, _package, edited) = written();
    let backup = source.capture_scope(PackageScope::Library, &CodecRegistry::default());
    // Phục hồi giữ mã kho của bản sao lưu.
    let vault_id = source.read(|db| {
        db.query_row("SELECT vault_id FROM vault_info", [], |row| {
            row.get(0).map(Uuid::from_bytes)
        })
    });
    let restored =
        Fixture::from_package_with(&backup, vault_id, &RestoreCodecRegistry::default()).unwrap();
    assert_eq!(card(&restored).last_edited, edited.last_edited);
}
