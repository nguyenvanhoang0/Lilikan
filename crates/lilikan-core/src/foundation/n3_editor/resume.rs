//! Điểm Viết tiếp và lịch sử mở cục bộ của N3.

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;
use uuid::Uuid;

use super::{DocTarget, Editor, read_context_scope, read_doc_scope, utc_now};
use crate::{
    common::{
        UtcMs,
        error::{AppError, FieldError},
        id::{ContextId, DocId, OpId},
    },
    foundation::n1_vault::storage::DbFile,
};

/// Một điểm theo Doc và nhánh, hoặc điểm chung của không gian.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", content = "target", rename_all = "snake_case")]
#[ts(export)]
pub enum ResumeScope {
    /// Điểm riêng của Doc trong nhánh này.
    Doc(DocTarget),
    /// Điểm chung của không gian sáng tác.
    Space,
}

impl ResumeScope {
    fn key(self, workspace_key: &str) -> (&'static str, String) {
        match self {
            Self::Doc(target) => (
                "doc",
                format!("{}:{}", target.context_id.0, target.doc_id.0),
            ),
            Self::Space => ("space", workspace_key.to_owned()),
        }
    }
}

/// Bản đã ghi bền và vị trí riêng của tác giả trong bản đó.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ResumePoint {
    /// Doc và nhánh phải còn dùng được.
    pub target: DocTarget,
    /// Phiên bản của revision đã chọn.
    pub version_id: Uuid,
    /// Đích nội dung được giữ cả khi đầu làm việc tiến lên.
    pub revision_id: Uuid,
    /// Neo hoặc vị trí do editor lưu cho revision này.
    pub caret: Option<Value>,
    /// Vị trí cuộn trong khoảng 0 đến 1, nếu quan sát được.
    pub scroll_ratio: Option<f64>,
}

/// Lưu đúng một điểm cục bộ tại phạm vi được chọn.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EdResumeSetReq {
    /// ID giữ nguyên khi gửi lại.
    pub op_id: OpId,
    /// Định danh không gian do adapter cấp.
    pub workspace_key: String,
    /// Dòng đích của lần lưu.
    pub scope: ResumeScope,
    /// Bản và vị trí đã quan sát.
    pub point: ResumePoint,
}

/// Điểm đã ghi theo yêu cầu.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EdResumeSetRes {
    /// Điểm vừa được lưu.
    pub point: ResumePoint,
}

/// Đọc điểm Viết tiếp và danh sách Mở gần nhất.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EdResumeGetReq {
    /// Định danh không gian do adapter cấp.
    pub workspace_key: String,
    /// Chọn điểm theo Doc hoặc theo không gian.
    pub scope: ResumeScope,
}

/// Một Doc đã mở thành công ở khung chính.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RecentDoc {
    /// Doc và nhánh từng được mở.
    pub target: DocTarget,
    /// Mốc mở thành công gần nhất trên máy.
    pub last_opened_utc_ms: UtcMs,
    /// Số lần đã mở thành công.
    pub open_count: i64,
}

/// Điểm Viết tiếp, lý do khi đích mất và các Doc còn mở được.
#[derive(Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EdResumeGetRes {
    /// Điểm còn hợp lệ hoặc đích mặc định khi chưa có điểm.
    pub point: Option<ResumePoint>,
    /// Lý do `notfound.*` nếu Doc hoặc nhánh đã lưu không còn dùng được.
    pub reason: Option<AppError>,
    /// Danh sách theo lần mở thành công ở khung chính, mới trước.
    pub recent: Vec<RecentDoc>,
}

impl Editor {
    /// Ghi điểm trên cùng revision đã kiểm. Trả `input.invalid` cho đích hoặc tọa độ sai,
    /// `notfound.*` nếu Doc hoặc nhánh mất, `vault.read_only` nếu kho chỉ đọc.
    pub fn ed_resume_set(&self, req: EdResumeSetReq) -> Result<EdResumeSetRes, AppError> {
        validate_workspace_key(&req.workspace_key)?;
        if matches!(req.scope, ResumeScope::Doc(target) if target != req.point.target) {
            return Err(invalid("scope"));
        }
        if req
            .point
            .scroll_ratio
            .is_some_and(|ratio| !(0.0..=1.0).contains(&ratio))
        {
            return Err(invalid("scroll_ratio"));
        }
        let point = req.point;
        self.vault.write(DbFile::Workspace, |tx| {
            require_target(tx, point.target)?;
            if !can_resume_at(tx, &point)? {
                return Err(invalid("revision_id"));
            }
            let (kind, key) = req.scope.key(&req.workspace_key);
            // Gửi lại trong miền MHT-06 giữ một dòng và không đổi mốc của cùng giá trị.
            tx.execute(
                "INSERT INTO local_resume_points
                    (workspace_key, resume_kind, resume_key, context_id, doc_id, version_id,
                     revision_id, caret, scroll_ratio, updated_utc_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
                 ON CONFLICT (workspace_key, resume_kind, resume_key) DO UPDATE SET
                    context_id = excluded.context_id, doc_id = excluded.doc_id, version_id = excluded.version_id,
                    revision_id = excluded.revision_id, caret = excluded.caret,
                    scroll_ratio = excluded.scroll_ratio, updated_utc_ms = excluded.updated_utc_ms
                 WHERE local_resume_points.context_id IS NOT excluded.context_id
                    OR local_resume_points.doc_id IS NOT excluded.doc_id
                    OR local_resume_points.version_id IS NOT excluded.version_id
                    OR local_resume_points.revision_id IS NOT excluded.revision_id
                    OR local_resume_points.caret IS NOT excluded.caret
                    OR local_resume_points.scroll_ratio IS NOT excluded.scroll_ratio",
                params![
                    req.workspace_key, kind, key, point.target.context_id.to_bytes(), point.target.doc_id.to_bytes(),
                    point.version_id.as_bytes(), point.revision_id.as_bytes(),
                    point.caret.as_ref().map(Value::to_string), point.scroll_ratio, utc_now()?,
                ],
            )?;
            Ok(EdResumeSetRes { point })
        })
    }

    /// Đọc điểm và lịch sử trong cùng một snapshot. Đích đã lưu bị Lưu trữ
    /// hay không còn hiện diện trả lý do trong kết quả.
    pub fn ed_resume_get(&self, req: EdResumeGetReq) -> Result<EdResumeGetRes, AppError> {
        validate_workspace_key(&req.workspace_key)?;
        self.vault.read(DbFile::Workspace, |conn| {
            let recent = read_recent(conn)?;
            let outcome = match req.scope {
                ResumeScope::Doc(target) => doc_resume(conn, &req.workspace_key, target),
                ResumeScope::Space => {
                    let mut result = saved_resume(conn, &req.workspace_key, req.scope);
                    if matches!(result, Ok(None))
                        && let Some(doc) = recent.first()
                    {
                        result = doc_resume(conn, &req.workspace_key, doc.target);
                    }
                    result
                }
            };
            let (point, reason) = match outcome {
                Ok(point) => (point, None),
                Err(error)
                    if matches!(error.code.as_str(), "notfound.archived" | "notfound.object") =>
                {
                    (None, Some(error))
                }
                Err(error) => return Err(error),
            };
            Ok(EdResumeGetRes {
                point,
                reason,
                recent,
            })
        })
    }
}

fn validate_workspace_key(key: &str) -> Result<(), AppError> {
    if key.is_empty() {
        return Err(invalid("workspace_key"));
    }
    Ok(())
}

fn invalid(field: &str) -> AppError {
    let mut error = AppError::new("input.invalid");
    error.fields = Some(vec![FieldError {
        field: field.into(),
        reason_key: "invalid".into(),
    }]);
    error
}

pub(super) fn doc_resume(
    conn: &Connection,
    workspace_key: &str,
    target: DocTarget,
) -> Result<Option<ResumePoint>, AppError> {
    if let Some(point) = saved_resume(conn, workspace_key, ResumeScope::Doc(target))? {
        return Ok(Some(point));
    }
    require_target(conn, target)?;
    // Thiếu bản đã lưu thì chọn đầu bản chính của chính Doc, theo lối Mở thông thường.
    Ok(conn
        .query_row(
            "SELECT tip.version_id, tip.revision_id FROM doc_heads AS head
         JOIN doc_version_tips AS tip
           ON tip.context_id = head.context_id AND tip.doc_id = head.doc_id
              AND tip.version_id = head.main_version_id
         JOIN objects AS version ON version.object_id = tip.version_id
         WHERE head.context_id = ?1 AND head.doc_id = ?2
           AND version.lifecycle = 'active' AND version.presence = 'present'",
            params![target.context_id.to_bytes(), target.doc_id.to_bytes()],
            |row| {
                Ok(ResumePoint {
                    target,
                    version_id: Uuid::from_bytes(row.get(0)?),
                    revision_id: Uuid::from_bytes(row.get(1)?),
                    caret: None,
                    scroll_ratio: None,
                })
            },
        )
        .optional()?)
}

fn saved_resume(
    conn: &Connection,
    workspace_key: &str,
    scope: ResumeScope,
) -> Result<Option<ResumePoint>, AppError> {
    let (kind, key) = scope.key(workspace_key);
    let row = conn.query_row(
        "SELECT context_id, doc_id, version_id, revision_id, caret, scroll_ratio
         FROM local_resume_points WHERE workspace_key = ?1 AND resume_kind = ?2 AND resume_key = ?3",
        params![workspace_key, kind, key],
        |row| Ok((
            row.get::<_, Option<[u8; 16]>>(0)?,
            row.get::<_, Option<[u8; 16]>>(1)?,
            row.get::<_, Option<[u8; 16]>>(2)?,
            row.get::<_, Option<[u8; 16]>>(3)?,
            row.get::<_, Option<String>>(4)?,
            row.get::<_, Option<f64>>(5)?,
        )),
    ).optional()?;
    let Some((Some(context), Some(doc), Some(version), Some(revision), caret, scroll_ratio)) = row
    else {
        return Ok(None);
    };
    let target = DocTarget {
        context_id: ContextId::from_bytes(context),
        doc_id: DocId::from_bytes(doc),
    };
    if matches!(scope, ResumeScope::Doc(expected) if target != expected) {
        return Ok(None);
    }
    require_target(conn, target)?;
    let point = ResumePoint {
        target,
        version_id: Uuid::from_bytes(version),
        revision_id: Uuid::from_bytes(revision),
        caret: caret
            .as_deref()
            .map(serde_json::from_str)
            .transpose()
            .map_err(|error| AppError::new("db.integrity").with_detail(error.to_string()))?,
        scroll_ratio,
    };
    Ok(can_resume_at(conn, &point)?.then_some(point))
}

fn require_target(conn: &Connection, target: DocTarget) -> Result<(), AppError> {
    read_context_scope(conn, target.context_id)?;
    read_doc_scope(conn, target.doc_id)?;
    Ok(())
}

fn can_resume_at(conn: &Connection, point: &ResumePoint) -> Result<bool, AppError> {
    Ok(conn.query_row(
        "SELECT EXISTS (
            SELECT 1 FROM doc_revisions AS revision
            JOIN doc_version_tips AS tip
              ON tip.doc_id = revision.doc_id AND tip.version_id = revision.version_id
            JOIN objects AS version ON version.object_id = tip.version_id
            WHERE tip.context_id = ?1 AND revision.doc_id = ?2 AND revision.version_id = ?3
              AND revision.revision_id = ?4
              AND (revision.context_id = tip.context_id OR revision.revision_id = tip.revision_id)
              AND version.lifecycle = 'active' AND version.presence = 'present'
         )",
        params![
            point.target.context_id.to_bytes(),
            point.target.doc_id.to_bytes(),
            point.version_id.as_bytes(),
            point.revision_id.as_bytes(),
        ],
        |row| row.get(0),
    )?)
}

pub(super) fn record_open(
    tx: &Transaction<'_>,
    target: DocTarget,
    now: UtcMs,
) -> Result<(), AppError> {
    tx.execute(
        "INSERT INTO local_doc_opens (doc_id, context_id, last_opened_utc_ms) VALUES (?1, ?2, ?3)
         ON CONFLICT (doc_id, context_id) DO UPDATE SET
             last_opened_utc_ms = excluded.last_opened_utc_ms, open_count = local_doc_opens.open_count + 1",
        params![target.doc_id.to_bytes(), target.context_id.to_bytes(), now],
    )?;
    Ok(())
}

fn read_recent(conn: &Connection) -> Result<Vec<RecentDoc>, AppError> {
    let mut statement = conn.prepare(
        "SELECT opened.context_id, opened.doc_id, opened.last_opened_utc_ms, opened.open_count
         FROM local_doc_opens AS opened
         JOIN doc_heads AS head ON head.doc_id = opened.doc_id AND head.context_id = opened.context_id
         JOIN objects AS doc ON doc.object_id = opened.doc_id
         JOIN objects AS context ON context.object_id = opened.context_id
         WHERE doc.lifecycle = 'active' AND doc.presence = 'present'
           AND context.lifecycle = 'active' AND context.presence = 'present'
         ORDER BY opened.last_opened_utc_ms DESC, opened.doc_id, opened.context_id",
    )?;
    let rows = statement.query_map([], |row| {
        Ok(RecentDoc {
            target: DocTarget {
                context_id: ContextId::from_bytes(row.get(0)?),
                doc_id: DocId::from_bytes(row.get(1)?),
            },
            last_opened_utc_ms: row.get(2)?,
            open_count: row.get(3)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}
