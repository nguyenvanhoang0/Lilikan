//! Tạo phiên bản từ revision nguồn và chuyển đầu làm việc sang phiên bản mới.

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use super::{
    Revision, find_revision, insert_revision, insert_tip, read_content,
    rename::checked_label,
    storage::{optional_uuid_at, read_head, read_source, read_tip, uuid_at},
};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ContextId, DocId, OpId},
    },
    foundation::n1_vault::{
        core_events::{NewCoreEvent, append_core_event},
        object_registry::{Object, create_object, read_object},
        storage::{DbFile, Vault},
    },
};

/// Tạo phiên bản mới trong Doc. Nguồn rỗng chọn mốc đang viết đã gửi ở `expected_rev`.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VerCreateReq {
    pub op_id: OpId,
    pub context_id: ContextId,
    pub doc_id: DocId,
    pub expected_rev: Uuid,
    pub source_revision_id: Option<Uuid>,
    pub label: Option<String>,
}

/// Phiên bản và revision đầu đã ghi bền, dùng ngay để mở bản làm việc.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VerCreateRes {
    pub version_id: Uuid,
    pub version_no: i64,
    pub revision_id: Uuid,
}

/// Phiên bản vừa tạo, báo trong cùng giao dịch.
pub struct VersionCreated {
    pub context_id: ContextId,
    pub doc_id: DocId,
    /// Phiên bản chứa mốc được sao.
    pub source_version_id: Uuid,
    pub version_id: Uuid,
    pub now: UtcMs,
}

/// Mô-đun giữ dữ liệu theo phiên bản. Lỗi làm quay lui cả lượt.
pub trait VersionHook {
    /// Chép phần của mô-đun sang phiên bản mới.
    fn created(&self, tx: &Transaction<'_>, version: &VersionCreated) -> Result<(), AppError>;

    /// Gỡ phần [`VersionHook::created`] đã chép, trước khi N4 xét phiên bản còn được dùng ở đâu. Phần tác giả
    /// đã sửa hay thêm thì để nguyên, để lượt hoàn tác bị từ chối.
    fn undo_created(
        &self,
        tx: &Transaction<'_>,
        context_id: ContextId,
        doc_id: DocId,
        version_id: Uuid,
    ) -> Result<(), AppError>;
}

/// Tạo phiên bản độc lập, dùng chung blob của nguồn và ghim revision nguồn.
/// Đầu làm việc chuyển sang bản mới, bản chính theo lần ghi nội dung.
/// Lỗi `notfound.*` báo nguồn hoặc đích không dùng được.
/// Lỗi `conflict.stale` báo đầu làm việc đã đổi, `conflict.state` báo mã lượt xung đột.
/// Tên theo cùng luật với `ver_rename`, sai thì `input.invalid`.
pub fn ver_create(vault: &Vault, req: VerCreateReq, now: UtcMs) -> Result<VerCreateRes, AppError> {
    ver_create_with_hooks(vault, req, now, &[])
}

/// [`ver_create`] kèm các mô-đun giữ dữ liệu theo phiên bản, ghi trong cùng giao dịch.
pub fn ver_create_with_hooks(
    vault: &Vault,
    mut req: VerCreateReq,
    now: UtcMs,
    hooks: &[&dyn VersionHook],
) -> Result<VerCreateRes, AppError> {
    req.label = checked_label(req.label.as_deref())?;
    vault.write(DbFile::Workspace, |tx| {
        let head = read_head(tx, req.context_id, req.doc_id)?;
        let version_id = req.op_id.0;
        let source_id = req.source_revision_id.unwrap_or(req.expected_rev);
        if let Some(res) = find_created_version(tx, &req, source_id)? {
            return Ok(res);
        }
        if head.working_revision_id != req.expected_rev {
            return Err(AppError::new("conflict.stale"));
        }
        let source = read_source(tx, req.context_id, req.doc_id, source_id)?;
        read_content(tx, &source.content_key)?;

        let version_no = next_version_no(tx, req.doc_id)?;
        let revision = Revision {
            context_id: req.context_id,
            doc_id: req.doc_id,
            version_id,
            revision_id: Uuid::new_v4(),
            parent_revision_id: Some(source_id),
            content_key: source.content_key,
            save_kind: "manual".to_owned(),
        };
        create_object(tx, version_id, "doc_version", head.scope_id, now)?;
        tx.execute(
            "INSERT INTO doc_versions
                (version_id, doc_id, version_no, label, source_revision_id, created_utc_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                version_id.as_bytes(),
                req.doc_id.to_bytes(),
                version_no,
                req.label,
                source_id.as_bytes(),
                now,
            ],
        )?;
        // Bản sao giữ nguyên byte nội dung, lần viết tiếp mới được tính là ghi nội dung.
        insert_revision(tx, &revision, false, now)?;
        insert_tip(tx, &revision)?;
        tx.execute(
            "INSERT INTO doc_pins (revision_id, reason_code, reason_part, reason_ref, pinned_utc_ms)
             VALUES (?1, 'version_source', 'n4', ?2, ?3)",
            params![source_id.as_bytes(), version_id.as_bytes(), now],
        )?;
        tx.execute(
            "UPDATE doc_heads SET working_revision_id = ?3 WHERE context_id = ?1 AND doc_id = ?2",
            params![
                req.context_id.to_bytes(),
                req.doc_id.to_bytes(),
                revision.revision_id.as_bytes()
            ],
        )?;
        append_core_event(
            tx,
            &NewCoreEvent {
                event_kind: "version.created",
                scope_id: head.scope_id,
                context_id: Some(req.context_id.0),
                object_id: Some(version_id),
                object_kind: Some("doc_version"),
                payload: Some(&serde_json::json!({
                    "revision_id": revision.revision_id,
                    "op_id": req.op_id,
                })),
            },
            now,
        )?;
        let created = VersionCreated {
            context_id: req.context_id,
            doc_id: req.doc_id,
            source_version_id: source.version_id,
            version_id,
            now,
        };
        for hook in hooks {
            hook.created(tx, &created)?;
        }
        Ok(VerCreateRes {
            version_id,
            version_no,
            revision_id: revision.revision_id,
        })
    })
}

fn find_created_version(
    tx: &Transaction<'_>,
    req: &VerCreateReq,
    source_id: Uuid,
) -> Result<Option<VerCreateRes>, AppError> {
    let version_id = req.op_id.0;
    let saved = tx
        .query_row(
            "SELECT doc_id, source_revision_id, label, version_no
         FROM doc_versions WHERE version_id = ?1",
            [version_id.as_bytes()],
            |row| {
                Ok((
                    uuid_at(row, 0)?,
                    optional_uuid_at(row, 1)?,
                    row.get::<_, Option<String>>(2)?,
                    row.get(3)?,
                ))
            },
        )
        .optional()?;
    let Some((doc_id, source, label, version_no)) = saved else {
        return Ok(None);
    };
    let object = read_object(tx, version_id)?
        .ok_or_else(|| AppError::new("db.integrity").with_detail("Missing version object"))?;
    // Phiên bản đã sửa sau lúc tạo thì tên hiện tại không còn là tên của lượt tạo (TL 30/12, P-G19).
    let is_untouched = object.updated_utc_ms == object.created_utc_ms;
    if doc_id != req.doc_id.0 || source != Some(source_id) || (is_untouched && label != req.label) {
        return Err(AppError::new("conflict.state")
            .with_detail("op_id already belongs to a different version request"));
    }
    let revision_id = read_initial_revision(tx, req, &object)?;
    // Trong MHT-06 chưa có lần ghi khác vào đích, tip vẫn là revision sao từ nguồn.
    let is_initial = find_revision(tx, revision_id)?
        .is_some_and(|revision| revision.parent_revision_id == Some(source_id));
    if !is_initial {
        return Err(
            AppError::new("conflict.state").with_detail("Version has changed since creation")
        );
    }
    Ok(Some(VerCreateRes {
        version_id,
        version_no,
        revision_id,
    }))
}

// Phiên bản đã hoàn tác không còn tip, nhưng vẫn giữ đúng một revision của lượt tạo.
fn read_initial_revision(
    tx: &Transaction<'_>,
    req: &VerCreateReq,
    object: &Object,
) -> Result<Uuid, AppError> {
    if object.lifecycle != "purged_stub" {
        return read_tip(tx, req.context_id, req.doc_id, object.object_id);
    }
    tx.query_row(
        "SELECT revision_id FROM doc_revisions
         WHERE context_id = ?1 AND doc_id = ?2 AND version_id = ?3",
        params![
            req.context_id.to_bytes(),
            req.doc_id.to_bytes(),
            object.object_id.as_bytes(),
        ],
        |row| uuid_at(row, 0),
    )
    .optional()?
    .ok_or_else(|| AppError::new("notfound.object"))
}

pub(super) fn next_version_no(conn: &Connection, doc_id: DocId) -> Result<i64, AppError> {
    let last: i64 = conn.query_row(
        "SELECT COALESCE(MAX(version_no), 0) FROM doc_versions WHERE doc_id = ?1",
        [doc_id.to_bytes()],
        |row| row.get(0),
    )?;
    // Số phiên bản được xuất qua IPC và phải nằm trong miền MHT-01.
    last.checked_add(1)
        .filter(|next| *next < (1_i64 << f64::MANTISSA_DIGITS))
        .ok_or_else(|| {
            AppError::new("conflict.state").with_detail("Version number exceeds the IPC range")
        })
}
