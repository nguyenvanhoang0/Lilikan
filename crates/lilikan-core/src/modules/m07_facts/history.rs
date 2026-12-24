//! Lịch sử dữ kiện theo thứ tự kể hiện tại của M7.
use super::*;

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
}

impl HistoryItem {
    fn order(&self) -> (bool, Option<u64>, Uuid) {
        let missing = self.start_index.is_none() && self.start != Bound::Unknown;
        (missing, self.start_index, self.fact_id)
    }

    fn certain_at(&self, i: u64) -> bool {
        !self.value.is_null()
            && matches!(
                coverage_at(
                    (self.start, self.start_index),
                    (self.end, self.end_index),
                    i
                ),
                Coverage::Certain
            )
    }
}

// Hai khoảng phủ chắc chắn cùng giao nhau thì cùng phủ đầu muộn hơn.
// Chỉ xét các đầu có vị trí, kể cả khi cuối chưa rõ hoặc khoảng bị đảo.
fn mark_conflicts(group: &mut [HistoryItem]) {
    for n in 0..group.len() {
        let Some(i) = group[n].start_index else {
            continue;
        };
        let (earlier, rest) = group.split_at_mut(n);
        let current = &mut rest[0];
        if !current.certain_at(i) {
            continue;
        }
        for other in earlier {
            if other.certain_at(i) && other.value != current.value {
                other.conflicting = true;
                current.conflicting = true;
            }
        }
    }
}

/// Đọc một hoặc mọi thuộc tính, không sửa dữ kiện khi đổi thứ tự kể.
/// Trả module.off, notfound.object và input.invalid như tra tại mốc.
pub fn history<'db>(
    tx: &Transaction<'db>,
    timeline: &dyn TimelineProvider<Transaction<'db>>,
    wiki: &dyn WikiProvider<Transaction<'db>>,
    context_id: ContextId,
    profile_id: Uuid,
    attribute_code: Option<&str>,
) -> Result<Vec<HistoryItem>, AppError> {
    let view = View::read(
        tx,
        timeline,
        wiki,
        context_id,
        profile_id,
        attribute_code,
        false,
    )?;
    let mut items: Vec<_> = Fact::load(tx, context_id, Some(view.profile), attribute_code)?
        .into_iter()
        .map(|f| HistoryItem {
            fact_id: f.id,
            attribute_code: f.attribute_code,
            value: f.value,
            start: f.start,
            end: f.end,
            start_index: view.index(f.start),
            end_index: view.index(f.end),
            conflicting: false,
        })
        .collect();
    items.sort_unstable_by(|a, b| {
        a.attribute_code
            .cmp(&b.attribute_code)
            .then_with(|| a.order().cmp(&b.order()))
    });
    for group in items.chunk_by_mut(|a, b| a.attribute_code == b.attribute_code) {
        mark_conflicts(group);
    }
    Ok(items)
}
