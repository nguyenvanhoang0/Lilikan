//! Lệnh «Viết từ ý này» (phiếu P-F38).
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ContextId, DocId, OpId},
    },
    foundation::n1_vault::storage::Vault,
    modules::m01_idea as idea,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

/// Yêu cầu tạo bản thảo có sẵn chữ của ý.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaDraftCreateReq {
    /// ID lượt ghi, cũng là ID của bản thảo và của lượt dùng.
    pub op_id: OpId,
    /// ID ý tưởng.
    pub idea_id: Uuid,
    /// Nơi nhận bản thảo: phạm vi của ý, hoặc một Truyện đang dùng ý.
    pub scope_id: Uuid,
}

/// Bản thảo vừa tạo, đủ để mở Soạn thảo.
#[derive(Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaDraftCreateRes {
    /// Ngữ cảnh của nơi nhận.
    pub context_id: ContextId,
    /// ID bản thảo.
    pub doc_id: DocId,
    /// ID lượt dùng «Dự định dùng».
    pub use_id: Uuid,
}

/// Tạo bản thảo từ ý. Giữ nguyên lỗi từ M1.
pub fn idea_draft_create(
    vault: &Vault,
    req: IdeaDraftCreateReq,
    now: UtcMs,
) -> Result<IdeaDraftCreateRes, AppError> {
    let made = idea::draft_from_idea(vault, req.op_id, req.idea_id, req.scope_id, now)?;
    Ok(IdeaDraftCreateRes {
        context_id: made.target.context_id,
        doc_id: made.target.doc_id,
        use_id: made.use_id,
    })
}
