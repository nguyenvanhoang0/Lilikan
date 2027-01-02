//! Chép mọi thiết lập của máy ra khỏi một kho và ghi lại vào kho khác (P-G11, ca 10, 10b).

use std::{collections::BTreeMap, path::Path};

use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use super::{
    catalog::catalog,
    local::{JOURNAL_ENABLED, matches_local_setting},
    scope::decode,
};
use crate::{
    common::{UtcMs, error::AppError},
    foundation::n1_vault::storage::{DbFile, Vault},
};

/// Lựa chọn «Ghi hoạt động» riêng của một Truyện hay Quyển.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
struct ScopedSetting {
    key: String,
    target_kind: String,
    target_id: Uuid,
    value: Value,
}

/// Mọi thiết lập của máy mà một kho đang giữ; khóa vắng là đang dùng mặc định.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct MachineSettings {
    values: BTreeMap<String, Value>,
    scoped: Vec<ScopedSetting>,
}

impl MachineSettings {
    /// Chỉ giữ thiết lập hiển thị (`ui.*`, `ed.*`), để mang sang một kho khác.
    pub fn display_only(mut self) -> Self {
        self.values
            .retain(|key, _| key.starts_with("ui.") || key.starts_with("ed."));
        self.scoped.clear();
        self
    }

    /// Giá trị chữ của một khóa, rỗng khi chưa đặt.
    pub fn text(&self, key: &str) -> Option<&str> {
        self.values
            .get(key)
            .and_then(Value::as_str)
            .filter(|text| !text.is_empty())
    }
}

/// Đọc mọi thiết lập của máy trong kho đang mở.
pub fn cfg_machine_settings(vault: &Vault) -> Result<MachineSettings, AppError> {
    vault.read(DbFile::Workspace, read_settings)
}

/// Đọc từ bản làm việc đang đóng của kho `vault_id`, có thể đã hỏng: hỏng đúng phần này thì trả lỗi của SQLite.
pub fn cfg_machine_settings_closed(
    directory: &Path,
    vault_id: Uuid,
) -> Result<MachineSettings, AppError> {
    Vault::read_closed(directory, vault_id, read_settings)
}

fn read_settings(conn: &Connection) -> Result<MachineSettings, AppError> {
    let mut settings = MachineSettings::default();
    let mut rows = conn.prepare("SELECT setting_key, value FROM local_settings")?;
    let mut rows = rows.query([])?;
    while let Some(row) = rows.next()? {
        settings
            .values
            .insert(row.get(0)?, decode(&row.get::<_, String>(1)?)?);
    }
    let mut rows = conn.prepare(
        "SELECT setting_key, target_kind, target_id, value FROM local_scope_settings
         ORDER BY setting_key, target_kind, target_id",
    )?;
    let mut rows = rows.query([])?;
    while let Some(row) = rows.next()? {
        settings.scoped.push(ScopedSetting {
            key: row.get(0)?,
            target_kind: row.get(1)?,
            target_id: Uuid::from_bytes(row.get(2)?),
            value: decode(&row.get::<_, String>(3)?)?,
        });
    }
    Ok(settings)
}

/// Ghi các thiết lập còn hợp với danh mục vào kho. Khóa lạ, giá trị sai kiểu và đích không có trong kho
/// này thì bỏ qua: tệp chép có thể do bản app khác ghi.
pub fn cfg_machine_settings_apply(
    vault: &Vault,
    settings: &MachineSettings,
    now: UtcMs,
) -> Result<(), AppError> {
    write_settings(vault, settings, now, false)
}

/// Như `cfg_machine_settings_apply`, khi `settings` là toàn bộ thiết lập của chính kho này trên máy: lựa chọn
/// «Ghi hoạt động» chỉ còn đúng những gì `settings` có, không giữ lựa chọn tắt cũ lấy từ nhật ký của gói (P-G65).
pub fn cfg_machine_settings_restore(
    vault: &Vault,
    settings: &MachineSettings,
    now: UtcMs,
) -> Result<(), AppError> {
    write_settings(vault, settings, now, true)
}

fn write_settings(
    vault: &Vault,
    settings: &MachineSettings,
    now: UtcMs,
    reset_recording: bool,
) -> Result<(), AppError> {
    let known = &catalog()?.settings.local;
    vault.write(DbFile::Workspace, |tx| {
        if reset_recording {
            for table in ["local_settings", "local_scope_settings"] {
                tx.execute(
                    &format!("DELETE FROM {table} WHERE setting_key = ?1"),
                    [JOURNAL_ENABLED],
                )?;
            }
        }
        for (key, value) in &settings.values {
            if known
                .get(key)
                .is_some_and(|setting| matches_local_setting(key, setting, value))
            {
                tx.execute(
                    "INSERT INTO local_settings (setting_key, value, updated_utc_ms) VALUES (?1, ?2, ?3)
                     ON CONFLICT (setting_key) DO UPDATE SET value = excluded.value,
                         updated_utc_ms = excluded.updated_utc_ms",
                    params![key, value.to_string(), now],
                )?;
            }
        }
        for scoped in &settings.scoped {
            if scoped.key == JOURNAL_ENABLED && scoped.value.is_boolean() {
                tx.execute(
                    "INSERT INTO local_scope_settings (setting_key, target_kind, target_id, value, updated_utc_ms)
                     SELECT ?1, kind, object_id, ?4, ?5 FROM objects WHERE object_id = ?3 AND kind = ?2
                     ON CONFLICT (setting_key, target_kind, target_id) DO UPDATE SET value = excluded.value,
                         updated_utc_ms = excluded.updated_utc_ms",
                    params![
                        scoped.key,
                        scoped.target_kind,
                        scoped.target_id.as_bytes(),
                        scoped.value.to_string(),
                        now
                    ],
                )?;
            }
        }
        Ok(())
    })
}
