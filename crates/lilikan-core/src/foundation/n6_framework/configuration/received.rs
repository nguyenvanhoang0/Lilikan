//! Bộ mặc định đã nhận của Truyện (17 §4.1).

use rusqlite::{Connection, Transaction, params};

use super::{
    ScopeTarget,
    catalog::{Catalog, catalog},
    scope::{
        RulePreference, ScopeSource, Selections, decode, library_id, scope_path, selections_at, set,
    },
};
use crate::common::{UtcMs, error::AppError, id::StoryId};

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
        if catalog.settings.scope.contains_key(&key) {
            set(&mut selections.settings, key, decode(&value)?, source);
        } else if catalog.contains_module(&key) {
            set(&mut selections.modules, key, decode(&value)?, source);
        } else if catalog.features.contains_key(&key) {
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
/// Trả lỗi `db.*` hoặc lỗi cấu hình Thư viện. Bên tạo truyền bộ đếm đổi mặc định Thư viện,
/// với 0 khi Thư viện chưa đặt mặc định (17 §4.1).
pub fn receive_story_defaults(
    tx: &Transaction<'_>,
    story: StoryId,
    defaults_version: i64,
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
    let catalog = catalog()?;
    let library = ScopeTarget::Library(library_id(tx)?);
    let path = scope_path(tx, library)?;
    let selected = selections_at(tx, catalog, &path, library, None)?;
    let mut stmt = tx.prepare(
        "INSERT INTO story_received_defaults (story_id, setting_key, value, defaults_version, received_utc_ms)
         VALUES (?1, ?2, ?3, ?4, ?5)",
    )?;
    let mut save =
        |key: String, value: Result<String, serde_json::Error>| -> Result<(), AppError> {
            let value = value
                .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?;
            stmt.execute(params![story.to_bytes(), key, value, defaults_version, now])?;
            Ok(())
        };
    for (key, entry) in selected.settings {
        save(key, Ok(entry.value.to_string()))?;
    }
    for (key, entry) in selected.modules {
        save(key, serde_json::to_string(&entry.value))?;
    }
    for (key, entry) in selected.features {
        save(key, serde_json::to_string(&entry.value))?;
    }
    for (key, entry) in selected.rules {
        save(key, serde_json::to_string(&entry.value))?;
    }
    Ok(())
}
