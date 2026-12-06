//! Xếp lớp bộ công cụ và hoàn tác bằng lịch sử kit_applies (17 §4.1, A10).

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_json::json;

use super::{
    ModuleLevel, RuleLevel, ScopeTarget,
    catalog::{Catalog, FeatureTier, catalog, invalid},
    module::append_level_change,
    scope::{
        CfgScopeGetRes, Effective, ScopeSource, Selections, decode, scope_configuration, scope_path,
    },
};
use crate::{
    common::{UtcMs, error::AppError, id::OpId},
    foundation::n1_vault::storage::{DbFile, Vault},
};

/// Bộ công cụ theo bo_cong_cu.schema.json. Khóa tự chỉnh là feature_key.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Kit {
    pub base: String,
    pub packs: Vec<String>,
    #[serde(rename = "man")]
    pub manual: BTreeMap<String, bool>,
    #[serde(rename = "pol")]
    pub policy: Option<RuleLevel>,
}

/// Xem trước, áp, hoặc hoàn tác lượt đang áp tại đích.
#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum KitAction {
    Preview { kit: Kit },
    Apply { kit: Kit },
    Undo { apply_id: OpId },
}

/// Yêu cầu cfg_kit_apply. Lượt áp dùng op_id làm mã lượt.
#[derive(Debug, Deserialize, Serialize)]
pub struct CfgKitApplyReq {
    pub op_id: OpId,
    pub target: ScopeTarget,
    pub action: KitAction,
}

/// Giá trị xem trước hoặc mã lượt áp đã thay đổi.
#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum CfgKitApplyRes {
    Preview { configuration: CfgScopeGetRes },
    Applied { apply_id: OpId },
    Undone { apply_id: OpId },
}

/// Xem trước chỉ đọc. Áp/hoàn tác ghi lịch sử và sự kiện cùng giao dịch.
/// Mã bộ/lựa chọn sai trả `input.invalid`; lượt không còn ở đầu trả `conflict.state`.
pub fn cfg_kit_apply(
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
            let kit = keep_manual(conn, target, kit)?;
            let configuration = scope_configuration(conn, catalog, &path, target, Some(&kit))?;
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
                let kit = merge_manual(kit, previous.as_ref())?;
                let encoded = serde_json::to_string(&kit)
                    .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?;
                tx.execute(
                    "INSERT INTO kit_applies (apply_id, target_id, target_kind, kit, prev_apply_id, applied_utc_ms)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                    params![apply_id.to_bytes(), target_id.as_bytes(), target.kind(), encoded,
                        previous.map(|entry| entry.0), now],
                )?;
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
            match undone {
                Some(Some(_)) => return Ok(CfgKitApplyRes::Undone { apply_id }),
                Some(None) if current_kit(tx, target)?.is_some_and(|entry| entry.0 == apply_id.to_bytes()) => {}
                _ => return Err(AppError::new("conflict.state").with_detail("Kit application is not current")),
            }
            tx.execute(
                "UPDATE kit_applies SET undone_utc_ms = ?2 WHERE apply_id = ?1",
                params![apply_id.to_bytes(), now],
            )?;
            append_level_change(tx, &path, target, &payload, now)?;
            Ok(CfgKitApplyRes::Undone { apply_id })
        }),
    }
}

pub(super) fn current_kit(
    conn: &Connection,
    target: ScopeTarget,
) -> Result<Option<([u8; 16], String)>, AppError> {
    let id = target.id();
    Ok(conn
        .query_row(
            "SELECT current.apply_id, current.kit FROM kit_applies current
             WHERE current.target_id = ?1 AND current.target_kind = ?2
               AND current.undone_utc_ms IS NULL
               AND NOT EXISTS (SELECT 1 FROM kit_applies next
                   WHERE next.prev_apply_id = current.apply_id AND next.undone_utc_ms IS NULL)",
            params![id.as_bytes(), target.kind()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?)
}

fn keep_manual(conn: &Connection, target: ScopeTarget, kit: Kit) -> Result<Kit, AppError> {
    merge_manual(kit, current_kit(conn, target)?.as_ref())
}

fn merge_manual(mut kit: Kit, previous: Option<&([u8; 16], String)>) -> Result<Kit, AppError> {
    if let Some((_, previous)) = previous {
        let mut manual = decode::<Kit>(previous)?.manual;
        manual.append(&mut kit.manual);
        kit.manual = manual;
    }
    Ok(kit)
}

impl Kit {
    fn validate(&self, catalog: &Catalog) -> Result<(), AppError> {
        if !catalog.kit_bases.contains_key(&self.base) {
            return Err(invalid("base", "Unknown kit base"));
        }
        let mut seen = BTreeSet::new();
        if self
            .packs
            .iter()
            .any(|pack| !catalog.kit_packs.contains_key(pack) || !seen.insert(pack))
        {
            return Err(invalid("packs", "Unknown or duplicate kit pack"));
        }
        if self.manual.keys().any(|key| {
            catalog
                .features
                .get(key)
                .is_none_or(|feature| feature.tier == FeatureTier::Core)
        }) {
            return Err(invalid("man", "Unknown or always enabled kit feature"));
        }
        Ok(())
    }

    pub(super) fn layer(
        &self,
        catalog: &Catalog,
        selections: &mut Selections,
        source: ScopeSource,
    ) -> Result<(), AppError> {
        let base = catalog
            .kit_bases
            .get(&self.base)
            .ok_or_else(|| AppError::new("db.integrity").with_detail("Unknown stored kit base"))?;
        let mut features: BTreeSet<_> = base.features.iter().map(String::as_str).collect();
        let mut policy = base.policy;
        for pack in &self.packs {
            let pack = catalog.kit_packs.get(pack).ok_or_else(|| {
                AppError::new("db.integrity").with_detail("Unknown stored kit pack")
            })?;
            features.extend(pack.features.iter().map(String::as_str));
            policy = policy.max(pack.policy);
        }
        for (key, enabled) in &self.manual {
            if *enabled {
                features.insert(key);
            } else {
                features.remove(key.as_str());
            }
        }

        let mut levels: BTreeMap<&str, ModuleLevel> = BTreeMap::new();
        for key in &features {
            let Some(feature) = catalog.features.get(*key) else {
                continue;
            };
            if catalog.contains_module(&feature.owner) {
                let level = match feature.tier {
                    FeatureTier::Core => continue,
                    FeatureTier::Basic => ModuleLevel::Basic,
                    FeatureTier::Adv => ModuleLevel::Adv,
                };
                let current = levels.entry(&feature.owner).or_insert(ModuleLevel::Off);
                *current = (*current).max(level);
            }
        }
        let mut pending: Vec<_> = levels.keys().copied().collect();
        while let Some(module) = pending.pop() {
            for dependency in catalog.dependencies.get(module).into_iter().flatten() {
                if !levels.contains_key(dependency.as_str()) {
                    levels.insert(dependency, ModuleLevel::Basic);
                    pending.push(dependency);
                    // Bật kèm luồng Cơ bản của mô-đun ở cột Cần.
                    features.extend(catalog.features.iter().filter_map(|(key, feature)| {
                        (feature.owner == *dependency
                            && feature.tier == FeatureTier::Basic
                            && self.manual.get(key) != Some(&false))
                        .then_some(key.as_str())
                    }));
                }
            }
        }

        let volume = matches!(source, ScopeSource::Scope(ScopeTarget::Volume(_)));
        for (code, module) in &mut selections.modules {
            if volume {
                // Gói của Quyển chỉ đặt các khóa đã chọn và có thể mở thêm công cụ.
                if let Some(&level) = levels.get(code.as_str()) {
                    *module = Effective {
                        value: level.max(module.value),
                        source,
                    };
                }
            } else {
                *module = Effective {
                    value: levels
                        .get(code.as_str())
                        .copied()
                        .unwrap_or(ModuleLevel::Off),
                    source,
                };
            }
        }
        for (key, feature) in &catalog.features {
            if feature.tier == FeatureTier::Core {
                continue;
            }
            let enabled = features.contains(key.as_str());
            let selected = enabled || self.manual.contains_key(key);
            let set_by_full_kit = !volume
                && (!catalog.contains_module(&feature.owner)
                    || levels.contains_key(feature.owner.as_str()));
            if selected || set_by_full_kit {
                selections.features.insert(
                    key.clone(),
                    Effective {
                        value: enabled,
                        source,
                    },
                );
            }
        }
        selections.set_rule_levels(
            self.policy.unwrap_or(policy),
            source,
            volume && self.policy.is_none(),
        );
        Ok(())
    }
}
