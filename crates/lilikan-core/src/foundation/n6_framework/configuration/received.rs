//! Bộ mặc định đã nhận của Truyện (17 §4.1).

use std::collections::BTreeMap;

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde_json::Value;

use super::{
    ScopeTarget,
    catalog::{Catalog, FeatureTier, catalog},
    language::interface_language,
    module::ModulePreference,
    scope::{
        RulePreference, ScopeSource, Selections, decode, library_id, scope_path, selections_at, set,
    },
    setting::LANG_DEFAULT,
};
use crate::common::{
    UtcMs,
    core_text::TextLanguage,
    error::AppError,
    id::{LibraryId, StoryId},
};

pub(super) const DEFAULTS_VERSION: &str = "cfg.defaults_version";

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
        let interface = interface_language(tx)?;
        let mut save = |key: String,
                        value: Result<String, serde_json::Error>|
         -> Result<(), AppError> {
            let value = value
                .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?;
            values.insert(key, value);
            Ok(())
        };
        for (key, entry) in selected.settings {
            // Truyện mới viết bằng ngôn ngữ của giao diện, trừ khi Thư viện đã đặt ngôn ngữ khác (P-U06 ca 4).
            let follows_interface = key == LANG_DEFAULT && entry.source == ScopeSource::Catalog;
            let value = match interface {
                TextLanguage::English if follows_interface => Value::from(interface.tag()),
                _ => entry.value,
            };
            save(key, Ok(value.to_string()))?;
        }
        for (key, entry) in selected.module_choices {
            save(key, serde_json::to_string(&entry.value.level()))?;
        }
        for (key, entry) in selected.features {
            save(key, serde_json::to_string(&entry.value))?;
        }
        for (key, entry) in selected.rules {
            save(key, serde_json::to_string(&entry.value))?;
        }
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
