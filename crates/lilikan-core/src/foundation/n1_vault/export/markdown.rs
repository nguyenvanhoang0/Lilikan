//! Biểu diễn Markdown của cây editor v0 theo bảng đã chốt ở P-A19. Dấu bọc từ ngoài vào: liên kết,
//! gạch chân, gạch ngang, đậm, nghiêng (phiếu P-F07).

use serde_json::Value;
use unicode_general_category::{GeneralCategory, get_general_category};

use super::tree::{Block, Inline, Marks, read_blocks};
use crate::common::error::AppError;

pub(in crate::foundation::n1_vault) fn to_markdown(
    title: &str,
    content: Value,
) -> Result<String, AppError> {
    let blocks = read_blocks(content)?;
    let mut output = String::from("# ");
    escape(
        &title.replace(['\r', '\n'], " "),
        &mut output,
        &mut true,
        true,
        false,
    );
    for block in blocks {
        output.push_str("\n\n");
        match block {
            Block::Paragraph(content) => append_inline(&content, &mut output, false),
            Block::Heading { level, content } => {
                output.extend(std::iter::repeat_n('#', level));
                output.push(' ');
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
    let runs = join_runs(line);
    let last_text = runs
        .iter()
        .rposition(|run| !run.text.trim_matches([' ', '\t']).is_empty());
    let mut line_start = true;
    let mut open = Marks::default();
    let mut previous_edge: Option<Edge> = None;
    for (index, Run { text, marks }) in runs.into_iter().enumerate() {
        let text = text.replace("\r\n", "\n").replace('\r', "\n");
        let delimiter = mark_delimiter(&marks);
        let edge = |character: Option<char>| {
            character.map(|character| Edge::new(character, !delimiter.is_empty()))
        };
        let kept = shared_wrappers(&open, &marks);
        close_wrappers(&open, kept, output);
        // `!` ngay trước `[` là cú pháp ảnh.
        let image = kept == 0 && marks.link.is_some() && output.ends_with('!');
        if let (Some(previous), Some(first)) = (previous_edge, edge(text.chars().next()))
            && (image
                || needs_mark_separator(previous.outside(&open, kept), first.outside(&marks, kept)))
        {
            // Chú thích rỗng tách dấu nhấn mà không chèn ký tự văn bản.
            output.push_str("<!---->");
        }
        open_wrappers(&marks, kept, output);
        previous_edge = edge(text.chars().next_back());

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
        let struck = marks.strike;
        append_text(body, delimiter, output, &mut line_start, heading, struck);
        append_whitespace(&core[body.len()..], output);
        open = marks;
    }
    close_wrappers(&open, 0, output);
}

struct Run {
    text: String,
    marks: Marks,
}

// Cùng dấu trên các nút kề tạo một cặp phân cách duy nhất.
fn join_runs(line: &[Inline]) -> Vec<Run> {
    let mut pieces: Vec<Run> = Vec::new();
    for node in line {
        let Inline::Text { text, marks } = node else {
            continue;
        };
        // Khoảng trắng gạch ngang đứng riêng để đẩy được ra ngoài cặp `~~` ở bước sau.
        let (start, end) = if marks.strike {
            let start = text.len() - text.trim_start().len();
            (start, text.trim_end().len().max(start))
        } else {
            (0, text.len())
        };
        for part in [&text[..start], &text[start..end], &text[end..]] {
            if !part.is_empty() {
                pieces.push(Run {
                    text: part.to_owned(),
                    marks: marks.clone(),
                });
            }
        }
    }
    let count = pieces.len();
    trim_strike(&mut pieces, 0..count);
    trim_strike(&mut pieces, (0..count).rev());
    let mut runs: Vec<Run> = Vec::with_capacity(pieces.len());
    for piece in pieces {
        match runs.last_mut() {
            Some(last) if last.marks == piece.marks => last.text.push_str(&piece.text),
            _ => runs.push(piece),
        }
    }
    runs
}

// `~~` cũng như `*` phải sát chữ, nên khoảng trắng chỉ giữ gạch ngang khi hai bên cùng gạch.
fn trim_strike(pieces: &mut [Run], order: impl Iterator<Item = usize>) {
    let mut struck: Option<usize> = None;
    for index in order {
        let joins = struck.is_some_and(|other| {
            shared_wrappers(&pieces[other].marks, &pieces[index].marks) == WRAPPERS
        });
        let piece = &mut pieces[index];
        if !joins && piece.text.trim().is_empty() {
            piece.marks.strike = false;
        }
        struck = piece.marks.strike.then_some(index);
    }
}

/// Số lớp dấu bọc ngoài đậm, nghiêng: liên kết, gạch chân, gạch ngang.
const WRAPPERS: usize = 3;

// Số lớp ngoài mà hai phần kề nhau dùng chung; các lớp này không đóng rồi mở lại.
fn shared_wrappers(left: &Marks, right: &Marks) -> usize {
    if left.link != right.link {
        0
    } else if left.underline != right.underline {
        1
    } else if left.strike != right.strike {
        2
    } else {
        WRAPPERS
    }
}

fn open_wrappers(marks: &Marks, kept: usize, output: &mut String) {
    if kept < 1 && marks.link.is_some() {
        output.push('[');
    }
    if kept < 2 && marks.underline {
        output.push_str("<u>");
    }
    if kept < 3 && marks.strike {
        output.push_str("~~");
    }
}

fn close_wrappers(marks: &Marks, kept: usize, output: &mut String) {
    if kept < 3 && marks.strike {
        output.push_str("~~");
    }
    if kept < 2 && marks.underline {
        output.push_str("</u>");
    }
    if kept < 1
        && let Some(address) = &marks.link
    {
        output.push_str("](");
        append_address(address, output);
        output.push(')');
    }
}

// Dạng `<…>` nhận khoảng trắng và ngoặc lẻ; dạng trần dễ đọc hơn nên dùng khi đủ.
fn append_address(address: &str, output: &mut String) {
    let bracketed =
        address.contains(|character: char| character.is_whitespace() || "()<>".contains(character));
    if bracketed {
        output.push('<');
    }
    for (offset, character) in address.char_indices() {
        match character {
            '\\' | '<' | '>' => output.extend(['\\', character]),
            // Pandoc bỏ `\` rồi mới đọc thực thể, nên `\&` ở địa chỉ không đủ như ở trong chữ.
            '&' if starts_entity(&address[offset..]) => output.push_str("&amp;"),
            _ => output.push(character),
        }
    }
    if bracketed {
        output.push('>');
    }
}

fn append_whitespace(text: &str, output: &mut String) {
    for character in text.chars() {
        output.push_str(if character == '\t' { "&#9;" } else { "&#32;" });
    }
}

/// Thứ đứng ở mép một phần chữ, nhìn từ phần bên cạnh.
#[derive(Clone, Copy)]
enum Edge {
    Text(char),
    /// Dấu `*`, kèm ký tự ở phía trong nó.
    Emphasis(char),
    /// Dấu `~~`, kèm ký tự ở phía trong nó.
    Strike(char),
}

impl Edge {
    fn new(character: char, emphasized: bool) -> Self {
        // Khoảng trắng ở mép được đẩy ra ngoài cặp dấu nhấn.
        if emphasized && !character.is_whitespace() {
            Self::Emphasis(character)
        } else {
            Self::Text(character)
        }
    }

    // Lớp bọc đóng hay mở ở chỗ này che mất mép của chữ.
    fn outside(self, marks: &Marks, kept: usize) -> Self {
        if (kept < 1 && marks.link.is_some()) || (kept < 2 && marks.underline) {
            // `[`, `)`, `<`, `>` đều là dấu câu, và không cần khoảng trắng hai bên.
            Self::Text('>')
        } else if kept < 3 && marks.strike {
            match self {
                Self::Text(character) => Self::Strike(character),
                Self::Emphasis(_) | Self::Strike(_) => Self::Strike('*'),
            }
        } else {
            self
        }
    }
}

fn needs_mark_separator(previous: Edge, next: Edge) -> bool {
    match (previous, next) {
        (Edge::Text(outside), mark) | (mark, Edge::Text(outside)) => match mark {
            _ if outside.is_whitespace() => false,
            Edge::Text(_) => false,
            Edge::Emphasis(inside) => needs_punctuation_separator(inside, outside),
            Edge::Strike(inside) => outside == '~' || needs_punctuation_separator(inside, outside),
        },
        (Edge::Emphasis(_), Edge::Emphasis(_)) => true,
        // `*` và `~~` là dấu câu của nhau nên đứng sát vẫn đọc đúng.
        _ => false,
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

fn mark_delimiter(marks: &Marks) -> &'static str {
    match (marks.bold, marks.italic) {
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
    struck: bool,
) {
    if delimiter.is_empty() {
        escape(text, output, line_start, heading, struck);
        return;
    }
    // Dấu mở/đóng sát chữ để CommonMark nhận ra span có định dạng.
    let trimmed = text.trim_start();
    let core = trimmed.trim_end();
    let start = text.len() - trimmed.len();
    escape(&text[..start], output, line_start, heading, struck);
    if !core.is_empty() {
        output.push_str(delimiter);
        escape(core, output, line_start, heading, struck);
        output.push_str(delimiter);
    }
    escape(&trimmed[core.len()..], output, line_start, heading, struck);
}

fn escape(text: &str, output: &mut String, line_start: &mut bool, heading: bool, struck: bool) {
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
            // Một dấu `~` đứng lẻ là chữ thường, trừ khi nằm trong cặp `~~`.
            || (character == '~'
                && (struck || rest[1..].starts_with('~') || text[..offset].ends_with('~')))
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
    use serde_json::json;

    use super::super::test_support::{
        assert_markdown, doc, paragraph, plain, scene, text, unicode,
    };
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
