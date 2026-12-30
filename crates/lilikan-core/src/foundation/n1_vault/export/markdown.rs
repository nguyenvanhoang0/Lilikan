//! Biểu diễn Markdown của cây editor v0 theo bảng đã chốt ở P-A19.

use serde::Deserialize;
use serde_json::Value;
use unicode_general_category::{GeneralCategory, get_general_category};

use crate::common::error::AppError;

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
enum Block {
    Paragraph {
        #[serde(default)]
        content: Vec<Inline>,
    },
    Heading {
        attrs: HeadingLevel,
        #[serde(default)]
        content: Vec<Inline>,
    },
    SceneBreak,
}

#[derive(Deserialize)]
struct HeadingLevel {
    level: u8,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
enum Inline {
    Text {
        text: String,
        #[serde(default)]
        marks: Vec<Mark>,
    },
    HardBreak,
}

#[derive(Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "camelCase")]
enum Mark {
    Bold,
    Italic,
}

pub(in crate::foundation::n1_vault) fn to_markdown(
    title: &str,
    mut content: Value,
) -> Result<String, AppError> {
    let blocks: Vec<Block> = serde_json::from_value(
        content
            .as_object_mut()
            .filter(|root| root.get("type").and_then(Value::as_str) == Some("doc"))
            .and_then(|root| root.remove("content"))
            .ok_or_else(|| {
                AppError::new("input.invalid").with_detail("Expected a document tree")
            })?,
    )
    .map_err(|error| AppError::new("input.invalid").with_detail(error.to_string()))?;

    let mut output = String::from("# ");
    escape(
        &title.replace(['\r', '\n'], " "),
        &mut output,
        &mut true,
        true,
    );
    for block in blocks {
        output.push_str("\n\n");
        match block {
            Block::Paragraph { content } => append_inline(&content, &mut output, false),
            Block::Heading { attrs, content } => {
                match attrs.level {
                    2 => output.push_str("## "),
                    3 => output.push_str("### "),
                    _ => {
                        return Err(AppError::new("input.invalid")
                            .with_detail("Unsupported Markdown heading level"));
                    }
                }
                append_inline(&content, &mut output, true);
            }
            Block::SceneBreak => output.push_str("* * *"),
        }
    }
    output.truncate(output.trim_end_matches('\n').len());
    output.push('\n');
    Ok(output)
}

fn append_inline(content: &[Inline], output: &mut String, heading: bool) {
    let mut lines = content
        .split(|node| matches!(node, Inline::HardBreak))
        .peekable();
    while let Some(line) = lines.next() {
        append_line(line, output, heading);
        if let Some(next) = lines.peek() {
            // Dấu xuống dòng Markdown chỉ có nghĩa giữa hai dòng có nội dung trong đoạn.
            if heading || line.is_empty() || next.is_empty() {
                output.push_str("<br>");
            } else {
                output.push_str("\\\n");
            }
        }
    }
    if !heading && matches!(content, [Inline::HardBreak]) {
        // Một thẻ đứng riêng sẽ thành khối HTML thay vì một đoạn chứa ngắt dòng.
        output.push_str("<!---->");
    }
}

fn append_line(line: &[Inline], output: &mut String, heading: bool) {
    let mut runs: Vec<(&str, String)> = Vec::new();
    for node in line {
        let Inline::Text { text, marks } = node else {
            continue;
        };
        let delimiter = mark_delimiter(marks);
        // Cùng dấu trên các nút kề tạo một cặp phân cách duy nhất.
        if let Some((previous, joined)) = runs.last_mut()
            && *previous == delimiter
        {
            joined.push_str(text);
        } else {
            runs.push((delimiter, text.clone()));
        }
    }

    let last_text = runs
        .iter()
        .rposition(|(_, text)| !text.trim_matches([' ', '\t']).is_empty());
    let mut line_start = true;
    let mut previous_edge = None;
    for (index, (delimiter, text)) in runs.into_iter().enumerate() {
        let text = text.replace("\r\n", "\n").replace('\r', "\n");
        let marked = !delimiter.is_empty();
        if let (Some(previous), Some(first)) = (previous_edge, text.chars().next())
            && needs_mark_separator(previous, (first, marked))
        {
            // Chú thích rỗng tách dấu nhấn mà không chèn ký tự văn bản.
            output.push_str("<!---->");
        }
        previous_edge = text.chars().next_back().map(|last| (last, marked));

        // CommonMark coi thụt đầu dòng là cú pháp và có thể bỏ khoảng trắng ở biên.
        let core = if line_start {
            text.trim_start_matches([' ', '\t'])
        } else {
            &text
        };
        append_whitespace(&text[..text.len() - core.len()], output);
        let body = if last_text.is_some_and(|last| index >= last) {
            core.trim_end_matches([' ', '\t'])
        } else {
            core
        };
        append_text(body, delimiter, output, &mut line_start, heading);
        append_whitespace(&core[body.len()..], output);
    }
}

fn append_whitespace(text: &str, output: &mut String) {
    for character in text.chars() {
        output.push_str(if character == '\t' { "&#9;" } else { "&#32;" });
    }
}

fn needs_mark_separator(previous: (char, bool), next: (char, bool)) -> bool {
    let (last, was_marked) = previous;
    let (first, is_marked) = next;
    if last.is_whitespace() || first.is_whitespace() {
        return false;
    }
    match (was_marked, is_marked) {
        (true, true) => true,
        (true, false) => needs_punctuation_separator(last, first),
        (false, true) => needs_punctuation_separator(first, last),
        (false, false) => false,
    }
}

fn needs_punctuation_separator(inside: char, outside: char) -> bool {
    // Bộ đọc Python cũ dùng dấu câu. CommonMark 0.31.2 tính cả ký hiệu Unicode.
    // Giữ dấu tách nếu một trong hai bộ đọc cần nó ở cạnh mở hoặc đóng.
    let inside_punctuation = commonmark_punctuation(inside);
    let outside_punctuation = commonmark_punctuation(outside);
    let legacy = inside_punctuation && !outside_punctuation;
    let current = (inside_punctuation || unicode_symbol(inside))
        && !(outside_punctuation || unicode_symbol(outside));
    legacy || current
}

pub(in crate::foundation::n1_vault) fn unicode_symbol(character: char) -> bool {
    matches!(
        get_general_category(character),
        GeneralCategory::CurrencySymbol
            | GeneralCategory::ModifierSymbol
            | GeneralCategory::MathSymbol
            | GeneralCategory::OtherSymbol
    )
}

pub(in crate::foundation::n1_vault) fn commonmark_punctuation(character: char) -> bool {
    character.is_ascii_punctuation()
        || matches!(
            get_general_category(character),
            GeneralCategory::ConnectorPunctuation
                | GeneralCategory::DashPunctuation
                | GeneralCategory::OpenPunctuation
                | GeneralCategory::ClosePunctuation
                | GeneralCategory::InitialPunctuation
                | GeneralCategory::FinalPunctuation
                | GeneralCategory::OtherPunctuation
        )
}

fn mark_delimiter(marks: &[Mark]) -> &'static str {
    match (marks.contains(&Mark::Bold), marks.contains(&Mark::Italic)) {
        (true, true) => "***",
        (true, false) => "**",
        (false, true) => "*",
        (false, false) => "",
    }
}

fn append_text(
    text: &str,
    delimiter: &str,
    output: &mut String,
    line_start: &mut bool,
    heading: bool,
) {
    if delimiter.is_empty() {
        escape(text, output, line_start, heading);
        return;
    }
    // Dấu mở/đóng sát chữ để CommonMark nhận ra span có định dạng.
    let trimmed = text.trim_start();
    let core = trimmed.trim_end();
    let start = text.len() - trimmed.len();
    escape(&text[..start], output, line_start, heading);
    if !core.is_empty() {
        output.push_str(delimiter);
        escape(core, output, line_start, heading);
        output.push_str(delimiter);
    }
    escape(&trimmed[core.len()..], output, line_start, heading);
}

fn escape(text: &str, output: &mut String, line_start: &mut bool, heading: bool) {
    let mut list_marker = None;
    for (offset, character) in text.char_indices() {
        let rest = &text[offset..];
        if *line_start && character.is_ascii_digit() {
            let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
            if digits <= 9 {
                let after_digits = &rest.as_bytes()[digits..];
                if matches!(after_digits.first(), Some(b'.' | b')'))
                    && after_digits.get(1).is_none_or(u8::is_ascii_whitespace)
                {
                    list_marker = Some(offset + digits);
                }
            }
        }
        let closing_heading = heading
            && character == '#'
            && rest
                .trim_end_matches([' ', '\t'])
                .bytes()
                .all(|byte| byte == b'#');
        if matches!(character, '\\' | '*' | '_' | '[' | ']' | '<' | '>' | '`')
            || (*line_start && matches!(character, '#' | '-' | '+'))
            || (*line_start && character == '=' && rest.trim_end().bytes().all(|byte| byte == b'='))
            || (*line_start && rest.starts_with("~~~"))
            || list_marker == Some(offset)
            || closing_heading
            || (character == '&' && starts_entity(rest))
        {
            output.push('\\');
        }
        output.push(character);
        if character == '\n' {
            *line_start = true;
        } else if !matches!(character, ' ' | '\t') {
            *line_start = false;
        }
    }
}

fn starts_entity(rest: &str) -> bool {
    let body = rest[1..].strip_prefix('#').unwrap_or(&rest[1..]);
    let name_len = body.bytes().take_while(u8::is_ascii_alphanumeric).count();
    name_len > 0 && body.as_bytes().get(name_len) == Some(&b';')
}

#[cfg(test)]
mod tests {
    use std::{fs, path::Path};

    use serde_json::json;

    use super::super::test_support::{doc, expected, paragraph, plain, scene, text, unicode};
    use super::*;

    fn escaped() -> Value {
        doc(vec![
            paragraph("one", vec![text("2*3 = 6_ #1 - a")]),
            paragraph(
                "two",
                vec![
                    text("# đầu"),
                    json!({"type": "hardBreak"}),
                    text("1. mục \\ [] <> ` 👩‍💻"),
                ],
            ),
        ])
    }

    fn assert_markdown(case: &str, content: Value) {
        let actual = to_markdown("Ra khơi", content).unwrap();
        assert_eq!(actual.as_bytes(), expected(case).as_bytes());
        if let Some(output) = std::env::var_os("LILIKAN_EXPORT_TEST_FIXTURES") {
            fs::write(Path::new(&output).join(case), actual).unwrap();
        }
    }

    // Nghiệm thu P-A19, ca 1: tiêu đề và đoạn, đúng một LF cuối.
    #[test]
    fn exports_plain_paragraph_as_utf8() {
        assert_markdown("plain", plain());
    }

    // Nghiệm thu P-A19, ca 2: đậm, nghiêng và cả hai.
    #[test]
    fn exports_all_supported_marks() {
        assert_markdown(
            "marks",
            doc(vec![paragraph(
                "one",
                vec![
                    json!({"type": "text", "text": "Ren", "marks": [{"type": "bold"}]}),
                    text(" trả "),
                    json!({"type": "text", "text": "kiếm", "marks": [{"type": "italic"}]}),
                    text(" "),
                    json!({"type": "text", "text": "thành", "marks": [{"type": "italic"}, {"type": "bold"}]}),
                ],
            )]),
        );
    }

    // Nghiệm thu P-A19, ca 2: các dấu sát nhau và sát dấu câu vẫn giữ đúng chữ.
    #[test]
    fn keeps_text_and_marks_at_inline_boundaries() {
        assert_markdown(
            "marks_adjacent",
            doc(vec![
                paragraph(
                    "one",
                    vec![
                        text("A"),
                        json!({"type": "text", "text": "B", "marks": [{"type": "italic"}]}),
                        json!({"type": "text", "text": "C", "marks": [{"type": "bold"}, {"type": "italic"}]}),
                        json!({"type": "text", "text": "D", "marks": [{"type": "bold"}]}),
                    ],
                ),
                paragraph(
                    "two",
                    vec![
                        text("x"),
                        json!({"type": "text", "text": "(b)", "marks": [{"type": "bold"}]}),
                        text("z"),
                    ],
                ),
            ]),
        );
    }

    // Nghiệm thu P-A19, ca 3: xuống dòng chủ ý ở trong đoạn.
    #[test]
    fn exports_hard_break_inside_paragraph() {
        assert_markdown(
            "break",
            doc(vec![paragraph(
                "one",
                vec![
                    text("dòng một"),
                    json!({"type": "hardBreak"}),
                    text("dòng hai"),
                ],
            )]),
        );
    }

    // Nghiệm thu P-A19, ca 4: dấu phân cảnh cách đoạn bằng dòng trống.
    #[test]
    fn exports_scene_break() {
        assert_markdown("scene", scene());
    }

    // Nghiệm thu P-A19, ca 5: đề mục hai cấp.
    #[test]
    fn exports_both_heading_levels() {
        assert_markdown(
            "heading",
            doc(vec![
                json!({"type": "heading", "attrs": {"id": "a", "level": 2}, "content": [text("Cảnh đầu")]}),
                json!({"type": "heading", "attrs": {"id": "b", "level": 3}, "content": [text("Cảnh sau")]}),
            ]),
        );
    }

    // Nghiệm thu P-A19, ca 6: ký tự Markdown, đầu dòng và ký tự ngoài BMP.
    #[test]
    fn escapes_source_punctuation_for_commonmark() {
        assert_markdown("escape", escaped());
    }

    // Nghiệm thu P-A19, ca 7: giữ nguyên byte Unicode.
    #[test]
    fn preserves_both_unicode_forms_in_one_file() {
        assert_markdown("unicode", unicode());
    }
}
