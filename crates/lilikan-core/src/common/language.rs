//! Phép so ngôn ngữ duy nhất cho mọi phần. Biến thể vùng (`vi`, `vi-VN`) là cùng một ngôn ngữ, vì
//! tác giả chọn ngôn ngữ chứ không chọn vùng, và hai bản khác vùng không tạo thành cặp dịch.

/// Hai thẻ BCP 47 có cùng phần đầu, không phân biệt hoa thường.
pub fn same_language(left: &str, right: &str) -> bool {
    primary(left).eq_ignore_ascii_case(primary(right))
}

fn primary(tag: &str) -> &str {
    tag.split('-').next().unwrap_or(tag)
}

/// Phần đầu của thẻ, viết thường, bỏ khoảng trắng hai bên, để lưu và so bằng `==` như [`same_language`].
pub(crate) fn primary_language(tag: &str) -> String {
    primary(tag.trim()).to_lowercase()
}

/// Biểu thức SQL cho phần đầu của thẻ, để so bằng `=` như [`same_language`]. `tag` là tên cột, tham số
/// hay biểu thức cố định trong mã, không phải dữ liệu.
pub(crate) fn primary_sql(tag: &str) -> String {
    format!("(SELECT lower(substr(tag, 1, instr(tag || '-', '-') - 1)) FROM (SELECT {tag} AS tag))")
}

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

    // Nghiệm thu P-G24 ca 3: SQL và Rust phải cho cùng kết quả, nếu không mốc hiện ở chỗ này mà mất ở chỗ kia.
    #[test]
    fn compares_the_primary_part_the_same_way_in_rust_and_sql() {
        let conn = rusqlite::Connection::open_in_memory().unwrap();
        let sql = format!("SELECT {} = {}", primary_sql("?1"), primary_sql("?2"));
        for (left, right, same) in [
            ("vi", "vi", true),
            ("VI", "vi-VN", true),
            ("es-419", "es", true),
            ("vi", "en", false),
            ("vi", "vie", false),
            ("", "vi", false),
            ("", "", true),
        ] {
            assert_eq!(same_language(left, right), same, "{left} {right}");
            let in_sql: bool = conn
                .query_row(&sql, [left, right], |row| row.get(0))
                .unwrap();
            assert_eq!(in_sql, same, "SQL {left} {right}");
        }
    }

    // Nghiệm thu P-C44 ca 9: bảng thuật ngữ lưu cặp theo phần đầu này.
    #[test]
    fn primary_language_ignores_region_case_and_outer_spaces() {
        for (tag, primary) in [
            ("vi", "vi"),
            ("vi-VN", "vi"),
            (" vi ", "vi"),
            (" EN-us", "en"),
            ("", ""),
        ] {
            assert_eq!(primary_language(tag), primary, "{tag:?}");
        }
    }

    // Nghiệm thu P-G24 ca 3: dạng của thẻ.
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
