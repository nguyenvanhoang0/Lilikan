//! Dùng chung và sao chép ý (phiếu P-F12), cùng hai trường nguồn và nơi dùng chung của `idea_get`.
use super::super::{copy, ideas};
use crate::{
    common::{UtcMs, error::AppError, id::OpId},
    foundation::{
        n1_vault::{provenance::list_provenance, storage::Vault},
        n2_library::shared_refs::list_using_scopes,
    },
};
use rusqlite::{OptionalExtension, Transaction};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

/// Ý nguồn của một bản sao.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaOrigin {
    /// ID ý nguồn. Trống khi dấu nguồn không còn giữ ID.
    pub id: Option<Uuid>,
    /// Tên như ở danh sách: tiêu đề, trống thì dòng đầu. Chỉ trống khi nguồn đã mất.
    pub title: String,
}

/// Truyện đang dùng chung ý, không tính Truyện ở Lưu trữ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaUsingStory {
    /// ID Truyện.
    pub id: Uuid,
    /// Tên Truyện.
    pub title: String,
}

/// Yêu cầu dùng ý Thư viện trong một Truyện.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaShareReq {
    /// ID lượt ghi. Không lưu, vì gửi lại cho cùng kết quả.
    pub op_id: OpId,
    /// ID ý tưởng ở Thư viện.
    pub idea_id: Uuid,
    /// Truyện sẽ dùng ý.
    pub story_id: Uuid,
}

/// Kết quả dùng ý trong một Truyện.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaShareRes {}

/// Dùng ý Thư viện trong một Truyện, vẫn một bản. Giữ nguyên lỗi từ M1.
pub fn idea_share(vault: &Vault, req: IdeaShareReq, now: UtcMs) -> Result<IdeaShareRes, AppError> {
    copy::share_idea(vault, req.idea_id, req.story_id, now)?;
    Ok(IdeaShareRes {})
}

/// Yêu cầu thôi dùng ý trong một Truyện.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaUnshareReq {
    /// ID lượt ghi. Không lưu, vì gửi lại cho cùng kết quả.
    pub op_id: OpId,
    /// ID ý tưởng ở Thư viện.
    pub idea_id: Uuid,
    /// Truyện thôi dùng ý.
    pub story_id: Uuid,
}

/// Kết quả thôi dùng ý trong một Truyện.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaUnshareRes {}

/// Thôi dùng ý trong một Truyện, giữ ý và mọi nơi dùng đã ghi. Giữ nguyên lỗi từ M1.
pub fn idea_unshare(vault: &Vault, req: IdeaUnshareReq) -> Result<IdeaUnshareRes, AppError> {
    copy::unshare_idea(vault, req.idea_id, req.story_id)?;
    Ok(IdeaUnshareRes {})
}

/// Yêu cầu sao chép ý sang phạm vi khác.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaCopyReq {
    /// ID lượt ghi, cũng là ID bản mới.
    pub op_id: OpId,
    /// ID ý nguồn.
    pub idea_id: Uuid,
    /// Phạm vi nhận bản sao.
    pub scope_id: Uuid,
}

/// Kết quả sao chép ý.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdeaCopyRes {
    /// ID bản mới.
    pub idea_id: Uuid,
}

/// Sao chép ý cùng thẻ sang phạm vi khác, có dấu nguồn. Giữ nguyên lỗi từ M1.
pub fn idea_copy(vault: &Vault, req: IdeaCopyReq, now: UtcMs) -> Result<IdeaCopyRes, AppError> {
    Ok(IdeaCopyRes {
        idea_id: copy::copy_idea(vault, req.op_id, req.idea_id, req.scope_id, now)?,
    })
}

// Dấu của lượt nhập gói hay tạo từ nguồn khác không phải là «Sao chép từ…».
pub(super) fn copied_from(
    tx: &Transaction<'_>,
    idea_id: Uuid,
) -> Result<Option<IdeaOrigin>, AppError> {
    let Some(entry) = list_provenance(tx, idea_id)?
        .into_iter()
        .find(|entry| entry.operation_kind == "copy")
    else {
        return Ok(None);
    };
    let title = match entry.source_object_id {
        Some(source) => match ideas::read_record(tx, source) {
            Ok(idea) => ideas::display_title(idea.title, &idea.body),
            Err(error) if error.code == "notfound.object" => String::new(),
            Err(error) => return Err(error),
        },
        None => String::new(),
    };
    Ok(Some(IdeaOrigin {
        id: entry.source_object_id,
        title,
    }))
}

/// Các Truyện đang dùng chung ý, bỏ Truyện ở Lưu trữ, theo thứ tự tác giả đã thêm.
pub(in crate::modules::m01_idea) fn used_in(
    tx: &Transaction<'_>,
    idea_id: Uuid,
) -> Result<Vec<IdeaUsingStory>, AppError> {
    let mut refs = list_using_scopes(tx, idea_id)?;
    // Thứ tự tác giả đã thêm; hàm nền xếp theo ID.
    refs.sort_by_key(|entry| entry.added_utc_ms);
    let mut statement = tx.prepare(
        "SELECT s.title FROM stories s JOIN objects o ON o.object_id = s.story_id
         WHERE s.story_id = ?1 AND o.lifecycle = 'active' AND o.presence = 'present'",
    )?;
    let mut stories = Vec::new();
    for entry in refs {
        let title = statement
            .query_row([entry.using_scope_id.as_bytes()], |row| row.get(0))
            .optional()?;
        if let Some(title) = title {
            stories.push(IdeaUsingStory {
                id: entry.using_scope_id,
                title,
            });
        }
    }
    Ok(stories)
}
