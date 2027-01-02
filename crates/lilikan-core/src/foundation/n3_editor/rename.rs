//! Quản lý tên Bản thảo và Doc chính của Chương.
use super::*;
use crate::foundation::n1_vault::object_registry::read_object;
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
                let scope_id = read_context_scope(tx, req.context_id)?;
                write_title(
                    tx,
                    (Some(scope_id), Some(req.context_id.0)),
                    req.doc_id,
                    &title,
                    req.op_id,
                    utc_now()?,
                )?;
            }
            Ok(EdDocRenameRes { title })
        })
    }
}

fn write_title(
    tx: &Transaction<'_>,
    (scope_id, context_id): (Option<Uuid>, Option<Uuid>),
    doc_id: DocId,
    title: &str,
    op_id: OpId,
    now: UtcMs,
) -> Result<(), AppError> {
    if tx.execute(
        "UPDATE docs SET title=?2,updated_utc_ms=?3 WHERE doc_id=?1",
        params![doc_id.to_bytes(), title, now],
    )? != 1
    {
        return Err(AppError::new("notfound.object"));
    }
    append_core_event(
        tx,
        &NewCoreEvent {
            event_kind: "doc.renamed",
            scope_id,
            context_id,
            object_id: Some(doc_id.0),
            object_kind: Some("doc"),
            payload: Some(&json!({ "op_id": op_id })),
        },
        now,
    )?;
    Ok(())
}

/// Nhận tên Doc từ gói trong giao dịch của lượt nhập, cho cả bản thảo lẫn bản dịch của Chương.
/// Không tạo revision. Tên sai trả `input.invalid`, Doc vắng trả `notfound.object`.
pub(in crate::foundation) fn take_doc_title(
    tx: &Transaction<'_>,
    doc_id: Uuid,
    title: &str,
    job_id: Uuid,
    now: UtcMs,
) -> Result<(), AppError> {
    let title = checked_title(title)?;
    let scope_id = read_object(tx, doc_id)?.and_then(|object| object.owner_scope_id);
    write_title(
        tx,
        (scope_id, None),
        DocId(doc_id),
        &title,
        OpId(job_id),
        now,
    )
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

/// Trả tên cho Doc vừa thôi làm Doc chính của Chương, ngược với [`clear_chapter_doc_title`].
pub(in crate::foundation) fn return_draft_title(
    tx: &Transaction<'_>,
    doc_id: DocId,
    title: &str,
) -> Result<(), AppError> {
    tx.execute(
        "UPDATE docs SET title = ?2 WHERE doc_id = ?1",
        params![doc_id.to_bytes(), title],
    )?;
    Ok(())
}
