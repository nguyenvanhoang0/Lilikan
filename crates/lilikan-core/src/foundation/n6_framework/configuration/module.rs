//! Bật tắt chỉ tác động tới một lựa chọn và một sự kiện nền (LT-02).

use rusqlite::{OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::{
    ModuleLevel, ScopeTarget,
    catalog::{FeatureTier, catalog, invalid},
    scope::{ScopePath, scope_path},
};
use crate::{
    common::{UtcMs, error::AppError, id::OpId},
    foundation::n1_vault::{
        core_events::{NewCoreEvent, append_core_event},
        storage::{DbFile, Vault},
    },
};

/// Lựa chọn đổi mức mô-đun hoặc bật tắt một tính năng tại đích.
#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ModuleChange {
    Module {
        module_code: String,
        level: ModuleLevel,
    },
    Feature {
        feature_key: String,
        enabled: bool,
    },
}

/// Yêu cầu cfg_module_set. Giữ op_id khi gửi lại cùng yêu cầu.
#[derive(Debug, Deserialize, Serialize)]
pub struct CfgModuleSetReq {
    pub op_id: OpId,
    pub target: ScopeTarget,
    pub change: ModuleChange,
}

/// Mốc sự kiện bền của lượt đổi cấu hình.
#[derive(Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct CfgModuleSetRes {
    pub event_seq: i64,
}

/// Ghim lựa chọn và ghi một sự kiện trong cùng giao dịch. Khóa sai trả `input.invalid`.
/// Gửi lại op_id trả mốc cũ khi sự kiện còn trong nhật ký.
pub fn cfg_module_set(
    vault: &Vault,
    req: CfgModuleSetReq,
    now: UtcMs,
) -> Result<CfgModuleSetRes, AppError> {
    let catalog = catalog()?;
    let op_id = req.op_id.0.to_string();
    let payload = match &req.change {
        ModuleChange::Module {
            module_code, level, ..
        } => {
            if !catalog.contains_module(module_code) {
                return Err(invalid("module_code", "Unknown optional module"));
            }
            json!({ "op_id": op_id, "module": module_code, "level": level })
        }
        ModuleChange::Feature {
            feature_key,
            enabled,
            ..
        } => {
            let feature = catalog
                .features
                .get(feature_key)
                .filter(|feature| feature.tier != FeatureTier::Core)
                .ok_or_else(|| invalid("feature_key", "Unknown or always enabled feature"))?;
            json!({ "op_id": op_id, "module": feature.owner, "feature_key": feature_key, "enabled": enabled })
        }
    };
    vault.write(DbFile::Workspace, |tx| {
        if let Some(event_seq) = tx.query_row(
            "SELECT seq FROM core_events WHERE event_kind = ?1 AND json_extract(payload, '$.op_id') = ?2",
            params![LEVEL_CHANGED, op_id],
            |row| row.get(0),
        ).optional()? {
            return Ok(CfgModuleSetRes { event_seq });
        }

        let path = scope_path(tx, req.target)?;
        let id = req.target.id();
        let kind = req.target.kind();
        match &req.change {
            ModuleChange::Module { module_code, level } => {
                tx.execute(
                    "INSERT INTO module_preferences (target_id, target_kind, module_code, level, pinned, updated_utc_ms)
                     VALUES (?1, ?2, ?3, ?4, 1, ?5)
                     ON CONFLICT (target_id, module_code) DO UPDATE SET
                         level = excluded.level, pinned = excluded.pinned, updated_utc_ms = excluded.updated_utc_ms",
                    params![id.as_bytes(), kind, module_code, level.as_str(), now],
                )?;
            }
            ModuleChange::Feature { feature_key, enabled } => {
                tx.execute(
                    "INSERT INTO feature_overrides (target_id, target_kind, feature_key, enabled, pinned, updated_utc_ms)
                     VALUES (?1, ?2, ?3, ?4, 1, ?5)
                     ON CONFLICT (target_id, feature_key) DO UPDATE SET
                         enabled = excluded.enabled, pinned = excluded.pinned, updated_utc_ms = excluded.updated_utc_ms",
                    params![id.as_bytes(), kind, feature_key, enabled, now],
                )?;
            }
        }
        let event_seq = append_level_change(tx, &path, req.target, &payload, now)?;
        Ok(CfgModuleSetRes { event_seq })
    })
}

const LEVEL_CHANGED: &str = "scope.level_changed";

pub(super) fn append_level_change(
    tx: &Transaction<'_>,
    path: &ScopePath,
    target: ScopeTarget,
    payload: &Value,
    now: UtcMs,
) -> Result<i64, AppError> {
    append_core_event(
        tx,
        &NewCoreEvent {
            event_kind: LEVEL_CHANGED,
            scope_id: Some(path.scope_id()),
            context_id: None,
            object_id: Some(target.id()),
            object_kind: Some(target.kind()),
            payload: Some(payload),
        },
        now,
    )
}
