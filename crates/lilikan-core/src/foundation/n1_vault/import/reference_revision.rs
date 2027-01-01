//! Nạp riêng một mốc của gói vào lịch sử của Doc đã có trong kho, để bản ghi khác trỏ tới (P-G90).
//!
//! Dùng khi Doc đó giữ bản máy hoặc chỉ nhận chữ: lịch sử của gói không vào kho, mà bản dịch vẫn cần đúng mốc
//! nó dịch từ đó. Đầu Doc, bản chính và bản đang viết không đổi.

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{
    super::{package::RestorePackage, rebuild::rows::RestoreRows},
    reconcile::Reconciliation,
    records::{self, CompareRows, Match, require_uuid, text, unreadable},
};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ContextId, DocId},
    },
    foundation::n4_versions::{history_contexts, next_write_seq, rebuild_rows::restore_blob},
};

/// Dấu «chỉ để tham chiếu» ở `doc_pins`: mốc không phải do tác giả viết ở máy này, nên phép so bên nào mới hơn
/// bỏ qua nó. `reason_ref` là ID của mốc trong gói, giữ mốc khỏi lượt dọn lịch sử.
pub(in crate::foundation) const REFERENCE_ONLY: (&str, &str) = ("review", "n1_reference");

/// Mốc ở kho thay cho mốc `row` của gói: chính nó, mốc đã nạp cho nó ở lượt trước, hoặc mốc cùng chữ của đúng
/// Doc, ưu tiên cùng phiên bản. `row` theo ID đích.
pub(super) fn find(db: &Connection, row: &Value) -> Result<Option<Uuid>, AppError> {
    let id = require_uuid(row, "id")?;
    if revision_exists(db, id)? {
        return Ok(Some(id));
    }
    let doc = DocId(require_uuid(row, "doc_id")?);
    let Some(context) = head_context(db, doc, row)? else {
        return Ok(None);
    };
    let [main, library] = history_contexts(db, context, doc)?;
    let (code, part) = REFERENCE_ONLY;
    Ok(db
        .prepare_cached(
            "SELECT r.revision_id,
                    EXISTS (SELECT 1 FROM doc_pins p WHERE p.revision_id = r.revision_id
                            AND p.reason_code = ?6 AND p.reason_part = ?7 AND p.reason_ref = ?8) AS loaded
             FROM doc_revisions r
             WHERE r.doc_id = ?1 AND r.content_key = ?2 AND r.context_id IN (?3, ?4)
             ORDER BY loaded DESC, r.version_id = ?5 DESC, r.write_seq DESC LIMIT 1",
        )?
        .query_row(
            params![
                doc.to_bytes(),
                text(row, "content_key")?,
                main.to_bytes(),
                library.to_bytes(),
                require_uuid(row, "version_id")?.as_bytes(),
                code,
                part,
                id.as_bytes()
            ],
            |found| found.get(0).map(Uuid::from_bytes),
        )
        .optional()?)
}

/// Mốc ở kho thay cho mốc `revision` của gói, nạp thêm khi kho chưa có. Trống khi Doc không còn đầu nào trong
/// kho, hoặc mốc không có trong gói. Phiên bản của mốc chưa có ở kho thì mốc nằm ở phiên bản đang viết và mang
/// ID mới. Gọi trong giao dịch của lô đang ghi bản ghi trỏ tới mốc.
pub(super) fn ensure(
    tx: &Transaction<'_>,
    plan: &Reconciliation<'_>,
    source: &RestorePackage,
    revision: Uuid,
    now: UtcMs,
) -> Result<Option<Uuid>, AppError> {
    let Some(mut row) = plan.revision_row(revision) else {
        return Ok(None);
    };
    if let Some(found) = find(tx, &row)? {
        return Ok(Some(found));
    }
    let origin = require_uuid(&row, "id")?;
    let doc = DocId(require_uuid(&row, "doc_id")?);
    let Some(context) = head_context(tx, doc, &row)? else {
        return Ok(None);
    };
    let has_version = tx
        .prepare_cached(
            "SELECT 1 FROM doc_version_tips WHERE context_id = ?1 AND doc_id = ?2 AND version_id = ?3",
        )?
        .exists(params![
            context.to_bytes(),
            doc.to_bytes(),
            require_uuid(&row, "version_id")?.as_bytes()
        ])?;
    let readable = history_contexts(tx, context, doc)?
        .iter()
        .any(|found| found.0.to_string() == row["context_id"]);
    if !has_version || !readable {
        let version: [u8; 16] = tx.query_row(
            "SELECT r.version_id FROM doc_heads h
             JOIN doc_revisions r ON r.revision_id = h.working_revision_id
             WHERE h.context_id = ?1 AND h.doc_id = ?2",
            params![context.to_bytes(), doc.to_bytes()],
            |found| found.get(0),
        )?;
        row["id"] = json!(Uuid::new_v4());
        row["version_id"] = json!(Uuid::from_bytes(version));
        row["context_id"] = json!(context);
        row["parent_revision_id"] = Value::Null;
        row["save_kind"] = json!("import");
    }
    let key = text(&row, "content_key")?.to_owned();
    let content = source
        .package
        .content
        .get(&key)
        .ok_or_else(|| unreadable(format!("Missing content {key}")))?;
    restore_blob(tx, &key, content)?;
    row["write_seq"] = json!(next_write_seq(tx)?);
    let mut rows = RestoreRows::loading(tx);
    records::load(tx, &mut rows, &row, now)?;
    let new = require_uuid(&row, "id")?;
    let (code, part) = REFERENCE_ONLY;
    tx.execute(
        "INSERT INTO doc_pins (revision_id, reason_code, reason_part, reason_ref, pinned_utc_ms)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![new.as_bytes(), code, part, origin.as_bytes(), now],
    )?;
    link_assets(tx, plan, source, &key, now)?;
    Ok(Some(new))
}

/// Ảnh nằm trong chữ của mốc. Ảnh không vào kho thì bỏ qua, như lượt nhập vẫn làm với nội dung không nhận.
fn link_assets(
    tx: &Transaction<'_>,
    plan: &Reconciliation<'_>,
    source: &RestorePackage,
    key: &str,
    now: UtcMs,
) -> Result<(), AppError> {
    let mut rows = RestoreRows::loading(tx);
    let mut probe = CompareRows::default();
    let records = source.package.records.iter();
    for record in records.filter(|row| row["kind"] == "content_asset" && row["content_key"] == key)
    {
        let mapped = plan.remap(record);
        let has_asset = tx
            .prepare_cached("SELECT 1 FROM asset_items WHERE asset_id = ?1")?
            .exists([require_uuid(&mapped, "asset_id")?.as_bytes()])?;
        if has_asset && probe.compare(tx, &mapped)?.state == Match::New {
            records::load(tx, &mut rows, &mapped, now)?;
        }
    }
    Ok(())
}

fn revision_exists(db: &Connection, id: Uuid) -> Result<bool, AppError> {
    Ok(db
        .prepare_cached("SELECT 1 FROM doc_revisions WHERE revision_id = ?1")?
        .exists([id.as_bytes()])?)
}

/// Nơi Doc đang đứng, ưu tiên nơi ghi trong mốc.
fn head_context(db: &Connection, doc: DocId, row: &Value) -> Result<Option<ContextId>, AppError> {
    Ok(db
        .prepare_cached(
            "SELECT context_id FROM doc_heads WHERE doc_id = ?1
             ORDER BY context_id = ?2 DESC, context_id LIMIT 1",
        )?
        .query_row(
            params![doc.to_bytes(), require_uuid(row, "context_id")?.as_bytes()],
            |found| found.get(0).map(ContextId::from_bytes),
        )
        .optional()?)
}
