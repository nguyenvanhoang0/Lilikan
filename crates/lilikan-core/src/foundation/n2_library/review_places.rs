//! Chỗ của việc Cần xử lý: Chương, Quyển và bản ghi. Mô-đun đọc bảng của mình theo lô,
//! N2 ghép số, tên Chương và Quyển. Đọc lúc hỏi, không lưu vào việc, vì Chương còn dời.
use super::{chapter::read_chapters, review_commands::LibReviewItem};
use crate::common::{
    error::AppError,
    id::{ChapterId, ContextId, VolumeId},
};
use rusqlite::{Connection, Row, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use ts_rs::TS;
use uuid::Uuid;

/// Một việc đưa cho mô-đun. Bản ghi thật của nhiều loại nằm ở `payload` hay khóa chống trùng,
/// không ở đích.
pub struct ReviewItemRef {
    pub item_id: Uuid,
    pub scope_id: Uuid,
    pub context_id: Option<ContextId>,
    pub item_kind: String,
    pub dedupe_key: String,
    pub target_id: Option<Uuid>,
    pub payload: Value,
}

/// Chỗ mô-đun biết được. Có Chương thì N2 lấy Quyển của Chương, không dùng `volume_id`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReviewPlace {
    pub chapter_id: Option<ChapterId>,
    pub volume_id: Option<VolumeId>,
    /// Tên cảnh, tên thuộc tính tác giả tự đặt hoặc mã thuộc tính có sẵn.
    pub record_label: Option<String>,
    /// Mã lý do khi nó không nằm trong `payload`.
    pub reason_code: Option<String>,
}

/// Mỗi mô-đun trả chỗ của cả lô một lần, số câu SQL không theo số việc.
pub trait ReviewItemPlaces {
    /// Các loại việc mô-đun trả lời.
    fn kinds(&self) -> &[&str];
    /// Chỗ theo ID việc, việc không tính được thì vắng. N2 bỏ qua lỗi đọc của riêng một nguồn.
    fn places(
        &self,
        conn: &Connection,
        items: &[&ReviewItemRef],
    ) -> Result<HashMap<Uuid, ReviewPlace>, AppError>;
}

/// Chỗ của một cảnh, kể cả cảnh ở Lưu trữ.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScenePlace {
    pub title: String,
    /// Chương chứa phần bản văn đầu.
    pub chapter_id: Option<ChapterId>,
    pub volume_id: Option<VolumeId>,
    /// Cảnh còn dùng, chưa cắt.
    pub active: bool,
}
/// Cảnh theo ngữ cảnh và ID.
pub type ScenePlaces = HashMap<(ContextId, Uuid), ScenePlace>;

/// Bên giữ cảnh trả chỗ của cảnh cho việc của mô-đun khác, kể cả khi Timeline tắt.
pub trait ReviewScenePlaces {
    /// Đọc cả lô bằng một câu SQL.
    fn scene_places(
        &self,
        conn: &Connection,
        scenes: &[(ContextId, Uuid)],
    ) -> Result<ScenePlaces, AppError>;
}

/// Hàng của `targets(item, scope, ctx, id)` trong câu đọc theo lô.
pub(crate) type ReviewKey = (Uuid, Uuid, Option<ContextId>, Uuid);

/// Chạy một câu đọc trên cả lô. Lô đi qua một tham số nên không vướng giới hạn số tham số.
pub(crate) fn review_rows<T>(
    conn: &Connection,
    keys: impl IntoIterator<Item = ReviewKey>,
    query: &str,
    read: impl FnMut(&Row<'_>) -> rusqlite::Result<T>,
) -> Result<Vec<T>, AppError> {
    let hex = |id: Uuid| id.simple().to_string();
    let keys: Vec<_> = keys
        .into_iter()
        .map(|(item, scope, ctx, id)| (hex(item), hex(scope), ctx.map(|c| hex(c.0)), hex(id)))
        .collect();
    if keys.is_empty() {
        return Ok(vec![]);
    }
    let sql = format!(
        "WITH targets(item,scope,ctx,id) AS (
           SELECT unhex(value->>0),unhex(value->>1),unhex(value->>2),unhex(value->>3)
           FROM json_each(?1)) {query}"
    );
    Ok(conn
        .prepare(&sql)?
        .query_map([json!(keys).to_string()], read)?
        .collect::<Result<_, _>>()?)
}

/// Đọc cột ID có thể trống.
pub(crate) fn optional_id(row: &Row<'_>, column: usize) -> rusqlite::Result<Option<Uuid>> {
    Ok(row
        .get::<_, Option<[u8; 16]>>(column)?
        .map(Uuid::from_bytes))
}

/// Các Chương còn trong mạch kể, cùng điều kiện với danh sách Chương.
pub(crate) fn live_chapters(
    conn: &Connection,
    chapters: &HashSet<(ContextId, ChapterId)>,
) -> Result<HashSet<(ContextId, ChapterId)>, AppError> {
    let keys = chapters
        .iter()
        .map(|(ctx, chapter)| (chapter.0, chapter.0, Some(*ctx), chapter.0));
    Ok(review_rows(
        conn,
        keys,
        "SELECT t.ctx,t.id FROM targets t
         JOIN chapter_placements p ON p.context_id=t.ctx AND p.chapter_id=t.id
         JOIN chapters c ON c.chapter_id=p.chapter_id JOIN objects o ON o.object_id=c.chapter_id
         LEFT JOIN volumes v ON v.volume_id=p.volume_id
         LEFT JOIN objects vo ON vo.object_id=v.volume_id
         WHERE c.detached=0 AND o.lifecycle='active' AND o.presence='present'
           AND (p.volume_id IS NULL
                OR (v.detached=0 AND vo.lifecycle='active' AND vo.presence='present'))",
        |r| {
            Ok((
                ContextId::from_bytes(r.get(0)?),
                ChapterId::from_bytes(r.get(1)?),
            ))
        },
    )?
    .into_iter()
    .collect())
}

/// Lọc việc theo Quyển. Việc không tính được chỗ thì là ngoài Quyển.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum ReviewVolumeFilter {
    /// Việc thuộc đúng một Quyển.
    Volume { volume_id: VolumeId },
    /// Việc không thuộc Quyển nào.
    Outside,
}

struct ChapterRow {
    title: String,
    volume_id: Option<VolumeId>,
}
type Chapters = HashMap<(ContextId, ChapterId), ChapterRow>;

/// Chỗ của cả lô, Quyển đã lấy theo Chương hiện tại.
fn locate(
    conn: &Connection,
    items: &[ReviewItemRef],
    sources: &[&dyn ReviewItemPlaces],
) -> Result<(HashMap<Uuid, ReviewPlace>, Chapters), AppError> {
    let mut places = HashMap::new();
    for source in sources {
        let mine: Vec<_> = items
            .iter()
            .filter(|item| source.kinds().contains(&item.item_kind.as_str()))
            .collect();
        if !mine.is_empty()
            && let Ok(found) = source.places(conn, &mine)
        {
            places.extend(found);
        }
    }
    let keys = items.iter().filter_map(|item| {
        let chapter = places.get(&item.item_id)?.chapter_id?;
        Some((item.item_id, item.scope_id, item.context_id, chapter.0))
    });
    let chapters: Chapters = review_rows(
        conn,
        keys,
        "SELECT DISTINCT t.ctx,t.id,c.title,p.volume_id FROM targets t
         JOIN chapters c ON c.chapter_id=t.id
         LEFT JOIN chapter_placements p ON p.context_id=t.ctx AND p.chapter_id=t.id
         WHERE t.ctx IS NOT NULL",
        |r| {
            Ok((
                (
                    ContextId::from_bytes(r.get(0)?),
                    ChapterId::from_bytes(r.get(1)?),
                ),
                ChapterRow {
                    title: r.get(2)?,
                    volume_id: optional_id(r, 3)?.map(VolumeId),
                },
            ))
        },
    )?
    .into_iter()
    .collect();
    for item in items {
        if let Some(place) = places.get_mut(&item.item_id)
            && let (Some(ctx), Some(chapter)) = (item.context_id, place.chapter_id)
        {
            place.volume_id = chapters.get(&(ctx, chapter)).and_then(|c| c.volume_id);
        }
    }
    Ok((places, chapters))
}

/// Các việc qua bộ lọc Quyển, thành tham số JSON cho câu đếm và câu cắt trang.
pub(super) fn matching(
    conn: &Connection,
    items: &[ReviewItemRef],
    filter: ReviewVolumeFilter,
    sources: &[&dyn ReviewItemPlaces],
) -> Result<String, AppError> {
    let (places, _) = locate(conn, items, sources)?;
    let wanted = match filter {
        ReviewVolumeFilter::Volume { volume_id } => Some(volume_id),
        ReviewVolumeFilter::Outside => None,
    };
    let ids: Vec<_> = items
        .iter()
        .filter(|item| places.get(&item.item_id).and_then(|p| p.volume_id) == wanted)
        .map(|item| item.item_id.simple().to_string())
        .collect();
    Ok(json!(ids).to_string())
}

/// Điền Chương, Quyển, tên bản ghi và mã lý do cho các hàng sắp trả ra. Tên trống thì để trống.
pub(super) fn fill(
    conn: &Connection,
    items: &mut [LibReviewItem],
    dedupe_keys: Vec<String>,
    sources: &[&dyn ReviewItemPlaces],
) -> Result<(), AppError> {
    let refs: Vec<_> = items
        .iter()
        .zip(dedupe_keys)
        .map(|(item, dedupe_key)| ReviewItemRef {
            item_id: item.item_id,
            scope_id: item.scope_id,
            context_id: item.context_id,
            item_kind: item.item_kind.clone(),
            dedupe_key,
            target_id: item.target_id,
            payload: item.payload.clone(),
        })
        .collect();
    let (mut places, chapters) = locate(conn, &refs, sources)?;
    let mut numbers = HashMap::new();
    for ctx in chapters.keys().map(|(ctx, _)| *ctx).collect::<HashSet<_>>() {
        for chapter in read_chapters(conn, ctx)? {
            numbers.insert((ctx, chapter.chapter_id), chapter.chapter_no);
        }
    }
    let volumes: HashSet<_> = places.values().filter_map(|p| p.volume_id).collect();
    let volumes: HashMap<_, String> = review_rows(
        conn,
        volumes.into_iter().map(|v| (v.0, v.0, None, v.0)),
        "SELECT t.id,v.title FROM targets t JOIN volumes v ON v.volume_id=t.id",
        |r| Ok((VolumeId::from_bytes(r.get(0)?), r.get(1)?)),
    )?
    .into_iter()
    .collect();
    let named = |text: &String| (!text.trim().is_empty()).then(|| text.clone());
    for item in items {
        // Ba mô-đun ghi mã lý do vào `payload` của việc ở `review.rs`.
        let reason = ["missing", "orphan_code", "reason"]
            .iter()
            .find_map(|key| item.payload.get(key)?.as_str());
        item.reason_code = reason.map(str::to_owned);
        let Some(place) = places.remove(&item.item_id) else {
            continue;
        };
        if let (Some(ctx), Some(chapter)) = (item.context_id, place.chapter_id)
            && let Some(row) = chapters.get(&(ctx, chapter))
        {
            item.chapter_id = Some(chapter);
            item.chapter_number = numbers.get(&(ctx, chapter)).copied().flatten();
            item.chapter_title = named(&row.title);
        }
        item.volume_id = place.volume_id;
        item.volume_title = place.volume_id.and_then(|v| named(volumes.get(&v)?));
        item.record_label = place.record_label.as_ref().and_then(named);
        item.reason_code = item.reason_code.take().or(place.reason_code);
    }
    Ok(())
}

/// Các việc của một trạng thái, đủ thông tin để tính chỗ.
pub(super) fn candidates(
    conn: &Connection,
    source: &str,
    state: &str,
    scope: Option<[u8; 16]>,
) -> Result<Vec<ReviewItemRef>, AppError> {
    let sql = format!(
        "SELECT q.item_id,q.scope_id,q.context_id,q.item_kind,q.dedupe_key,q.target_id,q.payload
         {source}"
    );
    let rows = conn
        .prepare(&sql)?
        .query_map(params![state, scope], |r| {
            Ok((
                ReviewItemRef {
                    item_id: Uuid::from_bytes(r.get(0)?),
                    scope_id: Uuid::from_bytes(r.get(1)?),
                    context_id: optional_id(r, 2)?.map(ContextId),
                    item_kind: r.get(3)?,
                    dedupe_key: r.get(4)?,
                    target_id: optional_id(r, 5)?,
                    payload: Value::Null,
                },
                r.get::<_, Option<String>>(6)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    rows.into_iter()
        .map(|(item, payload)| {
            let payload = payload.map_or(Ok(Value::Null), |text| serde_json::from_str(&text));
            Ok(ReviewItemRef {
                payload: payload.map_err(|_| AppError::new("db.integrity"))?,
                ..item
            })
        })
        .collect()
}
