//! Đọc tham số mặc định của N1 khi biên dịch.

use std::io;

pub(super) fn event_retention_ms(source: &str) -> io::Result<i64> {
    const DAY_MS: i64 = 24 * 60 * 60 * 1000;
    let defaults: toml::Table = toml::from_str(source).map_err(io::Error::other)?;
    defaults
        .get("su_kien")
        .and_then(|section| section.get("giu_su_kien_nen"))
        .and_then(|parameter| parameter.get("gia_tri"))
        .and_then(toml::Value::as_integer)
        .filter(|days| *days > 0)
        .and_then(|days| days.checked_mul(DAY_MS))
        .ok_or_else(|| io::Error::other("Invalid core event retention default"))
}

#[cfg(test)]
mod tests {
    use super::event_retention_ms;

    // Nghiệm thu P-A11: thứ tự khóa và khoảng trắng không đổi thời hạn giữ sự kiện.
    #[test]
    fn event_retention_ignores_key_order_and_spacing() {
        let value_first = r#"
[su_kien]
giu_su_kien_nen = { gia_tri = 2, don_vi = "ngày" }
"#;
        let unit_first = r#"
[su_kien]
giu_su_kien_nen={don_vi="ngày",gia_tri=2}
"#;

        assert_eq!(event_retention_ms(value_first).unwrap(), 172_800_000);
        assert_eq!(
            event_retention_ms(unit_first).unwrap(),
            event_retention_ms(value_first).unwrap()
        );
    }
}
