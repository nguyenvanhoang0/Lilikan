//! Tách ở mọi dòng bắt đầu bằng chữ do tác giả gõ: `Phần`, `#`, `1.`.

use unicode_normalization::UnicodeNormalization;

use super::{
    label::{number, plain_number, starts_like_title, starts_with_ellipsis, strip_separator},
    model::{Block, BlockKind, ManuscriptFormat},
};

/// Chữ đầu dòng đã đọc; số trong đó đại diện cho mọi số.
pub(super) struct LinePrefix {
    parts: Vec<Part>,
    title_limit: usize,
}

enum Part {
    Text(String),
    Number,
}

/// Số và tên đọc được từ một dòng khớp.
pub(super) struct PrefixedLine {
    pub number: Option<String>,
    pub title: String,
}

impl LinePrefix {
    /// `None` khi ô chữ trống.
    pub(super) fn new(prefix: &str, title_limit: usize) -> Option<Self> {
        let prefix: String = prefix.trim().nfc().collect();
        let mut parts = Vec::new();
        for character in prefix.chars() {
            match (character.is_ascii_digit(), parts.last_mut()) {
                (true, Some(Part::Number)) => {}
                (true, _) => parts.push(Part::Number),
                (false, Some(Part::Text(text))) => text.push(character),
                (false, _) => parts.push(Part::Text(character.into())),
            }
        }
        (!parts.is_empty()).then_some(Self { parts, title_limit })
    }

    pub(super) fn read(&self, format: ManuscriptFormat, block: &Block) -> Option<PrefixedLine> {
        let text = match (block.kind, &block.mark) {
            (BlockKind::PageBreak, _) => return None,
            // Dấu tác giả gõ, khi chính nó là chữ đầu dòng: `#`, `***`.
            (BlockKind::SceneBreak, mark) => mark.as_deref()?.to_owned(),
            // `.md` đọc `## ` thành cấp đề mục, nên dựng lại để so.
            (BlockKind::Heading(level), _)
                if format == ManuscriptFormat::Markdown && self.starts_with_hash() =>
            {
                format!("{} {}", "#".repeat(level.into()), block.text())
            }
            _ => block.text(),
        };
        let line = text.trim();
        if line.chars().nth(self.title_limit).is_some() {
            return None;
        }
        let (found, rest) = self.strip(&self.parts, line)?;
        if found.is_some() {
            return Some(PrefixedLine {
                number: found,
                title: strip_separator(rest).0.to_owned(),
            });
        }
        // Ô chữ không có số («Phần») thì số đứng sau nó cũng là số gốc, trừ khi là chữ của tên:
        // «Phần 5 người khách».
        if let Some(number) = number(rest) {
            let (title, separated) = strip_separator(number.rest);
            if separated
                || title.is_empty()
                || starts_like_title(title)
                || starts_with_ellipsis(title)
            {
                return Some(PrefixedLine {
                    number: Some(number.value),
                    title: title.to_owned(),
                });
            }
        }
        Some(PrefixedLine {
            number: None,
            title: strip_separator(rest).0.to_owned(),
        })
    }

    fn starts_with_hash(&self) -> bool {
        matches!(self.parts.first(), Some(Part::Text(text)) if text.starts_with('#'))
    }

    // Số cuối cùng khớp được và phần còn lại của dòng. `parts` ngắn như ô chữ tác giả gõ.
    fn strip<'a>(&self, parts: &[Part], line: &'a str) -> Option<(Option<String>, &'a str)> {
        let Some((part, parts)) = parts.split_first() else {
            return Some((None, line));
        };
        match part {
            Part::Text(text) => {
                let rest = line.strip_prefix(text.as_str())?;
                let continues = parts.is_empty()
                    && match text.chars().next_back() {
                        // «1.5 triệu» không phải «1.», «## Sáng» không phải «#».
                        Some('.' | ',') => rest.starts_with(|next: char| next.is_ascii_digit()),
                        Some('#') => rest.starts_with('#'),
                        _ => false,
                    };
                if continues {
                    return None;
                }
                self.strip(parts, rest)
            }
            Part::Number => number_ends(line).into_iter().flatten().find_map(|end| {
                let (number, rest) = line.split_at(end);
                if parts.is_empty() && rest.starts_with(char::is_alphanumeric) {
                    return None;
                }
                let (later, rest) = self.strip(parts, rest)?;
                let number = plain_number(number).to_lowercase();
                Some((later.or(Some(number)), rest))
            }),
        }
    }
}

// Các chỗ một số ở đầu dòng có thể kết thúc, dài trước: `12.5`, `12a`, `12`.
fn number_ends(line: &str) -> [Option<usize>; 3] {
    let digits = |text: &str| text.bytes().take_while(u8::is_ascii_digit).count();
    let whole = digits(line);
    if whole == 0 {
        return [None; 3];
    }
    let rest = &line[whole..];
    let decimal = rest
        .strip_prefix('.')
        .map(digits)
        .filter(|length| *length > 0)
        .map(|length| whole + 1 + length);
    let mut letters = rest.chars();
    let letter = letters
        .next()
        .filter(|letter| letter.is_alphabetic())
        .filter(|_| !letters.next().is_some_and(char::is_alphanumeric))
        .map(|letter| whole + letter.len_utf8());
    [decimal, letter, Some(whole)]
}
