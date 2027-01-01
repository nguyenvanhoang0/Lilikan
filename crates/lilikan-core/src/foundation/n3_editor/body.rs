//! Điểm nối N3 cho phần sở hữu Doc nội dung trong giao dịch nghiệp vụ của phần đó.

use rusqlite::{Connection, Transaction};
use serde_json::Value;
use uuid::Uuid;

use super::{
    DocTarget, DocWrite, Editor, SaveKind, anchor::AnchorSaveHook, n4_versions, read_context_owner,
};
use crate::common::{UtcMs, error::AppError, id::OpId};

/// Mốc làm việc và cây Doc đọc từ cùng snapshot của bên gọi.
pub struct BodyRevision {
    pub revision_id: Uuid,
    pub content: Value,
}

/// Đọc đầu làm việc của Doc body, kể cả khi Doc hay cả Truyện đang ở Lưu trữ.
/// Phần sở hữu nghiệp vụ quyết định có cho đọc bản Lưu trữ tại đích này hay không.
pub fn read(conn: &Connection, target: DocTarget) -> Result<BodyRevision, AppError> {
    read_context_owner(conn, target.context_id)?;
    require_body(conn, target)?;
    let revision = n4_versions::read_working_revision(conn, target.context_id, target.doc_id)?;
    Ok(BodyRevision {
        revision_id: revision.revision_id,
        content: n4_versions::read_content(conn, &revision.content_key)?,
    })
}

/// Ghi Doc body trong giao dịch của phần sở hữu sau khi phần đó đã kiểm quyền nghiệp vụ.
/// Mốc cũ trả `conflict.stale`; dùng lại mã thao tác khác yêu cầu trả `conflict.state`.
/// Nội dung đổi thì neo của Doc được dò và báo cho `hooks` trong cùng giao dịch; lỗi của điểm nối
/// được trả nguyên để bên gọi quay lui. Danh sách là bắt buộc: chỉ truyền rỗng khi Doc chưa thể có neo.
pub fn save(
    tx: &Transaction<'_>,
    target: DocTarget,
    op_id: OpId,
    expected_rev: Uuid,
    content: Value,
    hooks: &[&dyn AnchorSaveHook],
    now: UtcMs,
) -> Result<Uuid, AppError> {
    require_body(tx, target)?;
    let result = Editor::write_doc(
        tx,
        DocWrite {
            op_id,
            target,
            expected_rev,
            save_kind: SaveKind::Manual,
            content,
        },
        false,
        hooks,
        || Ok(now),
    )?;
    Ok(result.revision_id)
}

fn require_body(conn: &Connection, target: DocTarget) -> Result<(), AppError> {
    let valid: bool = conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM docs d JOIN objects o ON o.object_id = d.doc_id
         WHERE d.doc_id = ?1 AND d.doc_kind = 'body' AND o.presence = 'present'
           AND o.lifecycle <> 'purged_stub')",
        [target.doc_id.to_bytes()],
        |row| row.get(0),
    )?;
    if !valid {
        return Err(AppError::new("notfound.object"));
    }
    Ok(())
}
