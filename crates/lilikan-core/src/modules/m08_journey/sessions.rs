//! Đọc phiên N6 và quản lý ghi chú riêng của M8.

use rusqlite::{Connection, OptionalExtension, Row, params};
use uuid::Uuid;

use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{DocId, StoryId},
    },
    foundation::n1_vault::storage::DbFile,
};

use super::{Journey, optional_uuid_column, require_changed, uuid_column};

/// Lọc theo phạm vi tại lúc bắt đầu phiên.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionFilter {
    /// Đọc mọi phiên thuộc khoảng ngày.
    All,
    /// Đọc phiên bắt đầu trong Truyện này.
    Story(StoryId),
    /// Đọc phiên bắt đầu trong bản thảo độc lập này.
    Standalone(DocId),
}

/// Đích tác giả đã làm trong phiên, đọc từ dấu N6 đã ghi.
#[derive(Debug, PartialEq, Eq)]
pub struct SessionTarget {
    /// ID Doc của đích.
    pub doc_id: DocId,
    /// ID phiên bản nếu có dấu phiên bản đã ghi.
    pub version_id: Option<Uuid>,
    /// Cả Doc và phiên bản đã ghi đều đang có mặt và hoạt động trong kho.
    pub available: bool,
}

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
    /// N6 ước lượng mốc cuối khi khép lại phiên bị ngắt.
    pub end_estimated: bool,
    /// Tổng mili giây khi đủ căn cứ cho toàn phiên, hoặc thiếu khi chưa xác định được.
    pub active_ms: Option<i64>,
    /// Phạm vi N6 lưu lúc bắt đầu, nếu có.
    pub scope_id: Option<Uuid>,
    /// Doc N6 lưu lúc bắt đầu, nếu có.
    pub doc_id: Option<DocId>,
    /// Các đích Doc/phiên bản đã ghi, gồm cả đích thiếu phiên bản hoặc đã vào Lưu trữ.
    pub targets: Vec<SessionTarget>,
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
    /// Lọc theo đích lúc bắt đầu. Mới nhất trước, lỗi đọc dùng mã của Vault.
    pub fn list_sessions(
        &self,
        from_day: &str,
        through_day: &str,
        filter: SessionFilter,
    ) -> Result<Vec<WritingSession>, AppError> {
        let (story_id, standalone_id) = match filter {
            SessionFilter::All => (None, None),
            SessionFilter::Story(story) => (Some(story.to_bytes()), None),
            SessionFilter::Standalone(doc) => (None, Some(doc.to_bytes())),
        };
        let mut sessions = self.vault.read(DbFile::Journal, |conn| {
            super::goals::validate_day(conn, from_day, "from_day")?;
            super::goals::validate_day(conn, through_day, "through_day")?;
            // Tổng của N6 giữ nguyên sau khi dọn quãng. Phiên cũ thiếu hàng và ngày thiếu độ phủ đều trả rỗng.
            let mut stmt = conn.prepare(
                "SELECT s.session_id, s.local_day, s.started_utc_ms, s.ended_utc_ms,
                        COALESCE(s.end_reason = ?5, 0),
                        s.scope_id, s.doc_id,
                        (SELECT CASE WHEN COUNT(*) = COUNT(active_ms) THEN SUM(active_ms) END
                           FROM act_session_day_totals
                          WHERE session_id = s.session_id),
                        (SELECT COUNT(*) FROM journey_session_notes WHERE session_id = s.session_id)
                 FROM act_sessions AS s
                 WHERE s.session_kind = 'writing' AND s.ended_utc_ms IS NOT NULL
                   AND s.local_day BETWEEN ?1 AND ?2
                   AND ((?3 IS NULL AND ?4 IS NULL) OR s.scope_id = ?3
                        OR (s.scope_id IS NULL AND s.doc_id = ?4))
                 ORDER BY s.started_utc_ms DESC, s.session_id",
            )?;
            let mut sessions = stmt
                .query_map(
                    params![
                        from_day,
                        through_day,
                        story_id,
                        standalone_id,
                        "interrupted_estimated"
                    ],
                    decode_session,
                )?
                .collect::<Result<Vec<_>, _>>()?;
            let mut targets = conn.prepare(
                "SELECT DISTINCT doc_id, version_id FROM act_counts
                 WHERE session_id = ?1 AND doc_id IS NOT NULL ORDER BY doc_id, version_id",
            )?;
            for session in &mut sessions {
                session.targets = targets
                    .query_map([session.session_id.as_bytes()], |row| {
                        Ok(SessionTarget {
                            doc_id: DocId(uuid_column(row, 0)?),
                            version_id: optional_uuid_column(row, 1)?,
                            available: false,
                        })
                    })?
                    .collect::<Result<Vec<_>, _>>()?;
                if session.targets.is_empty()
                    && let Some(doc_id) = session.doc_id
                {
                    session.targets.push(SessionTarget {
                        doc_id,
                        version_id: None,
                        available: false,
                    });
                }
            }
            Ok(sessions)
        })?;
        self.read_target_availability(&mut sessions)?;
        Ok(sessions)
    }

    fn read_target_availability(&self, sessions: &mut [WritingSession]) -> Result<(), AppError> {
        if !sessions
            .iter()
            .flat_map(|session| &session.targets)
            .any(|target| target.version_id.is_some())
        {
            return Ok(());
        }
        self.vault.read(DbFile::Workspace, |conn| {
            // Dấu N6 vẫn nhận diện được đích khi bản văn hoặc phiên bản không còn hiện.
            let mut available = conn.prepare(
                "SELECT 1 FROM doc_versions AS v
                 JOIN objects AS version ON version.object_id = v.version_id
                 JOIN objects AS doc ON doc.object_id = v.doc_id
                 WHERE v.version_id = ?1 AND v.doc_id = ?2
                   AND version.lifecycle = 'active' AND version.presence = 'present'
                   AND doc.lifecycle = 'active' AND doc.presence = 'present'",
            )?;
            for target in sessions.iter_mut().flat_map(|session| &mut session.targets) {
                if let Some(version_id) = target.version_id {
                    target.available = available
                        .exists(params![version_id.as_bytes(), target.doc_id.to_bytes()])?;
                }
            }
            Ok(())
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

    /// Thêm ghi chú và cấp số trong cùng giao dịch. Số đã cấp vẫn giữ khi xóa ghi chú.
    /// Phiên thiếu hoặc sai loại trả `notfound.object`, tính năng tắt trả `conflict.state`,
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
        end_estimated: row.get(4)?,
        scope_id: optional_uuid_column(row, 5)?,
        doc_id: optional_uuid_column(row, 6)?.map(DocId),
        active_ms: row.get(7)?,
        targets: Vec::new(),
        note_count: row.get(8)?,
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
