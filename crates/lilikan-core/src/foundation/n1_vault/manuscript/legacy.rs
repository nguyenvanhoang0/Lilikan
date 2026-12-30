//! Nhận ra chữ tiếng Việt ở bảng mã cũ (TCVN3, VNI-Windows) để báo, không tự chuyển (MHT-13).

use crate::{
    common::error::AppError,
    foundation::n1_vault::import::legacy::{tcvn3_word, vni_word},
};

/// Dấu hiệu đủ chắc khi gặp ở từ hai từ trở lên, như bộ kiểm gói.
const WORDS: usize = 2;

pub(super) fn legacy_error() -> AppError {
    AppError::new("io.legacy_encoding")
}

/// Byte không phải UTF-8: có dấu hiệu của bảng TCVN3 hoặc VNI-Windows.
pub(super) fn has_legacy_bytes(bytes: &[u8]) -> bool {
    let (mut tcvn3, mut vni) = (0, 0);
    for word in bytes.split(|byte| byte.is_ascii() && !byte.is_ascii_alphabetic()) {
        tcvn3 += usize::from(tcvn3_word(word));
        vni += usize::from(vni_word(word));
        if tcvn3 >= WORDS || vni >= WORDS {
            return true;
        }
    }
    false
}

/// Tệp UTF-8 nhưng chữ chép ra từ phông cũ, ví dụ «ch¬ng» hay «Chöông».
pub(super) fn has_legacy_text(text: &str) -> bool {
    let mut suspects = 0;
    for word in text.split_whitespace().filter(|word| !word.is_ascii()) {
        if word.chars().any(proves_unicode) {
            return false;
        }
        suspects += usize::from(broken_word(word));
    }
    suspects >= WORDS
}

/// Phông gõ chữ ở bảng mã cũ: `.VnTime`, `.VnTimeH`, `VNI-Times`…
pub(super) fn is_legacy_font(name: &str) -> bool {
    let name = name.trim().to_ascii_lowercase();
    name.starts_with(".vn") || name.starts_with("vni-")
}

/// Gom dấu hiệu của chữ gõ bằng phông cũ. Có tài liệu đã chuyển sang Unicode mà vẫn
/// giữ tên phông, nên tên phông một mình chưa đủ kết luận.
#[derive(Default)]
pub(super) struct FontScan {
    paragraph: Evidence,
    broken: bool,
    unclear: bool,
    proven: bool,
}

#[derive(Default)]
struct Evidence {
    proven: bool,
    broken: bool,
    accented: bool,
}

impl FontScan {
    pub(super) fn add(&mut self, text: &str) {
        for character in text.chars().filter(|character| !character.is_ascii()) {
            if proves_unicode(character) {
                self.paragraph.proven = true;
            } else if plain_vietnamese(character) {
                self.paragraph.accented = true;
            } else if matches!(character, '\u{a8}'..='\u{ff}' | '\u{f0a0}'..='\u{f0ff}')
                && !matches!(character, '«' | '»' | '·' | '°' | '\u{ad}' | '±' | '×')
            {
                self.paragraph.broken = true;
            }
        }
    }

    /// Hết một đoạn: đoạn có chữ chỉ Unicode mới có thì cả đoạn đã được chuyển.
    pub(super) fn end_paragraph(&mut self) {
        let paragraph = std::mem::take(&mut self.paragraph);
        self.proven |= paragraph.proven;
        self.broken |= paragraph.broken && !paragraph.proven;
        self.unclear |= paragraph.accented && !paragraph.proven;
    }

    pub(super) fn merge(&mut self, other: &Self) {
        self.broken |= other.broken;
        self.unclear |= other.unclear;
        self.proven |= other.proven;
    }

    pub(super) fn is_legacy(&self) -> bool {
        self.broken || (self.unclear && !self.proven)
    }
}

// Chữ tiếng Việt chỉ có ngoài Latin-1; bảng mã cũ không bao giờ sinh ra chúng.
fn proves_unicode(character: char) -> bool {
    matches!(character,
        'Ă' | 'ă' | 'Đ' | 'đ' | 'Ĩ' | 'ĩ' | 'Ũ' | 'ũ' | 'Ơ' | 'ơ' | 'Ư' | 'ư'
        | '\u{1ea0}'..='\u{1ef9}' | '\u{300}'..='\u{36f}')
}

fn plain_vietnamese(character: char) -> bool {
    matches!(
        character,
        'À'..='Ã' | 'È'..='Ê' | 'Ì' | 'Í' | 'Ò'..='Õ' | 'Ù' | 'Ú' | 'Ý'
            | 'à'..='ã' | 'è'..='ê' | 'ì' | 'í' | 'ò'..='õ' | 'ù' | 'ú' | 'ý'
    )
}

// Cặp chữ không có trong tiếng Việt Unicode, tiếng Pháp hay Đức thường gặp.
fn broken_word(word: &str) -> bool {
    let mut previous = None;
    for character in word.chars() {
        let after_letter = previous.is_some_and(|last: char| last.is_ascii_alphabetic());
        let after_vowel = matches!(previous, Some('a' | 'e' | 'A' | 'E'));
        if (after_letter && matches!(character, 'µ' | '¸' | '¶' | '¹' | '¨' | '¬'))
            || (after_vowel && matches!(character, 'á'..='å' | 'à' | 'è'..='ë' | 'ø' | 'ù' | 'û'))
            || (matches!(previous, Some('o' | 'O')) && matches!(character, 'ø' | 'ä' | 'ã' | 'å'))
        {
            return true;
        }
        previous = Some(character);
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    // Nghiệm thu P-G34, ca 11: chữ thường của nhiều thứ tiếng không bị nhận nhầm.
    #[test]
    fn ordinary_text_is_not_reported() {
        for text in [
            "Trời hoà, xoà, thuý, quá, bê, tê tê.",
            "Où est la façade? Août, naïve, créée.",
            "Über die Brücke, schön.",
            "«Chào» anh®, 5µm và 30°",
        ] {
            assert!(!has_legacy_text(text), "{text}");
        }
        assert!(has_legacy_text("lµ nh÷ng ng\u{ad}êi c¸ch xa"));
        assert!(has_legacy_text("laø nhöõng ngaøy xa"));
    }

    #[test]
    fn converted_text_in_an_old_font_is_accepted() {
        let mut scan = FontScan::default();
        for paragraph in ["Cà", "Những ngày xa", "là «hoà»"] {
            scan.add(paragraph);
            scan.end_paragraph();
        }
        assert!(!scan.is_legacy());
        scan.add("lµ thÕ");
        scan.end_paragraph();
        assert!(scan.is_legacy());
    }
}
