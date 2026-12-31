//! Đổi ID trong nhật ký gộp khi Truyện được sao chép (P-M85).
use super::*;

fn moved(id: &mut Uuid, ids: &dyn Fn(Uuid) -> Option<Uuid>) {
    *id = ids(*id).unwrap_or(*id);
}

fn moved_bytes(id: &mut Option<[u8; 16]>, ids: &dyn Fn(Uuid) -> Option<Uuid>) {
    *id = id.map(|old| ids(Uuid::from_bytes(old)).map_or(old, Uuid::into_bytes));
}

impl Boundary {
    fn remap(&mut self, ids: &dyn Fn(Uuid) -> Option<Uuid>) {
        for id in [
            &mut self.chapter,
            &mut self.scene,
            &mut self.anchor,
            &mut self.event,
        ] {
            moved_bytes(id, ids);
        }
    }
}

impl LogEntry {
    /// Bản sao của dòng nhật ký, trống khi chính bản ghi không được sao chép: giữ lại thì hoàn
    /// tác ở bản sao sẽ sửa bản ghi của Truyện gốc.
    fn remap(mut self, ids: &dyn Fn(Uuid) -> Option<Uuid>) -> Option<Self> {
        match &mut self {
            Self::Fact(change) => {
                let row = &mut change.after;
                row.id = ids(row.id)?;
                moved(&mut row.context.0, ids);
                moved(&mut row.profile, ids);
                moved_bytes(&mut row.evidence, ids);
                moved_bytes(&mut row.line, ids);
                row.start.remap(ids);
                row.end.remap(ids);
                // Việc Cần xử lý không đi theo gói, ID này là việc của Truyện gốc.
                change.review_id = None;
            }
            Self::Relation(change) => {
                let row = &mut change.relation_after;
                row.id = ids(row.id)?;
                moved(&mut row.context, ids);
                moved(&mut row.relation, ids);
                moved(&mut change.previous, ids);
                moved_bytes(&mut row.evidence, ids);
                moved_bytes(&mut row.line, ids);
                row.start.remap(ids);
                row.end.remap(ids);
            }
        }
        Some(self)
    }
}

pub(in crate::modules::m07_facts) fn remap_log(
    log: &Value,
    ids: &dyn Fn(Uuid) -> Option<Uuid>,
) -> Result<Option<Value>, serde_json::Error> {
    let entries: Vec<_> = Option::<Vec<LogEntry>>::deserialize(log)?
        .unwrap_or_default()
        .into_iter()
        .filter_map(|entry| entry.remap(ids))
        .collect();
    if entries.is_empty() {
        return Ok(None);
    }
    serde_json::to_value(entries).map(Some)
}
