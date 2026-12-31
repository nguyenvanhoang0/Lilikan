//! N3 hỏi mô-đun trước khi đổi ngôn ngữ của một Doc, trong cùng giao dịch ghi.
use rusqlite::Transaction;

use crate::common::{error::AppError, id::DocId};

/// Mô-đun giữ quan hệ phụ thuộc ngôn ngữ của Doc. Chỉ đọc: có Doc vướng thì N3 không ghi gì.
pub trait DocLanguageHook {
    /// Các Doc mà quan hệ với `doc_id` sẽ sai nếu nó mang `language_tag`. Rỗng là đổi được.
    fn conflicts(
        &self,
        tx: &Transaction<'_>,
        doc_id: DocId,
        language_tag: &str,
    ) -> Result<Vec<DocId>, AppError>;
}
