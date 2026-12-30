//! Đếm tiếng theo quy tắc đếm bản 1 (17 §6.6), cùng ca mẫu với `app/src/lib/editor/word-count.ts`.

use unicode_general_category::{GeneralCategory as Category, get_general_category};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Class {
    Letter,
    Mark,
    Digit,
    Apostrophe,
    Other,
}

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
        _ if character == '’' => Class::Apostrophe,
        _ => Class::Other,
    }
}

/// Số tiếng của `text` (đã ở dạng NFC). Chuỗi chỉ gồm số không phải tiếng; dấu nháy
/// đơn giữa hai chữ cái không tách tiếng.
pub(super) fn count_words(text: &str) -> u64 {
    let mut words = 0;
    let mut has_letter = false;
    // Vừa qua một chữ cái, có thể kèm dấu kết hợp.
    let mut after_letter = false;
    let mut characters = text.chars().peekable();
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

    // Nghiệm thu P-G34, ca 1: số tiếng của Chương theo đúng quy tắc đếm của editor.
    #[test]
    fn matches_the_editor_cases() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../app/src/lib/editor/word-count-cases.json"
        )))
        .unwrap();
        assert_eq!(cases["rule_version"], 1);
        for case in cases["cases"].as_array().unwrap() {
            // Ca nào bắt đầu từ văn bản rỗng thì số tiếng thêm là số tiếng của cả văn bản.
            if case["before"] == "" {
                let after: String = unicode_normalization::UnicodeNormalization::nfc(
                    case["after"].as_str().unwrap(),
                )
                .collect();
                assert_eq!(
                    count_words(&after),
                    case["added"].as_u64().unwrap(),
                    "{}",
                    case["name"]
                );
            }
        }
        assert_eq!(count_words("Đêm ấy, gió về."), 4);
        assert_eq!(count_words("''a'' 'b"), 2);
    }
}
