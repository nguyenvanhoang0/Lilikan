//! Chạy từng lô cho tới khi bên nhận bắt kịp hoặc lượt chạy bị hủy.

use std::{
    num::NonZeroU32,
    sync::atomic::{AtomicBool, Ordering},
};

use crate::common::{UtcMs, error::AppError};
use crate::foundation::n1_vault::storage::Vault;

use super::{SearchProjectors, index::update_batch, search_status};

/// Bắt kịp đầu sự kiện đã cấp rồi trả về; bên gọi chạy lại khi có việc mới.
/// Mỗi lô dùng snapshot riêng và chỉ tiến con trỏ sau khi Index commit.
/// Kiểm cờ hủy trước lô kế tiếp. Trả op.cancelled nếu còn việc, lỗi ghi hoặc lỗi bộ chiếu.
pub fn run_search_index(
    vault: &Vault,
    projectors: &SearchProjectors,
    limit: NonZeroU32,
    now: UtcMs,
    cancel: &AtomicBool,
) -> Result<(), AppError> {
    while search_status(vault)?.updating {
        if cancel.load(Ordering::Relaxed) {
            return Err(AppError::new("op.cancelled"));
        }
        update_batch(vault, projectors, limit, now)?;
        #[cfg(test)]
        super::tests::observe_batch();
    }
    Ok(())
}
