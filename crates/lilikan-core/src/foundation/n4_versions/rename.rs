//! Đặt, đổi hoặc bỏ tên của một phiên bản.

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use super::storage::{read_head, read_tip};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ContextId, DocId, OpId},
    },
    foundation::{
        n1_vault::{
            core_events::{NewCoreEvent, append_core_event},
            object_registry::{read_object, touch_object},
            storage::{DbFile, Vault},
        },
        n2_library::update::{checked_title, invalid_field},
    },
};

/// Đổi tên một phiên bản. `expected_label` là tên bên gọi đang thấy, `label` trống là bỏ tên.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VerRenameReq {
    pub op_id: OpId,
    pub context_id: ContextId,
    pub doc_id: DocId,
    pub version_id: Uuid,
    pub expected_label: Option<String>,
    pub label: Option<String>,
}

/// Tên đã lưu sau khi bỏ khoảng trắng ở hai đầu. Rỗng nghĩa là phiên bản không có tên.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VerRenameRes {
    pub version_id: Uuid,
    pub label: Option<String>,
}

/// Đổi tên mà không đổi chữ, mốc, bản chính, thứ tự hay giờ tạo của phiên bản.
/// Tên sai trả `input.invalid` ở trường `label`, tên đã đổi ở nơi khác trả `conflict.stale`.
/// Phiên bản đang mang đúng tên mới thì thành công mà không ghi, kể cả khi `expected_label` đã cũ.
pub fn ver_rename(vault: &Vault, req: VerRenameReq, now: UtcMs) -> Result<VerRenameRes, AppError> {
    let label = checked_label(req.label.as_deref())?;
    vault.write(DbFile::Workspace, |tx| {
        let head = read_head(tx, req.context_id, req.doc_id)?;
        let saved = read_label(tx, req.doc_id, req.version_id)?;
        if saved != label {
            read_tip(tx, req.context_id, req.doc_id, req.version_id)?;
            if saved != req.expected_label {
                return Err(AppError::new("conflict.stale"));
            }
            write_label(tx, req.version_id, label.as_deref(), now)?;
            publish_renamed(
                tx,
                head.scope_id,
                Some(req.context_id.0),
                req.version_id,
                req.op_id.0,
                now,
            )?;
        }
        Ok(VerRenameRes {
            version_id: req.version_id,
            label,
        })
    })
}

/// Tên phiên bản theo luật tên của Thư viện. Trống hoặc toàn khoảng trắng là không có tên.
pub(super) fn checked_label(raw: Option<&str>) -> Result<Option<String>, AppError> {
    let label = checked_title(raw.unwrap_or_default()).map_err(|_| invalid_field("label"))?;
    Ok((!label.is_empty()).then_some(label))
}

/// Phiên bản đang dùng được trong kho có tên khác `label` hay không.
pub(in crate::foundation) fn has_other_label(
    conn: &Connection,
    version_id: Uuid,
    label: Option<&str>,
) -> Result<bool, AppError> {
    Ok(conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM doc_versions v JOIN objects o ON o.object_id = v.version_id
                        WHERE v.version_id = ?1 AND v.label IS NOT ?2
                          AND o.lifecycle = 'active' AND o.presence = 'present')",
        params![version_id.as_bytes(), label],
        |row| row.get(0),
    )?)
}

/// Nhận tên phiên bản từ gói khi tác giả chọn bản gói cho Doc. Tên giữ nguyên như gói ghi.
/// Phiên bản không còn dùng được trả `conflict.state`.
pub(in crate::foundation) fn take_label(
    tx: &Transaction<'_>,
    version_id: Uuid,
    label: Option<&str>,
    job_id: Uuid,
    now: UtcMs,
) -> Result<(), AppError> {
    write_label(tx, version_id, label, now)?;
    let scope_id = read_object(tx, version_id)?.and_then(|object| object.owner_scope_id);
    publish_renamed(tx, scope_id, None, version_id, job_id, now)
}

fn publish_renamed(
    tx: &Transaction<'_>,
    scope_id: Option<Uuid>,
    context_id: Option<Uuid>,
    version_id: Uuid,
    op_id: Uuid,
    now: UtcMs,
) -> Result<(), AppError> {
    append_core_event(
        tx,
        &NewCoreEvent {
            event_kind: "version.renamed",
            scope_id,
            context_id,
            object_id: Some(version_id),
            object_kind: Some("doc_version"),
            payload: Some(&serde_json::json!({ "op_id": op_id })),
        },
        now,
    )?;
    Ok(())
}

fn read_label(
    tx: &Transaction<'_>,
    doc_id: DocId,
    version_id: Uuid,
) -> Result<Option<String>, AppError> {
    tx.query_row(
        "SELECT label FROM doc_versions WHERE doc_id = ?1 AND version_id = ?2",
        params![doc_id.to_bytes(), version_id.as_bytes()],
        |row| row.get(0),
    )
    .optional()?
    .ok_or_else(|| AppError::new("notfound.object"))
}

fn write_label(
    tx: &Transaction<'_>,
    version_id: Uuid,
    label: Option<&str>,
    now: UtcMs,
) -> Result<(), AppError> {
    tx.execute(
        "UPDATE doc_versions SET label = ?2 WHERE version_id = ?1",
        params![version_id.as_bytes(), label],
    )?;
    touch_object(tx, version_id, now)
}
