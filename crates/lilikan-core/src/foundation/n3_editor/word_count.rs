//! Đếm tiếng của một bản văn đã lưu, theo quy tắc chung ở `common/words.rs`.
use serde_json::Value;

use crate::common::words::count_words;

/// Tổng số tiếng của nội dung ProseMirror. Tiếng không nối qua khối chữ hay chỗ xuống dòng, nhưng nối qua
/// các nút chữ khác định dạng trong cùng dòng.
pub(in crate::foundation) fn count_content_words(content: &Value) -> i64 {
    let mut text = String::new();
    collect_text(content, &mut text);
    count_words(&text) as i64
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

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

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
