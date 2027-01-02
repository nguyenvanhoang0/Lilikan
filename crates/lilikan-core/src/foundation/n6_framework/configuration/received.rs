//! Bộ mặc định đã nhận của Truyện (17 §4.1).

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{Connection, OptionalExtension, Transaction, params};

use super::{
    ScopeTarget,
    catalog::{Catalog, FeatureTier, catalog},
    kit::{Kit, current_kit},
    library_tools::{JOURNEY_FEATURE, LOOSE_DRAFTS},
    module::ModulePreference,
    scope::{
        RulePreference, ScopeSource, Selections, decode, library_id, scope_path, selections_at, set,
    },
};
use crate::common::{
    UtcMs,
    error::AppError,
    id::{LibraryId, StoryId},
};

pub(super) const DEFAULTS_VERSION: &str = "cfg.defaults_version";
/// Cách viết, gói và danh sách tính năng của mặc định lúc tạo Truyện. Chỉ để gọi tên và thêm gói; giá trị hiệu lực
/// vẫn ở các dòng theo khóa của bản chụp.
const RECEIVED_KIT: &str = "cfg.received_kit";

/// Nội dung bốn cách viết trước P-F62, để gọi tên bộ của Truyện tạo lúc bản chụp chưa lưu tên.
const KITS_BEFORE_NAMES: [(&str, &[&str]); 4] = [
    ("free", &["idea.quick"]),
    ("mix", &["idea.quick", "wiki.prof", "wiki.rel", "tl.lin"]),
    (
        "plan",
        &[
            "idea.quick",
            "idea.review",
            "wiki.prof",
            "wiki.time",
            "wiki.rel",
            "wiki.relx",
            "tl.lin",
            "tl.world",
            "tl.multi",
            "tl.cal",
        ],
    ),
    ("none", &[]),
];

/// Bộ Truyện nhận lúc tạo: đã lưu tên, hoặc so các tính năng đã nhận với nội dung cũ của bốn cách viết.
/// Không khớp bộ nào trả `None`.
pub(super) fn received_kit(
    conn: &Connection,
    story: StoryId,
    received: &Selections,
) -> Result<Option<Kit>, AppError> {
    let stored: Option<String> = conn
        .query_row(
            "SELECT value FROM story_received_defaults WHERE story_id = ?1 AND setting_key = ?2",
            params![story.to_bytes(), RECEIVED_KIT],
            |row| row.get(0),
        )
        .optional()?;
    if let Some(value) = stored {
        return decode(&value).map(Some);
    }
    let enabled: BTreeSet<&str> = received
        .features
        .iter()
        .filter(|(key, entry)| entry.value && key.as_str() != JOURNEY_FEATURE)
        .map(|(key, _)| key.as_str())
        .collect();
    Ok(KITS_BEFORE_NAMES
        .iter()
        .find(|(_, features)| features.iter().copied().collect::<BTreeSet<_>>() == enabled)
        .map(|(base, features)| Kit {
            base: (*base).to_owned(),
            packs: Vec::new(),
            manual: BTreeMap::new(),
            policy: None,
            features: Some(features.iter().map(|key| (*key).to_owned()).collect()),
        }))
}

fn defaults_version(conn: &Connection, library: LibraryId) -> Result<i64, AppError> {
    let stored: Option<String> = conn
        .query_row(
            "SELECT value FROM scope_settings
         WHERE target_id = ?1 AND target_kind = 'library' AND setting_key = ?2",
            params![library.to_bytes(), DEFAULTS_VERSION],
            |row| row.get(0),
        )
        .optional()?;
    match stored {
        Some(value) => decode(&value),
        None => catalog()?
            .settings
            .scope
            .get(DEFAULTS_VERSION)
            .and_then(|setting| setting.default.as_i64())
            .ok_or_else(|| {
                AppError::new("internal.bug").with_detail("Missing default library version")
            }),
    }
}

pub(super) fn bump_defaults_version(
    tx: &Transaction<'_>,
    library: LibraryId,
    now: UtcMs,
) -> Result<(), AppError> {
    let next = defaults_version(tx, library)?
        .checked_add(1)
        .ok_or_else(|| {
            AppError::new("db.integrity").with_detail("Library defaults version overflow")
        })?;
    tx.execute(
        "INSERT INTO scope_settings (target_id, target_kind, setting_key, value, updated_utc_ms)
         VALUES (?1, 'library', ?2, ?3, ?4)
         ON CONFLICT (target_id, setting_key) DO UPDATE SET
             value = excluded.value, updated_utc_ms = excluded.updated_utc_ms",
        params![library.to_bytes(), DEFAULTS_VERSION, next.to_string(), now],
    )?;
    Ok(())
}

pub(super) fn read_received(
    conn: &Connection,
    selections: &mut Selections,
    catalog: &Catalog,
    story: StoryId,
) -> Result<bool, AppError> {
    let source = ScopeSource::Received(story);
    let mut stmt =
        conn.prepare("SELECT setting_key, value FROM story_received_defaults WHERE story_id = ?1")?;
    let mut rows = stmt.query([story.to_bytes()])?;
    let mut found = false;
    while let Some(row) = rows.next()? {
        found = true;
        let key: String = row.get(0)?;
        let value: String = row.get(1)?;
        if selections.settings.contains_key(&key) {
            set(&mut selections.settings, key, decode(&value)?, source);
        } else if catalog.contains_module(&key) {
            // Bản chụp lưu mức sàn hoặc mức Tắt đã ghim bằng mã mức của DDL v0.
            set(
                &mut selections.module_choices,
                key,
                ModulePreference::from_selection(decode(&value)?),
                source,
            );
        } else if catalog
            .features
            .get(&key)
            .is_some_and(|feature| feature.tier != FeatureTier::Core)
        {
            set(&mut selections.features, key, decode(&value)?, source);
        } else if let Some(rule) = catalog.rules.get(&key) {
            let stored: RulePreference = decode(&value)?;
            if rule.version == stored.version {
                set(&mut selections.rules, key, stored, source);
            }
        }
    }
    Ok(found)
}

/// Chụp bộ mặc định Thư viện trong giao dịch tạo Truyện của N2. Giữ bộ đã nhận khi thử lại.
/// Đọc bộ đếm bền cùng giao dịch với bản chụp. Trả lỗi `db.*` hoặc lỗi cấu hình Thư viện.
pub fn receive_story_defaults(
    tx: &Transaction<'_>,
    story: StoryId,
    now: UtcMs,
) -> Result<(), AppError> {
    let already_received: bool = tx.query_row(
        "SELECT EXISTS (SELECT 1 FROM story_received_defaults WHERE story_id = ?1)",
        [story.to_bytes()],
        |row| row.get(0),
    )?;
    if already_received {
        return Ok(());
    }
    StoryDefaults::current(tx)?.insert(tx, story, now)
}

/// N2 đã kiểm trống trong cùng giao dịch. Lỗi đọc hoặc ghi làm lùi cả lượt Thêm.
pub(in crate::foundation) fn refresh_story_defaults(
    tx: &Transaction<'_>,
    story: StoryId,
    now: UtcMs,
) -> Result<(), AppError> {
    let current = StoryDefaults::current(tx)?;
    if !current.matches(tx, story)? {
        tx.execute(
            "DELETE FROM story_received_defaults WHERE story_id=?1",
            [story.to_bytes()],
        )?;
        current.insert(tx, story, now)?;
    }
    Ok(())
}

struct StoryDefaults {
    version: i64,
    values: BTreeMap<String, String>,
}

impl StoryDefaults {
    fn current(tx: &Transaction<'_>) -> Result<Self, AppError> {
        let catalog = catalog()?;
        let library_id = library_id(tx)?;
        let defaults_version = defaults_version(tx, library_id)?;
        let library = ScopeTarget::Library(library_id);
        let path = scope_path(tx, library)?;
        let selected = selections_at(tx, catalog, &path, library, None)?;
        let mut values = BTreeMap::new();
        let mut save = |key: String,
                        value: Result<String, serde_json::Error>|
         -> Result<(), AppError> {
            let value = value
                .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?;
            values.insert(key, value);
            Ok(())
        };
        // Công tắc của cả Thư viện không thuộc bộ mặc định cho Truyện mới.
        for (key, entry) in selected.settings {
            if key != LOOSE_DRAFTS {
                save(key, Ok(entry.value.to_string()))?;
            }
        }
        for (key, entry) in selected.module_choices {
            save(key, serde_json::to_string(&entry.value.level()))?;
        }
        for (key, entry) in selected.features {
            if key != JOURNEY_FEATURE {
                save(key, serde_json::to_string(&entry.value))?;
            }
        }
        for (key, entry) in selected.rules {
            save(key, serde_json::to_string(&entry.value))?;
        }
        let kit = match current_kit(tx, library)? {
            // Phần tự chỉnh và mức kiểm tra đã nằm ở các dòng trên.
            Some((_, kit)) if kit.features.is_some() => kit,
            Some((_, kit)) => kit.sealed(catalog)?,
            None => Kit::for_new_story(catalog).sealed(catalog)?,
        };
        let kit = Kit {
            manual: BTreeMap::new(),
            policy: None,
            ..kit
        };
        // Qua `Value` để thứ tự khóa giống bản đọc lại từ gói; `matches` so nguyên chuỗi.
        let kit = serde_json::to_value(&kit).map(|kit| kit.to_string());
        save(RECEIVED_KIT.into(), kit)?;
        Ok(Self {
            version: defaults_version,
            values,
        })
    }

    // Số phiên bản chỉ có nghĩa trong kho nguồn. Gói nhập có thể trùng số nhưng khác khóa.
    fn matches(&self, tx: &Transaction<'_>, story: StoryId) -> Result<bool, AppError> {
        let mut stmt = tx.prepare(
            "SELECT setting_key, value, defaults_version
             FROM story_received_defaults WHERE story_id = ?1",
        )?;
        let mut rows = stmt.query([story.to_bytes()])?;
        let mut count = 0;
        while let Some(row) = rows.next()? {
            let key: String = row.get(0)?;
            let value: String = row.get(1)?;
            if row.get::<_, i64>(2)? != self.version || self.values.get(&key) != Some(&value) {
                return Ok(false);
            }
            count += 1;
        }
        Ok(count == self.values.len())
    }

    fn insert(self, tx: &Transaction<'_>, story: StoryId, now: UtcMs) -> Result<(), AppError> {
        let mut stmt = tx.prepare(
            "INSERT INTO story_received_defaults
                 (story_id, setting_key, value, defaults_version, received_utc_ms)
             VALUES (?1, ?2, ?3, ?4, ?5)",
        )?;
        for (key, value) in self.values {
            stmt.execute(params![story.to_bytes(), key, value, self.version, now])?;
        }
        Ok(())
    }
}
