//! Hợp đồng IPC đọc vài cảnh cuối của Truyện, cho trang đọc của danh sách Timeline.
use std::collections::HashMap;

use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use super::{
    super::{
        context_scope, invalid, not_found,
        reader::{last_planned_scenes, last_written_scenes},
    },
    narrative_list::scene_number,
};
use crate::{
    common::{
        error::AppError,
        id::{ContextId, StoryId},
    },
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n2_library::read_chapters,
        n6_framework::configuration::ScopeTarget,
    },
};

/// Số cảnh nhiều nhất của một lượt đọc, theo Hợp đồng của P-C44.
const MAX_SCENES: u32 = 20;

/// Yêu cầu đọc các cảnh cuối của một Truyện.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlLastScenesReq {
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// ID Truyện.
    pub story_id: StoryId,
    /// Số cảnh cần đọc, từ 1 đến 20.
    pub limit: u32,
}

/// Các cảnh cuối, cảnh sau cùng ở cuối.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlLastScenesRes {
    /// Cảnh đã có bản văn theo thứ tự kể. Truyện chưa viết cảnh nào thì là cảnh dự kiến.
    pub scenes: Vec<TlLastScene>,
}

/// Một cảnh ở cuối Truyện.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TlLastScene {
    /// ID cảnh.
    pub scene_id: Uuid,
    /// Tiêu đề.
    pub title: String,
    /// Số «20.4» như `tl_narrative_list`, trống khi là cảnh dự kiến.
    pub number: Option<String>,
}

/// Đọc các cảnh cuối của Truyện, kể cả khi Timeline tắt: đúng phần cuối mà `tl_narrative_list` trả, không đọc
/// mọi cảnh.
/// Trả `input.invalid` khi `limit` ngoài khoảng 1 đến 20, `notfound.*` khi ngữ cảnh không thuộc Truyện hoặc
/// Truyện thiếu hay đang Lưu trữ.
pub fn tl_last_scenes(vault: &Vault, req: TlLastScenesReq) -> Result<TlLastScenesRes, AppError> {
    if !(1..=MAX_SCENES).contains(&req.limit) {
        return Err(invalid("limit"));
    }
    vault.read(DbFile::Workspace, |conn| {
        if context_scope(conn, req.context_id)? != ScopeTarget::Story(req.story_id) {
            return Err(not_found());
        }
        Ok(TlLastScenesRes {
            scenes: read_last_scenes(conn, req.context_id, req.limit)?,
        })
    })
}

fn read_last_scenes(
    conn: &Connection,
    context: ContextId,
    limit: u32,
) -> Result<Vec<TlLastScene>, AppError> {
    let limit = limit as usize;
    let last = last_written_scenes(conn, context, limit)?;
    if last.is_empty() {
        let planned = last_planned_scenes(conn, context, limit)?.into_iter();
        return Ok(planned
            .map(|(scene_id, title)| TlLastScene {
                scene_id,
                title,
                number: None,
            })
            .collect());
    }
    // Số Chương chỉ có một luật, ở N2, và tính trên cả Truyện; chưa có cảnh nào thì khỏi tính.
    let numbers: HashMap<_, _> = read_chapters(conn, context)?
        .into_iter()
        .map(|chapter| (chapter.chapter_id, chapter.chapter_no))
        .collect();
    let mut title =
        conn.prepare("SELECT title FROM tl_scenes WHERE context_id = ?1 AND scene_id = ?2")?;
    last.into_iter()
        .rev()
        .map(|(chapter, order, scene_id)| {
            let ids = [context.to_bytes(), scene_id.into_bytes()];
            Ok(TlLastScene {
                scene_id,
                title: title.query_row(ids, |row| row.get(0))?,
                number: Some(scene_number(
                    numbers.get(&chapter).copied().flatten(),
                    order,
                )),
            })
        })
        .collect()
}
