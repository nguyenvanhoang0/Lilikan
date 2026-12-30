//! Chủ đề của cửa sổ Sự cố: màu nền trước khi trang tải và tham số gửi qua địa chỉ (P-F28).

type Rgb = (u8, u8, u8);

/// `--color-bg` của năm chủ đề ở `tokens.css`; bộ thử so hai bên. `sys` không có ở đây vì đi theo Windows.
const BACKGROUNDS: [(&str, Rgb); 5] = [
    ("sang", (243, 245, 242)),
    ("nga", (250, 248, 240)),
    ("dong_co", (238, 242, 232)),
    ("giay_am", (244, 239, 227)),
    ("dark", (25, 35, 31)),
];

/// Màu nền của một mã chủ đề; mã lạ và `sys` trả rỗng.
pub(super) fn background(code: &str) -> Option<Rgb> {
    BACKGROUNDS
        .iter()
        .find(|(known, _)| *known == code)
        .map(|(_, color)| *color)
}

/// Địa chỉ và màu nền của cửa sổ Sự cố. Không có mã dùng được thì giữ nguyên địa chỉ, nơi gọi theo Windows.
pub(super) fn dress(query: &str, code: Option<&str>) -> (String, Option<Rgb>) {
    match code.and_then(|code| Some((code, background(code)?))) {
        Some((code, color)) => (format!("{query}&theme={code}"), Some(color)),
        None => (query.to_owned(), None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOKENS: &str = include_str!("../../../app/src/lib/ui/token/tokens.css");

    fn token_background(code: &str) -> String {
        // Khối riêng của chủ đề là khối đầu tiên có mã và khai `--color-bg`.
        TOKENS
            .split('}')
            .find(|block| {
                block.contains(&format!("[data-chu-de=\"{code}\"]"))
                    && block.contains("--color-bg:")
            })
            .and_then(|block| block.split("--color-bg:").nth(1))
            .and_then(|rest| rest.split(';').next())
            .map(|value| value.trim().to_owned())
            .unwrap()
    }

    #[test]
    fn f28_backgrounds_match_the_theme_tokens() {
        // Nghiệm thu P-F28 hàng 7: nền trước khi trang tải đúng `--color-bg` của từng chủ đề.
        for (code, (red, green, blue)) in BACKGROUNDS {
            assert_eq!(
                format!("#{red:02x}{green:02x}{blue:02x}"),
                token_background(code),
                "{code}"
            );
        }
        let catalog: toml::Table = include_str!("../../../docs/phat-trien/sqlite/danh_muc_ma.toml")
            .parse()
            .unwrap();
        let choices = catalog["setting"]["local"]["ui.theme"]["chon"]
            .as_array()
            .unwrap();
        let codes: Vec<_> = choices.iter().filter_map(toml::Value::as_str).collect();
        let known: Vec<_> = BACKGROUNDS.iter().map(|(code, _)| *code).collect();
        assert_eq!(codes, [&["sys"], known.as_slice()].concat());
    }

    #[test]
    fn f28_only_listed_codes_reach_the_address() {
        // Nghiệm thu P-F28 hàng 7: mã lạ, `sys` và kho chưa mở thì cửa sổ như trước.
        assert_eq!(
            dress("incident=crash&count=2", Some("giay_am")),
            (
                "incident=crash&count=2&theme=giay_am".to_owned(),
                Some((244, 239, 227))
            )
        );
        for code in [None, Some("sys"), Some("la_mat"), Some("dark&count=9")] {
            assert_eq!(
                dress("incident=unresponsive", code),
                ("incident=unresponsive".to_owned(), None)
            );
        }
    }

    #[test]
    fn f28_incident_windows_may_only_be_dragged() {
        // Nghiệm thu P-F28 hàng 8: quyền chỉ gồm kéo, chỉ cho `incident-*`.
        let capability: serde_json::Value =
            serde_json::from_str(include_str!("../../capabilities/incident.json")).unwrap();
        assert_eq!(capability["windows"], serde_json::json!(["incident-*"]));
        assert_eq!(
            capability["permissions"],
            serde_json::json!(["core:window:allow-start-dragging"])
        );
        let main: serde_json::Value =
            serde_json::from_str(include_str!("../../capabilities/default.json")).unwrap();
        assert_eq!(main["windows"], serde_json::json!(["main"]));
    }
}
