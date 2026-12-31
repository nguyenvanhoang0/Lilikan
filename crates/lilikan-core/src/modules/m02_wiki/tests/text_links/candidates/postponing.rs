//! Để sau và việc Cần xử lý đi theo dấu: ca 9, 12, 13, 14, 16.

use super::*;

fn at(index: usize) -> TextSpan {
    nth("p0", LAN, "Lan", index)
}

/// Chương ở Mục tiêu với «Lan» đang để sau.
fn postponed() -> (Case, Uuid) {
    let (case, _) = chapter_case(&[LAN]);
    let lan = case.profile("Lan");
    run(&case, vec![later(lan)]);
    (case, lan)
}

#[test]
fn a_postponed_profile_stays_listed_until_answered() {
    // Ca 9.
    let (case, lan) = postponed();
    let found = find(&case);
    assert!(found.profiles.is_empty());
    assert_eq!(counts(&found.later), [("Lan", 4)]);
    assert_eq!(items(&case), [item(lan, "open")]);

    run(&case, vec![is(at(0), lan)]);
    let found = find(&case);
    assert_eq!(counts(&found.profiles), [("Lan", 3)]);
    assert!(found.later.is_empty());
    assert_eq!(items(&case), [item(lan, "done")]);
}

#[test]
fn a_postponed_profile_is_listed_even_without_places() {
    // Bất biến 7: chữ sửa rồi thì dấu vẫn thấy được.
    let (mut case, _) = postponed();
    case.save(&["Không còn ai."]);
    assert_eq!(counts(&find(&case).later), [("Lan", 0)]);
}

#[test]
fn rejecting_every_place_ends_the_postponement() {
    // Ca 13: ba chỗ chưa đủ, chỗ thứ tư mới gỡ.
    let (case, lan) = postponed();
    run(&case, (0..3).map(|index| not(at(index))).collect());
    assert_eq!(counts(&find(&case).later), [("Lan", 1)]);
    assert_eq!(items(&case), [item(lan, "open")]);
    run(&case, vec![not(at(3))]);
    assert!(find(&case).later.is_empty());
    assert_eq!(items(&case), [item(lan, "done")]);
}

#[test]
fn postponing_is_applied_after_the_rest_of_the_turn() {
    // Ca 14: thứ tự mục không đổi kết quả, hai mục để sau là một.
    for later_first in [true, false] {
        let (case, _) = chapter_case(&[LAN]);
        let lan = case.profile("Lan");
        let mut list = vec![is(at(0), lan)];
        list.insert(usize::from(!later_first), later(lan));
        list.push(later(lan));
        run(&case, list);
        assert_eq!(case.linked(), [(lan, 1)]);
        assert_eq!(counts(&find(&case).later), [("Lan", 3)]);
        assert_eq!(items(&case), [item(lan, "open")]);
    }
}

#[test]
fn lowercase_places_do_not_hold_a_postponement() {
    // Ca 16.
    let body = "Sáng mai có đò. Chị gặp Mai ở bến, ngày mai lại về.";
    let (case, _) = chapter_case(&[body]);
    let mai = case.profile("Mai");
    let found = find(&case);
    assert_eq!(counts(&found.profiles), [("Mai", 1)]);
    assert_eq!(found.profiles[0].places[0].doubt, None);
    assert_eq!(counts(&found.lowercase), [("Mai", 2)]);

    run(&case, vec![later(mai)]);
    let found = find(&case);
    assert_eq!(
        (counts(&found.later), counts(&found.lowercase)),
        (vec![("Mai", 1)], vec![("Mai", 2)])
    );
    run(&case, vec![not(word(body, "Mai"))]);
    assert!(find(&case).later.is_empty());
    assert_eq!(items(&case), [item(mai, "done")]);
}

#[test]
fn the_item_follows_archiving_and_restoring() {
    // Ca 12, nửa đầu.
    let (case, lan) = postponed();
    case.archive(lan);
    assert_eq!(items(&case), [item(lan, "done")]);
    assert_eq!(case.count("wiki_suggestion_marks"), 1);
    restore_profile(&case.vault, &operation(lan, 8)).unwrap();
    assert_eq!(items(&case), [item(lan, "open")]);
    assert_eq!(counts(&find(&case).later), [("Lan", 4)]);
}

#[test]
fn the_item_follows_a_merge_and_its_undo() {
    // Ca 12: hai hồ sơ cùng để sau gộp lại còn một việc, hoàn tác thì về hai.
    let (case, lan) = postponed();
    let dung = case.profile("Dũng");
    run(&case, vec![later(dung)]);
    assert_eq!(items(&case), [item(lan, "open"), item(dung, "open")]);
    let merge = OpId::new();
    merge_profiles_with_hooks(&case.vault, merge, lan, dung, 40, &[]).unwrap();
    assert_eq!(items(&case), [item(lan, "done"), item(dung, "open")]);
    assert_eq!(counts(&find(&case).later), [("Dũng", 6)]);
    undo_merge(&case.vault, merge.0, 41).unwrap();
    assert_eq!(items(&case), [item(lan, "open"), item(dung, "open")]);
    assert_eq!(counts(&find(&case).later), [("Dũng", 2), ("Lan", 4)]);
}

#[test]
fn a_dismissed_item_stays_dismissed_through_a_merge() {
    let (case, lan) = postponed();
    dismiss(&case);
    let merge = OpId::new();
    merge_profiles_with_hooks(&case.vault, merge, lan, case.profile("Dũng"), 40, &[]).unwrap();
    assert_eq!(items(&case), [item(lan, "dismissed")]);
    undo_merge(&case.vault, merge.0, 41).unwrap();
    assert_eq!(items(&case), [item(lan, "dismissed")]);
}

#[test]
fn purging_removes_the_mark_and_closes_the_item() {
    // Ca 12, nửa cuối, cả dấu ghi dưới tên hồ sơ đã gộp vào.
    let (case, lan) = postponed();
    let dung = case.profile("Dũng");
    merge_profiles(&case.vault, OpId::new(), lan, dung, 40).unwrap();
    assert_eq!(items(&case)[1], item(dung, "open"));
    case.purge(dung);
    assert_eq!(case.count("wiki_suggestion_marks"), 0);
    assert_eq!(items(&case), [item(lan, "done"), item(dung, "done")]);
}

#[test]
fn only_postponing_again_reopens_a_dismissed_item() {
    let (case, lan) = postponed();
    dismiss(&case);
    run(&case, vec![not(at(0))]);
    assert_eq!(items(&case), [item(lan, "dismissed")]);
    run(&case, vec![later(lan)]);
    assert_eq!(items(&case), [item(lan, "open")]);
}

#[test]
fn only_a_chapter_text_can_postpone_a_usable_profile() {
    // Bản thảo của Truyện không phải Chương; hồ sơ ở Lưu trữ và hồ sơ ngoài Truyện.
    let draft = Case::with(&[LAN]);
    let lan = draft.profile("Lan");
    assert_eq!(
        field(send(&draft, &turn(&draft, vec![later(lan)]))),
        invalid("items")
    );
    run(&draft, vec![is(at(0), lan)]);
    assert_eq!(draft.count("wiki_chapter_reviews"), 0);

    let (case, _) = chapter_case(&[LAN]);
    let shared = case.profile_in(case.library, "Lan");
    let attempt = |profile| send(&case, &turn(&case, vec![later(profile)]));
    assert_eq!(field(attempt(shared)), invalid("profile_id"));
    let lan = case.profile("Lan");
    case.archive(lan);
    assert_eq!(code(attempt(lan)), "notfound.archived");
    assert_eq!(case.count("wiki_suggestion_marks"), 0);
}
