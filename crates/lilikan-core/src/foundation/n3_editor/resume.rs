//! Điểm Viết tiếp và lịch sử mở cục bộ của N3.

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;
use uuid::Uuid;

use super::{
    DocTarget, Editor, history::HistoryProbe, read_context_scope, read_doc_scope,
    require_available, utc_now,
};
use crate::{
    common::{
        UtcMs,
        error::{AppError, FieldError},
        id::{ContextId, DocId, OpId},
    },
    foundation::{
        n1_vault::storage::DbFile,
        n4_versions::{self, Revision},
    },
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
            Self::Doc(target) => ("doc", doc_key(target)),
            Self::Space => ("space", workspace_key.to_owned()),
        }
    }
}

pub(super) fn doc_key(target: DocTarget) -> String {
    format!("{}:{}", target.context_id.0, target.doc_id.0)
}

/// Bản đã ghi bền và vị trí riêng của tác giả trong bản đó.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ResumePoint {
    /// Doc và nhánh phải còn dùng được.
    pub target: DocTarget,
    /// Phiên bản của revision đã chọn.
    pub version_id: Uuid,
    /// Revision gắn với vị trí đang lưu hoặc trả về.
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

/// Đích dự phòng khi điểm không còn nguyên vẹn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ResumeFallback {
    /// Đầu đoạn gần nhất còn lại theo thứ tự cũ.
    NearestParagraph,
    /// Không xác định được đoạn thay thế.
    DocumentStart,
    /// Bản của điểm không còn dùng được.
    MainVersion,
}

/// Điểm Viết tiếp, lý do khi đích mất và các Doc còn mở được.
/// `resume_relocated` cho biết vị trí đã được dò lại trên mốc làm việc.
#[derive(Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EdResumeGetRes {
    /// Điểm còn hợp lệ hoặc đích mặc định khi chưa có điểm.
    pub point: Option<ResumePoint>,
    /// Lỗi của Doc, nhánh hoặc phiên bản đã mất. Lý do mất Doc/nhánh được
    /// ưu tiên khi khung chính cũng phải dùng phiên bản dự phòng.
    pub reason: Option<AppError>,
    /// Danh sách theo lần mở thành công ở khung chính, mới trước.
    pub recent: Vec<RecentDoc>,
    pub resume_relocated: bool,
    /// Nguồn của `point`; rỗng khi không có điểm. Giao diện dùng để phân loại lượt dự phòng SD-02.
    pub point_source: Option<ResumeSource>,
    pub fallback: Option<ResumeFallback>,
    pub lost_version_id: Option<Uuid>,
    /// Hàng của Lưu trữ đang giữ tài liệu của điểm; rỗng khi mất vì lý do khác hay mất phiên bản.
    pub lost_archive_item: Option<LostArchiveItem>,
}

/// Mục gốc của lượt lưu trữ đã đưa tài liệu của điểm vào Lưu trữ.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LostArchiveItem {
    /// `story`, `volume`, `chapter` hay `doc`, như `VaultArchiveItem.item_kind`.
    pub kind: String,
    pub id: Uuid,
}

/// Nơi lấy đích của điểm Viết tiếp (09 "Mở tài liệu và Viết tiếp", P-B12).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ResumeSource {
    /// Điểm đã lưu của phạm vi được hỏi, hoặc chính Doc được hỏi ở phạm vi Doc.
    SavedPoint,
    /// Không gian thiếu điểm: Doc dự phòng lấy từ khung chính (`local_panes`).
    MainPane,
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
            // Mỗi không gian chỉ có một điểm. Bài của hồ sơ không được thay điểm của Chương.
            if matches!(req.scope, ResumeScope::Space) && is_body(tx, point.target.doc_id)? {
                return Ok(EdResumeSetRes { point });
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
        self.probe_history(|probe| {
            self.vault.read(DbFile::Workspace, |conn| {
                read_resume(conn, &req.workspace_key, req.scope, probe)
            })
        })
    }
}

/// Điểm và lịch sử của `scope` trong snapshot của `conn`.
fn read_resume(
    conn: &Connection,
    workspace_key: &str,
    scope: ResumeScope,
    probe: &HistoryProbe,
) -> Result<EdResumeGetRes, AppError> {
    let recent = read_recent(conn)?;
    let (outcome, lost) = match scope {
        ResumeScope::Doc(target) => match destination(conn, workspace_key, target, true, probe) {
            Ok(result) => (Some((result, ResumeSource::SavedPoint)), None),
            Err(error) if is_lost_target(&error) => (None, Some((target, error))),
            Err(error) => return Err(error),
        },
        ResumeScope::Space => space_resume(conn, workspace_key, probe)?,
    };
    let lost_archive_item = match &lost {
        Some((target, error)) if error.code == "notfound.archived" => {
            find_archive_item(conn, *target)?
        }
        _ => None,
    };
    let mut result = EdResumeGetRes {
        point: None,
        reason: lost.map(|(_, error)| error),
        recent,
        resume_relocated: false,
        point_source: None,
        fallback: None,
        lost_version_id: None,
        lost_archive_item,
    };
    if let Some((dest, source)) = outcome {
        result.point = Some(dest.point);
        result.point_source = Some(source);
        result.resume_relocated = dest.relocated;
        result.reason = result.reason.or(dest.reason);
        result.fallback = dest.fallback;
        result.lost_version_id = dest.lost_version_id;
        // Đích dự phòng cũng mất phiên bản thì dải nói về phiên bản, không về mục ở Lưu trữ.
        if result.lost_version_id.is_some() {
            result.lost_archive_item = None;
        }
    }
    Ok(result)
}

pub(super) fn validate_workspace_key(key: &str) -> Result<(), AppError> {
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

/// Chuyển điểm Doc và các điểm không gian đang cùng trỏ đích sang tip bản chính.
/// Tọa độ được dò lại theo ID đoạn. Lượt áp lại cùng tip giữ nguyên các dòng hiện có.
pub(in crate::foundation) fn retarget_resume_points(
    tx: &Transaction<'_>,
    revision: &Revision,
    now: UtcMs,
) -> Result<(), AppError> {
    let target = DocTarget {
        context_id: revision.context_id,
        doc_id: revision.doc_id,
    };
    let mut stmt = tx.prepare(
        "SELECT workspace_key, resume_kind, resume_key
         FROM local_resume_points WHERE context_id = ?1 AND doc_id = ?2
           AND (version_id IS NOT ?3 OR revision_id IS NOT ?4)",
    )?;
    let rows = stmt
        .query_map(
            params![
                target.context_id.to_bytes(),
                target.doc_id.to_bytes(),
                revision.version_id.as_bytes(),
                revision.revision_id.as_bytes(),
            ],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                ))
            },
        )?
        .collect::<Result<Vec<_>, _>>()?;
    if rows.is_empty() {
        return Ok(());
    }
    let content = n4_versions::read_content(tx, &revision.content_key)?;
    let mut update = tx.prepare_cached(
        "UPDATE local_resume_points
         SET version_id = ?4, revision_id = ?5, caret = ?6, scroll_ratio = NULL, updated_utc_ms = ?7
         WHERE workspace_key = ?1 AND resume_kind = ?2 AND resume_key = ?3",
    )?;
    for (workspace_key, kind, key) in rows {
        let scope = if kind == "doc" {
            ResumeScope::Doc(target)
        } else {
            ResumeScope::Space
        };
        let saved = saved_resume(tx, &workspace_key, scope, Some(target))?;
        let saved = match saved {
            Some(p) if can_resume_at(tx, &p)? => Some(p),
            _ => None,
        };
        let (point, _) = resolve_resume(revision, saved.as_ref(), &content);
        update.execute(params![
            workspace_key,
            kind,
            key,
            revision.version_id.as_bytes(),
            revision.revision_id.as_bytes(),
            point.caret.as_ref().map(Value::to_string),
            now,
        ])?;
    }
    Ok(())
}

/// Kết quả của một lần chọn đích và dò neo trong cùng snapshot.
pub(super) struct Destination {
    pub point: ResumePoint,
    pub relocated: bool,
    pub fallback: Option<ResumeFallback>,
    pub lost_version_id: Option<Uuid>,
    reason: Option<AppError>,
    pub content: Value,
}

/// Chỉ giải mã neo của điểm được chọn. Đóng Doc sau khi đọc có thể đã dời
/// điểm Doc, trong khi điểm không gian vẫn trỏ lần viết cuối (P-A61).
pub(super) fn destination(
    conn: &Connection,
    key: &str,
    target: DocTarget,
    writing: bool,
    probe: &HistoryProbe,
) -> Result<Destination, AppError> {
    require_target(conn, target)?;
    let (first, second) = if writing {
        (ResumeScope::Space, ResumeScope::Doc(target))
    } else {
        (ResumeScope::Doc(target), ResumeScope::Space)
    };
    let mut saved = match saved_resume(conn, key, first, Some(target))? {
        None => saved_resume(conn, key, second, Some(target))?,
        point => point,
    };
    let main = || n4_versions::read_main_tip(conn, target.context_id, target.doc_id);
    let mut reason = None;
    let mut lost_version_id = None;
    let revision = if let Some(p) = saved.as_ref() {
        match n4_versions::read_version_tip(conn, target.context_id, target.doc_id, p.version_id) {
            Ok(tip) if writing => tip,
            Ok(_) => main()?,
            Err(error) if is_lost_target(&error) => {
                lost_version_id = Some(p.version_id);
                reason = Some(error);
                saved = None;
                main()?
            }
            Err(error) => return Err(error),
        }
    } else {
        main()?
    };
    let content = n4_versions::read_content(conn, &revision.content_key)?;
    let (mut point, relocated) = resolve_resume(&revision, saved.as_ref(), &content);
    let fallback = if reason.is_some() {
        Some(ResumeFallback::MainVersion)
    } else if relocated
        && point.caret.is_none()
        && let Some(old) = saved.as_ref()
        && let Some(id) = old.caret.as_ref().and_then(|c| c["paragraph_id"].as_str())
    {
        point.caret = nearest(conn, old, id, &content, probe)?;
        Some(if point.caret.is_some() {
            ResumeFallback::NearestParagraph
        } else {
            ResumeFallback::DocumentStart
        })
    } else {
        None
    };
    Ok(Destination {
        point,
        relocated,
        fallback,
        lost_version_id,
        reason,
        content,
    })
}

fn paragraph_ids<'a>(node: &'a Value, ids: &mut Vec<&'a str>) {
    if let Some(id) = paragraph_id(node) {
        ids.push(id);
        return;
    }
    if let Some(children) = node["content"].as_array() {
        for child in children {
            paragraph_ids(child, ids);
        }
    }
}

fn paragraph_id(node: &Value) -> Option<&str> {
    match node["type"].as_str() {
        Some("paragraph" | "heading") => node["attrs"]["id"].as_str(),
        _ => None,
    }
}

/// Thứ tự thuộc revision cũ. Lập tập ID trên tip một lần để tránh dò bậc hai.
fn nearest(
    conn: &Connection,
    old: &ResumePoint,
    id: &str,
    content: &Value,
    probe: &HistoryProbe,
) -> Result<Option<Value>, AppError> {
    let DocTarget { context_id, doc_id } = old.target;
    let key = match n4_versions::find_visible_revision(conn, context_id, doc_id, old.revision_id)? {
        Some(revision) if revision.version_id == old.version_id => revision.content_key,
        Some(_) => return Ok(None),
        None => {
            let Some(key) = n4_versions::inherited_resume_key(
                conn,
                context_id,
                doc_id,
                old.version_id,
                old.revision_id,
            )?
            else {
                return Ok(None);
            };
            key
        }
    };
    let Some(previous) = probe.read_old_content(conn, old.revision_id, &key)? else {
        return Ok(None);
    };
    let mut order = Vec::new();
    paragraph_ids(&previous, &mut order);
    let Some(index) = order.iter().position(|&item| item == id) else {
        return Ok(None);
    };
    let mut current = Vec::new();
    paragraph_ids(content, &mut current);
    let present: std::collections::HashSet<_> = current.into_iter().collect();
    Ok(order[..index]
        .iter()
        .rev()
        .chain(&order[index + 1..])
        .copied()
        .find(|item| present.contains(item))
        .map(|item| json!({"paragraph_id":item,"offset":0})))
}

/// Đích đã lưu không còn dùng được (09 "Điểm hợp lệ"): Doc hoặc nhánh đã Lưu trữ hay không còn.
fn is_lost_target(error: &AppError) -> bool {
    matches!(error.code.as_str(), "notfound.archived" | "notfound.object")
}

type SpaceResume = (
    Option<(Destination, ResumeSource)>,
    Option<(DocTarget, AppError)>,
);

/// Điểm cấp không gian, kèm đích và lý do khi điểm đã lưu mất hiệu lực. Thiếu đích hợp lệ (chưa có điểm,
/// hoặc điểm mất hiệu lực) thì dùng Doc ở khung chính (09, A09-Q2; duyệt #86 C4).
fn space_resume(
    conn: &Connection,
    workspace_key: &str,
    probe: &HistoryProbe,
) -> Result<SpaceResume, AppError> {
    // Phạm vi không gian dùng Doc và nhánh đã lưu để chọn điểm trước khi đọc neo.
    let (kind, key) = ResumeScope::Space.key(workspace_key);
    let target = conn
        .query_row(
            "SELECT context_id, doc_id FROM local_resume_points
             WHERE workspace_key = ?1 AND resume_kind = ?2 AND resume_key = ?3
               AND context_id IS NOT NULL AND doc_id IS NOT NULL",
            params![workspace_key, kind, key],
            |row| {
                Ok(DocTarget {
                    context_id: ContextId::from_bytes(row.get(0)?),
                    doc_id: DocId::from_bytes(row.get(1)?),
                })
            },
        )
        .optional()?;
    let mut lost = None;
    if let Some(target) = target {
        match destination(conn, workspace_key, target, true, probe) {
            Ok(result) => return Ok((Some((result, ResumeSource::SavedPoint)), None)),
            Err(error) if is_lost_target(&error) => lost = Some((target, error)),
            Err(error) => return Err(error),
        }
    }
    let fallback = main_pane_target(conn, workspace_key)?
        .map(|target| {
            destination(conn, workspace_key, target, true, probe)
                .map(|dest| (dest, ResumeSource::MainPane))
        })
        .transpose()?;
    Ok((fallback, lost))
}

/// Điều kiện «Chương chứa Doc này còn đang dùng» cho câu đọc nhiều Doc. Lưu trữ Chương hay Quyển chỉ đánh dấu ở
/// Chương, không ở Doc của nó, nên chỉ xem `doc.lifecycle` là chưa đủ (P-F20). Doc ngoài Chương luôn qua.
/// Cất cả Truyện chỉ đánh dấu ở Truyện, nên xét luôn phạm vi của ngữ cảnh (P-G31).
fn chapter_in_use(context_id: &str, doc_id: &str) -> String {
    format!(
        "EXISTS (
            SELECT 1 FROM contexts AS place JOIN objects AS scope ON scope.object_id = place.scope_id
            WHERE place.context_id = {context_id} AND scope.lifecycle = 'active' AND scope.presence = 'present')
         AND NOT EXISTS (
            SELECT 1 FROM chapter_docs AS held JOIN objects AS chapter ON chapter.object_id = held.chapter_id
            WHERE held.context_id = {context_id} AND held.doc_id = {doc_id}
              AND NOT (chapter.lifecycle = 'active' AND chapter.presence = 'present'))"
    )
}

/// Mục gốc của lượt lưu trữ đang giữ Doc hoặc Chương của nó, khi trang Lưu trữ có hàng cho mục đó (cùng điều kiện
/// với `vault_archive_list`). Chương đứng trước vì hàng của Chương mới là thứ tác giả đã cất. Cả Truyện ở Lưu trữ thì
/// trả Truyện, vì phải lấy lại Truyện trước mọi mục bên trong.
fn find_archive_item(
    conn: &Connection,
    target: DocTarget,
) -> Result<Option<LostArchiveItem>, AppError> {
    let story = conn
        .query_row(
            "SELECT scope.object_id FROM contexts JOIN objects AS scope ON scope.object_id = contexts.scope_id
             WHERE contexts.context_id = ?1 AND scope.lifecycle = 'archived' AND scope.presence = 'present'",
            [target.context_id.to_bytes()],
            |row| row.get(0).map(Uuid::from_bytes),
        )
        .optional()?;
    if let Some(id) = story {
        return Ok(Some(LostArchiveItem {
            kind: "story".into(),
            id,
        }));
    }
    Ok(conn
        .query_row(
            "SELECT root.kind, root.object_id
             FROM objects AS item
             JOIN archive_ops AS op ON op.op_id = item.archive_op_id
             JOIN objects AS root ON root.object_id = op.root_object_id AND root.archive_op_id = op.op_id
             JOIN objects AS scope ON scope.object_id = root.owner_scope_id
             WHERE item.object_id IN (?2, (SELECT chapter_id FROM chapter_docs
                                           WHERE context_id = ?1 AND doc_id = ?2))
               AND item.lifecycle = 'archived' AND root.lifecycle = 'archived'
               AND op.op_kind = 'archive' AND op.done_utc_ms IS NOT NULL
               AND root.kind IN ('volume', 'chapter', 'doc')
               AND scope.lifecycle = 'active' AND scope.presence = 'present'
               AND NOT EXISTS (SELECT 1 FROM docs AS body
                               WHERE body.doc_id = root.object_id AND body.doc_kind = 'body')
             ORDER BY item.kind = 'doc' LIMIT 1",
            params![target.context_id.to_bytes(), target.doc_id.to_bytes()],
            |row| {
                Ok(LostArchiveItem {
                    kind: row.get(0)?,
                    id: Uuid::from_bytes(row.get(1)?),
                })
            },
        )
        .optional()?)
}

fn main_pane_target(conn: &Connection, workspace_key: &str) -> Result<Option<DocTarget>, AppError> {
    let in_use = chapter_in_use("pane.context_id", "pane.target_id");
    Ok(conn
        .query_row(
            &format!("SELECT pane.context_id, pane.target_id FROM local_panes AS pane
             LEFT JOIN local_workspace_tabs AS tab
               ON tab.workspace_key = pane.workspace_key AND tab.tab_no = pane.tab_no
             JOIN doc_heads AS head ON head.context_id = pane.context_id AND head.doc_id = pane.target_id
             JOIN objects AS doc ON doc.object_id = head.doc_id
             JOIN objects AS context ON context.object_id = head.context_id
             WHERE pane.workspace_key = ?1 AND pane.pane_role = 'main' AND pane.target_kind = 'doc'
               AND (tab.is_active = 1 OR pane.tab_no IS NULL)
               AND doc.lifecycle = 'active' AND doc.presence = 'present'
               AND context.lifecycle = 'active' AND context.presence = 'present'
               AND {in_use}
             ORDER BY (tab.is_active IS 1) DESC, pane.pane_id LIMIT 1"),
            [workspace_key],
            |row| {
                Ok(DocTarget {
                    context_id: ContextId::from_bytes(row.get(0)?),
                    doc_id: DocId::from_bytes(row.get(1)?),
                })
            },
        )
        .optional()?)
}

/// Dò vị trí cũ trên mốc nội dung đã chọn.
fn resolve_resume(
    revision: &Revision,
    saved: Option<&ResumePoint>,
    content: &Value,
) -> (ResumePoint, bool) {
    let mut current = ResumePoint {
        target: DocTarget {
            context_id: revision.context_id,
            doc_id: revision.doc_id,
        },
        version_id: revision.version_id,
        revision_id: revision.revision_id,
        caret: None,
        scroll_ratio: None,
    };
    let Some(saved) = saved else {
        return (current, false);
    };
    if saved.revision_id == current.revision_id && saved.version_id == current.version_id {
        return (saved.clone(), false);
    }
    if let Some(caret) = saved.caret.as_ref() {
        current.caret = relocate_caret(content, caret);
    }
    (current, true)
}

fn relocate_caret(content: &Value, caret: &Value) -> Option<Value> {
    let id = caret["paragraph_id"].as_str()?;
    let offset = caret["offset"].as_u64()?;
    let paragraph = find_paragraph(content, id)?;
    // Tiptap dùng đơn vị UTF-16 cho chữ và một đơn vị cho nút xuống dòng.
    let characters = paragraph["content"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|inline| {
            let text = match inline["type"].as_str() {
                Some("text") => inline["text"].as_str().unwrap_or_default(),
                Some("hardBreak") => "\n",
                _ => "",
            };
            text.chars()
        });
    let mut boundary = 0;
    for character in characters {
        let next = boundary + character.len_utf16() as u64;
        if next > offset {
            // Giữa cặp surrogate, hai biên cách đều nên chọn biên trước.
            break;
        }
        boundary = next;
    }
    Some(json!({ "paragraph_id": id, "offset": boundary }))
}

fn find_paragraph<'a>(node: &'a Value, id: &str) -> Option<&'a Value> {
    if paragraph_id(node) == Some(id) {
        return Some(node);
    }
    node["content"]
        .as_array()?
        .iter()
        .find_map(|child| find_paragraph(child, id))
}

fn saved_resume(
    conn: &Connection,
    workspace_key: &str,
    scope: ResumeScope,
    expected: Option<DocTarget>,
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
    if expected.is_some_and(|expected| target != expected) {
        return Ok(None);
    }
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
    Ok(Some(point))
}

fn require_target(conn: &Connection, target: DocTarget) -> Result<(), AppError> {
    read_context_scope(conn, target.context_id)?;
    read_doc_scope(conn, target.doc_id)?;
    // `read_doc_scope` dùng cho cả lượt lưu nên không xét Chương ở đó: chữ chưa kịp lưu của Chương vừa vào Lưu trữ
    // vẫn phải ghi được (P-F20).
    let chapter = conn
        .query_row(
            "SELECT chapter.lifecycle, chapter.presence
             FROM chapter_docs AS held JOIN objects AS chapter ON chapter.object_id = held.chapter_id
             WHERE held.context_id = ?1 AND held.doc_id = ?2",
            params![target.context_id.to_bytes(), target.doc_id.to_bytes()],
            |row| Ok(((), row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    chapter.map_or(Ok(()), |row| require_available(Some(row)))
}

fn can_resume_at(conn: &Connection, point: &ResumePoint) -> Result<bool, AppError> {
    let [_, earlier] =
        n4_versions::history_contexts(conn, point.target.context_id, point.target.doc_id)?;
    Ok(conn.query_row(
        "SELECT EXISTS (
            SELECT 1 FROM doc_revisions AS revision
            JOIN doc_version_tips AS tip
              ON tip.doc_id = revision.doc_id AND tip.version_id = revision.version_id
            JOIN objects AS version ON version.object_id = tip.version_id
            WHERE tip.context_id = ?1 AND revision.doc_id = ?2 AND revision.version_id = ?3
              AND revision.revision_id = ?4
              AND (revision.context_id IN (tip.context_id, ?5) OR revision.revision_id = tip.revision_id)
              AND version.lifecycle = 'active' AND version.presence = 'present'
         )",
        params![
            point.target.context_id.to_bytes(),
            point.target.doc_id.to_bytes(),
            point.version_id.as_bytes(),
            point.revision_id.as_bytes(),
            earlier.to_bytes(),
        ],
        |row| row.get(0),
    )?)
}

/// Doc `body` là nội dung của một đối tượng khác, không phải chỗ Viết tiếp dẫn về.
fn is_body(conn: &Connection, doc_id: DocId) -> Result<bool, AppError> {
    Ok(conn
        .prepare_cached("SELECT 1 FROM docs WHERE doc_id = ?1 AND doc_kind = 'body'")?
        .exists([doc_id.to_bytes()])?)
}

/// Ghi lần mở cho danh sách Mở gần nhất. Bỏ qua Doc `body`.
pub(super) fn record_open(
    tx: &Transaction<'_>,
    target: DocTarget,
    now: UtcMs,
) -> Result<(), AppError> {
    if is_body(tx, target.doc_id)? {
        return Ok(());
    }
    // Mỗi lần mở lấy thứ tự mới trong hàng ghi, kể cả khi cập nhật cùng một Doc.
    tx.execute(
        "INSERT INTO local_doc_opens (rowid, doc_id, context_id, last_opened_utc_ms)
         VALUES ((SELECT COALESCE(MAX(rowid), 0) + 1 FROM local_doc_opens), ?1, ?2, ?3)
         ON CONFLICT (doc_id, context_id) DO UPDATE SET
             rowid = excluded.rowid, last_opened_utc_ms = excluded.last_opened_utc_ms,
             open_count = local_doc_opens.open_count + 1",
        params![target.doc_id.to_bytes(), target.context_id.to_bytes(), now],
    )?;
    Ok(())
}

/// Ghi Doc đang mở ở khung chính của không gian, nguồn dự phòng của Viết tiếp cấp không gian
/// (A09-Q2). Khung chính v0 không có tab (B10-Q4), nên `tab_no` rỗng; mở lại cùng khung ghi đè.
/// Bỏ qua Doc `body`, để khung vẫn trỏ Chương mở trước đó.
pub(super) fn record_main_pane(
    tx: &Transaction<'_>,
    workspace_key: &str,
    pane_id: &str,
    target: DocTarget,
    version_id: Uuid,
    revision_id: Uuid,
) -> Result<(), AppError> {
    validate_workspace_key(workspace_key)?;
    if is_body(tx, target.doc_id)? {
        return Ok(());
    }
    tx.execute(
        "INSERT INTO local_panes
            (workspace_key, pane_id, tab_no, pane_role, target_kind, target_id, context_id,
             version_id, revision_id)
         VALUES (?1, ?2, NULL, 'main', 'doc', ?3, ?4, ?5, ?6)
         ON CONFLICT (workspace_key, pane_id) DO UPDATE SET
            tab_no = NULL, pane_role = 'main', target_kind = 'doc', target_id = excluded.target_id,
            context_id = excluded.context_id, version_id = excluded.version_id,
            revision_id = excluded.revision_id, read_pos = NULL",
        params![
            workspace_key,
            pane_id,
            target.doc_id.to_bytes(),
            target.context_id.to_bytes(),
            version_id.as_bytes(),
            revision_id.as_bytes(),
        ],
    )?;
    Ok(())
}

fn read_recent(conn: &Connection) -> Result<Vec<RecentDoc>, AppError> {
    let in_use = chapter_in_use("opened.context_id", "opened.doc_id");
    let mut statement = conn.prepare(&format!(
        "SELECT opened.context_id, opened.doc_id, opened.last_opened_utc_ms, opened.open_count
         FROM local_doc_opens AS opened
         JOIN doc_heads AS head ON head.doc_id = opened.doc_id AND head.context_id = opened.context_id
         JOIN objects AS doc ON doc.object_id = opened.doc_id
         JOIN objects AS context ON context.object_id = opened.context_id
         WHERE doc.lifecycle = 'active' AND doc.presence = 'present'
           AND context.lifecycle = 'active' AND context.presence = 'present'
           AND {in_use}
         ORDER BY opened.rowid DESC"
    ))?;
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
