//! Dò tên: ca 1–5, 7, 8, 15, 16.

use super::*;

type Found = (String, i64, i64, Option<Doubt>);

fn listed(list: &[ProfileCandidates]) -> Vec<Found> {
    list.iter()
        .flat_map(|profile| {
            profile.places.iter().map(|place| {
                (
                    profile.title.clone(),
                    place.span.start.offset,
                    place.span.end.offset,
                    place.doubt,
                )
            })
        })
        .collect()
}

/// Mọi chỗ của mọi hồ sơ trong một đoạn văn, kể cả phần viết thường.
fn doubts(names: &[&str], body: &str) -> Vec<(String, Option<Doubt>)> {
    let case = Case::with(&[body]);
    for name in names {
        case.profile(name);
    }
    let found = find(&case);
    let mut places = listed(&found.profiles);
    places.extend(listed(&found.lowercase));
    places.sort_by_key(|place| place.1);
    places
        .into_iter()
        .map(|(title, .., doubt)| (title, doubt))
        .collect()
}

fn one(name: &str, doubt: Option<Doubt>) -> Vec<(String, Option<Doubt>)> {
    vec![(name.into(), doubt)]
}

#[test]
fn finds_titles_and_aliases_without_writing() {
    // Ca 1: ca ở Mục tiêu.
    let (case, _) = chapter_case(&[LAN]);
    case.profile("Lan");
    let neighbor = case.profile("Ông Tư");
    add_alias(&case.vault, OpId::new(), neighbor, "ông hàng xóm", 3).unwrap();
    let before = case.count("core_events");

    let found = find(&case);
    assert_eq!(counts(&found.profiles), [("Lan", 4), ("Ông Tư", 1)]);
    assert!(
        listed(&found.profiles)
            .iter()
            .all(|place| place.3.is_none())
    );
    assert_eq!(counts(&found.lowercase), [("Lan", 1)]);
    assert_eq!(
        found.lowercase[0].places[0].span,
        nth("p0", LAN, "lan", 0),
        "«lan can» keeps its own place"
    );
    assert!(found.later.is_empty());
    assert_eq!(case.count("core_events"), before);
    case.assert_untouched();
}

#[test]
fn reports_why_a_place_is_doubtful() {
    use Doubt::{LongerName, Lowercase, SentenceStart};
    for (names, body, doubt) in [
        (&["Lan"][..], "Lan can đã gỉ.", Some(SentenceStart)),
        (&["Lan"], "Gặp Lan Anh ở lớp.", Some(LongerName)),
        (&["Lan"], "Lan Anh tới lớp.", Some(LongerName)),
        (&["Lan"], "Gặp Lan, Anh cũng tới.", None),
        (&["Lan"], "tựa lan Can", Some(Lowercase)),
        (&["Lan"], "Trời tối. “Lan ơi!”", Some(SentenceStart)),
        (&["Lan"], "“Trời tối…” Lan nói.", Some(SentenceStart)),
        (&["Lan"], "– Lan ơi", Some(SentenceStart)),
        (&["Lan"], "Mẹ gọi: “Lan ơi!”", None),
        (&["Ông Sáu"], "gặp ông Sáu ở bến", None),
        (&["Ông Sáu"], "Ông Sáu ở bến", None),
        (&["Ông Sáu"], "gặp ông sáu ở bến", Some(Lowercase)),
        (&["Ông Sáu"], "gặp Ông Sáu Đò ở bến", Some(LongerName)),
        (&["tía"], "Tía về.", None),
    ] {
        assert_eq!(doubts(names, body), one(names[0], doubt), "{body}");
    }
}

#[test]
fn other_accents_and_single_letters_do_not_match() {
    // Bất biến 2 và ca 8.
    for (name, body) in [
        ("Lan", "Làn gió. Gặp Làn."),
        ("Hòa", "gặp Hoà"),
        ("A", "gặp A ở bến"),
        ("Lan", "gặp Lanh ở bến"),
        ("Lan Anh", "gặp Lan. Anh cũng tới"),
    ] {
        assert_eq!(doubts(&[name], body), [], "{name} in {body}");
    }
}

#[test]
fn the_longest_name_wins() {
    assert_eq!(
        doubts(&["Ông Sáu", "Ông Sáu Đò"], "gặp Ông Sáu Đò, rồi Ông Sáu"),
        [("Ông Sáu Đò".into(), None), ("Ông Sáu".into(), None)]
    );
}

#[test]
fn a_shared_name_lists_both_profiles() {
    // Ca 4.
    let (case, _) = chapter_case(&["gặp Sáu, tiễn Sáu"]);
    let (first, second) = (case.profile("Sáu"), case.profile("Sáu"));
    let found = find(&case).profiles;
    assert_eq!(counts(&found), [("Sáu", 2), ("Sáu", 2)]);
    let mut ids = [found[0].profile_id, found[1].profile_id];
    ids.sort();
    let mut expected = [first, second];
    expected.sort();
    assert_eq!(ids, expected);
}

#[test]
fn composed_and_decomposed_text_match_at_their_own_offsets() {
    // Ca 5: biên đếm trên chữ gốc, nên dạng NFD dài hơn, và vùng phải ghi được ngay.
    use unicode_normalization::UnicodeNormalization;
    let decomposed: String = "Sáu".nfd().collect();
    let body = format!("gặp {decomposed}, tiễn Sáu");
    let (case, _) = chapter_case(&[&body]);
    let profile = case.profile("Sáu");
    let places = find(&case).profiles.remove(0).places;
    assert_eq!(places[0].span, nth("p0", &body, &decomposed, 0));
    assert_eq!(places[1].span, nth("p0", &body, "Sáu", 0));
    run(
        &case,
        places
            .into_iter()
            .map(|place| is(place.span, profile))
            .collect(),
    );
    assert_eq!(case.linked(), [(profile, 2)]);
}

#[test]
fn a_line_break_counts_one_character_and_splits_names() {
    let case = Case::with(&[""]);
    case.profile("Lan");
    case.profile("Lan Anh");
    let mut case = case;
    case.text.rev = case
        .editor
        .ed_doc_save(EdDocSaveReq {
            op_id: OpId::new(),
            target: case.text.target,
            pane_id: PANE.into(),
            edit_token: case.text.token,
            expected_rev: case.text.rev,
            save_kind: SaveKind::Auto,
            content: json!({"type": "doc", "content": [{"type": "paragraph",
                "attrs": {"id": "p0"}, "content": [
                    {"type": "text", "text": "gặp Lan"}, {"type": "hardBreak"},
                    {"type": "text", "text": "Anh gọi Lan"}]}]}),
        })
        .unwrap()
        .revision_id;
    assert_eq!(
        listed(&find(&case).profiles),
        [("Lan".into(), 4, 7, None), ("Lan".into(), 16, 19, None)]
    );
}

#[test]
fn decided_places_are_not_asked_again() {
    // Ca 2 và 3, cùng vùng trùng khít.
    let (mut case, _) = chapter_case(&[LAN]);
    let lan = case.profile("Lan");
    let at = |body, index| nth("p0", body, "Lan", index);
    run(&case, vec![is(at(LAN, 0), lan), is(at(LAN, 1), lan)]);
    let left = find(&case).profiles.remove(0).places;
    assert_eq!(
        left.into_iter().map(|place| place.span).collect::<Vec<_>>(),
        [at(LAN, 2), at(LAN, 3)]
    );

    run(&case, vec![not(at(LAN, 2))]);
    let edited = format!("Chiều xuống. {}", LAN.replace("với ông", "với cả ông"));
    case.save(&[&edited]);
    let left = find(&case).profiles.remove(0).places;
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].span, at(&edited, 3));
}

#[test]
fn a_rejected_name_is_asked_again_inside_a_longer_one() {
    let (case, _) = chapter_case(&["gặp Lan Anh ở lớp"]);
    case.profile("Lan");
    run(&case, vec![not(word("gặp Lan Anh ở lớp", "Lan"))]);
    assert!(find(&case).profiles.is_empty());
    case.profile("Lan Anh");
    assert_eq!(counts(&find(&case).profiles), [("Lan Anh", 1)]);
}

#[test]
fn archived_or_foreign_profiles_are_left_out() {
    // Ca 7 và tập tên của Hợp đồng.
    let (case, _) = chapter_case(&[LAN]);
    let lan = case.profile("Lan");
    case.profile_in(case.library, "Dũng");
    assert_eq!(counts(&find(&case).profiles), [("Lan", 4)]);
    case.archive(lan);
    assert!(find(&case).profiles.is_empty());
}

#[test]
fn reads_the_sample_chapter() {
    // Ca 15: Chương mẫu của Kiểm tra, đọc thẳng từ tệp của giao diện.
    let source =
        include_str!("../../../../../../../../app/src/lib/features/writing-checks/sample.ts");
    let start = source.find("const CHAPTER = [").unwrap();
    let chapter = &source[start..start + source[start..].find("\n];").unwrap()];
    let paragraphs: Vec<&str> = chapter
        .lines()
        .skip(1)
        .map(|line| line.trim().trim_start_matches('"').trim_end_matches("\","))
        .collect();
    assert_eq!(paragraphs.len(), 14);
    let (case, _) = chapter_case(&paragraphs);
    case.profile("Hạnh");
    case.profile("Ông Sáu");
    let found = find(&case);
    assert_eq!(counts(&found.profiles), [("Hạnh", 8), ("Ông Sáu", 3)]);
    let starts = |index: usize| {
        found.profiles[index]
            .places
            .iter()
            .filter(|place| place.doubt == Some(Doubt::SentenceStart))
            .count()
    };
    assert_eq!((starts(0), starts(1)), (7, 0));
    assert!(
        found.profiles[1]
            .places
            .iter()
            .all(|place| place.doubt.is_none())
    );
}

#[test]
fn refuses_what_it_cannot_read() {
    let mut case = Case::with(&[LAN]);
    let (target, old) = (case.text.target, case.text.rev);
    case.save(&["Khác."]);
    assert_eq!(
        code(find_candidates(&case.vault, target, old)),
        "conflict.stale"
    );
    set_wiki_level(
        &case.vault,
        ScopeTarget::Story(StoryId(case.story)),
        ModuleLevel::Off,
    );
    assert_eq!(
        code(find_candidates(&case.vault, target, case.text.rev)),
        "module.off"
    );
    assert_eq!(code(send(&case, &turn(&case, vec![]))), "module.off");
}

#[test]
#[ignore = "2000 names in 20000 words, timing only"]
fn finds_2000_names_in_20000_words() {
    // Nghiệm thu: dưới một giây ở bản phát hành.
    let words = ["Ông", "Sáu", "đò", "sông", "chờ", "Lan", "mai", "bến"];
    let paragraph = |index: usize| {
        (0..100)
            .map(|word| format!("{}{}", words[(word + index) % 8], (word * index) % 250))
            .collect::<Vec<_>>()
            .join(" ")
    };
    let body: Vec<_> = (0..200).map(paragraph).collect();
    let texts: Vec<_> = body.iter().map(String::as_str).collect();
    let (case, _) = chapter_case(&texts);
    for index in 0..2_000 {
        case.profile(&format!("{}{}", words[index % 8], index / 8));
    }
    let started = Instant::now();
    let found = find(&case);
    let elapsed = started.elapsed();
    let places: usize = found.profiles.iter().map(|item| item.places.len()).sum();
    println!(
        "{} profiles, {places} places in {elapsed:?}",
        found.profiles.len()
    );
    assert!(places > 1_000);
    assert!(elapsed.as_secs_f32() < 1.0);
}
