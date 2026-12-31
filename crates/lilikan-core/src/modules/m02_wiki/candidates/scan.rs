//! Dò tên hồ sơ trong chữ của một đoạn. Hàm thuần: không đọc kho, không biết quyết định đã có.

use std::{
    cmp::Reverse,
    collections::{BTreeMap, HashMap},
};

use unicode_normalization::char::is_combining_mark;
use uuid::Uuid;

use crate::foundation::n5_search::keep_accents;

/// Vì sao một chỗ khớp tên mà chưa chắc là hồ sơ đó. Thứ tự khai báo là thứ tự xét.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Doubt {
    /// Tên viết hoa mà bài viết thường: «lan can».
    Lowercase,
    /// Tiếng liền sau cũng viết hoa: «Lan Anh».
    LongerName,
    /// Tên một tiếng đứng đầu câu, nơi tiếng nào cũng viết hoa.
    SentenceStart,
}

/// Một chỗ khớp tên. Vị trí là số Unicode scalar trên chữ gốc của đoạn, như biên neo của N3.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Hit {
    pub start: usize,
    pub end: usize,
    /// Mọi hồ sơ có tên này, theo ID. Trống lý do là khớp chắc.
    pub profiles: BTreeMap<Uuid, Option<Doubt>>,
}

/// Tên đã tách tiếng của mọi hồ sơ trong Truyện.
#[derive(Default)]
pub(super) struct NameIndex {
    /// Số tiếng của các tên bắt đầu bằng tiếng này, dài trước.
    lengths: HashMap<String, Vec<usize>>,
    names: HashMap<String, Vec<Name>>,
}

struct Name {
    profile: Uuid,
    /// Tiếng nào của tên có chữ hoa.
    capitals: Vec<bool>,
}

struct Word {
    start: usize,
    end: usize,
    /// NFC, chữ thường, giữ dấu.
    key: String,
    /// Chữ ngăn với tiếng trước. Khoảng trắng gộp thành một dấu cách; xuống dòng không nối tên.
    gap: String,
    capital: bool,
    starts_upper: bool,
}

impl NameIndex {
    pub(super) fn new<'a>(names: impl IntoIterator<Item = (Uuid, &'a str)>) -> Self {
        let mut index = Self::default();
        for (profile, name) in names {
            let words = words(name);
            // Tên một chữ cái khớp khắp nơi nên không tìm.
            let letters: usize = words.iter().map(|word| word.key.chars().count()).sum();
            let Some(first) = words.first().filter(|_| letters > 1) else {
                continue;
            };
            let lengths = index.lengths.entry(first.key.clone()).or_default();
            if !lengths.contains(&words.len()) {
                lengths.push(words.len());
                lengths.sort_unstable_by_key(|length| Reverse(*length));
            }
            index.names.entry(joined(&words)).or_default().push(Name {
                profile,
                capitals: words.iter().map(|word| word.capital).collect(),
            });
        }
        index
    }

    /// Mọi chỗ khớp, theo vị trí, không chồng nhau. Tên dài thắng tên ngắn nằm trong nó.
    pub(super) fn scan(&self, text: &str) -> Vec<Hit> {
        let words = words(text);
        let mut hits = Vec::new();
        let mut letters: Option<Vec<char>> = None;
        let mut at = 0;
        while at < words.len() {
            let found = self
                .lengths
                .get(&words[at].key)
                .into_iter()
                .flatten()
                .find_map(|&length| {
                    let part = words.get(at..at + length)?;
                    Some((part, self.names.get(&joined(part))?))
                });
            let Some((part, names)) = found else {
                at += 1;
                continue;
            };
            let next = words.get(at + part.len());
            let (start, end) = (part[0].start, part[part.len() - 1].end);
            let mut starts_sentence = || {
                let letters = letters.get_or_insert_with(|| text.chars().collect());
                is_sentence_start(&letters[..start])
            };
            let mut profiles = BTreeMap::new();
            for name in names {
                let doubt = doubt(part, next, name, &mut starts_sentence);
                profiles
                    .entry(name.profile)
                    .and_modify(|known| {
                        if certainty(doubt) < certainty(*known) {
                            *known = doubt;
                        }
                    })
                    .or_insert(doubt);
            }
            hits.push(Hit {
                start,
                end,
                profiles,
            });
            at += part.len();
        }
        hits
    }
}

/// Một hồ sơ có thể có hai tên chỉ khác chữ hoa; giữ tên cho kết quả chắc nhất.
fn certainty(doubt: Option<Doubt>) -> u8 {
    match doubt {
        None => 0,
        Some(Doubt::SentenceStart) => 1,
        Some(Doubt::LongerName) => 2,
        Some(Doubt::Lowercase) => 3,
    }
}

fn doubt(
    part: &[Word],
    next: Option<&Word>,
    name: &Name,
    starts_sentence: &mut impl FnMut() -> bool,
) -> Option<Doubt> {
    // Tên vốn viết thường («ông hàng xóm») không xét chữ hoa.
    if !name.capitals.contains(&true) {
        return None;
    }
    // «ông Sáu» giữa câu là cách viết đúng của Ông Sáu, nên tiếng đầu của tên dài không xét.
    let free = usize::from(part.len() > 1);
    if part
        .iter()
        .zip(&name.capitals)
        .skip(free)
        .any(|(word, capital)| *capital && !word.capital)
    {
        return Some(Doubt::Lowercase);
    }
    if next.is_some_and(|word| word.gap == " " && word.starts_upper) {
        return Some(Doubt::LongerName);
    }
    (part.len() == 1 && starts_sentence()).then_some(Doubt::SentenceStart)
}

/// Đầu câu là đầu đoạn hoặc sau dấu hết câu, bỏ qua khoảng trắng, ngoặc và gạch đầu dòng ở giữa.
fn is_sentence_start(before: &[char]) -> bool {
    before
        .iter()
        .rev()
        .find(|ch| !ch.is_whitespace() && !"\"'“”‘’«»()[]{}-–—•*".contains(**ch))
        .is_none_or(|ch| matches!(ch, '.' | '!' | '?' | '…'))
}

fn joined(words: &[Word]) -> String {
    let mut text = String::new();
    for (index, word) in words.iter().enumerate() {
        if index > 0 {
            text.push_str(&word.gap);
        }
        text.push_str(&word.key);
    }
    text
}

fn words(text: &str) -> Vec<Word> {
    let mut words: Vec<Word> = Vec::new();
    let mut gap = String::new();
    let mut word = String::new();
    let mut start = 0;
    let mut finish = |word: &mut String, gap: &mut String, start: usize, end: usize| {
        if !word.is_empty() {
            words.push(Word {
                start,
                end,
                key: keep_accents(word).to_lowercase(),
                gap: spacing(gap),
                capital: word.chars().any(char::is_uppercase),
                starts_upper: word.chars().next().is_some_and(char::is_uppercase),
            });
            word.clear();
            gap.clear();
        }
    };
    let mut length = 0;
    for (at, ch) in text.chars().enumerate() {
        if ch.is_alphanumeric() || (!word.is_empty() && is_combining_mark(ch)) {
            if word.is_empty() {
                start = at;
            }
            word.push(ch);
        } else {
            finish(&mut word, &mut gap, start, at);
            gap.push(ch);
        }
        length = at + 1;
    }
    finish(&mut word, &mut gap, start, length);
    words
}

fn spacing(gap: &str) -> String {
    if !gap.contains('\n') && !gap.is_empty() && gap.chars().all(char::is_whitespace) {
        " ".into()
    } else {
        gap.into()
    }
}
