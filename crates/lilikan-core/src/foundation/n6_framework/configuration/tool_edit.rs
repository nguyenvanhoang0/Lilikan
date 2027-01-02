//! Tính các dòng mới của một thao tác đổi công cụ. Không ghi; xem trước và áp cùng gọi vào đây.

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::Connection;

use super::{
    ModuleLevel, ScopeTarget,
    catalog::{Catalog, FeatureTier, invalid},
    kit::Kit,
    library_tools::{JOURNEY, JOURNEY_FEATURE, journey_changes, journey_on},
    received::received_kit,
    scope::{ScopePath, received_at, selections_at},
    tool_rows::{Choice, Draft, ToolRows},
    tools::{ToolsEdit, ToolsState, ToolsTarget},
};
use crate::common::error::AppError;

/// Đích của lượt đổi cùng kết nối đang đọc.
#[derive(Clone, Copy)]
pub(super) struct ToolScope<'a> {
    pub(super) conn: &'a Connection,
    pub(super) catalog: &'a Catalog,
    pub(super) path: &'a ScopePath,
    pub(super) target: ScopeTarget,
}

/// Mô-đun gốc không còn tính năng nào bật, theo mô-đun đang bật và cần nó.
pub(super) type OpenRoots = BTreeMap<String, Vec<String>>;

impl ToolScope<'_> {
    /// Công cụ tại `at` khi đích của lượt đổi giữ `rows`.
    pub(super) fn state_at(
        &self,
        at: ScopeTarget,
        rows: &ToolRows,
    ) -> Result<ToolsState, AppError> {
        let draft = Draft {
            target: self.target,
            rows,
        };
        let selections = selections_at(self.conn, self.catalog, self.path, at, Some(draft))?;
        let mut state = ToolsState {
            missing_dependencies: selections.availability.missing_dependencies,
            ..ToolsState::default()
        };
        for code in self.catalog.modules() {
            state.modules.insert(code.clone(), ModuleLevel::Off);
        }
        // Mức suy từ tính năng đang bật: mô-đun không còn tính năng nào thì coi là tắt.
        for (key, feature) in &self.catalog.features {
            let Some(level) = state.modules.get_mut(&feature.owner) else {
                continue;
            };
            let enabled = selections
                .features
                .get(key)
                .is_some_and(|entry| entry.value);
            if enabled {
                *level = (*level).max(feature.tier.minimum_level());
            }
            state.features.insert(key.clone(), enabled);
        }
        for (code, roots) in open_roots(self.catalog, at, &state) {
            state.missing_dependencies.insert(code, roots);
        }
        Ok(state)
    }

    pub(super) fn state(&self, rows: &ToolRows) -> Result<ToolsState, AppError> {
        self.state_at(self.target, rows)
    }

    /// Các dòng tại đích sau thao tác. Thao tác đã được kiểm bằng [`validate`].
    pub(super) fn edited(&self, rows: &ToolRows, edit: &ToolsEdit) -> Result<ToolRows, AppError> {
        let mut next = rows.clone();
        match edit {
            ToolsEdit::Switch { module, on: false } => {
                if is_on(&self.state(rows)?, module) {
                    pin(&mut next, module, ModuleLevel::Off);
                }
            }
            ToolsEdit::Switch { module, on: true } => {
                if !is_on(&self.state(rows)?, module) {
                    let basic = features_at(self.catalog, module, FeatureTier::Basic).collect();
                    self.choose(&mut next, module, &basic, &BTreeSet::new())?;
                }
            }
            ToolsEdit::Level { module, level } => {
                let state = self.state(rows)?;
                let mut chosen: BTreeSet<&str> = module_features(self.catalog, module)
                    .map(|(key, _)| key)
                    .filter(|key| state.features.get(*key) == Some(&true))
                    .collect();
                let current = chosen.clone();
                if *level == ModuleLevel::Basic {
                    chosen.retain(|key| self.catalog.features[*key].tier == FeatureTier::Basic);
                }
                if chosen.is_empty() {
                    chosen.extend(features_at(self.catalog, module, FeatureTier::Basic));
                }
                if *level == ModuleLevel::Adv {
                    // Phần Cơ bản mà bộ không có cũng bật theo, trừ phần có nguồn đã tắt riêng.
                    let turned_off = self.turned_off(rows)?;
                    chosen.extend(
                        features_at(self.catalog, module, FeatureTier::Basic)
                            .filter(|key| !turned_off.contains(*key)),
                    );
                    chosen.extend(features_at(self.catalog, module, FeatureTier::Adv));
                }
                if chosen != current {
                    self.choose(&mut next, module, &chosen, &current)?;
                }
            }
            ToolsEdit::Reset { module } => {
                let owned = |key: &String| {
                    self.catalog
                        .features
                        .get(key)
                        .is_some_and(|feature| feature.owner == *module)
                };
                next.modules
                    .retain(|code, choice| code != module || !choice.pinned);
                next.features
                    .retain(|key, choice| !owned(key) || !choice.pinned);
                if let Some(kit) = &mut next.kit {
                    kit.manual.retain(|key, _| !owned(key));
                }
            }
            ToolsEdit::Kit {
                base,
                packs,
                keep_received,
                library_journey,
            } => {
                let mut kit = Kit {
                    base: base.clone(),
                    packs: packs.clone(),
                    manual: BTreeMap::new(),
                    policy: None,
                    features: None,
                }
                .sealed(self.catalog)?;
                kit.manual = match next.kit.take() {
                    Some(previous) => previous.manual,
                    None if *keep_received => self.received_choices(&kit)?,
                    None => BTreeMap::new(),
                };
                next.kit = Some(kit);
                if *library_journey {
                    match self.target {
                        ScopeTarget::Library(_) => next.apply(&journey_changes(&next, true)),
                        _ if !journey_on(self.conn, self.catalog, self.path.library)? => {
                            next.journey = Some(true);
                        }
                        _ => {}
                    }
                }
            }
        }
        self.fill_roots(&mut next)?;
        Ok(next)
    }

    /// Phần Truyện đã nhận lúc tạo mà `kit` không cho đúng như vậy, để thêm gói thì giữ nguyên phần đang có.
    fn received_choices(&self, kit: &Kit) -> Result<BTreeMap<String, bool>, AppError> {
        let ScopeTarget::Story(story) = self.target else {
            return Ok(BTreeMap::new());
        };
        let received = received_at(self.conn, self.catalog, self.path.library, story, None)?;
        let received_as = received_kit(self.conn, story, &received)?;
        // Phần của gói tác giả vừa bỏ thì bỏ theo gói.
        let removed: BTreeSet<&String> = received_as
            .iter()
            .flat_map(|named| &named.packs)
            .filter(|pack| !kit.packs.contains(pack))
            .filter_map(|pack| self.catalog.kit_packs.get(pack))
            .flat_map(|pack| &pack.features)
            .collect();
        let named = match received_as {
            Some(named) => named.layer(self.catalog)?.0,
            None => BTreeMap::new(),
        };
        let (layer, _) = kit.layer(self.catalog)?;
        let mut choices = BTreeMap::new();
        for (key, feature) in &self.catalog.features {
            if feature.tier == FeatureTier::Core || key == JOURNEY_FEATURE {
                continue;
            }
            let module_off = received
                .module_choices
                .get(&feature.owner)
                .is_some_and(|choice| choice.value.level() == ModuleLevel::Off);
            let value = received.features.get(key).map(|entry| entry.value);
            // Trước P-F62 «Bật» ghi dòng tắt cho cả phần Nâng cao chưa bộ nào bật; dòng đó không phải tác giả tắt.
            let turned_off = module_off
                || value == Some(false)
                    && (feature.tier == FeatureTier::Basic || named.contains_key(key));
            if value == Some(true) && !module_off {
                if !layer.contains_key(key) && !removed.contains(key) {
                    choices.insert(key.clone(), true);
                }
            } else if turned_off && layer.contains_key(key) {
                choices.insert(key.clone(), false);
            }
        }
        Ok(choices)
    }

    /// Tính năng có một nguồn đặt thẳng là tắt, trong khi mô-đun của nó đang bật.
    fn turned_off(&self, rows: &ToolRows) -> Result<BTreeSet<String>, AppError> {
        let draft = Draft {
            target: self.target,
            rows,
        };
        let selections =
            selections_at(self.conn, self.catalog, self.path, self.target, Some(draft))?;
        let on = self.state(rows)?;
        Ok(selections
            .features
            .into_iter()
            .filter(|(key, entry)| {
                !entry.value
                    && self
                        .catalog
                        .features
                        .get(key)
                        .is_some_and(|feature| is_on(&on, &feature.owner))
            })
            .map(|(key, _)| key)
            .collect())
    }

    /// Ghim đúng tập tính năng đã chọn rồi bật các mô-đun cần có. Mức ghim bật mọi tính năng tới mức đó, nên phần
    /// không chọn mà đang bật, trước hay sau khi ghim, thì có dòng tắt riêng. Phần chưa nguồn nào bật không có dòng,
    /// để gói thêm sau vẫn bật được nó.
    fn choose(
        &self,
        rows: &mut ToolRows,
        module: &str,
        chosen: &BTreeSet<&str>,
        current: &BTreeSet<&str>,
    ) -> Result<(), AppError> {
        let level = chosen
            .iter()
            .map(|key| self.catalog.features[*key].tier.minimum_level())
            .max()
            .unwrap_or(ModuleLevel::Off);
        pin(rows, module, level);
        for key in chosen {
            drop_pinned_feature(rows, key);
        }
        self.enable_roots(rows, module)?;
        let state = self.state(rows)?;
        for (key, _) in module_features(self.catalog, module) {
            let on = current.contains(key) || state.features.get(key) == Some(&true);
            if on && !chosen.contains(key) {
                rows.features.insert(key.to_owned(), Choice::pinned(false));
            }
        }
        Ok(())
    }

    /// Bật các mô-đun mà `module` cần, chỉ bằng dòng ở đích.
    fn enable_roots(&self, rows: &mut ToolRows, module: &str) -> Result<(), AppError> {
        let mut pending: Vec<&String> = self.roots(module).collect();
        while let Some(root) = pending.pop() {
            if !is_on(&self.state(rows)?, root) {
                // Bỏ dấu tắt của tác giả ở đích trước. Phạm vi trên còn tắt thì mới ghim bật ở đích.
                if rows.modules.get(root) == Some(&Choice::pinned(ModuleLevel::Off)) {
                    rows.modules.remove(root);
                }
                if !is_on(&self.state(rows)?, root) {
                    self.enable_basic(rows, root);
                }
            }
            pending.extend(self.roots(root));
        }
        Ok(())
    }

    /// Ghi bù mô-đun gốc không còn tính năng nào trong khi mô-đun cần nó đang bật.
    fn fill_roots(&self, rows: &mut ToolRows) -> Result<(), AppError> {
        // Mỗi vòng bật ít nhất một mô-đun gốc, nên số vòng không quá số mô-đun.
        for _ in self.catalog.modules() {
            let open = open_roots(self.catalog, self.target, &self.state(rows)?);
            let Some(root) = open.values().flatten().next() else {
                return Ok(());
            };
            self.enable_basic(rows, root);
        }
        Err(AppError::new("internal.bug").with_detail("Module dependencies did not settle"))
    }

    fn enable_basic(&self, rows: &mut ToolRows, module: &str) {
        pin(rows, module, ModuleLevel::Basic);
        for key in features_at(self.catalog, module, FeatureTier::Basic) {
            drop_pinned_feature(rows, key);
        }
    }

    fn roots(&self, module: &str) -> impl Iterator<Item = &String> {
        self.catalog.dependencies.get(module).into_iter().flatten()
    }
}

/// Kiểm mã và mức trước khi đọc kho. Sai trả `input.invalid`.
pub(super) fn validate(
    catalog: &Catalog,
    target: ToolsTarget,
    edit: &ToolsEdit,
) -> Result<(), AppError> {
    let module = match edit {
        ToolsEdit::Kit { base, packs, .. } => {
            if matches!(target, ToolsTarget::Volume(_)) {
                return Err(invalid("edit", "A volume follows the kit of its story"));
            }
            return Kit {
                base: base.clone(),
                packs: packs.clone(),
                manual: BTreeMap::new(),
                policy: None,
                features: None,
            }
            .validate(catalog);
        }
        ToolsEdit::Switch { module, .. }
        | ToolsEdit::Level { module, .. }
        | ToolsEdit::Reset { module } => module,
    };
    if !catalog.contains_module(module) {
        return Err(invalid("module", "Unknown optional module"));
    }
    if !Catalog::is_chosen_at(module, target.kind()) {
        return Err(invalid(
            "module",
            "This tool has no choice of its own at this scope",
        ));
    }
    match edit {
        ToolsEdit::Level {
            level: ModuleLevel::Off,
            ..
        } => Err(invalid("level", "Use switch to turn a module off")),
        ToolsEdit::Level {
            level: ModuleLevel::Adv,
            ..
        } if features_at(catalog, module, FeatureTier::Adv)
            .next()
            .is_none() =>
        {
            Err(invalid("level", "Module has no advanced features"))
        }
        _ => Ok(()),
    }
}

/// Mô-đun gốc đang tắt mà mô-đun cần nó vẫn có tính năng bật. Công cụ theo cả Truyện không cần gốc ở Quyển.
pub(super) fn open_roots(catalog: &Catalog, at: ScopeTarget, state: &ToolsState) -> OpenRoots {
    catalog
        .dependencies
        .iter()
        .filter(|(code, _)| Catalog::is_chosen_at(code, at.kind()))
        .filter(|(code, _)| is_on(state, code))
        .filter_map(|(code, roots)| {
            let open: Vec<_> = roots
                .iter()
                .filter(|root| !is_on(state, root))
                .cloned()
                .collect();
            (!open.is_empty()).then(|| (code.clone(), open))
        })
        .collect()
}

/// Mô-đun có dòng ghim, hoặc có khóa trong phần tự chỉnh của bộ, tại đích.
pub(super) fn own_modules(catalog: &Catalog, rows: &ToolRows) -> Vec<String> {
    let pinned = rows
        .modules
        .iter()
        .filter(|(_, choice)| choice.pinned)
        .map(|(code, _)| code);
    let features = rows
        .features
        .iter()
        .filter(|(_, choice)| choice.pinned)
        .map(|(key, _)| key);
    let manual = rows.kit.iter().flat_map(|kit| kit.manual.keys());
    let owners = features
        .chain(manual)
        .filter_map(|key| catalog.features.get(key))
        .map(|feature| &feature.owner);
    let own: BTreeSet<&String> = pinned
        .chain(owners)
        // Công tắc của Thư viện không phải một mục tự chỉnh của mặc định.
        .filter(|code| catalog.contains_module(code) && code.as_str() != JOURNEY)
        .collect();
    own.into_iter().cloned().collect()
}

fn is_on(state: &ToolsState, module: &str) -> bool {
    state
        .modules
        .get(module)
        .is_some_and(|level| *level != ModuleLevel::Off)
}

fn module_features<'a>(
    catalog: &'a Catalog,
    module: &str,
) -> impl Iterator<Item = (&'a str, FeatureTier)> {
    catalog
        .features
        .iter()
        .filter(move |(_, feature)| feature.owner == module && feature.tier != FeatureTier::Core)
        .map(|(key, feature)| (key.as_str(), feature.tier))
}

fn features_at<'a>(
    catalog: &'a Catalog,
    module: &str,
    tier: FeatureTier,
) -> impl Iterator<Item = &'a str> {
    module_features(catalog, module)
        .filter(move |(_, found)| *found == tier)
        .map(|(key, _)| key)
}

fn pin(rows: &mut ToolRows, module: &str, level: ModuleLevel) {
    rows.modules
        .insert(module.to_owned(), Choice::pinned(level));
}

fn drop_pinned_feature(rows: &mut ToolRows, key: &str) {
    if rows.features.get(key).is_some_and(|choice| choice.pinned) {
        rows.features.remove(key);
    }
}
