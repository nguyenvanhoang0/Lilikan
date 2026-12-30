//! N2 đọc hàng việc và kiểm trạng thái trong giao dịch của kho.
use super::{ArchiveMembers, update::invalid_field};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ContextId, OpId},
    },
    foundation::n1_vault::storage::{DbFile, Vault},
};
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize, de::IgnoredAny};
use std::{collections::HashMap, sync::OnceLock};
use ts_rs::TS;
use uuid::Uuid;

/// Vị trí cuối trang, giữ cả ID khi nhiều việc phát sinh cùng lúc.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ReviewCursor {
    pub created_utc_ms: UtcMs,
    pub item_id: Uuid,
}

/// Lọc trong một trạng thái, bỏ trống phạm vi để đọc toàn kho.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibReviewListReq {
    pub scope_id: Option<Uuid>,
    pub item_kinds: Option<Vec<String>>,
    pub state: String,
    pub after: Option<ReviewCursor>,
    pub limit: i64,
}

/// Việc kèm thông tin đích ở cùng ảnh chụp, kể cả khi không còn tên.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibReviewItem {
    pub item_id: Uuid,
    pub item_kind: String,
    pub source_part: String,
    pub state: String,
    pub scope_id: Uuid,
    pub story_title: String,
    pub context_id: Option<ContextId>,
    pub target_id: Option<Uuid>,
    pub target_kind: Option<String>,
    pub target_title: String,
    pub target_presence: String,
    pub payload: serde_json::Value,
    pub created_utc_ms: UtcMs,
    pub resolved_utc_ms: Option<UtcMs>,
}

/// Tổng theo loại trước khi áp bộ lọc loại.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ReviewCount {
    pub item_kind: String,
    pub count: i64,
}

/// Trang việc cùng số đếm chỉ có ở trang đầu.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibReviewListRes {
    pub items: Vec<LibReviewItem>,
    pub next: Option<ReviewCursor>,
    pub counts: Vec<ReviewCount>,
}

/// Trạng thái tác giả đã thấy và trạng thái muốn đặt.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibReviewResolveReq {
    pub op_id: OpId,
    pub item_id: Uuid,
    pub expected_state: String,
    pub state: String,
}

/// Việc sau khi đánh dấu hoặc gửi lại.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibReviewResolveRes {
    pub item: LibReviewItem,
}

/// Cảnh chỉ có tên trong đúng ngữ cảnh của việc.
pub type ReviewTarget = (Option<ContextId>, Uuid);
/// Các tên đọc được trong một lô của mô-đun.
pub type ReviewTitles = HashMap<ReviewTarget, String>;

/// Mỗi mô-đun đọc tên một lần trên cùng ảnh chụp với N2.
pub trait ReviewTargetNames {
    /// Mã loại trong sổ đối tượng.
    fn kind(&self) -> &str;
    /// Lỗi đọc của một nguồn chỉ làm trống các tên của nguồn đó.
    fn titles(&self, conn: &Connection, targets: &[ReviewTarget])
    -> Result<ReviewTitles, AppError>;
    /// Dòng đầu của các mục chưa có tên, chỉ danh sách Lưu trữ gọi. Tách khỏi `titles` để Cần xử lý
    /// không lấy dòng đầu làm tên. Loại không có bản văn giữ mặc định rỗng.
    fn first_lines(
        &self,
        _conn: &Connection,
        _targets: &[ReviewTarget],
    ) -> Result<ReviewTitles, AppError> {
        Ok(ReviewTitles::new())
    }
    /// Số thành viên của mục gom Chương và cảnh, chỉ danh sách Lưu trữ gọi. Loại khác giữ mặc định rỗng.
    fn members(
        &self,
        _conn: &Connection,
        _targets: &[ReviewTarget],
    ) -> Result<HashMap<ReviewTarget, ArchiveMembers>, AppError> {
        Ok(HashMap::new())
    }
}

/// Ghép các cặp khóa bằng tham số BLOB để SQLite dùng được khóa chính của mô-đun.
pub(crate) fn review_titles(
    conn: &Connection,
    targets: &[ReviewTarget],
    query: &str,
) -> Result<ReviewTitles, AppError> {
    review_rows(conn, targets, query, |r| r.get(2))
}

/// Như [`review_titles`] với giá trị bất kỳ: `query` trả ngữ cảnh, ID rồi các cột cho `value`.
pub(crate) fn review_rows<T>(
    conn: &Connection,
    targets: &[ReviewTarget],
    query: &str,
    value: impl Fn(&rusqlite::Row<'_>) -> rusqlite::Result<T>,
) -> Result<HashMap<ReviewTarget, T>, AppError> {
    if targets.is_empty() {
        return Ok(HashMap::new());
    }
    let values = vec!["(?,?)"; targets.len()].join(",");
    let sql = format!("WITH targets(ctx,id) AS (VALUES {values}) {query}");
    let args = targets
        .iter()
        .flat_map(|(ctx, id)| [ctx.map(|c| c.to_bytes()), Some(id.into_bytes())]);
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map(rusqlite::params_from_iter(args), |r| {
        let ctx = r.get::<_, Option<[u8; 16]>>(0)?.map(ContextId::from_bytes);
        Ok(((ctx, Uuid::from_bytes(r.get(1)?)), value(r)?))
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Loại việc bản app này biết, theo mục `[review_item]` của danh mục mã.
fn is_known_kind(item_kind: &str) -> Result<bool, AppError> {
    #[derive(Deserialize)]
    struct Catalog {
        review_item: HashMap<String, IgnoredAny>,
    }

    static CATALOG: OnceLock<Result<Catalog, AppError>> = OnceLock::new();
    let catalog = CATALOG
        .get_or_init(|| {
            toml::from_str(include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../docs/phat-trien/sqlite/danh_muc_ma.toml"
            )))
            .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))
        })
        .as_ref()
        .map_err(Clone::clone)?;
    Ok(catalog.review_item.contains_key(item_kind))
}

/// Chốt tên đích của các việc trước khi trả ra, dùng chung cho đọc danh sách và đánh dấu.
/// Việc loại lạ để trống tên, kể cả tên N2 đã đọc trong câu lệnh của hàng việc.
fn fill_titles(
    conn: &Connection,
    items: &mut [LibReviewItem],
    sources: &[&dyn ReviewTargetNames],
) -> Result<(), AppError> {
    let mut known = Vec::with_capacity(items.len());
    for item in items {
        if is_known_kind(&item.item_kind)? {
            known.push(item);
        } else {
            item.target_title.clear();
        }
    }
    for source in sources {
        let targets: Vec<_> = known
            .iter()
            .filter(|i| {
                i.target_kind.as_deref() == Some(source.kind()) && i.target_presence != "missing"
            })
            .filter_map(|i| Some((i.context_id, i.target_id?)))
            .collect();
        if targets.is_empty() {
            continue;
        }
        let Ok(names) = source.titles(conn, &targets) else {
            continue;
        };
        for item in &mut known {
            if item.target_kind.as_deref() == Some(source.kind())
                && let Some(id) = item.target_id
                && let Some(title) = names.get(&(item.context_id, id))
            {
                item.target_title.clone_from(title);
            }
        }
    }
    Ok(())
}

const VISIBLE: &str = " FROM review_queue q
 JOIN objects scope ON scope.object_id=q.scope_id AND scope.lifecycle='active' AND scope.presence='present' ";
const FIELDS: &str = "SELECT q.item_id,q.item_kind,q.source_part,q.state,q.scope_id,coalesce(s.title,''),q.context_id,q.target_id,q.target_kind,
 coalesce(t.title,v.title,c.title,d.title,''),coalesce(o.lifecycle,'missing'),q.payload,q.created_utc_ms,q.resolved_utc_ms";
const NAMES: &str = " LEFT JOIN stories s ON s.story_id=q.scope_id
 LEFT JOIN objects o ON o.object_id=q.target_id AND o.kind=q.target_kind AND o.presence='present' AND o.lifecycle!='purged_stub'
 LEFT JOIN stories t ON t.story_id=o.object_id AND o.kind='story'
 LEFT JOIN volumes v ON v.volume_id=o.object_id AND o.kind='volume'
 LEFT JOIN chapters c ON c.chapter_id=o.object_id AND o.kind='chapter'
 LEFT JOIN docs d ON d.doc_id=o.object_id AND o.kind='doc' ";
const FILTER: &str = " WHERE q.state=?1 AND (?2 IS NULL OR q.scope_id=?2) ";

fn row(r: &rusqlite::Row<'_>) -> rusqlite::Result<LibReviewItem> {
    let payload = r
        .get::<_, Option<String>>(11)?
        .map(|text| serde_json::from_str(&text))
        .transpose()
        .map_err(|e| {
            rusqlite::Error::FromSqlConversionFailure(11, rusqlite::types::Type::Text, Box::new(e))
        })?
        .unwrap_or_default();
    Ok(LibReviewItem {
        item_id: Uuid::from_bytes(r.get(0)?),
        item_kind: r.get(1)?,
        source_part: r.get(2)?,
        state: r.get(3)?,
        scope_id: Uuid::from_bytes(r.get(4)?),
        story_title: r.get(5)?,
        context_id: r.get::<_, Option<[u8; 16]>>(6)?.map(ContextId::from_bytes),
        target_id: r.get::<_, Option<[u8; 16]>>(7)?.map(Uuid::from_bytes),
        target_kind: r.get(8)?,
        target_title: r.get(9)?,
        target_presence: r.get(10)?,
        payload,
        created_utc_ms: r.get(12)?,
        resolved_utc_ms: r.get(13)?,
    })
}

/// Đọc một trang và đếm theo phạm vi trong một giao dịch. Bộ lọc sai trả input.invalid.
pub fn lib_review_list(
    vault: &Vault,
    req: LibReviewListReq,
    sources: &[&dyn ReviewTargetNames],
) -> Result<LibReviewListRes, AppError> {
    if !(1..=200).contains(&req.limit) {
        return Err(invalid_field("limit"));
    }
    if !matches!(req.state.as_str(), "open" | "done" | "dismissed" | "stale") {
        return Err(invalid_field("state"));
    }
    vault.read(DbFile::Workspace, |conn| {
        let scope = req.scope_id.map(Uuid::into_bytes);
        let counts = if req.after.is_none() {
            let sql = format!(
                "SELECT q.item_kind,count(*){VISIBLE}{FILTER}
                 GROUP BY q.item_kind ORDER BY q.item_kind"
            );
            conn.prepare(&sql)?
                .query_map(params![req.state, scope], |r| {
                    Ok(ReviewCount {
                        item_kind: r.get(0)?,
                        count: r.get(1)?,
                    })
                })?
                .collect::<Result<Vec<_>, _>>()?
        } else {
            Vec::new()
        };
        // Đọc dư một hàng để trang cuối vừa đủ limit không có con trỏ giả.
        let sql = format!(
            "{FIELDS}{VISIBLE}{NAMES}{FILTER}
             AND (?3 IS NULL OR q.item_kind IN (SELECT value FROM json_each(?3)))
             AND (?4 IS NULL OR q.created_utc_ms<?4 OR (q.created_utc_ms=?4 AND q.item_id>?5))
             ORDER BY q.created_utc_ms DESC,q.item_id LIMIT ?6"
        );
        let kinds = req
            .item_kinds
            .filter(|k| !k.is_empty())
            .map(|k| serde_json::json!(k).to_string());
        let mut items = conn
            .prepare(&sql)?
            .query_map(
                params![
                    req.state,
                    scope,
                    kinds,
                    req.after.as_ref().map(|a| a.created_utc_ms),
                    req.after.map(|a| a.item_id.into_bytes()),
                    req.limit + 1
                ],
                row,
            )?
            .collect::<Result<Vec<_>, _>>()?;
        let next = if items.len() > req.limit as usize {
            items.pop();
            items.last().map(|i| ReviewCursor {
                created_utc_ms: i.created_utc_ms,
                item_id: i.item_id,
            })
        } else {
            None
        };
        fill_titles(conn, &mut items, sources)?;
        Ok(LibReviewListRes {
            items,
            next,
            counts,
        })
    })
}

/// Chỉ đổi hàng việc. Gửi lại trúng đích giữ nguyên giờ, lệch nguồn trả conflict.stale,
/// chuyển sai trả input.invalid. Phạm vi ở Lưu trữ trả notfound.archived trước
/// khi so trạng thái. Thiếu việc hoặc phạm vi đã xóa trả notfound.object.
pub fn lib_review_resolve(
    vault: &Vault,
    req: LibReviewResolveReq,
    now: UtcMs,
    sources: &[&dyn ReviewTargetNames],
) -> Result<LibReviewResolveRes, AppError> {
    use rusqlite::OptionalExtension;
    vault.write(DbFile::Workspace, |tx| {
        // Danh sách ẩn phạm vi ở Lưu trữ, nhưng khi đánh dấu cần phân biệt với việc đã mất.
        let sql = format!(
            "{FIELDS},scope.lifecycle AS scope_lifecycle FROM review_queue q
             JOIN objects scope ON scope.object_id=q.scope_id AND scope.presence='present'
             {NAMES} WHERE q.item_id=?1"
        );
        let (mut item, lifecycle) = tx
            .query_row(&sql, [req.item_id.as_bytes()], |r| {
                Ok((row(r)?, r.get::<_, String>("scope_lifecycle")?))
            })
            .optional()?
            .ok_or_else(|| AppError::new("notfound.object"))?;
        match lifecycle.as_str() {
            "active" => {}
            "archived" => return Err(AppError::new("notfound.archived")),
            _ => return Err(AppError::new("notfound.object")),
        }
        // Lượt đầu có thể đã commit nhưng mất phản hồi. Kiểm đích trước trạng thái cũ.
        if item.state != req.state {
            if item.state != req.expected_state {
                return Err(AppError::new("conflict.stale"));
            }
            let resolved = match (item.state.as_str(), req.state.as_str()) {
                ("open", "done" | "dismissed") | ("stale", "done") => Some(now),
                ("done" | "dismissed", "open") | ("done", "stale") => None,
                _ => return Err(invalid_field("state")),
            };
            tx.execute(
                "UPDATE review_queue SET state=?1,resolved_utc_ms=?2 WHERE item_id=?3",
                params![req.state, resolved, req.item_id.as_bytes()],
            )?;
            item.state = req.state;
            item.resolved_utc_ms = resolved;
        }
        fill_titles(tx, std::slice::from_mut(&mut item), sources)?;
        Ok(LibReviewResolveRes { item })
    })
}
