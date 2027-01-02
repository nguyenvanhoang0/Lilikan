//! Xếp lớp bộ công cụ và hoàn tác bằng lịch sử kit_applies (17 §4.1, A10).

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use serde_json::json;

use super::{
    RuleLevel, ScopeTarget,
    catalog::{Catalog, FeatureTier, KitLayer, catalog, invalid},
    library_tools::keep_library_tools,
    module::append_level_change,
    received::bump_defaults_version,
    scope::{CfgScopeGetRes, decode, scope_configuration, scope_path},
    tool_rows::{Draft, ToolRows},
};
use crate::{
    common::{UtcMs, error::AppError, id::OpId},
    foundation::n1_vault::storage::{DbFile, Vault},
};

/// Bộ công cụ theo bo_cong_cu.schema.json. Khóa tự chỉnh là feature_key.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Kit {
    pub base: String,
    pub packs: Vec<String>,
    #[serde(rename = "man")]
    pub manual: BTreeMap<String, bool>,
    #[serde(rename = "pol")]
    pub policy: Option<RuleLevel>,
    /// Tính năng của cách viết và gói lúc áp (P-F62). Vắng ở lượt cũ: đọc theo danh mục.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub features: Option<Vec<String>>,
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
            let mut rows = ToolRows::load(conn, target)?;
            rows.kit = Some(merge_manual(kit, rows.kit.as_ref()).sealed(catalog)?);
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
                let kit = merge_manual(kit, previous.as_ref().map(|(_, kit)| kit)).sealed(catalog)?;
                if let ScopeTarget::Library(library) = target {
                    keep_library_tools(tx, catalog, library, now)?;
                }
                let changed = match &previous {
                    Some((_, previous)) => !previous.same_selection(&kit, catalog)?,
                    None => true,
                };
                insert_kit(tx, target, apply_id, &kit, previous.as_ref().map(|entry| entry.0), now)?;
                if let ScopeTarget::Library(library) = target
                    && changed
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
                return Ok(CfgKitApplyRes::Undone { apply_id });
            }
            let Some((_, current)) = current_kit(tx, target)?
                .filter(|entry| entry.0 == apply_id.to_bytes()) else {
                return Err(AppError::new("conflict.state").with_detail("Kit application is not current"));
            };
            if let ScopeTarget::Library(library) = target {
                keep_library_tools(tx, catalog, library, now)?;
            }
            mark_kit_undone(tx, apply_id, now)?;
            if let ScopeTarget::Library(library) = target {
                let same = match current_kit(tx, target)? {
                    Some((_, kit)) => kit.same_selection(&current, catalog)?,
                    None => false,
                };
                if !same {
                    bump_defaults_version(tx, library, now)?;
                }
            }
            append_level_change(tx, &path, target, &payload, now)?;
            Ok(CfgKitApplyRes::Undone { apply_id })
        }),
    }
}

/// Thêm một lượt áp vào lịch sử, nối với lượt đang áp trước nó.
pub(super) fn insert_kit(
    tx: &Transaction<'_>,
    target: ScopeTarget,
    apply_id: OpId,
    kit: &Kit,
    previous: Option<[u8; 16]>,
    now: UtcMs,
) -> Result<(), AppError> {
    let encoded = serde_json::to_string(kit)
        .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?;
    tx.execute(
        "INSERT INTO kit_applies (apply_id, target_id, target_kind, kit, prev_apply_id, applied_utc_ms)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![apply_id.to_bytes(), target.id().as_bytes(), target.kind(), encoded, previous, now],
    )?;
    Ok(())
}

/// Đánh dấu đã hoàn tác; hàng cũ giữ nguyên nội dung để lượt trước nó có hiệu lực lại.
pub(super) fn mark_kit_undone(
    tx: &Transaction<'_>,
    apply_id: OpId,
    now: UtcMs,
) -> Result<(), AppError> {
    tx.execute(
        "UPDATE kit_applies SET undone_utc_ms = ?2 WHERE apply_id = ?1",
        params![apply_id.to_bytes(), now],
    )?;
    Ok(())
}

pub(super) fn current_kit(
    conn: &Connection,
    target: ScopeTarget,
) -> Result<Option<([u8; 16], Kit)>, AppError> {
    let id = target.id();
    let row: Option<([u8; 16], String)> = conn
        .query_row(
            "SELECT current.apply_id, current.kit FROM kit_applies current
             WHERE current.target_id = ?1 AND current.target_kind = ?2
               AND current.undone_utc_ms IS NULL
               AND NOT EXISTS (SELECT 1 FROM kit_applies next
                   WHERE next.prev_apply_id = current.apply_id AND next.undone_utc_ms IS NULL)",
            params![id.as_bytes(), target.kind()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    row.map(|(id, encoded)| Ok((id, decode(&encoded)?)))
        .transpose()
}

pub(super) fn merge_manual(mut kit: Kit, previous: Option<&Kit>) -> Kit {
    if let Some(previous) = previous {
        let mut manual = previous.manual.clone();
        manual.append(&mut kit.manual);
        kit.manual = manual;
    }
    kit
}

impl Kit {
    /// Bộ mặc định của Thư viện theo danh mục. Chỉ dùng khi đọc, không ghi vào lịch sử áp.
    pub(super) fn for_new_story(catalog: &Catalog) -> Self {
        Self {
            base: catalog.new_story_kit.base.clone(),
            packs: Vec::new(),
            manual: BTreeMap::new(),
            policy: None,
            features: None,
        }
    }

    /// Cùng cách viết, gói, mục tự chỉnh và cùng danh sách tính năng đã áp.
    pub(super) fn same_selection(&self, other: &Self, catalog: &Catalog) -> Result<bool, AppError> {
        Ok(self.base == other.base
            && self.manual == other.manual
            && self.policy == other.policy
            && self.packs.iter().collect::<BTreeSet<_>>()
                == other.packs.iter().collect::<BTreeSet<_>>()
            && self.kit_features(catalog)? == other.kit_features(catalog)?)
    }

    /// Chụp nội dung bộ theo danh mục của bản app đang áp, để bản sau đổi bộ thì phạm vi này không đổi theo.
    pub(super) fn sealed(mut self, catalog: &Catalog) -> Result<Self, AppError> {
        self.features = None;
        let features = self
            .kit_features(catalog)?
            .into_iter()
            .map(str::to_owned)
            .collect();
        self.features = Some(features);
        Ok(self)
    }

    /// Lớp của cách viết rồi tới các gói. Mã lạ trong kho trả `db.integrity`.
    fn layers<'a>(&self, catalog: &'a Catalog) -> Result<Vec<&'a KitLayer>, AppError> {
        let base = catalog
            .kit_bases
            .get(&self.base)
            .ok_or_else(|| AppError::new("db.integrity").with_detail("Unknown stored kit base"))?;
        let mut layers = vec![base];
        for pack in &self.packs {
            layers.push(catalog.kit_packs.get(pack).ok_or_else(|| {
                AppError::new("db.integrity").with_detail("Unknown stored kit pack")
            })?);
        }
        Ok(layers)
    }

    fn kit_features<'a>(&'a self, catalog: &'a Catalog) -> Result<BTreeSet<&'a str>, AppError> {
        Ok(match &self.features {
            Some(features) => features.iter().map(String::as_str).collect(),
            None => self
                .layers(catalog)?
                .into_iter()
                .flat_map(|layer| &layer.features)
                .map(String::as_str)
                .collect(),
        })
    }

    pub(super) fn validate(&self, catalog: &Catalog) -> Result<(), AppError> {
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
    ) -> Result<(BTreeMap<String, bool>, RuleLevel), AppError> {
        let policy = self
            .layers(catalog)?
            .into_iter()
            .map(|layer| layer.policy)
            .max()
            .unwrap_or(RuleLevel::Off);
        let mut features: BTreeMap<_, _> = self
            .kit_features(catalog)?
            .into_iter()
            .map(|key| (key, true))
            .collect();
        features.extend(
            self.manual
                .iter()
                .map(|(key, &enabled)| (key.as_str(), enabled)),
        );

        let features = features
            .into_iter()
            .filter(|(key, _)| {
                catalog
                    .features
                    .get(*key)
                    .is_some_and(|feature| feature.tier != FeatureTier::Core)
            })
            .map(|(key, enabled)| (key.to_owned(), enabled))
            .collect();
        Ok((features, self.policy.unwrap_or(policy)))
    }
}
