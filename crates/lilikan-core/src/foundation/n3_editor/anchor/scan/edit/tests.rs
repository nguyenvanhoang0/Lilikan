use super::*;

fn place(before: &str, old: usize, excerpt: &str, after: &str) -> Result<usize, AnchorProblem> {
    let excerpt: Vec<_> = excerpt.chars().collect();
    let edit = ParagraphEdit::new(before, after);
    assert!(
        edit.holds(old, &excerpt),
        "the anchor must hold in {before}"
    );
    edit.place(old, &excerpt).map(|spot| spot.start)
}

// Phiếu P-A79, Bất biến 1: hai phần giống tính riêng, dài nhất có thể.
#[test]
fn finds_the_longest_common_ends() {
    let edit = ParagraphEdit::new(
        "Sáu nhìn bến. Sáu nhìn trời.",
        "Sáu thở dài. Sáu nhìn trời.",
    );
    assert_eq!(edit.prefix, "Sáu ".chars().count());
    assert_eq!(edit.suffix, ". Sáu nhìn trời.".chars().count());
}

// Phiếu P-A79, Bất biến 5: trong vùng đã sửa, dời khi còn trọn một từ liền kề.
#[test]
fn moves_inside_the_edit_only_with_a_whole_adjacent_word() {
    let before = "Sáu đi. Rồi Sáu về nhà. Sáu ngủ.";
    for (after, expected) in [
        ("Sáu đi. Thế là Sáu về quê. Sáu ngủ.", Ok(15)),
        // «về» chỉ còn là đầu của một từ khác, «Rồi» đã mất.
        (
            "Sáu đi. Thế là Sáu vềnh lên. Sáu ngủ.",
            Err(AnchorProblem::Ambiguous),
        ),
        // Dấu câu giữa neo và từ phải giống.
        (
            "Sáu đi. Thế là Sáu, về quê. Sáu ngủ.",
            Err(AnchorProblem::Ambiguous),
        ),
        // Hai chỗ mới cùng điểm.
        (
            "Sáu đi. Giá mà Sáu về, mà Sáu về; nha. Sáu ngủ.",
            Err(AnchorProblem::Ambiguous),
        ),
        // Chữ trích chỉ còn ở ngoài vùng đã sửa.
        (
            "Sáu đi. Thế là Tư về quê. Sáu ngủ.",
            Err(AnchorProblem::Lost),
        ),
    ] {
        assert_eq!(place(before, 12, "Sáu", after), expected, "{after}");
    }
}

// Phiếu P-A79, Bất biến 5: bằng điểm thì giữ chỗ cũ nếu nó nằm trong số đó.
#[test]
fn keeps_the_old_place_when_it_ties_inside_the_edit() {
    assert_eq!(place("a cd b cd c", 2, "cd", "x cd y cd z"), Ok(2));
}

// Phiếu P-A79, Bất biến 5: neo giữa một từ lấy phần còn lại của từ đó, kể cả dấu rời của NFD.
#[test]
fn the_rest_of_a_split_word_counts_as_the_adjacent_word() {
    let before = "1 cd. abcdef 2 cd 3";
    assert_eq!(
        place(before, 8, "cd", "4 cd. xabcdgh 5 cd 6"),
        Err(AnchorProblem::Ambiguous)
    );
    assert_eq!(place(before, 8, "cd", "4 cd. ghcdef 5 cd 6"), Ok(8));
    assert_eq!(place(before, 8, "cd", "4 cd. ghi cdef 5 cd 6"), Ok(10));

    let word = |text: &str| text.chars().collect::<Vec<_>>();
    assert!(same_first_word(
        &word(", ve\u{302}\u{300} nhà"),
        &word(", ve\u{302}\u{300}. Xa")
    ));
    assert!(!same_first_word(&word(" ve"), &word(" ve\u{302}\u{300}")));
    assert!(!same_first_word(&word("…"), &word("…")));
}

// Phiếu P-A79, Bất biến 6: chữ trích có một chỗ ở cả hai bản thì dời như trước, không đòi từ liền kề.
#[test]
fn a_unique_excerpt_moves_without_context() {
    assert_eq!(place("A cd B", 2, "cd", "xyz-cd-t"), Ok(4));
}

// Phiếu P-A79: phép so dừng sớm và phép so theo khối phải ra đúng điểm đếm từng chữ.
#[test]
fn fast_comparisons_match_the_plain_count() {
    let mut seed = 7_u64;
    let mut next = |bound: usize| {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        (seed >> 33) as usize % bound
    };
    let mut long_runs = 0;
    for _ in 0..400 {
        let mut before: Vec<char> = "Sáu. ".repeat(20).chars().collect();
        for _ in 0..next(3) {
            let at = next(before.len());
            before[at] = 'x';
        }
        let mut after = before.clone();
        let at = next(after.len());
        after.splice(at..at, "Sáu ơi, ".chars().take(next(9)));
        let text = |chars: &[char]| chars.iter().collect::<String>();
        let edit = ParagraphEdit::new(&text(&before), &text(&after));
        let (old, new) = (next(before.len() - 3), next(after.len() - 3));
        let left = (0..old.min(new))
            .take_while(|i| before[old - 1 - i] == after[new - 1 - i])
            .count();
        let right = before[old + 3..]
            .iter()
            .zip(&after[new + 3..])
            .take_while(|(a, b)| a == b)
            .count();
        let score = left + right;
        long_runs += usize::from(left >= CHUNK && right >= CHUNK);
        assert_eq!(edit.spot(old, new, 3).score, score);
        assert!(edit.reaches(old, new, 3, score));
        assert!(!edit.reaches(old, new, 3, score + 1));
    }
    assert!(
        long_runs > 0,
        "no case exercised chunked runs on both sides"
    );
}

// Phiếu P-G03, Bất biến 1: chữ phải do lượt lưu này đưa về đúng vị trí cũ.
#[test]
fn text_returns_only_through_the_edit_at_its_old_place() {
    let sau: Vec<_> = "Sáu".chars().collect();
    for (before, after, start, expected) in [
        ("Ông Tám đến", "Ông Sáu đến", 4, true),
        ("", "Ông Sáu đến", 4, true),
        ("Ông ", "Ông Sáu", 4, true),
        ("Ông Sáu đến", "Ông Sáu đến rồi", 4, false),
        ("Bà gọi Sáu.", "Sáu.", 0, false),
        ("Bà gọi Sáu.", "Sáu!", 0, true),
        ("Ông Tám đến", "Ông Sáu đến", 5, false),
        ("Ông Tám", "Ông Sá", 4, false),
        ("Ông Tám", "Ông", 4, false),
    ] {
        let edit = ParagraphEdit::new(before, after);
        assert_eq!(
            edit.brings_back(start, &sau),
            expected,
            "{before} → {after}"
        );
    }
}

// Phiếu P-G03, Bất biến 1: Hoàn tác đưa về mọi neo mất vì sửa chạm vào tên, trừ khi một tên lặp đã
// nằm sẵn ở chỗ đó. Tên còn nguyên mà N3 báo mơ hồ, và chữ bị dời tới, thì không gắn.
#[test]
fn an_undo_returns_and_shifted_text_does_not() {
    let mut seed = 11_u64;
    let mut next = |bound: usize| {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        (seed >> 33) as usize % bound
    };
    let text = |chars: &[char]| chars.iter().collect::<String>();
    let sau: Vec<_> = "Sáu".chars().collect();
    let words = ["Sáu ", "Sáu, ", "Tám ", "gọi ", "Sá", "u "];
    let (mut undone, mut shifted) = (0, 0);
    for _ in 0..3_000 {
        let original: Vec<char> = (0..8).flat_map(|_| words[next(6)].chars()).collect();
        let places: Vec<_> = occurrences(&original, 0..original.len(), &sau).collect();
        if places.is_empty() {
            continue;
        }
        let old = places[next(places.len())];
        let from = (old + next(3)).saturating_sub(next(6));
        let to = (old + 1 + next(8)).clamp(from, original.len());
        let mut changed = original.clone();
        changed.splice(from..to, words[next(6)].chars());
        let edit = ParagraphEdit::new(&text(&original), &text(&changed));
        if edit.place(old, &sau).is_ok() {
            continue;
        }
        let was_touched = old + edit.suffix < original.len();
        let is_taken = changed
            .get(old..)
            .is_some_and(|rest| rest.starts_with(&sau));
        let returns = was_touched && !is_taken;
        undone += usize::from(returns);
        let edit = ParagraphEdit::new(&text(&changed), &text(&original));
        assert_eq!(edit.brings_back(old, &sau), returns, "{changed:?}");

        // Lượt kế chỉ xóa từ trước chỗ cũ: chữ hiện ra ở đó đều là chữ dời tới.
        let from = next(old.min(changed.len()) + 1);
        let to = from + next(changed.len() - from + 1);
        let mut later = changed.clone();
        later.drain(from..to);
        let is_there = later.get(old..).is_some_and(|rest| rest.starts_with(&sau));
        if from < to && is_there {
            shifted += 1;
            let edit = ParagraphEdit::new(&text(&changed), &text(&later));
            assert!(!edit.brings_back(old, &sau), "{changed:?} → {later:?}");
        }
    }
    assert!(undone > 2_000 && shifted > 50, "{undone}, {shifted}");
}
