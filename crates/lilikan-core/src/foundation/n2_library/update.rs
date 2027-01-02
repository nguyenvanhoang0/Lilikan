//! Sửa siêu dữ liệu Thư viện và đọc vị trí Doc.

use super::{
    Chapter, Story, Volume, chapter, chapter_no_sql,
    storage::{require_active, require_volume, story_context},
    story,
};
use crate::{
    common::{
        UtcMs,
        error::{AppError, FieldError},
        id::{ChapterId, ContextId, DocId, OpId, StoryId, VolumeId},
    },
    foundation::n1_vault::{
        core_events::{NewCoreEvent, append_core_event},
        storage::{DbFile, Vault},
    },
};
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

/// Thay bìa bằng ảnh trong kho hoặc bỏ liên kết tới ảnh.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum CoverChange {
    Set { asset_id: Uuid },
    Clear,
}

/// Bản ghi Truyện sau lệnh sửa. Tên kiểu theo hợp đồng để sinh cầu nối TS.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(transparent)]
#[ts(export)]
pub struct LibStoryUpdateRes(pub Story);

/// Yêu cầu sửa Truyện.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibStoryUpdateReq {
    pub op_id: OpId,
    pub story_id: StoryId,
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cover: Option<CoverChange>,
}

/// Bản ghi Quyển sau lệnh sửa. Tên kiểu theo hợp đồng để sinh cầu nối TS.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(transparent)]
#[ts(export)]
pub struct LibVolumeUpdateRes(pub Volume);

/// Yêu cầu sửa Quyển.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibVolumeUpdateReq {
    pub op_id: OpId,
    pub story_id: StoryId,
    pub volume_id: VolumeId,
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cover: Option<CoverChange>,
}

/// Bản ghi Chương sau lệnh sửa. Tên kiểu theo hợp đồng để sinh cầu nối TS.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(transparent)]
#[ts(export)]
pub struct LibChapterUpdateRes(pub Chapter);

/// Yêu cầu sửa Chương.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibChapterUpdateReq {
    pub op_id: OpId,
    pub story_id: StoryId,
    pub chapter_id: ChapterId,
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

/// Yêu cầu đọc vị trí Doc trong một ngữ cảnh.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibDocPlaceGetReq {
    pub context_id: ContextId,
    pub doc_id: DocId,
}

/// Tên hiển thị và các cấp chứa Doc trong ngữ cảnh đang mở.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum LibDocPlaceGetRes {
    Chapter {
        story_id: StoryId,
        story_title: String,
        volume_id: Option<VolumeId>,
        volume_title: Option<String>,
        chapter_id: ChapterId,
        title: String,
        /// `true` khi Chương, Quyển chứa nó hay chính Doc ở Lưu trữ, để lượt xuất vẫn lấy Chương đó; vắng là không.
        /// Lệnh còn từ chối mục ở Lưu trữ (`notfound.archived`) thì cờ luôn vắng.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        archived: Option<bool>,
        /// Vai của Doc khi Doc là bản dịch: `title` khi đó là tên riêng của Doc, không phải tên Chương. Vắng là Doc
        /// chính, Doc duy nhất mà lượt xuất lấy.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        role_code: Option<String>,
        /// Số của Chương như ở trang Truyện. Trống khi loại Chương không đánh số, Chương hay Quyển chứa nó ở
        /// Lưu trữ, hoặc Doc không phải Doc chính của Chương.
        chapter_no: Option<i64>,
    },
    Draft {
        story_id: Option<StoryId>,
        story_title: Option<String>,
        volume_id: Option<VolumeId>,
        volume_title: Option<String>,
        title: String,
    },
}
// [thu_vien].ten_toi_da, đếm Unicode scalar. Bộ thử đối chiếu với tham số gốc.
pub(super) const TITLE_LIMIT: usize = 200;

pub(in crate::foundation) fn invalid_field(field: &str) -> AppError {
    let mut error = AppError::new("input.invalid");
    error.fields = Some(vec![FieldError {
        field: field.into(),
        reason_key: "invalid".into(),
    }]);
    error
}

pub(in crate::foundation) fn checked_title(raw: &str) -> Result<String, AppError> {
    // Kiểm trước khi trim để không nuốt xuống dòng hay tab ở biên.
    if raw
        .chars()
        .any(|c| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}'))
        || raw.trim().chars().count() > TITLE_LIMIT
    {
        return Err(invalid_field("title"));
    }
    Ok(raw.trim().to_owned())
}

fn next_cover(
    conn: &Connection,
    story: StoryId,
    current: Option<Uuid>,
    change: Option<CoverChange>,
) -> Result<Option<Uuid>, AppError> {
    match change {
        None => Ok(current),
        Some(CoverChange::Clear) => Ok(None),
        Some(CoverChange::Set { asset_id }) => {
            let valid: bool = conn.query_row(
                "SELECT EXISTS(
                    SELECT 1 FROM asset_items a JOIN scopes s ON s.scope_id=a.owner_scope_id
                    JOIN objects o ON o.object_id=a.asset_id
                    WHERE a.asset_id=?1 AND a.folder='images' AND o.kind='asset'
                      AND o.lifecycle='active' AND o.presence='present'
                      AND (s.scope_kind='library' OR s.scope_id=?2))",
                params![asset_id.as_bytes(), story.to_bytes()],
                |r| r.get(0),
            )?;
            if !valid {
                return Err(invalid_field("cover"));
            }
            Ok(Some(asset_id))
        }
    }
}

fn publish(
    tx: &Transaction<'_>,
    op: OpId,
    story: StoryId,
    context: ContextId,
    kind: &str,
    id: Uuid,
    now: UtcMs,
) -> Result<(), AppError> {
    append_core_event(
        tx,
        &NewCoreEvent {
            event_kind: "structure.updated",
            scope_id: Some(story.0),
            context_id: Some(context.0),
            object_kind: Some(kind),
            object_id: Some(id),
            payload: Some(&serde_json::json!({"op_id":op})),
        },
        now,
    )?;
    Ok(())
}

/// Sửa Truyện đang hoạt động. Lỗi đích trả `notfound.*`, tên hoặc bìa sai trả `input.invalid`.
pub fn lib_story_update(
    vault: &Vault,
    req: LibStoryUpdateReq,
    now: UtcMs,
) -> Result<LibStoryUpdateRes, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let id = req.story_id;
        let ctx = story_context(tx, id, None)?;
        let mut story = tx.query_row(
            &format!("{} WHERE s.story_id=?1", story::STORY_SELECT),
            [id.to_bytes()],
            story::read_story,
        )?;
        let title = req
            .title
            .as_deref()
            .map(checked_title)
            .transpose()?
            .unwrap_or_else(|| story.title.clone());
        let description = req.description.or_else(|| story.description.clone());
        let cover = next_cover(tx, id, story.cover_asset_id, req.cover)?;
        if title != story.title || description != story.description || cover != story.cover_asset_id
        {
            tx.execute(
                "UPDATE stories SET title=?2,
             description=?3,cover_asset_id=?4,updated_utc_ms=?5
             WHERE story_id=?1",
                params![
                    id.to_bytes(),
                    title,
                    description,
                    cover.as_ref().map(Uuid::as_bytes),
                    now
                ],
            )?;
            publish(tx, req.op_id, id, ctx, "story", id.0, now)?;
            story.title = title;
            story.description = description;
            story.cover_asset_id = cover;
            story.updated_utc_ms = now;
        }
        Ok(LibStoryUpdateRes(story))
    })
}

/// Sửa Quyển đúng Truyện. Sai Truyện, tên hoặc bìa trả `input.invalid`, đích vắng trả `notfound.*`.
pub fn lib_volume_update(
    vault: &Vault,
    req: LibVolumeUpdateReq,
    now: UtcMs,
) -> Result<LibVolumeUpdateRes, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let id = req.volume_id;
        let ctx = story_context(tx, req.story_id, None)?;
        require_volume(tx, req.story_id, id)?;
        let mut volume = tx.query_row(
            "SELECT title,cover_asset_id FROM volumes WHERE volume_id=?1",
            [id.to_bytes()],
            |r| {
                Ok(Volume {
                    volume_id: id,
                    title: r.get(0)?,
                    cover_asset_id: r.get::<_, Option<[u8; 16]>>(1)?.map(Uuid::from_bytes),
                })
            },
        )?;
        let title = req
            .title
            .as_deref()
            .map(checked_title)
            .transpose()?
            .unwrap_or_else(|| volume.title.clone());
        let cover = next_cover(tx, req.story_id, volume.cover_asset_id, req.cover)?;
        if title != volume.title || cover != volume.cover_asset_id {
            tx.execute(
                "UPDATE volumes SET title=?2,cover_asset_id=?3 WHERE volume_id=?1",
                params![id.to_bytes(), title, cover.as_ref().map(Uuid::as_bytes)],
            )?;
            publish(tx, req.op_id, req.story_id, ctx, "volume", id.0, now)?;
            volume.title = title;
            volume.cover_asset_id = cover;
        }
        Ok(LibVolumeUpdateRes(volume))
    })
}

/// Đổi tên Chương, giữ nguyên Doc. Sai Truyện hoặc tên trả `input.invalid`, đích vắng trả `notfound.*`.
pub fn lib_chapter_update(
    vault: &Vault,
    req: LibChapterUpdateReq,
    now: UtcMs,
) -> Result<LibChapterUpdateRes, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let id = req.chapter_id;
        let ctx = story_context(tx, req.story_id, None)?;
        require_active(tx, id.0, "chapter")?;
        let owner: [u8; 16] = tx.query_row(
            "SELECT story_id FROM chapters WHERE chapter_id=?1",
            [id.to_bytes()],
            |r| r.get(0),
        )?;
        if owner != req.story_id.to_bytes() {
            return Err(invalid_field("story_id"));
        }
        // Đọc theo cả mạch để giữ đúng số thứ tự và số Chương.
        let mut chapter = chapter::read_chapters(tx, ctx)?
            .into_iter()
            .find(|c| c.chapter_id == id)
            .ok_or_else(|| AppError::new("notfound.object"))?;
        if let Some(raw) = req.title {
            let title = checked_title(&raw)?;
            if chapter.title != title {
                write_chapter_title(tx, req.op_id, (req.story_id, ctx), id, &title, now)?;
                chapter.title = title;
            }
        }
        Ok(LibChapterUpdateRes(chapter))
    })
}

fn write_chapter_title(
    tx: &Transaction<'_>,
    op: OpId,
    (story, context): (StoryId, ContextId),
    id: ChapterId,
    title: &str,
    now: UtcMs,
) -> Result<(), AppError> {
    tx.execute(
        "UPDATE chapters SET title=?2 WHERE chapter_id=?1",
        params![id.to_bytes(), title],
    )?;
    publish(tx, op, story, context, "chapter", id.0, now)
}

/// Nhận tên Chương từ gói trong giao dịch của lượt nhập, kể cả Chương đang ở Lưu trữ. Phát sự kiện như
/// `lib_chapter_update`. Tên sai trả `input.invalid`, Chương vắng trả `notfound.object`.
pub(in crate::foundation) fn take_chapter_title(
    tx: &Transaction<'_>,
    chapter_id: Uuid,
    title: &str,
    job_id: Uuid,
    now: UtcMs,
) -> Result<(), AppError> {
    let title = checked_title(title)?;
    let (story, context): ([u8; 16], [u8; 16]) = tx
        .query_row(
            "SELECT ch.story_id, c.context_id FROM chapters ch
             JOIN contexts c ON c.scope_id = ch.story_id AND c.context_kind = 'main'
             WHERE ch.chapter_id = ?1",
            [chapter_id.as_bytes()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?
        .ok_or_else(|| AppError::new("notfound.object"))?;
    let place = (StoryId::from_bytes(story), ContextId::from_bytes(context));
    write_chapter_title(tx, OpId(job_id), place, ChapterId(chapter_id), &title, now)
}

/// Đọc tên theo chỗ chứa trong cùng ảnh chụp. Doc ngoài ngữ cảnh hoặc đã Lưu trữ trả `notfound.*`.
pub fn lib_doc_place_get(
    vault: &Vault,
    req: LibDocPlaceGetReq,
) -> Result<LibDocPlaceGetRes, AppError> {
    vault.read(DbFile::Workspace, |conn| {
        doc_place(conn, req.context_id, req.doc_id)
    })
}

pub(in crate::foundation) fn doc_place(
    conn: &Connection,
    ctx: ContextId,
    doc: DocId,
) -> Result<LibDocPlaceGetRes, AppError> {
    require_active(conn, ctx.0, "context")?;
    require_active(conn, doc.0, "doc")?;
    let (story_id, story_title, chapter_id, volume_id, title, role_code, archived) = conn
        .query_row(
            "SELECT s.story_id,s.title,cd.chapter_id,
             CASE WHEN cd.chapter_id IS NULL THEN dp.volume_id ELSE cp.volume_id END,
             CASE WHEN cd.role_code='translation' THEN d.title ELSE COALESCE(ch.title,d.title) END,
             CASE WHEN cd.role_code='translation' THEN cd.role_code END,
             EXISTS(SELECT 1 FROM objects held WHERE held.lifecycle='archived'
                    AND held.object_id IN (h.doc_id,cd.chapter_id,cp.volume_id))
             FROM doc_heads h JOIN contexts c USING(context_id) JOIN docs d USING(doc_id)
             JOIN objects o ON o.object_id=d.doc_id AND o.owner_scope_id=c.scope_id
             LEFT JOIN stories s ON s.story_id=c.scope_id
             LEFT JOIN chapter_docs cd ON cd.context_id=h.context_id AND cd.doc_id=h.doc_id
             LEFT JOIN chapters ch ON ch.chapter_id=cd.chapter_id
             LEFT JOIN chapter_placements cp ON cp.context_id=cd.context_id AND cp.chapter_id=cd.chapter_id
             LEFT JOIN doc_placements dp ON dp.context_id=h.context_id AND dp.doc_id=h.doc_id
             WHERE h.context_id=?1 AND h.doc_id=?2",
            params![ctx.to_bytes(), doc.to_bytes()],
            |r| {
                Ok((
                    r.get::<_, Option<[u8; 16]>>(0)?.map(StoryId::from_bytes),
                    r.get::<_, Option<String>>(1)?,
                    r.get::<_, Option<[u8; 16]>>(2)?.map(ChapterId::from_bytes),
                    r.get::<_, Option<[u8; 16]>>(3)?.map(VolumeId::from_bytes),
                    r.get::<_, String>(4)?,
                    r.get::<_, Option<String>>(5)?,
                    r.get::<_, bool>(6)?.then_some(true),
                ))
            },
        )
        .optional()?
        .ok_or_else(|| AppError::new("notfound.object"))?;
    if let Some(id) = story_id {
        require_active(conn, id.0, "story")?;
    }
    let volume_title = if let Some(id) = volume_id {
        require_volume(
            conn,
            story_id.ok_or_else(|| AppError::new("notfound.object"))?,
            id,
        )?;
        Some(conn.query_row(
            "SELECT title FROM volumes WHERE volume_id=?1",
            [id.to_bytes()],
            |r| r.get(0),
        )?)
    } else {
        None
    };
    if let Some(chapter_id) = chapter_id {
        require_active(conn, chapter_id.0, "chapter")?;
        let (story_id, story_title) = story_id
            .zip(story_title)
            .ok_or_else(|| AppError::new("notfound.object"))?;
        Ok(LibDocPlaceGetRes::Chapter {
            story_id,
            story_title,
            volume_id,
            volume_title,
            chapter_id,
            title,
            archived,
            role_code,
            chapter_no: main_doc_chapter_no(conn, ctx, doc)?,
        })
    } else {
        Ok(LibDocPlaceGetRes::Draft {
            story_id,
            story_title,
            volume_id,
            volume_title,
            title,
        })
    }
}

/// Số của Chương mà `doc` là Doc chính. Cùng điều kiện và cùng phép đánh số với `read_chapters`, nhưng chỉ trả
/// một Chương, không dựng cả danh sách.
fn main_doc_chapter_no(
    conn: &Connection,
    ctx: ContextId,
    doc: DocId,
) -> Result<Option<i64>, AppError> {
    Ok(conn
        .prepare_cached(concat!(
            "SELECT numbered.chapter_no FROM (
               SELECT c.chapter_id, ",
            chapter_no_sql!("(SELECT scope_id FROM contexts WHERE context_id = ?1)"),
            " AS chapter_no
               FROM chapter_placements p
               JOIN chapters c ON c.chapter_id = p.chapter_id
               JOIN chapter_kinds k ON k.story_id = c.story_id AND k.kind_id = c.kind_id
               JOIN objects o ON o.object_id = c.chapter_id
               LEFT JOIN volumes v ON v.volume_id = p.volume_id
               LEFT JOIN objects vo ON vo.object_id = v.volume_id
               WHERE p.context_id = ?1 AND c.detached = 0
                 AND o.lifecycle = 'active' AND o.presence = 'present'
                 AND (p.volume_id IS NULL
                   OR (v.detached = 0 AND vo.lifecycle = 'active' AND vo.presence = 'present'))
               WINDOW story AS (ORDER BY p.sort_key, c.chapter_id),
                      kind AS (PARTITION BY c.kind_id ORDER BY p.sort_key, c.chapter_id)
             ) numbered
             WHERE ?2 = (SELECT d.doc_id FROM chapter_docs d
                         WHERE d.context_id = ?1 AND d.chapter_id = numbered.chapter_id
                           AND d.role_code = 'main'
                         ORDER BY d.position, d.doc_id LIMIT 1)
               AND numbered.chapter_id IN (SELECT chapter_id FROM chapter_docs
                                           WHERE context_id = ?1 AND doc_id = ?2)"
        ))?
        .query_row(params![ctx.to_bytes(), doc.to_bytes()], |row| row.get(0))
        .optional()?
        .flatten())
}

#[cfg(test)]
#[test]
fn title_limit_matches_catalog() {
    let p: toml::Table = toml::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/sqlite/tham_so_mac_dinh.toml"
    )))
    .unwrap();
    assert_eq!(
        p["thu_vien"]["ten_toi_da"]["gia_tri"].as_integer(),
        i64::try_from(TITLE_LIMIT).ok()
    );
}
