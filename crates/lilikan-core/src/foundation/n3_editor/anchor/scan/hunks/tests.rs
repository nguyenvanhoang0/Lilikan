use super::{Hunk, hunks};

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
