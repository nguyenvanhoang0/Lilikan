//! Bản ghi `tr_review`: lượt rà, con của Doc dịch như liên kết nó thuộc về.

use std::collections::BTreeSet;

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use super::{ImportLoadContext, TR_CODEC_VERSION, unreadable};
use crate::{common::error::AppError, foundation::n1_vault::import::REFERENCE_ONLY};

pub(super) const KIND: &str = "tr_review";
pub(super) const REFERENCE_TARGETS: &[(&str, &str)] = &[
    ("source_binding_id", super::TR_SOURCE_KIND),
    ("source_doc_id", "doc"),
    ("source_revision_id", "doc_revision"),
    ("translated_doc_id", "doc"),
    ("translated_revision_id", "doc_revision"),
];

#[derive(Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct ReviewRecord {
    id: Uuid,
    kind: String,
    codec_version: u32,
    source_binding_id: Uuid,
    source_doc_id: Uuid,
    source_revision_id: Uuid,
    translated_doc_id: Uuid,
    translated_revision_id: Uuid,
    reviewed_utc_ms: i64,
    write_order: i64,
}

fn parse(value: &Value) -> Result<ReviewRecord, AppError> {
    let record: ReviewRecord = serde_json::from_value(value.clone())
        .map_err(|error| unreadable(format!("Invalid translation review: {error}")))?;
    if record.codec_version != TR_CODEC_VERSION || record.write_order < 0 {
        return Err(unreadable(format!(
            "Unsupported translation review: {}",
            record.id
        )));
    }
    Ok(record)
}

pub(super) fn validate(value: &Value) -> Result<(), AppError> {
    parse(value).map(drop)
}

pub(super) fn capture(
    db: &Connection,
    bindings: &BTreeSet<Uuid>,
    records: &mut Vec<Value>,
) -> Result<(), AppError> {
    let mut statement = db.prepare("SELECT review_id FROM tr_reviews ORDER BY review_id")?;
    let mut rows = statement.query([])?;
    while let Some(row) = rows.next()? {
        let id = Uuid::from_bytes(row.get(0)?);
        let Some((record, scoped)) = read(db, id)? else {
            continue;
        };
        if !bindings.contains(&record.source_binding_id) {
            continue;
        }
        // Bản này chưa đọc phạm vi rà. Bỏ phạm vi đi thì lượt rà một phần thành rà cả Doc.
        if scoped {
            return Err(unreadable(format!("Translation review has a scope: {id}")));
        }
        let value = serde_json::to_value(record)
            .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?;
        records.push(value);
    }
    Ok(())
}

/// Bản ghi và việc hàng đó có phạm vi rà hay không.
fn read(db: &Connection, id: Uuid) -> Result<Option<(ReviewRecord, bool)>, AppError> {
    Ok(db
        .prepare_cached(
            "SELECT source_binding_id, source_doc_id, source_revision_id, translated_doc_id,
                    translated_revision_id, reviewed_utc_ms, write_order, review_scope IS NOT NULL
             FROM tr_reviews WHERE review_id = ?1",
        )?
        .query_row([id.as_bytes()], |row| {
            let uuid = |index| row.get(index).map(Uuid::from_bytes);
            let record = ReviewRecord {
                id,
                kind: KIND.to_owned(),
                codec_version: TR_CODEC_VERSION,
                source_binding_id: uuid(0)?,
                source_doc_id: uuid(1)?,
                source_revision_id: uuid(2)?,
                translated_doc_id: uuid(3)?,
                translated_revision_id: uuid(4)?,
                reviewed_utc_ms: row.get(5)?,
                write_order: row.get(6)?,
            };
            Ok((record, row.get(7)?))
        })
        .optional()?)
}

/// Bỏ lượt rà của các liên kết sắp nhận từ gói khi Doc dịch lấy bản gói, để lượt chỉ có ở máy
/// không đứng trên lượt mới nhất của gói.
pub(super) fn clear_replaced(
    db: &Connection,
    bindings: impl Iterator<Item = Uuid>,
) -> Result<(), AppError> {
    let mut statement = db.prepare("DELETE FROM tr_reviews WHERE source_binding_id = ?1")?;
    for id in bindings {
        statement.execute([id.as_bytes()])?;
    }
    Ok(())
}

/// Nạp sau liên kết. Chạy cả khi gói xếp lượt rà trước. `unsourced` là các liên kết không nạp được vì thiếu
/// bản gốc, lượt rà của chúng cũng bỏ.
pub(super) fn load(
    db: &Connection,
    records: &[Value],
    context: Option<&ImportLoadContext>,
    unsourced: &BTreeSet<Uuid>,
) -> Result<(), AppError> {
    for value in records.iter().filter(|record| record["kind"] == KIND) {
        let record = parse(value)?;
        // Khi nhập, Doc đã đổi ở kho đích chỉ nhận nội dung thành mốc mới, không nhận mốc của gói.
        // Trình đọc đã kiểm mốc có trong gói, nên thiếu ở đây là do quyết định đó, không do gói hỏng.
        if let Some(import) = context
            && !has_revisions(db, &record)?
        {
            import.skip_record(KIND, record.id);
            continue;
        }
        // Một câu kiểm cả bốn: đúng liên kết, đúng hai Doc, mốc nguồn cùng phiên bản với mốc đã gắn.
        let fits = db
            .prepare_cached(
                "SELECT 1 FROM tr_sources s
                 JOIN doc_revisions bound ON bound.doc_id = s.source_doc_id
                      AND bound.revision_id = s.source_revision_id
                 JOIN doc_revisions seen ON seen.doc_id = bound.doc_id
                      AND seen.version_id = bound.version_id AND seen.revision_id = ?3
                 JOIN doc_revisions translated ON translated.doc_id = s.translated_doc_id
                      AND translated.revision_id = ?5
                 WHERE s.source_binding_id = ?1 AND s.source_doc_id = ?2 AND s.translated_doc_id = ?4",
            )?
            .exists(params![
                record.source_binding_id.as_bytes(),
                record.source_doc_id.as_bytes(),
                record.source_revision_id.as_bytes(),
                record.translated_doc_id.as_bytes(),
                record.translated_revision_id.as_bytes(),
            ])?;
        if !fits
            && let Some(import) = context
            && (unsourced.contains(&record.source_binding_id) || has_replaced_source(db, &record)?)
        {
            import.skip_record(KIND, record.id);
            continue;
        }
        if !fits {
            return Err(unreadable(format!(
                "Translation review does not match its binding: {}",
                record.id
            )));
        }
        db.execute(
            "INSERT INTO tr_reviews (review_id, source_binding_id, source_doc_id, source_revision_id,
                 translated_doc_id, translated_revision_id, reviewed_utc_ms, write_order)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                record.id.as_bytes(),
                record.source_binding_id.as_bytes(),
                record.source_doc_id.as_bytes(),
                record.source_revision_id.as_bytes(),
                record.translated_doc_id.as_bytes(),
                record.translated_revision_id.as_bytes(),
                record.reviewed_utc_ms,
                record.write_order,
            ],
        )
        .map_err(|error| unreadable(format!("Cannot insert translation review: {error}")))?;
    }
    Ok(())
}

pub(super) fn verify(db: &Connection, value: &Value) -> Result<(), AppError> {
    let expected = parse(value)?;
    match read(db, expected.id)? {
        Some((found, false)) if found == expected => Ok(()),
        // Cùng quy tắc với `load`: mốc không có trong kho thì lượt rà không có chỗ gắn.
        None if !has_revisions(db, &expected)? => Ok(()),
        _ => Err(unreadable(format!(
            "Restored translation review differs: {}",
            expected.id
        ))),
    }
}

/// Mốc nguồn của gói đã thay bằng mốc do lượt nhập ghi, có thể nằm ở phiên bản khác với mốc của liên kết.
fn has_replaced_source(db: &Connection, record: &ReviewRecord) -> Result<bool, AppError> {
    let (code, part) = REFERENCE_ONLY;
    Ok(db
        .prepare_cached(
            "SELECT 1 FROM tr_sources s JOIN doc_revisions r ON r.revision_id IN (s.source_revision_id, ?2)
             WHERE s.source_binding_id = ?1 AND s.source_doc_id = ?3 AND s.translated_doc_id = ?4
               AND (r.save_kind = 'import' OR EXISTS (
                    SELECT 1 FROM doc_pins p WHERE p.revision_id = r.revision_id
                      AND p.reason_code = ?5 AND p.reason_part = ?6))",
        )?
        .exists(params![
            record.source_binding_id.as_bytes(),
            record.source_revision_id.as_bytes(),
            record.source_doc_id.as_bytes(),
            record.translated_doc_id.as_bytes(),
            code,
            part,
        ])?)
}

fn has_revisions(db: &Connection, record: &ReviewRecord) -> Result<bool, AppError> {
    let mut statement = db.prepare_cached("SELECT 1 FROM doc_revisions WHERE revision_id = ?1")?;
    Ok(statement.exists([record.source_revision_id.as_bytes()])?
        && statement.exists([record.translated_revision_id.as_bytes()])?)
}
