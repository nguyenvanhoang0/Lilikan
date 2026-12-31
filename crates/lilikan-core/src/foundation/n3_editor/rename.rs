//! Quản lý tên Bản thảo và Doc chính của Chương.
use super::*;
use crate::foundation::n2_library::{
    LibDocPlaceGetRes,
    update::{checked_title, doc_place, invalid_field},
};

/// Tên mới của Bản thảo trong ngữ cảnh đang mở.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EdDocRenameReq {
    pub op_id: OpId,
    pub context_id: ContextId,
    pub doc_id: DocId,
    pub title: String,
}

/// Tên đã lưu sau khi bỏ khoảng trắng hai đầu.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EdDocRenameRes {
    pub title: String,
}

impl Editor {
    /// Chỉ đổi tên Bản thảo hoặc bản dịch, không tạo revision. Sai tên hoặc Doc chính của Chương trả `input.invalid`,
    /// đích vắng hoặc đã Lưu trữ trả `notfound.*`.
    pub fn ed_doc_rename(&self, req: EdDocRenameReq) -> Result<EdDocRenameRes, AppError> {
        self.vault.write(DbFile::Workspace, |tx| {
            // Bản dịch trong Chương vẫn mang tên riêng; chỉ Doc chính và phần lấy tên Chương.
            let old = match doc_place(tx, req.context_id, req.doc_id)? {
                LibDocPlaceGetRes::Draft { title, .. }
                | LibDocPlaceGetRes::Chapter {
                    title,
                    role_code: Some(_),
                    ..
                } => title,
                LibDocPlaceGetRes::Chapter { .. } => return Err(invalid_field("doc_id")),
            };
            let title = checked_title(&req.title)?;
            if title != old {
                let now = utc_now()?;
                let scope_id = read_context_scope(tx, req.context_id)?;
                tx.execute(
                    "UPDATE docs SET title=?2,updated_utc_ms=?3 WHERE doc_id=?1",
                    params![req.doc_id.to_bytes(), title, now],
                )?;
                append_core_event(
                    tx,
                    &NewCoreEvent {
                        event_kind: "doc.renamed",
                        scope_id: Some(scope_id),
                        context_id: Some(req.context_id.0),
                        object_id: Some(req.doc_id.0),
                        object_kind: Some("doc"),
                        payload: Some(&json!({"op_id":req.op_id})),
                    },
                    now,
                )?;
            }
            Ok(EdDocRenameRes { title })
        })
    }
}

/// Chuyển tên sang Chương trong chính giao dịch N2 đã gắn Doc chính.
/// Không tạo revision hay thay mốc sửa nội dung. Doc bị thiếu trả `notfound.object`.
pub(in crate::foundation) fn clear_chapter_doc_title(
    tx: &Transaction<'_>,
    doc_id: DocId,
) -> Result<(), AppError> {
    if tx.execute(
        "UPDATE docs SET title = '' WHERE doc_id = ?1",
        [doc_id.to_bytes()],
    )? != 1
    {
        return Err(AppError::new("notfound.object"));
    }
    Ok(())
}
