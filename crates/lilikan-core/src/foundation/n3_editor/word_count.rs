//! Đếm tiếng của một bản văn đã lưu theo quy tắc đếm bản 1 (17 §6.6). Cùng quy tắc với
//! `app/src/lib/editor/word-count.ts`; hai bên chạy chung ca mẫu `word-count-cases.json`.
use serde_json::Value;
use unicode_general_category::{GeneralCategory as Category, get_general_category};
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

/// Tổng số tiếng của nội dung ProseMirror. Tiếng không nối qua khối chữ hay chỗ xuống dòng, nhưng nối qua
/// các nút chữ khác định dạng trong cùng dòng.
pub(in crate::foundation) fn count_content_words(content: &Value) -> i64 {
    let mut text = String::new();
    collect_text(content, &mut text);
    count_words(&text)
}

fn collect_text(node: &Value, text: &mut String) {
    if let Some(part) = node["text"].as_str() {
        text.push_str(part);
        return;
    }
    if let Some(children) = node["content"].as_array() {
        for child in children {
            collect_text(child, text);
        }
    }
    // Hết khối hoặc `hardBreak` là hết dòng.
    text.push('\n');
}

// Tiếng: chuỗi dài nhất gồm chữ cái, dấu kết hợp, chữ số và dấu nháy đơn giữa hai chữ cái, có ít nhất một
// chữ cái. Dấu nháy cần chữ cái ngay sau và chữ cái (có thể kèm dấu kết hợp) ngay trước.
fn count_words(text: &str) -> i64 {
    let mut chars = text.nfc().peekable();
    let (mut count, mut in_word, mut after_letter) = (0, false, false);
    while let Some(ch) = chars.next() {
        if is_letter(ch) {
            if !in_word {
                count += 1;
            }
            (in_word, after_letter) = (true, true);
        } else if is_combining_mark(ch) {
            // Dấu theo sau chữ cái không cắt tiếng và không đổi chữ cái đứng trước.
        } else if is_decimal_digit(ch)
            || (matches!(ch, '\'' | '\u{2019}')
                && after_letter
                && chars.peek().is_some_and(|&next| is_letter(next)))
        {
            after_letter = false;
        } else {
            (in_word, after_letter) = (false, false);
        }
    }
    count
}

fn is_letter(ch: char) -> bool {
    matches!(
        get_general_category(ch),
        Category::UppercaseLetter
            | Category::LowercaseLetter
            | Category::TitlecaseLetter
            | Category::ModifierLetter
            | Category::OtherLetter
    )
}

fn is_decimal_digit(ch: char) -> bool {
    get_general_category(ch) == Category::DecimalNumber
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    // Nghiệm thu P-G30 ca 1: số tiếng khớp bộ đếm của giao diện trên cùng ca mẫu.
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
            let count = |side: &str| count_words(case[side].as_str().unwrap());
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
            ("sông-nước, bến", 3),
            ("Tie\u{302}\u{301}ng Vie\u{323}\u{302}t", 2),
        ] {
            assert_eq!(count_words(text), count, "{text}");
        }
    }

    #[test]
    fn blocks_and_line_breaks_end_a_word_but_marks_do_not() {
        let content = json!({"type":"doc","content":[
            {"type":"paragraph","content":[
                {"type":"text","text":"Bến s"},
                {"type":"text","marks":[{"type":"bold"}],"text":"ông"},
                {"type":"hardBreak"},
                {"type":"text","text":"chiều"}
            ]},
            {"type":"paragraph"},
            {"type":"paragraph","content":[{"type":"text","text":"mưa"}]}
        ]});
        assert_eq!(count_content_words(&content), 4);
    }
}
