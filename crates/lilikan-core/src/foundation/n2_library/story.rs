//! Ca dùng Truyện và phần Truyện trên Kệ Thư viện.

use std::{collections::HashMap, sync::OnceLock};

use rusqlite::{Connection, OptionalExtension, Row, Transaction, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use super::{
    empty_items::empty_story,
    numbering::chapter_no_sql,
    storage::{creation_recorded, ensure_library_scope, story_context},
    structure::publish_creation,
    volume::{Volume, read_volumes},
};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ChapterId, ContextId, LibraryId, OpId, StoryId},
    },
    contracts::templates::TemplateHook,
    foundation::{
        n1_vault::{
            object_registry::create_object,
            storage::{DbFile, Vault},
        },
        n5_search::fold_accents,
        n6_framework::configuration::{
            receive_story_defaults, refresh_story_defaults, translate_templates,
        },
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
    pub reused: bool,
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
/// V0 chưa có nguồn thể loại và số chữ theo bản chính nên hai trường đó luôn rỗng.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibStoryGetRes {
    pub story: Story,
    pub context_id: ContextId,
    pub volumes: Vec<Volume>,
    pub chapter_count: i64,
    pub genre: Option<String>,
    pub word_count: Option<i64>,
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
    TitleAsc,
    TitleDesc,
    CreatedUtcMs,
    /// Lần sửa cuối (`last_edited`), mới nhất trước; Truyện chưa viết đứng sau mọi Truyện đã viết.
    EditedUtcMs,
}

/// Các Truyện trên trang Kệ.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibShelfListRes {
    pub stories: Vec<ShelfStory>,
    pub total_stories: i64,
    pub library_context_id: Option<ContextId>,
    pub library_id: Option<LibraryId>,
}

/// Truyện trên Kệ, kèm số liệu của thẻ.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ShelfStory {
    #[serde(flatten)]
    pub story: Story,
    /// Mạch chính của Truyện, cùng giá trị với `lib_story_get`, để Tìm kiếm chọn phạm vi không phải đọc từng Truyện.
    pub context_id: ContextId,
    /// Số Quyển còn trong mạch.
    pub volume_count: i64,
    /// Số Chương còn trong mạch chính, như danh sách Chương của Truyện.
    pub chapter_count: i64,
    pub last_edited: ShelfEdit,
}

/// Lần sửa cuối của Truyện: lần ghi nội dung mới nhất của các Doc đang dùng, trừ loại `body`.
/// Chưa ghi lần nào thì là `updated_utc_ms` của Truyện.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ShelfEdit {
    pub utc_ms: UtcMs,
    /// Chương vừa sửa, trống khi vừa sửa bản thảo hoặc chưa viết gì.
    pub chapter: Option<ShelfChapter>,
}

/// Chương ghi trên thẻ ở Kệ.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ShelfChapter {
    /// Số Chương như `lib_chapter_list`, trống khi loại Chương không đánh số.
    pub chapter_no: Option<i64>,
    pub title: String,
}

/// Mở lại Truyện còn trống, hoặc tạo Truyện và chụp mặc định Thư viện trong một giao dịch.
/// Giữ nguyên ID khi gửi lại. Trả `conflict.state` nếu ID lượt đã cấp cho loại khác.
pub fn lib_story_create(
    vault: &Vault,
    req: LibStoryCreateReq,
    now: UtcMs,
) -> Result<LibStoryCreateRes, AppError> {
    lib_story_create_with_hooks(vault, req, now, &[])
}

/// Như [`lib_story_create`]. Mở lại Truyện trống thì `hooks` đưa mẫu còn nguyên về ngôn ngữ giao diện lúc này,
/// cùng giao dịch (P-U06).
pub fn lib_story_create_with_hooks(
    vault: &Vault,
    req: LibStoryCreateReq,
    now: UtcMs,
    hooks: &[&dyn TemplateHook],
) -> Result<LibStoryCreateRes, AppError> {
    let story_id = StoryId(req.op_id.0);
    vault.write(DbFile::Workspace, |tx| {
        if creation_recorded(tx, req.op_id, "story", story_id)? {
            return Ok(LibStoryCreateRes {
                story_id,
                reused: false,
            });
        }
        if let Some(story_id) = empty_story(tx)? {
            refresh_story_defaults(tx, story_id, now)?;
            translate_templates(tx, story_id.0, hooks)?;
            return Ok(LibStoryCreateRes {
                story_id,
                reused: true,
            });
        }
        create_new_story(tx, req.op_id, now)
    })
}

pub(super) fn create_new_story(
    tx: &Transaction<'_>,
    op_id: OpId,
    now: UtcMs,
) -> Result<LibStoryCreateRes, AppError> {
    let story_id = StoryId(op_id.0);
    ensure_library_scope(tx, now)?;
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
    publish_creation(tx, op_id, story_id, context_id, "story", now)?;
    receive_story_defaults(tx, story_id, now)?;
    Ok(LibStoryCreateRes {
        story_id,
        reused: false,
    })
}

// Dữ liệu của các bộ thử khác có thể cần nhiều mục trắng như kho trước P-A29.
#[cfg(test)]
pub(in crate::foundation) fn create_story_fixture(
    vault: &Vault,
    req: LibStoryCreateReq,
    now: UtcMs,
) -> Result<LibStoryCreateRes, AppError> {
    vault.write(DbFile::Workspace, |tx| create_new_story(tx, req.op_id, now))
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
            genre: None,
            word_count: None,
        })
    })
}

/// Liệt kê Truyện đang hoạt động, với thứ tự ổn định giữa các trang.
/// Trả `input.invalid` nếu độ lệch hoặc giới hạn ngoài miền số nguyên IPC.
pub fn lib_shelf_list(vault: &Vault, req: LibShelfListReq) -> Result<LibShelfListRes, AppError> {
    // MHT-01: số nguyên phải biểu diễn chính xác ở cả hai phía IPC.
    const MAX_SAFE_INTEGER: i64 = (1 << f64::MANTISSA_DIGITS) - 1;
    let offset = req.offset.unwrap_or_default();
    let limit = match req.limit {
        Some(limit) => limit,
        None => default_shelf_page_size()?,
    };
    if !(0..=MAX_SAFE_INTEGER).contains(&offset) || !(0..=MAX_SAFE_INTEGER).contains(&limit) {
        return Err(AppError::new("input.invalid").with_detail("Invalid shelf offset or limit"));
    }
    vault.read(DbFile::Workspace, |conn| {
        shelf_page(conn, &req, offset, limit)
    })
}

pub(super) const STORY_SELECT: &str =
    "SELECT s.story_id, s.title, s.description, s.cover_asset_id, s.created_utc_ms, s.updated_utc_ms
     FROM stories s";

pub(super) fn default_shelf_page_size() -> Result<i64, AppError> {
    const CATALOG: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/sqlite/danh_muc_ma.toml"
    ));
    static PAGE_SIZE: OnceLock<Result<i64, AppError>> = OnceLock::new();
    PAGE_SIZE
        .get_or_init(|| {
            let catalog: toml::Table = toml::from_str(CATALOG)
                .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?;
            catalog
                .get("setting")
                .and_then(|value| value.get("local"))
                .and_then(|value| value.get("lib.page_size"))
                .and_then(|value| value.get("mac_dinh"))
                .and_then(toml::Value::as_integer)
                .filter(|size| *size > 0)
                .ok_or_else(|| {
                    AppError::new("internal.bug").with_detail("Invalid lib.page_size default")
                })
        })
        .clone()
}

pub(super) fn shelf_page(
    conn: &Connection,
    req: &LibShelfListReq,
    offset: i64,
    limit: i64,
) -> Result<LibShelfListRes, AppError> {
    let mut stmt = conn.prepare(&format!(
        "{STORY_SELECT} JOIN objects o ON o.object_id = s.story_id
         WHERE o.lifecycle = 'active' AND o.presence = 'present'
         ORDER BY s.sort_key, s.created_utc_ms, s.story_id"
    ))?;
    let query = normalize_shelf_title(req.title_filter.as_deref().unwrap_or_default().trim());
    // Gõ không dấu thì so bỏ dấu; gõ có dấu thì giữ dấu để thu hẹp kết quả.
    let unaccented = fold_accents(&query) == query;
    let mut stories = Vec::new();
    for story in stmt.query_map([], read_story)? {
        let story = story?;
        if query.is_empty()
            || normalize_shelf_title(&story.title).contains(&query)
            || (unaccented && fold_accents(&story.title).contains(&query))
        {
            stories.push(story);
        }
    }
    match req.sort {
        Some(ShelfSort::Title | ShelfSort::TitleAsc) => {
            stories.sort_by_cached_key(|story| title_sort_key(&story.title));
        }
        Some(ShelfSort::TitleDesc) => {
            stories.sort_by_cached_key(|story| std::cmp::Reverse(title_sort_key(&story.title)));
        }
        Some(ShelfSort::CreatedUtcMs) => {
            stories.sort_by_key(|story| (std::cmp::Reverse(story.created_utc_ms), story.story_id));
        }
        Some(ShelfSort::EditedUtcMs) | None => {}
    }
    let total_stories = i64::try_from(stories.len())
        .map_err(|_| AppError::new("db.integrity").with_detail("Story count overflow"))?;
    let cut = |stories: Vec<Story>| -> Vec<Story> {
        stories
            .into_iter()
            .skip(usize::try_from(offset).unwrap_or(usize::MAX))
            .take(usize::try_from(limit).unwrap_or(usize::MAX))
            .collect()
    };
    // Sắp theo lần sửa cần mốc của mọi Truyện khớp tên; thứ tự khác chỉ cần của trang.
    let (stories, edits) = if matches!(req.sort, Some(ShelfSort::EditedUtcMs)) {
        let edits = read_last_edits(conn, &stories)?;
        stories.sort_by_key(|story| {
            let edit = edits.get(&story.story_id);
            let edited = edit.map_or(story.updated_utc_ms, |edit| edit.utc_ms);
            // Truyện chưa viết đứng sau mọi Truyện đã viết, kể cả khi vừa đổi tên hay bìa.
            (edit.is_none(), std::cmp::Reverse(edited), story.story_id)
        });
        (cut(stories), edits)
    } else {
        let stories = cut(stories);
        let edits = read_last_edits(conn, &stories)?;
        (stories, edits)
    };
    let stories = shelf_cards(conn, stories, &edits)?;
    // Kho cũ chưa có phạm vi Thư viện trả rỗng như các phép đọc theo scope.
    let (library_context_id, library_id) = conn
        .query_row(
            "SELECT context_id, scope_id FROM contexts WHERE context_kind = 'library'",
            [],
            |row| {
                Ok((
                    ContextId::from_bytes(row.get(0)?),
                    LibraryId::from_bytes(row.get(1)?),
                ))
            },
        )
        .optional()?
        .map_or((None, None), |(context_id, library_id)| {
            (Some(context_id), Some(library_id))
        });
    Ok(LibShelfListRes {
        stories,
        total_stories,
        library_context_id,
        library_id,
    })
}

struct LastEdit {
    utc_ms: UtcMs,
    chapter_id: Option<ChapterId>,
}

fn json_ids(ids: impl Iterator<Item = Uuid>) -> String {
    let ids: Vec<_> = ids.map(|id| id.simple().to_string()).collect();
    serde_json::json!(ids).to_string()
}

fn story_ids(stories: &[Story]) -> String {
    json_ids(stories.iter().map(|story| story.story_id.0))
}

/// Doc vừa ghi nội dung sau cùng của mỗi Truyện. Truyện chưa ghi lần nào thì không có trong kết quả.
fn read_last_edits(
    conn: &Connection,
    stories: &[Story],
) -> Result<HashMap<StoryId, LastEdit>, AppError> {
    // `CROSS JOIN` giữ thứ tự nối đi từ Truyện, như `SHELF_CHAPTERS`.
    // Mọi nhánh còn dùng đều là sửa Truyện; Chương của Doc lấy theo mạch chính, nơi Kệ đếm Chương.
    let mut stmt = conn.prepare(
        "SELECT story_id, edited, chapter_id FROM (
           SELECT main.scope_id AS story_id, h.last_content_write_utc_ms AS edited, cd.chapter_id,
                  ROW_NUMBER() OVER (
                    PARTITION BY main.scope_id
                    ORDER BY h.last_content_write_utc_ms DESC, cd.chapter_id IS NULL,
                             COALESCE(cd.chapter_id, h.doc_id)
                  ) AS place
           FROM contexts main
           CROSS JOIN contexts c ON c.scope_id = main.scope_id
           CROSS JOIN objects co ON co.object_id = c.context_id
             AND co.lifecycle = 'active' AND co.presence = 'present'
           CROSS JOIN doc_heads h ON h.context_id = c.context_id
           CROSS JOIN docs d ON d.doc_id = h.doc_id AND d.doc_kind <> 'body'
           CROSS JOIN objects o ON o.object_id = h.doc_id
             AND o.lifecycle = 'active' AND o.presence = 'present'
           LEFT JOIN chapter_docs cd ON cd.context_id = main.context_id AND cd.doc_id = h.doc_id
           LEFT JOIN chapters ch ON ch.chapter_id = cd.chapter_id
           LEFT JOIN objects cho ON cho.object_id = cd.chapter_id
           LEFT JOIN chapter_placements p
             ON p.context_id = cd.context_id AND p.chapter_id = cd.chapter_id
           LEFT JOIN doc_placements dp ON dp.context_id = h.context_id AND dp.doc_id = h.doc_id
           LEFT JOIN volumes v ON v.volume_id = COALESCE(p.volume_id, dp.volume_id)
           LEFT JOIN objects vo ON vo.object_id = v.volume_id
           WHERE main.context_kind = 'main'
             AND main.scope_id IN (SELECT unhex(value) FROM json_each(?1))
             AND h.last_content_write_utc_ms IS NOT NULL
             AND (cd.chapter_id IS NULL
                  OR (ch.detached = 0 AND cho.lifecycle = 'active' AND cho.presence = 'present'))
             AND (v.volume_id IS NULL
                  OR (v.detached = 0 AND vo.lifecycle = 'active' AND vo.presence = 'present'))
         ) WHERE place = 1",
    )?;
    Ok(stmt
        .query_map([story_ids(stories)], |row| {
            Ok((
                StoryId::from_bytes(row.get(0)?),
                LastEdit {
                    utc_ms: row.get(1)?,
                    chapter_id: row
                        .get::<_, Option<[u8; 16]>>(2)?
                        .map(ChapterId::from_bytes),
                },
            ))
        })?
        .collect::<Result<_, _>>()?)
}

/// Gắn số liệu của thẻ vào các Truyện của trang, với số câu SQL không theo số Truyện.
fn shelf_cards(
    conn: &Connection,
    stories: Vec<Story>,
    edits: &HashMap<StoryId, LastEdit>,
) -> Result<Vec<ShelfStory>, AppError> {
    let ids = story_ids(&stories);
    let count = |sql: &str| -> Result<HashMap<StoryId, i64>, AppError> {
        Ok(conn
            .prepare(sql)?
            .query_map([&ids], |row| {
                Ok((StoryId::from_bytes(row.get(0)?), row.get(1)?))
            })?
            .collect::<Result<_, _>>()?)
    };
    let contexts: HashMap<StoryId, ContextId> = conn
        .prepare(
            "SELECT scope_id, context_id FROM contexts
             WHERE context_kind = 'main'
               AND scope_id IN (SELECT unhex(value) FROM json_each(?1))",
        )?
        .query_map([&ids], |row| {
            Ok((
                StoryId::from_bytes(row.get(0)?),
                ContextId::from_bytes(row.get(1)?),
            ))
        })?
        .collect::<Result<_, _>>()?;
    let volumes = count(
        "SELECT v.story_id, COUNT(*) FROM volumes v JOIN objects o ON o.object_id = v.volume_id
         WHERE v.story_id IN (SELECT unhex(value) FROM json_each(?1))
           AND v.detached = 0 AND o.lifecycle = 'active' AND o.presence = 'present'
         GROUP BY v.story_id",
    )?;
    let chapters = count(&format!(
        "SELECT p.story_id, COUNT(*) {SHELF_CHAPTERS} GROUP BY p.story_id"
    ))?;
    let edited = json_ids(
        stories
            .iter()
            .filter_map(|story| edits.get(&story.story_id)?.chapter_id)
            .map(|id| id.0),
    );
    // Số đếm trên cả Truyện như `read_chapters`, rồi mới lọc Chương cần ghi.
    let named: HashMap<ChapterId, ShelfChapter> = conn
        .prepare(&format!(
            "SELECT chapter_id, chapter_no, title FROM (
               SELECT c.chapter_id, c.title,
                      {chapter_no} AS chapter_no
               {SHELF_CHAPTERS}
               WINDOW story AS (PARTITION BY p.context_id ORDER BY p.sort_key, c.chapter_id),
                      kind AS (PARTITION BY p.context_id, c.kind_id ORDER BY p.sort_key, c.chapter_id)
             ) WHERE chapter_id IN (SELECT unhex(value) FROM json_each(?2))",
            chapter_no = chapter_no_sql!("c.story_id")
        ))?
        .query_map([&ids, &edited], |row| {
            Ok((
                ChapterId::from_bytes(row.get(0)?),
                ShelfChapter {
                    chapter_no: row.get(1)?,
                    title: row.get(2)?,
                },
            ))
        })?
        .collect::<Result<_, _>>()?;
    stories
        .into_iter()
        .map(|story| {
            let edit = edits.get(&story.story_id);
            let context_id = contexts.get(&story.story_id).copied().ok_or_else(|| {
                AppError::new("db.integrity").with_detail("Story has no main context")
            })?;
            Ok(ShelfStory {
                context_id,
                volume_count: volumes.get(&story.story_id).copied().unwrap_or_default(),
                chapter_count: chapters.get(&story.story_id).copied().unwrap_or_default(),
                last_edited: ShelfEdit {
                    utc_ms: edit.map_or(story.updated_utc_ms, |edit| edit.utc_ms),
                    chapter: edit.and_then(|edit| named.get(&edit.chapter_id?)).cloned(),
                },
                story,
            })
        })
        .collect()
}

/// Chương còn trong mạch chính của các Truyện ở `?1`, cùng điều kiện với `read_chapters`.
/// `CROSS JOIN` giữ thứ tự nối đi từ Truyện: để SQLite tự chọn thì nó quét mọi đối tượng của kho.
const SHELF_CHAPTERS: &str = "FROM contexts main
     CROSS JOIN chapter_placements p ON p.context_id = main.context_id
     CROSS JOIN chapters c ON c.chapter_id = p.chapter_id
     CROSS JOIN chapter_kinds k ON k.story_id = c.story_id AND k.kind_id = c.kind_id
     CROSS JOIN objects o ON o.object_id = c.chapter_id
     LEFT JOIN volumes v ON v.volume_id = p.volume_id
     LEFT JOIN objects vo ON vo.object_id = v.volume_id
     WHERE main.context_kind = 'main'
       AND main.scope_id IN (SELECT unhex(value) FROM json_each(?1))
       AND c.detached = 0 AND o.lifecycle = 'active' AND o.presence = 'present'
       AND (p.volume_id IS NULL OR (v.detached = 0 AND vo.lifecycle = 'active' AND vo.presence = 'present'))";

// Theo thứ tự dấu tiếng Việt: ngang, huyền, hỏi, ngã, sắc, nặng.
const VOWEL_TONES: [(char, &str); 12] = [
    ('a', "aàảãáạ"),
    ('ă', "ăằẳẵắặ"),
    ('â', "âầẩẫấậ"),
    ('e', "eèẻẽéẹ"),
    ('ê', "êềểễếệ"),
    ('i', "iìỉĩíị"),
    ('o', "oòỏõóọ"),
    ('ô', "ôồổỗốộ"),
    ('ơ', "ơờởỡớợ"),
    ('u', "uùủũúụ"),
    ('ư', "ưừửữứự"),
    ('y', "yỳỷỹýỵ"),
];
const TONE_MARKS: [char; 5] = ['\u{0300}', '\u{0309}', '\u{0303}', '\u{0301}', '\u{0323}'];

fn vowel_tone(letter: char) -> Option<(char, usize)> {
    VOWEL_TONES.iter().find_map(|(vowel, tones)| {
        tones
            .chars()
            .position(|candidate| candidate == letter)
            .map(|tone| (*vowel, tone))
    })
}

// Ghép dấu của nguyên âm tiếng Việt, giữ nguyên những dấu nằm ngoài tổ hợp hợp lệ.
fn normalize_shelf_title(title: &str) -> String {
    let lowercase = title.to_lowercase();
    let mut letters = lowercase.chars().peekable();
    let mut normalized = String::new();
    while let Some(letter) = letters.next() {
        let Some((mut vowel, mut tone)) = vowel_tone(letter) else {
            normalized.push(letter);
            continue;
        };
        while let Some(&mark) = letters.peek() {
            match (vowel, mark) {
                ('a', '\u{0306}') => vowel = 'ă',
                ('a', '\u{0302}') => vowel = 'â',
                ('e', '\u{0302}') => vowel = 'ê',
                ('o', '\u{0302}') => vowel = 'ô',
                ('o', '\u{031b}') => vowel = 'ơ',
                ('u', '\u{031b}') => vowel = 'ư',
                _ => {
                    let Some(next_tone) = TONE_MARKS
                        .iter()
                        .position(|&key| key == mark)
                        .filter(|_| tone == 0)
                    else {
                        break;
                    };
                    tone = next_tone + 1;
                }
            }
            letters.next();
        }
        let composed = VOWEL_TONES
            .iter()
            .find(|(base, _)| *base == vowel)
            .and_then(|(_, tones)| tones.chars().nth(tone));
        normalized.push(composed.unwrap_or(letter));
    }
    normalized
}

fn title_sort_key(title: &str) -> (Vec<u32>, Vec<usize>, Vec<bool>) {
    let normalized = normalize_shelf_title(title);
    let (letters, tones) = normalized
        .chars()
        .map(|letter| {
            let (vowel, tone) = vowel_tone(letter).unwrap_or((letter, 0));
            let (base, shape) = match vowel {
                'ă' => ('a', 1),
                'â' => ('a', 2),
                'đ' => ('d', 1),
                'ê' => ('e', 1),
                'ô' => ('o', 1),
                'ơ' => ('o', 2),
                'ư' => ('u', 1),
                letter => (letter, 0),
            };
            (u32::from(base) * 3 + shape, tone)
        })
        .unzip();
    let case = title
        .chars()
        .filter(|letter| letter.is_alphabetic())
        .map(char::is_uppercase)
        .collect();
    (letters, tones, case)
}

pub(super) fn read_story(row: &Row<'_>) -> rusqlite::Result<Story> {
    Ok(Story {
        story_id: StoryId::from_bytes(row.get(0)?),
        title: row.get(1)?,
        description: row.get(2)?,
        cover_asset_id: row.get::<_, Option<[u8; 16]>>(3)?.map(Uuid::from_bytes),
        created_utc_ms: row.get(4)?,
        updated_utc_ms: row.get(5)?,
    })
}

#[cfg(test)]
mod tests {
    use super::title_sort_key;

    // Nghiệm thu P-A03 · C2: khóa xếp phân biệt chữ cái, dấu thanh và hoa/thường.
    #[test]
    fn vietnamese_sort_orders_letters_and_tones() {
        let expected = ["a", "A", "à", "ả", "ã", "á", "ạ", "ă", "â", "d", "đ", "e"];
        let mut shuffled = expected;
        shuffled.reverse();
        shuffled.sort_by_cached_key(|title| title_sort_key(title));
        assert_eq!(shuffled, expected);
        assert_eq!(title_sort_key("BẾN"), title_sort_key("BE\u{0302}\u{0301}N"));
    }
}
