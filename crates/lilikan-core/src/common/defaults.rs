//! Tham số mặc định của `docs/phat-trien/sqlite/tham_so_mac_dinh.toml`, nhúng lúc biên dịch và phân tích một lần
//! cho cả tiến trình.

use std::sync::LazyLock;

use super::error::AppError;

/// Giá trị nguyên `gia_tri` của `[section] key`. Thiếu hoặc sai khóa trả `internal.bug`.
pub fn default_parameter(section: &str, key: &str) -> Result<i64, AppError> {
    static DEFAULTS: LazyLock<Result<toml::Table, AppError>> = LazyLock::new(|| {
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/phat-trien/sqlite/tham_so_mac_dinh.toml"
        ))
        .parse()
        .map_err(|error: toml::de::Error| {
            AppError::new("internal.bug").with_detail(error.to_string())
        })
    });
    DEFAULTS
        .as_ref()
        .map_err(Clone::clone)?
        .get(section)
        .and_then(|section| section.get(key))
        .and_then(|entry| entry.get("gia_tri"))
        .and_then(toml::Value::as_integer)
        .ok_or_else(|| invalid(section, key))
}

/// Như [`default_parameter`], cho giá trị phải vừa kiểu `T`.
pub(crate) fn sized_parameter<T: TryFrom<i64>>(section: &str, key: &str) -> Result<T, AppError> {
    T::try_from(default_parameter(section, key)?).map_err(|_| invalid(section, key))
}

fn invalid(section: &str, key: &str) -> AppError {
    AppError::new("internal.bug")
        .with_detail(format!("tham_so_mac_dinh.toml: invalid [{section}] {key}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_an_integer_and_names_a_missing_key() {
        assert!(default_parameter("goi", "the_he_sao_luu").unwrap() > 0);
        assert!(sized_parameter::<u32>("goi", "phien_ban_dinh_dang").unwrap() > 0);
        for (section, key) in [("goi", "khong_co"), ("khong_co", "the_he_sao_luu")] {
            let error = default_parameter(section, key).unwrap_err();
            assert_eq!(error.code, "internal.bug");
            assert!(error.detail.unwrap().contains(key));
        }
    }
}
