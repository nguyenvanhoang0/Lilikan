//! Đọc mốc tiến độ và bản lưu mới nhất của mọi Chương trong một lượt.

use std::collections::HashMap;

use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use super::{
    ProgressRow, chapter::read_chapters, progress::context_progress,
    progress_commands::sort_for_display, storage::story_context,
};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ChapterId, ContextId, DocId, StoryId},
        language::same_language,
    },
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n4_versions::latest_main_saves,
    },
};

/// Truyện và nhánh cần đọc. Ngữ cảnh trống chọn nhánh chính.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibChapterStagesGetReq {
    pub story_id: StoryId,
    pub context_id: Option<ContextId>,
}

/// Loại Chương của Truyện và cách đánh số của loại.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ChapterKindRow {
    pub kind_id: String,
    pub name: String,
    pub counts_in_order: bool,
    /// Một trong `main_seq`, `own_seq`, `none`.
    pub numbering: String,
}

/// Mốc hiện hành của một Chương theo Doc chính. Chương không có Doc chính trống cả bốn trường
/// của Doc và `stages`. Bản chính vừa tạo, chưa viết gì, lấy bản lưu mà nó tách ra; bản chính còn trắng hoặc ở
/// Lưu trữ thì hai trường bản lưu trống.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ChapterStages {
    pub chapter_id: ChapterId,
    pub doc_id: Option<DocId>,
    pub language_tag: Option<String>,
    pub latest_revision_id: Option<Uuid>,
    pub latest_saved_utc_ms: Option<UtcMs>,
    /// Cùng nội dung và thứ tự với `lib_progress_get`.
    pub stages: Vec<ProgressRow>,
}

/// Loại Chương xếp theo `sort`, `kind_id`; Chương theo thứ tự kể của nhánh.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibChapterStagesGetRes {
    pub kinds: Vec<ChapterKindRow>,
    pub chapters: Vec<ChapterStages>,
}

/// Đọc trong một giao dịch, số câu SQL không theo số Chương. Danh sách Chương như
/// `lib_chapter_list`. Truyện hoặc nhánh sai trả cùng lỗi với lệnh đó.
pub fn story_chapter_stages(
    vault: &Vault,
    req: LibChapterStagesGetReq,
) -> Result<LibChapterStagesGetRes, AppError> {
    vault.read(DbFile::Workspace, |conn| read_story_stages(conn, req))
}

pub(super) fn read_story_stages(
    conn: &Connection,
    req: LibChapterStagesGetReq,
) -> Result<LibChapterStagesGetRes, AppError> {
    let context_id = story_context(conn, req.story_id, req.context_id)?;
    let languages = main_doc_languages(conn, context_id)?;
    let latest = latest_main_saves(conn, context_id)?;
    let mut stages: HashMap<ChapterId, Vec<_>> = HashMap::new();
    for row in context_progress(conn, context_id)? {
        stages.entry(row.chapter_id).or_default().push(row);
    }
    let chapters = read_chapters(conn, context_id)?
        .into_iter()
        .map(|chapter| {
            let language_tag = chapter.doc_id.and_then(|id| languages.get(&id).cloned());
            let write = chapter.doc_id.and_then(|id| latest.get(&id));
            let mut stages: Vec<_> = stages
                .remove(&chapter.chapter_id)
                .unwrap_or_default()
                .into_iter()
                .filter(|row| {
                    language_tag
                        .as_deref()
                        .is_some_and(|tag| same_language(&row.language_tag, tag))
                })
                .map(|row| row.progress)
                .collect();
            sort_for_display(&mut stages);
            ChapterStages {
                chapter_id: chapter.chapter_id,
                doc_id: chapter.doc_id,
                language_tag,
                latest_revision_id: write.map(|write| write.revision_id),
                latest_saved_utc_ms: write.map(|write| write.saved_utc_ms),
                stages,
            }
        })
        .collect();
    Ok(LibChapterStagesGetRes {
        kinds: read_kinds(conn, req.story_id)?,
        chapters,
    })
}

fn read_kinds(conn: &Connection, story_id: StoryId) -> Result<Vec<ChapterKindRow>, AppError> {
    let mut statement = conn.prepare(
        "SELECT kind_id, name, counts_in_order, numbering FROM chapter_kinds
         WHERE story_id = ?1 ORDER BY sort, kind_id",
    )?;
    Ok(statement
        .query_map([story_id.to_bytes()], |row| {
            Ok(ChapterKindRow {
                kind_id: row.get(0)?,
                name: row.get(1)?,
                counts_in_order: row.get(2)?,
                numbering: row.get(3)?,
            })
        })?
        .collect::<Result<_, _>>()?)
}

pub(super) fn main_doc_languages(
    conn: &Connection,
    context_id: ContextId,
) -> Result<HashMap<DocId, String>, AppError> {
    let mut statement = conn.prepare(
        "SELECT c.doc_id, d.language_tag FROM chapter_docs c JOIN docs d USING (doc_id)
         WHERE c.context_id = ?1 AND c.role_code = 'main'",
    )?;
    Ok(statement
        .query_map([context_id.to_bytes()], |row| {
            Ok((DocId::from_bytes(row.get(0)?), row.get(1)?))
        })?
        .collect::<Result<_, _>>()?)
}
