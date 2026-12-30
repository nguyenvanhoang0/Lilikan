//! Chạy từng lô cho tới khi bên nhận bắt kịp hoặc lượt chạy bị hủy.

use std::{
    num::NonZeroU32,
    sync::{Arc, atomic::AtomicBool},
};

use crate::common::{UtcMs, error::AppError};

use super::{SearchIndex, index::update_batch, query::has_pending_work};

/// Bắt kịp đầu sự kiện đã cấp rồi trả về; bên gọi chạy lại khi có việc mới.
/// Mỗi lô dùng snapshot riêng và chỉ tiến con trỏ sau khi Index commit.
/// Lượt đầu sau khi mở kho kiểm đủ tệp chỉ mục trước.
/// Xem cờ hủy sau khi lấy khóa, trong lúc kiểm tệp và trước lô kế tiếp. Trả `op.cancelled`, lỗi ghi hoặc lỗi bộ chiếu.
pub fn run_search_index(
    index: &SearchIndex,
    limit: NonZeroU32,
    now: UtcMs,
    cancel: &Arc<AtomicBool>,
) -> Result<(), AppError> {
    while has_pending_work(index.vault())? {
        update_batch(index, limit, now, cancel)?;
        #[cfg(test)]
        super::tests::observe_batch();
    }
    Ok(())
}
