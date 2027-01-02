//! Giải cấu hình trong một snapshot đọc. N2 chụp bộ mặc định khi tạo Truyện.

use std::collections::BTreeMap;

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;
use ts_rs::TS;
use uuid::Uuid;

use super::{
    ModuleLevel, RuleLevel, ScopeTarget,
    catalog::{Catalog, FeatureTier, STORY_WIDE, catalog, invalid},
    kit::Kit,
    library_tools::{JOURNEY_FEATURE, LOOSE_DRAFTS, journey_on, set_journey, use_library_tools},
    local::{JOURNAL_ENABLED, LocalSettingSource, read_journal_setting, stored_on_machine},
    module::{ModuleAvailability, ModulePreference, ScopeLayer, resolve_scope},
    received::{DEFAULTS_VERSION, read_received},
    setting::QUOTE_STYLE,
    tool_rows::{Draft, ToolRows},
};
use crate::{
    common::{
        error::AppError,
        id::{LibraryId, StoryId},
    },
    foundation::n1_vault::{
        archive::story_archived,
        storage::{DbFile, Vault},
    },
};

/// Yêu cầu cfg_scope_get tại Thư viện, Truyện hoặc Quyển.
#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export)]
pub struct CfgScopeGetReq {
    /// Đích dùng để giải các lớp và nhận giá trị ghi nhật ký.
    pub target: ScopeTarget,
}

/// Nguồn cung cấp giá trị đã chọn ở từng khóa.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(tag = "kind", content = "target", rename_all = "snake_case")]
#[ts(export)]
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
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[ts(export)]
pub struct Effective<T> {
    /// Giá trị sau khi áp các lớp và kiểm phụ thuộc.
    pub value: T,
    /// Nơi cung cấp lựa chọn, kể cả khi phụ thuộc làm giảm mức hiệu lực.
    pub source: ScopeSource,
}

/// Cấu hình theo từng khóa; mô-đun thiếu phụ thuộc có mức hiệu lực tắt.
#[derive(Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[ts(export)]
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

/// Phạm vi còn dùng. Lưu trữ trả `notfound.archived`; không có, đã xóa vĩnh viễn trả `notfound.object`.
pub(super) fn scope_path(conn: &Connection, target: ScopeTarget) -> Result<ScopePath, AppError> {
    resolve_scope_path(conn, target, false)
}

fn resolve_scope_path(
    conn: &Connection,
    target: ScopeTarget,
    allow_archived: bool,
) -> Result<ScopePath, AppError> {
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
        "archived" if allow_archived => {}
        "archived" if matches!(target, ScopeTarget::Story(_)) => return Err(story_archived(id)),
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
    // Cất Truyện không đổi trạng thái của Quyển (P-G31).
    if let (ScopeTarget::Volume(_), Some(story), false) = (target, story, allow_archived)
        && conn
            .prepare_cached(
                "SELECT 1 FROM objects WHERE object_id = ?1 AND lifecycle = 'archived'",
            )?
            .exists([story.to_bytes()])?
    {
        return Err(story_archived(story.0));
    }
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
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[ts(export)]
pub struct RulePreference {
    pub level: RuleLevel,
    pub version: i64,
}

pub(super) struct Selections {
    pub(super) module_choices: BTreeMap<String, Effective<ModulePreference>>,
    pub(super) availability: ModuleAvailability,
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
            module_choices: BTreeMap::new(),
            availability: ModuleAvailability::default(),
            features: BTreeMap::new(),
            settings: catalog
                .settings
                .scope
                .iter()
                // Hai khóa chỉ của Thư viện: Truyện không nhận và không chụp.
                .filter(|(key, _)| ![DEFAULTS_VERSION, LOOSE_DRAFTS].contains(&key.as_str()))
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

    fn set_rule_levels(&mut self, level: RuleLevel, source: ScopeSource, raise_only: bool) {
        for rule in self.rules.values_mut() {
            if !raise_only || level > rule.value.level {
                rule.value.level = level;
                rule.source = source;
            }
        }
    }

    fn effective(self, catalog: &Catalog) -> CfgScopeGetRes {
        let features = catalog
            .features
            .iter()
            .map(|(key, feature)| {
                let choice = self.features.get(key).cloned().unwrap_or(Effective {
                    value: feature.tier == FeatureTier::Core,
                    source: ScopeSource::Catalog,
                });
                (key.clone(), choice)
            })
            .collect();

        CfgScopeGetRes {
            modules: self.availability.modules,
            features,
            settings: self.settings,
            rules: self.rules,
            missing_dependencies: self.availability.missing_dependencies,
        }
    }
}

/// Đọc giá trị hiệu lực. Ở Thư viện là công cụ của chính Thư viện, không phải mặc định cho Truyện mới;
/// mặc định đọc bằng `read_tools`. Đích sai loại trả `input.invalid`, thiếu hoặc lưu trữ trả `notfound.*`.
pub fn cfg_scope_get(vault: &Vault, req: CfgScopeGetReq) -> Result<CfgScopeGetRes, AppError> {
    let catalog = catalog()?;
    vault.read(DbFile::Workspace, |conn| {
        let path = scope_path(conn, req.target)?;
        let mut result = tools_in_use(conn, catalog, &path, req.target)?.effective(catalog);
        result.settings.insert(
            JOURNAL_ENABLED.into(),
            read_journal_setting(conn, req.target, &path)?,
        );
        Ok(result)
    })
}

/// Công cụ đang dùng được tại một phạm vi.
fn tools_in_use(
    conn: &Connection,
    catalog: &Catalog,
    path: &ScopePath,
    target: ScopeTarget,
) -> Result<Selections, AppError> {
    let mut selections = selections_at(conn, catalog, path, target, None)?;
    if matches!(target, ScopeTarget::Library(_)) {
        use_library_tools(conn, catalog, path, &mut selections)?;
    }
    Ok(selections)
}

/// Đọc khả dụng tính năng từ cùng kết nối với thao tác của bên gọi.
/// Đích sai loại trả `input.invalid`, thiếu hoặc lưu trữ trả `notfound.*`.
pub(crate) fn read_scope_features(
    conn: &Connection,
    target: ScopeTarget,
) -> Result<BTreeMap<String, Effective<bool>>, AppError> {
    let catalog = catalog()?;
    let path = scope_path(conn, target)?;
    Ok(tools_in_use(conn, catalog, &path, target)?
        .effective(catalog)
        .features)
}

/// Đọc một thiết lập nghiệp vụ theo các lớp hiệu lực trong giao dịch của bên gọi.
/// Kho cũ chưa có phạm vi Thư viện dùng mặc định danh mục. Khóa sai trả `internal.bug`.
pub(crate) fn read_scope_setting(
    conn: &Connection,
    target: Option<ScopeTarget>,
    key: &str,
) -> Result<Value, AppError> {
    read_setting(conn, target, key, false)
}

/// Như [`read_scope_setting`] nhưng đọc cả phạm vi ở Lưu trữ, theo đúng lớp đã đặt trước đó.
/// Dành cho đường lưu nội dung: Doc của Chương vẫn dùng được khi Quyển chứa nó ở Lưu trữ.
/// Phạm vi không có hoặc đã xóa vĩnh viễn vẫn trả `notfound.object`.
pub(in crate::foundation) fn read_scope_setting_including_archived(
    conn: &Connection,
    target: Option<ScopeTarget>,
    key: &str,
) -> Result<Value, AppError> {
    read_setting(conn, target, key, true)
}

fn read_setting(
    conn: &Connection,
    target: Option<ScopeTarget>,
    key: &str,
    allow_archived: bool,
) -> Result<Value, AppError> {
    let catalog = catalog()?;
    let value = if let Some(target) = target {
        let path = resolve_scope_path(conn, target, allow_archived)?;
        selections_at(conn, catalog, &path, target, None)?
            .settings
            .remove(key)
            .map(|setting| setting.value)
    } else {
        catalog
            .settings
            .scope
            .get(key)
            .map(|setting| setting.default.clone())
    };
    value.ok_or_else(|| {
        AppError::new("internal.bug").with_detail(format!("Unknown scope setting: {key}"))
    })
}

/// Thêm và sao lưu tự động dùng chung điều kiện trống (17 §6.10).
/// Lịch sử áp bộ vẫn tính sau hoàn tác, còn bản chụp mặc định không phải chỉnh riêng.
pub(in crate::foundation) fn has_story_overrides(
    conn: &Connection,
    story_id: StoryId,
) -> Result<bool, AppError> {
    Ok(conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM scope_settings WHERE target_kind = 'story' AND target_id = ?1)
         OR EXISTS (SELECT 1 FROM module_preferences WHERE target_kind = 'story' AND target_id = ?1)
         OR EXISTS (SELECT 1 FROM feature_overrides WHERE target_kind = 'story' AND target_id = ?1)
         OR EXISTS (SELECT 1 FROM policy_rules WHERE target_kind = 'story' AND target_id = ?1)
         OR EXISTS (SELECT 1 FROM kit_applies WHERE target_kind = 'story' AND target_id = ?1)",
        [story_id.to_bytes()],
        |row| row.get(0),
    )?)
}

pub(super) fn scope_configuration(
    conn: &Connection,
    catalog: &Catalog,
    path: &ScopePath,
    target: ScopeTarget,
    draft: Option<Draft<'_>>,
) -> Result<CfgScopeGetRes, AppError> {
    let mut result = selections_at(conn, catalog, path, target, draft)?.effective(catalog);
    result.settings.insert(
        JOURNAL_ENABLED.into(),
        read_journal_setting(conn, target, path)?,
    );
    Ok(result)
}

/// Cấu hình một Truyện nhận từ Thư viện, chưa tính lựa chọn nào đặt ở Truyện.
pub(super) fn received_at(
    conn: &Connection,
    catalog: &Catalog,
    library: LibraryId,
    story: StoryId,
    draft: Option<Draft<'_>>,
) -> Result<Selections, AppError> {
    let mut selections = starting_selections(conn, catalog)?;
    // Truyện cũ chưa có bộ đã nhận vẫn đọc được mặc định Thư viện.
    if !read_received(conn, &mut selections, catalog, story)? {
        let library = ScopeTarget::Library(library);
        selections.apply_scope(conn, catalog, library, rows_at(conn, library, draft)?)?;
    }
    Ok(selections)
}

fn rows_at(
    conn: &Connection,
    scope: ScopeTarget,
    draft: Option<Draft<'_>>,
) -> Result<ToolRows, AppError> {
    match draft {
        Some(draft) if draft.target == scope => Ok(draft.rows.clone()),
        _ => ToolRows::load(conn, scope),
    }
}

/// Mặc định của danh mục, cùng khóa mà máy này thay.
fn starting_selections(conn: &Connection, catalog: &Catalog) -> Result<Selections, AppError> {
    let mut selections = Selections::defaults(catalog);
    // Khóa này có ở cả máy lẫn Truyện (P-G69): máy thay mặc định danh mục, nên Truyện mới chụp được kiểu của máy
    // và Truyện chưa đặt gì vẫn theo máy.
    if let Some(value) = stored_on_machine(conn, QUOTE_STYLE)? {
        set(
            &mut selections.settings,
            QUOTE_STYLE.into(),
            value,
            ScopeSource::Local(LocalSettingSource::Library),
        );
    }
    Ok(selections)
}

pub(super) fn selections_at(
    conn: &Connection,
    catalog: &Catalog,
    path: &ScopePath,
    target: ScopeTarget,
    draft: Option<Draft<'_>>,
) -> Result<Selections, AppError> {
    let Some(story) = path.story else {
        let mut selections = starting_selections(conn, catalog)?;
        selections.apply_library(conn, catalog, target, rows_at(conn, target, draft)?)?;
        let journey = selections
            .features
            .get(JOURNEY_FEATURE)
            .is_some_and(|entry| entry.value);
        set_journey(&mut selections, path.library, journey);
        return Ok(selections);
    };
    let mut selections = received_at(conn, catalog, path.library, story, draft)?;
    let story = ScopeTarget::Story(story);
    let rows = rows_at(conn, story, draft)?;
    if rows.kit.is_some() {
        // Cách viết áp ở Truyện thay hẳn phần tính năng và mức đã nhận (17 §4.1). Thiết lập khác giữ nguyên.
        selections.module_choices.clear();
        selections.features.clear();
    }
    selections.apply_scope(conn, catalog, story, rows)?;
    if matches!(target, ScopeTarget::Volume(_)) {
        let of_story = StoryWide::take(&selections, catalog);
        selections.apply_scope(conn, catalog, target, rows_at(conn, target, draft)?)?;
        of_story.put(&mut selections);
    }
    let journey = match draft.and_then(|draft| draft.rows.journey) {
        Some(enabled) => enabled,
        None => journey_on(conn, catalog, path.library)?,
    };
    set_journey(&mut selections, path.library, journey);
    Ok(selections)
}

/// Bốn công cụ chạy theo cả Truyện: Quyển giữ nguyên kết quả của Truyện, kể cả khi Quyển tắt Wiki hay Timeline.
struct StoryWide {
    // Mã mô-đun, mức, và mô-đun gốc còn thiếu.
    levels: Vec<(&'static str, Option<Effective<ModuleLevel>>)>,
    missing: Vec<(&'static str, Option<Vec<String>>)>,
    features: Vec<(String, Option<Effective<bool>>)>,
}

impl StoryWide {
    fn take(selections: &Selections, catalog: &Catalog) -> Self {
        let availability = &selections.availability;
        Self {
            levels: STORY_WIDE
                .map(|code| (code, availability.modules.get(code).cloned()))
                .into(),
            missing: STORY_WIDE
                .map(|code| (code, availability.missing_dependencies.get(code).cloned()))
                .into(),
            features: catalog
                .features
                .iter()
                .filter(|(_, feature)| STORY_WIDE.contains(&feature.owner.as_str()))
                .map(|(key, _)| (key.clone(), selections.features.get(key).cloned()))
                .collect(),
        }
    }

    fn put(self, selections: &mut Selections) {
        let availability = &mut selections.availability;
        for (code, level) in self.levels {
            put(&mut availability.modules, code, level);
        }
        for (code, missing) in self.missing {
            put(&mut availability.missing_dependencies, code, missing);
        }
        for (key, choice) in self.features {
            put(&mut selections.features, &key, choice);
        }
    }
}

fn put<T>(entries: &mut BTreeMap<String, T>, key: &str, value: Option<T>) {
    match value {
        Some(value) => {
            entries.insert(key.to_owned(), value);
        }
        None => {
            entries.remove(key);
        }
    }
}

impl Selections {
    /// Đọc trực tiếp Thư viện. Chưa có bộ nào thì đặt bộ mặc định của danh mục bên dưới.
    /// Truyện cũ chưa có bản chụp đọc Thư viện qua `apply_scope` nên không nhận lớp này.
    fn apply_library(
        &mut self,
        conn: &Connection,
        catalog: &Catalog,
        target: ScopeTarget,
        rows: ToolRows,
    ) -> Result<(), AppError> {
        if rows.kit.is_none() {
            let (features, policy) = Kit::for_new_story(catalog).layer(catalog)?;
            let mut layer = ScopeLayer::default();
            layer.suggested.features = features;
            self.set_rule_levels(policy, ScopeSource::Catalog, false);
            self.resolve(catalog, layer, ScopeSource::Catalog);
        }
        // Luôn có một bộ cung cấp lớp gợi ý, nên các dòng chưa ghim không còn hiệu lực.
        self.apply_layer(conn, catalog, target, rows, false)
    }

    pub(super) fn resolve(&mut self, catalog: &Catalog, layer: ScopeLayer, source: ScopeSource) {
        self.availability = resolve_scope(
            catalog,
            &mut self.module_choices,
            &mut self.features,
            layer,
            source,
        );
    }

    fn apply_scope(
        &mut self,
        conn: &Connection,
        catalog: &Catalog,
        target: ScopeTarget,
        rows: ToolRows,
    ) -> Result<(), AppError> {
        // Bộ đang áp cung cấp lớp gợi ý. Khi thiếu bộ đó, dùng các dòng mặc định đã có.
        let read_unpinned = rows.kit.is_none();
        self.apply_layer(conn, catalog, target, rows, read_unpinned)
    }

    fn apply_layer(
        &mut self,
        conn: &Connection,
        catalog: &Catalog,
        target: ScopeTarget,
        rows: ToolRows,
        read_unpinned: bool,
    ) -> Result<(), AppError> {
        let id = target.id();
        let source = ScopeSource::Scope(target);
        let mut layer = ScopeLayer::default();
        if let Some(kit) = &rows.kit {
            let (features, policy) = kit.layer(catalog)?;
            layer.suggested.features = features;
            self.set_rule_levels(
                policy,
                source,
                matches!(target, ScopeTarget::Volume(_)) && kit.policy.is_none(),
            );
        }
        for (code, choice) in rows.modules {
            if catalog.contains_module(&code) {
                if choice.pinned {
                    layer.authored.modules.insert(code, choice.value);
                } else if read_unpinned {
                    layer.suggested.modules.insert(code, choice.value);
                }
            }
        }
        for (key, choice) in rows.features {
            if catalog
                .features
                .get(&key)
                .is_some_and(|feature| feature.tier != FeatureTier::Core)
            {
                if choice.pinned {
                    layer.authored.features.insert(key, choice.value);
                } else if read_unpinned {
                    layer.suggested.features.insert(key, choice.value);
                }
            }
        }
        let args = params![id.as_bytes(), target.kind()];
        self.resolve(catalog, layer, source);
        let mut stmt = conn.prepare(
            "SELECT setting_key, value FROM scope_settings WHERE target_id = ?1 AND target_kind = ?2",
        )?;
        let mut rows = stmt.query(args)?;
        while let Some(row) = rows.next()? {
            let key: String = row.get(0)?;
            if self.settings.contains_key(&key) {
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
