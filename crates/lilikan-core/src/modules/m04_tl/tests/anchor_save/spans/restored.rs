//! Nghiệm thu P-G63, Phần 1, qua `ed_doc_save` thật: sửa, xóa qua ranh giới và hoàn tác gộp trong các lượt lưu.

use std::ops::Range;

use super::*;

/// Bản có dấu sau khi đổi đúng một từ của một đoạn, và chữ của nó.
fn reword(marked: Paragraphs<'_>, at: usize, word: &str, by: &str) -> Vec<(String, String)> {
    let mut changed: Vec<_> = marked
        .iter()
        .map(|(id, text)| ((*id).to_owned(), (*text).to_owned()))
        .collect();
    assert_eq!(changed[at].1.matches(word).count(), 1);
    changed[at].1 = changed[at].1.replace(word, by);
    changed
}

fn as_marked(texts: &[(String, String)]) -> Vec<(&str, &str)> {
    texts.iter().map(|(id, text)| (&**id, &**text)).collect()
}

// Nghiệm thu P-G63 ca 1, Mục tiêu: sửa một từ rồi bôi xóa qua ranh giới trong cùng một lượt lưu, lưu, chỉ hoàn
// tác cú xóa. Quét mọi cặp đầu từ, từ được sửa ở cảnh sau hoặc cảnh trước: hai cảnh về đúng chữ của mình.
#[test]
fn undoing_only_the_cut_after_an_unsaved_edit_restores_both_scenes() {
    let full: Paragraphs<'_> = &[
        ("c", "1(Bến chờ về sông người bến đến.)1"),
        ("e", "2(Bay nắng về ngồi.)2"),
        ("z", "Hết."),
    ];
    let other: Paragraphs<'_> = &[
        ("c", "1(Trời mưa suốt đêm.)1"),
        ("e", "2(Bà Tư đến ngồi chờ đò.)2"),
        ("z", "Hết."),
    ];
    let edits = [
        (full, 1, "nắng", "mưa"),
        (full, 1, "ngồi", "đứng"),
        (full, 0, "chờ", "qua"),
        (full, 0, "người", "khách"),
        (other, 1, "Tư", "Năm"),
        (other, 0, "mưa", "gió"),
    ];
    let mut wrong = Vec::new();
    for (full, at, word, by) in edits {
        let edited = reword(full, at, word, by);
        let edited = as_marked(&edited);
        let texts = unmark(&edited).0;
        for cut in cuts(&texts, 0, 1) {
            let mut scenes = Scenes::new(full);
            scenes.send(cut).unwrap();
            let between = scenes.shown();
            scenes.send(texts.clone()).unwrap();
            let after = scenes.shown();
            if as_marked(&after) != edited || scenes.tallies()[1..] != [0, 0] {
                wrong.push((between, after));
            }
        }
    }
    assert!(wrong.is_empty(), "{} wrong: {wrong:#?}", wrong.len());
}

// Nghiệm thu P-G63 ca 1b: đoạn trở lại chỉ còn dưới nửa số chữ của lần gắn trước thì cảnh chờ gắn lại, không nằm
// trên chữ của cảnh trước. Cả khi cảnh còn chỗ sau cú xóa, và khi nó đã mất từ lượt đó.
#[test]
fn a_paragraph_back_with_less_than_half_its_words_asks_to_be_bound() {
    let full: Paragraphs<'_> = &[
        ("c", "1(Bến chờ về sông người bến đến.)1"),
        ("e", "2(Bay nắng trên đò sang sông.)2"),
        ("z", "Hết."),
    ];
    for (edited, lost_by_cut) in [("Bay trên.", 0), ("Chim hót vang trời.", 1)] {
        let cut = format!("Bến chờ {edited}");
        let mut scenes = Scenes::new(full);
        scenes.save(&[("c", &cut), ("z", "Hết.")]);
        assert_eq!(scenes.tallies()[1..], [lost_by_cut; 2], "{edited}");
        move_to(
            &mut scenes,
            &[
                ("c", "1(Bến chờ về sông người bến đến.)1"),
                ("e", edited),
                ("z", "Hết."),
            ],
        );
        assert_eq!(scenes.tallies()[1..], [1, 1], "{edited}");
        // Việc còn giữ chữ cũ của cảnh để tác giả nhận ra.
        let lost = scenes.binding(2);
        assert_eq!(lost.attachment, Attachment::Lost);
        assert!(lost.boundary_excerpt.unwrap().starts_with("Bay "));
    }
}

// Nghiệm thu P-G63 ca 1c: trong Chương có đoạn giống hệt đoạn của cảnh. Hoàn tác thì cảnh về đúng đoạn theo ID;
// đoạn của cảnh không còn thì chờ gắn lại, không sang đoạn giống hệt kia.
#[test]
fn a_twin_paragraph_does_not_confuse_the_returning_scene() {
    for twin_first in [false, true] {
        for edit in [false, true] {
            let twin = ("w", "Bay nắng về ngồi.");
            let order = |rest: [(&'static str, &'static str); 2]| {
                let mut all = rest.to_vec();
                all.insert(if twin_first { 0 } else { 2 }, twin);
                all
            };
            let above = ("c", "1(Bến chờ về sông.)1");
            let full = order([above, ("e", "2(Bay nắng về ngồi.)2")]);
            let back = if edit {
                order([above, ("e", "2(Bay mưa về ngồi.)2")])
            } else {
                full.clone()
            };
            let texts = unmark(&back).0;
            let first = usize::from(twin_first);
            for cut in cuts(&texts, first, first + 1) {
                let mut scenes = Scenes::new(&full);
                scenes.send(cut).unwrap();
                move_to(&mut scenes, &back);
                assert_eq!(scenes.tallies()[1..], [0, 0]);
            }
        }
    }
    // Đoạn của cảnh bị xóa hẳn: đoạn giống hệt vốn có sẵn không phải chỗ của cảnh, ở lượt đó và lượt sau.
    let full: Paragraphs<'_> = &[
        ("c", "1(Bến chờ về sông.)1"),
        ("e", "2(Bay nắng về ngồi.)2"),
        ("w", "Bay nắng về ngồi."),
    ];
    let mut scenes = walk(&[
        full,
        &[("c", "1(Bến chờ về sông.)1"), ("w", "Bay nắng về ngồi.")],
        &[("c", "1(Bến chờ về sông xa.)1"), ("w", "Bay nắng về ngồi.")],
    ]);
    move_to(&mut scenes, full);
    assert_eq!(scenes.tallies()[1..], [0, 0]);
}

// Nghiệm thu P-G63 ca 2: cảnh hết bằng dấu cách, Enter ngay trước dấu cách đó rồi viết câu mới. Cảnh dừng ở chỗ
// xuống đoạn, kể cả khi câu mới mới chỉ có gạch đầu dòng.
#[test]
fn a_scene_ending_with_a_space_stops_where_the_paragraph_breaks() {
    let alone: Paragraphs<'_> = &[("a", "1(Sáu nhìn bến. )1Đò sang chưa?")];
    let touching: Paragraphs<'_> = &[("a", "1(Sáu nhìn bến. )12(Đò sang chưa?)2")];
    // Dấu cách cũ nằm ngay trước câu sau.
    for line in ["Nắng lên.", "— Nắng lên.", "— ", "—", "«", "N"] {
        let below = format!("{line} Đò sang chưa?");
        follows(alone, &[("a", "1(Sáu nhìn bến.)1"), ("x", &below)]);
        let below = format!("{line} 2(Đò sang chưa?)2");
        follows(touching, &[("a", "1(Sáu nhìn bến.)1"), ("x", &below)]);
    }
    // Câu mới đứng thành đoạn riêng.
    follows(
        alone,
        &[
            ("a", "1(Sáu nhìn bến.)1"),
            ("x", "— Ừ."),
            ("y", " Đò sang chưa?"),
        ],
    );
    // Hồi quy: mới chỉ xuống đoạn, chưa viết gì, thì dấu cách vẫn thuộc cảnh.
    follows(
        alone,
        &[("a", "1(Sáu nhìn bến."), ("x", " )1Đò sang chưa?")],
    );
}

// Nghiệm thu P-G63 ca 3: chia đoạn có ranh giới, nối đoạn đầu của cảnh sau vào nửa dưới, rồi hoàn tác hết trong một
// lượt lưu. Đầu cảnh sau ở đầu đoạn của nó, không ở cuối đoạn trên.
#[test]
fn undoing_a_split_and_a_join_together_starts_the_scene_in_its_own_paragraph() {
    let full: Paragraphs<'_> = &[
        ("a", "1(Sáu nhìn bến. Gió lên.)1"),
        ("b", "2(Đò sang sông."),
        ("c", "Bà Tư đến.)2"),
        ("z", "Hết."),
    ];
    let moved: Paragraphs<'_> = &[
        ("a", "1(Sáu nhìn bến. "),
        ("x", "Gió lên.)12(Đò sang sông."),
        ("c", "Bà Tư đến.)2"),
        ("z", "Hết."),
    ];
    walk(&[full, moved, full]);
    let single: Paragraphs<'_> = &[
        ("a", "1(Sáu nhìn bến. Gió lên.)1"),
        ("b", "2(Đò sang sông.)2"),
        ("z", "Hết."),
    ];
    walk(&[
        single,
        &[
            ("a", "1(Sáu nhìn bến. "),
            ("x", "Gió lên.)12(Đò sang sông.)2"),
            ("z", "Hết."),
        ],
        single,
    ]);
    let shared: Paragraphs<'_> = &[
        ("a", "1(Sáu nhìn bến. )12(Gió lên.)2"),
        ("b", "3(Đò sang sông.)3"),
        ("z", "Hết."),
    ];
    walk(&[
        shared,
        &[
            ("a", "1(Sáu nhìn bến. )1"),
            ("x", "2(Gió lên.)23(Đò sang sông.)3"),
            ("z", "Hết."),
        ],
        shared,
    ]);
}

// Nghiệm thu P-G63 ca 4: bôi xóa qua ranh giới mà hai từ có chung chữ cái đầu thì từ còn lại thuộc trọn một cảnh.
#[test]
fn a_cut_between_words_sharing_letters_never_splits_a_word() {
    follows(
        &[
            ("c", "1(Trời mưa suốt đêm.)1"),
            ("e", "2(Bà Tư đến ngồi.)2"),
            ("z", "Hết."),
        ],
        &[("c", "1(Trời mưa suốt )12(đến ngồi.)2"), ("z", "Hết.")],
    );
    follows(
        &[("c", "1(Trời mưa suốt đêm. )12(Bà Tư đến ngồi.)2")],
        &[("c", "1(Trời mưa suốt )12(đến ngồi.)2")],
    );
    // Chung chữ cái cuối: từ còn lại là từ của cảnh trước.
    follows(
        &[
            ("c", "1(Trời mưa suốt đêm.)1"),
            ("e", "2(Bà Tư thêm ngồi.)2"),
            ("z", "Hết."),
        ],
        &[("c", "1(Trời mưa suốt đêm)12( ngồi.)2"), ("z", "Hết.")],
    );
    // Quét mọi cặp đầu từ trên các câu có nhiều từ chung chữ cái: mép cảnh không bao giờ ở giữa một từ.
    let full: Paragraphs<'_> = &[
        ("c", "1(Đêm đen đò đợi đầu đình.)1"),
        ("e", "2(Đến đâu đồng đất đẫm đó.)2"),
        ("z", "Hết."),
    ];
    for cut in cuts(&unmark(full).0, 0, 1) {
        let mut scenes = Scenes::new(full);
        scenes.send(cut).unwrap();
        let whole: Vec<_> = scenes.texts[0].1.chars().collect();
        for scene in [1, 2] {
            let binding = scenes.binding(scene);
            if binding.attachment == Attachment::Lost {
                continue;
            }
            for edge in [&binding.range.start, &binding.range.end] {
                let at = edge.offset as usize;
                assert!(
                    at == 0
                        || at == whole.len()
                        || !(whole[at - 1].is_alphanumeric() && whole[at].is_alphanumeric()),
                    "{:?}",
                    scenes.shown()
                );
            }
        }
    }
}

// Nghiệm thu P-G63 ca 6: nối hai đoạn rồi tách ở chỗ khác trong một lượt lưu. Cảnh theo chữ sang đoạn mới, không
// chắc thì chờ gắn lại.
#[test]
fn joining_then_splitting_elsewhere_in_one_save_follows_the_text() {
    let full: Paragraphs<'_> = &[
        ("a", "1(Sáu nhìn bến sông.)1"),
        ("b", "2(Đò sang chậm.)2 3(Bà Tư ngồi chờ. Gió lên từ bến.)3"),
        ("z", "Hết."),
    ];
    let after: Paragraphs<'_> = &[
        ("a", "1(Sáu nhìn bến sông.)12(Đò sang chậm.)2 "),
        ("x", "3(Bà Tư ngồi chờ. Gió lên từ bến.)3"),
        ("z", "Hết."),
    ];
    walk(&[full, after, full]);
    walk(&[
        full,
        &[
            (
                "a",
                "1(Sáu nhìn bến sông.)12(Đò sang chậm.)2 3(Bà Tư ngồi chờ. ",
            ),
            ("x", "Gió lên từ bến.)3"),
            ("z", "Hết."),
        ],
        full,
    ]);
    walk(&[
        full,
        &[
            ("a", "1(Sáu nhìn "),
            (
                "x",
                "bến sông.)12(Đò sang chậm.)2 3(Bà Tư ngồi chờ. Gió lên từ bến.)3",
            ),
            ("z", "Hết."),
        ],
        full,
    ]);
}

// Nghiệm thu P-G63, duyệt vòng 1 (B1): cắt một đoạn của cảnh rồi dán thành đoạn mới ở chỗ khác, trong cùng một lượt
// lưu. Còn đoạn nào của cảnh thì cảnh ở lại đó (P-G36, Bất biến 1 và 2), dù phần bị cắt dài hơn phần còn lại.
#[test]
fn a_scene_stays_where_its_text_still_stands_when_a_paragraph_is_pasted_elsewhere() {
    let long = "Sáu ngồi chờ bên cửa, đèn leo lét, gió rít qua mái nhà dột.";
    let (first, last) = (format!("1({long}"), format!("{long})1"));
    // Cắt đoạn giữa, đoạn đầu, đoạn cuối; rồi cắt cả đoạn lẫn chỗ xuống đoạn.
    let cuts = [
        (
            vec![("a", "1(Trời mưa."), ("m", long), ("e", "Bà Tư đến.)1")],
            vec![("a", "1(Trời mưa."), ("m", ""), ("e", "Bà Tư đến.)1")],
        ),
        (
            vec![("a", "1(Trời mưa."), ("m", long), ("e", "Bà Tư đến.)1")],
            vec![("a", "1(Trời mưa."), ("e", "Bà Tư đến.)1")],
        ),
        (
            vec![("a", &*first), ("m", "Trời mưa."), ("e", "Bà Tư đến.)1")],
            vec![("a", "1("), ("m", "Trời mưa."), ("e", "Bà Tư đến.)1")],
        ),
        (
            vec![("a", "1(Trời mưa."), ("m", "Bà Tư đến."), ("e", &*last)],
            vec![("a", "1(Trời mưa."), ("m", "Bà Tư đến."), ("e", ")1")],
        ),
        (
            vec![("a", "1(Trời mưa."), ("m", "Bà Tư đến."), ("e", &*last)],
            vec![("a", "1(Trời mưa."), ("m", "Bà Tư đến.)1")],
        ),
    ];
    let around = [("b", "2(Hai người im lặng.)2"), ("z", "Hết.")];
    for (whole, left) in cuts {
        let full: Vec<_> = whole.into_iter().chain(around).collect();
        let after: Vec<_> = left.into_iter().chain(around).collect();
        // Dán ở đầu Chương, sau cảnh kế, ở cuối Chương.
        for at in [0, after.len() - 1, after.len()] {
            let mut after = after.clone();
            after.insert(at, ("n", long));
            let mut more = after.clone();
            more.push(("y", "Thêm."));
            // Lượt lưu sau không làm cảnh mất chỗ; hoàn tác thì cảnh về đủ chữ.
            walk(&[&full, &after, &more, &full]);
        }
    }
    // Dán ngay sau cảnh, khi cảnh còn nguyên đoạn cuối.
    follows(
        &[
            ("a", "1(Trời mưa."),
            ("m", long),
            ("e", "Bà Tư đến.)1"),
            ("z", "Hết."),
        ],
        &[
            ("a", "1(Trời mưa."),
            ("m", ""),
            ("e", "Bà Tư đến.)1"),
            ("n", long),
            ("z", "Hết."),
        ],
    );
}

// Như ca trên, khi cảnh chỉ có một đoạn: cắt các câu cuối, các câu đầu, các câu giữa.
#[test]
fn a_scene_stays_on_the_sentences_left_in_its_paragraph() {
    let long = "Sáu ngồi chờ bên cửa. Đèn leo lét. Gió rít qua mái.";
    for (before, after) in [
        (
            format!("1(Trời mưa suốt đêm. {long})1"),
            "1(Trời mưa suốt đêm.)1",
        ),
        (format!("1({long} Bà Tư đến.)1"), "1(Bà Tư đến.)1"),
        (
            format!("1(Trời mưa. {long} Bà Tư đến.)1"),
            "1(Trời mưa. Bà Tư đến.)1",
        ),
    ] {
        let full: Paragraphs<'_> = &[("a", &before), ("b", "2(Gió lên.)2"), ("z", "Hết.")];
        let scenes = [("a", after), ("b", "2(Gió lên.)2"), ("z", "Hết.")];
        for at in [0, 2, 3] {
            let mut after = scenes.to_vec();
            after.insert(at, ("n", long));
            walk(&[full, &after, full]);
        }
    }
}

// Hồi quy: cả cảnh được dán sang đoạn mới thì cảnh theo sang, không ở lại trên câu vừa viết vào đoạn cũ, kể cả khi
// câu đó trùng vài từ với cảnh.
#[test]
fn a_scene_leaves_a_paragraph_for_its_whole_text() {
    for written in ["Nắng lên rồi.", "Sáu về, đò vắng."] {
        for (full, moved) in [
            (
                vec![("a", "1(Sáu ngồi chờ đò suốt đêm.)1"), ("z", "Hết.")],
                "1(Sáu ngồi chờ đò suốt đêm.)1",
            ),
            (
                vec![
                    ("a", "1(Sáu ngồi chờ đò suốt đêm.)1 2(Bà Tư đến.)2"),
                    ("z", "Hết."),
                ],
                "1(Sáu ngồi chờ đò suốt đêm.)1",
            ),
        ] {
            let rest = full[0].1.replace(moved, written);
            follows(&full, &[("a", &rest), ("z", "Hết."), ("n", moved)]);
        }
    }
}

/// Dãy số giả ngẫu nhiên lặp lại được theo hạt giống (splitmix64).
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((mixed ^ (mixed >> 31)) % sides as u64) as usize
    }
}

/// Chữ cái riêng của chữ ngoài cảnh (0) và của từng cảnh: chữ nào cũng cho biết nó vốn của ai.
const LETTERS: [&str; 4] = ["mno", "abc", "deg", "hik"];

fn owner_of(letter: char) -> Option<usize> {
    LETTERS.iter().position(|own| own.contains(letter))
}

fn word(dice: &mut Dice, scene: usize) -> String {
    let own: Vec<_> = LETTERS[scene].chars().collect();
    (0..2 + dice.roll(2)).map(|_| own[dice.roll(3)]).collect()
}

fn sentence(dice: &mut Dice, scene: usize) -> String {
    let words: Vec<_> = (0..3 + dice.roll(4)).map(|_| word(dice, scene)).collect();
    format!("{}.", words.join(" "))
}

/// Ba cảnh trên vài đoạn: riêng đoạn, chung đoạn, qua nhiều đoạn, có chữ ngoài cảnh xen giữa.
fn layout(dice: &mut Dice) -> Vec<(String, String)> {
    let mut paragraphs = vec![String::new()];
    for scene in 1..=3 {
        if !paragraphs[paragraphs.len() - 1].is_empty() {
            if dice.roll(3) == 0 {
                paragraphs.last_mut().unwrap().push(' ');
            } else {
                paragraphs.push(String::new());
            }
        }
        if dice.roll(4) == 0 {
            let outside = sentence(dice, 0);
            *paragraphs.last_mut().unwrap() += &format!("{outside} ");
        }
        *paragraphs.last_mut().unwrap() += &format!("{scene}({}", sentence(dice, scene));
        for _ in 0..dice.roll(3) {
            let more = sentence(dice, scene);
            if dice.roll(2) == 0 {
                paragraphs.push(more);
            } else {
                *paragraphs.last_mut().unwrap() += &format!(" {more}");
            }
        }
        *paragraphs.last_mut().unwrap() += &format!("){scene}");
    }
    paragraphs.push(sentence(dice, 0));
    paragraphs
        .into_iter()
        .enumerate()
        .map(|(index, text)| (format!("p{index}"), text))
        .collect()
}

type Texts = Vec<(String, String)>;

fn cut_at(text: &str, at: usize) -> (String, String) {
    (
        text.chars().take(at).collect(),
        text.chars().skip(at).collect(),
    )
}

/// Các từ của một đoạn, theo khoảng Unicode scalar.
fn words_in(text: &str) -> Vec<Range<usize>> {
    let mut found: Vec<Range<usize>> = Vec::new();
    for (at, letter) in text.chars().enumerate() {
        if owner_of(letter).is_none() {
            continue;
        }
        match found.last_mut() {
            Some(word) if word.end == at => word.end = at + 1,
            _ => found.push(at..at + 1),
        }
    }
    found
}

/// Một thao tác như trong trình soạn: sửa một từ, viết thêm, bôi xóa, nối, chia đoạn. `None` khi không làm được gì.
fn operate(dice: &mut Dice, texts: &Texts, fresh: &mut usize) -> Option<(&'static str, Texts)> {
    let mut next = texts.clone();
    let at = dice.roll(next.len());
    let kind = dice.roll(6);
    let name = match kind {
        0 | 1 => {
            let words = words_in(&next[at].1);
            let word_at = words.get(dice.roll(words.len().max(1)))?.clone();
            let (head, rest) = cut_at(&next[at].1, word_at.start);
            let (old, tail) = cut_at(&rest, word_at.len());
            let new = word(dice, owner_of(old.chars().next()?)?);
            next[at].1 = if kind == 0 {
                format!("{head}{new}{tail}")
            } else {
                format!("{head}{old} {new}{tail}")
            };
            if kind == 0 { "reword" } else { "write" }
        }
        2 | 3 => {
            let last = (at + dice.roll(3)).min(next.len() - 1);
            let (starts, ends) = (word_starts(&next[at].1), word_starts(&next[last].1));
            let (from, to) = (starts[dice.roll(starts.len())], ends[dice.roll(ends.len())]);
            if last == at && from >= to {
                return None;
            }
            let joined = cut_at(&next[at].1, from).0 + &cut_at(&next[last].1, to).1;
            next[at].1 = joined;
            next.drain(at + 1..=last);
            "cut"
        }
        4 => {
            let below = (at + 1 < next.len()).then(|| next.remove(at + 1))?;
            next[at].1 += &below.1;
            "join"
        }
        _ => {
            let starts = word_starts(&next[at].1);
            let (head, tail) = cut_at(&next[at].1, starts[dice.roll(starts.len())]);
            *fresh += 1;
            let id = format!("n{fresh}");
            if head.is_empty() && !tail.is_empty() {
                // Enter ở đầu đoạn: câu văn giữ ID (Phần 2).
                next.insert(at, (id, head));
            } else {
                next[at].1 = head;
                next.insert(at + 1, (id, tail));
            }
            "split"
        }
    };
    Some((name, next))
}

/// Chạy một chuỗi; trả mô tả chỗ sai đầu tiên.
fn run_chain(seed: u64) -> Result<(), String> {
    let mut dice = Dice(seed);
    let full = layout(&mut dice);
    let full = as_marked(&full);
    let mut scenes = Scenes::new(&full);
    let mut history = vec![unmark(&full).0];
    let mut log = vec![format!("{full:?}")];
    let mut fresh = 0;
    let saves = 2 + dice.roll(4);
    for turn in 0.. {
        let undo_all = turn >= saves;
        if undo_all && history.len() == 1 {
            break;
        }
        let mut names = Vec::new();
        for _ in 0..1 + dice.roll(3) {
            if undo_all || dice.roll(4) == 0 {
                if history.len() > 1 {
                    history.pop();
                    names.push("undo");
                }
            } else if let Some((name, next)) =
                operate(&mut dice, history.last().unwrap(), &mut fresh)
            {
                history.push(next);
                names.push(name);
            }
        }
        if *history.last().unwrap() == scenes.texts {
            continue;
        }
        scenes.send(history.last().unwrap().clone()).unwrap();
        let shown = scenes.shown();
        log.push(format!("{names:?} -> {shown:?}"));
        let lost: Vec<_> = (1..=3)
            .filter(|&scene| scenes.binding(scene).attachment == Attachment::Lost)
            .collect();
        if scenes.tallies()[1..] != [lost.len() as i64; 2] {
            return Err(format!(
                "{seed}: open tasks do not match the lost scenes\n{}",
                log.join("\n")
            ));
        }
        for scene in (1..=3).filter(|scene| !lost.contains(scene)) {
            let held = scenes.binding(scene).boundary_excerpt.unwrap();
            let strange = held
                .chars()
                .filter_map(owner_of)
                .find(|&owner| owner != 0 && owner != scene && !lost.contains(&owner));
            if let Some(other) = strange {
                return Err(format!(
                    "{seed}: scene {scene} holds words of scene {other}\n{}",
                    log.join("\n")
                ));
            }
        }
    }
    if as_marked(&scenes.shown()) != full || scenes.open_issues() != 0 {
        return Err(format!(
            "{seed}: not back to the first ranges\n{}",
            log.join("\n")
        ));
    }
    Ok(())
}

#[track_caller]
fn run_chains(seeds: Range<u64>) {
    let failed: Vec<_> = seeds.filter_map(|seed| run_chain(seed).err()).collect();
    let shown: Vec<_> = failed.iter().take(5).map(String::as_str).collect();
    assert!(
        failed.is_empty(),
        "{} wrong chains, each starting with its seed:\n{}",
        failed.len(),
        shown.join("\n\n")
    );
}

// Nghiệm thu P-G63 ca 5: 500 chuỗi ngẫu nhiên, hạt giống cố định và in ra khi đỏ. Chia bốn để chạy song song.
#[test]
fn random_chains_never_mix_scenes_in_silence_1() {
    run_chains(0..125);
}

#[test]
fn random_chains_never_mix_scenes_in_silence_2() {
    run_chains(125..250);
}

#[test]
fn random_chains_never_mix_scenes_in_silence_3() {
    run_chains(250..375);
}

#[test]
fn random_chains_never_mix_scenes_in_silence_4() {
    run_chains(375..500);
}

// Chạy tay với hạt giống khác: LILIKAN_CHAINS=500..1500 cargo test … -- --ignored
#[test]
#[ignore = "other seeds, by hand"]
fn random_chains_with_other_seeds() {
    let seeds = std::env::var("LILIKAN_CHAINS").unwrap();
    let (from, to) = seeds.split_once("..").unwrap();
    run_chains(from.parse().unwrap()..to.parse().unwrap());
}
