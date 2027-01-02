//! Các dòng quyết định công cụ tại một đích: nạp, so và ghi. Xem trước và áp dùng chung kiểu này.

use std::collections::BTreeMap;

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};

use super::{
    ModuleLevel, ScopeTarget,
    catalog::{Catalog, catalog},
    kit::{Kit, current_kit},
    scope::decode,
};
use crate::common::{UtcMs, error::AppError};

/// Giá trị của một dòng và dấu ghim của tác giả.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub(super) struct Choice<T> {
    pub(super) value: T,
    pub(super) pinned: bool,
}

impl<T> Choice<T> {
    pub(super) fn pinned(value: T) -> Self {
        Self {
            value,
            pinned: true,
        }
    }
}

/// Mọi dòng mức, tính năng và bộ đang áp tại một đích.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub(super) struct ToolRows {
    pub(super) modules: BTreeMap<String, Choice<ModuleLevel>>,
    pub(super) features: BTreeMap<String, Choice<bool>>,
    pub(super) kit: Option<Kit>,
    /// Hành trình viết của Thư viện sau lượt áp ở Truyện. Vắng thì đọc ở kho.
    #[serde(skip)]
    pub(super) journey: Option<bool>,
}

/// Dòng dùng thay dòng đã lưu tại `target` khi giải cấu hình.
#[derive(Clone, Copy)]
pub(super) struct Draft<'a> {
    pub(super) target: ScopeTarget,
    pub(super) rows: &'a ToolRows,
}

/// Một dòng của lượt đổi, lưu ở `items` của sự kiện. Vắng giá trị là không có dòng.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(untagged)]
pub(super) enum RowChange {
    Module {
        module: String,
        old: Option<Choice<ModuleLevel>>,
        new: Option<Choice<ModuleLevel>>,
    },
    Feature {
        feature: String,
        old: Option<Choice<bool>>,
        new: Option<Choice<bool>>,
    },
}

impl RowChange {
    /// Hai lượt chạm cùng một dòng, dù giá trị có giống nhau.
    pub(super) fn same_row(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Module { module: a, .. }, Self::Module { module: b, .. })
            | (Self::Feature { feature: a, .. }, Self::Feature { feature: b, .. }) => a == b,
            _ => false,
        }
    }

    /// Mô-đun có dòng này. Tính năng không còn trong danh mục thì không rõ.
    pub(super) fn owner<'a>(&'a self, catalog: &'a Catalog) -> Option<&'a String> {
        match self {
            Self::Module { module, .. } => Some(module),
            Self::Feature { feature, .. } => {
                catalog.features.get(feature).map(|entry| &entry.owner)
            }
        }
    }

    pub(super) fn reversed(self) -> Self {
        match self {
            Self::Module { module, old, new } => Self::Module {
                module,
                old: new,
                new: old,
            },
            Self::Feature { feature, old, new } => Self::Feature {
                feature,
                old: new,
                new: old,
            },
        }
    }

    fn write(&self, tx: &Transaction<'_>, target: ScopeTarget, now: UtcMs) -> Result<(), AppError> {
        let id = target.id();
        match self {
            Self::Module {
                module,
                new: Some(choice),
                ..
            } => tx.execute(
                "INSERT INTO module_preferences (target_id, target_kind, module_code, level, pinned, updated_utc_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                 ON CONFLICT (target_id, module_code) DO UPDATE SET
                     level = excluded.level, pinned = excluded.pinned, updated_utc_ms = excluded.updated_utc_ms",
                params![id.as_bytes(), target.kind(), module, choice.value.as_str(), choice.pinned, now],
            )?,
            Self::Module { module, new: None, .. } => tx.execute(
                "DELETE FROM module_preferences WHERE target_id = ?1 AND target_kind = ?2 AND module_code = ?3",
                params![id.as_bytes(), target.kind(), module],
            )?,
            Self::Feature {
                feature,
                new: Some(choice),
                ..
            } => tx.execute(
                "INSERT INTO feature_overrides (target_id, target_kind, feature_key, enabled, pinned, updated_utc_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                 ON CONFLICT (target_id, feature_key) DO UPDATE SET
                     enabled = excluded.enabled, pinned = excluded.pinned, updated_utc_ms = excluded.updated_utc_ms",
                params![id.as_bytes(), target.kind(), feature, choice.value, choice.pinned, now],
            )?,
            Self::Feature { feature, new: None, .. } => tx.execute(
                "DELETE FROM feature_overrides WHERE target_id = ?1 AND target_kind = ?2 AND feature_key = ?3",
                params![id.as_bytes(), target.kind(), feature],
            )?,
        };
        Ok(())
    }
}

impl ToolRows {
    /// Chỉ lấy dòng của công cụ có lựa chọn riêng ở đích. Dòng cũ của công cụ khác vẫn nằm trong kho, không dùng.
    pub(super) fn load(conn: &Connection, target: ScopeTarget) -> Result<Self, AppError> {
        let catalog = catalog()?;
        let mut rows = Self::stored(conn, target)?;
        let kind = target.kind();
        rows.modules
            .retain(|module, _| Catalog::is_chosen_at(module, kind));
        rows.features
            .retain(|key, _| catalog.is_feature_chosen_at(key, kind));
        if let Some(kit) = &mut rows.kit {
            kit.manual
                .retain(|key, _| catalog.is_feature_chosen_at(key, kind));
        }
        Ok(rows)
    }

    fn stored(conn: &Connection, target: ScopeTarget) -> Result<Self, AppError> {
        let id = target.id();
        let args = params![id.as_bytes(), target.kind()];
        let mut result = Self {
            kit: current_kit(conn, target)?.map(|(_, kit)| kit),
            ..Self::default()
        };
        let mut stmt = conn.prepare_cached(
            "SELECT module_code, json_quote(level), pinned FROM module_preferences
             WHERE target_id = ?1 AND target_kind = ?2",
        )?;
        let mut rows = stmt.query(args)?;
        while let Some(row) = rows.next()? {
            let value = decode(&row.get::<_, String>(1)?)?;
            let pinned = row.get(2)?;
            result.modules.insert(row.get(0)?, Choice { value, pinned });
        }
        let mut stmt = conn.prepare_cached(
            "SELECT feature_key, enabled, pinned FROM feature_overrides
             WHERE target_id = ?1 AND target_kind = ?2",
        )?;
        let mut rows = stmt.query(args)?;
        while let Some(row) = rows.next()? {
            let value = row.get(1)?;
            let pinned = row.get(2)?;
            result
                .features
                .insert(row.get(0)?, Choice { value, pinned });
        }
        Ok(result)
    }

    /// Có dòng tác giả ghim hoặc bộ áp riêng tại đích này.
    pub(super) fn has_own_choice(&self) -> bool {
        self.kit.is_some()
            || self.modules.values().any(|choice| choice.pinned)
            || self.features.values().any(|choice| choice.pinned)
    }

    /// Các dòng mức và tính năng khác nhau, từ bản này sang `next`.
    pub(super) fn changes_to(&self, next: &Self) -> Vec<RowChange> {
        let modules = changed(&self.modules, &next.modules)
            .into_iter()
            .map(|(module, old, new)| RowChange::Module { module, old, new });
        let features = changed(&self.features, &next.features)
            .into_iter()
            .map(|(feature, old, new)| RowChange::Feature { feature, old, new });
        modules.chain(features).collect()
    }

    pub(super) fn same_kit(&self, other: &Self, catalog: &Catalog) -> Result<bool, AppError> {
        match (&self.kit, &other.kit) {
            (Some(kit), Some(other)) => kit.same_selection(other, catalog),
            (None, None) => Ok(true),
            _ => Ok(false),
        }
    }

    /// Đặt mỗi dòng về giá trị `new` của danh sách.
    pub(super) fn apply(&mut self, changes: &[RowChange]) {
        for change in changes {
            match change {
                RowChange::Module { module, new, .. } => put(&mut self.modules, module, *new),
                RowChange::Feature { feature, new, .. } => put(&mut self.features, feature, *new),
            }
        }
    }

    /// Mỗi dòng đang đúng bằng giá trị `new` của danh sách.
    pub(super) fn matches(&self, changes: &[RowChange]) -> bool {
        changes.iter().all(|change| match change {
            RowChange::Module { module, new, .. } => self.modules.get(module) == new.as_ref(),
            RowChange::Feature { feature, new, .. } => self.features.get(feature) == new.as_ref(),
        })
    }
}

type Changed<T> = (String, Option<Choice<T>>, Option<Choice<T>>);

fn changed<T: Copy + PartialEq>(
    old: &BTreeMap<String, Choice<T>>,
    new: &BTreeMap<String, Choice<T>>,
) -> Vec<Changed<T>> {
    let mut keys: Vec<&String> = old.keys().chain(new.keys()).collect();
    keys.sort_unstable();
    keys.dedup();
    keys.into_iter()
        .map(|key| (key.clone(), old.get(key).copied(), new.get(key).copied()))
        .filter(|(_, old, new)| old != new)
        .collect()
}

fn put<T>(rows: &mut BTreeMap<String, Choice<T>>, key: &str, choice: Option<Choice<T>>) {
    match choice {
        Some(choice) => {
            rows.insert(key.to_owned(), choice);
        }
        None => {
            rows.remove(key);
        }
    }
}

/// Ghi từng dòng về giá trị `new` trong giao dịch của bên gọi.
pub(super) fn write_changes(
    tx: &Transaction<'_>,
    target: ScopeTarget,
    changes: &[RowChange],
    now: UtcMs,
) -> Result<(), AppError> {
    changes
        .iter()
        .try_for_each(|change| change.write(tx, target, now))
}

/// Nội dung một lượt áp bộ theo mã. Mã thiếu trả `db.integrity`.
pub(super) fn kit_by_id(conn: &Connection, apply_id: [u8; 16]) -> Result<Kit, AppError> {
    let encoded: Option<String> = conn
        .query_row(
            "SELECT kit FROM kit_applies WHERE apply_id = ?1",
            [apply_id],
            |row| row.get(0),
        )
        .optional()?;
    decode(&encoded.ok_or_else(|| {
        AppError::new("db.integrity").with_detail("Missing previous kit application")
    })?)
}
