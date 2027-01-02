//! Dựng nhãn từ mẫu hiển thị của lịch, theo `X.render` và `goiName` của bản thử A16 (phiếu P-M98).
//!
//! Lịch mang mẫu hiển thị có sẵn thì chữ lấy từ `DATES`, theo bậc nhỏ nhất cần hiện (P-G10). Chuỗi
//! trong kho khi đó chỉ để nhận ra mẫu, nên lịch cũ đọc ra nhãn mới mà kho không đổi.
use super::{
    edit::{SCALE, units},
    extent::checked_length,
    *,
};
use crate::{
    common::core_text::{TextLanguage, core_text},
    contracts::calendar::v1::LabelStyle,
};
use std::sync::LazyLock;

/// Bốn mẫu có sẵn, đọc một lần. Tệp mẫu hỏng thì trống; `template` báo lỗi đó khi tạo lịch.
static SHIPPED: LazyLock<BTreeMap<String, Template>> =
    LazyLock::new(|| templates().unwrap_or_default());

/// Mã mẫu, bậc nhỏ nhất, phần ngày ở dạng đầy đủ, phần ngày ở dạng ngắn. `{bậc.ten}` là tên bậc,
/// `[…]` là phần năm bỏ được. Bậc dưới ngày dùng dòng của ngày, thêm `clock`.
const DATES: [(&str, &str, &str, &str); 8] = [
    ("greg", "nam", "{nam.ten} {nam}", "{nam.ten} {nam}"),
    (
        "greg",
        "thang",
        "{thangten} {nam.ten} {nam}",
        "{thangten}[ {nam.ten} {nam}]",
    ),
    (
        "greg",
        "ngay",
        "{thu}, {ngay:2}/{thang:2}/{nam:4}",
        "{ngay:2}/{thang:2}[/{nam:4}]",
    ),
    (
        "amduong",
        "nam",
        "{nam.ten} {nam} ({cannam})",
        "{nam.ten} {nam}",
    ),
    (
        "amduong",
        "thang",
        "{thangten} {nam.ten} {nam} ({cannam})",
        "{thangten}[ {nam.ten} {nam}]",
    ),
    (
        "amduong",
        "ngay",
        "{ngay.ten} {ngay} {thangten} {nam.ten} {nam} ({cannam}) · {canchi}",
        "{ngay} {thangten}[ {nam.ten} {nam}]",
    ),
    ("ngay", "ngay", "{ngay.ten} {ngay}", "{ngay.ten} {ngay}"),
    (
        "chuky",
        "ngay",
        "{ngay.ten} {ngay.g} · {muaten} · {tuan.ten} {tuan}",
        "{ngay.ten} {ngay.g}",
    ),
];

/// Phần giờ sau ngày. Giây không hiện, như trước P-G10.
fn clock(level: &str) -> &'static str {
    match level {
        "gio" => " · {gio} {gio.ten}",
        "phut" | "giay" => " · {gio:2}:{phut:2}",
        _ => "",
    }
}

/// Bậc năm của các mẫu. Chỉ bậc này đếm lùi thành «trước mốc» và bỏ được ở dạng ngắn.
pub(super) const YEAR_LEVEL: &str = "nam";
/// Bậc ngày của các mẫu.
const DAY_LEVEL: &str = "ngay";

/// Nhãn cần hiện tới đâu và ở dạng nào. Mặc định là nhãn đầy đủ, đủ mọi bậc.
#[derive(Default)]
pub(super) struct LabelForm {
    min_level: Option<String>,
    length_min: Option<f64>,
    style: LabelStyle,
    /// Bỏ năm ở dạng ngắn, khi nhãn còn bậc khác.
    pub omit_year: bool,
    /// Ngôn ngữ của chữ do lõi thêm vào. Tên bậc, tên tháng là dữ liệu của lịch nên không đổi.
    pub language: TextLanguage,
}

impl LabelForm {
    /// Gửi cả bậc nhỏ nhất lẫn độ dài, hoặc độ dài sai, trả input.invalid.
    pub(super) fn new(
        min_level: Option<String>,
        length_min: Option<f64>,
        style: Option<LabelStyle>,
    ) -> Result<Self> {
        if min_level.is_some() && length_min.is_some() {
            return Err(invalid("length_min", "invalid"));
        }
        Ok(Self {
            min_level,
            length_min: checked_length(length_min, "length_min")?,
            style: style.unwrap_or_default(),
            omit_year: false,
            language: TextLanguage::default(),
        })
    }
}

impl Calendar {
    /// Nhãn của phút `w` ở dạng `form`, kèm số của mọi bậc. Phút ngoài miền, hoặc bậc không nhập
    /// được ở lịch này, trả input.invalid.
    pub(super) fn label(&self, w: f64, form: &LabelForm) -> Result<(String, Position)> {
        let parts = from_world_min(self, w)?;
        let mut short = form.style == LabelStyle::Short;
        let level = match (&form.min_level, form.length_min) {
            (Some(level), _) => {
                let order = self.enterable_levels()?;
                let known = order.into_iter().find(|id| id == level);
                Some(known.ok_or_else(|| invalid("min_level", "unknown_level"))?)
            }
            (None, Some(length)) => match self.level_covering(w, length)? {
                Some(level) => Some(level),
                None => {
                    let largest = self.enterable_levels()?[0];
                    // Chưa biết ngày nào thì mùa, tuần suy từ ngày cũng chưa biết.
                    short |= largest == DAY_LEVEL;
                    Some(largest)
                }
            },
            (None, None) => None,
        };
        let template = self.pattern(level, short, short && form.omit_year)?;
        let text = self.render(&template, self.base_unit(w)?, &parts, form.language)?;
        Ok((text, parts))
    }

    /// Mẫu nhãn dừng ở `level`; trống là mốc chính xác.
    fn pattern(&self, level: Option<&str>, short: bool, omit_year: bool) -> Result<String> {
        let shipped = self.shipped().map(|(code, _)| code);
        let level = match level {
            Some(level) => level,
            None if !short && shipped.is_none() => return Ok(self.own_pattern().into()),
            // Nhãn đầy đủ của «Không năm» trước nay không có giờ.
            None if !short && shipped == Some("chuky") => DAY_LEVEL,
            None => self.enterable_levels()?.pop().ok_or_else(range)?,
        };
        let row = |id: &str| {
            let found = |row: &&(&str, &str, _, _)| Some(row.0) == shipped && row.1 == id;
            DATES.iter().find(found)
        };
        let date = match row(level).or_else(|| row(DAY_LEVEL)) {
            Some((_, _, full_date, short_date)) => {
                if short { short_date } else { full_date }.to_string()
            }
            None => self.plain_date(level)?,
        };
        Ok(year_part(&date, omit_year) + clock(level))
    }

    /// Mẫu `day` của lịch, thiếu thì `ngan`.
    fn own_pattern(&self) -> &str {
        let display = &self.data.display;
        ["day", "ngan"]
            .iter()
            .find_map(|key| display[key].as_str())
            .unwrap_or_default()
    }

    /// Phần ngày cho lịch có mẫu hiển thị riêng: tên và số của từng bậc tới `level`, dừng ở ngày.
    fn plain_date(&self, level: &str) -> Result<String> {
        let order = self.enterable_levels()?;
        let end = |id: &str| order.iter().position(|known| *known == id);
        let last = end(level).ok_or_else(range)?;
        let last = end(DAY_LEVEL).map_or(last, |day| day.min(last));
        let mut out = String::new();
        for (i, id) in order[..=last].iter().enumerate() {
            out = match i {
                0 if *id == YEAR_LEVEL && last > 0 => "[ {nam.ten} {nam}]".into(),
                0 => format!("{{{id}.ten}} {{{id}}}"),
                _ => format!("{{{id}.ten}} {{{id}}} {out}"),
            };
        }
        Ok(out)
    }

    /// Mẫu có sẵn mà lịch đang mang chuỗi hiển thị của nó.
    fn shipped(&self) -> Option<(&'static str, &'static Template)> {
        let known = SHIPPED.contains_key(&self.code);
        SHIPPED
            .iter()
            .find(|(code, t)| (!known || **code == self.code) && t.display == self.data.display)
            .map(|(code, t)| (code.as_str(), t))
    }

    /// Tên bậc trong nhãn, viết hoa như tên mẫu. Lịch không còn mã mẫu giữ tên của mẫu.
    fn level_word(&self, id: &str) -> Option<String> {
        let current = &self.data.levels.get(id)?.name;
        let model = |t: &'static Template| t.levels.get(id).map(|level| level.name.as_str());
        Some(if let Some(origin) = SHIPPED.get(&self.code) {
            model(origin).map_or_else(|| current.clone(), |model| cased_like(current, model))
        } else {
            let kept = self.shipped().and_then(|(_, t)| model(t));
            kept.unwrap_or(current).into()
        })
    }

    /// Tên ở vị trí `i` của danh sách. Tên còn đúng bằng tên của mẫu và mở đầu bằng tên bậc thì
    /// phần đó theo tên bậc hiện hành; tên tác giả tự đặt giữ nguyên.
    fn listed_name(&self, naming: &Naming, i: i128) -> String {
        let name = cycle(&naming.list1, i);
        let renamed = || {
            let origin = SHIPPED.get(&self.code)?;
            let model = origin.names.iter().find(|model| model.id == naming.id)?;
            let place = i.rem_euclid(naming.list1.as_array()?.len() as i128) as usize;
            if model.list1.get(place)?.as_str() != Some(name) {
                return None;
            }
            let (word, rest) = name.split_once(' ')?;
            if word.to_lowercase() != origin.levels.get(&naming.level)?.name {
                return None;
            }
            let current = &self.data.levels.get(&naming.level)?.name;
            Some(format!("{} {rest}", cased_like(current, word)))
        };
        renamed().unwrap_or_else(|| name.into())
    }

    /// Số bậc `id` của một năm thường, khi năm có thể nhuận theo bậc đó: số lẻ hoặc có luật nhuận.
    fn regular_count(&self, id: &str) -> Option<i128> {
        let parent = self.data.levels.get(id)?.parent.as_ref()?;
        match &self.data.levels.get(parent)?.spec {
            Spec::Even { from, n, leap, .. } if from == id => {
                let n = units(*n);
                (!leap.is_empty() || n % SCALE != 0).then_some(n / SCALE)
            }
            _ => None,
        }
    }

    /// Thay từng thẻ `{…}` rồi dọn khoảng trắng. Thẻ lạ giữ nguyên chữ.
    pub(super) fn render(
        &self,
        template: &str,
        x: i128,
        parts: &Position,
        language: TextLanguage,
    ) -> Result<String> {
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
                Some(tag) => self.tag(tag, x, parts, language)?,
                None => None,
            };
            out.push_str(value.as_deref().unwrap_or(tag));
            rest = after;
        }
        out.push_str(rest);
        Ok(tidy(&out))
    }

    /// Chữ của một thẻ, trống khi lịch không có thẻ đó.
    fn tag(
        &self,
        tag: &str,
        x: i128,
        parts: &Position,
        language: TextLanguage,
    ) -> Result<Option<String>> {
        let (name, width) = match tag.split_once(':') {
            None => (tag, 0),
            Some((name, width)) => match width.as_bytes() {
                [digit @ b'0'..=b'9'] => (name, usize::from(digit - b'0')),
                _ => return Ok(None),
            },
        };
        if let Some(naming) = self.data.names.iter().find(|naming| naming.id == name) {
            return self.name_at(naming, x, language).map(Some);
        }
        if let Some(id) = name.strip_suffix(".ten") {
            return Ok(self.level_word(id));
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
        let place = if grouped {
            k
        } else {
            self.place_in_parent(id, k)?.0
        };
        let words = &core_text()?.calendar;
        let (value, before) = match place + first {
            year if id == YEAR_LEVEL && year <= 0 => {
                (year_before_anchor(year), words.before_anchor.get(language))
            }
            value => (value, ""),
        };
        let text = if grouped {
            thousands(value, words.thousands_mark.get(language))
        } else {
            number(value, width)
        };
        Ok(Some(text + before))
    }

    fn name_at(&self, naming: &Naming, x: i128, language: TextLanguage) -> Result<String> {
        let k = self.count_at(&naming.level, x)?;
        let (mut i, siblings) = match naming.scope.as_str() {
            "parent" => self.place_in_parent(&naming.level, k)?,
            _ => (k, None),
        };
        if let Some(second) = &naming.list2 {
            return Ok(format!("{} {}", cycle(&naming.list1, i), cycle(second, k)));
        }
        // Chỉ năm dài hơn năm thường và dài hơn danh sách tên mới có tháng nhuận; các tháng sau nó
        // lùi một tên.
        let names = naming.list1.as_array().map_or(0, Vec::len) as i128;
        if let (Some(leap), Some(siblings)) = (naming.leap_after.map(i128::from), siblings)
            && let Some(regular) = self.regular_count(&naming.level)
            && siblings > names.max(regular)
        {
            if i == leap + 1 {
                let name = self.listed_name(naming, leap);
                let words = &core_text()?.calendar;
                return Ok(words.leap_name.get(language).replace("{name}", &name));
            }
            if i > leap + 1 {
                i -= 1;
            }
        }
        // Tháng thêm ra ngoài danh sách ghi số, không quay lại tên đầu.
        if siblings.is_some() && names > 0 && i >= names {
            let first = i128::from(self.level(&naming.level)?.count);
            let word = self.level_word(&naming.level).unwrap_or_default();
            return Ok(format!("{word} {}", i + first));
        }
        Ok(self.listed_name(naming, i))
    }
}

/// Mẫu đã bỏ dấu ngoặc vuông, bỏ cả phần năm trong đó khi `omit`.
fn year_part(pattern: &str, omit: bool) -> String {
    match pattern.split_once('[') {
        Some((before, rest)) => {
            let (year, after) = rest.split_once(']').unwrap_or((rest, ""));
            [before, if omit { "" } else { year }, after].concat()
        }
        None => pattern.into(),
    }
}

/// `name` với chữ đầu hoa hay thường như `model`.
fn cased_like(name: &str, model: &str) -> String {
    let mut rest = name.chars();
    let Some(first) = rest.next() else {
        return String::new();
    };
    let first: String = if model.starts_with(char::is_uppercase) {
        first.to_uppercase().collect()
    } else {
        first.to_lowercase().collect()
    };
    first + rest.as_str()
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

/// Số có dấu `mark` nhóm nghìn.
fn thousands(value: i128, mark: &str) -> String {
    let digits = value.unsigned_abs().to_string();
    let mut out = String::from(minus(value));
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push_str(mark);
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

/// Năm đếm lùi từ mốc: số 0 là năm 1 trước mốc, −299 là năm 300 trước mốc. Áp lại lần nữa thì ra
/// số cũ, nên dùng được cho cả hai chiều.
pub(super) fn year_before_anchor(year: i128) -> i128 {
    1 - year
}
