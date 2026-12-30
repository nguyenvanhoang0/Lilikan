//! Nghiệm thu P-K09: lượt gộp có chuyển bài đi qua phục hồi và Sao chép lúc nhập.
use super::super::super::lifecycle::{merge_profiles, undo_merge};
use super::*;

/// «Ông Sáu» (H) đã nhận bài của «Sáu lái đò» (Y): một bài thay bài rỗng, một bài vào mục riêng.
fn merged(library: bool) -> (Fixture, Uuid, Uuid) {
    let f = Fixture::new();
    let story = f.story();
    let scope = if library { f.library() } else { story };
    f.write(|tx| {
        profile(tx, scope, H, "Ông Sáu")?;
        profile(tx, scope, Y, "Sáu lái đò")
    });
    enable(&f, story);
    super::super::super::catalog::initialize_scope(&f.vault, scope, 2).unwrap();
    write_section(&f, Y, SHOWN, "Chèo đò");
    write_section(&f, Y, HIDDEN, "Gầy");
    write_section(&f, H, HIDDEN, "Ông già");
    add_catalog_section(&f.vault, H, SHOWN, 0).unwrap();
    create_section_body(&f.vault, OpId::new(), H, SHOWN, 3).unwrap();
    let merge = merge_profiles(&f.vault, OpId::new(), Y, H, 8).unwrap();
    (f, story, merge)
}

/// Chữ của mọi bài, theo mã mục.
fn by_section(f: &Fixture, profile: Uuid) -> BTreeMap<String, String> {
    bodies(f, profile)
        .into_iter()
        .map(|(code, (_, text))| (code, text))
        .collect()
}

fn expect(rows: &[(&str, &str)]) -> BTreeMap<String, String> {
    rows.iter()
        .map(|(code, text)| ((*code).to_owned(), (*text).to_owned()))
        .collect()
}

fn check_undone(f: &Fixture, source: Uuid, destination: Uuid) {
    let before = expect(&[(SHOWN, "Chèo đò"), (HIDDEN, "Gầy")]);
    assert_eq!(by_section(f, source), before);
    let own = expect(&[(SHOWN, ""), (HIDDEN, "Ông già")]);
    assert_eq!(by_section(f, destination), own);
    assert_eq!(list_sections(&f.vault, destination, true).unwrap().len(), 2);
}

fn copy_of(f: &Fixture, title: &str, original: Uuid) -> Uuid {
    f.read(|db| {
        db.query_row(
            "SELECT profile_id FROM wiki_profiles WHERE title=?1 AND profile_id<>?2",
            rusqlite::params![title, original.as_bytes()],
            |row| row.get(0).map(Uuid::from_bytes),
        )
    })
}

fn live_merge(f: &Fixture, source: Uuid) -> Uuid {
    f.read(|db| {
        db.query_row(
            "SELECT merge_id FROM wiki_redirects WHERE from_profile_id=?1",
            [source.as_bytes()],
            |row| row.get(0).map(Uuid::from_bytes),
        )
    })
}

// Bài rỗng của đích chỉ còn trong nhật ký, phục hồi vẫn phải có Doc của nó để hoàn tác. Gói một
// Truyện chỉ mang Doc của Thư viện khi hồ sơ khai ra, nên hồ sơ Dùng chung là ca dễ mất nhất.
#[test]
fn a_restored_vault_can_undo_the_merge() {
    for library in [false, true] {
        let (f, story, merge) = merged(library);
        if library {
            f.write(|tx| add_shared_ref(tx, story, H, "wiki_profile", 1));
        }
        let package = f.capture(story, &WikiCodec);
        let restored = Fixture::restore(&package, &WikiCodec).unwrap();
        enable(&restored, story);
        assert_eq!(bodies(&restored, H), bodies(&f, H));
        undo_merge(&restored.vault, merge, 9).unwrap();
        check_undone(&restored, Y, H);
    }
}

// Ca 8.
#[test]
fn undoing_in_the_copied_story_leaves_the_original_merged() {
    let (f, story, merge) = merged(false);
    let original = bodies(&f, H);
    let package = f.capture(story, &WikiCodec);
    let choice = [(story, ImportDecision::Copy)];
    choose(&f, &package, &choice, Uuid::new_v4()).unwrap();
    let [source, destination] =
        [("Sáu lái đò", Y), ("Ông Sáu", H)].map(|(title, id)| copy_of(&f, title, id));
    let copied_story = f.read(|db| {
        db.query_row(
            "SELECT story_id FROM stories WHERE story_id<>?1",
            [story.as_bytes()],
            |row| row.get(0).map(Uuid::from_bytes),
        )
    });
    enable(&f, copied_story);

    undo_merge(&f.vault, live_merge(&f, source), 9).unwrap();
    check_undone(&f, source, destination);
    assert_eq!(bodies(&f, H), original);
    assert!(bodies(&f, Y).is_empty());

    undo_merge(&f.vault, merge, 10).unwrap();
    check_undone(&f, Y, H);
    check_undone(&f, source, destination);
}

// Ca kề của ca 8: chỉ chép nguồn thì đích vẫn là bản gốc, hoàn tác ở bản sao không lấy bài của nó.
#[test]
fn undoing_a_copied_source_takes_nothing_from_the_original() {
    let (f, story, merge) = merged(false);
    let package = f.capture(story, &WikiCodec);
    choose(&f, &package, &[(Y, ImportDecision::Copy)], Uuid::new_v4()).unwrap();
    let source = copy_of(&f, "Sáu lái đò", Y);
    // Hai lượt cùng giờ ở một đích, nên lượt nào gỡ trước là theo ID.
    let mut order = [merge, live_merge(&f, source)];
    order.sort_unstable();
    for merge in order.into_iter().rev() {
        undo_merge(&f.vault, merge, 9).unwrap();
        assert!(bodies(&f, source).is_empty());
    }
    check_undone(&f, Y, H);
}

// Duyệt vòng 1: máy chỉ có đích, nhập nguồn cùng lượt gộp mà chọn Sao chép đích. Lượt gộp trỏ về
// đích ở máy, còn bài đi theo bản sao, nên hoàn tác phải từ chối mà không đổi gì.
#[test]
fn undo_refuses_when_the_bodies_went_to_a_copy() {
    let there = Fixture::new();
    let story = there.story();
    there.write(|tx| profile(tx, story, H, "Ông Sáu"));
    enable(&there, story);
    super::super::super::catalog::initialize_scope(&there.vault, story, 2).unwrap();
    let here = Fixture::restore(&there.capture(story, &WikiCodec), &WikiCodec).unwrap();
    enable(&here, story);

    there.write(|tx| profile(tx, story, Y, "Sáu lái đò"));
    write_section(&there, Y, SHOWN, "Chèo đò");
    write_section(&there, Y, HIDDEN, "Gầy");
    merge_profiles(&there.vault, OpId::new(), Y, H, 8).unwrap();
    let package = there.capture(story, &WikiCodec);
    choose(
        &here,
        &package,
        &[(H, ImportDecision::Copy)],
        Uuid::new_v4(),
    )
    .unwrap();

    let copy = copy_of(&here, "Ông Sáu", H);
    let state = || [Y, H, copy].map(|id| by_section(&here, id));
    let before = state();
    let texts = expect(&[(SHOWN, "Chèo đò"), (HIDDEN, "Gầy")]);
    assert_eq!(before, [expect(&[]), expect(&[]), texts]);
    let merge = live_merge(&here, Y);
    let error = undo_merge(&here.vault, merge, 9).unwrap_err();
    assert_eq!(error.code, "conflict.state", "{error:?}");
    assert_eq!(state(), before);
    assert_eq!(live_merge(&here, Y), merge);
}
