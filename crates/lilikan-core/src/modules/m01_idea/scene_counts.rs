//! Số ý còn để dành cho từng cảnh (P-K39), để Timeline nói ngay cả ở cảnh chưa viết.
//!
//! Tính đúng những ý mà `idea_list` trả khi lọc theo Truyện, cảnh và `unused`: bấm vào số thì mở ra đúng
//! từng ấy ý.

use rusqlite::{Connection, OptionalExtension, params};
use uuid::Uuid;

use super::{commands::IdeaSceneCount, link_target::id_list, require_quick};
use crate::common::{error::AppError, id::ContextId};

/// Một câu truy vấn cho mọi cảnh. Cảnh không còn ý để dành thì vắng mặt. Ý tưởng tắt ở phạm vi của ngữ
/// cảnh thì trống; ngữ cảnh lạ trả `notfound.object`, Truyện ở Lưu trữ trả `notfound.archived`.
pub(super) fn count_by_scene(
    conn: &Connection,
    context_id: ContextId,
    scenes: Option<&[Uuid]>,
) -> Result<Vec<IdeaSceneCount>, AppError> {
    let scope: Uuid = conn
        .query_row(
            "SELECT scope_id FROM contexts WHERE context_id = ?1",
            [context_id.to_bytes()],
            |row| row.get(0).map(Uuid::from_bytes),
        )
        .optional()?
        .ok_or_else(|| AppError::new("notfound.object"))?;
    match require_quick(conn, scope) {
        Ok(()) => {}
        Err(error) if error.code == "module.off" => return Ok(Vec::new()),
        Err(error) => return Err(error),
    }
    // Dữ liệu nhập từ gói có thể mang hai lượt của một ý ở cùng cảnh: đếm theo ý, và một lượt Đã dùng là
    // ý đó đã dùng ở cảnh.
    let mut statement = conn.prepare(
        "WITH linked AS (
            SELECT u.target_id, u.idea_id
            FROM idea_uses u
            JOIN objects o ON o.object_id = u.idea_id
            WHERE u.context_id IN (SELECT context_id FROM contexts WHERE scope_id = ?1)
              AND u.target_kind = 'tl_scene' AND u.detached_utc_ms IS NULL
              AND (?2 IS NULL OR u.target_id IN (SELECT unhex(value) FROM json_each(?2)))
              AND o.presence = 'present' AND o.lifecycle = 'active'
              AND (o.owner_scope_id = ?1 OR EXISTS (
                    SELECT 1 FROM scope_shared_refs r
                    WHERE r.using_scope_id = ?1 AND r.object_id = u.idea_id AND r.object_kind = 'idea'))
            GROUP BY u.target_id, u.idea_id
            HAVING max(u.use_code = 'used') = 0
         )
         SELECT target_id, count(*) FROM linked GROUP BY target_id ORDER BY target_id",
    )?;
    Ok(statement
        .query_map(params![scope.as_bytes(), scenes.map(id_list)], |row| {
            Ok(IdeaSceneCount {
                scene_id: Uuid::from_bytes(row.get(0)?),
                count: row.get(1)?,
            })
        })?
        .collect::<rusqlite::Result<_>>()?)
}
