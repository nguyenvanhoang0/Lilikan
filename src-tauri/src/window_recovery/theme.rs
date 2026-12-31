//! Chủ đề của cửa sổ Sự cố: màu nền trước khi trang tải và tham số gửi qua địa chỉ (P-F28).

type Rgb = (u8, u8, u8);

/// `--color-bg` của năm chủ đề ở `tokens.css`; mỗi bên có một bộ thử giữ cùng danh sách. `sys` không có ở đây vì đi theo Windows.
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

    #[test]
    fn f28_backgrounds_match_the_theme_tokens() {
        // Nghiệm thu P-F28 hàng 7: ghi cố định, vì mã Rust không đọc `tokens.css`. Phía app so đúng danh sách này
        // với `--color-bg` thật ở `app/tests/incident.spec.js`; đổi màu thì sửa cả hai nơi.
        let colors = BACKGROUNDS
            .map(|(code, (red, green, blue))| (code, format!("#{red:02x}{green:02x}{blue:02x}")));
        assert_eq!(
            colors.each_ref().map(|(code, hex)| (*code, hex.as_str())),
            [
                ("sang", "#f3f5f2"),
                ("nga", "#faf8f0"),
                ("dong_co", "#eef2e8"),
                ("giay_am", "#f4efe3"),
                ("dark", "#19231f"),
            ]
        );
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
