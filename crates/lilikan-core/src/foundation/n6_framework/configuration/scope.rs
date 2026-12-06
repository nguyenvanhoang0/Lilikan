//! Giải cấu hình trong một snapshot đọc. N2 chụp bộ mặc định khi tạo Truyện.

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;
use uuid::Uuid;

use super::{
    ModuleLevel, RuleLevel, ScopeTarget,
    catalog::{Catalog, FeatureTier, catalog, invalid},
    kit::{Kit, current_kit},
    local::{JOURNAL_ENABLED, LocalSettingSource, read_journal_setting},
    received::read_received,
};
use crate::{
    common::{
        error::AppError,
        id::{LibraryId, StoryId},
    },
    foundation::n1_vault::storage::{DbFile, Vault},
};

/// Yêu cầu cfg_scope_get tại Thư viện, Truyện hoặc Quyển.
#[derive(Debug, Deserialize, Serialize)]
pub struct CfgScopeGetReq {
    /// Đích dùng để giải các lớp và nhận giá trị ghi nhật ký.
    pub target: ScopeTarget,
}

/// Nguồn cung cấp giá trị đã chọn ở từng khóa.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(tag = "kind", content = "target", rename_all = "snake_case")]
pub enum ScopeSource {
    /// Mặc định của danh mục nghiệp vụ.
    Catalog,
    /// Bộ mặc định đã chụp khi tạo Truyện.
    Received(StoryId),
    /// Lựa chọn hoặc bộ công cụ đã áp tại đích.
    Scope(ScopeTarget),
    /// Cấp của một khóa cục bộ thuộc 17 §6.6.
    Local(LocalSettingSource),
}

/// Giá trị tại phạm vi và nơi cung cấp lựa chọn.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct Effective<T> {
    /// Giá trị sau khi áp các lớp và kiểm phụ thuộc.
    pub value: T,
    /// Nơi cung cấp lựa chọn, kể cả khi phụ thuộc làm giảm mức hiệu lực.
    pub source: ScopeSource,
}

/// Cấu hình theo từng khóa; mô-đun thiếu phụ thuộc có mức hiệu lực tắt.
#[derive(Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct CfgScopeGetRes {
    /// Mức hiệu lực của mô-đun sau khi kiểm phụ thuộc.
    pub modules: BTreeMap<String, Effective<ModuleLevel>>,
    /// Trạng thái có thể dùng của từng tính năng.
    pub features: BTreeMap<String, Effective<bool>>,
    /// Thiết lập nghiệp vụ và cờ journal.enabled theo nguồn cục bộ.
    pub settings: BTreeMap<String, Effective<Value>>,
    /// Mức hiệu lực của quy tắc theo phiên bản.
    pub rules: BTreeMap<String, Effective<RulePreference>>,
    /// Phụ thuộc trực tiếp đang tắt, theo mô-đun đã chọn bật.
    pub missing_dependencies: BTreeMap<String, Vec<String>>,
}

pub(super) struct ScopePath {
    pub(super) library: LibraryId,
    pub(super) story: Option<StoryId>,
}

impl ScopePath {
    pub(super) fn scope_id(&self) -> Uuid {
        self.story.map_or(self.library.0, |story| story.0)
    }
}

pub(super) fn scope_path(conn: &Connection, target: ScopeTarget) -> Result<ScopePath, AppError> {
    let id = target.id();
    let object = conn
        .query_row(
            "SELECT kind, lifecycle FROM objects WHERE object_id = ?1",
            [id.as_bytes()],
            |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
        )
        .optional()?;
    let Some((kind, lifecycle)) = object else {
        return Err(AppError::new("notfound.object"));
    };
    if kind != target.kind() {
        return Err(invalid(
            "target",
            "Configuration target kind does not match its ID",
        ));
    }
    match lifecycle.as_str() {
        "active" => {}
        "archived" => return Err(AppError::new("notfound.archived")),
        _ => return Err(AppError::new("notfound.object")),
    }
    let library = match target {
        ScopeTarget::Library(library) => library,
        _ => library_id(conn)?,
    };
    let story = match target {
        ScopeTarget::Library(_) => None,
        ScopeTarget::Story(story) => Some(story),
        ScopeTarget::Volume(_) => Some(StoryId::from_bytes(conn.query_row(
            "SELECT story_id FROM volumes WHERE volume_id = ?1",
            [id.as_bytes()],
            |row| row.get(0),
        )?)),
    };
    Ok(ScopePath { library, story })
}

pub(super) fn library_id(conn: &Connection) -> Result<LibraryId, AppError> {
    Ok(LibraryId::from_bytes(conn.query_row(
        "SELECT scope_id FROM scopes WHERE scope_kind = 'library'",
        [],
        |row| row.get(0),
    )?))
}

/// Mức kiểm tra hiệu lực cùng phiên bản quy tắc trong danh mục.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct RulePreference {
    pub level: RuleLevel,
    pub version: i64,
}

pub(super) struct Selections {
    pub(super) modules: BTreeMap<String, Effective<ModuleLevel>>,
    explicit_modules: BTreeSet<String>,
    pub(super) features: BTreeMap<String, Effective<bool>>,
    pub(super) settings: BTreeMap<String, Effective<Value>>,
    pub(super) rules: BTreeMap<String, Effective<RulePreference>>,
}

pub(super) fn set<T>(
    entries: &mut BTreeMap<String, Effective<T>>,
    key: String,
    value: T,
    source: ScopeSource,
) {
    entries.insert(key, Effective { value, source });
}

impl Selections {
    fn defaults(catalog: &Catalog) -> Self {
        let source = ScopeSource::Catalog;
        Self {
            modules: catalog
                .modules()
                .map(|code| {
                    (
                        code.clone(),
                        Effective {
                            value: ModuleLevel::Off,
                            source,
                        },
                    )
                })
                .collect(),
            explicit_modules: BTreeSet::new(),
            features: BTreeMap::new(),
            settings: catalog
                .settings
                .scope
                .iter()
                .map(|(key, setting)| {
                    (
                        key.clone(),
                        Effective {
                            value: setting.default.clone(),
                            source,
                        },
                    )
                })
                .collect(),
            rules: catalog
                .rules
                .iter()
                .map(|(key, rule)| {
                    (
                        key.clone(),
                        Effective {
                            value: RulePreference {
                                level: rule.default,
                                version: rule.version,
                            },
                            source,
                        },
                    )
                })
                .collect(),
        }
    }

    pub(super) fn set_rule_levels(
        &mut self,
        level: RuleLevel,
        source: ScopeSource,
        raise_only: bool,
    ) {
        for rule in self.rules.values_mut() {
            if !raise_only || level > rule.value.level {
                rule.value.level = level;
                rule.source = source;
            }
        }
    }

    fn apply_pinned_feature_level(&mut self, owner: &str, tier: FeatureTier, source: ScopeSource) {
        if self.explicit_modules.contains(owner) {
            return;
        }
        let minimum = match tier {
            FeatureTier::Core => return,
            FeatureTier::Basic => ModuleLevel::Basic,
            FeatureTier::Adv => ModuleLevel::Adv,
        };
        if let Some(module) = self
            .modules
            .get_mut(owner)
            .filter(|module| module.value < minimum)
        {
            *module = Effective {
                value: minimum,
                source,
            };
        }
    }

    pub(super) fn effective(self, catalog: &Catalog) -> CfgScopeGetRes {
        let selected = self.modules;
        let mut modules = selected.clone();
        // Lặp tới khi các phụ thuộc bắc cầu đều đã phản ánh mức tắt.
        loop {
            let blocked = blocked_modules(catalog, &modules);
            if blocked.is_empty() {
                break;
            }
            for code in blocked {
                if let Some(module) = modules.get_mut(code) {
                    module.value = ModuleLevel::Off;
                }
            }
        }
        let missing_dependencies = catalog
            .dependencies
            .iter()
            .filter(|(code, _)| selected[*code].value != ModuleLevel::Off)
            .filter_map(|(code, dependencies)| {
                let missing: Vec<_> = dependencies
                    .iter()
                    .filter(|dependency| modules[*dependency].value == ModuleLevel::Off)
                    .cloned()
                    .collect();
                (!missing.is_empty()).then(|| (code.clone(), missing))
            })
            .collect();

        let features = catalog
            .features
            .iter()
            .map(|(key, feature)| {
                let module = modules.get(&feature.owner);
                let level = module.map_or(ModuleLevel::Adv, |entry| entry.value);
                let available = match feature.tier {
                    FeatureTier::Core => true,
                    FeatureTier::Basic => level >= ModuleLevel::Basic,
                    FeatureTier::Adv => level == ModuleLevel::Adv,
                };
                let selection = self.features.get(key);
                let source = selection.map_or_else(
                    || module.map_or(ScopeSource::Catalog, |entry| entry.source),
                    |entry| entry.source,
                );
                let value = feature.tier == FeatureTier::Core
                    || (available && selection.map_or(module.is_some(), |entry| entry.value));
                (key.clone(), Effective { value, source })
            })
            .collect();

        CfgScopeGetRes {
            modules,
            features,
            settings: self.settings,
            rules: self.rules,
            missing_dependencies,
        }
    }
}

fn blocked_modules<'a>(
    catalog: &'a Catalog,
    modules: &BTreeMap<String, Effective<ModuleLevel>>,
) -> Vec<&'a String> {
    catalog
        .dependencies
        .iter()
        .filter(|(code, dependencies)| {
            modules[*code].value != ModuleLevel::Off
                && dependencies
                    .iter()
                    .any(|dependency| modules[dependency].value == ModuleLevel::Off)
        })
        .map(|(code, _)| code)
        .collect()
}

/// Đọc giá trị hiệu lực. Đích sai loại trả `input.invalid`, thiếu hoặc lưu trữ trả `notfound.*`.
pub fn cfg_scope_get(vault: &Vault, req: CfgScopeGetReq) -> Result<CfgScopeGetRes, AppError> {
    let catalog = catalog()?;
    vault.read(DbFile::Workspace, |conn| {
        let path = scope_path(conn, req.target)?;
        scope_configuration(conn, catalog, &path, req.target, None)
    })
}

pub(super) fn scope_configuration(
    conn: &Connection,
    catalog: &Catalog,
    path: &ScopePath,
    target: ScopeTarget,
    preview: Option<&Kit>,
) -> Result<CfgScopeGetRes, AppError> {
    let mut result = selections_at(conn, catalog, path, target, preview)?.effective(catalog);
    result.settings.insert(
        JOURNAL_ENABLED.into(),
        read_journal_setting(conn, target, path)?,
    );
    Ok(result)
}

pub(super) fn selections_at(
    conn: &Connection,
    catalog: &Catalog,
    path: &ScopePath,
    target: ScopeTarget,
    preview: Option<&Kit>,
) -> Result<Selections, AppError> {
    let mut selections = Selections::defaults(catalog);
    if let Some(story) = path.story {
        // Truyện cũ chưa có bộ đã nhận vẫn đọc được mặc định Thư viện.
        if !read_received(conn, &mut selections, catalog, story)? {
            selections.apply_scope(conn, catalog, ScopeTarget::Library(path.library), None)?;
        }
        selections.apply_scope(
            conn,
            catalog,
            ScopeTarget::Story(story),
            preview.filter(|_| target == ScopeTarget::Story(story)),
        )?;
        if matches!(target, ScopeTarget::Volume(_)) {
            selections.apply_scope(conn, catalog, target, preview)?;
        }
    } else {
        selections.apply_scope(conn, catalog, target, preview)?;
    }
    Ok(selections)
}

impl Selections {
    pub(super) fn apply_scope(
        &mut self,
        conn: &Connection,
        catalog: &Catalog,
        target: ScopeTarget,
        preview: Option<&Kit>,
    ) -> Result<(), AppError> {
        let id = target.id();
        let source = ScopeSource::Scope(target);
        let stored;
        let kit = if let Some(kit) = preview {
            Some(kit)
        } else {
            stored = current_kit(conn, target)?
                .map(|(_, encoded)| decode::<Kit>(&encoded))
                .transpose()?;
            stored.as_ref()
        };
        if let Some(kit) = kit {
            kit.layer(catalog, self, source)?;
            self.explicit_modules
                .retain(|code| self.modules[code].source != source);
        }
        let args = params![id.as_bytes(), target.kind()];
        // Dòng ghim thắng lớp bộ công cụ. Dòng khác vẫn dùng được nếu bộ không đặt khóa.
        let mut stmt = conn.prepare(
            "SELECT module_code, json_quote(level), pinned FROM module_preferences
             WHERE target_id = ?1 AND target_kind = ?2",
        )?;
        let mut rows = stmt.query(args)?;
        while let Some(row) = rows.next()? {
            let code: String = row.get(0)?;
            let pinned: bool = row.get(2)?;
            if catalog.contains_module(&code) && (pinned || self.modules[&code].source != source) {
                if pinned {
                    self.explicit_modules.insert(code.clone());
                }
                set(
                    &mut self.modules,
                    code,
                    decode(&row.get::<_, String>(1)?)?,
                    source,
                );
            }
        }
        let mut stmt = conn.prepare(
            "SELECT feature_key, enabled, pinned FROM feature_overrides
             WHERE target_id = ?1 AND target_kind = ?2",
        )?;
        let mut rows = stmt.query(args)?;
        while let Some(row) = rows.next()? {
            let key: String = row.get(0)?;
            let Some(feature) = catalog.features.get(&key) else {
                continue;
            };
            let pinned: bool = row.get(2)?;
            let enabled: bool = row.get(1)?;
            if pinned
                || self
                    .features
                    .get(&key)
                    .is_none_or(|entry| entry.source != source)
            {
                set(&mut self.features, key, enabled, source);
                if pinned && enabled {
                    self.apply_pinned_feature_level(&feature.owner, feature.tier, source);
                }
            }
        }
        let mut stmt = conn.prepare(
            "SELECT setting_key, value FROM scope_settings WHERE target_id = ?1 AND target_kind = ?2",
        )?;
        let mut rows = stmt.query(args)?;
        while let Some(row) = rows.next()? {
            let key: String = row.get(0)?;
            if catalog.settings.scope.contains_key(&key) {
                set(
                    &mut self.settings,
                    key,
                    decode(&row.get::<_, String>(1)?)?,
                    source,
                );
            }
        }
        let mut stmt = conn.prepare(
            "SELECT rule_code, json_quote(level), rule_version FROM policy_rules WHERE target_id = ?1 AND target_kind = ?2",
        )?;
        let mut rows = stmt.query(args)?;
        while let Some(row) = rows.next()? {
            let code: String = row.get(0)?;
            let version: i64 = row.get(2)?;
            if catalog
                .rules
                .get(&code)
                .is_some_and(|rule| rule.version == version)
            {
                let level = decode(&row.get::<_, String>(1)?)?;
                set(
                    &mut self.rules,
                    code,
                    RulePreference { level, version },
                    source,
                );
            }
        }
        Ok(())
    }
}

pub(super) fn decode<T: DeserializeOwned>(text: &str) -> Result<T, AppError> {
    serde_json::from_str(text)
        .map_err(|error| AppError::new("db.integrity").with_detail(error.to_string()))
}
