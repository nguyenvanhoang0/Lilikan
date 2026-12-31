//! Mốc của cảnh là một khoảng: từ phút của mốc, dài bằng bậc nhỏ nhất tác giả đã nhập (phiếu
//! P-G07). Mọi phép so ở đây chỉ dùng hai số đã lưu, không đọc lịch, nên chạy được khi tắt `tl.cal`.
use super::{marks::in_range, *};

/// Khoảng mà một mốc phủ.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Extent {
    pub start: f64,
    /// Trống là mốc chính xác tới phút.
    pub length: Option<f64>,
}

impl Extent {
    pub(super) fn end(self) -> f64 {
        self.start + self.length.unwrap_or(0.)
    }

    /// Chắc chắn sớm hơn: bắt đầu trước và kết thúc không muộn hơn lúc bên kia bắt đầu.
    pub(super) fn is_before(self, other: Self) -> bool {
        self.start < other.start && self.end() <= other.start
    }

    /// Hai khoảng chồng nhau và có mốc chưa đủ phút, nên không biết bên nào sớm hơn.
    pub(super) fn is_unclear_with(self, other: Self) -> bool {
        (self.length.is_some() || other.length.is_some())
            && !self.is_before(other)
            && !other.is_before(self)
    }
}

/// Độ dài sẽ lưu. Từ một phút trở xuống là chính xác nên để trống. Không dương hoặc vượt trần
/// phút trả `input.invalid` tại `field`.
pub(super) fn checked_length(length: Option<f64>, field: &str) -> Result<Option<f64>> {
    let Some(length) = length else {
        return Ok(None);
    };
    let length = in_range(length, field)?;
    if length <= 0. {
        return Err(invalid(field, "out_of_range"));
    }
    Ok(Some(length).filter(|length| *length > 1.))
}

/// Điểm xếp trên trục thế giới của từng cảnh, `times` theo thứ tự kể. Mốc chính xác đứng ở phút của
/// nó. Mốc chưa đủ bậc đứng cùng điểm với cảnh gần nhất đã kể trước mà điểm nằm trong khoảng của
/// nó, không có thì ở đầu khoảng. Xếp theo điểm rồi theo thứ tự kể thì nó ở ngay sau cảnh đó.
///
/// Không đưa `is_before` vào `sort`: phép so đó không bắc cầu.
pub(super) fn axis_points(times: &[Option<Extent>]) -> Vec<Option<f64>> {
    // Điểm nào cũng là đầu khoảng của một cảnh, nên cây chỉ cần một lá cho mỗi giá trị đầu.
    let mut keys: Vec<f64> = times.iter().flatten().map(|time| time.start).collect();
    keys.sort_by(f64::total_cmp);
    keys.dedup();
    let leaf = |minute: f64| keys.partition_point(|key| *key < minute);
    // Cây đoạn giữ số thứ tự kể lớn nhất ở mỗi điểm, 0 là chưa có. Dò ngược từng cảnh thì
    // 10.000 cảnh ghi 10.000 ngày khác nhau tốn bình phương số cảnh.
    let mut latest = vec![0_usize; 2 * keys.len()];
    let mut points: Vec<Option<f64>> = Vec::with_capacity(times.len());
    for (i, time) in times.iter().enumerate() {
        let point = time.map(|time| {
            if time.length.is_none() {
                return time.start;
            }
            let (mut lo, mut hi) = (leaf(time.start) + keys.len(), leaf(time.end()) + keys.len());
            let mut told = 0;
            while lo < hi {
                if lo % 2 == 1 {
                    told = told.max(latest[lo]);
                    lo += 1;
                }
                if hi % 2 == 1 {
                    hi -= 1;
                    told = told.max(latest[hi]);
                }
                lo /= 2;
                hi /= 2;
            }
            told.checked_sub(1)
                .and_then(|told| points[told])
                .unwrap_or(time.start)
        });
        if let Some(point) = point {
            let mut node = leaf(point) + keys.len();
            while node > 0 {
                latest[node] = i + 1;
                node /= 2;
            }
        }
        points.push(point);
    }
    points
}
