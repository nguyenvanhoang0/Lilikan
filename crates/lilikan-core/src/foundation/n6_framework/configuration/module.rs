//! Bật tắt chỉ tác động tới một lựa chọn và một sự kiện nền (LT-02).

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::{
    ModuleLevel, ScopeTarget,
    catalog::{Catalog, FeatureTier, catalog, invalid},
    library_tools::{JOURNEY, keep_library_tools},
    received::bump_defaults_version,
    scope::{Effective, ScopePath, ScopeSource, scope_path, set},
};
use crate::{
    common::{UtcMs, error::AppError, id::OpId},
    foundation::n1_vault::{
        core_events::{NewCoreEvent, append_core_event},
        storage::{DbFile, Vault},
    },
};

/// Lựa chọn ghi giá trị riêng hoặc bỏ dòng tại đích để theo cấp trên.
#[derive(Debug, Deserialize, Serialize)]
#[serde(untagged)]
pub enum Selection<T> {
    /// Giá trị chọn tại phạm vi hiện tại.
    Explicit(T),
    /// Bỏ lựa chọn riêng, nhận giá trị từ các lớp còn lại.
    Inherited(InheritedChoice),
}

/// Giá trị dây `inherit` dùng khi trở về kế thừa.
#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum InheritedChoice {
    /// Xóa lựa chọn riêng của khóa tại đích.
    Inherit,
}

impl<T> From<T> for Selection<T> {
    fn from(value: T) -> Self {
        Self::Explicit(value)
    }
}

/// Lựa chọn đổi mức mô-đun hoặc bật tắt một tính năng tại đích.
#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ModuleChange {
    /// Đặt mức hoặc bỏ lựa chọn riêng của một mô-đun.
    Module {
        /// Mã mô-đun tùy chọn ở danh mục.
        module_code: String,
        /// Mức riêng hoặc `inherit`.
        level: Selection<ModuleLevel>,
    },
    /// Đặt trạng thái hoặc bỏ lựa chọn riêng của một tính năng.
    Feature {
        /// Mã tính năng ở danh mục.
        feature_key: String,
        /// Trạng thái riêng hoặc `inherit`.
        enabled: Selection<bool>,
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

/// Đặt ghim hoặc xóa dòng của một khóa và ghi sự kiện cùng giao dịch.
/// Khóa sai trả `input.invalid`.
/// Gửi lại op_id trả mốc cũ khi sự kiện còn trong nhật ký.
pub fn cfg_module_set(
    vault: &Vault,
    req: CfgModuleSetReq,
    now: UtcMs,
) -> Result<CfgModuleSetRes, AppError> {
    let catalog = catalog()?;
    let op_id = req.op_id.0.to_string();
    let owner = match &req.change {
        ModuleChange::Module { module_code, .. } => Some(module_code),
        ModuleChange::Feature { feature_key, .. } => catalog
            .features
            .get(feature_key)
            .map(|feature| &feature.owner),
    };
    if owner.is_some_and(|module| !Catalog::is_chosen_at(module, req.target.kind())) {
        return Err(invalid(
            "target",
            "This tool has no choice of its own at this scope",
        ));
    }
    let payload = match &req.change {
        ModuleChange::Module {
            module_code, level, ..
        } => {
            if !catalog.contains_module(module_code) {
                return Err(invalid("module_code", "Unknown optional module"));
            }
            match level {
                Selection::Explicit(level) => {
                    json!({ "op_id": op_id, "module": module_code, "level": level })
                }
                Selection::Inherited(_) => {
                    json!({ "op_id": op_id, "module": module_code, "inherit": true })
                }
            }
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
            match enabled {
                Selection::Explicit(enabled) => {
                    json!({ "op_id": op_id, "module": feature.owner, "feature_key": feature_key, "enabled": enabled })
                }
                Selection::Inherited(_) => {
                    json!({ "op_id": op_id, "module": feature.owner, "feature_key": feature_key, "inherit": true })
                }
            }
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
        if let ScopeTarget::Library(library) = req.target
            && owner.is_none_or(|module| module != JOURNEY)
        {
            keep_library_tools(tx, catalog, library, now)?;
        }
        let id = req.target.id();
        let kind = req.target.kind();
        let changed = match &req.change {
            ModuleChange::Module { module_code, level: Selection::Explicit(level) } => {
                tx.execute(
                    "INSERT INTO module_preferences (target_id, target_kind, module_code, level, pinned, updated_utc_ms)
                     VALUES (?1, ?2, ?3, ?4, 1, ?5)
                     ON CONFLICT (target_id, module_code) DO UPDATE SET
                         level = excluded.level, pinned = excluded.pinned, updated_utc_ms = excluded.updated_utc_ms
                     WHERE module_preferences.level <> excluded.level OR module_preferences.pinned <> excluded.pinned",
                    params![id.as_bytes(), kind, module_code, level.as_str(), now],
                )?
            }
            ModuleChange::Module { module_code, level: Selection::Inherited(_) } => {
                tx.execute(
                    "DELETE FROM module_preferences WHERE target_id = ?1 AND target_kind = ?2 AND module_code = ?3",
                    params![id.as_bytes(), kind, module_code],
                )?
            }
            ModuleChange::Feature { feature_key, enabled: Selection::Explicit(enabled) } => {
                tx.execute(
                    "INSERT INTO feature_overrides (target_id, target_kind, feature_key, enabled, pinned, updated_utc_ms)
                     VALUES (?1, ?2, ?3, ?4, 1, ?5)
                     ON CONFLICT (target_id, feature_key) DO UPDATE SET
                         enabled = excluded.enabled, pinned = excluded.pinned, updated_utc_ms = excluded.updated_utc_ms
                     WHERE feature_overrides.enabled <> excluded.enabled OR feature_overrides.pinned <> excluded.pinned",
                    params![id.as_bytes(), kind, feature_key, enabled, now],
                )?
            }
            ModuleChange::Feature { feature_key, enabled: Selection::Inherited(_) } => {
                tx.execute(
                    "DELETE FROM feature_overrides WHERE target_id = ?1 AND target_kind = ?2 AND feature_key = ?3",
                    params![id.as_bytes(), kind, feature_key],
                )?
            }
        };
        if changed != 0 && let ScopeTarget::Library(library) = req.target {
            bump_defaults_version(tx, library, now)?;
        }
        let event_seq = append_level_change(tx, &path, req.target, &payload, now)?;
        Ok(CfgModuleSetRes { event_seq })
    })
}

pub(super) const LEVEL_CHANGED: &str = "scope.level_changed";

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

/// Lựa chọn mức có thể kế thừa. Ghim Tắt chặn mô-đun và mô-đun phụ thuộc.
#[derive(Clone, Copy)]
pub(super) enum ModulePreference {
    Floor(ModuleLevel),
    Disabled,
}

impl ModulePreference {
    /// Đọc mức ghim của tác giả hoặc mức đã chụp trong bản mặc định.
    pub(super) fn from_selection(level: ModuleLevel) -> Self {
        match level {
            ModuleLevel::Off => Self::Disabled,
            _ => Self::Floor(level),
        }
    }

    /// Mã mức dùng trong kết quả và bản chụp v0.
    pub(super) fn level(self) -> ModuleLevel {
        match self {
            Self::Floor(level) => level,
            Self::Disabled => ModuleLevel::Off,
        }
    }
}

/// Các khóa mô-đun và tính năng do cùng một nguồn tại đích đặt.
#[derive(Default)]
pub(super) struct LayerChoices {
    pub(super) modules: BTreeMap<String, ModuleLevel>,
    pub(super) features: BTreeMap<String, bool>,
}

/// Tách giá trị ghim khỏi lớp do bộ công cụ hoặc mặc định cung cấp.
#[derive(Default)]
pub(super) struct ScopeLayer {
    pub(super) authored: LayerChoices,
    pub(super) suggested: LayerChoices,
}

#[derive(Default)]
pub(super) struct ModuleAvailability {
    pub(super) modules: BTreeMap<String, Effective<ModuleLevel>>,
    pub(super) missing_dependencies: BTreeMap<String, Vec<String>>,
}

/// Giải cấu hình tại một đích từ khóa hiệu lực của cấp trên và lựa chọn riêng đã đọc.
pub(super) fn resolve_scope(
    catalog: &Catalog,
    module_preferences: &mut BTreeMap<String, Effective<ModulePreference>>,
    features: &mut BTreeMap<String, Effective<bool>>,
    layer: ScopeLayer,
    source: ScopeSource,
) -> ModuleAvailability {
    // 17 §4.1: chỉ ghim Tắt mới tạo chặn. Mức gợi ý không chọn tính năng.
    for (code, level) in &layer.authored.modules {
        set(
            module_preferences,
            code.clone(),
            ModulePreference::from_selection(*level),
            source,
        );
    }
    for (key, feature) in &catalog.features {
        if feature.tier == FeatureTier::Core {
            continue;
        }
        let selected_by_module = layer
            .authored
            .modules
            .get(&feature.owner)
            .is_some_and(|&level| level >= feature.tier.minimum_level());
        let local = layer
            .authored
            .features
            .get(key)
            .copied()
            .or_else(|| selected_by_module.then_some(true))
            .or_else(|| layer.suggested.features.get(key).copied());
        if let Some(enabled) = local {
            set(features, key.clone(), enabled, source);
            // Nguồn tại đích có thể mở lại mô-đun của tính năng đã chọn.
            // Các khóa còn lại vẫn nhận giá trị hiệu lực từ cấp trên.
            if enabled
                && module_preferences
                    .get(&feature.owner)
                    .is_some_and(|choice| {
                        choice.source != source
                            && matches!(choice.value, ModulePreference::Disabled)
                    })
            {
                module_preferences.remove(&feature.owner);
            }
        }
    }
    for (code, level) in layer.suggested.modules {
        if level > ModuleLevel::Off
            && module_preferences.get(&code).is_none_or(
                |choice| matches!(choice.value, ModulePreference::Floor(floor) if level > floor),
            )
        {
            set(
                module_preferences,
                code,
                ModulePreference::Floor(level),
                source,
            );
        }
    }

    let mut modules: BTreeMap<_, _> = catalog
        .modules()
        .map(|code| {
            let choice = module_preferences.get(code).map_or(
                Effective {
                    value: ModuleLevel::Off,
                    source: ScopeSource::Catalog,
                },
                |entry| Effective {
                    value: entry.value.level(),
                    source: entry.source,
                },
            );
            (code.clone(), choice)
        })
        .collect();

    let mut blocked: BTreeSet<_> = module_preferences
        .iter()
        .filter_map(|(code, choice)| {
            matches!(choice.value, ModulePreference::Disabled).then_some(code.as_str())
        })
        .collect();
    for (key, choice) in features.iter().filter(|(_, choice)| choice.value) {
        let feature = &catalog.features[key];
        if let Some(module) = modules.get_mut(&feature.owner)
            && !blocked.contains(feature.owner.as_str())
            && feature.tier.minimum_level() > module.value
        {
            *module = Effective {
                value: feature.tier.minimum_level(),
                source: choice.source,
            };
        }
    }

    // Chặn lan theo phụ thuộc trước khi nâng mức mô-đun gốc cho các mô-đun còn bật.
    loop {
        let dependents: Vec<_> = catalog
            .dependencies
            .iter()
            .filter_map(|(code, dependencies)| {
                (!blocked.contains(code.as_str())
                    && dependencies
                        .iter()
                        .any(|dependency| blocked.contains(dependency.as_str())))
                .then_some(code.as_str())
            })
            .collect();
        if dependents.is_empty() {
            break;
        }
        blocked.extend(dependents);
    }

    let mut missing_dependencies = BTreeMap::new();
    for (code, module) in &mut modules {
        if !blocked.contains(code.as_str()) {
            continue;
        }
        if module.value != ModuleLevel::Off
            && let Some(dependencies) = catalog.dependencies.get(code)
        {
            let missing: Vec<_> = dependencies
                .iter()
                .filter(|dependency| blocked.contains(dependency.as_str()))
                .cloned()
                .collect();
            if !missing.is_empty() {
                missing_dependencies.insert(code.clone(), missing);
            }
        }
        module.value = ModuleLevel::Off;
    }

    let mut pending: Vec<_> = modules
        .iter()
        .filter_map(|(code, module)| {
            (module.value != ModuleLevel::Off).then_some((code.clone(), module.source))
        })
        .collect();
    while let Some((code, source)) = pending.pop() {
        for dependency in catalog.dependencies.get(&code).into_iter().flatten() {
            let module = modules.get_mut(dependency);
            if let Some(module) = module.filter(|module| module.value == ModuleLevel::Off) {
                *module = Effective {
                    value: ModuleLevel::Basic,
                    source,
                };
                pending.push((dependency.clone(), source));
            }
        }
    }
    // Cấp con chỉ nhận tính khả dụng, còn lựa chọn đã ghi vẫn nằm trong SQLite.
    for (key, choice) in features {
        if blocked.contains(catalog.features[key].owner.as_str()) {
            choice.value = false;
        }
    }
    ModuleAvailability {
        modules,
        missing_dependencies,
    }
}
