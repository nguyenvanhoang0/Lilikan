//! Dựng nhãn từ mẫu hiển thị của lịch, theo `X.render` và `goiName` của bản thử A16 (phiếu P-M98).
use super::*;

impl Calendar {
    /// Nhãn của phút `w` theo mẫu `day`, thiếu thì `ngan`, kèm số của các bậc.
    /// Phút ngoài miền trả input.invalid.
    pub(super) fn label(&self, w: f64) -> Result<(String, Position)> {
        let display = &self.data.display;
        let template = ["day", "ngan"]
            .iter()
            .find_map(|key| display[key].as_str())
            .unwrap_or_default();
        let parts = from_world_min(self, w)?;
        Ok((self.render(template, self.base_unit(w)?, &parts)?, parts))
    }

    /// Thay từng thẻ `{…}` rồi dọn khoảng trắng. Thẻ lạ giữ nguyên chữ.
    pub(super) fn render(&self, template: &str, x: i128, parts: &Position) -> Result<String> {
        let mut out = String::new();
        let mut rest = template;
        while let Some(open) = rest.find('{') {
            let (before, tail) = rest.split_at(open);
            out.push_str(before);
            // Dấu mở thứ hai đứng trước dấu đóng thì dấu mở đầu chỉ là chữ thường.
            let close = tail[1..].find(['{', '}']).map(|i| i + 1);
            let end = match close {
                Some(i) if tail[i..].starts_with('}') => i + 1,
                Some(i) => i,
                None => tail.len(),
            };
            let (tag, after) = tail.split_at(end);
            let value = match tag.strip_prefix('{').and_then(|tag| tag.strip_suffix('}')) {
                Some(tag) => self.tag(tag, x, parts)?,
                None => None,
            };
            out.push_str(value.as_deref().unwrap_or(tag));
            rest = after;
        }
        out.push_str(rest);
        Ok(tidy(&out))
    }

    /// Chữ của một thẻ, trống khi lịch không có thẻ đó.
    fn tag(&self, tag: &str, x: i128, parts: &Position) -> Result<Option<String>> {
        let (name, width) = match tag.split_once(':') {
            None => (tag, 0),
            Some((name, width)) => match width.as_bytes() {
                [digit @ b'0'..=b'9'] => (name, usize::from(digit - b'0')),
                _ => return Ok(None),
            },
        };
        if let Some(naming) = self.data.names.iter().find(|naming| naming.id == name) {
            return self.name_at(naming, x).map(Some);
        }
        let (id, grouped) = match name.strip_suffix(".g") {
            Some(id) => (id, true),
            None => (name, false),
        };
        let Some(level) = self.data.levels.get(id) else {
            return Ok(None);
        };
        if matches!(level.spec, Spec::Sub { .. }) {
            let part = parts.get(id).filter(|_| !grouped);
            return Ok(part.map(|&part| number(part, width)));
        }
        let first = i128::from(level.count);
        let k = self.count_at(id, x)?;
        Ok(Some(if grouped {
            thousands(k + first)
        } else {
            number(self.place_in_parent(id, k)?.0 + first, width)
        }))
    }

    fn name_at(&self, naming: &Naming, x: i128) -> Result<String> {
        let k = self.count_at(&naming.level, x)?;
        let (mut i, siblings) = match naming.scope.as_str() {
            "parent" => self.place_in_parent(&naming.level, k)?,
            _ => (k, None),
        };
        if let Some(second) = &naming.list2 {
            return Ok(format!("{} {}", cycle(&naming.list1, i), cycle(second, k)));
        }
        // Chỉ năm dài hơn danh sách tên mới có tháng nhuận; các tháng sau nó lùi một tên.
        let names = naming.list1.as_array().map_or(0, Vec::len) as i128;
        if let (Some(leap), Some(siblings)) = (naming.leap_after.map(i128::from), siblings)
            && siblings > names
        {
            if i == leap + 1 {
                return Ok(format!("{} nhuận", cycle(&naming.list1, leap)));
            }
            if i > leap + 1 {
                i -= 1;
            }
        }
        Ok(cycle(&naming.list1, i).into())
    }
}

/// Tên thứ `i` khi đọc danh sách xoay vòng, kể cả về trước gốc lịch. Danh sách rỗng trả chuỗi rỗng.
fn cycle(list: &Value, i: i128) -> &str {
    let Some(names) = list.as_array().filter(|names| !names.is_empty()) else {
        return "";
    };
    names[i.rem_euclid(names.len() as i128) as usize]
        .as_str()
        .unwrap_or_default()
}

fn minus(value: i128) -> &'static str {
    if value < 0 { "−" } else { "" }
}

fn number(value: i128, width: usize) -> String {
    format!("{}{:0width$}", minus(value), value.unsigned_abs())
}

/// Số có dấu chấm nhóm nghìn.
fn thousands(value: i128) -> String {
    let digits = value.unsigned_abs().to_string();
    let mut out = String::from(minus(value));
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push('.');
        }
        out.push(digit);
    }
    out
}

/// Gộp khoảng trắng, bỏ « · » thừa ở hai đầu.
fn tidy(text: &str) -> String {
    let text = text
        .split(' ')
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    let mut text = text.as_str();
    while let Some(inner) = text.strip_prefix("· ").or_else(|| text.strip_suffix(" ·")) {
        text = inner;
    }
    text.into()
}
