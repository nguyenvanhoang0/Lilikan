//! Đọc mốc cũ chỉ để dò chỗ con trỏ (P-G40). Mốc hỏng thì coi như không tìm ra đoạn, và để lại mã lỗi cho
//! adapter ghi chẩn đoán.

use std::{
    cell::{Cell, RefCell},
    collections::HashSet,
    sync::PoisonError,
};

use rusqlite::Connection;
use serde_json::Value;
use uuid::Uuid;

use super::Editor;
use crate::{common::error::AppError, foundation::n4_versions};

/// Mốc cũ đọc lỗi của một lần mở kho.
#[derive(Default)]
pub(super) struct DamagedHistory {
    seen: HashSet<Uuid>,
    unreported: Vec<String>,
}

/// Một lượt mở có thể phải đọc nội dung của tối đa một mốc cũ.
#[derive(Default)]
pub(super) struct HistoryProbe {
    damaged: RefCell<Option<(Uuid, String)>>,
    transaction_lost: Cell<bool>,
}

impl HistoryProbe {
    /// Nội dung của mốc cũ, hoặc `None` khi mốc hỏng. Lỗi bận và mã khác vẫn trả lên.
    ///
    /// Lỗi đọc ổ đĩa làm SQLite tự lùi cả giao dịch đang mở, nên khi đó trả lỗi để `probe_history` chạy lại
    /// từ đầu; lượt sau bỏ qua mốc này.
    pub(super) fn read_old_content(
        &self,
        conn: &Connection,
        revision_id: Uuid,
        key: &str,
    ) -> Result<Option<Value>, AppError> {
        if self.damaged.borrow().is_some() {
            return Ok(None);
        }
        match n4_versions::read_content(conn, key) {
            Ok(content) => Ok(Some(content)),
            Err(error) if is_damaged(&error) => {
                self.damaged
                    .replace(Some((revision_id, error.code.clone())));
                self.transaction_lost.set(conn.is_autocommit());
                if self.transaction_lost.get() {
                    Err(error)
                } else {
                    Ok(None)
                }
            }
            Err(error) => Err(error),
        }
    }
}

/// Mã của `loi.toml` cho nội dung không còn đọc được, khác với kho đang bận.
fn is_damaged(error: &AppError) -> bool {
    matches!(error.code.as_str(), "db.integrity" | "io.unreadable")
}

impl Editor {
    /// Chạy một lượt đọc có thể dò mốc cũ, và ghi nhận mốc hỏng gặp trong lượt đó.
    pub(super) fn probe_history<T>(
        &self,
        run: impl Fn(&HistoryProbe) -> Result<T, AppError>,
    ) -> Result<T, AppError> {
        let probe = HistoryProbe::default();
        let mut result = run(&probe);
        if probe.transaction_lost.get() {
            result = run(&probe);
        }
        if let Some((revision_id, code)) = probe.damaged.into_inner() {
            let mut history = self
                .damaged_history
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            if history.seen.insert(revision_id) {
                history.unreported.push(code);
            }
        }
        result
    }

    /// Lấy mã lỗi của các mốc cũ hỏng chưa báo, mỗi mốc một mã trong một lần mở kho. Adapter gọi sau
    /// `ed_resume_get` và `ed_doc_open` để ghi chẩn đoán.
    pub fn take_damaged_history(&self) -> Vec<String> {
        let mut history = self
            .damaged_history
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        std::mem::take(&mut history.unreported)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::error::ERROR_CODES;

    // Nghiệm thu P-G40 ca 5: kho bận và mọi mã khác vẫn trả lên để tác giả bấm Đọc lại.
    #[test]
    fn only_unreadable_content_counts_as_damage() {
        let damaged: Vec<_> = ERROR_CODES
            .iter()
            .map(|(code, _)| *code)
            .filter(|code| is_damaged(&AppError::new(code)))
            .collect();
        assert_eq!(damaged, ["db.integrity", "io.unreadable"]);
    }
}
