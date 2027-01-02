//! Hợp đồng đọc có phiên bản giữa các mô-đun (wiki.v1, timeline.v1, lich.v1, rel.v1, moc.v1,
//! prop.v1).
//!
//! Định nghĩa của TL ở `docs/phat-trien/hop-dong/`. Bên đọc chỉ dùng các kiểu của hợp đồng,
//! không đọc bảng của bên cung cấp.

/// Hợp đồng đọc Lịch.
pub mod calendar;
/// Điểm nối hỏi mô-đun trước khi đổi ngôn ngữ của một Doc.
pub mod doc_language;
pub(crate) mod doc_references;
/// Hợp đồng đọc Dữ kiện theo mốc.
pub mod facts;
/// Bên cung cấp mẫu đọc các ca JSON của hợp đồng.
pub mod fixture;
/// Điểm nối ghi trong giao dịch gộp Wiki.
pub mod profile_merge;
/// Hợp đồng đọc Mệnh đề.
pub mod prop;
/// Hợp đồng đọc Quan hệ.
pub mod rel;
/// Điểm nối nhận báo khi cảnh đổi chỗ trong mạch kể.
pub mod scene_change;
/// Mẫu có sẵn đã gieo vào phạm vi và điểm nối đổi chữ của mẫu.
pub mod templates;
/// Điểm nối nhận báo khi chữ cùng neo sang Doc khác.
pub mod text_move;
/// Hợp đồng đọc Timeline.
pub mod timeline;
/// Hợp đồng đọc Wiki.
pub mod wiki;

/// Cận số nguyên dùng chung cho hợp đồng đọc (Hợp đồng giao tiếp §3, MHT-01).
pub(crate) const MAX_SAFE_INTEGER: i64 = (1_i64 << 53) - 1;

fn as_safe_integer(number: &serde_json::Number) -> Option<i64> {
    let value = number.as_i64()?;
    (-MAX_SAFE_INTEGER..=MAX_SAFE_INTEGER)
        .contains(&value)
        .then_some(value)
}

use crate::common::error::{AppError, FieldError};
use std::ops::RangeInclusive;

// Đối chiếu với từng TOML trong bộ thử hợp đồng.
pub(crate) const ID_BATCH_SIZE: RangeInclusive<usize> = 1..=500;
pub(crate) const ATTRIBUTE_CODE_BATCH_SIZE: RangeInclusive<usize> = 1..=200;

fn invalid_field(field: &str, reason_key: &str, detail: String) -> AppError {
    let mut error = AppError::new("input.invalid").with_detail(detail);
    error.fields = Some(vec![FieldError {
        field: field.into(),
        reason_key: reason_key.into(),
    }]);
    error
}

/// Kiểm lô ID trước khi bỏ ID trùng, dùng chung cho bản thật và bản giả.
pub(crate) fn validate_id_batch(field: &str, count: usize) -> Result<(), AppError> {
    validate_batch(field, count, &ID_BATCH_SIZE)
}

/// Kiểm số mục của lô theo cận của phương thức, tính cả mục trùng.
pub(crate) fn validate_batch(
    field: &str,
    count: usize,
    size: &RangeInclusive<usize>,
) -> Result<(), AppError> {
    if size.contains(&count) {
        return Ok(());
    }

    let reason = if count == 0 { "required" } else { "too_long" };
    Err(invalid_field(
        field,
        reason,
        format!(
            "{field} must contain {} to {} items",
            size.start(),
            size.end()
        ),
    ))
}
