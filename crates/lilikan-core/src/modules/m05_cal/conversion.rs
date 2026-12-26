//! Tính theo đơn vị của bậc dưới. Chỉ đổi sang số thực tại biên phút thế giới.
use super::*;
use edit::{SCALE, units};
const LIMIT: i128 = 1_000_000_000_000;
const EPS: f64 = 1. / 60_000.;
impl Calendar {
    fn boundary(&self, x: f64) -> f64 {
        if self.code == "greg" {
            // Một giây bằng đúng 1/60 phút. Cộng neo trong đơn vị giây
            // trước khi làm tròn để giữ phần dư khi hai số lớn trái dấu.
            self.anchor.mul_add(60., x) / 60.
        } else {
            self.anchor + x * self.data.rate
        }
    }

    fn reached(&self, x: f64, w: f64) -> bool {
        if self.code == "greg" {
            // Trong MHT-14 phần nguyên tính theo giây vẫn chính xác trong f64.
            // Khử phần nguyên trước để không làm tròn ranh giới lớn ở gần w.
            let whole = (self.anchor.trunc() - w.trunc()) * 60. + x;
            let gap = (self.anchor.fract() - w.fract()).mul_add(60., whole);
            gap <= EPS * 60.
        } else {
            self.boundary(x) - w <= EPS
        }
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
    Ok(c.boundary(x as f64) + fraction * c.data.rate)
}
/// Quy ngược với ngưỡng một mili giây. Phút ngoài miền trả input.invalid.
pub fn from_world_min(c: &Calendar, w: f64) -> Result<Position> {
    let rate = c.data.rate;
    if !w.is_finite() || w < c.boundary(-(LIMIT as f64)) || w > c.boundary(LIMIT as f64) {
        return Err(range());
    }
    let elapsed = w - c.anchor;
    // Trừ neo có thể mất hơn 1 ms ở xa gốc. Kiểm lại hai đầu của
    // khoảng ước lượng theo đúng phép tính chiều xuôi, không nới ngưỡng.
    let estimate = (elapsed / rate).floor();
    let x = if c.reached(estimate + 1., w) {
        estimate + 1.
    } else if !c.reached(estimate, w) {
        estimate - 1.
    } else {
        estimate
    };
    let mut p = c.split(x as i128)?;
    for (id, l) in &c.data.levels {
        if let Spec::Sub { divide, .. } = l.spec {
            let r = elapsed - x * rate;
            let h = ((r + EPS) * divide as f64 / rate).floor() as i64;
            p.insert(id.clone(), i128::from(l.count + h.clamp(0, divide - 1)));
        }
    }
    Ok(p)
}
