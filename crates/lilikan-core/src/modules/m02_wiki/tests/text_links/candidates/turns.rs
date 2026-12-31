//! Một lượt ghi, gửi lại, hoàn tác và Chương kế: ca 6, 10, 11, 17–20.

use super::*;

fn at(index: usize) -> TextSpan {
    nth("p0", LAN, "Lan", index)
}

fn create(places: Vec<TextSpan>) -> CandidateItem {
    CandidateItem::Create {
        title: "Dũng".into(),
        type_codes: vec!["character".into()],
        places,
    }
}

fn dung(index: usize) -> TextSpan {
    nth("p0", LAN, "Dũng", index)
}

#[test]
fn a_stale_turn_writes_nothing() {
    // Ca 6.
    let (mut case, _) = chapter_case(&[LAN]);
    let lan = case.profile("Lan");
    let old = turn(&case, vec![is(at(0), lan), later(lan)]);
    case.save(&["Khác."]);
    assert_eq!(code(send(&case, &old)), "conflict.stale");
    case.assert_untouched();
    assert_eq!(case.count("wiki_suggestion_marks"), 0);
    assert_eq!(case.count("wiki_chapter_reviews"), 0);
}

#[test]
fn a_failing_last_item_undoes_the_whole_turn() {
    // Ca 10.
    let (case, _) = chapter_case(&[LAN]);
    let (lan, archived) = (case.profile("Lan"), case.profile("Minh"));
    case.archive(archived);
    let profiles = case.count("wiki_profiles");
    let req = turn(
        &case,
        vec![
            is(at(0), lan),
            not(at(1)),
            later(lan),
            create(vec![dung(0)]),
            is(at(2), archived),
        ],
    );
    assert_eq!(code(send(&case, &req)), "notfound.archived");
    case.assert_untouched();
    assert_eq!(case.count("wiki_profiles"), profiles);
    assert_eq!(case.count("wiki_suggestion_marks"), 0);
    assert_eq!(case.count("wiki_chapter_reviews"), 0);
    assert!(items(&case).is_empty());
}

#[test]
fn resending_a_turn_creates_nothing_twice() {
    // Ca 11, kể cả khi tác giả đã gõ tiếp trước lúc gửi lại.
    let body = "Dũng gọi. Mẹ thấy Dũng về, Dũng cười.";
    let (mut case, _) = chapter_case(&[body]);
    let places = (0..3).map(|index| nth("p0", body, "Dũng", index)).collect();
    let req = turn(&case, vec![create(places)]);
    let first = send(&case, &req).unwrap();
    let again = send(&case, &req).unwrap();
    assert_eq!(again.items, first.items);
    case.save(&[&format!("{body} Rồi đi.")]);
    assert_eq!(send(&case, &req).unwrap().items, first.items);
    let created = first.items[0].created.unwrap();
    assert_eq!(case.linked(), [(created, 3)]);
    assert_eq!(case.count("wiki_profiles"), 1);
    assert_eq!(case.count("wiki_text_links"), 3);
}

#[test]
fn a_new_profile_needs_a_name_and_a_place() {
    let (case, _) = chapter_case(&[LAN]);
    assert_eq!(
        field(send(&case, &turn(&case, vec![create(vec![])]))),
        invalid("items")
    );
    let blank = CandidateItem::Create {
        title: "  ".into(),
        type_codes: vec![],
        places: vec![dung(0)],
    };
    assert_eq!(
        field(send(&case, &turn(&case, vec![blank]))),
        invalid("title")
    );
    let clear = CandidateItem::Clear {
        place: LinkPlace::New(at(0)),
    };
    assert_eq!(
        field(send(&case, &turn(&case, vec![clear]))),
        invalid("decision")
    );
}

/// Lượt đưa mọi chỗ của `done` về quyết định trước đó.
fn undo(case: &Case, done: &DecidedCandidates) -> DecideCandidates {
    let items = done
        .items
        .iter()
        .flat_map(|item| &item.places)
        .map(|link| {
            let place = LinkPlace::Anchor(link.anchor_id);
            match link.previous {
                None => CandidateItem::Clear { place },
                Some(DecidedAs::Rejected) => CandidateItem::Reject { place },
                Some(DecidedAs::Confirmed { profile_id }) => {
                    CandidateItem::Confirm { place, profile_id }
                }
            }
        })
        .collect();
    DecideCandidates {
        restore: Some(RestoreBefore {
            later: done.later_before.clone(),
            reviewed: done.reviewed_before,
            created: done.items.iter().filter_map(|item| item.created).collect(),
        }),
        ..turn(case, items)
    }
}

#[test]
fn a_mistaken_turn_can_be_undone_as_one() {
    // Ca 17: 14 chỗ ghi nhầm cho Alex, trong đó một chỗ đã từ chối.
    let body = "gặp Alex, ".repeat(14) + "gặp Lan";
    let (case, _) = chapter_case(&[&body]);
    let alex = case.profile("Alex");
    let place = |index| nth("p0", &body, "Alex", index);
    run(&case, vec![not(place(3)), later(alex)]);
    // Đưa Chương về chưa duyệt để thấy lượt hoàn tác trả đúng trạng thái đó.
    case.dir
        .workspace()
        .execute("DELETE FROM wiki_chapter_reviews", [])
        .unwrap();
    let before = (find(&case), case.places());

    let mut list: Vec<_> = (0..14).map(|index| is(place(index), alex)).collect();
    list.push(CandidateItem::Create {
        title: "Lan".into(),
        type_codes: vec![],
        places: vec![word(&body, "Lan")],
    });
    let done = run(&case, list);
    assert_eq!(case.linked()[0].1 + case.linked()[1].1, 15);
    assert!(find(&case).later.is_empty());
    assert_eq!(items(&case), [item(alex, "done")]);

    let req = undo(&case, &done);
    let undone = send(&case, &req).unwrap();
    assert!(undone.kept.is_empty());
    assert_eq!((find(&case), case.places()), before);
    assert_eq!(items(&case), [item(alex, "open")]);
    let created = done.items[14].created.unwrap();
    assert!(
        crate::modules::m02_wiki::profile::get_profile(&case.vault, created)
            .unwrap()
            .archived
    );
    // Gửi lại lượt hoàn tác không đổi gì thêm.
    assert!(send(&case, &req).unwrap().kept.is_empty());
    assert_eq!((find(&case), case.places()), before);
}

#[test]
fn undo_keeps_a_created_profile_that_is_used_elsewhere() {
    let (mut case, _) = chapter_case(&[LAN]);
    let done = run(&case, vec![create(vec![dung(0)])]);
    let created = done.items[0].created.unwrap();
    let first = case.text;
    open_chapter(&mut case, &["gặp Dũng"]);
    run(&case, vec![is(word("gặp Dũng", "Dũng"), created)]);
    case.text = first;
    let undone = send(&case, &undo(&case, &done)).unwrap();
    assert_eq!(undone.kept, [created]);
    assert!(case.places().is_empty());
    assert_eq!(counts(&find(&case).profiles), [("Dũng", 2)]);
}

#[test]
fn undo_takes_no_new_work() {
    let (case, _) = chapter_case(&[LAN]);
    let lan = case.profile("Lan");
    for list in [vec![later(lan)], vec![create(vec![dung(0)])]] {
        let req = DecideCandidates {
            restore: Some(RestoreBefore::default()),
            ..turn(&case, list)
        };
        assert_eq!(field(send(&case, &req)), invalid("items"));
    }
}

fn next(
    case: &Case,
    current: ChapterId,
    profile: Option<Uuid>,
) -> (Option<ChapterId>, Option<u32>) {
    let context = case.text.target.context_id;
    let next = next_review(&case.vault, context, current, profile).unwrap();
    (
        next.chapter.map(|chapter| chapter.chapter_id),
        next.chapters_left,
    )
}

#[test]
fn an_edited_chapter_comes_back_for_review() {
    // Ca 18 và 19.
    let (mut case, first) = chapter_case(&["Không có ai."]);
    let text = case.text.target;
    assert_eq!(find(&case).review, Some(ChapterReviewState::NotReviewed));
    run(&case, vec![]);
    assert_eq!(
        find(&case).review,
        Some(ChapterReviewState::Reviewed { at: 30 })
    );
    assert_eq!(next(&case, first, None), (None, None));

    // Lưu lại đúng chữ cũ không phải là sửa.
    case.save(&["Không có ai cả."]);
    assert_eq!(
        find(&case).review,
        Some(ChapterReviewState::EditedSince { at: 30 })
    );
    assert_eq!(next(&case, first, None).0, Some(first));
    case.save(&["Không có ai."]);
    assert_eq!(
        find(&case).review,
        Some(ChapterReviewState::Reviewed { at: 30 })
    );

    case.save(&["Lan về."]);
    let second = open_chapter(&mut case, &["Chưa đọc."]);
    assert_eq!(next(&case, first, None).0, Some(second));
    assert_eq!(next(&case, second, None).0, Some(first));
    run(&case, vec![]);
    assert_eq!(next(&case, first, None).0, Some(first));
    assert_ne!(case.text.target, text);
    assert!(items(&case).is_empty());
}

#[test]
fn reviewed_chapters_are_found_again_for_one_profile() {
    // Ca 20: hồ sơ có từ Chương sau; hai Chương trước đã duyệt vẫn còn chỗ của nó.
    let mut case = Case::new();
    let mut chapters = Vec::new();
    let mut texts = Vec::new();
    for body in [
        "gặp Chị Năm",
        "Không ai.",
        "tiễn Chị Năm",
        "sáng mai Chị Năm về",
    ] {
        chapters.push(open_chapter(&mut case, &[body]));
        texts.push((case.text.target, case.text.rev));
        run(&case, vec![]);
    }
    let nam = case.profile("Chị Năm");
    run(&case, vec![is(word("sáng mai Chị Năm về", "Chị Năm"), nam)]);
    let last = chapters[3];
    assert_eq!(next(&case, last, None), (None, None));
    assert_eq!(next(&case, last, Some(nam)), (Some(chapters[0]), Some(2)));
    assert_eq!(
        next(&case, chapters[0], Some(nam)),
        (Some(chapters[2]), Some(2))
    );

    let (target, revision) = texts[0];
    let found = find_candidates(&case.vault, target, revision).unwrap();
    assert_eq!(found.review, Some(ChapterReviewState::Reviewed { at: 30 }));
    assert_eq!(counts(&found.profiles), [("Chị Năm", 1)]);
}
