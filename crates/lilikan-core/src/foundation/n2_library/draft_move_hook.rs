//! Điểm nối của mô-đun khi Bản thảo đổi ngữ cảnh giữa Thư viện và Truyện (P-G75).

use rusqlite::{Connection, Transaction};
use uuid::Uuid;

use super::JoinedTranslation;
use crate::common::{
    UtcMs,
    error::AppError,
    id::{ContextId, DocId, OpId, StoryId},
};

/// Một Bản thảo đang đổi ngữ cảnh, trong giao dịch dời của N2. Doc, đầu và neo đã ở `to`.
#[derive(Clone, Copy)]
pub struct DraftRelocation {
    pub doc_id: DocId,
    pub from: ContextId,
    pub to: ContextId,
    /// Truyện nhận khi dời đi, Truyện trả khi hoàn tác.
    pub story_id: StoryId,
    pub now: UtcMs,
}

/// Đối tượng của Truyện giữ Bản thảo lại khi hoàn tác. `reason_key` ra thẳng `fields` của lỗi.
pub struct DraftReturnBlocker {
    pub object_id: Uuid,
    pub reason_key: &'static str,
}

/// Mô-đun tự chuyển dữ liệu của mình theo Bản thảo. Mô-đun đã đăng ký thì dữ liệu của nó không còn
/// chặn lượt dời. Lỗi từ bất kỳ điểm nối nào làm quay lui cả lượt.
pub trait DraftMoveHook {
    /// Mã mô-đun theo sổ chủ sở hữu, ví dụ `m01_idea`.
    fn module(&self) -> &'static str;

    /// Các bài phải đi cùng bài này, kể cả bài ở Lưu trữ, chưa gồm bài đi theo chính chúng. Chỉ đọc. N2 mở
    /// rộng lượt dời bằng danh sách này trước khi kiểm quyền sửa và bản cứu (P-G90).
    fn followers(
        &self,
        _conn: &Connection,
        _context_id: ContextId,
        _doc_id: DocId,
    ) -> Result<Vec<DocId>, AppError> {
        Ok(Vec::new())
    }

    /// Bài mà bài này đi theo. Có thì bài này không dời riêng được. Chỉ đọc.
    fn leader(
        &self,
        _conn: &Connection,
        _context_id: ContextId,
        _doc_id: DocId,
    ) -> Result<Option<DocId>, AppError> {
        Ok(None)
    }

    /// Bài vừa được lấy lại từ Lưu trữ. Mô-đun đưa nó về chỗ của bài nó đi theo và trả chỗ cũ của từng bài
    /// đã đổi chỗ, để lượt hoàn tác trả về đúng. Lỗi làm quay lui cả lượt.
    fn restored(
        &self,
        _tx: &Transaction<'_>,
        _op_id: OpId,
        _context_id: ContextId,
        _doc_id: DocId,
        _now: UtcMs,
    ) -> Result<Vec<JoinedTranslation>, AppError> {
        Ok(Vec::new())
    }

    /// Chuyển dữ liệu của Bản thảo vào Truyện. Trả ID đối tượng Thư viện mà Truyện vừa dùng chung
    /// **vì lượt này**, để lượt hoàn tác biết thôi dùng chung những gì.
    fn enter_story(
        &self,
        tx: &Transaction<'_>,
        draft: &DraftRelocation,
    ) -> Result<Vec<Uuid>, AppError>;

    /// Những gì phải gỡ trước khi Bản thảo về được Thư viện. Chỉ đọc.
    fn return_blockers(
        &self,
        tx: &Transaction<'_>,
        draft: &DraftRelocation,
    ) -> Result<Vec<DraftReturnBlocker>, AppError>;

    /// Chuyển dữ liệu của Bản thảo về Thư viện.
    fn leave_story(&self, tx: &Transaction<'_>, draft: &DraftRelocation) -> Result<(), AppError>;

    /// Thôi dùng chung các đối tượng `shared` mà lượt dời lúc `moved_utc_ms` đã thêm, trừ đối tượng
    /// Truyện còn dùng. Gọi một lần, sau khi mọi Bản thảo của lượt đã về.
    fn release_shared(
        &self,
        tx: &Transaction<'_>,
        story_id: StoryId,
        shared: &[Uuid],
        moved_utc_ms: UtcMs,
    ) -> Result<(), AppError>;
}
