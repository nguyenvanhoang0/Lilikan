//! Đầu Doc và lịch sử của Bản thảo đã dời từ Thư viện vào Truyện (P-A52).

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use uuid::Uuid;

use super::{Revision, find_revision, storage::uuid_at};
use crate::common::{
    error::AppError,
    id::{ContextId, DocId},
};

/// Hai ngữ cảnh có revision đọc được từ `context_id` cho đúng Doc này. Phần tử sau là ngữ cảnh
/// Thư viện khi Doc đã dời vào Truyện của ngữ cảnh chính đang đọc, còn lại lặp phần tử đầu.
/// Tra ngữ cảnh Thư viện của kho hiện tại, vì gói phục hồi đổi ID đó qua `library_aliases`.
pub(in crate::foundation) fn history_contexts(
    conn: &Connection,
    context_id: ContextId,
    doc_id: DocId,
) -> Result<[ContextId; 2], AppError> {
    let library = conn
        .query_row(
            "SELECT library.context_id
             FROM contexts main
             JOIN scopes story ON story.scope_id = main.scope_id AND story.scope_kind = 'story'
             JOIN objects doc ON doc.object_id = ?2 AND doc.owner_scope_id = main.scope_id
             JOIN doc_heads head ON head.context_id = main.context_id AND head.doc_id = ?2
             JOIN contexts library ON library.context_kind = 'library'
             WHERE main.context_id = ?1 AND main.context_kind = 'main'
               AND NOT EXISTS (SELECT 1 FROM doc_heads old
                               WHERE old.context_id = library.context_id AND old.doc_id = ?2)",
            params![context_id.to_bytes(), doc_id.to_bytes()],
            |row| row.get(0).map(ContextId::from_bytes),
        )
        .optional()?;
    Ok([context_id, library.unwrap_or(context_id)])
}

/// Đọc mốc của đúng Doc mà ngữ cảnh được thấy. Trả `None` cho mốc của Doc hoặc nhánh khác.
pub(in crate::foundation) fn find_visible_revision(
    conn: &Connection,
    context_id: ContextId,
    doc_id: DocId,
    revision_id: Uuid,
) -> Result<Option<Revision>, AppError> {
    let Some(revision) = find_revision(conn, revision_id)?.filter(|rev| rev.doc_id == doc_id)
    else {
        return Ok(None);
    };
    let visible = revision.context_id == context_id
        || history_contexts(conn, context_id, doc_id)?.contains(&revision.context_id);
    Ok(visible.then_some(revision))
}

/// Chuyển đầu và mọi tip của Doc sang ngữ cảnh đích, giữ nguyên revision và bản chính.
/// Trả ID các phiên bản để bên gọi đổi phạm vi sở hữu. Doc còn đầu ở nơi khác trả `conflict.state`.
pub(in crate::foundation) fn move_head(
    tx: &Transaction<'_>,
    from: ContextId,
    to: ContextId,
    doc_id: DocId,
) -> Result<Vec<Uuid>, AppError> {
    let doc = doc_id.to_bytes();
    if tx.query_row(
        "SELECT EXISTS (SELECT 1 FROM doc_heads WHERE doc_id = ?1 AND context_id <> ?2)",
        params![doc, from.to_bytes()],
        |row| row.get::<_, bool>(0),
    )? {
        return Err(AppError::new("conflict.state").with_detail("Document has another head"));
    }
    // Đầu Doc trỏ tip cùng ngữ cảnh, nên dựng tip đích trước và bỏ tip cũ sau cùng.
    let target = [from.to_bytes(), to.to_bytes(), doc];
    tx.execute(
        "INSERT INTO doc_version_tips (context_id, doc_id, version_id, revision_id)
         SELECT ?2, doc_id, version_id, revision_id FROM doc_version_tips
         WHERE context_id = ?1 AND doc_id = ?3",
        target,
    )?;
    if tx.execute(
        "UPDATE doc_heads SET context_id = ?2 WHERE context_id = ?1 AND doc_id = ?3",
        target,
    )? != 1
    {
        return Err(AppError::new("notfound.object"));
    }
    tx.execute(
        "DELETE FROM doc_version_tips WHERE context_id = ?1 AND doc_id = ?2",
        params![from.to_bytes(), doc],
    )?;
    Ok(tx
        .prepare("SELECT version_id FROM doc_versions WHERE doc_id = ?1")?
        .query_map([doc], |row| uuid_at(row, 0))?
        .collect::<Result<_, _>>()?)
}
