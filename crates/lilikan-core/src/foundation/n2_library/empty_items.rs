//! Điều kiện mở lại cấu trúc trống theo 17 §6.10, trong giao dịch của lệnh Thêm.

use rusqlite::{Connection, OptionalExtension, params};
use uuid::Uuid;

use crate::{
    common::{
        error::AppError,
        id::{ChapterId, ContextId, DocId, StoryId, VolumeId},
    },
    foundation::{
        n1_vault::object_registry::{has_chapter_notes, has_other_story_objects, read_object},
        n3_editor::is_empty_doc,
        n6_framework::configuration::has_story_overrides,
    },
};

/// Chỉ đối tượng đang hiện diện và còn hoạt động mới được mở lại.
pub(super) fn is_active(conn: &Connection, id: Uuid, kind: &str) -> Result<bool, AppError> {
    Ok(read_object(conn, id)?.is_some_and(|object| {
        object.kind == kind && object.lifecycle == "active" && object.presence == "present"
    }))
}

pub(super) fn empty_story(conn: &Connection) -> Result<Option<StoryId>, AppError> {
    // Truyện v0 chưa có trường thể loại (hợp đồng lib_story_get).
    let mut candidates = conn.prepare(
        "SELECT s.story_id, c.context_id
         FROM stories s JOIN contexts c ON c.scope_id = s.story_id AND c.context_kind = 'main'
         WHERE s.title = '' AND s.description IS NULL AND s.cover_asset_id IS NULL
         ORDER BY s.created_utc_ms DESC, s.sort_key DESC, s.story_id DESC",
    )?;
    let rows = candidates.query_map([], |row| {
        Ok((
            StoryId::from_bytes(row.get(0)?),
            ContextId::from_bytes(row.get(1)?),
        ))
    })?;
    for row in rows {
        let (story, root) = row?;
        if is_active(conn, story.0, "story")?
            && is_active(conn, root.0, "context")?
            && !has_other_story_objects(conn, story.0, root.0)?
            && !has_story_overrides(conn, story)?
        {
            return Ok(Some(story));
        }
    }
    Ok(None)
}

pub(super) fn empty_volume(
    conn: &Connection,
    story: StoryId,
) -> Result<Option<VolumeId>, AppError> {
    let mut candidates = conn.prepare(
        "SELECT v.volume_id FROM volumes v
         WHERE v.story_id = ?1 AND v.title = '' AND v.cover_asset_id IS NULL AND v.detached = 0
           AND NOT EXISTS (SELECT 1 FROM chapter_placements p WHERE p.volume_id = v.volume_id)
         ORDER BY v.created_utc_ms DESC, v.sort_key DESC, v.volume_id DESC",
    )?;
    let rows = candidates.query_map([story.to_bytes()], |row| {
        row.get(0).map(VolumeId::from_bytes)
    })?;
    for row in rows {
        let volume = row?;
        if is_active(conn, volume.0, "volume")? {
            return Ok(Some(volume));
        }
    }
    Ok(None)
}

pub(super) fn empty_last_chapter(
    conn: &Connection,
    context: ContextId,
    container: Option<VolumeId>,
) -> Result<Option<(ChapterId, DocId)>, AppError> {
    // Dùng thứ tự mạch như read_chapters, nhưng dừng ở Chương còn hoạt động đầu tiên.
    // Lọc chỗ chứa và nội dung sau bước đó, để tránh lấy Chương ở giữa mạch.
    let mut candidates = conn.prepare(
        "SELECT c.chapter_id, p.volume_id, c.title = '' AND c.kind_id = 'main'
         FROM chapter_placements p JOIN chapters c USING (chapter_id)
         LEFT JOIN volumes v ON v.volume_id = p.volume_id
         WHERE p.context_id = ?1 AND c.detached = 0 AND (p.volume_id IS NULL OR v.detached = 0)
         ORDER BY p.sort_key DESC, c.chapter_id DESC",
    )?;
    let rows = candidates.query_map([context.to_bytes()], |row| {
        Ok((
            row.get(0).map(ChapterId::from_bytes)?,
            row.get::<_, Option<[u8; 16]>>(1)?.map(VolumeId::from_bytes),
            row.get::<_, bool>(2)?,
        ))
    })?;
    for row in rows {
        let (chapter, volume, default_metadata) = row?;
        if !is_active(conn, chapter.0, "chapter")? {
            continue;
        }
        if let Some(volume) = volume
            && !is_active(conn, volume.0, "volume")?
        {
            continue;
        }
        if volume != container || !default_metadata || has_chapter_notes(conn, chapter.0)? {
            return Ok(None);
        }
        let doc = conn.query_row(
            "SELECT d.doc_id FROM chapter_docs d
             WHERE d.context_id = ?1 AND d.chapter_id = ?2 AND d.role_code = 'main'
               AND (SELECT COUNT(*) FROM chapter_docs x WHERE x.context_id = ?1 AND x.chapter_id = ?2) = 1
               AND NOT EXISTS (SELECT 1 FROM work_progress w WHERE w.context_id = ?1 AND w.chapter_id = ?2
                               AND w.revoked_utc_ms IS NULL AND w.stage_code <> 'planned')",
            params![context.to_bytes(), chapter.to_bytes()],
            |row| row.get(0).map(DocId::from_bytes),
        ).optional()?;
        if let Some(doc) = doc
            && is_empty_doc(conn, doc)?
        {
            return Ok(Some((chapter, doc)));
        }
        return Ok(None);
    }
    Ok(None)
}

/// Xác định chỗ chứa Bản thảo qua hai bảng vị trí do N2 quản lý.
/// Doc cũ chưa có dòng vị trí được xem là đặt trực tiếp ở ngữ cảnh của nó.
pub(in crate::foundation) fn draft_sort_key(
    conn: &Connection,
    context: ContextId,
    doc: DocId,
    container: Option<VolumeId>,
) -> Result<Option<String>, AppError> {
    let context = context.to_bytes();
    let doc = doc.to_bytes();
    let id = params![context, doc];
    if conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM chapter_docs WHERE context_id = ?1 AND doc_id = ?2)",
        id,
        |row| row.get::<_, bool>(0),
    )? {
        return Ok(None);
    }
    let placement = conn
        .query_row(
            "SELECT volume_id, sort_key FROM doc_placements WHERE context_id = ?1 AND doc_id = ?2",
            id,
            |row| {
                Ok((
                    row.get::<_, Option<[u8; 16]>>(0)?.map(VolumeId::from_bytes),
                    row.get::<_, String>(1)?,
                ))
            },
        )
        .optional()?;
    let (volume, key) = placement.unwrap_or_default();
    Ok((volume == container).then_some(key))
}
