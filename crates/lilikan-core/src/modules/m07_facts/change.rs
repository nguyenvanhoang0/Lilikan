//! Thay đổi của một lượt ghi dữ kiện: nhận ra lượt gửi lại, sửa một bản ghi, hoàn tác (phiếu P-K06).
use super::storage::{Removal, mark_removed};
use super::*;

/// Giá trị và hai biên của một bản ghi tại một lúc.
/// Giá trị giữ nguyên chữ JSON đã lưu để hoàn tác trả đúng từng ký tự.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FactSnapshot {
    pub value: String,
    pub start: Bound,
    pub end: Bound,
}

impl FactSnapshot {
    // So giá trị theo nội dung JSON, không theo thứ tự khóa hay khoảng trắng.
    pub(super) fn matches(&self, fact: &Fact) -> bool {
        self.start == fact.start
            && self.end == fact.end
            && serde_json::from_str::<Value>(&self.value).is_ok_and(|v| v == fact.value)
    }
}

/// Một hàng đã bị lượt ghi đụng. `before` trống là hàng mới thêm.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RowChange {
    pub fact_id: Uuid,
    pub before: Option<FactSnapshot>,
    pub after: FactSnapshot,
}

impl RowChange {
    pub(super) fn applied(&self, fact: &Fact) -> bool {
        fact.removed_utc_ms.is_none() && self.after.matches(fact)
    }
    // Không so giờ gỡ: tác giả tự gỡ hàng vừa thêm cũng là đã hoàn tác.
    pub(super) fn undone(&self, fact: &Fact) -> bool {
        match &self.before {
            Some(before) => fact.removed_utc_ms.is_none() && before.matches(fact),
            None => fact.removed_utc_ms.is_some() && self.after.matches(fact),
        }
    }
}

/// Kết quả một lượt ghi hoặc sửa, đủ để hoàn tác. Chuyển được qua JSON để màn giữ cho nút Hoàn tác.
/// `rows` trống nghĩa là lượt đó không ghi gì.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FactChange {
    pub context_id: ContextId,
    /// Hồ sơ sau chuyển hướng lúc ghi.
    pub profile_id: Uuid,
    pub attribute_code: String,
    /// Bản ghi mới, bản ghi trùng đầu hoặc bản ghi được sửa.
    pub fact_id: Uuid,
    pub rows: Vec<RowChange>,
}

fn changed_since() -> AppError {
    AppError::new("conflict.state").with_detail("fact changed")
}

impl Facts<'_, '_> {
    /// Kết thúc lượt ghi: có đổi hàng nào thì xét lại việc Cần xử lý.
    pub(super) fn finish(
        &self,
        v: &View,
        fact_id: Uuid,
        rows: Vec<RowChange>,
        now: UtcMs,
    ) -> Result<FactChange, AppError> {
        if !rows.is_empty() {
            self.refresh(v, now)?;
        }
        Ok(FactChange {
            context_id: self.context_id,
            profile_id: v.profile,
            attribute_code: self.attribute_code.into(),
            fact_id,
            rows,
        })
    }

    /// Bản ghi mà `op_id` đã tạo, khi lượt gửi lại cùng nội dung. Chưa có thì trả `None`.
    /// `end` trống là không so biên cuối, vì lượt ghi sau có thể đã cắt nó.
    pub(super) fn replayed(
        &self,
        v: &View,
        op_id: OpId,
        value: &str,
        start: Bound,
        end: Option<Bound>,
    ) -> Result<Option<Uuid>, AppError> {
        let id = op_id.0;
        // Tra cả bảng: ID có thể nằm ở hồ sơ, thuộc tính hoặc nhánh khác.
        if !self
            .tx
            .prepare_cached("SELECT 1 FROM moc_fact_states WHERE fact_id=?")?
            .exists([id.as_bytes()])?
        {
            return Ok(None);
        }
        let fact = self.find(v, id)?.ok_or_else(changed_since)?;
        let sent = FactSnapshot {
            value: value.into(),
            start,
            end: end.unwrap_or(fact.end),
        };
        if fact.removed_utc_ms.is_none() && sent.matches(&fact) {
            Ok(Some(id))
        } else {
            Err(changed_since())
        }
    }

    /// Sửa giá trị và biên của đúng một bản ghi, không cắt hay kéo dài bản ghi khác.
    /// Khác `seen` trả conflict.stale; bản ghi đã gỡ trả conflict.state; sai đích trả notfound.object.
    /// Bản ghi đã đúng giá trị và biên mới thì thành công, không ghi.
    /// Trường nhiều điều mà sửa thành trùng một điều đang có thì trả conflict.state kèm ID bản ghi đó.
    #[allow(clippy::too_many_arguments, reason = "chữ ký chốt ở phiếu P-K06")]
    pub fn update_fact(
        &self,
        id: Uuid,
        seen: &FactSnapshot,
        value: &str,
        start: Bound,
        end: Bound,
        now: UtcMs,
    ) -> Result<FactChange, AppError> {
        let v = self.view(true)?;
        let Some(fact) = self.check_update(&v, id, seen, value, (start, end), false)? else {
            return self.finish(&v, id, vec![], now);
        };
        let row = self.chain(&v).rewrite(&fact, Some(value), start, end)?;
        self.finish(&v, id, vec![row], now)
    }

    /// Kiểm một lượt sửa và trả bản ghi cần sửa. Trống là bản ghi đã đúng như muốn.
    /// `converts` cho đổi một khoảng thành «chỉ trong Chương này»; không thì hai biên cùng một Chương
    /// là khoảng rỗng.
    pub(super) fn check_update(
        &self,
        v: &View,
        id: Uuid,
        seen: &FactSnapshot,
        value: &str,
        (start, end): (Bound, Bound),
        converts: bool,
    ) -> Result<Option<Fact>, AppError> {
        let fact = self.find(v, id)?.ok_or_else(missing)?;
        if fact.removed_utc_ms.is_some() {
            return Err(changed_since());
        }
        storage::validate(value)?;
        let after = FactSnapshot {
            value: value.into(),
            start,
            end,
        };
        if after.matches(&fact) {
            return Ok(None);
        }
        if !seen.matches(&fact) {
            return Err(AppError::new("conflict.stale"));
        }
        // Biên giữ nguyên có thể trỏ Chương không còn trong mạch, khi đó không xét được thứ tự.
        if start != fact.start && start != Bound::Unknown {
            v.required(start, "start")?;
        }
        if end != fact.end && !matches!(end, Bound::Unknown | Bound::Ongoing) {
            v.required(end, "end")?;
        }
        // Bản ghi «chỉ trong Chương này» chuyển được sang trọn một Chương khác.
        if (start, end) != (fact.start, fact.end)
            && !((converts || fact.only_here()) && only_here(start, end))
            && matches!((v.index(start), v.index(end)), (Some(i), Some(j)) if i >= j)
        {
            return Err(invalid("end", "end_not_after_start"));
        }
        if self.is_many(v) {
            self.require_new_item(v, value, start, end, Some(&fact))?;
        }
        Ok(Some(fact))
    }

    /// Trả đúng các hàng của lượt ghi hoặc lượt sửa về như trước; hàng mới thêm thì đánh dấu gỡ.
    /// Phạm vi đang mở khác, hoặc có hàng đã đổi tiếp, trả conflict.state và không ghi gì.
    /// Mọi hàng đã như sau khi hoàn tác thì thành công, không ghi.
    /// Không kiểm lại biên cũ: nó có thể trỏ Chương đã vào Lưu trữ.
    pub fn undo_record(&self, change: &FactChange, now: UtcMs) -> Result<(), AppError> {
        let v = self.view(true)?;
        // So phạm vi trước: gộp hồ sơ để yên bản ghi trùng của hồ sơ nguồn, mọi cột như cũ.
        if (
            change.context_id,
            change.profile_id,
            change.attribute_code.as_str(),
        ) != (self.context_id, v.profile, self.attribute_code)
        {
            return Err(changed_since());
        }
        let facts = self.load_all(&v)?;
        let rows = change
            .rows
            .iter()
            .map(|row| Some((row, facts.iter().find(|f| f.id == row.fact_id)?)))
            .collect::<Option<Vec<_>>>()
            .ok_or_else(changed_since)?;
        if rows.iter().all(|(row, fact)| row.undone(fact)) {
            return Ok(());
        }
        if !rows.iter().all(|(row, fact)| row.applied(fact)) {
            return Err(changed_since());
        }
        let chain = self.chain(&v);
        for (row, _) in rows {
            match &row.before {
                Some(before) => chain.write(row.fact_id, before)?,
                None => mark_removed(self.tx, row.fact_id, Some((now, Removal::Undo)))?,
            }
        }
        self.refresh(&v, now)
    }
}
