//! Hoàn tác việc tạo một phiên bản chưa được dùng tới.

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use super::{
    VersionHook, read_expected_tip, read_version_tip, read_working_revision,
    storage::{Head, optional_uuid_at, read_head, uuid_at},
};
use crate::{
    common::{
        UtcMs,
        error::{AppError, FieldError},
        id::{ContextId, DocId, OpId},
    },
    foundation::{
        n1_vault::{
            core_events::{NewCoreEvent, append_core_event},
            object_registry::{purge_unused_object, read_object},
        },
        n3_editor::{DocTarget, Editor, RestoreWrite, retarget_resume_points},
    },
};

/// Bỏ phiên bản vừa tạo. `return_revision_id` là mốc đang viết mà bên gọi giữ từ trước lúc tạo.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VerCreateUndoReq {
    pub op_id: OpId,
    pub context_id: ContextId,
    pub doc_id: DocId,
    pub version_id: Uuid,
    pub return_revision_id: Uuid,
}

/// Mốc và phiên bản đang viết sau khi hoàn tác. Lượt gửi lại trả nơi đang viết hiện tại.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VerCreateUndoRes {
    pub working_revision_id: Uuid,
    pub working_version_id: Uuid,
}

/// Ẩn phiên bản chưa có chữ nào được ghi và chưa gì khác trỏ tới, giữ số của nó để không cấp lại.
/// Đang viết ở phiên bản đó thì về `return_revision_id` và thu quyền sửa, đã rời đi thì giữ nơi đang viết.
/// Phiên bản đã dùng trả `conflict.state` kèm lý do ở trường `version_id`.
/// Mốc trở về không còn là đầu của một phiên bản dùng được trả `conflict.stale`.
pub fn ver_create_undo(
    editor: &Editor,
    req: VerCreateUndoReq,
    now: UtcMs,
) -> Result<VerCreateUndoRes, AppError> {
    ver_create_undo_with_hooks(editor, req, now, &[])
}

/// [`ver_create_undo`] cho phiên bản tạo bằng `ver_create_with_hooks`, với cùng danh sách mô-đun.
pub fn ver_create_undo_with_hooks(
    editor: &Editor,
    req: VerCreateUndoReq,
    now: UtcMs,
    hooks: &[&dyn VersionHook],
) -> Result<VerCreateUndoRes, AppError> {
    let target = DocTarget {
        context_id: req.context_id,
        doc_id: req.doc_id,
    };
    editor.with_restore(target, now, |tx| {
        let head = read_head(tx, req.context_id, req.doc_id)?;
        let mut write = RestoreWrite::Replay;
        if let Some(created) = read_created(tx, &req)? {
            for hook in hooks {
                hook.undo_created(tx, req.context_id, req.doc_id, req.version_id)?;
            }
            check_unused(tx, &head, &created)?;
            if head.working_revision_id == created.revision_id {
                let destination =
                    read_expected_tip(tx, req.context_id, req.doc_id, req.return_revision_id)?;
                if destination.version_id == req.version_id {
                    return Err(AppError::new("conflict.stale"));
                }
                tx.execute(
                    "UPDATE doc_heads SET working_revision_id = ?3
                     WHERE context_id = ?1 AND doc_id = ?2",
                    params![
                        req.context_id.to_bytes(),
                        req.doc_id.to_bytes(),
                        destination.revision_id.as_bytes(),
                    ],
                )?;
                write = RestoreWrite::SameContent;
            }
            leave_version(tx, &req, now)?;
            remove_version(tx, &head, &req, now)?;
        }
        let working = read_working_revision(tx, req.context_id, req.doc_id)?;
        Ok((
            VerCreateUndoRes {
                working_revision_id: working.revision_id,
                working_version_id: working.version_id,
            },
            write,
        ))
    })
}

struct Created {
    version_id: Uuid,
    revision_id: Uuid,
}

// Trả `None` khi phiên bản đã được bỏ ở lượt trước.
fn read_created(tx: &Transaction<'_>, req: &VerCreateUndoReq) -> Result<Option<Created>, AppError> {
    let source: Option<Uuid> = tx
        .query_row(
            "SELECT source_revision_id FROM doc_versions WHERE doc_id = ?1 AND version_id = ?2",
            params![req.doc_id.to_bytes(), req.version_id.as_bytes()],
            |row| optional_uuid_at(row, 0),
        )
        .optional()?
        .ok_or_else(|| AppError::new("notfound.object"))?;
    if read_object(tx, req.version_id)?.is_some_and(|object| object.lifecycle == "purged_stub") {
        return Ok(None);
    }
    read_version_tip(tx, req.context_id, req.doc_id, req.version_id)?;
    let mut stmt = tx.prepare(
        "SELECT revision_id, NOT is_content_write AND parent_revision_id IS ?2 AND context_id = ?3
         FROM doc_revisions WHERE version_id = ?1",
    )?;
    let revisions = stmt
        .query_map(
            params![
                req.version_id.as_bytes(),
                source.as_ref().map(Uuid::as_bytes),
                req.context_id.to_bytes(),
            ],
            |row| Ok((uuid_at(row, 0)?, row.get::<_, bool>(1)?)),
        )?
        .collect::<Result<Vec<_>, _>>()?;
    match revisions[..] {
        // Phiên bản đầu của Doc không có nguồn nên không phải thứ `ver_create` tạo.
        [(revision_id, true)] if source.is_some() => Ok(Some(Created {
            version_id: req.version_id,
            revision_id,
        })),
        _ => Err(in_use("has_content", "Version has its own revisions")),
    }
}

fn check_unused(tx: &Transaction<'_>, head: &Head, created: &Created) -> Result<(), AppError> {
    if head.main_version_id == created.version_id {
        return Err(in_use("main_version", "Version is the main version"));
    }
    if let Some(table) = find_reference(tx, head, created)? {
        return Err(in_use("referenced", &format!("Referenced by {table}")));
    }
    Ok(())
}

fn in_use(reason_key: &str, detail: &str) -> AppError {
    let mut error = AppError::new("conflict.state").with_detail(detail);
    error.fields = Some(vec![FieldError {
        field: "version_id".into(),
        reason_key: reason_key.into(),
    }]);
    error
}

/// Tên bảng đầu tiên còn trỏ tới phiên bản hoặc revision của nó, trừ các dòng do chính `ver_create` ghi.
/// Đọc khai báo khóa ngoại hiện hành nên bảng thêm sau này, kể cả của mô-đun đang tắt, cũng được xét.
fn find_reference(
    conn: &Connection,
    head: &Head,
    created: &Created,
) -> Result<Option<String>, AppError> {
    let mut keys = conn.prepare(
        r#"SELECT DISTINCT s.name,
                 printf('SELECT count(*) FROM "%w" WHERE "%w" = ?1', s.name, f."from"),
                 f."to" = 'revision_id',
                 CASE
                   WHEN s.name = 'doc_versions' AND f."from" = 'version_id' THEN 1
                   WHEN s.name IN ('doc_revisions', 'doc_version_tips')
                        AND f."from" IN ('version_id', 'revision_id') THEN 1
                   WHEN s.name = 'doc_heads' AND f."from" = 'working_revision_id' THEN ?1
                   ELSE 0 END
          FROM sqlite_schema s JOIN pragma_foreign_key_list(s.name) f
          WHERE s.type = 'table'
            AND ((f."table" = 'objects' AND f."to" = 'object_id')
              OR f."to" = 'revision_id'
              OR (f."to" = 'version_id' AND f."table" IN ('doc_versions', 'doc_version_tips', 'doc_revisions')))"#,
    )?;
    let is_working = head.working_revision_id == created.revision_id;
    let rows = keys.query_map([is_working], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, bool>(2)?,
            row.get::<_, i64>(3)?,
        ))
    })?;
    for row in rows {
        let (table, sql, to_revision, own_rows) = row?;
        let id = if to_revision {
            created.revision_id
        } else {
            created.version_id
        };
        if conn.query_row(&sql, [id.as_bytes()], |row| row.get::<_, i64>(0))? > own_rows {
            return Ok(Some(table));
        }
    }
    // Các cột ID yếu mang dữ liệu của tác giả. Chữ chưa lưu dựa trên revision này là quan trọng nhất.
    Ok(conn
        .query_row(
            "SELECT 'local_rescue_buffers' FROM local_rescue_buffers WHERE base_revision_id = ?1
             UNION ALL
             SELECT 'provenance' FROM provenance
              WHERE source_revision_id = ?1 OR source_object_id = ?2
             UNION ALL
             SELECT 'doc_revisions' FROM doc_revisions WHERE parent_revision_id = ?1
             UNION ALL
             SELECT 'doc_pins' FROM doc_pins
              WHERE reason_ref = ?1
                 OR (reason_ref = ?2 AND (reason_code, reason_part) <> ('version_source', 'n4'))
             LIMIT 1",
            params![
                created.revision_id.as_bytes(),
                created.version_id.as_bytes(),
            ],
            |row| row.get(0),
        )
        .optional()?)
}

// Điểm Viết tiếp còn ghi phiên bản sắp bỏ thì theo về nơi đang viết.
fn leave_version(tx: &Transaction<'_>, req: &VerCreateUndoReq, now: UtcMs) -> Result<(), AppError> {
    let is_remembered: bool = tx.query_row(
        "SELECT EXISTS (SELECT 1 FROM local_resume_points
                        WHERE context_id = ?1 AND doc_id = ?2 AND version_id = ?3)",
        params![
            req.context_id.to_bytes(),
            req.doc_id.to_bytes(),
            req.version_id.as_bytes(),
        ],
        |row| row.get(0),
    )?;
    if is_remembered {
        let working = read_working_revision(tx, req.context_id, req.doc_id)?;
        retarget_resume_points(tx, &working, now)?;
    }
    Ok(())
}

fn remove_version(
    tx: &Transaction<'_>,
    head: &Head,
    req: &VerCreateUndoReq,
    now: UtcMs,
) -> Result<(), AppError> {
    tx.execute(
        "DELETE FROM doc_pins
         WHERE reason_code = 'version_source' AND reason_part = 'n4' AND reason_ref = ?1",
        [req.version_id.as_bytes()],
    )?;
    tx.execute(
        "DELETE FROM doc_version_tips WHERE context_id = ?1 AND doc_id = ?2 AND version_id = ?3",
        params![
            req.context_id.to_bytes(),
            req.doc_id.to_bytes(),
            req.version_id.as_bytes(),
        ],
    )?;
    purge_unused_object(tx, req.version_id, now)?;
    append_core_event(
        tx,
        &NewCoreEvent {
            event_kind: "version.removed",
            scope_id: head.scope_id,
            context_id: Some(req.context_id.0),
            object_id: Some(req.version_id),
            object_kind: Some("doc_version"),
            payload: Some(&serde_json::json!({ "op_id": req.op_id })),
        },
        now,
    )?;
    Ok(())
}
