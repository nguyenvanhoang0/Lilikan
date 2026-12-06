//! Bộ phân tích tiếng Việt của chỉ mục FTS5, theo Thiết kế SQLite §12.3.

use unicode_general_category::{GeneralCategory, get_general_category};
use unicode_normalization::UnicodeNormalization;

// Giá trị chốt trong tham_so_mac_dinh.toml [tim], đối chiếu trong bộ thử.
pub(super) const ANALYZER_VERSION: i64 = 1;

/// Chuẩn hóa NFC cho cột và truy vấn giữ dấu.
pub fn keep_accents(text: &str) -> String {
    text.nfc().collect()
}

/// Bỏ dấu kết hợp loại Mn, đổi đ/Đ và dùng chữ thường Unicode theo `bo_dau.py`.
pub fn fold_accents(text: &str) -> String {
    let without_marks: String = text
        .nfd()
        .filter(|&ch| get_general_category(ch) != GeneralCategory::NonspacingMark)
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

    use super::{ANALYZER_VERSION, fold_accents, has_accents, keep_accents};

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
            assert_eq!(keep_accents(&case.input), case.kept, "{:?}", case.input);
            assert_eq!(fold_accents(&case.input), case.folded, "{:?}", case.input);
            assert_eq!(has_accents(&case.input), case.accented, "{:?}", case.input);
        }
    }
}
