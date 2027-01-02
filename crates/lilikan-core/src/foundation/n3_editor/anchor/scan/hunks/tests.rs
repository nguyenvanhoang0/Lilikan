use super::{Hunk, WordIndex, hunks, shared_words, word_chars};

fn chars(text: &str) -> Vec<char> {
    text.chars().collect()
}

/// Mỗi khúc khác nhau dưới dạng (chữ cũ, chữ mới).
fn changes(old: &str, new: &str) -> Vec<(String, String)> {
    let (old, new) = (chars(old), chars(new));
    hunks(&old, &new)
        .into_iter()
        .map(|hunk| {
            (
                old[hunk.old].iter().collect(),
                new[hunk.new].iter().collect(),
            )
        })
        .collect()
}

// Nghiệm thu P-G36: hai chỗ sửa xa nhau trong một lượt lưu là hai khúc, phần giữa giữ nguyên.
#[test]
fn separate_edits_stay_separate() {
    assert_eq!(
        changes(
            "Sáu nhìn bến. Gió lên. Sáu cười.",
            "Bảy nhìn bến. Gió lên. Bảy cười."
        ),
        [("Sáu".into(), "Bảy".into()), ("Sáu".into(), "Bảy".into())]
    );
    assert_eq!(changes("Sáu cười.", "Sáu cười."), []);
    assert_eq!(changes("", "Sáu"), [(String::new(), "Sáu".into())]);
}

// Duyệt vòng 2 #1462, B1': từ được sửa không chung khúc với dấu câu hay chỗ xuống đoạn cạnh nó.
#[test]
fn an_edited_word_is_a_hunk_of_its_own() {
    let pairs = |found: &[(&str, &str)]| -> Vec<(String, String)> {
        let owned = |&(old, new): &(&str, &str)| (old.to_owned(), new.to_owned());
        found.iter().map(owned).collect()
    };
    for (old, new, expected) in [
        (
            "bến, bà Tư",
            "bến.\nBà Tư",
            &[(", ", ".\n"), ("b", "B")][..],
        ),
        ("bến, bà Tư", "bến.\nCô Tư", &[(", ", ".\n"), ("bà", "Cô")]),
        // Từ chỉ khác hoa thường ghép trước, dù hai bên khác số từ.
        ("đi, bà Tư", "đi xa. Bà Tư", &[(", ", " xa. "), ("b", "B")]),
        // Khác số từ: các từ chung một khúc, chỗ xuống đoạn vẫn đứng riêng.
        ("bà Tư", "\nMấy cô Tư", &[("", "\n"), ("bà", "Mấy cô")]),
    ] {
        assert_eq!(changes(old, new), pairs(expected), "{old:?} → {new:?}");
    }
}

// Nghiệm thu P-G63 ca 4: hai từ chỉ chung chữ cái đầu hay cuối là hai từ khác nhau; chữ dính thêm vào một từ,
// hay bỏ bớt của một từ, vẫn so tới từng chữ cái.
#[test]
fn words_sharing_letters_are_not_split() {
    for (old, new, expected) in [
        (
            "suốt đêm.\nBà Tư đến ngồi",
            "suốt đến ngồi",
            &[("đêm.\nBà Tư ", "")][..],
        ),
        ("suốt đêm đen", "suốt đò", &[("đêm đen", "đò")]),
        ("nhìn bến xa", "nhìn bế xa", &[("n", "")]),
        (
            "nhau. Chợ vắng",
            "aiChợ vắng",
            &[("nhau", "ai"), (". ", "")],
        ),
    ] {
        let expected: Vec<_> = expected
            .iter()
            .map(|&(old, new)| (old.to_owned(), new.to_owned()))
            .collect();
        assert_eq!(changes(old, new), expected, "{old:?} → {new:?}");
    }
}

// Ghép phần giống và phần mới của các khúc phải ra đúng bản mới, ở mọi cặp ngắn sinh ngẫu nhiên.
#[test]
fn hunks_rebuild_the_new_text() {
    let mut seed = 7u64;
    let mut next = |below: u64| {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        (seed >> 33) % below
    };
    for _ in 0..3000 {
        let mut text = || -> Vec<char> {
            (0..next(24))
                .map(|_| ['a', 'b', ' ', '.', '\n'][next(5) as usize])
                .collect()
        };
        let (old, new) = (text(), text());
        let mut rebuilt: Vec<char> = Vec::new();
        let mut from = 0;
        for Hunk { old: a, new: b } in hunks(&old, &new) {
            assert!(from <= a.start && !(a.is_empty() && b.is_empty()));
            rebuilt.extend(&old[from..a.start]);
            assert_eq!(rebuilt.len(), b.start);
            rebuilt.extend(&new[b]);
            from = a.end;
        }
        rebuilt.extend(&old[from..]);
        assert_eq!(rebuilt, new, "{old:?}");
    }
}

// P-G63, duyệt vòng 1 (B2): tra theo từ không bỏ sót khúc nào mà so từng khúc thì thấy, và không trả mọi khúc.
#[test]
fn the_word_index_finds_every_text_that_shares_enough() {
    let texts = [
        "Đò sang sông chậm.",
        "Sáu nhìn bến, đò sang sông.",
        "Sáu nhìn đò, Sáu nhìn bến.",
        "Nắng lên.",
        "",
    ]
    .map(chars);
    let mut index = WordIndex::default();
    for (at, text) in texts.iter().enumerate() {
        index.add(at, text);
    }
    for asked in &texts {
        let all = word_chars(asked);
        for spare in 0..all {
            let found = index.missing_at_most(asked, spare);
            for (at, text) in texts.iter().enumerate() {
                let is_close = all - shared_words(asked, text) <= spare;
                assert!(!is_close || found.contains(&at), "{spare}: {at}");
            }
        }
    }
    assert_eq!(index.missing_at_most(&chars("Nắng sang"), 0), [3].into());
}
