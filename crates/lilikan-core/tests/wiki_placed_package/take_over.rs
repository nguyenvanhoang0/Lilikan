//! Nghiệm thu P-G82 ca 12: sao lưu, phục hồi, nhập gói sau khi bản riêng nhận chỗ nối.
use super::*;
use lilikan_core::modules::m02_wiki::{
    copy::{MovedUses, copy_and_take_over, undo_take_over},
    scope::reference_profile,
};

#[test]
fn a_take_over_survives_backup_restore_and_import() {
    let source = Machine::empty();
    let story = lib_story_create(&source.vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
        .unwrap()
        .story_id;
    let library = source.library();
    source.enable(ScopeTarget::Story(story), story.0);
    source.enable(ScopeTarget::Library(LibraryId(library)), library);
    let shared = source.profile(library, "Ông Sáu");
    reference_profile(&source.vault, story.0, shared, 2).unwrap();
    let chapter = source.chapter(story.0);
    source.link(chapter, "Ông Sáu", Some(shared));
    source.link(chapter, "Người lạ", None);
    let before = source.capture(PackageScope::Library);

    let op = OpId::new();
    let own = copy_and_take_over(&source.vault, op, shared, story.0, 5).unwrap();
    assert_eq!(
        own.moved,
        Some(MovedUses {
            text_links: 1,
            attribute_refs: 0
        })
    );
    let expected = [Some(own.id), None];
    assert_eq!(source.places(chapter), expected);
    let refs = "SELECT * FROM scope_shared_refs";

    for scope in [PackageScope::Library, PackageScope::Story(story.0)] {
        let restored = Machine::restore(&source.capture(scope));
        assert_eq!(restored.places(chapter), expected);
        assert_eq!(restored.links(), source.links());
        assert!(restored.rows(refs).is_empty());
        // Sự kiện không đi theo gói nên ở máy khác không còn hoàn tác được.
        let error = undo_take_over(&restored.vault, OpId::new(), op, 9, &[]).unwrap_err();
        assert_eq!(error.code, "conflict.state");
        assert_eq!(restored.places(chapter), expected);
    }

    // Máy còn bản trước lượt này nhập gói mới của Truyện: bài theo gói, bản riêng đi cùng.
    let older = Machine::restore(&before);
    let package = source.capture(PackageScope::Story(story.0));
    let takes: Vec<_> = older
        .preview(&package)
        .items
        .iter()
        .map(|item| (item.id, TakeIncoming))
        .collect();
    older.import(&package, &takes);
    assert_eq!(older.places(chapter), expected);
}
