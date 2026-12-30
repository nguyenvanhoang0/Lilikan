//! Đặt, đổi hoặc bỏ tên của một phiên bản.

use rusqlite::{OptionalExtension, Transaction, params};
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
            object_registry::touch_object,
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
            append_core_event(
                tx,
                &NewCoreEvent {
                    event_kind: "version.renamed",
                    scope_id: head.scope_id,
                    context_id: Some(req.context_id.0),
                    object_id: Some(req.version_id),
                    object_kind: Some("doc_version"),
                    payload: Some(&serde_json::json!({ "op_id": req.op_id })),
                },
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
