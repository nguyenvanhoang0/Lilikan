//! Hợp đồng IPC đọc mọi Chương và cảnh của Truyện theo thứ tự kể.
use std::collections::HashMap;

use rusqlite::{Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use super::super::{
    FirstChapter, context_scope, linear_enabled, not_found,
    reader::{Orders, narrative_rows},
    view::read_member_arcs,
};
use super::TlSceneOrigin;
use crate::{
    common::{
        error::AppError,
        id::{ChapterId, ContextId, StoryId, VolumeId},
    },
    contracts::timeline::v1::NarrativeUnitsRequest,
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n2_library::read_chapters,
    },
};

/// Yêu cầu đọc dãy kể của một Truyện.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlNarrativeListReq {
    /// ID Truyện, đọc ở ngữ cảnh chính.
    pub story_id: StoryId,
}

/// Dãy kể của Truyện, đọc ở một ảnh chụp.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlNarrativeListRes {
    /// Timeline đang bật ở Truyện. Khi tắt vẫn trả đủ Chương và cảnh.
    pub enabled: bool,
    /// Mọi Chương đang dùng theo thứ tự kể, kể cả Chương chưa chia cảnh.
    pub chapters: Vec<TlNarrativeChapter>,
    /// Cảnh chưa thuộc Chương nào: theo Quyển, rồi thứ tự dự kiến, Chưa phân bổ ở cuối.
    pub planned: Vec<TlNarrativePlannedScene>,
}

/// Chương trong dãy kể.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlNarrativeChapter {
    /// ID Chương.
    pub chapter_id: ChapterId,
    /// Loại Chương. Ngoại truyện có dãy số riêng nên có thể trùng số với Chương chính.
    pub kind_id: String,
    /// Số Chương, trống khi loại Chương không đánh số.
    pub number: Option<i64>,
    /// Tên Chương.
    pub title: String,
    /// Quyển chứa Chương, trống khi Chương nằm ngoài Quyển.
    pub volume_id: Option<VolumeId>,
    /// Cảnh có phần bản văn đầu tiên trong Chương, theo thứ tự kể.
    pub scenes: Vec<TlNarrativeScene>,
    /// Cảnh bắt đầu ở Chương khác mà còn phần ở Chương này: cảnh từ Chương trước đứng trước. Không đánh số,
    /// không tính là cảnh của Chương; Chương chỉ có danh sách này không phải «chưa chia cảnh».
    pub continued: Vec<TlNarrativeContinuedScene>,
}

/// Cảnh đã có bản văn trong Chương.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlNarrativeScene {
    /// ID cảnh.
    pub scene_id: Uuid,
    /// Số Chương, dấu chấm, thứ tự cảnh trong Chương. Chương không có số thì chỉ có thứ tự.
    pub number: String,
    /// Tiêu đề.
    pub title: String,
    /// Tóm tắt.
    pub summary: Option<String>,
    /// Mã loại cảnh.
    pub type_code: Option<String>,
    /// Các Arc chứa cảnh.
    pub arc_ids: Vec<Uuid>,
    /// Phần bản văn đầu tiên đã mất chỗ. Cảnh khi đó đứng cuối Chương.
    pub needs_reattach: bool,
}

/// Cảnh còn tiếp ở một Chương, không đánh số.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlNarrativeContinuedScene {
    /// ID cảnh.
    pub scene_id: Uuid,
    /// Tiêu đề.
    pub title: String,
    /// Tóm tắt.
    pub summary: Option<String>,
    /// Mã loại cảnh.
    pub type_code: Option<String>,
    /// Nơi có phần đầu.
    #[serde(flatten)]
    pub origin: TlSceneOrigin,
    /// Phần đầu tiên ở Chương này đã mất chỗ.
    pub needs_reattach: bool,
}

/// Cảnh chưa thuộc Chương nào, không đánh số.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlNarrativePlannedScene {
    /// ID cảnh.
    pub scene_id: Uuid,
    /// Tiêu đề.
    pub title: String,
    /// Quyển dự kiến, trống là Chưa phân bổ.
    pub volume_id: Option<VolumeId>,
    /// Tóm tắt.
    pub summary: Option<String>,
    /// Mã loại cảnh.
    pub type_code: Option<String>,
    /// Các Arc chứa cảnh.
    pub arc_ids: Vec<Uuid>,
}

/// Đọc dãy kể của Truyện, kể cả khi tính năng tắt. Không tạo Timeline.
/// Trả `notfound.*` khi Truyện thiếu hoặc đang Lưu trữ.
pub fn tl_narrative_list(
    vault: &Vault,
    req: TlNarrativeListReq,
) -> Result<TlNarrativeListRes, AppError> {
    vault.read(DbFile::Workspace, |conn| read_narrative(conn, req.story_id))
}

pub(in super::super) fn read_narrative(
    conn: &Connection,
    story: StoryId,
) -> Result<TlNarrativeListRes, AppError> {
    let context = conn
        .query_row(
            "SELECT context_id FROM contexts WHERE scope_id = ?1 AND context_kind = 'main'",
            [story.to_bytes()],
            |row| row.get(0).map(ContextId::from_bytes),
        )
        .optional()?
        .ok_or_else(not_found)?;
    let scope = context_scope(conn, context)?;
    // Đọc thẳng phép xếp chung, không qua cổng `narrative_units` vì cổng đó từ chối khi tắt.
    let rows = narrative_rows(
        conn,
        NarrativeUnitsRequest {
            context_id: context,
            from_chapter_id: None,
            to_chapter_id: None,
        },
    )?;
    let mut details: HashMap<_, _> = read_chapters(conn, context)?
        .into_iter()
        .map(|chapter| (chapter.chapter_id, chapter))
        .collect();
    let mut facts = read_scene_facts(conn, context)?;
    let mut continued = HashMap::<_, Vec<_>>::new();
    for &chapter_id in rows.chapters() {
        // Đọc trước khi lấy dần chi tiết, vì cảnh và Chương có phần đầu còn được ghi ở chỗ của chính nó.
        for found in rows.continued(conn, context, chapter_id, &mut Orders::new())? {
            let facts = facts.get(&found.scene).ok_or_else(broken)?;
            let first = found.first_chapter.and_then(|id| details.get(&id));
            continued
                .entry(chapter_id)
                .or_default()
                .push(TlNarrativeContinuedScene {
                    scene_id: found.scene,
                    title: facts.title.clone(),
                    summary: facts.summary.clone(),
                    type_code: facts.type_code.clone(),
                    origin: TlSceneOrigin {
                        first_chapter: first.map(|chapter| FirstChapter::from(chapter).into()),
                        follows: found.follows,
                    },
                    needs_reattach: found.lost,
                });
        }
    }
    let mut arcs = read_member_arcs(conn, context)?;
    let mut take = |scene: Uuid| {
        let facts = facts.remove(&scene).ok_or_else(broken)?;
        Ok::<_, AppError>((facts, arcs.remove(&scene).unwrap_or_default()))
    };

    let mut chapters = Vec::with_capacity(rows.chapters().len());
    for &chapter_id in rows.chapters() {
        let chapter = details.remove(&chapter_id).ok_or_else(broken)?;
        let mut scenes = Vec::new();
        // Doc chỉ thuộc một Chương nên thứ tự đoạn không cần giữ sang Chương sau.
        let placed = rows.placed(conn, context, chapter_id, &mut Orders::new())?;
        for (order, scene) in (1..).zip(placed) {
            let (facts, arc_ids) = take(scene.scene)?;
            scenes.push(TlNarrativeScene {
                scene_id: scene.scene,
                number: scene_number(chapter.chapter_no, order),
                title: facts.title,
                summary: facts.summary,
                type_code: facts.type_code,
                arc_ids,
                needs_reattach: scene.lost,
            });
        }
        chapters.push(TlNarrativeChapter {
            chapter_id,
            kind_id: chapter.kind_id,
            number: chapter.chapter_no,
            title: chapter.title,
            volume_id: chapter.volume_id,
            scenes,
            continued: continued.remove(&chapter_id).unwrap_or_default(),
        });
    }

    let mut planned = Vec::new();
    for scene_id in rows.tail() {
        let (facts, arc_ids) = take(scene_id)?;
        planned.push((
            facts.volume_rank,
            TlNarrativePlannedScene {
                scene_id,
                title: facts.title,
                volume_id: facts.volume_id,
                summary: facts.summary,
                type_code: facts.type_code,
                arc_ids,
            },
        ));
    }
    // Khóa dự kiến chỉ so được trong một nhóm. Phép xếp ổn định nên trong nhóm giữ thứ tự của mạch kể.
    planned.sort_by_key(|&(rank, _)| rank);
    Ok(TlNarrativeListRes {
        enabled: linear_enabled(conn, scope)?,
        chapters,
        planned: planned.into_iter().map(|(_, scene)| scene).collect(),
    })
}

fn scene_number(chapter: Option<i64>, order: usize) -> String {
    match chapter {
        Some(chapter) => format!("{chapter}.{order}"),
        None => order.to_string(),
    }
}

/// Mạch kể và chi tiết đọc cùng ảnh chụp, thiếu hàng nghĩa là kho hỏng.
fn broken() -> AppError {
    AppError::new("db.integrity")
}

struct SceneFacts {
    title: String,
    summary: Option<String>,
    type_code: Option<String>,
    volume_id: Option<VolumeId>,
    /// Thứ tự nhóm: các Quyển của Truyện, rồi Chưa phân bổ.
    volume_rank: i64,
}

fn read_scene_facts(
    conn: &Connection,
    context: ContextId,
) -> Result<HashMap<Uuid, SceneFacts>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT s.scene_id, s.title, s.summary, s.type_code, s.volume_id,
                dense_rank() OVER (ORDER BY s.volume_id IS NULL, v.sort_key, v.volume_id)
         FROM tl_scenes s LEFT JOIN volumes v ON v.volume_id = s.volume_id
         WHERE s.context_id = ?1",
    )?;
    Ok(stmt
        .query_map([context.to_bytes()], |row| {
            Ok((
                Uuid::from_bytes(row.get(0)?),
                SceneFacts {
                    title: row.get(1)?,
                    summary: row.get(2)?,
                    type_code: row.get(3)?,
                    volume_id: row.get::<_, Option<[u8; 16]>>(4)?.map(VolumeId::from_bytes),
                    volume_rank: row.get(5)?,
                },
            ))
        })?
        .collect::<Result<_, _>>()?)
}
