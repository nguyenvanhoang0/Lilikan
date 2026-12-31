//! Bộ phân tích tiếng Việt của chỉ mục FTS5, theo Thiết kế SQLite §12.3.

use unicode_general_category::{GeneralCategory, get_general_category};
use unicode_normalization::{
    UnicodeNormalization,
    char::{compose, decompose_canonical},
};

// Giá trị chốt trong tham_so_mac_dinh.toml [tim], đối chiếu trong bộ thử.
pub(super) const ANALYZER_VERSION: i64 = 2;

/// Luật phân tích theo phiên bản ghi trong chỉ mục. Phiên bản 2 quy hai cách đặt dấu thanh về một.
/// Giữ luật phiên bản 1 vì chỉ mục cũ còn phải đọc được trong lúc dựng lại, và mãi mãi ở kho chỉ đọc
/// (phiếu P-G16). Cột không dấu giống nhau ở mọi phiên bản.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Analyzer {
    unifies_tone_marks: bool,
}

impl Analyzer {
    /// Luật dùng khi ghi chỉ mục.
    pub(super) const CURRENT: Self = Self {
        unifies_tone_marks: true,
    };

    /// `None` với phiên bản lạ, nên không đọc nhầm chỉ mục do bản mới hơn ghi.
    pub(super) fn for_version(version: i64) -> Option<Self> {
        match version {
            1 => Some(Self {
                unifies_tone_marks: false,
            }),
            ANALYZER_VERSION => Some(Self::CURRENT),
            _ => None,
        }
    }

    /// Khóa của cột giữ dấu. Phép quy không đổi số ký tự so với NFC.
    pub(super) fn accented(self, text: &str) -> String {
        if self.unifies_tone_marks {
            unify_tone_marks(text)
        } else {
            keep_accents(text)
        }
    }

    /// Khóa của cột mà truy vấn đang dò.
    pub(super) fn key(self, text: &str, folded: bool) -> String {
        if folded {
            fold_accents(text)
        } else {
            self.accented(text)
        }
    }
}

/// NFC rồi dời dấu thanh từ chữ đầu sang chữ sau trong «òa», «òe», «ùy», như `quy_cach_dat_dau`
/// của `bo_dau.py`.
fn unify_tone_marks(text: &str) -> String {
    let mut chars: Vec<char> = text.nfc().collect();
    for index in 0..chars.len().saturating_sub(1) {
        let vowel = chars[index + 1];
        // Loại sớm phần lớn chữ, khỏi tách dấu từng chữ của cả bản thảo khi dựng chỉ mục.
        if !matches!(vowel, 'a' | 'A' | 'e' | 'E' | 'y' | 'Y') {
            continue;
        }
        let Some((base, tone)) = split_tone(chars[index]) else {
            continue;
        };
        let in_table = match base {
            'o' | 'O' => !matches!(vowel, 'y' | 'Y'),
            'u' | 'U' => matches!(vowel, 'y' | 'Y'),
            _ => false,
        };
        // Chữ u sau q là phụ âm, nên «qúy» không phải «quý» viết theo cách kia.
        let after_q =
            matches!(base, 'u' | 'U') && index > 0 && matches!(chars[index - 1], 'q' | 'Q');
        // Chữ sau còn mang dấu không ghép được thì dời thêm một dấu sẽ thành chữ khác.
        let marked = chars.get(index + 2).is_some_and(|&next| is_mark(next));
        if in_table
            && !after_q
            && !marked
            && let Some(accented) = compose(vowel, tone)
        {
            chars[index] = base;
            chars[index + 1] = accented;
        }
    }
    chars.into_iter().collect()
}

/// Tách chữ có đúng một dấu là dấu thanh, như «ò» nhưng không phải «ồ».
fn split_tone(ch: char) -> Option<(char, char)> {
    let mut parts = ['\0'; 2];
    let mut count = 0;
    decompose_canonical(ch, |part| {
        if let Some(slot) = parts.get_mut(count) {
            *slot = part;
        }
        count += 1;
    });
    let [base, tone] = parts;
    let is_tone = matches!(
        tone,
        '\u{300}' | '\u{301}' | '\u{303}' | '\u{309}' | '\u{323}'
    );
    (count == 2 && is_tone).then_some((base, tone))
}

fn is_mark(ch: char) -> bool {
    get_general_category(ch) == GeneralCategory::NonspacingMark
}

/// Chuẩn hóa NFC và giữ nguyên cách đặt dấu. Nơi so chữ ngoài chỉ mục dùng hàm này; khóa của chỉ mục
/// lấy ở `Analyzer`.
pub fn keep_accents(text: &str) -> String {
    text.nfc().collect()
}

/// Bỏ dấu kết hợp loại Mn, đổi đ/Đ và dùng chữ thường Unicode theo `bo_dau.py`.
pub fn fold_accents(text: &str) -> String {
    let without_marks: String = text
        .nfd()
        .filter(|&ch| !is_mark(ch))
        .map(|ch| match ch {
            'đ' => 'd',
            'Đ' => 'D',
            other => other,
        })
        .collect();
    without_marks.to_lowercase().nfc().collect()
}

/// Cho biết truy vấn cần khớp dấu theo quy tắc tự chọn cột của bộ phân tích.
pub fn has_accents(text: &str) -> bool {
    fold_accents(text) != keep_accents(text).to_lowercase()
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;

    use unicode_normalization::UnicodeNormalization;

    use super::{ANALYZER_VERSION, Analyzer, fold_accents, has_accents, keep_accents};

    #[derive(Deserialize)]
    struct Fixtures {
        #[serde(rename = "phien_ban")]
        version: i64,
        #[serde(rename = "ca")]
        cases: Vec<Fixture>,
    }

    #[derive(Deserialize)]
    struct Fixture {
        #[serde(rename = "vao")]
        input: String,
        #[serde(rename = "giu_dau")]
        kept: String,
        #[serde(rename = "bo_dau")]
        folded: String,
        #[serde(rename = "co_dau")]
        accented: bool,
    }

    #[test]
    fn matches_all_accent_folding_fixtures() {
        // Nghiệm thu P-C04: cả ba trường của 17 ca chuẩn khớp bộ phân tích.
        let fixtures: Fixtures = serde_json::from_str(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/phat-trien/sqlite/bo_dau_mau.json"
        )))
        .unwrap();
        let defaults: toml::Value = toml::from_str(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/phat-trien/sqlite/tham_so_mac_dinh.toml"
        )))
        .unwrap();
        assert_eq!(fixtures.version, ANALYZER_VERSION);
        assert_eq!(
            defaults["tim"]["phien_ban_bo_phan_tich"]["gia_tri"].as_integer(),
            Some(ANALYZER_VERSION)
        );
        assert_eq!(fixtures.cases.len(), 17);
        for case in fixtures.cases {
            let kept = Analyzer::CURRENT.accented(&case.input);
            assert_eq!(kept, case.kept, "{:?}", case.input);
            assert_eq!(fold_accents(&case.input), case.folded, "{:?}", case.input);
            assert_eq!(has_accents(&case.input), case.accented, "{:?}", case.input);
        }
    }
    #[derive(Deserialize)]
    struct ToneFixtures {
        #[serde(rename = "phien_ban")]
        version: i64,
        #[serde(rename = "bang")]
        pairs: Vec<TonePair>,
        #[serde(rename = "ca")]
        cases: Vec<ToneFixture>,
    }

    #[derive(Deserialize)]
    struct TonePair {
        #[serde(rename = "dau_truoc")]
        old_style: String,
        #[serde(rename = "dau_sau")]
        new_style: String,
    }

    #[derive(Deserialize)]
    struct ToneFixture {
        #[serde(rename = "vao")]
        input: String,
        #[serde(rename = "quy")]
        unified: String,
    }

    // Nghiệm thu P-G16 ca 4, 5: bảng cặp và ca chuẩn dùng chung với `bo_dau.py` và giao diện.
    // Mọi cặp hai chữ khác ngoài bảng phải giữ nguyên, để bảng không thiếu và mã không quy thừa.
    #[test]
    fn unifies_exactly_the_shared_tone_table() {
        let fixtures: ToneFixtures = serde_json::from_str(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/phat-trien/sqlite/dat_dau_mau.json"
        )))
        .unwrap();
        assert_eq!(fixtures.version, ANALYZER_VERSION);
        let current = Analyzer::CURRENT;
        for case in &fixtures.cases {
            assert_eq!(
                current.accented(&case.input),
                case.unified,
                "{:?}",
                case.input
            );
            let nfd: String = case.input.nfd().collect();
            assert_eq!(current.accented(&nfd), case.unified, "NFD {:?}", case.input);
            assert_eq!(
                current.accented(&case.unified),
                case.unified,
                "{:?}",
                case.unified
            );
        }
        for pair in &fixtures.pairs {
            assert_eq!(current.accented(&pair.old_style), pair.new_style);
            assert_eq!(current.accented(&pair.new_style), pair.new_style);
        }
        let vowels = "aăâeêioôơuưy";
        let mut changed = 0;
        for base in vowels.chars() {
            for tone in ['\u{300}', '\u{301}', '\u{303}', '\u{309}', '\u{323}'] {
                for second in vowels.chars() {
                    let input: String = [base, tone, second].into_iter().nfc().collect();
                    let listed = fixtures.pairs.iter().find(|pair| pair.old_style == input);
                    let expected = listed.map_or(&input, |pair| &pair.new_style);
                    assert_eq!(&current.accented(&input), expected, "{input:?}");
                    changed += usize::from(listed.is_some());
                }
            }
        }
        assert_eq!(changed, fixtures.pairs.len());
    }

    // Nghiệm thu P-G16 ca 8: chỉ mục cũ đọc theo luật cũ, chỉ mục của bản mới hơn thì không đọc.
    #[test]
    fn picks_rules_by_index_version() {
        let old = Analyzer::for_version(1).unwrap();
        assert_eq!(old.accented("Hòa Hoa\u{300}"), "Hòa Hoà");
        assert_eq!(
            Analyzer::for_version(ANALYZER_VERSION),
            Some(Analyzer::CURRENT)
        );
        assert_eq!(keep_accents("Hòa"), "Hòa");
        for version in [0, ANALYZER_VERSION + 1] {
            assert_eq!(Analyzer::for_version(version), None);
        }
    }
}
