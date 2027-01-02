//! Ảnh chụp phiên bản và mốc của Doc trong một ngữ cảnh.

use std::collections::{HashMap, HashSet};

use rusqlite::{Connection, OptionalExtension, Row, params, types::Type};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use ts_rs::TS;
use uuid::Uuid;

use super::{
    before_split::{BeforeSplitInfo, read_before_splits},
    create::next_version_no,
    history_contexts,
    retention::{SavedPoint, default_policy, select_day_history},
    storage::{optional_uuid_at, read_head, uuid_at},
};
use crate::{
    common::{
        UtcMs,
        clock::{Clock, SystemClock},
        error::AppError,
        id::{ContextId, DocId},
    },
    foundation::n1_vault::storage::{DbFile, Vault},
};

/// Đích đọc phiên bản của một Doc.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VerListReq {
    pub context_id: ContextId,
    pub doc_id: DocId,
}

/// Phiên bản lớn và đầu đọc của phiên bản trong ngữ cảnh yêu cầu.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DocVersionInfo {
    pub version_id: Uuid,
    pub version_no: i64,
    pub label: Option<String>,
    pub source_revision_id: Option<Uuid>,
    pub tip_revision_id: Uuid,
    pub created_utc_ms: UtcMs,
}

/// Loại lần ghi của mốc, theo DDL N4.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum RevisionSaveKind {
    Auto,
    SessionEnd,
    Manual,
    Import,
    Branch,
    Restore,
}

/// Mốc bất biến của một phiên bản. Cha kỹ thuật có thể đã được dọn khỏi lịch sử.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RevisionInfo {
    pub revision_id: Uuid,
    pub version_id: Uuid,
    pub parent_revision_id: Option<Uuid>,
    pub save_kind: RevisionSaveKind,
    pub is_content_write: bool,
    pub saved_utc_ms: UtcMs,
}

/// Loại mốc phiên theo DDL N4.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum CheckpointKind {
    SessionStart,
    SessionEnd,
    Daily,
    Weekly,
}

/// Mốc phiên gắn vào một revision của Doc để bên đọc nhóm theo phiên bản.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CheckpointInfo {
    pub checkpoint_id: Uuid,
    pub revision_id: Uuid,
    pub version_id: Uuid,
    pub checkpoint_kind: CheckpointKind,
    pub label: Option<String>,
    pub created_utc_ms: UtcMs,
}

/// Mốc trong 24 giờ gần nhất, xếp như `revisions`. Phiên bản nào cũng có mốc riêng.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DayRevisions {
    /// Bản sau cùng của mỗi khung 10 phút có viết.
    pub day_points: Vec<RevisionInfo>,
    /// Các lần tự lưu mới nhất, bỏ mốc cuối phiên và bản cuối của phiên bản.
    pub latest_saves: Vec<RevisionInfo>,
}

/// Đầu Doc và lịch sử còn khả dụng trong cùng ảnh chụp.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VerListRes {
    pub main_version_id: Uuid,
    pub main_auto: bool,
    pub working_revision_id: Uuid,
    pub versions: Vec<DocVersionInfo>,
    pub revisions: Vec<RevisionInfo>,
    pub checkpoints: Vec<CheckpointInfo>,
    /// Số mà lượt `ver_create` kế tiếp sẽ cấp, tính cả phiên bản đã bỏ. Thiếu khi không cấp thêm được.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub next_version_no: Option<i64>,
    pub last_day: DayRevisions,
    /// Mốc ngay trước mỗi lượt chia Chương còn hiệu lực (P-A99).
    pub before_splits: Vec<BeforeSplitInfo>,
}

/// Đọc các phiên bản đang có, theo số phiên bản tăng dần, cùng các mốc và mốc phiên đã lưu.
/// Đích thiếu hoặc đã lưu trữ trả `notfound.*`.
pub fn ver_list(vault: &Vault, req: VerListReq) -> Result<VerListRes, AppError> {
    ver_list_at(vault, req, SystemClock::default().utc_now_ms()?)
}

/// Như `ver_list`, với giờ do bên gọi đưa để tính 24 giờ gần nhất.
pub fn ver_list_at(vault: &Vault, req: VerListReq, now: UtcMs) -> Result<VerListRes, AppError> {
    vault.read(DbFile::Workspace, |conn| {
        let head = read_head(conn, req.context_id, req.doc_id)?;
        let versions = read_versions(conn, req)?;
        let revisions = read_history_revisions(conn, req)?;
        let checkpoints = read_history_checkpoints(conn, req)?;
        Ok(VerListRes {
            main_version_id: head.main_version_id,
            main_auto: head.main_auto,
            working_revision_id: head.working_revision_id,
            last_day: last_day(&versions, &revisions, &checkpoints, now)?,
            versions,
            revisions,
            checkpoints,
            before_splits: read_before_splits(conn, req)?,
            next_version_no: next_version_no(conn, req.doc_id).ok(),
        })
    })
}

/// Kiểm Doc đọc được trong ngữ cảnh. Đích thiếu hoặc đã lưu trữ trả `notfound.*` như `ver_list`, không đọc
/// lịch sử của Doc.
pub fn check_doc_readable(
    conn: &Connection,
    context_id: ContextId,
    doc_id: DocId,
) -> Result<(), AppError> {
    read_head(conn, context_id, doc_id).map(|_| ())
}

fn read_history_revisions(
    conn: &Connection,
    req: VerListReq,
) -> Result<Vec<RevisionInfo>, AppError> {
    let write_order = super::revision_write_order(conn)?;
    query_history(conn, req, &revisions_query(write_order), |row| {
        Ok(RevisionInfo {
            revision_id: uuid_at(row, 0)?,
            version_id: uuid_at(row, 1)?,
            parent_revision_id: optional_uuid_at(row, 2)?,
            save_kind: read_code(row, 3)?,
            is_content_write: row.get(4)?,
            saved_utc_ms: row.get(5)?,
        })
    })
}

// Nối kèm `doc_id` để SQLite tra theo Doc. Thiếu cột đó, nó đi qua chỉ mục ngữ cảnh và đọc mốc của cả Truyện.
fn revisions_query(write_order: &str) -> String {
    format!(
        "SELECT r.revision_id, r.version_id, r.parent_revision_id, r.save_kind,
                r.is_content_write, r.saved_utc_ms
         FROM visible_versions v
         JOIN doc_revisions r ON r.doc_id = v.doc_id AND r.version_id = v.version_id
         WHERE r.context_id IN history ORDER BY v.version_no, r.{write_order}"
    )
}

const CHECKPOINTS_QUERY: &str =
    "SELECT p.checkpoint_id, p.revision_id, r.version_id, p.checkpoint_kind, p.label,
            p.created_utc_ms
     FROM visible_versions v
     JOIN doc_revisions r ON r.doc_id = v.doc_id AND r.version_id = v.version_id
     JOIN doc_checkpoints p ON p.doc_id = r.doc_id AND p.revision_id = r.revision_id
     WHERE r.context_id IN history
     ORDER BY v.version_no, p.created_utc_ms, p.checkpoint_id";

fn read_history_checkpoints(
    conn: &Connection,
    req: VerListReq,
) -> Result<Vec<CheckpointInfo>, AppError> {
    query_history(conn, req, CHECKPOINTS_QUERY, |row| {
        Ok(CheckpointInfo {
            checkpoint_id: uuid_at(row, 0)?,
            revision_id: uuid_at(row, 1)?,
            version_id: uuid_at(row, 2)?,
            checkpoint_kind: read_code(row, 3)?,
            label: row.get(4)?,
            created_utc_ms: row.get(5)?,
        })
    })
}

/// Mốc trong ngày theo đúng luật của lượt dọn. Ghim và neo không xét ở đây vì phải đọc nhiều bảng: mốc có
/// chúng luôn được giữ, nên danh sách chỉ có thể kê ít hơn phần lượt dọn giữ.
fn last_day(
    versions: &[DocVersionInfo],
    revisions: &[RevisionInfo],
    checkpoints: &[CheckpointInfo],
    now: UtcMs,
) -> Result<DayRevisions, AppError> {
    let tips: HashSet<_> = versions.iter().map(|item| item.tip_revision_id).collect();
    let marked: HashSet<_> = checkpoints.iter().map(|item| item.revision_id).collect();
    let points = revisions
        .iter()
        .zip(0..)
        .map(|(item, write_order)| SavedPoint {
            // Mọi mốc cùng một Doc. Bản thảo vừa dời vào Truyện vẫn là một dãy mốc với tác giả.
            key: ([0; 16], [0; 16], item.version_id.into_bytes()),
            id: item.revision_id,
            saved: item.saved_utc_ms,
            write_order,
            technical: item.save_kind == RevisionSaveKind::Auto
                && !tips.contains(&item.revision_id)
                && !marked.contains(&item.revision_id),
        })
        .collect();
    let history = select_day_history(points, now, default_policy()?);
    let positions: HashMap<_, _> = revisions
        .iter()
        .enumerate()
        .map(|(index, item)| (item.revision_id, index))
        .collect();
    let in_list_order = |ids: Vec<Uuid>| {
        let mut found: Vec<_> = ids
            .iter()
            .filter_map(|id| positions.get(id).copied())
            .collect();
        found.sort_unstable();
        found
            .into_iter()
            .map(|index| revisions[index].clone())
            .collect()
    };
    Ok(DayRevisions {
        day_points: in_list_order(history.day_points),
        latest_saves: in_list_order(history.latest_saves),
    })
}

/// Các phiên bản đang có của Doc, theo số tăng dần, trong ngữ cảnh yêu cầu. Không xét Doc hay Chương của nó
/// có ở Lưu trữ không: bên gọi đã kiểm quyền đọc.
fn read_versions(conn: &Connection, req: VerListReq) -> Result<Vec<DocVersionInfo>, AppError> {
    query_history(
        conn,
        req,
        "SELECT version_id, version_no, label, source_revision_id, revision_id, created_utc_ms
         FROM visible_versions ORDER BY version_no",
        |row| {
            Ok(DocVersionInfo {
                version_id: uuid_at(row, 0)?,
                version_no: row.get(1)?,
                label: row.get(2)?,
                source_revision_id: optional_uuid_at(row, 3)?,
                tip_revision_id: uuid_at(row, 4)?,
                created_utc_ms: row.get(5)?,
            })
        },
    )
}

/// Bản chính và các phiên bản của Doc thuộc một mục ở Lưu trữ (phiếu P-G30), chỉ đọc. Khác `ver_list`, hàm
/// không chặn Doc đã lưu trữ, nên bên gọi phải kiểm mục trước. Thiếu Doc trong ngữ cảnh trả `notfound.object`.
pub(in crate::foundation) fn archived_versions(
    conn: &Connection,
    req: VerListReq,
) -> Result<(Uuid, Vec<DocVersionInfo>), AppError> {
    let main = conn
        .query_row(
            "SELECT main_version_id FROM doc_heads WHERE context_id = ?1 AND doc_id = ?2",
            params![req.context_id.to_bytes(), req.doc_id.to_bytes()],
            |row| uuid_at(row, 0),
        )
        .optional()?
        .ok_or_else(|| AppError::new("notfound.object"))?;
    Ok((main, read_versions(conn, req)?))
}

fn query_history<T>(
    conn: &Connection,
    req: VerListReq,
    query: &str,
    from_row: impl FnMut(&Row<'_>) -> rusqlite::Result<T>,
) -> Result<Vec<T>, AppError> {
    let [_, earlier] = history_contexts(conn, req.context_id, req.doc_id)?;
    let mut stmt = conn.prepare(&history_sql(query))?;
    Ok(stmt
        .query_map(
            params![
                req.context_id.to_bytes(),
                req.doc_id.to_bytes(),
                earlier.to_bytes()
            ],
            from_row,
        )?
        .collect::<Result<_, _>>()?)
}

fn history_sql(query: &str) -> String {
    format!(
        "WITH history(context_id) AS (VALUES (?1), (?3)), visible_versions AS (
             SELECT v.doc_id, v.version_id, v.version_no, v.label, v.source_revision_id,
                    t.revision_id, v.created_utc_ms
             FROM doc_version_tips t JOIN doc_versions v ON v.version_id = t.version_id
             JOIN objects o ON o.object_id = t.version_id
             WHERE t.context_id = ?1 AND t.doc_id = ?2 AND o.lifecycle = 'active'
               AND o.presence = 'present'
         ) {query}"
    )
}

fn read_code<T: DeserializeOwned>(row: &Row<'_>, column: usize) -> rusqlite::Result<T> {
    let code = serde_json::Value::String(row.get(column)?);
    serde_json::from_value(code).map_err(|error| {
        rusqlite::Error::FromSqlConversionFailure(column, Type::Text, Box::new(error))
    })
}

#[cfg(test)]
mod tests;
