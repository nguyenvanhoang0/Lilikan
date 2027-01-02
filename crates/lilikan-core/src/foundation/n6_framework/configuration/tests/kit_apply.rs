//! Lượt áp bộ kiểu cũ cho bộ thử. Lệnh này đã bỏ khỏi hợp đồng (P-C43) và khỏi lõi (P-C48), nhưng kho cũ còn dòng
//! `kit_applies` và sự kiện của nó: bộ ở Quyển, mục tự chỉnh, sự kiện không nêu dòng. Ở đây ghi đúng các dòng đó.

use rusqlite::{OptionalExtension, params};
use serde_json::json;

use super::super::{
    catalog::catalog,
    kit::{current_kit, insert_kit, mark_kit_undone},
    module::append_level_change,
    received::bump_defaults_version,
    scope::{scope_configuration, scope_path},
    tool_rows::{Draft, ToolRows},
};
use super::*;

/// Xem trước, áp, hoặc hoàn tác lượt đang áp tại đích.
pub(super) enum KitAction {
    Preview { kit: Kit },
    Apply { kit: Kit },
    Undo { apply_id: OpId },
}

/// Lượt áp dùng op_id làm mã lượt.
pub(super) struct CfgKitApplyReq {
    pub(super) op_id: OpId,
    pub(super) target: ScopeTarget,
    pub(super) action: KitAction,
}

/// Giá trị xem trước hoặc mã lượt áp đã thay đổi.
#[derive(Debug)]
pub(super) enum CfgKitApplyRes {
    Preview { configuration: CfgScopeGetRes },
    Applied { apply_id: OpId },
    Undone,
}

/// Xem trước chỉ đọc. Áp/hoàn tác ghi lịch sử và sự kiện cùng giao dịch.
/// Mã bộ/lựa chọn sai trả `input.invalid`; lượt không còn ở đầu trả `conflict.state`.
pub(super) fn cfg_kit_apply(
    vault: &Vault,
    req: CfgKitApplyReq,
    now: UtcMs,
) -> Result<CfgKitApplyRes, AppError> {
    let catalog = catalog()?;
    let target = req.target;
    let target_id = target.id();
    let payload = json!({ "op_id": req.op_id.0 });
    match req.action {
        KitAction::Preview { kit } => vault.read(DbFile::Workspace, |conn| {
            kit.validate(catalog)?;
            let path = scope_path(conn, target)?;
            let mut rows = ToolRows::load(conn, target)?;
            rows.kit = Some(merge_manual(kit, rows.kit.as_ref()));
            let draft = Draft {
                target,
                rows: &rows,
            };
            let configuration = scope_configuration(conn, catalog, &path, target, Some(draft))?;
            Ok(CfgKitApplyRes::Preview { configuration })
        }),
        KitAction::Apply { kit } => {
            kit.validate(catalog)?;
            vault.write(DbFile::Workspace, |tx| {
                let apply_id = req.op_id;
                if let Some(existing) = tx.query_row(
                    "SELECT target_id, target_kind FROM kit_applies WHERE apply_id = ?1",
                    [apply_id.to_bytes()],
                    |row| Ok((row.get::<_, [u8; 16]>(0)?, row.get::<_, String>(1)?)),
                ).optional()? {
                    if existing != (*target_id.as_bytes(), target.kind().to_owned()) {
                        return Err(AppError::new("conflict.state").with_detail("Kit operation targets another scope"));
                    }
                    return Ok(CfgKitApplyRes::Applied { apply_id });
                }
                let path = scope_path(tx, target)?;
                let previous = current_kit(tx, target)?;
                let kit = merge_manual(kit, previous.as_ref().map(|(_, kit)| kit));
                insert_kit(tx, target, apply_id, &kit, previous.as_ref().map(|entry| entry.0), now)?;
                if let ScopeTarget::Library(library) = target
                    && previous.is_none_or(|entry| !entry.1.same_selection(&kit))
                {
                    bump_defaults_version(tx, library, now)?;
                }
                append_level_change(tx, &path, target, &payload, now)?;
                Ok(CfgKitApplyRes::Applied { apply_id })
            })
        }
        KitAction::Undo { apply_id } => vault.write(DbFile::Workspace, |tx| {
            let path = scope_path(tx, target)?;
            let undone = tx.query_row(
                "SELECT undone_utc_ms FROM kit_applies WHERE apply_id = ?1 AND target_id = ?2 AND target_kind = ?3",
                params![apply_id.to_bytes(), target_id.as_bytes(), target.kind()],
                |row| row.get::<_, Option<UtcMs>>(0),
            ).optional()?;
            if matches!(undone, Some(Some(_))) {
                return Ok(CfgKitApplyRes::Undone);
            }
            let Some((_, current)) = current_kit(tx, target)?
                .filter(|entry| entry.0 == apply_id.to_bytes()) else {
                return Err(AppError::new("conflict.state").with_detail("Kit application is not current"));
            };
            mark_kit_undone(tx, apply_id, now)?;
            if let ScopeTarget::Library(library) = target
                && current_kit(tx, target)?.is_none_or(|entry| !entry.1.same_selection(&current))
            {
                bump_defaults_version(tx, library, now)?;
            }
            append_level_change(tx, &path, target, &payload, now)?;
            Ok(CfgKitApplyRes::Undone)
        }),
    }
}

/// Mục tự chỉnh của lượt trước còn nguyên, trừ mục lượt này đặt lại.
fn merge_manual(mut kit: Kit, previous: Option<&Kit>) -> Kit {
    if let Some(previous) = previous {
        let mut manual = previous.manual.clone();
        manual.append(&mut kit.manual);
        kit.manual = manual;
    }
    kit
}
