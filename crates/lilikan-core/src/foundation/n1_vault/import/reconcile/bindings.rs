//! Đổi số lần gắn trong bản ghi của gói sang số ở kho này (P-A86). Codec chỉ khai chỗ, không tự đổi.

use std::collections::BTreeSet;

use rusqlite::Connection;
use serde_json::{Value, json};
use uuid::Uuid;

use super::{
    super::{records::uuid, reference_path},
    AppError, BindingNumbers, RestoreCodec,
};

#[derive(Default)]
pub(in crate::foundation::n1_vault::import) struct Rebound {
    numbers: BindingNumbers,
    /// Neo được gắn trong chính việc nhập này, kể cả ở lượt bị ngắt.
    placed: BTreeSet<Uuid>,
}

impl Rebound {
    pub(super) fn known(numbers: BindingNumbers) -> Self {
        Self {
            numbers,
            placed: BTreeSet::new(),
        }
    }

    pub(in crate::foundation::n1_vault::import) fn place(
        &mut self,
        numbers: impl IntoIterator<Item = ((Uuid, i64), i64)>,
    ) {
        for ((anchor, source), number) in numbers {
            self.placed.insert(anchor);
            self.numbers.insert((anchor, source), number);
        }
    }

    pub(in crate::foundation::n1_vault::import) fn is_placed(&self, anchor: Uuid) -> bool {
        self.placed.contains(&anchor)
    }

    /// Hàng neo hay lần gắn của gói đã có số ở kho này, kể cả từ lượt nhập trước của đúng gói.
    pub(in crate::foundation::n1_vault::import) fn covers(&self, record: &Value) -> bool {
        let number = match record["kind"].as_str() {
            Some("text_anchor") => &record["current_binding_no"],
            Some("anchor_revision") => &record["binding_no"],
            _ => return false,
        };
        uuid(record, "anchor_id")
            .zip(number.as_i64())
            .is_some_and(|key| self.numbers.contains_key(&key))
    }

    /// Lượt lưu xen giữa hai lô có thể đã dời neo sang lần gắn mới hơn. Bản ghi chưa nạp phải trỏ
    /// lần đó, không thì phần sở hữu không còn theo được neo.
    pub(in crate::foundation::n1_vault::import) fn refresh(
        &mut self,
        db: &Connection,
    ) -> Result<(), AppError> {
        let mut latest = db.prepare_cached(
            "SELECT max(binding_no) FROM anchor_revisions
             WHERE anchor_id = ?1 AND attachment_code <> 'lost'",
        )?;
        for &anchor in &self.placed {
            let live: Option<i64> = latest.query_row([anchor.as_bytes()], |row| row.get(0))?;
            let known = || (anchor, i64::MIN)..=(anchor, i64::MAX);
            let newest = self.numbers.range(known()).map(|(_, number)| *number).max();
            if let (Some(live), Some(newest)) = (live, newest)
                && live > newest
            {
                for (_, number) in self.numbers.range_mut(known()) {
                    if *number == newest {
                        *number = live;
                    }
                }
            }
        }
        Ok(())
    }

    pub(super) fn apply(&self, record: &mut Value, codec: &dyn RestoreCodec) {
        if self.numbers.is_empty() {
            return;
        }
        for &(path, anchor, binding, _) in codec.anchor_bindings(record) {
            let change = |item: &mut Value| {
                if let Some(key) = uuid(item, anchor).zip(item[binding].as_i64())
                    && let Some(number) = self.numbers.get(&key)
                {
                    item[binding] = json!(number);
                }
            };
            if path.is_empty() {
                change(record);
            } else {
                let Ok(()) = reference_path::visit(&mut *record, path, &mut |item| {
                    change(item);
                    Ok::<_, std::convert::Infallible>(())
                });
            }
        }
    }
}
