//! «Viết từ ý này»: bản thảo mới có sẵn chữ của ý, kèm nơi dùng «Dự định dùng» (phiếu P-F38).

use rusqlite::{OptionalExtension, Transaction, params};
use uuid::Uuid;

use super::{
    commands::used_in,
    idea_target, invalid, require_active_idea, require_quick, root_context,
    uses::{NewUse, insert_use},
};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ContextId, DocId, OpId},
    },
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n3_editor::{DocKind, DocTarget, EdDocCreateReq, body, create_filled_draft},
    },
};

/// Bản thảo vừa tạo từ một ý và lượt dùng của nó.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IdeaDraft {
    pub target: DocTarget,
    pub use_id: Uuid,
}

/// Tạo bản thảo, đổ chữ của ý và ghi «Dự định dùng» trong một giao dịch; ý gốc giữ nguyên nội dung.
/// `scope_id` là phạm vi của ý hoặc một Truyện đang dùng ý, nơi khác trả `input.invalid`.
/// Ý Lưu trữ hay ý cũ chưa có Doc trả `conflict.state`, Ý tưởng tắt ở nơi nhận hoặc nơi chứa ý trả
/// `module.off`. Gửi lại cùng thao tác trả kết quả cũ và không ghi gì, kể cả khi tác giả đã gõ tiếp;
/// cùng thao tác mà khác ý hay nơi nhận trả `conflict.state`.
pub fn draft_from_idea(
    vault: &Vault,
    op_id: OpId,
    idea_id: Uuid,
    scope_id: Uuid,
    now: UtcMs,
) -> Result<IdeaDraft, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let idea = idea_target(tx, idea_id)?;
        let context_id = root_context(tx, scope_id)?;
        if let Some(saved) = recorded(tx, op_id, idea_id, context_id)? {
            return Ok(saved);
        }
        let allowed = scope_id == idea.scope_id
            || used_in(tx, idea_id)?
                .iter()
                .any(|story| story.id == scope_id);
        let context_id = context_id
            .filter(|_| allowed)
            .ok_or_else(|| invalid("scope_id", "invalid"))?;
        require_active_idea(&idea)?;
        require_quick(tx, scope_id)?;
        // Nơi dùng thuộc về ý, nên vẫn theo công tắc ở nơi chứa ý như mọi lượt ghi nơi dùng.
        require_quick(tx, idea.scope_id)?;
        let doc_id = idea.doc_id.ok_or_else(|| {
            AppError::new("conflict.state").with_detail("Idea has no body document")
        })?;
        let source = DocTarget {
            context_id: root_context(tx, idea.scope_id)?.ok_or_else(|| {
                AppError::new("db.integrity").with_detail("Idea scope has no root context")
            })?,
            doc_id,
        };
        let title: String = tx.query_row(
            "SELECT title FROM ideas WHERE idea_id = ?1",
            [idea_id.as_bytes()],
            |row| row.get(0),
        )?;
        let target = create_filled_draft(
            tx,
            EdDocCreateReq {
                op_id,
                context_id,
                volume_id: None,
                // Tên bản thảo nằm trên một dòng; tiêu đề ý được phép có tab và xuống dòng.
                title: title.replace(char::is_control, " ").trim().to_owned(),
                doc_kind: DocKind::Prose,
                // Trống: lấy ngôn ngữ mặc định của nơi nhận.
                language_tag: String::new(),
            },
            body::read(tx, source)?.content,
        )?;
        let use_id = insert_use(
            tx,
            &NewUse {
                op_id,
                idea_id,
                idea_scope: idea.scope_id,
                context_id,
                target_id: target.doc_id.0,
                target_kind: "doc",
                use_code: "planned",
            },
            now,
        )?;
        Ok(IdeaDraft { target, use_id })
    })
}

// Lượt dùng là dấu nhận của thao tác: nó ghi sau cùng, và lệnh gắn nơi dùng cũng lấy `op_id` làm ID nên
// phải kiểm thêm đích là Doc do chính thao tác này tạo.
fn recorded(
    tx: &Transaction<'_>,
    op_id: OpId,
    idea_id: Uuid,
    context_id: Option<ContextId>,
) -> Result<Option<IdeaDraft>, AppError> {
    let same = tx
        .query_row(
            "SELECT idea_id = ?2 AND target_id = ?1 AND context_id IS ?3
             FROM idea_uses WHERE operation_id = ?1",
            params![
                op_id.to_bytes(),
                idea_id.as_bytes(),
                context_id.map(|id| id.to_bytes())
            ],
            |row| row.get::<_, bool>(0),
        )
        .optional()?;
    match (same, context_id) {
        (None, _) => Ok(None),
        (Some(true), Some(context_id)) => Ok(Some(IdeaDraft {
            target: DocTarget {
                context_id,
                doc_id: DocId(op_id.0),
            },
            use_id: op_id.0,
        })),
        _ => Err(AppError::new("conflict.state").with_detail("Idea draft op_id already used")),
    }
}
