//! Bài viết của mục. Mỗi mục của hồ sơ có tối đa một Doc, hồ sơ là chủ của Doc đó.

use rusqlite::{Connection, OptionalExtension, params};
use uuid::Uuid;

use super::super::{
    edit::conflict,
    invalid,
    profile::{editable_head, finish_edit, scope_language},
};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ContextId, DocId, OpId},
    },
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n3_editor::{DocKind, EdDocCreateReq, create_doc},
    },
};

/// Tạo Doc rỗng cho một mục đã thêm vào hồ sơ, kể cả mục đang ẩn. Mục đã có bài thì trả bài đó.
/// Lưu chữ về sau đi đường `ed_doc_save`.
/// Mục chưa thêm trả `input.invalid`, `op_id` đã dùng cho việc khác trả `conflict.state`,
/// hồ sơ ở Lưu trữ trả `notfound.archived`, Wiki tắt trả `module.off`.
pub fn create_section_body(
    vault: &Vault,
    op_id: OpId,
    profile_id: Uuid,
    section_code: &str,
    now: UtcMs,
) -> Result<DocId, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let head = editable_head(tx, profile_id)?;
        let current = tx
            .query_row(
                "SELECT body_doc_id FROM wiki_sections WHERE profile_id = ?1 AND section_code = ?2",
                params![head.id.as_bytes(), section_code],
                |row| row.get::<_, Option<[u8; 16]>>(0),
            )
            .optional()?
            .ok_or_else(|| invalid("section_code"))?
            .map(DocId::from_bytes);
        // N3 lấy op_id làm ID Doc và nhận lại Doc cũ, nên phải kiểm mã đã dùng trước khi gọi N3.
        if current != Some(DocId(op_id.0))
            && tx
                .prepare("SELECT 1 FROM objects WHERE object_id = ?1")?
                .exists([op_id.to_bytes()])?
        {
            return Err(conflict(section_code));
        }
        if let Some(doc_id) = current {
            return Ok(doc_id);
        }
        let doc_id = create_doc(
            tx,
            EdDocCreateReq {
                op_id,
                context_id: owner_context(tx, head.scope)?,
                volume_id: None,
                title: String::new(),
                doc_kind: DocKind::Body,
                language_tag: scope_language(vault, tx, head.scope)?,
            },
        )?
        .doc_id;
        tx.execute(
            "UPDATE wiki_sections SET body_doc_id = ?3 WHERE profile_id = ?1 AND section_code = ?2",
            params![head.id.as_bytes(), section_code, doc_id.to_bytes()],
        )?;
        finish_edit(tx, op_id, &head, now)?;
        Ok(doc_id)
    })
}

/// Ngữ cảnh gốc của phạm vi sở hữu hồ sơ: `main` của Truyện hoặc ngữ cảnh Thư viện.
fn owner_context(conn: &Connection, scope: Uuid) -> Result<ContextId, AppError> {
    conn.query_row(
        "SELECT context_id FROM contexts
         WHERE scope_id = ?1 AND context_kind IN ('library', 'main')",
        [scope.as_bytes()],
        |row| row.get(0).map(ContextId::from_bytes),
    )
    .optional()?
    .ok_or_else(|| AppError::new("notfound.object").with_detail("Wiki scope has no root context"))
}

/// Mã mục và Doc của mọi bài thuộc hồ sơ, kể cả bài của mục đang ẩn.
pub(in crate::modules::m02_wiki) fn section_bodies(
    conn: &Connection,
    profile_id: Uuid,
) -> Result<Vec<(String, Uuid)>, AppError> {
    let mut query = conn.prepare_cached(
        "SELECT section_code, body_doc_id FROM wiki_sections
         WHERE profile_id = ?1 AND body_doc_id IS NOT NULL ORDER BY section_code",
    )?;
    let rows = query.query_map([profile_id.as_bytes()], |row| {
        Ok((row.get(0)?, Uuid::from_bytes(row.get(1)?)))
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Chặn thao tác chưa mang được bài theo hồ sơ: sao chép (P-K08), gộp (P-K09). Còn bài thì trả `conflict.state`.
pub(in crate::modules::m02_wiki) fn require_no_bodies(
    conn: &Connection,
    profile_id: Uuid,
) -> Result<(), AppError> {
    match section_bodies(conn, profile_id)?.first() {
        Some((code, _)) => Err(AppError::new("conflict.state").with_detail(format!(
            "Wiki profile {profile_id} has a body in section {code}"
        ))),
        None => Ok(()),
    }
}
