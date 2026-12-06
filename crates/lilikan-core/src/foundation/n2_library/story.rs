//! Ca dùng Truyện và phần Truyện trên Kệ Thư viện.

use rusqlite::{Connection, OptionalExtension, Row, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use super::{
    storage::{creation_recorded, story_context},
    volume::{Volume, read_volumes},
};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ContextId, OpId, StoryId},
    },
    foundation::n1_vault::{
        object_registry::create_object,
        storage::{DbFile, Vault},
    },
};

/// Lệnh tạo Truyện trống từ Kệ.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibStoryCreateReq {
    pub op_id: OpId,
}

/// Định danh Truyện đã tạo, giữ nguyên khi gửi lại.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibStoryCreateRes {
    pub story_id: StoryId,
}

/// Dữ liệu Truyện hiện trên Kệ và trong trang Truyện. Bìa trống dùng bìa mặc định.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Story {
    pub story_id: StoryId,
    pub title: String,
    pub description: Option<String>,
    pub cover_asset_id: Option<Uuid>,
    pub created_utc_ms: UtcMs,
    pub updated_utc_ms: UtcMs,
}

/// Truyện cần đọc.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibStoryGetReq {
    pub story_id: StoryId,
}

/// Trang Truyện, ngữ cảnh chính và các Quyển còn trong mạch.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibStoryGetRes {
    pub story: Story,
    pub context_id: ContextId,
    pub volumes: Vec<Volume>,
    pub chapter_count: i64,
}

/// Trang Kệ theo vị trí bắt đầu, giới hạn và phần tên cần lọc.
#[derive(Clone, Debug, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibShelfListReq {
    pub offset: Option<i64>,
    pub limit: Option<i64>,
    pub title_filter: Option<String>,
    pub sort: Option<ShelfSort>,
}

/// Cột sắp xếp Truyện trên Kệ, dùng thứ tự Kệ khi không truyền.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ShelfSort {
    Title,
    CreatedUtcMs,
}

/// Các Truyện trên trang Kệ.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibShelfListRes {
    pub stories: Vec<Story>,
}

/// Tạo Truyện, phạm vi, nhánh chính và loại Chương chính trong một giao dịch.
/// Giữ nguyên ID khi gửi lại. Trả `conflict.state` nếu ID lượt đã cấp cho loại khác.
pub fn lib_story_create(
    vault: &Vault,
    req: LibStoryCreateReq,
    now: UtcMs,
) -> Result<LibStoryCreateRes, AppError> {
    let story_id = StoryId(req.op_id.0);
    vault.write(DbFile::Workspace, |tx| {
        if !creation_recorded(tx, req.op_id, "story", story_id)? {
            create_object(tx, story_id.0, "story", Some(story_id.0), now)?;
            tx.execute(
                "INSERT INTO scopes (scope_id, scope_kind, created_utc_ms) VALUES (?1, 'story', ?2)",
                params![story_id.to_bytes(), now],
            )?;
            tx.execute(
                "INSERT INTO stories (story_id, title, created_utc_ms, updated_utc_ms)
                 VALUES (?1, '', ?2, ?2)",
                params![story_id.to_bytes(), now],
            )?;
            let context_id = ContextId::new();
            create_object(tx, context_id.0, "context", Some(story_id.0), now)?;
            tx.execute(
                "INSERT INTO contexts (context_id, scope_id, context_kind, created_utc_ms)
                 VALUES (?1, ?2, 'main', ?3)",
                params![context_id.to_bytes(), story_id.to_bytes(), now],
            )?;
            tx.execute(
                "INSERT INTO chapter_kinds (story_id, kind_id, name, builtin)
                 VALUES (?1, 'main', '', 1)",
                [story_id.to_bytes()],
            )?;
        }
        Ok(LibStoryCreateRes { story_id })
    })
}

/// Đọc Truyện và số Chương trong nhánh chính cùng một ảnh chụp của kho.
/// Trả `notfound.object` hoặc `notfound.archived` khi Truyện không mở được.
pub fn lib_story_get(vault: &Vault, req: LibStoryGetReq) -> Result<LibStoryGetRes, AppError> {
    vault.read(DbFile::Workspace, |conn| {
        let context_id = story_context(conn, req.story_id, None)?;
        let story = conn
            .query_row(
                &format!("{STORY_SELECT} WHERE s.story_id = ?1"),
                [req.story_id.to_bytes()],
                read_story,
            )
            .optional()?
            .ok_or_else(|| AppError::new("notfound.object"))?;
        let volumes = read_volumes(conn, req.story_id)?;
        let chapter_count = super::chapter::read_chapters(conn, context_id)?.len();
        let chapter_count = i64::try_from(chapter_count)
            .map_err(|_| AppError::new("db.integrity").with_detail("Chapter count overflow"))?;
        Ok(LibStoryGetRes {
            story,
            context_id,
            volumes,
            chapter_count,
        })
    })
}

/// Liệt kê Truyện đang hoạt động, với thứ tự ổn định giữa các trang.
/// Trả `input.invalid` nếu độ lệch hoặc giới hạn ngoài miền số nguyên IPC.
pub fn lib_shelf_list(vault: &Vault, req: LibShelfListReq) -> Result<LibShelfListRes, AppError> {
    // MHT-01: số nguyên phải biểu diễn chính xác ở cả hai phía IPC.
    const MAX_SAFE_INTEGER: i64 = (1 << f64::MANTISSA_DIGITS) - 1;
    let offset = req.offset.unwrap_or_default();
    let limit = req.limit.unwrap_or(MAX_SAFE_INTEGER);
    if !(0..=MAX_SAFE_INTEGER).contains(&offset) || !(0..=MAX_SAFE_INTEGER).contains(&limit) {
        return Err(AppError::new("input.invalid").with_detail("Invalid shelf offset or limit"));
    }
    vault.read(DbFile::Workspace, |conn| {
        shelf_page(conn, &req, offset, limit)
    })
}

const STORY_SELECT: &str =
    "SELECT s.story_id, s.title, s.description, s.cover_asset_id, s.created_utc_ms, s.updated_utc_ms
     FROM stories s";

fn shelf_page(
    conn: &Connection,
    req: &LibShelfListReq,
    offset: i64,
    limit: i64,
) -> Result<LibShelfListRes, AppError> {
    let order = match req.sort {
        None => "s.sort_key, s.created_utc_ms",
        Some(ShelfSort::Title) => "s.title, s.created_utc_ms",
        Some(ShelfSort::CreatedUtcMs) => "s.created_utc_ms DESC",
    };
    let mut stmt = conn.prepare(&format!(
        "{STORY_SELECT} JOIN objects o ON o.object_id = s.story_id
         WHERE o.lifecycle = 'active' AND o.presence = 'present'
           AND (?1 IS NULL OR instr(s.title, ?1) > 0)
         ORDER BY {order}, s.story_id LIMIT ?2 OFFSET ?3"
    ))?;
    let stories = stmt
        .query_map(params![req.title_filter, limit, offset], read_story)?
        .collect::<Result<_, _>>()?;
    Ok(LibShelfListRes { stories })
}

fn read_story(row: &Row<'_>) -> rusqlite::Result<Story> {
    Ok(Story {
        story_id: StoryId::from_bytes(row.get(0)?),
        title: row.get(1)?,
        description: row.get(2)?,
        cover_asset_id: row.get::<_, Option<[u8; 16]>>(3)?.map(Uuid::from_bytes),
        created_utc_ms: row.get(4)?,
        updated_utc_ms: row.get(5)?,
    })
}
