//! Hai mốc không đích chỉ được đặt khi tắt tính năng đăng ở phạm vi của Chương.
use super::{
    ScopeTarget, invalid,
    language::{in_language_sql, record_language_sql},
    read_scope_features,
};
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
            LibProgressRevokeRes, LibProgressUndoReq, LibProgressUndoRes, confirm_once,
            mark_language_sql, progress_scope, revoke_progress, undo_progress,
        },
    },
};
use rusqlite::{Connection, OptionalExtension, params};
use uuid::Uuid;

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
                None,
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
        check_withdrawal(tx, req.progress_id)?;
        revoke_progress(tx, req.progress_id, now)?;
        Ok(LibProgressRevokeRes {})
    })
}

/// Hoàn tác một lần xác nhận và trả hiệu lực cho đúng hàng nó đã thay. Cùng phép kiểm, cùng thứ tự
/// với [`lib_progress_revoke`]; đã có lần xác nhận mới hơn hoặc đã thu hồi trả `conflict.state`.
pub fn lib_progress_undo(
    vault: &Vault,
    req: LibProgressUndoReq,
    now: UtcMs,
) -> Result<LibProgressUndoRes, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        check_withdrawal(tx, req.progress_id)?;
        undo_progress(tx, req.progress_id, now)?;
        Ok(LibProgressUndoRes {})
    })
}

/// Mốc đăng chỉ rút lại được khi chưa có dữ liệu đăng dựa vào nó.
fn check_withdrawal(conn: &Connection, progress_id: Uuid) -> Result<(), AppError> {
    let (scope, stage) = progress_scope(conn, progress_id)?;
    if !matches!(stage.as_str(), "ready" | "published") {
        return Ok(());
    }
    check_untargeted(
        conn,
        scope.context_id,
        scope.chapter_id,
        &scope.language_tag,
        &stage,
        Some(progress_id),
    )
}

fn check_untargeted(
    conn: &Connection,
    context: ContextId,
    chapter: ChapterId,
    language: &str,
    stage: &str,
    revoke_id: Option<Uuid>,
) -> Result<(), AppError> {
    // P-M62: khi thu hồi ready, chỉ đích của chính mốc đó mới chặn.
    // Lần đăng thật lại thuộc Chương và ngôn ngữ, kể cả khi ID mốc đã đổi.
    let field = if revoke_id.is_some() {
        "progress_id"
    } else {
        "stage_code"
    };
    // Tham số: ?1 ngữ cảnh, ?2 ngôn ngữ, ?3 Chương.
    let in_scope = |query: &str| {
        conn.query_row(
            query,
            params![context.to_bytes(), language, chapter.to_bytes()],
            |row| row.get::<_, bool>(0),
        )
    };
    let protected = match (stage, revoke_id) {
        ("ready", Some(id)) => conn.query_row(
            "SELECT EXISTS (SELECT 1 FROM pub_readiness WHERE progress_id = ?1)",
            [id.as_bytes()],
            |row| row.get::<_, bool>(0),
        )?,
        ("ready", None) => in_scope(&format!(
            "SELECT EXISTS (
                SELECT 1 FROM pub_readiness JOIN work_progress mark USING (progress_id)
                WHERE context_id = ?1 AND {} AND chapter_id = ?3
                  AND stage_code = 'ready' AND revoked_utc_ms IS NULL)",
            in_language_sql(&mark_language_sql("mark"))
        ))?,
        ("published", _) => in_scope(&format!(
            "SELECT EXISTS (
                SELECT 1 FROM pub_records record
                WHERE context_id = ?1 AND {} AND chapter_id = ?3
                  AND voided_utc_ms IS NULL)",
            in_language_sql(&record_language_sql("record"))
        ))?,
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
    if revoke_id.is_some() && !protected {
        return Ok(());
    }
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
    if protected {
        return Err(AppError::new("conflict.state"));
    }
    Ok(())
}
