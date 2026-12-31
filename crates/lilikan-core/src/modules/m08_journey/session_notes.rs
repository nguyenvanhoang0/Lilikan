//! Ghi chú của phiên viết, dữ liệu riêng của M8.

use rusqlite::{Connection, OptionalExtension, params};
use uuid::Uuid;

use crate::{
    common::{UtcMs, error::AppError},
    foundation::n1_vault::storage::DbFile,
};

use super::{Journey, require_changed, uuid_column};

/// Ghi chú của một phiên viết.
#[derive(Debug, PartialEq, Eq)]
pub struct SessionNote {
    /// Số thứ tự mang khóa trong phiên.
    pub note_no: i64,
    /// Nội dung tác giả nhập.
    pub body: String,
    /// Thời điểm tạo; sửa nội dung giữ mốc này.
    pub created_utc_ms: UtcMs,
}

impl Journey<'_> {
    /// Đọc ghi chú theo thứ tự số trong phiên. Phiên thiếu hoặc sai loại trả `notfound.object`.
    pub fn list_session_notes(&self, session_id: Uuid) -> Result<Vec<SessionNote>, AppError> {
        self.vault.read(DbFile::Journal, |conn| {
            require_writing_session(conn, session_id)?;
            let mut stmt = conn.prepare(
                "SELECT note_no, body, created_utc_ms FROM journey_session_notes
                 WHERE session_id = ?1 ORDER BY note_no",
            )?;
            let rows = stmt.query_map([session_id.as_bytes()], |row| {
                Ok(SessionNote {
                    note_no: row.get(0)?,
                    body: row.get(1)?,
                    created_utc_ms: row.get(2)?,
                })
            })?;
            Ok(rows.collect::<Result<_, _>>()?)
        })
    }

    /// Thêm ghi chú và cấp số trong cùng giao dịch. Số đã cấp vẫn giữ khi xóa ghi chú.
    /// Phiên thiếu hoặc sai loại trả `notfound.object`, tính năng tắt trả `module.off`,
    /// hết số để cấp trả `db.integrity`.
    pub fn add_session_note(
        &self,
        session_id: Uuid,
        body: &str,
        created_utc_ms: UtcMs,
    ) -> Result<i64, AppError> {
        self.add_note(None, session_id, body, created_utc_ms)
    }

    pub(super) fn add_note(
        &self,
        op: Option<Uuid>,
        session_id: Uuid,
        body: &str,
        created_utc_ms: UtcMs,
    ) -> Result<i64, AppError> {
        self.write(|tx| {
            require_writing_session(tx, session_id)?;
            // Tra trước khi tăng bộ đếm, ngay trong hàng ghi của Journal.
            if let Some(id) = op
                && let Some((session, number)) = tx
                    .query_row(
                        "SELECT session_id, note_no FROM journey_session_notes WHERE op_id=?1",
                        [id.as_bytes()],
                        |row| Ok((uuid_column(row, 0)?, row.get(1)?)),
                    )
                    .optional()?
            {
                if session != session_id {
                    return Err(AppError::new("conflict.state"));
                }
                super::check_number(number, "note_no")?;
                return Ok(number);
            }
            let next_note_no: i64 = tx
                .query_row(
                    "INSERT INTO journey_session_note_counters (session_id, last_note_no)
                     VALUES (?1, 1)
                     ON CONFLICT (session_id) DO UPDATE SET last_note_no = last_note_no + 1
                     WHERE last_note_no < ?2
                     RETURNING last_note_no",
                    params![session_id.as_bytes(), i64::MAX],
                    |row| row.get(0),
                )
                .optional()?
                .ok_or_else(|| {
                    AppError::new("db.integrity").with_detail("Session note number overflow")
                })?;
            if op.is_some() {
                super::check_number(next_note_no, "note_no")?;
            }
            tx.execute(
                "INSERT INTO journey_session_notes (session_id, note_no, body, created_utc_ms, op_id)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    session_id.as_bytes(), next_note_no, body, created_utc_ms,
                    op.map(Uuid::into_bytes)
                ],
            )?;
            Ok(next_note_no)
        })
    }

    /// Sửa nội dung ghi chú, giữ số và mốc tạo. Thiếu phiên/ghi chú trả `notfound.object`,
    /// tính năng tắt trả `module.off`.
    pub fn edit_session_note(
        &self,
        session_id: Uuid,
        note_no: i64,
        body: &str,
    ) -> Result<(), AppError> {
        self.write(|tx| {
            require_writing_session(tx, session_id)?;
            require_changed(tx.execute(
                "UPDATE journey_session_notes SET body = ?3 WHERE session_id = ?1 AND note_no = ?2",
                params![session_id.as_bytes(), note_no, body],
            )?, "Session note not found")
        })
    }

    /// Xóa một ghi chú. Thiếu phiên/ghi chú trả `notfound.object`,
    /// tính năng tắt trả `module.off`.
    pub fn delete_session_note(&self, session_id: Uuid, note_no: i64) -> Result<(), AppError> {
        self.write(|tx| {
            require_writing_session(tx, session_id)?;
            require_changed(
                tx.execute(
                    "DELETE FROM journey_session_notes WHERE session_id = ?1 AND note_no = ?2",
                    params![session_id.as_bytes(), note_no],
                )?,
                "Session note not found",
            )
        })
    }
}

fn require_writing_session(conn: &Connection, session_id: Uuid) -> Result<(), AppError> {
    let writing = conn
        .prepare("SELECT 1 FROM act_sessions WHERE session_id = ?1 AND session_kind = 'writing'")?
        .exists([session_id.as_bytes()])?;
    if !writing {
        return Err(AppError::new("notfound.object").with_detail("Writing session not found"));
    }
    Ok(())
}
