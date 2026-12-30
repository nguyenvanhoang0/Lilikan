//! M3 · Khoảng tồn tại so với Chương đang xem, dùng chung cho gia đình và nơi chốn.
use super::{Bound, Span};

/// Đơn vị kể đầu và cuối của một Chương hoặc cảnh, tính cả hai.
pub(super) type Units = (u64, u64);

/// Tình trạng của quan hệ tại mốc. Xếp tăng theo bên thắng khi có nhiều khoảng.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Coverage {
    Upcoming,
    Past,
    Unclear,
    Certain,
}

/// Có hiệu lực ở bất kỳ đơn vị nào của Chương thì tính là có. `position` trả None cho biên
/// không xếp được: chưa biết, theo Lịch, đã mất, hoặc cảnh khi Timeline tắt.
/// Ở Chương một đơn vị, kết quả ứng với luật phủ của M7 (ca so ở `tests/relations_at.rs`).
pub(super) fn coverage(
    span: &Span,
    position: impl Fn(&Bound) -> Option<Units>,
    (first, last): Units,
) -> Coverage {
    let start = position(&span.start).map(|p| p.0);
    let end = match &span.end {
        Bound::Ongoing => Some(u64::MAX),
        bound => position(bound).map(|p| p.1),
    };
    if start.is_some_and(|s| s > last) {
        return Coverage::Upcoming;
    }
    // Dời Chương có thể làm biên cuối đứng trước biên đầu: khoảng đó không phủ đơn vị nào.
    if end.is_some_and(|e| e < first || start.is_some_and(|s| e < s)) {
        return Coverage::Past;
    }
    match (start, end) {
        (Some(_), Some(_)) => Coverage::Certain,
        // Chưa rõ lúc kết thúc thì ít nhất vẫn có ở đúng đơn vị bắt đầu.
        (Some(s), None) if s >= first && span.end == Bound::Unknown => Coverage::Certain,
        _ => Coverage::Unclear,
    }
}
