//! Ảnh chụp lịch sử từ các bảng SQLite trước khi chọn mốc giữ.

use std::collections::{HashMap, HashSet};

use rusqlite::Transaction;
use uuid::Uuid;

use super::{
    super::storage::{optional_uuid_at, uuid_at},
    RevisionEntry, Session, SessionPoint,
};
use crate::common::error::AppError;

/// Đọc mốc, số byte và căn cứ bảo vệ từ một ảnh chụp.
pub(super) fn read_revisions(tx: &Transaction<'_>) -> Result<Vec<RevisionEntry>, AppError> {
    let mut protected = referenced_revisions(tx)?;
    protect_latest_content_writes(tx, &mut protected)?;
    let mut stmt = tx.prepare(&format!(
        "SELECT r.context_id, r.doc_id, r.version_id, r.revision_id, r.saved_utc_ms,
                r.content_key, b.stored_bytes, r.save_kind = 'auto',
                r.save_kind NOT IN ('auto', 'session_end'), r.{write_order}
         FROM doc_revisions r JOIN content_blobs b USING (content_key)",
        write_order = super::super::revision_write_order(tx)?
    ))?;
    Ok(stmt
        .query_map([], |row| {
            let id = uuid_at(row, 3)?;
            Ok(RevisionEntry {
                key: (row.get(0)?, row.get(1)?, row.get(2)?),
                id,
                saved: row.get(4)?,
                write_order: row.get(9)?,
                content_key: row.get(5)?,
                stored_bytes: row.get::<_, i64>(6)? as u64,
                technical: row.get(7)?,
                protected: protected.contains(&id) || row.get::<_, bool>(8)?,
            })
        })?
        .collect::<Result<_, _>>()?)
}

fn referenced_revisions(tx: &Transaction<'_>) -> Result<HashSet<Uuid>, AppError> {
    // Khóa ngoại của DDL là nguồn tham chiếu bắt buộc. Mốc phiên do N4 xét riêng.
    // Dùng chính DDL hiện hành để phần nền không cần biết tên bảng của mô-đun.
    let mut stmt = tx.prepare(
        "SELECT DISTINCT printf('SELECT \"%w\" FROM \"%w\" WHERE \"%w\" IS NOT NULL',
                                f.\"from\", s.name, f.\"from\")
         FROM sqlite_schema s JOIN pragma_foreign_key_list(s.name) f
         WHERE s.type = 'table' AND s.name <> 'doc_checkpoints'
           AND f.\"table\" = 'doc_revisions' AND f.\"to\" = 'revision_id'",
    )?;
    let mut protected = HashSet::new();
    for query in stmt.query_map([], |row| row.get::<_, String>(0))? {
        let mut references = tx.prepare(&query?)?;
        for id in references.query_map([], |row| uuid_at(row, 0))? {
            protected.insert(id?);
        }
    }
    Ok(protected)
}

/// Bỏ ghim nguồn khôi phục khi đầu làm việc đã chuyển sang revision khác (MHT-06).
pub(super) fn release_restore_source_pins(tx: &Transaction<'_>) -> Result<(), AppError> {
    tx.execute(
        "DELETE FROM doc_pins AS p
         WHERE p.reason_code = 'version_source' AND p.reason_part = 'n4'
           AND EXISTS (
               SELECT 1 FROM doc_revisions r
               WHERE r.revision_id = p.reason_ref AND r.save_kind = 'restore'
                 AND NOT EXISTS (
                     SELECT 1 FROM doc_heads h
                     WHERE h.context_id = r.context_id AND h.doc_id = r.doc_id
                       AND h.working_revision_id = r.revision_id
                 )
           )",
        [],
    )?;
    Ok(())
}

fn protect_latest_content_writes(
    tx: &Transaction<'_>,
    protected: &mut HashSet<Uuid>,
) -> Result<(), AppError> {
    // Dùng thứ tự ghi để bảo vệ lần cuối kể cả khi đồng hồ lùi. Giữ cả ứng viên
    // bản chính tự động nếu bản có lần ghi cuối đã vào Lưu trữ.
    let mut stmt = tx.prepare(&format!(
        "WITH writes AS (
             SELECT r.revision_id, r.context_id, r.doc_id, r.{write_order} AS written_order,
                    r.saved_utc_ms, h.last_content_write_utc_ms,
                    o.lifecycle = 'active' AND o.presence = 'present'
                      AND t.revision_id IS NOT NULL AS eligible
             FROM doc_revisions r JOIN objects o ON o.object_id = r.version_id
             LEFT JOIN doc_heads h USING (context_id, doc_id)
             LEFT JOIN doc_version_tips t USING (context_id, doc_id, version_id)
             WHERE r.is_content_write = 1
         ), ranked AS (
             SELECT revision_id, eligible,
                    row_number() OVER (
                        PARTITION BY context_id, doc_id ORDER BY written_order DESC
                    ) AS last_write,
                    row_number() OVER (
                        PARTITION BY context_id, doc_id, eligible
                        ORDER BY (saved_utc_ms IS last_content_write_utc_ms) DESC,
                                 saved_utc_ms DESC, written_order DESC
                    ) AS auto_main_write
             FROM writes
         )
         SELECT revision_id FROM ranked WHERE last_write = 1 OR (eligible AND auto_main_write = 1)",
        write_order = super::super::revision_write_order(tx)?
    ))?;
    for id in stmt.query_map([], |row| uuid_at(row, 0))? {
        protected.insert(id?);
    }
    Ok(())
}

/// Đọc các điểm đầu và cuối phiên theo phạm vi của phiên bản.
pub(super) fn read_sessions(tx: &Transaction<'_>) -> Result<Vec<Session>, AppError> {
    // Bản cũ có thể chỉ ghi revision cuối phiên. Thứ tự revision ghép được cả
    // hai nguồn; các checkpoint dùng chung revision lấy thứ tự ghi của chính chúng.
    let mut stmt = tx.prepare(&format!(
        "WITH points AS (
             SELECT r.context_id, r.doc_id, r.version_id, p.checkpoint_id, p.revision_id,
                    p.created_utc_ms, p.checkpoint_kind, r.{write_order} AS revision_order,
                    p.rowid AS checkpoint_order
             FROM doc_checkpoints p JOIN doc_revisions r USING (doc_id, revision_id)
             UNION ALL
             SELECT r.context_id, r.doc_id, r.version_id, NULL, r.revision_id,
                    r.saved_utc_ms, 'session_end', r.{write_order}, 0
             FROM doc_revisions r WHERE r.save_kind = 'session_end'
               AND NOT EXISTS (SELECT 1 FROM doc_checkpoints p
                               WHERE p.doc_id = r.doc_id AND p.revision_id = r.revision_id)
         )
         SELECT context_id, doc_id, version_id, checkpoint_id, revision_id, created_utc_ms,
                checkpoint_kind, revision_order, checkpoint_order
         FROM points ORDER BY revision_order, checkpoint_order",
        write_order = super::super::revision_write_order(tx)?
    ))?;
    let rows = stmt.query_map([], |row| {
        Ok((
            (row.get(0)?, row.get(1)?, row.get(2)?),
            SessionPoint {
                checkpoint_id: optional_uuid_at(row, 3)?,
                revision: uuid_at(row, 4)?,
                created: row.get(5)?,
                kind: row.get(6)?,
                write_order: (row.get(7)?, row.get(8)?),
            },
        ))
    })?;
    let mut sessions: Vec<Session> = Vec::new();
    let mut open_sessions = HashMap::new();
    for row in rows {
        let (key, point) = row?;
        // DDL chưa có ID phiên. Ghép hai đầu liên tiếp trong cùng ngữ cảnh, Doc và phiên bản.
        match point.kind.as_str() {
            "session_start" => {
                open_sessions.insert(key, sessions.len());
            }
            "session_end" => {
                if let Some(index) = open_sessions.remove(&key) {
                    sessions[index].points.push(point);
                    continue;
                }
            }
            _ => {}
        }
        sessions.push(Session {
            key,
            points: vec![point],
        });
    }
    Ok(sessions)
}
