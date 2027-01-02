//! Lịch sử dữ kiện theo thứ tự kể hiện tại của M7.
use super::storage::Rows;
use super::*;
use std::collections::BTreeMap;

/// Một căn cứ giữ nguyên biên gốc kể cả khi không xếp được vị trí.
#[derive(Debug, PartialEq)]
pub struct HistoryItem {
    pub fact_id: Uuid,
    pub attribute_code: String,
    pub value: Value,
    pub start: Bound,
    pub end: Bound,
    pub start_index: Option<u64>,
    pub end_index: Option<u64>,
    pub conflicting: bool,
    /// Giờ gỡ. Trống là bản ghi đang dùng.
    pub removed_utc_ms: Option<UtcMs>,
    /// Khoảng thật sự phủ, như tra tại mốc: biên ở Lưu trữ tính từ đơn vị kế tiếp.
    covered: (Option<u64>, Option<u64>),
}

impl HistoryItem {
    fn order(&self) -> (bool, Option<u64>, Uuid) {
        let missing = self.start_index.is_none() && self.start != Bound::Unknown;
        (missing, self.start_index, self.fact_id)
    }

    fn only_here(&self) -> bool {
        only_here(self.start, self.end)
    }

    fn certain_at(&self, i: u64) -> bool {
        self.removed_utc_ms.is_none()
            && !self.value.is_null()
            && matches!(
                coverage_at((self.start, self.covered.0), (self.end, self.covered.1), i),
                Coverage::Certain
            )
    }
}

// Hai khoảng phủ chắc chắn cùng giao nhau thì cùng phủ đầu muộn hơn.
// Chỉ xét các đầu có vị trí, kể cả khi cuối chưa rõ hoặc khoảng bị đảo.
// Trong Chương có bản ghi «chỉ trong Chương này» thì các khoảng khác không được đọc, nên hai khoảng
// chỉ mâu thuẫn khi còn cùng phủ một đơn vị ngoài các Chương đó.
fn mark_conflicts(group: &mut [HistoryItem], last_unit: Option<u64>) {
    let covered: BTreeMap<_, _> = group
        .iter()
        .filter(|item| item.only_here() && item.removed_utc_ms.is_none())
        .filter_map(|item| item.covered.0.zip(item.covered.1))
        .collect();
    let first_free = |mut i: u64| {
        while let Some((_, &end)) = covered.range(..=i).next_back().filter(|(_, end)| **end > i) {
            i = end;
        }
        i
    };
    // Thứ tự trình bày để đầu ở Lưu trữ xuống cuối, nên ở đây xếp riêng theo khoảng thật sự phủ.
    let mut by_start: Vec<_> = (0..group.len()).collect();
    by_start.sort_by_key(|&n| group[n].covered.0);
    for (at, &n) in by_start.iter().enumerate() {
        let Some(start) = group[n].covered.0 else {
            continue;
        };
        let here = group[n].only_here();
        let i = if here { start } else { first_free(start) };
        if last_unit.is_some_and(|last| i > last) || !group[n].certain_at(i) {
            continue;
        }
        for &m in &by_start[..at] {
            let other = &group[m];
            if other.only_here() == here && other.certain_at(i) && other.value != group[n].value {
                group[m].conflicting = true;
                group[n].conflicting = true;
            }
        }
    }
}

/// Đọc một hoặc mọi thuộc tính, không sửa dữ kiện khi đổi thứ tự kể.
/// `include_removed` thêm bản ghi đã gỡ vào đúng chỗ, không tính chúng là đang đối chiếu.
/// Trả module.off, notfound.object và input.invalid như tra tại mốc.
pub fn history<'db>(
    tx: &Transaction<'db>,
    timeline: &dyn TimelineProvider<Transaction<'db>>,
    wiki: &dyn WikiProvider<Transaction<'db>>,
    context_id: ContextId,
    profile_id: Uuid,
    attribute_code: Option<&str>,
    include_removed: bool,
) -> Result<Vec<HistoryItem>, AppError> {
    let mut view = View::read(
        tx,
        timeline,
        wiki,
        context_id,
        profile_id,
        attribute_code,
        false,
    )?;
    let rows = Fact::load(
        tx,
        context_id,
        Some(view.profile),
        attribute_code,
        if include_removed {
            Rows::All
        } else {
            Rows::InUse
        },
    )?;
    if attribute_code.is_none() {
        let story = readable_story(tx, context_id, None)?;
        let codes = rows.iter().map(|row| row.attribute_code.as_str());
        view.many = many_codes(tx, wiki, Uuid::from_bytes(story), codes)?;
    }
    Ok(ordered(&view, rows))
}

pub(super) fn ordered(view: &View, rows: Vec<Fact>) -> Vec<HistoryItem> {
    let mut items: Vec<_> = rows
        .into_iter()
        .map(|f| {
            let (start_index, end_index) = view.live_span(f.start, f.end);
            HistoryItem {
                fact_id: f.id,
                attribute_code: f.attribute_code,
                value: f.value,
                start: f.start,
                end: f.end,
                start_index,
                end_index,
                conflicting: false,
                removed_utc_ms: f.removed_utc_ms,
                covered: view.span(f.start, f.end),
            }
        })
        .collect();
    items.sort_unstable_by(|a, b| {
        a.attribute_code
            .cmp(&b.attribute_code)
            .then_with(|| a.order().cmp(&b.order()))
    });
    for group in items.chunk_by_mut(|a, b| a.attribute_code == b.attribute_code) {
        // Trường nhiều điều: chồng nhau không phải mâu thuẫn.
        if group
            .first()
            .is_some_and(|item| !view.many.contains(&item.attribute_code))
        {
            mark_conflicts(group, view.last_unit());
        }
    }
    items
}
