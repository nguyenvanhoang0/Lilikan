//! Địa chỉ mà một liên kết được trỏ tới (phiếu P-F07, Bất biến 3); xuất và nhập dùng chung.
//! Giao diện có cùng luật ở `app/src/lib/editor/link-address.ts`.

/// Trả địa chỉ đã bỏ khoảng trắng hai đầu; `None` khi không phải `http`, `https`, `mailto`.
pub(super) fn link_address(value: &str) -> Option<&str> {
    let address = value.trim_matches(is_space);
    // Trình duyệt bỏ ký tự điều khiển khi đọc địa chỉ, nên `java\tscript:` thành địa chỉ khác
    // với chữ nhìn thấy.
    if address.contains(char::is_control) {
        return None;
    }
    let (scheme, rest) = address.split_once(':')?;
    let is = |name: &str| scheme.eq_ignore_ascii_case(name);
    let (target, refused) = if is("http") || is("https") {
        (rest.strip_prefix("//")?, ['/', '?', '#'].as_slice())
    } else if is("mailto") {
        (rest, ['?'].as_slice())
    } else {
        return None;
    };
    let first = target.chars().next()?;
    (!is_space(first) && !refused.contains(&first)).then_some(address)
}

// Cùng tập với `\s` và `trim()` của JavaScript.
fn is_space(character: char) -> bool {
    character == '\u{feff}' || (character.is_whitespace() && character != '\u{85}')
}

#[cfg(test)]
mod tests {
    use super::*;

    // Nghiệm thu P-F07: ca 5, chỉ nhận ba kiểu địa chỉ, có phần sau dấu hai chấm.
    #[test]
    fn accepts_only_web_and_mail_addresses() {
        for (value, address) in [
            ("https://lilikan.vn", "https://lilikan.vn"),
            (" \n\u{feff}HTTP://a \t", "HTTP://a"),
            ("MailTo:lan@a.vn?subject=Ren", "MailTo:lan@a.vn?subject=Ren"),
            ("https://a.vn/a b", "https://a.vn/a b"),
            ("https://gió.vn/chướng", "https://gió.vn/chướng"),
        ] {
            assert_eq!(link_address(value), Some(address), "{value:?}");
        }
        for value in [
            "",
            " \n",
            "lilikan.vn",
            "/a",
            "chuong-2.md",
            "#moc",
            "//a.vn",
            "javascript:alert(1)",
            "java\tscript:alert(1)",
            "ht\ntps://a.vn",
            "java script:https://a.vn",
            "https://a.vn/\u{0}",
            "https://a.vn/\u{85}b",
            "file:///C:/a",
            "ftp://a.vn",
            "tel:113",
            "sms:113",
            "data:text/html,a",
            "http:",
            "https:a.vn",
            "https://",
            "https:///a",
            "https://?a",
            "https:// a",
            "mailto:",
            "mailto: a",
            "mailto:?subject=a",
        ] {
            assert_eq!(link_address(value), None, "{value:?}");
        }
    }
}
