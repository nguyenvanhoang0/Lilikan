//! Xếp lớp bộ công cụ và hoàn tác bằng lịch sử kit_applies (17 §4.1, A10).

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};

use super::{
    RuleLevel, ScopeTarget,
    catalog::{Catalog, FeatureTier, invalid},
    scope::decode,
};
use crate::common::{UtcMs, error::AppError, id::OpId};

/// Bộ công cụ theo bo_cong_cu.schema.json. Khóa tự chỉnh là feature_key.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Kit {
    pub base: String,
    pub packs: Vec<String>,
    #[serde(rename = "man")]
    pub manual: BTreeMap<String, bool>,
    #[serde(rename = "pol")]
    pub policy: Option<RuleLevel>,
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

impl Kit {
    /// Bộ mặc định của Thư viện theo danh mục. Chỉ dùng khi đọc, không ghi vào lịch sử áp.
    pub(super) fn for_new_story(catalog: &Catalog) -> Self {
        Self {
            base: catalog.new_story_kit.base.clone(),
            packs: Vec::new(),
            manual: BTreeMap::new(),
            policy: None,
        }
    }

    pub(super) fn same_selection(&self, other: &Self) -> bool {
        self.base == other.base
            && self.manual == other.manual
            && self.policy == other.policy
            && self.packs.iter().collect::<BTreeSet<_>>()
                == other.packs.iter().collect::<BTreeSet<_>>()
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
        let base = catalog
            .kit_bases
            .get(&self.base)
            .ok_or_else(|| AppError::new("db.integrity").with_detail("Unknown stored kit base"))?;
        let mut features: BTreeMap<_, _> = base
            .features
            .iter()
            .map(|key| (key.as_str(), true))
            .collect();
        let mut policy = base.policy;
        for pack in &self.packs {
            let pack = catalog.kit_packs.get(pack).ok_or_else(|| {
                AppError::new("db.integrity").with_detail("Unknown stored kit pack")
            })?;
            features.extend(pack.features.iter().map(|key| (key.as_str(), true)));
            policy = policy.max(pack.policy);
        }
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
