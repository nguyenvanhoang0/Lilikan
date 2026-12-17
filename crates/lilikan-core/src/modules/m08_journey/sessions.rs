//! Đọc phiên N6 và quản lý ghi chú riêng của M8.

use rusqlite::{Connection, Row, params};
use uuid::Uuid;

use crate::{
    common::{UtcMs, error::AppError, id::DocId},
    foundation::n1_vault::storage::DbFile,
};

use super::{Journey, optional_uuid_column, require_changed, uuid_column};

/// Phiên viết đã kết thúc, giữ nguyên ngày, phạm vi và Doc lúc bắt đầu.
#[derive(Debug, PartialEq, Eq)]
pub struct WritingSession {
    /// ID phiên trong bộ ghi N6.
    pub session_id: Uuid,
    /// Ngày địa phương lúc bắt đầu, dạng YYYY-MM-DD.
    pub local_day: String,
    /// Mốc UTC lúc bắt đầu.
    pub started_utc_ms: UtcMs,
    /// Mốc UTC mà bộ ghi dùng khi khép phiên.
    pub ended_utc_ms: UtcMs,
    /// Tổng mili giây đã đo. Thiếu khi không còn quãng chi tiết của phiên.
    pub active_ms: Option<i64>,
    /// Phạm vi N6 lưu lúc bắt đầu, nếu có.
    pub scope_id: Option<Uuid>,
    /// Doc N6 lưu lúc bắt đầu, nếu có.
    pub doc_id: Option<DocId>,
    /// Số ghi chú còn lưu trong M8.
    pub note_count: i64,
}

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
    /// Đọc phiên đã khép trong khoảng ngày YYYY-MM-DD gồm cả hai đầu.
    /// Bỏ lọc phạm vi khi không có ID. Mới nhất trước, lỗi đọc dùng mã của Vault.
    pub fn list_sessions(
        &self,
        from_day: &str,
        through_day: &str,
        scope_id: Option<Uuid>,
    ) -> Result<Vec<WritingSession>, AppError> {
        self.vault.read(DbFile::Journal, |conn| {
            // Cộng quãng và đếm ghi chú riêng để số ghi chú không nhân thời lượng.
            let mut stmt = conn.prepare(
                "SELECT s.session_id, s.local_day, s.started_utc_ms, s.ended_utc_ms,
                        s.scope_id, s.doc_id,
                        (SELECT SUM(measured_ms) FROM act_spans WHERE session_id = s.session_id),
                        (SELECT COUNT(*) FROM journey_session_notes WHERE session_id = s.session_id)
                 FROM act_sessions AS s
                 WHERE s.session_kind = 'writing' AND s.ended_utc_ms IS NOT NULL
                   AND s.local_day BETWEEN ?1 AND ?2
                   AND (?3 IS NULL OR s.scope_id = ?3)
                 ORDER BY s.started_utc_ms DESC, s.session_id",
            )?;
            let rows = stmt.query_map(
                params![from_day, through_day, scope_id.as_ref().map(Uuid::as_bytes)],
                decode_session,
            )?;
            Ok(rows.collect::<Result<_, _>>()?)
        })
    }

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

    /// Thêm ghi chú và trả số kế tiếp trong phiên. Phiên thiếu hoặc sai loại trả
    /// `notfound.object`, tính năng tắt trả `conflict.state`.
    pub fn add_session_note(
        &self,
        session_id: Uuid,
        body: &str,
        created_utc_ms: UtcMs,
    ) -> Result<i64, AppError> {
        self.write(|tx| {
            require_writing_session(tx, session_id)?;
            let next_note_no = tx.query_row(
                "SELECT COALESCE(MAX(note_no), 0) FROM journey_session_notes WHERE session_id = ?1",
                [session_id.as_bytes()],
                |row| row.get::<_, i64>(0),
            )?.checked_add(1).ok_or_else(|| {
                AppError::new("db.integrity").with_detail("Session note number overflow")
            })?;
            tx.execute(
                "INSERT INTO journey_session_notes (session_id, note_no, body, created_utc_ms)
                 VALUES (?1, ?2, ?3, ?4)",
                params![session_id.as_bytes(), next_note_no, body, created_utc_ms],
            )?;
            Ok(next_note_no)
        })
    }

    /// Sửa nội dung ghi chú, giữ số và mốc tạo. Thiếu phiên/ghi chú trả `notfound.object`,
    /// tính năng tắt trả `conflict.state`.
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
    /// tính năng tắt trả `conflict.state`.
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

fn decode_session(row: &Row<'_>) -> rusqlite::Result<WritingSession> {
    Ok(WritingSession {
        session_id: uuid_column(row, 0)?,
        local_day: row.get(1)?,
        started_utc_ms: row.get(2)?,
        ended_utc_ms: row.get(3)?,
        scope_id: optional_uuid_column(row, 4)?,
        doc_id: optional_uuid_column(row, 5)?.map(DocId),
        active_ms: row.get(6)?,
        note_count: row.get(7)?,
    })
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
