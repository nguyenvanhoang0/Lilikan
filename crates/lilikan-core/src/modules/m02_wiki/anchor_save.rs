//! M2 nhận kết quả dò neo của N3 khi lưu Doc.

use rusqlite::Transaction;

use super::{OWNER_PART, citations, text_links};
use crate::{
    common::error::AppError,
    foundation::n3_editor::{
        DocTarget,
        anchor::{self, AnchorSaveChange, AnchorSaveHook, AnchorSaveNotice, ReturningAnchor},
    },
};

/// Điểm nối của M2 cho mọi neo của Wiki, không phân biệt vai. Bản ghi của M2 trỏ tới neo chứ
/// không giữ số lần gắn, nên neo dời thì không phải ghi gì thêm.
pub struct WikiAnchorSave;

impl AnchorSaveHook for WikiAnchorSave {
    fn owner_part(&self) -> &'static str {
        OWNER_PART
    }

    // Neo phải đi theo chữ cả khi Wiki tắt, để bật lại vẫn đúng chỗ.
    fn accepts(&self, tx: &Transaction<'_>, target: DocTarget) -> Result<bool, AppError> {
        let kind: String = tx.query_row(
            "SELECT context_kind FROM contexts WHERE context_id = ?1",
            [target.context_id.to_bytes()],
            |row| row.get(0),
        )?;
        Ok(matches!(kind.as_str(), "main" | "library"))
    }

    fn returning_roles(&self) -> &'static [&'static str] {
        &[text_links::NAME_ROLE, citations::CITATION_ROLE]
    }

    // Tên (P-G47) và nguồn trích (P-G63) đi theo đoạn bị tách, nối hay dời.
    fn paragraph_roles(&self) -> &'static [&'static str] {
        &[text_links::NAME_ROLE, citations::CITATION_ROLE]
    }

    fn choose_returning(
        &self,
        tx: &Transaction<'_>,
        target: DocTarget,
        returning: Vec<ReturningAnchor>,
    ) -> Result<Vec<ReturningAnchor>, AppError> {
        // Mỗi vai chỉ bỏ neo của mình.
        let returning = text_links::choose_returning(tx, target, returning)?;
        citations::choose_returning(tx, target, returning)
    }

    fn apply(&self, tx: &Transaction<'_>, notice: &AnchorSaveNotice<'_>) -> Result<(), AppError> {
        match notice.change {
            AnchorSaveChange::Relinked(_) => Ok(()),
            // Mất và mơ hồ như nhau với tác giả: không đoán chỗ, chờ gắn lại.
            AnchorSaveChange::NeedsRelink(_) => {
                anchor::mark_lost(tx, notice.anchor_id, OWNER_PART, notice.now).map(drop)
            }
        }
    }
}
