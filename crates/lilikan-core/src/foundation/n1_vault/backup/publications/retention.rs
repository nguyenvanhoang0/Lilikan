//! Ngày của bản và cách chọn bản dọn của Truyện, mục Thư viện (17 §7.3, phiếu P-G15).

use super::{Deserialize, Generation, Inventory, Path, Publication, Serialize, Verified};

const MINUTE_MS: i64 = 60_000;
const DAY_MS: i64 = 24 * 60 * MINUTE_MS;
/// Khác `.tmp-`, vì tiền tố đó nghĩa là có lượt sao lưu dở.
const PRUNED_PREFIX: &str = ".pruned-";

/// Ngày của một bản theo lịch của máy lúc chụp.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(in crate::foundation::n1_vault::backup) struct ContentDay {
    /// Số ngày từ 1970-01-01, đã tính độ lệch múi giờ.
    day: i64,
    /// Độ lệch múi giờ lúc chụp, tính bằng phút.
    tz_offset_min: i32,
    /// Lượt lưu mới nhất trong ảnh chụp. Bản sau so vào đây để biết mình có lượt lưu mới hơn không.
    latest_saved_utc_ms: Option<i64>,
}

impl ContentDay {
    /// Lấy ngày của lượt lưu mới nhất. Không có lượt lưu nào mới hơn bản trước thì lấy giờ công bố.
    pub(in crate::foundation::n1_vault::backup) fn new(
        latest_saved_utc_ms: Option<i64>,
        published_utc_ms: i64,
        previous: Option<&Publication>,
        tz_offset_min: i32,
    ) -> Self {
        let covered = previous.and_then(|info| match info.content_day {
            Some(content) => content.latest_saved_utc_ms,
            None => Some(info.published_utc_ms),
        });
        let moment = latest_saved_utc_ms
            .filter(|saved| Some(*saved) > covered)
            .unwrap_or(published_utc_ms);
        Self {
            day: local_day(moment, tz_offset_min),
            tz_offset_min,
            latest_saved_utc_ms,
        }
    }
}

fn local_day(utc_ms: i64, tz_offset_min: i32) -> i64 {
    utc_ms
        .saturating_add(i64::from(tz_offset_min) * MINUTE_MS)
        .div_euclid(DAY_MS)
}

/// Phần vượt `retain`: gói hỏng cũ nhất, rồi bản tự động có bản tự động kế tiếp cùng ngày, rồi bản cũ nhất.
/// Xếp theo số thế hệ nên đồng hồ lùi không làm mất bản lành mới nhất.
pub(super) fn beyond_daily(
    inventory: &Inventory,
    countable: &[Generation],
    retain: usize,
) -> Vec<Generation> {
    let excess = countable.len().saturating_sub(retain);
    let mut stale: Vec<_> = countable
        .iter()
        .copied()
        .filter(|generation| {
            !inventory
                .verified
                .iter()
                .any(|item| item.info.generation == *generation)
        })
        .take(excess)
        .collect();
    let mut kept: Vec<_> = inventory.verified.iter().collect();
    let newest_offset = kept
        .last()
        .and_then(|item| item.info.content_day)
        .map(|content| content.tz_offset_min);
    while stale.len() < excess && kept.len() > 1 {
        let index = same_day_predecessor(&kept, newest_offset).unwrap_or(0);
        stale.push(kept.remove(index).info.generation);
    }
    stale
}

/// Bản tự động cũ nhất mà bản tự động kế tiếp có cùng ngày. Bản bấm tay ở giữa không tính.
/// Bản cũ chưa ghi ngày thì dùng giờ công bố với độ lệch của bản mới nhất.
fn same_day_predecessor(kept: &[&Verified], newest_offset: Option<i32>) -> Option<usize> {
    let mut previous = None;
    for (index, item) in kept.iter().enumerate() {
        let info = &item.info;
        if !info.policy.automatic() {
            continue;
        }
        let day = info
            .content_day
            .map(|content| content.day)
            .or_else(|| newest_offset.map(|offset| local_day(info.published_utc_ms, offset)));
        if let Some((older, older_day)) = previous
            && day == Some(older_day)
        {
            return Some(older);
        }
        previous = day.map(|day| (index, day));
    }
    None
}

/// Tên tạm của bản sắp xóa.
pub(super) fn leftover_name(generation: Generation) -> String {
    format!("{PRUNED_PREFIX}{}", generation.name())
}

/// Tên của phần đã đổi tên mà chưa xóa xong.
pub(super) fn is_leftover(name: &str) -> bool {
    name.strip_prefix(PRUNED_PREFIX)
        .and_then(Generation::from_name)
        .is_some()
}

/// Xóa phần đã đổi tên. Tệp đang bị giữ thì lượt sau xóa tiếp.
pub(super) fn discard(leftover: &Path) {
    #[cfg(test)]
    let _ = crate::common::file_ops::remove_dir_all("backup.remove_pruned", leftover);
    #[cfg(not(test))]
    let _ = std::fs::remove_dir_all(leftover);
}
