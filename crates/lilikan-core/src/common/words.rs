//! Đếm tiếng theo quy tắc đếm bản 1 (17 §6.6), một hàm cho mọi phần của lõi. Cùng quy tắc và cùng ca mẫu với
//! `app/src/lib/editor/word-count.ts`.
use unicode_general_category::{GeneralCategory as Category, get_general_category};
use unicode_normalization::UnicodeNormalization;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Class {
    Letter,
    Mark,
    Digit,
    Apostrophe,
    Other,
}

// Nhập tệp đếm cả bản thảo dài, nên ký tự ASCII không tra bảng Unicode.
fn class(character: char) -> Class {
    if character.is_ascii() {
        return match character {
            'a'..='z' | 'A'..='Z' => Class::Letter,
            '0'..='9' => Class::Digit,
            '\'' => Class::Apostrophe,
            _ => Class::Other,
        };
    }
    match get_general_category(character) {
        Category::UppercaseLetter
        | Category::LowercaseLetter
        | Category::TitlecaseLetter
        | Category::ModifierLetter
        | Category::OtherLetter => Class::Letter,
        Category::NonspacingMark | Category::SpacingMark | Category::EnclosingMark => Class::Mark,
        Category::DecimalNumber => Class::Digit,
        _ if character == '\u{2019}' => Class::Apostrophe,
        _ => Class::Other,
    }
}

/// Số tiếng của `text`, ở dạng Unicode nào cũng cho cùng kết quả. Tiếng là chuỗi dài nhất gồm chữ cái, dấu
/// kết hợp, chữ số và dấu nháy đơn giữa hai chữ cái, có ít nhất một chữ cái.
pub(crate) fn count_words(text: &str) -> u64 {
    let mut words = 0;
    let mut has_letter = false;
    // Vừa qua một chữ cái, có thể kèm dấu kết hợp.
    let mut after_letter = false;
    let mut characters = text.nfc().peekable();
    while let Some(character) = characters.next() {
        match class(character) {
            Class::Letter => (has_letter, after_letter) = (true, true),
            Class::Mark => {}
            Class::Digit => after_letter = false,
            Class::Apostrophe
                if after_letter
                    && characters
                        .peek()
                        .is_some_and(|next| class(*next) == Class::Letter) =>
            {
                after_letter = false;
            }
            Class::Apostrophe | Class::Other => {
                words += u64::from(has_letter);
                (has_letter, after_letter) = (false, false);
            }
        }
    }
    words + u64::from(has_letter)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    // Nghiệm thu P-C44 ca 6, P-G30 ca 1, P-G34 ca 1: khớp bộ đếm của giao diện trên cùng một tệp ca mẫu.
    #[test]
    fn matches_the_shared_counting_cases() {
        let shared: Value = serde_json::from_str(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../app/src/lib/editor/word-count-cases.json"
        )))
        .unwrap();
        assert_eq!(shared["rule_version"], 1);
        let cases = shared["cases"].as_array().unwrap();
        assert!(!cases.is_empty());
        for case in cases {
            // Ca mẫu ghi đổi ròng: cả văn bản sau trừ cả văn bản trước.
            let count = |side: &str| count_words(case[side].as_str().unwrap()) as i64;
            let net = case["added"].as_i64().unwrap() - case["removed"].as_i64().unwrap();
            assert_eq!(count("after") - count("before"), net, "{}", case["name"]);
        }
    }

    #[test]
    fn digits_quotes_and_marks_follow_the_rule() {
        for (text, count) in [
            ("", 0),
            ("2026 – 12/30", 0),
            ("Chương 9", 1),
            ("4K 2nd a1b", 3),
            ("O'Neil d’Artagnan", 2),
            ("'xin' chào'", 2),
            ("a1'b", 2),
            ("''a'' 'b", 2),
            ("Đêm ấy, gió về.", 4),
            ("sông-nước, bến", 3),
            ("Tie\u{302}\u{301}ng Vie\u{323}\u{302}t", 2),
        ] {
            assert_eq!(count_words(text), count, "{text}");
        }
    }
}
