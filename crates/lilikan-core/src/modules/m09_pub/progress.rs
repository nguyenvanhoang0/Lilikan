//! Hai mốc không đích chỉ được sửa khi tắt tính năng đăng ở phạm vi của Chương.
use super::{ScopeTarget, invalid, read_scope_features};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ChapterId, ContextId, StoryId, VolumeId},
    },
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n2_library::{
            LibProgressConfirmReq, LibProgressConfirmRes, LibProgressRevokeReq,
            LibProgressRevokeRes, confirm_once, progress_scope, revoke_progress,
        },
    },
};
use rusqlite::{Connection, OptionalExtension, params};

/// Đặt mốc đăng không đích. Đang bật trả `input.invalid`, có dữ liệu đăng trả `conflict.state`.
pub fn confirm_untargeted(
    vault: &Vault,
    req: LibProgressConfirmReq,
    now: UtcMs,
) -> Result<LibProgressConfirmRes, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        confirm_once(tx, &req, now, || {
            check_untargeted(
                tx,
                req.context_id,
                req.chapter_id,
                &req.language_tag,
                &req.stage_code,
                "stage_code",
            )
        })
    })
}

/// Đọc loại mốc và thu hồi trong một giao dịch. ID lạ trả `notfound.object`,
/// đã thu hồi hoặc vướng dữ liệu đăng trả `conflict.state`, sai đường ghi trả `input.invalid`.
pub fn lib_progress_revoke(
    vault: &Vault,
    req: LibProgressRevokeReq,
    now: UtcMs,
) -> Result<LibProgressRevokeRes, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let (scope, stage) = progress_scope(tx, req.progress_id)?;
        if matches!(stage.as_str(), "ready" | "published") {
            check_untargeted(
                tx,
                scope.context_id,
                scope.chapter_id,
                &scope.language_tag,
                &stage,
                "progress_id",
            )?;
        }
        revoke_progress(tx, req.progress_id, now)?;
        Ok(LibProgressRevokeRes {})
    })
}

fn check_untargeted(
    conn: &Connection,
    context: ContextId,
    chapter: ChapterId,
    language: &str,
    stage: &str,
    field: &str,
) -> Result<(), AppError> {
    let query = match stage {
        "ready" => {
            "SELECT EXISTS (
            SELECT 1 FROM pub_readiness JOIN work_progress USING (progress_id)
            WHERE context_id = ?1 AND chapter_id = ?2 AND language_tag = ?3
              AND stage_code = 'ready' AND revoked_utc_ms IS NULL)"
        }
        "published" => {
            "SELECT EXISTS (
            SELECT 1 FROM pub_records
            WHERE context_id = ?1 AND chapter_id = ?2 AND language_tag = ?3)"
        }
        _ => return Err(invalid(field, "invalid", "Expected a publishing stage")),
    };
    let target = conn.query_row(
        "SELECT c.scope_id, p.volume_id FROM chapter_placements p JOIN contexts c USING (context_id)
         WHERE p.context_id = ?1 AND p.chapter_id = ?2",
        params![context.to_bytes(), chapter.to_bytes()],
        |row| {
            let story = StoryId::from_bytes(row.get(0)?);
            let volume = row.get::<_, Option<[u8;16]>>(1)?.map(VolumeId::from_bytes);
            Ok(volume.map_or(ScopeTarget::Story(story), ScopeTarget::Volume))
        },
    ).optional()?.ok_or_else(|| AppError::new("notfound.object"))?;
    if read_scope_features(conn, target)?
        .get("lib.pub")
        .is_some_and(|f| f.value)
    {
        return Err(invalid(
            field,
            "invalid",
            "Publishing is enabled for this chapter",
        ));
    }
    if conn.query_row(
        query,
        params![context.to_bytes(), chapter.to_bytes(), language],
        |row| row.get::<_, bool>(0),
    )? {
        return Err(AppError::new("conflict.state"));
    }
    Ok(())
}
