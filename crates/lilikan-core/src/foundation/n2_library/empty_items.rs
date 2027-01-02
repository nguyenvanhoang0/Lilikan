//! Điều kiện mở lại cấu trúc trống theo 17 §6.10, trong giao dịch của lệnh Thêm.

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use uuid::Uuid;

use super::VolumeLifecycleHook;
use crate::{
    common::{
        error::AppError,
        id::{ChapterId, ContextId, DocId, StoryId, VolumeId},
    },
    foundation::{
        n1_vault::object_registry::{has_chapter_notes, has_other_story_objects, read_object},
        n3_editor::{is_empty_body_doc, is_empty_doc},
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

/// Kho chưa có chữ nào của tác giả: chỉ có Truyện, Quyển, Chương chưa đặt tên và bài trống. Mục ở Lưu trữ hay đã
/// xóa cũng là từng có chữ.
pub(in crate::foundation) fn is_unwritten(conn: &Connection) -> Result<bool, AppError> {
    let written: bool = conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM stories
                        WHERE title <> '' OR description IS NOT NULL OR cover_asset_id IS NOT NULL)
             OR EXISTS (SELECT 1 FROM volumes WHERE title <> '' OR cover_asset_id IS NOT NULL)
             OR EXISTS (SELECT 1 FROM chapters WHERE title <> '')
             OR EXISTS (SELECT 1 FROM objects WHERE kind NOT IN
                        ('library', 'story', 'context', 'volume', 'chapter', 'doc', 'doc_version'))",
        [],
        |row| row.get(0),
    )?;
    if written {
        return Ok(false);
    }
    let mut docs = conn.prepare("SELECT object_id FROM objects WHERE kind = 'doc'")?;
    for doc in docs.query_map([], |row| row.get(0).map(DocId::from_bytes))? {
        if !is_empty_body_doc(conn, doc?)? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Quyển chưa đặt tên, bìa và chưa chứa gì của N2, ở mọi nhánh.
const EMPTY_VOLUME: &str = "v.title = '' AND v.cover_asset_id IS NULL AND v.detached = 0
     AND NOT EXISTS (SELECT 1 FROM chapter_placements p WHERE p.volume_id = v.volume_id)
     AND NOT EXISTS (SELECT 1 FROM doc_placements p WHERE p.volume_id = v.volume_id)";

pub(super) fn is_empty_volume(conn: &Connection, volume: VolumeId) -> Result<bool, AppError> {
    let sql = format!(
        "SELECT EXISTS (SELECT 1 FROM volumes v WHERE v.volume_id = ?1 AND {EMPTY_VOLUME})"
    );
    Ok(conn.query_row(&sql, [volume.to_bytes()], |row| row.get(0))?)
}

/// Có mô-đun nào còn giữ mục ở Quyển không, kể cả mục đang Lưu trữ. N2 không đọc bảng mô-đun.
pub(super) fn held_by_modules(
    tx: &Transaction<'_>,
    volume: VolumeId,
    hooks: &[&dyn VolumeLifecycleHook],
) -> Result<bool, AppError> {
    for hook in hooks {
        if hook.holds_items(tx, volume)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Quyển trống tạo gần nhất. Quyển còn hồ sơ, ý tưởng hay cảnh dự kiến của `hooks` thì không trống.
pub(super) fn empty_volume(
    tx: &Transaction<'_>,
    story: StoryId,
    hooks: &[&dyn VolumeLifecycleHook],
) -> Result<Option<VolumeId>, AppError> {
    let mut candidates = tx.prepare(&format!(
        "SELECT v.volume_id FROM volumes v WHERE v.story_id = ?1 AND {EMPTY_VOLUME}
         ORDER BY v.created_utc_ms DESC, v.sort_key DESC, v.volume_id DESC",
    ))?;
    let rows = candidates.query_map([story.to_bytes()], |row| {
        row.get(0).map(VolumeId::from_bytes)
    })?;
    for row in rows {
        let volume = row?;
        if is_active(tx, volume.0, "volume")? && !held_by_modules(tx, volume, hooks)? {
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
    // Dùng thứ tự mạch như read_chapters, nhưng dừng ở Chương còn hoạt động đầu tiên. Có Quyển thì
    // chỉ xét Chương của Quyển đó, không thì xét cả mạch rồi mới so chỗ chứa, để tránh lấy Chương
    // ở giữa mạch.
    let mut candidates = conn.prepare(
        "SELECT c.chapter_id, p.volume_id, c.title = '' AND c.kind_id = 'main'
         FROM chapter_placements p JOIN chapters c USING (chapter_id)
         LEFT JOIN volumes v ON v.volume_id = p.volume_id
         WHERE p.context_id = ?1 AND c.detached = 0 AND (p.volume_id IS NULL OR v.detached = 0)
           AND (?2 IS NULL OR p.volume_id = ?2)
         ORDER BY p.sort_key DESC, c.chapter_id DESC",
    )?;
    let volume_id = container.map(|id| id.to_bytes());
    let rows = candidates.query_map(params![context.to_bytes(), volume_id], |row| {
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
