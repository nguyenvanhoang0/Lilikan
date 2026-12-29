//! Cỡ kho, chữ của từng bản văn và bộ đếm độc lập với N5.

use serde_json::{Value, json};
use uuid::Uuid;

use super::words::{RARE_PHRASE, Random, Vocabulary};

/// Một cỡ kho. Cùng cỡ và cùng hạt giống thì cùng nội dung.
#[derive(Clone, Copy, Debug)]
pub struct Size {
    pub name: &'static str,
    pub seed: u64,
    pub docs: usize,
    pub words: usize,
    pub stories: usize,
    /// Số Chương của Truyện lớn nhất; các bản còn lại chia cho những Truyện khác.
    pub largest_story: usize,
    pub long_chapter_words: usize,
    /// Cứ bấy nhiêu bản văn thì một bản có cụm hiếm.
    pub rare_every: usize,
}

const SEED: u64 = 20_261_228;

impl Size {
    pub const SMALL: Self = Self {
        name: "small",
        seed: SEED,
        docs: 200,
        words: 200_000,
        stories: 10,
        largest_story: 30,
        long_chapter_words: 5_000,
        rare_every: 240,
    };
    pub const MEDIUM: Self = Self {
        name: "medium",
        docs: 2_000,
        words: 2_000_000,
        largest_story: 300,
        long_chapter_words: 10_000,
        ..Self::SMALL
    };
    pub const LARGE: Self = Self {
        name: "large",
        docs: 20_000,
        words: 20_000_000,
        largest_story: 3_000,
        long_chapter_words: 100_000,
        ..Self::SMALL
    };
    /// Đối chiếu 12 §4: cả 20.000 bản là Chương của một Truyện.
    pub const LARGE_SINGLE_STORY: Self = Self {
        name: "large_single_story",
        stories: 1,
        largest_story: 20_000,
        ..Self::LARGE
    };

    /// Số Chương của từng Truyện, Truyện lớn nhất đứng đầu.
    pub fn chapters_per_story(&self) -> Vec<usize> {
        let others = self.stories - 1;
        let rest = self.docs - self.largest_story;
        let mut chapters = vec![self.largest_story];
        chapters
            .extend((0..others).map(|story| rest / others + usize::from(story < rest % others)));
        assert_eq!(chapters.iter().sum::<usize>(), self.docs);
        chapters
    }

    /// Chương dài nằm giữa Truyện lớn nhất.
    pub fn long_doc(&self) -> usize {
        self.largest_story / 2
    }

    /// Số từ của một bản, lệch tối đa một phần tư quanh mức trung bình. Hai bản liền nhau bù cho
    /// nhau để tổng đúng bằng `words`.
    fn words_in(&self, doc: usize) -> usize {
        if doc == self.long_doc() {
            return self.long_chapter_words;
        }
        // Bỏ Chương dài ra khỏi dãy để các cặp không bị lệch.
        let position = doc - usize::from(doc > self.long_doc());
        let ordinary = self.docs - 1;
        let rest = self.words - self.long_chapter_words;
        let base = rest / ordinary + usize::from(position < rest % ordinary);
        let pair = position / 2;
        if pair * 2 + 1 == ordinary {
            return base;
        }
        let shift = Random::for_doc(!self.seed, pair).between(0, rest / ordinary / 4);
        if position.is_multiple_of(2) {
            base + shift
        } else {
            base - shift
        }
    }

    pub fn has_rare_phrase(&self, doc: usize) -> bool {
        doc.is_multiple_of(self.rare_every)
    }
}

/// Chữ của một bản văn, chia theo đoạn.
pub struct Manuscript {
    paragraphs: Vec<(Uuid, String)>,
}

impl Manuscript {
    pub fn write(size: &Size, vocabulary: &Vocabulary, doc: usize) -> Self {
        let mut random = Random::for_doc(size.seed, doc);
        let mut left = size.words_in(doc);
        let mut paragraphs = Vec::new();
        while left > 0 {
            let id = Uuid::from_u64_pair(random.next(), random.next());
            let count = random.between(20, 80).min(left);
            left -= count;
            let mut words: Vec<_> = (0..count).map(|_| vocabulary.pick(&mut random)).collect();
            let rare = paragraphs.is_empty() && size.has_rare_phrase(doc);
            if rare {
                assert!(count >= RARE_PHRASE.len(), "first paragraph too short");
                words[..RARE_PHRASE.len()].copy_from_slice(&RARE_PHRASE);
            }
            // Một nửa số cụm hiếm bị dấu phẩy chen giữa: FTS bỏ dấu câu nên vẫn phải khớp.
            let comma = rare && (doc / size.rare_every) % 2 == 1;
            paragraphs.push((id, punctuate(&words, comma, &mut random)));
        }
        Self { paragraphs }
    }

    /// Đoạn viết tay cho ca kiểm bộ đếm.
    pub fn from_texts(texts: &[&str]) -> Self {
        let paragraphs = texts.iter().map(|text| (Uuid::nil(), (*text).to_owned()));
        Self {
            paragraphs: paragraphs.collect(),
        }
    }

    pub fn texts(&self) -> impl Iterator<Item = &str> {
        self.paragraphs.iter().map(|(_, text)| text.as_str())
    }

    pub fn content(&self) -> Value {
        let paragraphs: Vec<_> = self
            .paragraphs
            .iter()
            .map(|(id, text)| paragraph(*id, text))
            .collect();
        json!({ "type": "doc", "content": paragraphs })
    }
}

/// Một đoạn văn theo schema nội dung.
pub fn paragraph(id: Uuid, text: &str) -> Value {
    json!({
        "type": "paragraph",
        "attrs": { "id": id },
        "content": [{ "type": "text", "text": text }]
    })
}

/// Ghép từ thành câu 6 đến 18 từ, viết hoa đầu câu, thỉnh thoảng có dấu phẩy.
fn punctuate(words: &[&str], comma_in_phrase: bool, random: &mut Random) -> String {
    let mut text = String::new();
    let mut sentence_left = random.between(6, 18);
    let mut starts_sentence = true;
    for (index, word) in words.iter().enumerate() {
        if index > 0 {
            text.push(' ');
        }
        let mut letters = word.chars();
        match letters.next() {
            Some(first) if starts_sentence => text.extend(first.to_uppercase()),
            Some(first) => text.push(first),
            None => {}
        }
        text.push_str(letters.as_str());
        sentence_left -= 1;
        starts_sentence = sentence_left == 0 || index + 1 == words.len();
        if starts_sentence {
            text.push(['.', '.', '.', '?', '!', '…'][random.between(0, 5)]);
            sentence_left = random.between(6, 18);
        } else if (comma_in_phrase && index == 1) || random.between(1, 12) == 1 {
            text.push(',');
        }
    }
    text
}

/// Bỏ dấu bằng bảng chữ cái viết tay. Không mượn hàm của N5, để bộ đếm bắt được lỗi của N5.
fn plain_letter(letter: char) -> char {
    match letter {
        'à' | 'á' | 'ả' | 'ã' | 'ạ' | 'ă' | 'ằ' | 'ắ' | 'ẳ' | 'ẵ' | 'ặ' | 'â' | 'ầ' | 'ấ' | 'ẩ'
        | 'ẫ' | 'ậ' => 'a',
        'è' | 'é' | 'ẻ' | 'ẽ' | 'ẹ' | 'ê' | 'ề' | 'ế' | 'ể' | 'ễ' | 'ệ' => 'e',
        'ì' | 'í' | 'ỉ' | 'ĩ' | 'ị' => 'i',
        'ò' | 'ó' | 'ỏ' | 'õ' | 'ọ' | 'ô' | 'ồ' | 'ố' | 'ổ' | 'ỗ' | 'ộ' | 'ơ' | 'ờ' | 'ớ' | 'ở'
        | 'ỡ' | 'ợ' => 'o',
        'ù' | 'ú' | 'ủ' | 'ũ' | 'ụ' | 'ư' | 'ừ' | 'ứ' | 'ử' | 'ữ' | 'ự' => 'u',
        'ỳ' | 'ý' | 'ỷ' | 'ỹ' | 'ỵ' => 'y',
        'đ' => 'd',
        other => other,
    }
}

pub fn plain(text: &str) -> String {
    text.chars().map(plain_letter).collect()
}

/// Tách từ ở mọi ký tự không phải chữ hay số, rồi viết thường.
fn tokens(text: &str) -> Vec<String> {
    text.split(|letter: char| !letter.is_alphanumeric())
        .filter(|token| !token.is_empty())
        .map(str::to_lowercase)
        .collect()
}

/// Một truy vấn mẫu, đếm theo luật của Thiết kế SQLite §12.3: có dấu thì khớp đúng dấu,
/// không dấu thì khớp mọi dấu.
pub struct Pattern {
    tokens: Vec<String>,
    accented: bool,
}

impl Pattern {
    pub fn new(query: &str) -> Self {
        let tokens = tokens(query);
        assert!(!tokens.is_empty(), "sample query has no words");
        let accented = tokens.iter().any(|token| plain(token) != *token);
        Self { tokens, accented }
    }
}

/// Số **đoạn** và số Chương có truy vấn, không phải số lần xuất hiện.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    pub segments: u64,
    pub chapters: u64,
}

/// Đếm mọi mẫu trong một bản văn rồi cộng vào `tallies`. Trả số từ của bản đó.
pub fn count(manuscript: &Manuscript, patterns: &[Pattern], tallies: &mut [Tally]) -> usize {
    let mut words = 0;
    let mut segments = vec![0; patterns.len()];
    for text in manuscript.texts() {
        let exact = tokens(text);
        let folded: Vec<_> = exact.iter().map(|token| plain(token)).collect();
        words += exact.len();
        for (pattern, segments) in patterns.iter().zip(&mut segments) {
            let source = if pattern.accented { &exact } else { &folded };
            let found = source
                .windows(pattern.tokens.len())
                .any(|window| window == pattern.tokens);
            *segments += u64::from(found);
        }
    }
    for (tally, segments) in tallies.iter_mut().zip(segments) {
        tally.segments += segments;
        tally.chapters += u64::from(segments > 0);
    }
    words
}
