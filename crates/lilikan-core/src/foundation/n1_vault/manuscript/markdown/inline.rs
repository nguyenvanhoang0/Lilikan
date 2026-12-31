//! Chữ và dấu trong một đoạn Markdown: dấu nhấn, `~~`, `<u>`, liên kết, xuống dòng mềm.

use std::sync::Arc;

use super::super::{
    model::{Inline, Loss, Marks, Report, push_text},
    plain::append_line,
};
use crate::foundation::n1_vault::{
    export::markdown::{commonmark_punctuation, unicode_symbol},
    link_address::link_address,
};

const EMPTY_COMMENT: &str = "<!---->";

/// Số cặp ngoặc lồng nhau trong một địa chỉ, cùng trần với cmark để đoạn cố ý phá vẫn xong ngay.
const ADDRESS_DEPTH: usize = 32;

enum Token {
    Text(String),
    Break,
    Delimiter(Delimiter),
    /// Đầu nhãn; `None` khi địa chỉ không được phép.
    LinkStart(Option<Arc<str>>),
    LinkEnd,
    UnderlineStart,
    UnderlineEnd,
}

struct Delimiter {
    symbol: char,
    count: usize,
    original: usize,
    opens: bool,
    closes: bool,
}

/// Chữ và dấu của một đoạn. Liên kết có địa chỉ không được phép thì giữ nhãn và kể vào `report`.
pub(super) fn inline(source: &str, report: &mut Report) -> Vec<Inline> {
    let mut tokens = tokenize(source, report);
    let steps = pair_delimiters(&mut tokens);
    let mut content = Vec::new();
    let mut depth = Step::default();
    let mut underline = 0_usize;
    let mut link = None;
    for (token, step) in tokens.into_iter().zip(steps) {
        depth.bold += step.bold;
        depth.italic += step.italic;
        depth.strike += step.strike;
        let text = match token {
            Token::Text(text) => text,
            // Dấu không ghép được cặp là chữ thường.
            Token::Delimiter(delimiter) => {
                std::iter::repeat_n(delimiter.symbol, delimiter.count).collect()
            }
            Token::Break => {
                content.push(Inline::Break);
                continue;
            }
            Token::LinkStart(address) => {
                link = address;
                continue;
            }
            Token::LinkEnd => {
                link = None;
                continue;
            }
            Token::UnderlineStart => {
                underline += 1;
                continue;
            }
            Token::UnderlineEnd => {
                underline = underline.saturating_sub(1);
                continue;
            }
        };
        let marks = Marks {
            link: link.clone(),
            bold: depth.bold > 0,
            italic: depth.italic > 0,
            underline: underline > 0,
            strike: depth.strike > 0,
        };
        push_text(&mut content, &text, marks);
    }
    content
}

fn tokenize(source: &str, report: &mut Report) -> Vec<Token> {
    let mut tokens = Vec::new();
    // Dấu mở chờ dấu đóng, theo vị trí token; ngoặc của ảnh là `None` vì ảnh giữ nguyên chữ.
    let mut brackets: Vec<Option<usize>> = Vec::new();
    let mut underlines: Vec<usize> = Vec::new();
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
                None if starts_with_tag(rest, "<u>") => {
                    flush(&mut text, &mut tokens);
                    underlines.push(tokens.len());
                    // Là chữ cho tới khi gặp thẻ đóng.
                    length = 3;
                    tokens.push(Token::Text(rest[..length].to_owned()));
                }
                None if starts_with_tag(rest, "</u>")
                    && let Some(open) = underlines.pop() =>
                {
                    flush(&mut text, &mut tokens);
                    tokens[open] = Token::UnderlineStart;
                    tokens.push(Token::UnderlineEnd);
                    length = 4;
                }
                None => text.push('<'),
            },
            '!' if rest.starts_with("![") => {
                brackets.push(None);
                text.push_str("![");
                length = 2;
            }
            '[' => {
                flush(&mut text, &mut tokens);
                brackets.push(Some(tokens.len()));
                tokens.push(Token::Text("[".to_owned()));
            }
            ']' => {
                let open = brackets.pop().flatten();
                if let Some(open) = open
                    && let Some((address, consumed)) = destination(&rest[1..])
                {
                    flush(&mut text, &mut tokens);
                    let address = link_address(&address).map(Arc::from);
                    report.add(Loss::Link, u64::from(address.is_none()));
                    tokens[open] = Token::LinkStart(address);
                    tokens.push(Token::LinkEnd);
                    // Liên kết không chứa liên kết: các ngoặc mở phía ngoài chỉ còn là chữ.
                    brackets.clear();
                    length = 1 + consumed;
                } else {
                    text.push(']');
                }
            }
            '&' => match entity(rest) {
                Some((decoded, consumed)) => {
                    text.push(decoded);
                    length = consumed;
                }
                None => text.push('&'),
            },
            '*' | '_' | '~' => {
                length = rest
                    .bytes()
                    .take_while(|byte| char::from(*byte) == character)
                    .count();
                // Chỉ `~~` là gạch ngang; một hay nhiều hơn hai dấu là chữ.
                if character == '~' && length != 2 {
                    text.push_str(&rest[..length]);
                    at += length;
                    continue;
                }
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

fn starts_with_tag(text: &str, tag: &str) -> bool {
    text.get(..tag.len())
        .is_some_and(|start| start.eq_ignore_ascii_case(tag))
}

// Phần `(địa chỉ "tên")` ngay sau nhãn, theo CommonMark 0.31.2 §6.3; trả địa chỉ đã bỏ thoát và
// số byte đã đọc. Mỗi nhánh dừng ở chính ký tự mở đầu một phần như vậy, nên đoạn đầy ngoặc hở vẫn
// chỉ tốn thời gian tuyến tính.
fn destination(text: &str) -> Option<(String, usize)> {
    let rest = trim_space(text.strip_prefix('(')?);
    let (address, rest) = match rest.strip_prefix('<') {
        Some(rest) => {
            let end = find_unescaped(rest, |character| "<>\n".contains(character))?;
            (&rest[..end], rest[end..].strip_prefix('>')?)
        }
        None => rest.split_at(bare_address(rest)?),
    };
    let mut rest_after = trim_space(rest);
    if rest_after.len() < rest.len()
        && let Some(quote) = rest_after.chars().next()
        && let Some(close) = match quote {
            '"' | '\'' => Some(quote),
            '(' => Some(')'),
            _ => None,
        }
    {
        let title = &rest_after[1..];
        let end = find_unescaped(title, |character| character == close || character == quote)?;
        rest_after = trim_space(title[end..].strip_prefix(close)?);
    }
    let rest = rest_after.strip_prefix(')')?;
    Some((unescape(address), text.len() - rest.len()))
}

fn trim_space(text: &str) -> &str {
    text.trim_start_matches([' ', '\t', '\n'])
}

fn bare_address(text: &str) -> Option<usize> {
    let mut depth = 0_usize;
    let end = find_unescaped(text, |character| {
        match character {
            '(' => depth += 1,
            ')' if depth == 0 => return true,
            ')' => depth -= 1,
            _ => {}
        }
        depth > ADDRESS_DEPTH || character == ' ' || character.is_ascii_control()
    })?;
    (depth == 0).then_some(end)
}

fn find_unescaped(text: &str, mut found: impl FnMut(char) -> bool) -> Option<usize> {
    let mut escaped = false;
    text.char_indices().find_map(|(at, character)| {
        if std::mem::take(&mut escaped) && character.is_ascii_punctuation() {
            return None;
        }
        escaped = character == '\\';
        found(character).then_some(at)
    })
}

fn unescape(text: &str) -> String {
    let mut plain = String::with_capacity(text.len());
    let mut at = 0;
    while let Some(character) = text[at..].chars().next() {
        let rest = &text[at..];
        let next = rest[character.len_utf8()..].chars().next();
        let (decoded, length) = match (character, next) {
            ('\\', Some(next)) if next.is_ascii_punctuation() => (next, 2),
            ('&', _) => entity(rest).unwrap_or(('&', 1)),
            _ => (character, character.len_utf8()),
        };
        plain.push(decoded);
        at += length;
    }
    plain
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

/// Mức tăng giảm của từng dấu ngay trước một token.
#[derive(Clone, Copy, Default)]
struct Step {
    bold: i32,
    italic: i32,
    strike: i32,
}

// Ghép cặp dấu nhấn và `~~`. Ngăn xếp có đáy cho mỗi loại dấu đóng nên một đoạn đầy dấu lẻ vẫn
// chỉ tốn thời gian tuyến tính.
fn pair_delimiters(tokens: &mut [Token]) -> Vec<Step> {
    let mut steps = vec![Step::default(); tokens.len() + 1];
    let mut stack: Vec<usize> = Vec::new();
    let mut bottoms = [0_usize; 18];
    // Đáy của ngăn xếp ngoài nhãn, trong lúc đang ở trong nhãn một liên kết.
    let mut outside = None;
    for closer in 0..tokens.len() {
        let (before, rest) = tokens.split_at_mut(closer);
        let close = match rest.first_mut() {
            Some(Token::Delimiter(close)) => close,
            // Dấu trong nhãn chỉ ghép với dấu trong nhãn.
            Some(Token::LinkStart(_)) => {
                outside = Some((stack.len(), bottoms));
                bottoms = [stack.len(); 18];
                continue;
            }
            Some(Token::LinkEnd) => {
                if let Some((base, saved)) = outside.take() {
                    stack.truncate(base);
                    bottoms = saved;
                }
                continue;
            }
            _ => continue,
        };
        let symbol = match close.symbol {
            '*' => 0,
            '_' => 1,
            _ => 2,
        };
        let bottom = symbol * 6 + usize::from(close.opens) * 3 + close.original % 3;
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
            let depth = |step: &mut Step, change: i32| {
                let depth = match (close.symbol, used) {
                    ('~', _) => &mut step.strike,
                    (_, 2) => &mut step.bold,
                    _ => &mut step.italic,
                };
                *depth += change;
            };
            depth(&mut steps[opener + 1], 1);
            depth(&mut steps[closer], -1);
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
    steps
}

fn pairs(open: &Delimiter, close: &Delimiter) -> bool {
    let both_ways = open.closes || close.opens;
    let blocked = both_ways
        && (open.original + close.original).is_multiple_of(3)
        && !(open.original.is_multiple_of(3) && close.original.is_multiple_of(3));
    open.symbol == close.symbol && !blocked
}
