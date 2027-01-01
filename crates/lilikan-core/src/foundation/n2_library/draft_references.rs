//! Điểm nối hỏi từng mô-đun đang trỏ tới một tài liệu, một Chương bằng gì (P-G44). N2 không đọc bảng của
//! mô-đun. Mô-đun đang tắt vẫn phải trả lời, vì dữ liệu của nó còn nguyên.

use rusqlite::{Connection, Transaction, params};
use serde::{Deserialize, Serialize};
use serde_json::json;
use ts_rs::TS;
use uuid::Uuid;

use super::structure::{Change, record_changes};
use crate::{
    common::{
        UtcMs,
        error::{AppError, FieldError},
        id::{ChapterId, ContextId, OpId},
    },
    foundation::{
        n1_vault::{
            core_events::{NewCoreEvent, append_core_event},
            object_registry::purge_unused_object,
        },
        n3_editor::DocTarget,
    },
};

/// Số mục gắn với bài gốc mà bản sao không mang theo, để màn nói rõ.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LeftBehind {
    /// Chỗ có tên đã nối vào hồ sơ Wiki.
    pub wiki_links: i64,
    pub scenes: i64,
    pub ideas: i64,
    /// Ghi chú gắn vào tài liệu.
    pub notes: i64,
}

impl LeftBehind {
    pub(super) fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

/// Mô-đun có dữ liệu trỏ tới tài liệu hay Chương.
pub trait DraftReferenceHook {
    /// Cộng số mục của mô-đun đang gắn với tài liệu vào đúng ô của nó.
    fn count_links(
        &self,
        _conn: &Connection,
        _target: DocTarget,
        _left: &mut LeftBehind,
    ) -> Result<(), AppError> {
        Ok(())
    }

    /// Lý do Chương không bỏ được vì mô-đun còn gắn theo chính Chương, trống khi không vướng. Mục gắn theo
    /// tài liệu của Chương thì không tính: nó đi theo tài liệu.
    fn chapter_blocker(
        &self,
        conn: &Connection,
        chapter_id: ChapterId,
    ) -> Result<Option<&'static str>, AppError>;

    /// Dọn phần đã hết hiệu lực của mô-đun ở Chương sắp bỏ, sau khi mọi mô-đun đều không vướng.
    fn forget_chapter(&self, _tx: &Transaction<'_>, _chapter: ChapterId) -> Result<(), AppError> {
        Ok(())
    }
}

/// Lượt bị từ chối vì trạng thái của đích, mỗi lý do một dòng cùng `field`.
pub(super) fn refused(field: &str, reasons: &[&str]) -> AppError {
    let mut error = AppError::new("conflict.state").with_detail(reasons.join(", "));
    error.fields = Some(
        reasons
            .iter()
            .map(|reason| FieldError {
                field: field.into(),
                reason_key: (*reason).into(),
            })
            .collect(),
    );
    error
}

/// Còn việc Cần xử lý đang mở hay ảnh gắn vào đối tượng này.
pub(super) fn is_targeted(conn: &Connection, object: Uuid) -> Result<bool, AppError> {
    Ok(conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM review_queue WHERE target_id = ?1 AND state = 'open')
             OR EXISTS (SELECT 1 FROM asset_uses WHERE target_id = ?1)",
        [object.as_bytes()],
        |row| row.get(0),
    )?)
}

/// Bỏ các đối tượng không còn gì trỏ tới, giữ dòng sổ làm dấu. Mục đầu là gốc của lượt.
pub(super) fn purge_objects(
    tx: &Transaction<'_>,
    op_id: OpId,
    scope: Uuid,
    (root, kind): (Uuid, &str),
    attached: &[Uuid],
    now: UtcMs,
) -> Result<(), AppError> {
    let items: Vec<_> = [root].iter().chain(attached).copied().collect();
    for id in &items {
        purge_unused_object(tx, *id, now)?;
    }
    append_core_event(
        tx,
        &NewCoreEvent {
            event_kind: "object.purged",
            scope_id: Some(scope),
            context_id: None,
            object_id: Some(root),
            object_kind: Some(kind),
            payload: Some(&json!({ "op_id": op_id, "items": items })),
        },
        now,
    )?;
    Ok(())
}

/// Ghi lượt `op_id` là hoàn tác của `target`, cùng loại với lượt đó.
pub(super) fn record_undo(
    tx: &Transaction<'_>,
    (op_id, target): (OpId, OpId),
    context_id: ContextId,
    kind: &str,
    changes: &[Change],
    now: UtcMs,
) -> Result<(), AppError> {
    record_changes(tx, op_id, context_id, kind, changes, now)?;
    tx.execute(
        "UPDATE structure_ops SET undo_of_op_id = ?2 WHERE op_id = ?1",
        params![op_id.to_bytes(), target.to_bytes()],
    )?;
    Ok(())
}
