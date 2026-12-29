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
