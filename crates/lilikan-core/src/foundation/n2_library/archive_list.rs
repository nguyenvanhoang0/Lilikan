//! N2 · Đọc danh sách Lưu trữ và tên mô-đun trong cùng ảnh chụp.
use super::{
    ReviewCount, ReviewTarget, ReviewTargetNames, ReviewTitles, drafts::prose_first_lines,
    numbering::main_offset_sql, update::invalid_field,
};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ChapterId, ContextId, StoryId, VolumeId},
    },
    foundation::n1_vault::storage::{DbFile, Vault},
};
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use ts_rs::TS;
use uuid::Uuid;

/// Mốc cuối trang, phân biệt cả những mục có cùng giờ.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ArchiveCursor {
    pub root_id: Uuid,
    pub item_order: i64,
    pub sort_key: String,
    pub archived_utc_ms: UtcMs,
    pub object_id: Uuid,
}
/// Lọc theo phạm vi và loại. Không truyền phạm vi để đọc cả kho. `story_id` đọc mọi mục bên trong một Truyện đang ở
/// Lưu trữ theo thứ tự kể, không đi cùng `scope_id`.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VaultArchiveListReq {
    pub scope_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub story_id: Option<StoryId>,
    pub item_kinds: Option<Vec<String>>,
    pub after: Option<ArchiveCursor>,
    pub limit: i64,
}
/// Quyển còn liên kết với Chương hoặc bản thảo.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ArchiveVolume {
    pub number: i64,
    pub volume_id: VolumeId,
    pub title: String,
    pub archived: bool,
}
/// Nội dung theo Chương, không tính thành hàng riêng.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ArchiveAttached {
    pub docs: i64,
    pub notes: i64,
    pub versions: i64,
}
/// Số Chương và số cảnh thuộc một Arc, kể cả thành viên đang ở Lưu trữ.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ArchiveMembers {
    pub chapters: i64,
    pub scenes: i64,
}
/// Chương mà mục từng nằm trong đó, tên có thể trống.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ArchiveChapter {
    pub chapter_id: ChapterId,
    /// Số hiện ở màn Lưu trữ. Loại Chương không đánh số thì trống.
    pub number: Option<i64>,
    pub title: String,
}
/// Điều phần giữ cảnh biết về một cảnh ở Lưu trữ. N2 tự đọc tên, số của Chương và Quyển.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ArchivedScene {
    pub summary: Option<String>,
    pub chapter_id: Option<ChapterId>,
    /// Quyển dự kiến, chỉ dùng khi cảnh chưa nằm trong Chương nào.
    pub volume_id: Option<VolumeId>,
    /// Tên Timeline độc lập chứa cảnh.
    pub timeline: Option<String>,
}
/// Mục đang Lưu trữ cùng gốc thực sự của lượt.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VaultArchiveItem {
    pub number: Option<i64>,
    pub object_id: Uuid,
    pub item_kind: String,
    pub title: String,
    pub scope_id: Uuid,
    pub story_id: Option<Uuid>,
    pub story_title: Option<String>,
    pub archived_utc_ms: UtcMs,
    pub root_id: Uuid,
    pub volume: Option<ArchiveVolume>,
    pub attached: Option<ArchiveAttached>,
    /// Dòng đầu của bản đang làm, chỉ có khi mục chưa có tên và đã có chữ.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub first_line: Option<String>,
    /// Chỉ có, và là `true`, khi cả Truyện chứa mục cũng đang ở Lưu trữ: phải khôi phục Truyện trước.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub story_archived: Option<bool>,
    /// Tóm tắt, chỉ có ở cảnh. Cảnh cũng có `volume` khi Quyển của nó còn dùng.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub summary: Option<String>,
    /// Chương chứa cảnh, chỉ có ở cảnh đã gắn bản văn.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub chapter: Option<ArchiveChapter>,
    /// `chapter` có đang ở Lưu trữ không. Có mặt cùng với `chapter`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub chapter_archived: Option<bool>,
    /// Tên Timeline, chỉ có ở cảnh của Timeline độc lập.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub timeline: Option<String>,
    /// Chỉ có ở Arc.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub members: Option<ArchiveMembers>,
}
/// Tổng trước khi lọc loại chỉ có ở trang đầu.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VaultArchiveListRes {
    pub items: Vec<VaultArchiveItem>,
    pub next: Option<ArchiveCursor>,
    pub counts: Vec<ReviewCount>,
}

// Truyện cũng là phạm vi của chính nó, nên hàng của Truyện đi cùng câu này. Mục đã cất riêng trong một Truyện nay
// cũng ở Lưu trữ vẫn phải có hàng (P-G31 ca 12), nên chỉ bỏ phạm vi đã xóa hẳn.
const SOURCE:&str=" FROM objects o JOIN archive_ops a ON a.op_id=o.archive_op_id
 JOIN objects scope ON scope.object_id=o.owner_scope_id AND scope.lifecycle<>'purged_stub' AND scope.presence='present'
 JOIN contexts ctx ON ctx.scope_id=scope.object_id AND ctx.context_kind IN ('main','library') ";
// Doc `body` là nội dung của ý tưởng hay hồ sơ đã có hàng riêng, không phải bản thảo.
const FILTER: &str =
    " WHERE o.lifecycle='archived' AND a.op_kind='archive' AND a.done_utc_ms IS NOT NULL
 AND (?1 IS NULL OR o.owner_scope_id=?1) AND o.kind IN (SELECT value FROM json_each(?2))
 AND NOT EXISTS (SELECT 1 FROM docs body WHERE body.doc_id=o.object_id AND body.doc_kind='body') ";
// Mọi mục bên trong Truyện `?1` đang ở Lưu trữ. Mục còn `active` đi theo lượt cất Truyện; mục cất riêng từ trước giữ
// lượt của nó, để màn phân biệt bằng `root_id`. Doc của Chương đọc qua Chương, hồ sơ đã gộp đọc qua hồ sơ giữ lại, nên
// không có hàng.
const STORY_SOURCE: &str = " FROM objects scope JOIN objects o ON o.owner_scope_id=scope.object_id
 JOIN archive_ops a ON a.op_id=coalesce(o.archive_op_id,scope.archive_op_id)
 JOIN contexts ctx ON ctx.scope_id=scope.object_id AND ctx.context_kind='main' ";
const STORY_FILTER: &str = " WHERE scope.object_id=?1 AND o.lifecycle<>'purged_stub' AND o.presence='present'
 AND o.kind IN (SELECT value FROM json_each(?2))
 AND NOT EXISTS (SELECT 1 FROM docs body WHERE body.doc_id=o.object_id AND body.doc_kind='body')
 AND NOT EXISTS (SELECT 1 FROM chapter_docs held WHERE held.context_id=ctx.context_id AND held.doc_id=o.object_id)
 AND NOT EXISTS (SELECT 1 FROM wiki_redirects gone WHERE gone.from_profile_id=o.object_id) ";
// Từng Quyển rồi Chương, bản thảo của nó, kế đến mục ngoài Quyển, sau cùng là mục của mô-đun theo `story_rank`.
// Khóa thứ tự chỉ gồm ký tự từ '!' nên dấu cách luôn đứng trước mọi khóa dài hơn.
const STORY_ORDER_FIELDS: &str = "coalesce(vn.num,cn.num),pn.num,
 CASE WHEN o.kind NOT IN ('volume','chapter','doc') THEN 1+(SELECT value FROM json_each(?9) WHERE key=o.kind)
      WHEN v.volume_id IS NULL AND p.volume_id IS NULL THEN 1 ELSE 0 END AS item_order,
 CASE WHEN o.kind NOT IN ('volume','chapter','doc') THEN printf('%020d',o.created_utc_ms)
      ELSE coalesce(v.sort_key,p.sort_key,'')||' '||coalesce(hex(coalesce(v.volume_id,p.volume_id)),'')||' '||
           CASE o.kind WHEN 'volume' THEN '0' WHEN 'chapter' THEN '1' ELSE '2' END||' '||
           coalesce(cp.sort_key,dp.sort_key,'') END AS position_key ";
const STORY_ARCHIVED: &str = "scope.lifecycle='archived' AND o.kind<>'story' ";
// Số của một mục là số nó mang nếu cả lượt của nó được khôi phục (P-E20): chính nó, cộng các vị trí đang dùng
// đứng trước, cộng các mục cùng lượt đứng trước. Mục cùng lượt không tính theo `visible` vì Quyển của chúng cũng
// đang ở Lưu trữ; lượt khác thì không đếm.
// Tính trên cả ngữ cảnh trước lọc loại và phân trang để số đổi theo thứ tự kể.
pub(crate) const NUMBERS: &str = concat!(
    "WITH volume_numbers AS (
 SELECT v.volume_id,1+count(*) FILTER (WHERE o.lifecycle='active' AND o.presence='present')
   OVER (PARTITION BY v.story_id ORDER BY v.sort_key,v.volume_id
         ROWS BETWEEN UNBOUNDED PRECEDING AND 1 PRECEDING) AS num
 FROM volumes v JOIN objects o ON o.object_id=v.volume_id WHERE v.detached=0
), placements AS (
 SELECT cp.context_id,c.story_id,c.chapter_id,cp.sort_key,c.kind_id,k.numbering,o.archive_op_id,
        o.lifecycle='archived' AND o.presence='present' AS stored,
        o.lifecycle='active' AND o.presence='present' AND
        (cp.volume_id IS NULL OR (v.detached=0 AND vo.lifecycle='active' AND vo.presence='present')) AS visible
 FROM chapter_placements cp JOIN chapters c USING(chapter_id)
 JOIN chapter_kinds k ON k.story_id=c.story_id AND k.kind_id=c.kind_id
 JOIN objects o ON o.object_id=c.chapter_id
 LEFT JOIN volumes v ON v.volume_id=cp.volume_id
 LEFT JOIN objects vo ON vo.object_id=v.volume_id
 WHERE c.detached=0
), chapter_numbers AS (
 SELECT context_id,chapter_id,CASE numbering
   WHEN 'main_seq' THEN 1+count(*) FILTER (WHERE visible AND numbering='main_seq') OVER story
                         +count(*) FILTER (WHERE stored AND numbering='main_seq') OVER batch
                         +",
    main_offset_sql!("placements.story_id"),
    "
   WHEN 'own_seq' THEN 1+count(*) FILTER (WHERE visible) OVER kind
                        +count(*) FILTER (WHERE stored) OVER batch_kind END AS num
 FROM placements
 WINDOW story AS (PARTITION BY context_id ORDER BY sort_key,chapter_id
                  ROWS BETWEEN UNBOUNDED PRECEDING AND 1 PRECEDING),
        kind AS (PARTITION BY context_id,kind_id ORDER BY sort_key,chapter_id
                 ROWS BETWEEN UNBOUNDED PRECEDING AND 1 PRECEDING),
        batch AS (PARTITION BY context_id,archive_op_id ORDER BY sort_key,chapter_id
                  ROWS BETWEEN UNBOUNDED PRECEDING AND 1 PRECEDING),
        batch_kind AS (PARTITION BY context_id,archive_op_id,kind_id ORDER BY sort_key,chapter_id
                       ROWS BETWEEN UNBOUNDED PRECEDING AND 1 PRECEDING)
)"
);
const FIELDS: &str = "SELECT o.object_id,o.kind,coalesce(v.title,c.title,d.title,CASE WHEN o.kind='story' THEN s.title END,''),
 o.owner_scope_id,s.story_id,s.title,a.done_utc_ms,a.root_object_id,
 p.volume_id,p.title,parent.lifecycle='archived',ctx.context_id";
// Ba số của ArchiveAttached, đúng thứ tự trường, cho hàng `o` ở ngữ cảnh `ctx`. Danh sách và phần xem trước
// (P-A83) ghép cùng đoạn này để số hỏi trước không lệch số hiện sau khi lưu trữ.
pub(super) const ATTACHED: &str = "CASE WHEN o.kind='chapter' THEN (SELECT count(*) FROM chapter_docs
   WHERE chapter_id=o.object_id AND context_id=ctx.context_id) END,
 CASE WHEN o.kind='chapter' THEN (SELECT count(*) FROM chapter_notes
   WHERE chapter_id=o.object_id AND context_id=ctx.context_id) END,
 CASE WHEN o.kind='chapter' THEN (SELECT count(*) FROM chapter_docs cd JOIN doc_versions dv USING(doc_id)
   JOIN objects dvo ON dvo.object_id=dv.version_id
   WHERE cd.chapter_id=o.object_id AND cd.context_id=ctx.context_id AND dvo.lifecycle<>'purged_stub') END";
const ORDER_FIELDS: &str = "coalesce(vn.num,cn.num),pn.num,
 CASE WHEN o.object_id=a.root_object_id THEN 0 WHEN o.kind='chapter' THEN 1 ELSE 2 END AS item_order,
 CASE WHEN o.object_id=a.root_object_id THEN '' ELSE coalesce(cp.sort_key,dp.sort_key,'') END AS position_key ";
const NAMES: &str = " LEFT JOIN stories s ON s.story_id=o.owner_scope_id
 LEFT JOIN volumes v ON v.volume_id=o.object_id AND o.kind='volume'
 LEFT JOIN chapters c ON c.chapter_id=o.object_id AND o.kind='chapter'
 LEFT JOIN docs d ON d.doc_id=o.object_id AND o.kind='doc'
 LEFT JOIN chapter_placements cp ON cp.chapter_id=c.chapter_id AND cp.context_id=ctx.context_id
 LEFT JOIN doc_placements dp ON dp.doc_id=d.doc_id AND dp.context_id=ctx.context_id
 LEFT JOIN volumes p ON p.volume_id=coalesce(cp.volume_id,dp.volume_id)
 LEFT JOIN objects parent ON parent.object_id=p.volume_id
 LEFT JOIN volume_numbers vn ON vn.volume_id=v.volume_id
 LEFT JOIN volume_numbers pn ON pn.volume_id=p.volume_id
 LEFT JOIN chapter_numbers cn ON cn.context_id=ctx.context_id AND cn.chapter_id=c.chapter_id ";

struct Entry {
    context: ContextId,
    item: VaultArchiveItem,
    item_order: i64,
    sort_key: String,
}

fn row(r: &rusqlite::Row<'_>) -> rusqlite::Result<Entry> {
    let item_kind: String = r.get(1)?;
    let volume = if let Some(id) = r.get::<_, Option<[u8; 16]>>(8)? {
        Some(ArchiveVolume {
            number: r.get(16)?,
            volume_id: VolumeId::from_bytes(id),
            title: r.get(9)?,
            archived: r.get(10)?,
        })
    } else {
        None
    };
    let attached = if item_kind == "chapter" {
        Some(ArchiveAttached {
            docs: r.get(12)?,
            notes: r.get(13)?,
            versions: r.get(14)?,
        })
    } else {
        None
    };
    Ok(Entry {
        context: ContextId::from_bytes(r.get(11)?),
        item_order: r.get(17)?,
        sort_key: r.get(18)?,
        item: VaultArchiveItem {
            number: r.get(15)?,
            object_id: Uuid::from_bytes(r.get(0)?),
            item_kind,
            title: r.get(2)?,
            scope_id: Uuid::from_bytes(r.get(3)?),
            story_id: r.get::<_, Option<[u8; 16]>>(4)?.map(Uuid::from_bytes),
            story_title: r.get(5)?,
            archived_utc_ms: r.get(6)?,
            root_id: Uuid::from_bytes(r.get(7)?),
            volume,
            attached,
            first_line: None,
            story_archived: r.get::<_, bool>(19)?.then_some(true),
            summary: None,
            chapter: None,
            chapter_archived: None,
            timeline: None,
            members: None,
        },
    })
}
type ScenePlaces = HashMap<
    ReviewTarget,
    (
        ArchivedScene,
        Option<(ArchiveChapter, bool)>,
        Option<ArchiveVolume>,
    ),
>;

/// Ghép tên, số của Chương và Quyển cho cả trang bằng hai câu SQL. Quyển đang ở Lưu trữ thì để trống: cảnh khôi phục
/// được mà không cần Quyển, còn màn hiểu Quyển ở Lưu trữ là phải hỏi khôi phục Quyển trước.
fn scene_places(
    db: &Connection,
    scenes: HashMap<ReviewTarget, ArchivedScene>,
) -> Result<ScenePlaces, AppError> {
    let wanted: Vec<_> = scenes
        .iter()
        .filter_map(|(key, scene)| Some((key.0?, scene.chapter_id?)))
        .collect();
    let chapters = archive_chapters(db, &wanted)?;
    let place = |key: &ReviewTarget, scene: &ArchivedScene| {
        let found = chapters.get(&(key.0?, scene.chapter_id?));
        found.map(|(chapter, archived, volume)| ((chapter.clone(), *archived), *volume))
    };
    let mut rows = HashMap::new();
    for (key, scene) in scenes {
        let (chapter, volume) = match place(&key, &scene) {
            Some((chapter, volume)) => (Some(chapter), volume),
            None => (None, scene.volume_id),
        };
        rows.insert(key, (scene, chapter, volume));
    }
    let ids: Vec<_> = rows
        .values()
        .filter_map(|(_, _, volume)| Some(volume.as_ref()?.0.simple().to_string()))
        .collect();
    let volumes = db
        .prepare(&format!(
            "{NUMBERS} SELECT v.volume_id,n.num,v.title FROM volumes v
             JOIN volume_numbers n USING(volume_id) JOIN objects o ON o.object_id=v.volume_id
             WHERE v.volume_id IN (SELECT unhex(value) FROM json_each(?1))
               AND o.lifecycle='active' AND o.presence='present'"
        ))?
        .query_map([serde_json::json!(ids).to_string()], |r| {
            let volume_id = VolumeId::from_bytes(r.get(0)?);
            Ok((volume_id, (r.get(1)?, r.get(2)?)))
        })?
        .collect::<Result<HashMap<VolumeId, (i64, String)>, _>>()?;
    Ok(rows
        .into_iter()
        .map(|(key, (scene, chapter, volume))| {
            let volume = volume.and_then(|volume_id| {
                let (number, title) = volumes.get(&volume_id)?.clone();
                Some(ArchiveVolume {
                    number,
                    volume_id,
                    title,
                    archived: false,
                })
            });
            (key, (scene, chapter, volume))
        })
        .collect())
}

type ArchiveChapters = HashMap<(ContextId, ChapterId), (ArchiveChapter, bool, Option<VolumeId>)>;

/// Tên, số, việc đang ở Lưu trữ và Quyển của các Chương trong đúng ngữ cảnh.
fn archive_chapters(
    db: &Connection,
    keys: &[(ContextId, ChapterId)],
) -> Result<ArchiveChapters, AppError> {
    let keys: Vec<_> = keys
        .iter()
        .map(|(context, chapter)| [context.0, chapter.0].map(|id| id.simple().to_string()))
        .collect();
    let rows = db
        .prepare(&format!(
            "{NUMBERS} SELECT DISTINCT n.context_id,n.chapter_id,n.num,c.title,o.lifecycle='archived',p.volume_id
             FROM json_each(?1) j
             JOIN chapter_numbers n ON n.context_id=unhex(j.value->>0) AND n.chapter_id=unhex(j.value->>1)
             JOIN chapter_placements p ON p.context_id=n.context_id AND p.chapter_id=n.chapter_id
             JOIN chapters c ON c.chapter_id=n.chapter_id JOIN objects o ON o.object_id=n.chapter_id"
        ))?
        .query_map([serde_json::json!(keys).to_string()], |r| {
            let chapter_id = ChapterId::from_bytes(r.get(1)?);
            let chapter = ArchiveChapter {
                chapter_id,
                number: r.get(2)?,
                title: r.get(3)?,
            };
            let volume = r.get::<_, Option<[u8; 16]>>(5)?.map(VolumeId::from_bytes);
            Ok((
                (ContextId::from_bytes(r.get(0)?), chapter_id),
                (chapter, r.get(4)?, volume),
            ))
        })?
        .collect::<Result<_, _>>()?;
    Ok(rows)
}
/// Chương này nếu đang ở Lưu trữ, để phần giữ mục con báo sau khi khôi phục mục đó.
pub(crate) fn archived_chapter(
    db: &Connection,
    context: ContextId,
    chapter: ChapterId,
) -> Result<Option<ArchiveChapter>, AppError> {
    let mut found = archive_chapters(db, &[(context, chapter)])?;
    Ok(found
        .remove(&(context, chapter))
        .and_then(|(chapter, archived, _)| archived.then_some(chapter)))
}
fn untitled_targets(rows: &[Entry], of_kind: impl Fn(&str) -> bool) -> Vec<ReviewTarget> {
    rows.iter()
        .filter(|e| of_kind(&e.item.item_kind) && e.item.title.trim().is_empty())
        .map(|e| (Some(e.context), e.item.object_id))
        .collect()
}
fn set_first_lines(rows: &mut [Entry], mut lines: ReviewTitles) {
    for e in rows {
        if let Some(line) = lines.remove(&(Some(e.context), e.item.object_id)) {
            e.item.first_line = Some(line);
        }
    }
}
/// Đọc tối đa 200 mục. Trả input.invalid khi giới hạn ngoài 1–200 hoặc gửi cả `story_id` lẫn `scope_id`,
/// `notfound.object` khi `story_id` không phải Truyện đang ở Lưu trữ.
pub fn vault_archive_list(
    v: &Vault,
    req: VaultArchiveListReq,
    sources: &[&dyn ReviewTargetNames],
) -> Result<VaultArchiveListRes, AppError> {
    if !(1..=200).contains(&req.limit) {
        return Err(invalid_field("limit"));
    }
    if req.story_id.is_some() && req.scope_id.is_some() {
        return Err(invalid_field("story_id"));
    }
    v.read(DbFile::Workspace, |db| read_page(db, req, sources))
}
fn require_archived_story(db: &Connection, story: StoryId) -> Result<(), AppError> {
    let archived: bool = db.query_row(
        "SELECT EXISTS(SELECT 1 FROM objects WHERE object_id=?1 AND kind='story'
           AND lifecycle='archived' AND presence='present')",
        [story.to_bytes()],
        |r| r.get(0),
    )?;
    if !archived {
        return Err(AppError::new("notfound.object"));
    }
    Ok(())
}
pub(super) fn read_page(
    db: &Connection,
    req: VaultArchiveListReq,
    sources: &[&dyn ReviewTargetNames],
) -> Result<VaultArchiveListRes, AppError> {
    if let Some(story) = req.story_id {
        require_archived_story(db, story)?;
    }
    let in_story = req.story_id.is_some();
    let scope = req
        .story_id
        .map(|story| story.0)
        .or(req.scope_id)
        .map(Uuid::into_bytes);
    let ranks: BTreeMap<_, _> = sources
        .iter()
        .filter_map(|s| Some((s.kind(), s.story_rank()?)))
        .collect();
    let (mut kinds, source, filter_rows, order_fields) = if in_story {
        let kinds = vec!["volume", "chapter", "doc"];
        (kinds, STORY_SOURCE, STORY_FILTER, STORY_ORDER_FIELDS)
    } else {
        let kinds = vec!["story", "volume", "chapter", "doc"];
        (kinds, SOURCE, FILTER, ORDER_FIELDS)
    };
    let of_modules = sources.iter().map(|s| s.kind());
    kinds.extend(of_modules.filter(|kind| !in_story || ranks.contains_key(kind)));
    let supported = serde_json::json!(kinds).to_string();
    let counts = if req.after.is_none() {
        db.prepare(&format!(
            "SELECT o.kind,count(*){source}{filter_rows} GROUP BY o.kind ORDER BY o.kind"
        ))?
        .query_map(params![scope, supported], |r| {
            Ok(ReviewCount {
                item_kind: r.get(0)?,
                count: r.get(1)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?
    } else {
        vec![]
    };
    let filter = req
        .item_kinds
        .filter(|k| !k.is_empty())
        .map(|k| serde_json::json!(k).to_string());
    let after_cursor = if in_story {
        "(item_order,position_key,object_id)>(?6,?7,?8) ORDER BY item_order,position_key,object_id"
    } else {
        "done_utc_ms<?4 OR
          (done_utc_ms=?4 AND (root_object_id,item_order,position_key,object_id)>(?5,?6,?7,?8))
         ORDER BY done_utc_ms DESC,root_object_id,item_order,position_key,object_id"
    };
    // Hai lượt cùng giờ được tách bằng ID gốc. Mọi khóa tăng dần sau giờ
    // phải xuất hiện ở cả điều kiện sang trang và ORDER BY.
    let sql = format!(
        "{NUMBERS}, entries AS ({FIELDS},{ATTACHED},{order_fields},{STORY_ARCHIVED}{source}{NAMES}{filter_rows}
         AND (?3 IS NULL OR o.kind IN (SELECT value FROM json_each(?3))))
         SELECT * FROM entries WHERE ?4 IS NULL OR {after_cursor} LIMIT ?10"
    );
    let after = req.after.as_ref();
    let mut rows = db
        .prepare(&sql)?
        .query_map(
            params![
                scope,
                supported,
                filter,
                after.map(|a| a.archived_utc_ms),
                after.map(|a| a.root_id.into_bytes()),
                after.map(|a| a.item_order),
                after.map(|a| &a.sort_key),
                after.map(|a| a.object_id.into_bytes()),
                serde_json::json!(ranks).to_string(),
                req.limit + 1
            ],
            row,
        )?
        .collect::<Result<Vec<_>, _>>()?;
    let next = if rows.len() > req.limit as usize {
        rows.pop();
        rows.last().map(|e| ArchiveCursor {
            archived_utc_ms: e.item.archived_utc_ms,
            root_id: e.item.root_id,
            item_order: e.item_order,
            sort_key: e.sort_key.clone(),
            object_id: e.item.object_id,
        })
    } else {
        None
    };
    for source in sources {
        let targets: Vec<_> = rows
            .iter()
            .filter(|e| e.item.item_kind == source.kind())
            .map(|e| (Some(e.context), e.item.object_id))
            .collect();
        if targets.is_empty() {
            continue;
        }
        // Mỗi phần đọc riêng: phần nào lỗi thì chỉ phần đó trống, hàng vẫn có.
        let mut names = source.titles(db, &targets).unwrap_or_default();
        let mut members = source.members(db, &targets).unwrap_or_default();
        let scenes = source.archived_scenes(db, &targets).unwrap_or_default();
        let mut places = if scenes.is_empty() {
            HashMap::new()
        } else {
            scene_places(db, scenes).unwrap_or_default()
        };
        for e in rows
            .iter_mut()
            .filter(|e| e.item.item_kind == source.kind())
        {
            let key = (Some(e.context), e.item.object_id);
            if let Some(title) = names.remove(&key) {
                e.item.title = title;
            }
            e.item.members = members.remove(&key);
            if let Some((scene, chapter, volume)) = places.remove(&key) {
                (e.item.summary, e.item.timeline) = (scene.summary, scene.timeline);
                (e.item.chapter, e.item.chapter_archived) = chapter.unzip();
                e.item.volume = volume;
            }
        }
        let untitled = untitled_targets(&rows, |kind| kind == source.kind());
        if !untitled.is_empty() {
            set_first_lines(
                &mut rows,
                source.first_lines(db, &untitled).unwrap_or_default(),
            );
        }
    }
    let untitled = untitled_targets(&rows, |kind| matches!(kind, "chapter" | "doc"));
    if !untitled.is_empty() {
        set_first_lines(
            &mut rows,
            prose_first_lines(db, &untitled).unwrap_or_default(),
        );
    }
    Ok(VaultArchiveListRes {
        items: rows.into_iter().map(|e| e.item).collect(),
        next,
        counts,
    })
}
