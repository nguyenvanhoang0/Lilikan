//! Nhận dòng «Chương 12: Cầu Bến Gió», «Quyển hai», «Ngoại truyện», và dòng ngăn cảnh.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum LabelKind {
    Volume,
    Chapter,
    /// Ngoại truyện.
    Side,
    /// Phụ lục.
    Appendix,
    /// «Mở đầu», «Vĩ thanh»: Chương không có số.
    Unnumbered,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Label<'a> {
    pub kind: LabelKind,
    /// Số đã đưa về một dạng («ba», «III», «3» đều là `3`) để so hai dòng với nhau.
    pub number: Option<String>,
    /// Tên sau khi bỏ nhãn số; rỗng khi dòng chỉ có nhãn.
    pub title: &'a str,
}

/// Dòng ngăn cảnh gõ tay: `***`, `* * *`, `---`, `#`.
pub(super) fn is_scene_break(text: &str) -> bool {
    let mut marks = text.chars().filter(|character| !character.is_whitespace());
    let Some(first) = marks.next() else {
        return false;
    };
    let count = 1 + marks.clone().count();
    marks.all(|mark| mark == first)
        && match first {
            '#' => true,
            '*' | '-' | '_' => count >= 3,
            _ => false,
        }
}

/// Nhãn ở đầu một đề mục. Chữ sau số không có dấu ngăn thì phải viết hoa mới là tên:
/// «Chương 5 của đời anh» là một câu.
pub(super) fn heading_label(text: &str) -> Option<Label<'_>> {
    let text = text.trim();
    if let Some((inner, tail)) = brackets(text) {
        return bracketed(heading_label(inner)?, tail);
    }
    let (kind, rest) = keyword(text)?;
    match number(rest) {
        Some(number) => {
            let (title, separated) = strip_separator(number.rest);
            let accepted = separated
                || title.is_empty()
                || starts_like_title(title)
                || starts_with_ellipsis(title);
            accepted.then_some(Label {
                kind,
                number: Some(number.value),
                title,
            })
        }
        None if matches!(kind, LabelKind::Side | LabelKind::Appendix) => {
            let (title, separated) = strip_separator(rest);
            Some(Label {
                kind,
                number: None,
                title: if separated && !title.is_empty() {
                    title
                } else {
                    text
                },
            })
        }
        None => None,
    }
}

/// Nhãn ở một đoạn thường. Chặt hơn đề mục, vì câu văn cũng có thể bắt đầu bằng «Chương 5».
pub(super) fn paragraph_label(text: &str, title_limit: usize) -> Option<Label<'_>> {
    let text = text.trim();
    if let Some((inner, tail)) = brackets(text) {
        if text.chars().nth(title_limit).is_some() {
            return None;
        }
        let label = bracketed(paragraph_label(inner, title_limit)?, tail)?;
        return (!is_sentence(label.title)).then_some(label);
    }
    let (kind, rest) = keyword(text)?;
    if text.chars().nth(title_limit).is_some() {
        return None;
    }
    let (rest, explicit, value) = match number(rest) {
        Some(number) => (number.rest, number.explicit, Some(number.value)),
        None if matches!(kind, LabelKind::Side | LabelKind::Appendix) => (rest, false, None),
        None => return None,
    };
    let (title, separated) = strip_separator(rest);
    let sentence = is_sentence(title);
    let colon = rest
        .trim_start_matches([' ', '\t'])
        .starts_with([':', '：', '\n']);
    let accepted = title.is_empty()
        || colon
        || (separated && !sentence)
        || (explicit && starts_like_title(title) && !sentence);
    accepted.then_some(Label {
        kind,
        title: if value.is_none() && title.is_empty() {
            text
        } else {
            title
        },
        number: value,
    })
}

fn is_sentence(title: &str) -> bool {
    title.ends_with(['.', ',', ';']) && !title.ends_with("..")
        || title.trim_start_matches(['.', '…', ' ']).contains(". ")
}

// «[Chương 1] Bến Gió»: chữ trong ngoặc và chữ sau ngoặc. Không nhận ngoặc lồng nhau.
fn brackets(text: &str) -> Option<(&str, &str)> {
    let (inner, tail) = text.strip_prefix('[')?.split_once(']')?;
    (!inner.contains('[')).then_some((inner, tail))
}

// Tên đứng ở một phía của dấu đóng ngoặc: «[Chương 1: Lũ]» hoặc «[Chương 1] Lũ».
fn bracketed<'a>(label: Label<'a>, tail: &'a str) -> Option<Label<'a>> {
    label.number.as_ref()?;
    if tail.trim().is_empty() {
        return Some(label);
    }
    let (title, separated) = strip_separator(tail);
    let accepted = label.title.is_empty() && (separated || starts_like_title(title));
    accepted.then_some(Label { title, ..label })
}

/// Chỗ của một tệp không số trong lượt nhiều tệp, theo tên của Chương không số.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum UnnumberedPlace {
    Opening,
    Closing,
}

// Một danh sách cho cả dấu «không số» và chỗ xếp tệp, ở dạng chữ thường.
const UNNUMBERED_NAMES: [(&str, UnnumberedPlace); 5] = [
    ("mở đầu", UnnumberedPlace::Opening),
    ("lời mở đầu", UnnumberedPlace::Opening),
    ("tiền truyện", UnnumberedPlace::Opening),
    ("vĩ thanh", UnnumberedPlace::Closing),
    ("kết", UnnumberedPlace::Closing),
];

/// Chữ đứng riêng một dòng, hay cả tên tệp, là tên của Chương không số: tên ở dạng chữ
/// thường và chỗ của nó. Chỉ khớp cả tên.
pub(super) fn unnumbered_name(text: &str) -> Option<(&'static str, UnnumberedPlace)> {
    let text = text.trim();
    if text.len() > 32 {
        return None;
    }
    let text = text.to_lowercase();
    UNNUMBERED_NAMES.into_iter().find(|(name, _)| *name == text)
}

fn keyword(text: &str) -> Option<(LabelKind, &str)> {
    // «第3章», «제3장»: số nằm giữa hai chữ, dựng lại thành một nhãn ở `number`.
    if let Some(kind) = east_asian_kind(text) {
        return Some((kind, text));
    }
    let (first, rest) = word(text);
    let kind = match first.to_lowercase().as_str() {
        "chương" | "hồi" | "chapter" => LabelKind::Chapter,
        // «Chap.1»: dấu chấm viết tắt dính vào số.
        "chap" => return Some((LabelKind::Chapter, rest.strip_prefix('.').unwrap_or(rest))),
        "quyển" | "tập" | "phần" | "cuốn" | "volume" | "book" | "part" => LabelKind::Volume,
        "appendix" => LabelKind::Appendix,
        "ngoại" => return second_word(rest, "truyện").map(|rest| (LabelKind::Side, rest)),
        "phụ" => return second_word(rest, "lục").map(|rest| (LabelKind::Appendix, rest)),
        _ => return None,
    };
    Some((kind, rest))
}

fn second_word<'a>(text: &'a str, expected: &str) -> Option<&'a str> {
    let (second, rest) = word(text);
    (second.to_lowercase() == expected).then_some(rest)
}

// Từ kế tiếp sau khoảng trắng; dừng ở ký tự không phải chữ hay số.
fn word(text: &str) -> (&str, &str) {
    let text = text.trim_start_matches([' ', '\t', '\u{a0}']);
    let end = text
        .find(|character: char| !character.is_alphanumeric())
        .unwrap_or(text.len());
    text.split_at(end)
}

pub(super) struct Number<'a> {
    pub value: String,
    pub rest: &'a str,
    // Viết bằng chữ số, số La Mã hoặc có «thứ»: khó nhầm với câu văn.
    explicit: bool,
}

pub(super) fn number(text: &str) -> Option<Number<'_>> {
    if let Some((value, rest)) = east_asian_number(text) {
        return Some(Number {
            value,
            rest,
            explicit: true,
        });
    }
    if !text
        .starts_with(|first: char| matches!(first, ' ' | '\t' | '\u{a0}') || first.is_ascii_digit())
    {
        return None;
    }
    let (first, rest) = word(text);
    if first.starts_with(|character: char| character.is_ascii_digit()) {
        return digits(first, rest);
    }
    if let Some(value) = roman(first) {
        return Some(Number {
            value: value.to_string(),
            rest,
            explicit: true,
        });
    }
    if first.to_lowercase() == "thứ" {
        let (value, rest) = spelled(rest)?;
        return Some(Number {
            value: value.to_string(),
            rest,
            explicit: true,
        });
    }
    let (value, rest) = spelled(text)?;
    Some(Number {
        value: value.to_string(),
        rest,
        explicit: false,
    })
}

// `12`, `12a`, `12.5`, `5-6` (dấu gạch nào cũng ghi thành `-`).
fn digits<'a>(first: &'a str, rest: &'a str) -> Option<Number<'a>> {
    let end = first
        .find(|character: char| !character.is_ascii_digit())
        .unwrap_or(first.len());
    if first[end..].chars().count() > 1 {
        return None;
    }
    let mut value = plain_number(&first[..end]).to_owned();
    value.push_str(&first[end..].to_lowercase());
    let mut rest = rest;
    if let Some(tail) = rest.strip_prefix(['.', '-', '–']) {
        // «5-6» là hai Chương gộp, «12.5» là một Chương chen giữa.
        let mark = if rest.starts_with('.') { '.' } else { '-' };
        let length = tail.bytes().take_while(u8::is_ascii_digit).count();
        if length > 0 {
            value.push(mark);
            value.push_str(&tail[..length]);
            rest = &tail[length..];
        }
    }
    Some(Number {
        value,
        rest,
        explicit: true,
    })
}

/// Bỏ số 0 thừa ở đầu: «007» là 7, «0» vẫn là 0.
pub(super) fn plain_number(digits: &str) -> &str {
    let value = digits.trim_start_matches('0');
    if value.is_empty() { "0" } else { value }
}

fn roman(text: &str) -> Option<u32> {
    let upper = text.to_ascii_uppercase();
    if text.is_empty() || (text != upper && text != upper.to_ascii_lowercase()) {
        return None;
    }
    let mut rest = upper.as_str();
    let mut value = 0;
    // Chỉ nhận dạng chuẩn, để «mi», «cd» không thành số.
    for (digit, symbols) in [
        (100, ["C", "CC", "CCC"].as_slice()),
        (90, &["XC"]),
        (50, &["L"]),
        (40, &["XL"]),
        (10, &["X", "XX", "XXX"]),
        (9, &["IX"]),
        (5, &["V"]),
        (4, &["IV"]),
        (1, &["I", "II", "III"]),
    ] {
        if let Some((count, tail)) = symbols
            .iter()
            .enumerate()
            .rev()
            .find_map(|(index, symbol)| Some((index as u32 + 1, rest.strip_prefix(symbol)?)))
        {
            value += digit * count;
            rest = tail;
        }
    }
    let canonical = roman_numeral(value) == upper;
    (rest.is_empty() && canonical).then_some(value)
}

/// Số La Mã viết hoa; dùng cả cho số danh sách của Word.
pub(super) fn roman_numeral(mut value: u32) -> String {
    let mut text = String::new();
    for (digit, symbol) in [
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ] {
        while value >= digit {
            text.push_str(symbol);
            value -= digit;
        }
    }
    text
}

fn unit(word: &str) -> Option<u32> {
    Some(match word {
        "một" | "nhất" | "mốt" | "one" => 1,
        "hai" | "nhì" | "two" => 2,
        "ba" | "three" => 3,
        "bốn" | "tư" | "four" => 4,
        "năm" | "lăm" | "five" => 5,
        "sáu" | "six" => 6,
        "bảy" | "bẩy" | "seven" => 7,
        "tám" | "eight" => 8,
        "chín" | "nine" => 9,
        _ => return None,
    })
}

fn tens(word: &str) -> Option<u32> {
    Some(match word {
        "twenty" => 20,
        "thirty" => 30,
        "forty" => 40,
        "fifty" => 50,
        "sixty" => 60,
        "seventy" => 70,
        "eighty" => 80,
        "ninety" => 90,
        _ => return None,
    })
}

fn teen(word: &str) -> Option<u32> {
    [
        "ten",
        "eleven",
        "twelve",
        "thirteen",
        "fourteen",
        "fifteen",
        "sixteen",
        "seventeen",
        "eighteen",
        "nineteen",
    ]
    .iter()
    .position(|name| *name == word)
    .map(|index| index as u32 + 10)
}

// Số viết bằng chữ, dưới một nghìn: «hai mươi mốt», «một trăm linh ba», «twenty-one».
fn spelled(text: &str) -> Option<(u32, &str)> {
    let next = |text| {
        let (word, rest) = word(text);
        (word.to_lowercase(), rest)
    };
    let (first, rest) = next(text);
    if let Some(value) = teen(&first) {
        return Some((value, rest));
    }
    if let Some(value) = tens(&first) {
        let (second, tail) = next(rest.strip_prefix('-').unwrap_or(rest));
        return Some(match unit(&second) {
            Some(unit) => (value + unit, tail),
            None => (value, rest),
        });
    }
    if first == "mười" {
        let (second, tail) = next(rest);
        return Some(match unit(&second) {
            Some(unit) => (10 + unit, tail),
            None => (10, rest),
        });
    }
    let value = unit(&first)?;
    let (second, tail) = next(rest);
    match second.as_str() {
        "mươi" => {
            let (third, last) = next(tail);
            Some(match unit(&third) {
                Some(unit) => (value * 10 + unit, last),
                None => (value * 10, tail),
            })
        }
        "trăm" => {
            let (third, last) = next(tail);
            let after = if matches!(third.as_str(), "linh" | "lẻ") {
                last
            } else {
                tail
            };
            Some(match spelled(after) {
                Some((remainder, last)) if remainder < 100 => (value * 100 + remainder, last),
                _ => (value * 100, tail),
            })
        }
        _ => Some((value, rest)),
    }
}

const DASHES: [char; 3] = ['-', '–', '—'];

// Bỏ một dấu ngăn giữa số và tên; dấu đứng sau nó thuộc về tên («Chương 8: -5 độ»). Số có
// thể mang dấu chấm rồi mới tới dấu ngăn: «1. – Lũ». Ba chấm không phải dấu ngăn: dính vào
// số là câu bỏ lửng («Chương 5... Anh ngừng»), đứng rời là đầu của tên.
pub(super) fn strip_separator(text: &str) -> (&str, bool) {
    let trimmed = text.trim();
    let space = &text[..text.len() - text.trim_start().len()];
    if trimmed
        .trim_start_matches(DASHES)
        .trim_start_matches([':', '：', '.', '．', '…', '|', '、', ' '])
        .is_empty()
    {
        return ("", !trimmed.is_empty() || space.contains(['\n', '\t']));
    }
    if starts_with_ellipsis(trimmed) {
        return (trimmed, !space.is_empty());
    }
    let title = match trimmed.strip_prefix('.') {
        Some(rest) => {
            let rest = rest.trim_start();
            match rest.strip_prefix(DASHES) {
                Some(tail) if !tail.starts_with(char::is_whitespace) => rest,
                _ => strip_mark(rest),
            }
        }
        None => strip_mark(trimmed),
    };
    let separated = title.len() < trimmed.len() || space.contains(['\n', '\t']);
    (title, separated)
}

// Một dấu ngăn; `--` và `---` là cách gõ của một gạch dài.
fn strip_mark(text: &str) -> &str {
    text.strip_prefix([':', '：', '|', '、', '．'])
        .unwrap_or_else(|| text.trim_start_matches(DASHES))
        .trim_start()
}

pub(super) fn starts_with_ellipsis(text: &str) -> bool {
    text.starts_with("..") || text.starts_with('…')
}

pub(super) fn starts_like_title(title: &str) -> bool {
    title.chars().next().is_some_and(|first| {
        first.is_uppercase() || matches!(first, '«' | '“' | '"' | '(') || is_east_asian(first)
    })
}

/// Chữ Hán, Kana, Hangul.
pub(super) fn is_east_asian(character: char) -> bool {
    matches!(character,
        '\u{3040}'..='\u{30ff}' | '\u{3400}'..='\u{4dbf}' | '\u{4e00}'..='\u{9fff}'
        | '\u{ac00}'..='\u{d7af}' | '\u{f900}'..='\u{faff}' | '\u{20000}'..='\u{3ffff}')
}

fn east_asian_parts(text: &str) -> Option<(&str, char, &str)> {
    let body = text.strip_prefix(['第', '제'])?.trim_start();
    let end = body.find(|character: char| {
        !(character.is_ascii_digit()
            || matches!(character, '０'..='９')
            || "〇零一二三四五六七八九十百千".contains(character))
    })?;
    let (number, rest) = body.split_at(end);
    let rest = rest.trim_start();
    let counter = rest.chars().next()?;
    (!number.is_empty()).then_some((number, counter, &rest[counter.len_utf8()..]))
}

fn east_asian_kind(text: &str) -> Option<LabelKind> {
    let (_, counter, _) = east_asian_parts(text)?;
    match counter {
        '章' | '回' | '話' | '话' | '장' | '화' => Some(LabelKind::Chapter),
        '卷' | '巻' | '部' | '권' | '부' => Some(LabelKind::Volume),
        _ => None,
    }
}

fn east_asian_number(text: &str) -> Option<(String, &str)> {
    east_asian_parts(text).map(|(number, _, rest)| (number.to_owned(), rest))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paragraph(text: &str) -> Option<(LabelKind, String, String)> {
        paragraph_label(text, 200).map(|label| {
            (
                label.kind,
                label.number.unwrap_or_default(),
                label.title.into(),
            )
        })
    }

    // Nghiệm thu P-G34, ca 2: dòng «Chương N» gõ tay, và câu văn bắt đầu bằng «Chương 5».
    #[test]
    fn recognizes_typed_chapter_lines() {
        for (text, number, title) in [
            ("Chương 1", "1", ""),
            ("CHƯƠNG 12: Cầu Bến Gió", "12", "Cầu Bến Gió"),
            ("Hồi thứ ba", "3", ""),
            ("Chapter 4", "4", ""),
            ("  chương hai mươi mốt – Lũ  ", "21", "Lũ"),
            ("Chương một trăm linh ba. Đò đêm", "103", "Đò đêm"),
            ("Chương mười lăm", "15", ""),
            ("Chương XIV\nĐò đêm", "14", "Đò đêm"),
            ("Chương 007 Cầu Bến Gió", "7", "Cầu Bến Gió"),
            ("Chapter Twenty-One: Rain", "21", "Rain"),
            ("Chương 12.5: Lũ", "12.5", "Lũ"),
            ("第三章 雨", "三", "雨"),
            ("제3장 비", "3", "비"),
        ] {
            assert_eq!(
                paragraph(text),
                Some((LabelKind::Chapter, number.into(), title.into())),
                "{text}"
            );
        }
        for text in [
            "Chương 5 của đời anh bắt đầu từ bến đò.",
            "Chương 5 Minh đọc xong thì bỏ sách xuống.",
            "Chương 5. Anh gấp sách lại. Trời đã tối.",
            "Hồi ba Lan còn nhỏ",
            "Hồi năm 1990",
            "Hồi 5 tuổi",
            "Chương trình tối nay",
            "Phần thưởng",
            "Phần một bài hát",
            "Chương",
            "Chương di cư",
        ] {
            assert_eq!(paragraph(text), None, "{text}");
        }
        assert!(paragraph_label(&format!("Chương 1: {}", "a".repeat(200)), 200).is_none());
    }

    // Nghiệm thu P-G34, ca 3: Quyển, và loại Chương theo chữ ở đầu tên.
    #[test]
    fn recognizes_volumes_and_chapter_kinds() {
        assert_eq!(
            paragraph("Phần hai"),
            Some((LabelKind::Volume, "2".into(), String::new()))
        );
        assert_eq!(
            paragraph("Quyển 1 – Mùa gió"),
            Some((LabelKind::Volume, "1".into(), "Mùa gió".into()))
        );
        let label = |text| heading_label(text).map(|label| (label.kind, label.title.to_owned()));
        assert_eq!(
            label("Ngoại truyện 2: Đêm hội"),
            Some((LabelKind::Side, "Đêm hội".into()))
        );
        assert_eq!(
            label("Ngoại truyện: Đêm hội"),
            Some((LabelKind::Side, "Đêm hội".into()))
        );
        assert_eq!(
            label("Phụ lục bảng tên"),
            Some((LabelKind::Appendix, "Phụ lục bảng tên".into()))
        );
        assert_eq!(label("Chương 5 của đời anh"), None);
    }

    // Ca kề bên của ca 1, 2: chỉ bỏ dấu ngăn, không bỏ dấu thuộc về tên.
    #[test]
    fn strips_one_separator_only() {
        for (text, title) in [
            ("Chương 7: ...Và gió", "...Và gió"),
            ("Chương 7: …Và gió", "…Và gió"),
            ("Chương 7 ...Và gió", "...Và gió"),
            ("Chương 7\n...Và gió", "...Và gió"),
            ("Chương 8: -5 độ", "-5 độ"),
            ("Chương 8. -5 độ", "-5 độ"),
            ("Chương 9: – Ai đó?", "– Ai đó?"),
            ("Chương 1. – Lũ", "Lũ"),
            ("Chương 1.: Lũ", "Lũ"),
            ("Chương 1 -- Lũ", "Lũ"),
            ("Chương 1 – Lũ", "Lũ"),
            ("Chương 1-Lũ", "Lũ"),
            ("Chương 1. Lũ", "Lũ"),
            ("Chương 1 | Lũ", "Lũ"),
            ("Chương 1:", ""),
            ("Chương 1 –", ""),
            ("Chương 1...", ""),
        ] {
            let heading = heading_label(text).map(|label| label.title);
            assert_eq!(heading, Some(title), "{text}");
            let paragraph = paragraph(text).map(|(_, _, title)| title);
            assert_eq!(paragraph.as_deref(), Some(title), "{text}");
        }
        assert_eq!(
            heading_label("Ngoại truyện: ...Và gió").map(|label| label.title),
            Some("...Và gió")
        );
        assert_eq!(paragraph("Chương 5... Anh ngừng đọc!"), None);
    }

    #[test]
    fn recognizes_scene_breaks() {
        for text in ["***", "* * *", "---", "#", " # # # ", "___"] {
            assert!(is_scene_break(text), "{text}");
        }
        for text in ["", "**", "-", "—", "* a *", "*-*", "…"] {
            assert!(!is_scene_break(text), "{text}");
        }
    }

    #[test]
    fn writes_and_reads_roman_numerals() {
        for value in 1..400 {
            assert_eq!(roman(&roman_numeral(value)), Some(value));
        }
        assert_eq!(roman("IIII"), None);
        assert_eq!(roman("Vi"), None);
    }
}
