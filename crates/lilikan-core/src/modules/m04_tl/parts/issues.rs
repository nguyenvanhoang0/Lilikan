//! Hàng Cần gắn lại giữ khóa của lần gắn trước khi mất đích.
use super::*;
use rusqlite::OptionalExtension;

/// Nhận báo mất kể cả khi Timeline tắt. Báo lặp giữ nguyên mã và ID của việc mở.
/// Vai trống trả input.invalid, lần gắn sai chủ trả conflict.state.
pub fn report(
    tx: &Transaction,
    k: PartKey,
    role: Role,
    problem: Problem,
    now: UtcMs,
) -> Result<Uuid, AppError> {
    let p = get(tx, k)?;
    let (id, b) = binding(tx, &p, role)?;
    let existing = tx
        .query_row(
            "SELECT issue_id FROM tl_anchor_issues WHERE context_id=?1 AND scene_part_id=?2 AND
            anchor_role=?3 AND original_anchor_id=?4 AND original_binding_no=?5
            AND resolved_utc_ms IS NULL",
            params![
                k.context_id.to_bytes(),
                k.part_id.as_bytes(),
                role.code(),
                id.as_bytes(),
                b.binding_no
            ],
            |r| r.get(0),
        )
        .optional()?;
    if let Some(bytes) = existing {
        return Ok(Uuid::from_bytes(bytes));
    }
    atomic(tx, || {
        // Hai phần có thể cùng trỏ lần gắn gốc. Chỉ phần đầu ghi lần mất
        // ngay sau lần gắn ấy, các phần sau chỉ ghi việc của mình.
        let already_lost = anchor::read_current(tx, id)?.is_some_and(|current| {
            current.attachment == Attachment::Lost
                && current.binding_no.checked_sub(1) == Some(b.binding_no)
        });
        if !already_lost {
            anchor::mark_lost(tx, id, OWNER, now)?;
        }
        let issue = Uuid::new_v4();
        tx.execute(
            "INSERT INTO tl_anchor_issues(issue_id, context_id, scene_part_id, anchor_role,
            original_anchor_id, original_binding_no, issue_code, created_utc_ms)
            VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                issue.as_bytes(),
                k.context_id.to_bytes(),
                k.part_id.as_bytes(),
                role.code(),
                id.as_bytes(),
                b.binding_no,
                problem.code(),
                now
            ],
        )?;
        Ok(issue)
    })
}

/// Đóng mọi việc của neo khi chữ đã về chỗ và phần cảnh đã sang lần gắn mới, kể cả khi Timeline tắt.
pub(super) fn close_returned(
    tx: &Transaction,
    context: ContextId,
    anchor_id: Uuid,
    now: UtcMs,
) -> Result<(), AppError> {
    tx.execute(
        "UPDATE tl_anchor_issues SET resolution_code='relinked', resolved_utc_ms=?3
         WHERE context_id=?1 AND original_anchor_id=?2 AND resolved_utc_ms IS NULL",
        params![context.to_bytes(), anchor_id.as_bytes(), now],
    )?;
    Ok(())
}

/// Gắn lại bằng tay trong cùng Doc. Vùng không hợp lệ trả input.invalid.
pub fn relink(
    tx: &Transaction,
    k: PartKey,
    role: Role,
    range: &AnchorRange,
    now: UtcMs,
) -> Result<(), AppError> {
    resolve(tx, k, role, Some(range), now)
}

/// Bỏ riêng một neo, giữ mô tả và mọi lần gắn cũ. Vai trống trả input.invalid.
pub fn unlink(tx: &Transaction, k: PartKey, role: Role, now: UtcMs) -> Result<(), AppError> {
    resolve(tx, k, role, None, now)
}

fn resolve(
    tx: &Transaction,
    k: PartKey,
    role: Role,
    range: Option<&AnchorRange>,
    now: UtcMs,
) -> Result<(), AppError> {
    let (id, b) = binding(tx, &editable(tx, k)?, role)?;
    atomic(tx, || {
        let (link, code) = if let Some(range) = range {
            let n = anchor::relink(tx, id, OWNER, range, Attachment::Relinked, now)?;
            (Some((id, n)), "relinked")
        } else {
            (None, "unlinked")
        };
        set_link(tx, k, role, link)?;
        tx.execute(
            "UPDATE tl_anchor_issues SET resolution_code=?6, resolved_utc_ms=?7 WHERE
            context_id=?1 AND scene_part_id=?2 AND anchor_role=?3 AND
            original_anchor_id=?4 AND original_binding_no=?5 AND resolved_utc_ms
            IS NULL",
            params![
                k.context_id.to_bytes(),
                k.part_id.as_bytes(),
                role.code(),
                id.as_bytes(),
                b.binding_no,
                code,
                now
            ],
        )?;
        Ok(())
    })
}
