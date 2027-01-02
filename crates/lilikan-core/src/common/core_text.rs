//! Chữ do lõi và vỏ Windows sinh ra, hai cột Việt, Anh ở `core_text.toml` (P-U06).

use std::{collections::BTreeMap, sync::OnceLock};

use serde::Deserialize;

use super::{error::AppError, language::same_language};

/// Cột chữ: tiếng Việt, hoặc tiếng Anh cho mọi ngôn ngữ khác.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextLanguage {
    /// Cột tiếng Việt.
    #[default]
    Vietnamese,
    /// Cột tiếng Anh.
    English,
}

impl TextLanguage {
    /// Cột của một thẻ BCP 47. Thẻ rỗng hoặc lạ dùng tiếng Anh.
    pub fn of_tag(tag: &str) -> Self {
        if same_language(tag, "vi") {
            Self::Vietnamese
        } else {
            Self::English
        }
    }

    /// Thẻ của cột.
    pub fn tag(self) -> &'static str {
        match self {
            Self::Vietnamese => "vi",
            Self::English => "en",
        }
    }

    /// Cột còn lại.
    pub(crate) fn other(self) -> Self {
        match self {
            Self::Vietnamese => Self::English,
            Self::English => Self::Vietnamese,
        }
    }
}

/// Một câu ở hai ngôn ngữ.
#[derive(Debug, Deserialize)]
pub struct Text([String; 2]);

impl Text {
    /// Câu ở cột `language`.
    pub fn get(&self, language: TextLanguage) -> &str {
        let [vietnamese, english] = &self.0;
        match language {
            TextLanguage::Vietnamese => vietnamese,
            TextLanguage::English => english,
        }
    }

    /// Cột có đúng câu `text`. Trống khi không cột nào khớp.
    pub(crate) fn language_of(&self, text: &str) -> Option<TextLanguage> {
        [TextLanguage::Vietnamese, TextLanguage::English]
            .into_iter()
            .find(|language| self.get(*language) == text)
    }

    /// `text` là câu này ở một trong hai cột.
    pub(crate) fn matches(&self, text: &str) -> bool {
        self.language_of(text).is_some()
    }
}

/// Câu theo mã.
pub(crate) type TextByCode = BTreeMap<String, Text>;

/// Tên hai chiều của một loại quan hệ mẫu.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RelationTypeText {
    pub name: Text,
    pub inverse: Option<Text>,
}

/// Hai biến thể của loại mẫu `parent`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RelationVariantText {
    pub biological: Text,
    pub adoptive: Text,
}

/// Chữ của Wiki ngoài danh mục.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct WikiText {
    /// Tên mục nhận bài của hồ sơ vừa gộp, có `{title}`.
    pub merged_section: Text,
}

/// Chữ trong nhãn lịch.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CalendarText {
    /// Đứng ngay sau số năm đếm lùi.
    pub before_anchor: Text,
    /// Tên tháng nhuận, có `{name}`.
    pub leap_name: Text,
    /// Dấu nhóm nghìn.
    pub thousands_mark: Text,
}

/// Chữ ở tệp xuất.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ExportText {
    /// Dòng đầu của Chương chưa tên, có `{number}`.
    pub numbered_chapter: Text,
    pub untitled: Text,
    /// Thay tên không còn chữ nào dùng được làm tên tệp.
    pub unreadable_title: Text,
    pub side_prefix: Text,
    pub unnumbered_prefix: Text,
    pub archived_prefix: Text,
    pub missing_target_name: Text,
}

/// Chữ ở lượt nhập tệp.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ImportText {
    /// Tên mốc đầu của bài, có `{name}` là tên tệp.
    pub version_label: Text,
}

/// Chữ của hộp Windows, dùng khi giao diện không tự vẽ được.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShellText {
    /// Loại tệp ở hộp mở gói.
    pub package_or_zip_filter: Text,
    /// Loại tệp ở hộp lưu gói.
    pub package_filter: Text,
    /// Loại tệp ở hộp chọn bản thảo để nhập.
    pub manuscript_filter: Text,
    /// Tiêu đề cửa sổ Sự cố.
    pub incident_window: Text,
    /// Tiêu đề hộp báo giao diện lỗi lặp lại.
    pub crash_title: Text,
    /// Nội dung của hộp đó, có `{count}`.
    pub crash_body: Text,
    /// Cách xử lý, đứng sau nội dung.
    pub crash_detail: Text,
    /// Nút mở thư mục báo lỗi.
    pub crash_logs: Text,
    /// Nút mở lại giao diện.
    pub crash_retry: Text,
    /// Nút thoát.
    pub crash_quit: Text,
    /// Tiêu đề hộp báo app không phản hồi.
    pub hang_title: Text,
    /// Nội dung của hộp đó.
    pub hang_body: Text,
    /// Nút mở lại giao diện.
    pub hang_reload: Text,
    /// Nút đợi thêm.
    pub hang_wait: Text,
}

/// Cả tệp `core_text.toml`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CoreText {
    pub(crate) relation_type: BTreeMap<String, RelationTypeText>,
    pub(crate) relation_variant: RelationVariantText,
    pub(crate) wiki_type: TextByCode,
    pub(crate) wiki_section: TextByCode,
    pub(crate) wiki_field: TextByCode,
    pub(crate) gender_option: TextByCode,
    pub(crate) scene_type: TextByCode,
    pub(crate) chapter_kind: TextByCode,
    pub(crate) wiki: WikiText,
    pub(crate) calendar: CalendarText,
    pub(crate) export: ExportText,
    pub(crate) import: ImportText,
    /// Chữ của vỏ Windows.
    pub shell: ShellText,
}

/// Bảng chữ, đọc một lần. Tệp nhúng hỏng trả `internal.bug`.
pub fn core_text() -> Result<&'static CoreText, AppError> {
    static TEXT: OnceLock<Result<CoreText, AppError>> = OnceLock::new();
    TEXT.get_or_init(|| {
        toml::from_str(include_str!("core_text.toml"))
            .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))
    })
    .as_ref()
    .map_err(Clone::clone)
}

/// Câu của một mã. Mã thiếu trong bảng trả `internal.bug`.
pub(crate) fn by_code<'a, T>(
    table: &'a BTreeMap<String, T>,
    code: &str,
) -> Result<&'a T, AppError> {
    table
        .get(code)
        .ok_or_else(|| AppError::new("internal.bug").with_detail(format!("No text for {code}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn catalog() -> toml::Table {
        include_str!("../../../../docs/phat-trien/sqlite/danh_muc_ma.toml")
            .parse()
            .unwrap()
    }

    fn vietnamese(table: &TextByCode) -> BTreeMap<&str, &str> {
        table
            .iter()
            .map(|(code, text)| (code.as_str(), text.get(TextLanguage::Vietnamese)))
            .collect()
    }

    // Hợp đồng của P-U06: bảng chữ không lệch danh mục, mã mới trong danh mục phải có chữ ở đây.
    #[test]
    fn the_vietnamese_column_matches_the_catalog() {
        let catalog = catalog();
        let text = core_text().unwrap();
        let names = |table: &str| -> BTreeMap<String, String> {
            let rows = catalog[table].as_table().unwrap();
            let name =
                |row: &toml::Value| row.get("ten").unwrap_or(row).as_str().unwrap().to_owned();
            rows.iter()
                .map(|(code, row)| (code.clone(), name(row)))
                .collect()
        };
        for (table, known) in [
            ("wiki_type", &text.wiki_type),
            ("wiki_section", &text.wiki_section),
            ("tl_scene_type", &text.scene_type),
        ] {
            let names = names(table);
            let names: BTreeMap<_, _> = names
                .iter()
                .map(|(c, n)| (c.as_str(), n.as_str()))
                .collect();
            assert_eq!(vietnamese(known), names, "{table}");
        }
        let suggestions = names("wiki_field_suggestion");
        let fields = vietnamese(&text.wiki_field);
        for (code, name) in &suggestions {
            assert_eq!(fields.get(code.as_str()), Some(&name.as_str()), "{code}");
        }
        let genders = catalog["m02"]["attribute"]["gender_code"]
            .as_array()
            .unwrap();
        for code in genders {
            by_code(&text.gender_option, code.as_str().unwrap()).unwrap();
        }
    }

    // Hộp Windows và trang Sự cố nói cùng một câu.
    #[test]
    fn the_shell_text_matches_the_interface() {
        let read = |json: &str| -> BTreeMap<String, String> { serde_json::from_str(json).unwrap() };
        let vietnamese = read(include_str!("../../../../app/src/lib/i18n/vi.json"));
        let english = read(include_str!("../../../../app/src/lib/i18n/en.json"));
        let shell = &core_text().unwrap().shell;
        for (key, text) in [
            ("incident.window.title", &shell.incident_window),
            ("incident.ui_crash_repeated.title", &shell.crash_title),
            ("incident.ui_crash_repeated.body", &shell.crash_body),
            ("incident.ui_crash_repeated.detail", &shell.crash_detail),
            ("incident.ui_crash_repeated.logs", &shell.crash_logs),
            ("incident.ui_crash_repeated.retry", &shell.crash_retry),
            ("incident.ui_crash_repeated.quit", &shell.crash_quit),
            ("incident.ui_not_responding.title", &shell.hang_title),
            ("incident.ui_not_responding.body", &shell.hang_body),
            ("incident.ui_not_responding.reload", &shell.hang_reload),
            ("incident.ui_not_responding.wait", &shell.hang_wait),
        ] {
            assert_eq!(text.get(TextLanguage::Vietnamese), vietnamese[key], "{key}");
            assert_eq!(text.get(TextLanguage::English), english[key], "{key}");
        }
    }

    // Câu Anh có đủ tham số của câu Việt và không còn chữ Việt.
    #[test]
    fn every_sentence_has_both_columns() {
        fn check(path: &str, value: &toml::Value) {
            match value {
                toml::Value::Table(table) => {
                    for (key, value) in table {
                        check(&format!("{path}.{key}"), value);
                    }
                }
                toml::Value::Array(pair) => {
                    let [vietnamese, english] = pair.as_slice() else {
                        panic!("{path}: expected two columns");
                    };
                    let [vietnamese, english] =
                        [vietnamese, english].map(|text| text.as_str().unwrap());
                    assert!(!vietnamese.is_empty() && !english.is_empty(), "{path}");
                    let parameter = |text: &str| {
                        text.split_once('{')
                            .and_then(|(_, rest)| rest.split_once('}'))
                            .map(|(name, _)| name.to_owned())
                    };
                    assert_eq!(parameter(vietnamese), parameter(english), "{path}");
                    let plain = |c: char| c.is_ascii() || "·“”’".contains(c);
                    assert!(english.chars().all(plain), "{path}: {english}");
                }
                _ => panic!("{path}: expected a pair"),
            }
        }
        let table: toml::Value = toml::from_str(include_str!("core_text.toml")).unwrap();
        check("", &table);
    }

    #[test]
    fn only_vietnamese_tags_use_the_vietnamese_column() {
        for (tag, language) in [
            ("vi", TextLanguage::Vietnamese),
            ("VI-vn", TextLanguage::Vietnamese),
            ("en-US", TextLanguage::English),
            ("ja", TextLanguage::English),
            ("", TextLanguage::English),
        ] {
            assert_eq!(TextLanguage::of_tag(tag), language, "{tag}");
        }
    }
}
