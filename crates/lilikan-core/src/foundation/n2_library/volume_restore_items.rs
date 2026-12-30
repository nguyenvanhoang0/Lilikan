//! N2 · Ảnh các mục của một lượt khôi phục Quyển, để hoàn tác trả lại đúng tập đó (phiếu P-A81).
use rusqlite::{Transaction, params};
use serde_json::json;
use uuid::Uuid;

use super::{archive_commands::require_latest_restore, structure::Change};
use crate::common::{
    error::AppError,
    id::{ContextId, OpId},
};

/// Chương hoặc bản thảo đang dùng ở Quyển, kèm vị trí trong ngữ cảnh của nó.
pub(super) struct VolumeItem {
    kind: &'static str,
    object_id: Uuid,
    context_id: ContextId,
    sort_key: String,
}
impl VolumeItem {
    /// Dòng lịch sử của lượt khôi phục: mục vừa về cùng Quyển và khóa thứ tự của nó.
    pub(super) fn restored(self, volume: Uuid) -> Change {
        Change {
            object_id: self.object_id,
            kind: self.kind,
            before: Some(json!({"lifecycle":"archived"})),
            after: Some(json!({
                "lifecycle": "active",
                "context_id": self.context_id,
                "volume_id": volume,
                "sort_key": self.sort_key,
            })),
            neighbors: None,
        }
    }
}

/// Chương trước, bản thảo sau, mỗi loại theo thứ tự của danh sách. Mục ở Lưu trữ riêng không tính.
pub(super) fn volume_items(
    tx: &Transaction<'_>,
    volume: Uuid,
) -> Result<Vec<VolumeItem>, AppError> {
    let mut items = vec![];
    for (kind, sql) in [
        (
            "chapter",
            "SELECT p.chapter_id,p.context_id,p.sort_key FROM chapter_placements p
             JOIN objects o ON o.object_id=p.chapter_id
             WHERE p.volume_id=?1 AND o.lifecycle='active'
             ORDER BY p.context_id,p.sort_key,p.chapter_id",
        ),
        (
            "doc",
            "SELECT p.doc_id,p.context_id,p.sort_key FROM doc_placements p
             JOIN objects o ON o.object_id=p.doc_id
             WHERE p.volume_id=?1 AND o.lifecycle='active'
             ORDER BY p.context_id,p.sort_key,p.doc_id",
        ),
    ] {
        let mut stmt = tx.prepare(sql)?;
        let rows = stmt.query_map([volume.as_bytes()], |r| {
            Ok(VolumeItem {
                kind,
                object_id: Uuid::from_bytes(r.get(0)?),
                context_id: ContextId::from_bytes(r.get(1)?),
                sort_key: r.get(2)?,
            })
        })?;
        for row in rows {
            items.push(row?);
        }
    }
    Ok(items)
}

/// Lượt `target` phải là lượt khôi phục mới nhất của Quyển, và Quyển còn đúng các mục, đúng thứ tự
/// lượt đó để lại; không thì `conflict.state`. So thứ tự, không so khóa: dời đi rồi về đúng chỗ thì
/// khóa đổi mà dãy vẫn như lúc vừa khôi phục. Hồ sơ, ý, cảnh dự kiến về cùng lượt đó không tính:
/// chúng dời đi thì Quyển vẫn cất lại được.
pub(super) fn require_unchanged_volume(
    tx: &Transaction<'_>,
    ctx: ContextId,
    volume: Uuid,
    target: OpId,
) -> Result<(), AppError> {
    require_latest_restore(tx, volume, target)?;
    let recorded: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM structure_ops s JOIN structure_op_items i USING(op_id)
         WHERE s.op_id=?1 AND s.context_id=?2 AND s.op_kind='volume_restore'
           AND i.item_no=0 AND i.object_id=?3
           AND json_extract(i.after,'$.items_recorded') IS TRUE)",
        params![target.to_bytes(), ctx.to_bytes(), volume.as_bytes()],
        |r| r.get(0),
    )?;
    if !recorded {
        return Err(AppError::new("conflict.state"));
    }
    let mut stmt = tx.prepare(
        "SELECT object_kind,object_id,json_extract(after,'$.context_id')
         FROM structure_op_items WHERE op_id=?1 AND item_no>0
           AND object_kind IN ('chapter','doc') ORDER BY item_no",
    )?;
    let restored = stmt
        .query_map([target.to_bytes()], |r| {
            Ok((
                r.get::<_, String>(0)?,
                Uuid::from_bytes(r.get(1)?),
                r.get::<_, String>(2)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    let current = volume_items(tx, volume)?
        .into_iter()
        .map(|item| {
            (
                item.kind.to_owned(),
                item.object_id,
                item.context_id.0.to_string(),
            )
        })
        .collect::<Vec<_>>();
    if restored != current {
        return Err(AppError::new("conflict.state"));
    }
    Ok(())
}
