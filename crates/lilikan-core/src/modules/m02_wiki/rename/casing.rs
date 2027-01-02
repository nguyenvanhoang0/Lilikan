//! Kiểu hoa thường của tên ở từng chỗ, để chữ mới viết theo.

/// Cách viết hoa của chữ đang có trong bài, so với tên của hồ sơ.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Casing {
    /// Tiếng đầu viết thường: «ông Sáu» giữa câu.
    Lower,
    /// Tiếng đầu viết hoa: «Ông Sáu» đầu câu.
    Upper,
    /// Cả cụm viết hoa: «ÔNG SÁU».
    AllUpper,
}

impl Casing {
    /// Tên vốn viết hoa cả («AI») hay chỉ có một chữ cái («Ý») thì chữ hoa là của chính tên, không phải kiểu viết.
    pub(super) fn of(text: &str, name: &str) -> Self {
        let cased = |text: &str| {
            text.chars()
                .filter(|c| c.is_lowercase() || c.is_uppercase())
                .count()
        };
        let all_upper = |text: &str| !text.chars().any(char::is_lowercase) && cased(text) > 1;
        if all_upper(text) && !all_upper(name) {
            return Self::AllUpper;
        }
        match text.chars().find(|c| c.is_alphabetic()) {
            Some(first) if first.is_lowercase() => Self::Lower,
            _ => Self::Upper,
        }
    }

    /// Viết `name` theo kiểu của `text`. Khoảng trắng ở hai đầu `text` được giữ.
    pub(super) fn apply(self, text: &str, name: &str) -> String {
        let name = name.trim();
        let cased = match self {
            Self::AllUpper => name.to_uppercase(),
            Self::Lower => first_letter(name, |c| c.to_lowercase().collect()),
            Self::Upper => first_letter(name, |c| c.to_uppercase().collect()),
        };
        let lead = text.len() - text.trim_start().len();
        let tail = text.trim_end().len();
        format!("{}{cased}{}", &text[..lead], &text[tail.max(lead)..])
    }
}

/// Đổi đúng chữ cái đầu tiên, kể cả khi tên mở đầu bằng dấu câu.
fn first_letter(name: &str, change: impl Fn(char) -> String) -> String {
    match name.char_indices().find(|(_, c)| c.is_alphabetic()) {
        Some((at, c)) => format!("{}{}{}", &name[..at], change(c), &name[at + c.len_utf8()..]),
        None => name.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Bảng ca 4, dùng chung với phần xem trước của màn.
    #[test]
    fn follows_the_shared_casing_cases() {
        let cases: Vec<(String, String, String, String)> = serde_json::from_str(include_str!(
            "../../../../../../app/tests/fixtures/p-f21/casing.json"
        ))
        .unwrap();
        assert!(cases.len() > 8);
        for (old, found, new, expected) in cases {
            assert_eq!(
                Casing::of(&found, &old).apply(&found, &new),
                expected,
                "{old} / {found} / {new}"
            );
        }
    }
}
