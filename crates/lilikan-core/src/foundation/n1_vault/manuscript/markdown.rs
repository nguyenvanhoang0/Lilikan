//! Đọc Markdown: đúng tập mà `export/markdown.rs` sinh ra, cộng danh sách và dấu ngăn cảnh.
//! Thứ ngoài tập (liên kết, bảng, trích dẫn, khối mã) giữ nguyên chữ.

use super::{
    label::is_scene_break,
    limits::{Budget, Limits},
    model::{
        Block, BlockKind, Inline, Loss, Manuscript, ManuscriptFormat, Marks, Report, finish,
        push_text,
    },
    plain::append_line,
};
use crate::{
    common::error::AppError,
    foundation::n1_vault::export::markdown::{commonmark_punctuation, unicode_symbol},
};

const EMPTY_COMMENT: &str = "<!---->";

pub(super) fn read(text: &str, stem: &str, limits: Limits) -> Result<Manuscript, AppError> {
    let mut parser = Parser {
        blocks: Vec::new(),
        budget: Budget::new(limits),
        report: Report::default(),
        open: None,
    };
    let mut blank_lines = 0_usize;
    for line in text.lines() {
        if line.trim().is_empty() {
            parser.close()?;
            blank_lines += 1;
            continue;
        }
        // Hai khối cách nhau một dòng trống; mỗi đoạn rỗng Lilikan xuất ra thêm hai dòng nữa.
        if !parser.blocks.is_empty() {
            for _ in 0..blank_lines.saturating_sub(1) / 2 {
                parser.push(Block::bare(BlockKind::Paragraph))?;
            }
        }
        blank_lines = 0;
        parser.line(line)?;
    }
    parser.close()?;
    Ok(Manuscript {
        stem: stem.to_owned(),
        format: ManuscriptFormat::Markdown,
        report: parser.report,
        blocks: parser.blocks,
        notes: Vec::new(),
    })
}

struct Parser {
    blocks: Vec<Block>,
    budget: Budget,
    report: Report,
    // Đoạn đang mở: nhãn danh sách và chữ thô của các dòng.
    open: Option<(Option<Box<str>>, String)>,
}

impl Parser {
    fn line(&mut self, line: &str) -> Result<(), AppError> {
        let trimmed = line.trim();
        if let Some((level, content)) = heading(line.trim_start(), self.blocks.is_empty()) {
            self.close()?;
            return self.push(Block {
                kind: BlockKind::Heading(level),
                label: None,
                content: inline(content),
            });
        }
        if is_scene_break(trimmed) {
            self.close()?;
            return self.push(Block::bare(BlockKind::SceneBreak));
        }
        let in_list = matches!(self.open, Some((Some(_), _)));
        if let Some((label, content)) = list_item(trimmed)
            // Dòng giữa đoạn văn có thể tình cờ bắt đầu bằng «1990. »; chỉ số 1 mới mở danh sách.
            && (self.open.is_none() || in_list || matches!(label, "-" | "*" | "+" | "1." | "1)"))
        {
            self.close()?;
            self.report.add(Loss::ListItem, 1);
            let label = match label {
                "*" | "+" | "-" => "- ".into(),
                number => format!("{number} ").into_boxed_str(),
            };
            self.open = Some((Some(label), content.to_owned()));
            return Ok(());
        }
        let line = line.trim_start();
        match &mut self.open {
            Some((_, text)) => {
                text.push('\n');
                text.push_str(line);
            }
            None => self.open = Some((None, line.to_owned())),
        }
        Ok(())
    }

    fn close(&mut self) -> Result<(), AppError> {
        let Some((label, text)) = self.open.take() else {
            return Ok(());
        };
        self.push(Block {
            kind: BlockKind::Paragraph,
            label,
            content: inline(text.trim_end()),
        })
    }

    fn push(&mut self, block: Block) -> Result<(), AppError> {
        self.blocks.push(finish(block, &mut self.budget)?);
        Ok(())
    }
}

// Đề mục `#`. Dòng chỉ có dấu `#` là đề mục rỗng khi đứng đầu tệp (Chương chưa tên) hoặc
// còn khoảng trắng sau dấu (Lilikan xuất đề mục rỗng); ngoài ra là dấu ngăn cảnh.
fn heading(line: &str, first_block: bool) -> Option<(u8, &str)> {
    let level = line.bytes().take_while(|byte| *byte == b'#').count();
    if !(1..=6).contains(&level) {
        return None;
    }
    let rest = &line[level..];
    if rest.trim().is_empty() {
        let kept_space = level > 1 && rest.starts_with(' ');
        return (first_block || kept_space).then_some((level as u8, ""));
    }
    if !rest.starts_with([' ', '\t']) {
        return None;
    }
    let content = rest.trim();
    // Dãy `#` đóng ở cuối là cú pháp, trừ khi dính chữ hay có `\` đứng trước.
    let body = content.trim_end_matches('#');
    let closing = body.len() < content.len() && (body.is_empty() || body.ends_with([' ', '\t']));
    Some((level as u8, if closing { body.trim_end() } else { content }))
}

fn list_item(line: &str) -> Option<(&str, &str)> {
    let digits = line.bytes().take_while(u8::is_ascii_digit).count();
    let marker = match (digits, line.as_bytes().get(digits)?) {
        (0, b'-' | b'*' | b'+') => 1,
        (1..=9, b'.' | b')') => digits + 1,
        _ => return None,
    };
    let (label, rest) = line.split_at(marker);
    (rest.starts_with([' ', '\t']) && !rest.trim().is_empty()).then_some((label, rest.trim_start()))
}

enum Token {
    Text(String),
    Break,
    Delimiter(Delimiter),
}

struct Delimiter {
    symbol: char,
    count: usize,
    original: usize,
    opens: bool,
    closes: bool,
}

fn inline(source: &str) -> Vec<Inline> {
    let mut tokens = tokenize(source);
    let (bold, italic) = pair_delimiters(&mut tokens);
    let mut content = Vec::new();
    let (mut bold_depth, mut italic_depth) = (0, 0);
    for (index, token) in tokens.into_iter().enumerate() {
        bold_depth += bold[index];
        italic_depth += italic[index];
        let marks = Marks {
            bold: bold_depth > 0,
            italic: italic_depth > 0,
        };
        match token {
            Token::Text(text) => push_text(&mut content, &text, marks),
            Token::Break => content.push(Inline::Break),
            // Dấu không ghép được cặp là chữ thường.
            Token::Delimiter(delimiter) => {
                let literal: String = (0..delimiter.count).map(|_| delimiter.symbol).collect();
                push_text(&mut content, &literal, marks);
            }
        }
    }
    content
}

fn tokenize(source: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut text = String::new();
    let mut at = 0;
    while let Some(character) = source[at..].chars().next() {
        let rest = &source[at..];
        let mut length = character.len_utf8();
        match character {
            '\\' => match rest[1..].chars().next() {
                Some('\n') => {
                    flush(&mut text, &mut tokens);
                    tokens.push(Token::Break);
                    length = 2;
                }
                Some(escaped) if escaped.is_ascii_punctuation() => {
                    text.push(escaped);
                    length = 2;
                }
                _ => text.push('\\'),
            },
            '\n' => {
                if text.ends_with("  ") {
                    text.truncate(text.trim_end_matches(' ').len());
                    flush(&mut text, &mut tokens);
                    tokens.push(Token::Break);
                } else {
                    text.truncate(text.trim_end_matches(' ').len());
                    // Ký tự đầu dòng sau quyết định có cần khoảng trắng nối hay không.
                    let next: String = rest[1..].chars().take(1).collect();
                    let joined = text.len();
                    append_line(&mut text, &next);
                    text.truncate(text.len() - next.len());
                    if joined == 0 && !matches!(tokens.last(), Some(Token::Break)) {
                        text.push(' ');
                    }
                }
            }
            '<' if rest.starts_with(EMPTY_COMMENT) => length = EMPTY_COMMENT.len(),
            '<' => match ["<br>", "<br/>", "<br />"]
                .into_iter()
                .find(|tag| rest.starts_with(tag))
            {
                Some(tag) => {
                    flush(&mut text, &mut tokens);
                    tokens.push(Token::Break);
                    length = tag.len();
                }
                None => text.push('<'),
            },
            '&' => match entity(rest) {
                Some((decoded, consumed)) => {
                    text.push(decoded);
                    length = consumed;
                }
                None => text.push('&'),
            },
            '*' | '_' => {
                length = rest
                    .bytes()
                    .take_while(|byte| char::from(*byte) == character)
                    .count();
                flush(&mut text, &mut tokens);
                let before = source[..at].chars().next_back();
                let after = rest[length..].chars().next();
                tokens.push(Token::Delimiter(delimiter(
                    character, length, before, after,
                )));
            }
            _ => text.push(character),
        }
        at += length;
    }
    flush(&mut text, &mut tokens);
    tokens
}

fn flush(text: &mut String, tokens: &mut Vec<Token>) {
    if !text.is_empty() {
        tokens.push(Token::Text(std::mem::take(text)));
    }
}

fn entity(text: &str) -> Option<(char, usize)> {
    let end = text.bytes().take(10).position(|byte| byte == b';')?;
    let name = &text[1..end];
    let decoded = match name {
        "amp" => '&',
        "lt" => '<',
        "gt" => '>',
        "quot" => '"',
        "apos" => '\'',
        "nbsp" => '\u{a0}',
        _ => {
            let number = name.strip_prefix('#')?;
            let code = match number.strip_prefix(['x', 'X']) {
                Some(hex) => u32::from_str_radix(hex, 16).ok()?,
                None => number.parse().ok()?,
            };
            char::from_u32(code).filter(|character| *character != '\0')?
        }
    };
    Some((decoded, end + 1))
}

// Luật dấu nhấn của CommonMark 0.31.2 §6.2, xét trên ký tự thô ở hai bên như bộ đọc chuẩn.
fn delimiter(symbol: char, count: usize, before: Option<char>, after: Option<char>) -> Delimiter {
    let space = |side: Option<char>| side.is_none_or(char::is_whitespace);
    let punctuation = |side: Option<char>| {
        side.is_some_and(|character| commonmark_punctuation(character) || unicode_symbol(character))
    };
    let left = !space(after) && (!punctuation(after) || space(before) || punctuation(before));
    let right = !space(before) && (!punctuation(before) || space(after) || punctuation(after));
    let (opens, closes) = if symbol == '_' {
        (
            left && (!right || punctuation(before)),
            right && (!left || punctuation(after)),
        )
    } else {
        (left, right)
    };
    Delimiter {
        symbol,
        count,
        original: count,
        opens,
        closes,
    }
}

// Ghép cặp dấu nhấn; trả mức tăng giảm độ đậm, nghiêng tại từng token. Ngăn xếp có đáy
// cho mỗi loại dấu đóng nên một đoạn đầy dấu lẻ vẫn chỉ tốn thời gian tuyến tính.
fn pair_delimiters(tokens: &mut [Token]) -> (Vec<i32>, Vec<i32>) {
    let mut bold = vec![0; tokens.len() + 1];
    let mut italic = vec![0; tokens.len() + 1];
    let mut stack: Vec<usize> = Vec::new();
    let mut bottoms = [0_usize; 12];
    for closer in 0..tokens.len() {
        let (before, rest) = tokens.split_at_mut(closer);
        let Some(Token::Delimiter(close)) = rest.first_mut() else {
            continue;
        };
        let bottom = usize::from(close.symbol == '_') * 6
            + usize::from(close.opens) * 3
            + close.original % 3;
        while close.closes && close.count > 0 {
            let found = stack[bottoms[bottom].min(stack.len())..]
                .iter()
                .rposition(|index| match &before[*index] {
                    Token::Delimiter(open) => pairs(open, close),
                    _ => false,
                })
                .map(|position| position + bottoms[bottom]);
            let Some(position) = found else {
                bottoms[bottom] = stack.len();
                break;
            };
            let opener = stack[position];
            let Token::Delimiter(open) = &mut before[opener] else {
                break;
            };
            let used = if open.count >= 2 && close.count >= 2 {
                2
            } else {
                1
            };
            let depth = if used == 2 { &mut bold } else { &mut italic };
            depth[opener + 1] += 1;
            depth[closer] -= 1;
            open.count -= used;
            close.count -= used;
            stack.truncate(position + usize::from(open.count > 0));
            for bottom in &mut bottoms {
                *bottom = (*bottom).min(stack.len());
            }
        }
        if close.opens && close.count > 0 {
            stack.push(closer);
        }
    }
    (bold, italic)
}

fn pairs(open: &Delimiter, close: &Delimiter) -> bool {
    let both_ways = open.closes || close.opens;
    let blocked = both_ways
        && (open.original + close.original).is_multiple_of(3)
        && !(open.original.is_multiple_of(3) && close.original.is_multiple_of(3));
    open.symbol == close.symbol && !blocked
}
