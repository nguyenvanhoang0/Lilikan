//! Biểu diễn Markdown của cây editor v0 theo bảng đã chốt ở P-A19.

use serde::Deserialize;
use serde_json::Value;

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

pub(super) fn to_markdown(title: &str, mut content: Value) -> Result<String, AppError> {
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
            Block::Paragraph { content } => append_inline(content, &mut output, false),
            Block::Heading { attrs, content } => {
                match attrs.level {
                    2 => output.push_str("## "),
                    3 => output.push_str("### "),
                    _ => {
                        return Err(AppError::new("input.invalid")
                            .with_detail("Unsupported Markdown heading level"));
                    }
                }
                append_inline(content, &mut output, true);
            }
            Block::SceneBreak => output.push_str("* * *"),
        }
    }
    output.truncate(output.trim_end_matches('\n').len());
    output.push('\n');
    Ok(output)
}

fn append_inline(content: Vec<Inline>, output: &mut String, heading: bool) {
    let mut line_start = true;
    let mut previous_edge = None;
    let mut content = content.into_iter().peekable();
    while let Some(node) = content.next() {
        match node {
            Inline::HardBreak => {
                output.push_str("\\\n");
                line_start = true;
                previous_edge = None;
            }
            Inline::Text { mut text, marks } => {
                let delimiter = mark_delimiter(&marks);
                // Cùng dấu trên các nút kề tạo một cặp phân cách duy nhất.
                while content.peek().is_some_and(|next| match next {
                    Inline::Text { marks, .. } => mark_delimiter(marks) == delimiter,
                    Inline::HardBreak => false,
                }) {
                    if let Some(Inline::Text { text: next, .. }) = content.next() {
                        text.push_str(&next);
                    }
                }
                let text = text.replace("\r\n", "\n").replace('\r', "\n");
                let marked = !delimiter.is_empty();
                if let (Some(previous), Some(first)) = (previous_edge, text.chars().next())
                    && needs_mark_separator(previous, (first, marked))
                {
                    // CommonMark gộp sao kề nhau và dùng dấu câu để xét cạnh mở/đóng.
                    // Chú thích rỗng tách cặp dấu mà không chèn chữ hay khoảng trắng.
                    output.push_str("<!---->");
                }
                append_text(&text, delimiter, output, &mut line_start, heading);
                previous_edge = text.chars().next_back().map(|last| (last, marked));
            }
        }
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
        (true, false) => !last.is_alphanumeric() && first.is_alphanumeric(),
        (false, true) => last.is_alphanumeric() && !first.is_alphanumeric(),
        (false, false) => false,
    }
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
