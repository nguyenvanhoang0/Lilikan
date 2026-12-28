//! Tính theo đơn vị của bậc dưới. Chỉ đổi sang số thực tại biên phút thế giới.
use super::*;
use edit::{SCALE, units};
const LIMIT: i128 = 1_000_000_000_000;
const MS_PER_MINUTE: i128 = 60_000;

// Cộng chính xác năm số nhị phân bằng Grow-Expansion (TwoSum).
// Mỗi lượt giữ sai số ở phần thấp, chuyển tổng đã làm tròn lên phần
// cao hơn. Phần khác 0 cao nhất quyết định dấu của tổng chính xác.
fn nonnegative(terms: [f64; 5]) -> bool {
    let mut parts = [0.; 5];
    for (i, mut sum) in terms.into_iter().enumerate() {
        for part in &mut parts[..i] {
            let next = sum + *part;
            let b = next - sum;
            *part = (sum - (next - b)) + (*part - b);
            sum = next;
        }
        parts[i] = sum;
    }
    parts
        .into_iter()
        .rev()
        .find(|v| *v != 0.)
        .is_none_or(|v| v > 0.)
}

impl Calendar {
    fn unit_ms(&self) -> i128 {
        // Bốn mẫu Cơ bản đều có độ dài đơn vị nguyên mili giây.
        (self.data.rate * MS_PER_MINUTE as f64).round() as i128
    }

    fn boundary(&self, k: i128) -> f64 {
        let x = k as f64;
        let rounded = if self.code == "greg" {
            // Một giây bằng đúng 1/60 phút. Cộng neo trong đơn vị giây
            // trước khi làm tròn để giữ phần dư khi hai số lớn trái dấu.
            self.anchor.mul_add(60., x) / 60.
        } else {
            self.anchor + x * self.data.rate
        };
        // Xa gốc, số gần nhất có thể sớm hơn đầu đơn vị quá 1 ms.
        // Chọn số biểu diễn kế tiếp chỉ trong trường hợp đó để giữ khứ hồi.
        if self.reached(k, rounded, 1) {
            rounded
        } else {
            rounded.next_up()
        }
    }

    // (w − neo) × 60.000 × divide + divide ≥ k × độ dài gốc (ms).
    // Nhân chéo giữ đúng cả ngưỡng 1 ms và bậc con có độ dài phân số.
    fn reached(&self, k: i128, w: f64, divide: i128) -> bool {
        let scale = MS_PER_MINUTE * divide;
        let whole =
            (w.trunc() as i128 - self.anchor.trunc() as i128) * scale + divide - k * self.unit_ms();
        // Mỗi phần lẻ có trị tuyệt đối dưới 1. Sau bước này whole và
        // scale đều biểu diễn chính xác bằng f64 (divide ≤ 10^6).
        if whole.abs() >= 2 * scale {
            return whole > 0;
        }
        let scale = scale as f64;
        let a = w.fract();
        let b = -self.anchor.fract();
        let hi_a = a * scale;
        let hi_b = b * scale;
        // FMA lấy lại đúng phần bị làm tròn của từng tích trước khi cộng.
        nonnegative([
            whole as f64,
            hi_a,
            a.mul_add(scale, -hi_a),
            hi_b,
            b.mul_add(scale, -hi_b),
        ])
    }

    fn greatest(&self, w: f64, divide: i128) -> i128 {
        // Ước lượng chỉ để bắt đầu tìm kiếm. Quyết định ở cả hai phía
        // đều dùng cùng phép so chính xác, kể cả khi trừ neo bị mất số.
        let mut k = (((w - self.anchor) / self.data.rate) * divide as f64).floor() as i128;
        while !self.reached(k, w, divide) {
            k -= 1;
        }
        while self.reached(k + 1, w, divide) {
            k += 1;
        }
        k
    }

    fn level(&self, id: &str) -> Result<&Level> {
        self.data.levels.get(id).ok_or_else(range)
    }
    fn chain(&self) -> Result<Vec<&str>> {
        let mut id = self
            .data
            .levels
            .iter()
            .find(|(_, l)| matches!(l.spec, Spec::One { .. }))
            .ok_or_else(range)?
            .0
            .as_str();
        let mut chain = vec![id];
        while let Some(parent) = self.level(id)?.parent.as_deref() {
            if chain.len() >= self.data.levels.len() {
                return Err(range());
            }
            chain.push(parent);
            id = parent;
        }
        Ok(chain)
    }
    // S(k) tính theo from, kể cả khi cha bỏ qua một bậc bảng.
    pub(super) fn start(&self, id: &str, k: i128) -> Result<i128> {
        let l = self.level(id)?;
        let Spec::Even { n, leap, phase, .. } = &l.spec else {
            return Err(range());
        };
        let mut a = k
            .checked_mul(units(*n))
            .ok_or_else(range)?
            .div_euclid(SCALE)
            + i128::from(*phase);
        let y = i128::from(l.count);
        for &[m, r, c] in leap {
            let count = |v: i128| (v - 1 - i128::from(r)).div_euclid(i128::from(m)) + 1;
            a += i128::from(c) * (count(y.checked_add(k).ok_or_else(range)?) - count(y));
        }
        Ok(a)
    }
    // Tìm cận trên nghiêm ngặt để bỏ qua cả dãy đoạn dài 0.
    fn index(&self, id: &str, x: i128) -> Result<i128> {
        let (mut lo, mut hi) = (-1_i128, 1_i128);
        while self.start(id, lo)? > x {
            lo = lo.checked_mul(2).ok_or_else(range)?
        }
        while self.start(id, hi)? <= x {
            hi = hi.checked_mul(2).ok_or_else(range)?
        }
        while hi - lo > 1 {
            let mid = lo + (hi - lo) / 2;
            if self.start(id, mid)? <= x {
                lo = mid
            } else {
                hi = mid
            }
        }
        Ok(lo)
    }
    fn segments(&self, id: &str, parent: i128) -> Result<Vec<i128>> {
        let Spec::Table {
            lengths,
            remainder,
            within,
            ..
        } = &self.level(id)?.spec
        else {
            return Err(range());
        };
        let mut sizes: Vec<i128> = lengths
            .iter()
            .map(|v| i128::from(v.as_i64().unwrap_or_default()))
            .collect();
        let rest = self.start(within, parent + 1)?
            - self.start(within, parent)?
            - sizes.iter().sum::<i128>();
        let i = lengths
            .iter()
            .position(|v| v == "*")
            .or(*remainder)
            .unwrap_or(sizes.len() - 1);
        sizes[i] = (sizes[i] + rest).max(1);
        Ok(sizes)
    }
    fn split(&self, mut x: i128) -> Result<Position> {
        let chain = self.chain()?;
        let mut p = Position::new();
        let mut i = 0;
        while i < chain.len() {
            let key = chain[i];
            let mut local = x;
            if let Some(&next) = chain.get(i + 1) {
                if let Spec::Table { within, .. } = &self.level(next)?.spec {
                    let parent = self.index(within, x)?;
                    local -= self.start(within, parent)?;
                    let mut slot = 0;
                    for size in self.segments(next, parent)? {
                        if local < size {
                            break;
                        }
                        local -= size;
                        slot += 1;
                    }
                    p.insert(next.into(), slot + i128::from(self.level(next)?.count));
                    x = parent;
                    i += 1;
                } else {
                    let k = self.index(next, x)?;
                    local -= self.start(next, k)?;
                    x = k;
                }
            }
            p.insert(key.into(), local + i128::from(self.level(key)?.count));
            i += 1;
        }
        Ok(p)
    }
}
/// Tính phút từ vị trí hợp lệ. Trả input.invalid nếu ngoài miền hoặc thuộc đoạn rỗng.
pub fn to_world_min(c: &Calendar, p: &Position) -> Result<f64> {
    let mut chain = c.chain()?;
    let mut x = 0_i128;
    while let Some(key) = chain.pop() {
        let level = c.level(key)?;
        let base = i128::from(level.count);
        let v = p
            .get(key)
            .copied()
            .unwrap_or(base)
            .checked_sub(base)
            .ok_or_else(range)?;
        x = x.checked_add(v).ok_or_else(range)?;
        if let Some(&next) = chain.last() {
            if matches!(c.level(next)?.spec, Spec::Table { .. }) {
                let base = i128::from(c.level(next)?.count);
                let slot = usize::try_from(
                    p.get(next)
                        .copied()
                        .unwrap_or(base)
                        .checked_sub(base)
                        .ok_or_else(range)?,
                )
                .map_err(|_| range())?;
                let sizes = c.segments(next, x)?;
                if slot >= sizes.len() {
                    return Err(range());
                }
                x = c.start(key, x)? + sizes[..slot].iter().sum::<i128>();
                chain.pop();
            } else {
                x = c.start(key, x)?
            }
        }
    }
    if !(-LIMIT..=LIMIT).contains(&x) {
        return Err(range());
    }
    let canonical = c.split(x)?;
    let mut fraction = 0.;
    for (key, &v) in p {
        if let Spec::Sub {
            divide,
            input: true,
        } = c.level(key)?.spec
        {
            let h = v
                .checked_sub(i128::from(c.level(key)?.count))
                .ok_or_else(range)?;
            if !(0..i128::from(divide)).contains(&h) || x == LIMIT && h != 0 {
                return Err(range());
            }
            fraction = h as f64 / divide as f64;
        } else if canonical.get(key) != Some(&v) {
            return Err(range());
        }
    }
    Ok(c.boundary(x) + fraction * c.data.rate)
}
/// Quy ngược với ngưỡng một mili giây. Phút ngoài miền trả input.invalid.
pub fn from_world_min(c: &Calendar, w: f64) -> Result<Position> {
    if !w.is_finite() || w < c.boundary(-LIMIT) || w > c.boundary(LIMIT) {
        return Err(range());
    }
    let x = c.greatest(w, 1);
    let mut p = c.split(x)?;
    for (id, l) in &c.data.levels {
        if let Spec::Sub { divide, .. } = l.spec {
            let divide = i128::from(divide);
            let h = c.greatest(w, divide) - x * divide;
            p.insert(id.clone(), i128::from(l.count) + h);
        }
    }
    Ok(p)
}
