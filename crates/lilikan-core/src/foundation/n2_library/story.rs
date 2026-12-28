//! Ca dùng Truyện và phần Truyện trên Kệ Thư viện.

use std::sync::OnceLock;

use rusqlite::{Connection, OptionalExtension, Row, Transaction, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use super::{
    empty_items::empty_story,
    storage::{creation_recorded, ensure_library_scope, story_context},
    structure::publish_creation,
    volume::{Volume, read_volumes},
};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ContextId, LibraryId, OpId, StoryId},
    },
    foundation::{
        n1_vault::{
            object_registry::create_object,
            storage::{DbFile, Vault},
        },
        n6_framework::configuration::{receive_story_defaults, refresh_story_defaults},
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
}

/// Các Truyện trên trang Kệ.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibShelfListRes {
    pub stories: Vec<Story>,
    pub total_stories: i64,
    pub library_context_id: Option<ContextId>,
    pub library_id: Option<LibraryId>,
}

/// Mở lại Truyện còn trống, hoặc tạo Truyện và chụp mặc định Thư viện trong một giao dịch.
/// Giữ nguyên ID khi gửi lại. Trả `conflict.state` nếu ID lượt đã cấp cho loại khác.
pub fn lib_story_create(
    vault: &Vault,
    req: LibStoryCreateReq,
    now: UtcMs,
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
            return Ok(LibStoryCreateRes {
                story_id,
                reused: true,
            });
        }
        create_new_story(tx, req.op_id, now)
    })
}

fn create_new_story(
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

fn shelf_page(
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
    let mut stories = Vec::new();
    for story in stmt.query_map([], read_story)? {
        let story = story?;
        if query.is_empty() || normalize_shelf_title(&story.title).contains(&query) {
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
        None => {}
    }
    let total_stories = i64::try_from(stories.len())
        .map_err(|_| AppError::new("db.integrity").with_detail("Story count overflow"))?;
    let stories = stories
        .into_iter()
        .skip(usize::try_from(offset).unwrap_or(usize::MAX))
        .take(usize::try_from(limit).unwrap_or(usize::MAX))
        .collect();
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
