//! Phép kiểm thẻ ngôn ngữ dùng chung cho mọi phần.

/// Chỉ kiểm dạng của thẻ: phần đầu 2 đến 8 chữ cái, các phần sau 1 đến 8 chữ hoặc số.
pub(crate) fn is_well_formed(tag: &str) -> bool {
    let mut parts = tag.split('-');
    parts.next().is_some_and(|part| {
        (2..=8).contains(&part.len()) && part.bytes().all(|byte| byte.is_ascii_alphabetic())
    }) && parts.all(|part| {
        (1..=8).contains(&part.len()) && part.bytes().all(|byte| byte.is_ascii_alphanumeric())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // Nghiệm thu P-C40 ca 4: dạng của thẻ, cùng bộ ca với P-G24.
    #[test]
    fn accepts_only_well_formed_tags() {
        for tag in [
            "vi",
            "VI",
            "vi-VN",
            "es-419",
            "zh-Hant-TW",
            "de-1996",
            "en-a-bbb",
        ] {
            assert!(is_well_formed(tag), "{tag}");
        }
        for tag in [
            "",
            "v",
            "-",
            "vi-",
            "-vi",
            "vi_VN",
            "vi VN",
            " vi",
            "419",
            "tiếng",
            "vi--VN",
            "abcdefghi",
            "vi-abcdefghi",
        ] {
            assert!(!is_well_formed(tag), "{tag}");
        }
    }
}
