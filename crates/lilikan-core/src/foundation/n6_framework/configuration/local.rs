//! Thiết lập trên máy, lưu giá trị JSON theo danh mục N6.

use std::ops::RangeInclusive;

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;
use uuid::Uuid;

use super::{
    ScopeTarget,
    catalog::{Setting, SettingKind, catalog, invalid},
    scope::{Effective, ScopePath, ScopeSource, decode, scope_path},
};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{OpId, StoryId, VolumeId},
    },
    foundation::n1_vault::storage::{DbFile, Vault},
};

pub(super) const JOURNAL_ENABLED: &str = "journal.enabled";
const ACTIVE_GAP_MIN: &str = "journal.active_gap_min";
// Bản sao [phien] ngung_tay_nho_nhat, ngung_tay_lon_nhat trong tham_so_mac_dinh.toml, đối chiếu trong bộ thử.
pub(super) const ACTIVE_GAP_MINUTES: RangeInclusive<i64> = 1..=10;

/// Cấp cung cấp giá trị cục bộ theo 17 §6.6.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum LocalSettingSource {
    /// Giá trị riêng của Quyển.
    Volume,
    /// Giá trị riêng của Truyện.
    Story,
    /// Giá trị chung trên máy, ở bảng local_settings.
    Library,
    /// Mặc định của danh mục khi mọi cấp đều thiếu.
    Default,
}

/// Yêu cầu cfg_local_get theo một khóa thiết lập trên máy.
#[derive(Debug, Deserialize, Serialize)]
pub struct CfgLocalGetReq {
    /// Khóa ở mục setting.local.
    pub key: String,
    /// Đích riêng của journal.enabled; bỏ trống để đọc cấp máy.
    pub target: Option<ScopeTarget>,
}

/// Giá trị hiệu lực và cấp cung cấp giá trị cục bộ.
pub type CfgLocalGetRes = Effective<Value>;

/// Yêu cầu cfg_local_set. Khóa và giá trị theo mục setting.local của danh mục.
#[derive(Debug, Deserialize, Serialize)]
pub struct CfgLocalSetReq {
    /// ID giữ nguyên khi gửi lại theo MHT-06.
    pub op_id: OpId,
    /// Khóa ở mục setting.local.
    pub key: String,
    /// Đích riêng của journal.enabled; bỏ trống để ghi cấp máy.
    pub target: Option<ScopeTarget>,
    /// Giá trị mới; null xóa lựa chọn riêng để trở về kế thừa.
    pub value: Value,
}

/// Giá trị đã đặt hoặc null khi xóa lựa chọn riêng.
#[derive(Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct CfgLocalSetRes {
    pub value: Value,
}

/// Đọc thiết lập máy và cấp nguồn. Đích riêng chỉ hợp lệ với journal.enabled.
/// Khóa hay loại đích sai trả `input.invalid`; đích đã xóa hoặc lưu trữ trả `notfound.*`.
pub fn cfg_local_get(vault: &Vault, req: CfgLocalGetReq) -> Result<CfgLocalGetRes, AppError> {
    let setting = local_setting(&req.key, req.target)?;
    vault.read(DbFile::Workspace, |conn| {
        let path = req
            .target
            .map(|target| scope_path(conn, target))
            .transpose()?;
        read_local_setting(conn, &req.key, setting, req.target, path.as_ref())
    })
}

/// Mọi Truyện, Quyển đang hoạt động có lựa chọn riêng là tắt ghi nhật ký, bằng một câu SQL (P-C47, ca 12).
/// Quyển của Truyện đã lưu trữ hoặc đã tách khỏi mạch không tính. Không kèm phạm vi chỉ kế thừa giá trị tắt.
pub fn cfg_journal_disabled_scopes(vault: &Vault) -> Result<Vec<ScopeTarget>, AppError> {
    vault.read(DbFile::Workspace, read_journal_disabled_scopes)
}

pub(super) fn read_journal_disabled_scopes(
    conn: &Connection,
) -> Result<Vec<ScopeTarget>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT pref.target_id, v.volume_id IS NOT NULL
             FROM local_scope_settings pref
             JOIN objects o ON o.object_id = pref.target_id AND o.kind = pref.target_kind
               AND o.lifecycle = 'active' AND o.presence = 'present'
             LEFT JOIN volumes v ON v.volume_id = pref.target_id
             LEFT JOIN objects so ON so.object_id = v.story_id
             WHERE pref.setting_key = ?1 AND json_type(pref.value) = 'false'
               AND (pref.target_kind = 'story'
                    OR (v.detached = 0 AND so.lifecycle = 'active' AND so.presence = 'present'))
             ORDER BY pref.target_kind, pref.target_id",
    )?;
    Ok(stmt
        .query_map([JOURNAL_ENABLED], |row| {
            let id = row.get(0)?;
            Ok(if row.get(1)? {
                ScopeTarget::Volume(VolumeId::from_bytes(id))
            } else {
                ScopeTarget::Story(StoryId::from_bytes(id))
            })
        })?
        .collect::<Result<_, _>>()?)
}

pub(super) fn read_journal_setting(
    conn: &Connection,
    target: ScopeTarget,
    path: &ScopePath,
) -> Result<Effective<Value>, AppError> {
    read_local_setting(
        conn,
        JOURNAL_ENABLED,
        local_setting(JOURNAL_ENABLED, Some(target))?,
        Some(target),
        Some(path),
    )
}

fn read_local_setting(
    conn: &Connection,
    key: &str,
    setting: &Setting,
    target: Option<ScopeTarget>,
    path: Option<&ScopePath>,
) -> Result<Effective<Value>, AppError> {
    let volume = target.filter(|scope| matches!(scope, ScopeTarget::Volume(_)));
    let story = path.and_then(|path| path.story).map(ScopeTarget::Story);
    for (scope, source) in [
        (volume, LocalSettingSource::Volume),
        (story, LocalSettingSource::Story),
    ] {
        if let Some(scope) = scope {
            let stored: Option<String> = conn
                .query_row(
                    "SELECT pref.value FROM local_scope_settings pref JOIN objects object
                    ON object.object_id = pref.target_id AND object.kind = pref.target_kind
                 WHERE pref.setting_key = ?1 AND pref.target_kind = ?2 AND pref.target_id = ?3
                   AND object.lifecycle <> 'purged_stub'",
                    params![key, scope.kind(), scope.id().as_bytes()],
                    |row| row.get(0),
                )
                .optional()?;
            if let Some(stored) = stored {
                return Ok(Effective {
                    value: decode(&stored)?,
                    source: ScopeSource::Local(source),
                });
            }
        }
    }
    let (value, source) = match stored_on_machine(conn, key)? {
        Some(stored) => (stored, LocalSettingSource::Library),
        None => (setting.default.clone(), LocalSettingSource::Default),
    };
    Ok(Effective {
        value,
        source: ScopeSource::Local(source),
    })
}

/// Giá trị tác giả đã đặt ở cấp máy. Trống khi máy còn theo mặc định danh mục.
pub(super) fn stored_on_machine(conn: &Connection, key: &str) -> Result<Option<Value>, AppError> {
    conn.query_row(
        "SELECT value FROM local_settings WHERE setting_key = ?1",
        [key],
        |row| row.get::<_, String>(0),
    )
    .optional()?
    .map(|stored| decode(&stored))
    .transpose()
}

/// Tắt ghi hoạt động ở từng phạm vi. Truyện, Quyển trong Lưu trữ vẫn giữ lựa chọn tắt;
/// phạm vi không có trong kho thì bỏ qua.
pub(in crate::foundation) fn turn_recording_off(
    vault: &Vault,
    scopes: &[(String, Uuid)],
    now: UtcMs,
) -> Result<(), AppError> {
    if scopes.is_empty() {
        return Ok(());
    }
    let off = Value::Bool(false).to_string();
    vault.write(DbFile::Workspace, |tx| {
        for (kind, id) in scopes {
            if kind == "library" {
                tx.execute(
                    "INSERT INTO local_settings (setting_key, value, updated_utc_ms) VALUES (?1, ?2, ?3)
                     ON CONFLICT (setting_key) DO UPDATE SET value = excluded.value, updated_utc_ms = excluded.updated_utc_ms",
                    params![JOURNAL_ENABLED, off, now],
                )?;
                continue;
            }
            tx.execute(
                "INSERT INTO local_scope_settings (setting_key, target_kind, target_id, value, updated_utc_ms)
                 SELECT ?1, ?2, object_id, ?4, ?5 FROM objects WHERE object_id = ?3 AND kind = ?2
                 ON CONFLICT (setting_key, target_kind, target_id) DO UPDATE SET value = excluded.value,
                     updated_utc_ms = excluded.updated_utc_ms",
                params![JOURNAL_ENABLED, kind, id.as_bytes(), off, now],
            )?;
        }
        Ok(())
    })
}

/// Ghi đúng kiểu trong một giao dịch. Null chỉ xóa lựa chọn journal.enabled.
/// Khóa hay giá trị sai trả `input.invalid`. Gửi lại cùng giá trị giữ nguyên dấu thời gian.
pub fn cfg_local_set(
    vault: &Vault,
    req: CfgLocalSetReq,
    now: UtcMs,
) -> Result<CfgLocalSetRes, AppError> {
    let setting = local_setting(&req.key, req.target)?;
    let reset_journal = req.key == JOURNAL_ENABLED && req.value.is_null();
    if !reset_journal && !matches_local_setting(&req.key, setting, &req.value) {
        return Err(invalid(
            "value",
            format!("Invalid value for local setting {}", req.key),
        ));
    }
    vault.write(DbFile::Workspace, |tx| {
        if let Some(target) = req.target {
            scope_path(tx, target)?;
        }
        let scoped = req.target.filter(|target| !matches!(target, ScopeTarget::Library(_)));
        let encoded = req.value.to_string();
        match (scoped, req.value.is_null()) {
            (Some(scope), true) => tx.execute(
                "DELETE FROM local_scope_settings WHERE setting_key = ?1 AND target_kind = ?2 AND target_id = ?3",
                params![req.key, scope.kind(), scope.id().as_bytes()],
            )?,
            (Some(scope), false) => tx.execute(
                "INSERT INTO local_scope_settings (setting_key, target_kind, target_id, value, updated_utc_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT (setting_key, target_kind, target_id) DO UPDATE SET value = excluded.value,
                     updated_utc_ms = excluded.updated_utc_ms WHERE local_scope_settings.value <> excluded.value",
                params![req.key, scope.kind(), scope.id().as_bytes(), encoded, now],
            )?,
            (None, true) => tx.execute("DELETE FROM local_settings WHERE setting_key = ?1", [&req.key])?,
            (None, false) => tx.execute(
                "INSERT INTO local_settings (setting_key, value, updated_utc_ms) VALUES (?1, ?2, ?3)
                 ON CONFLICT (setting_key) DO UPDATE SET value = excluded.value, updated_utc_ms = excluded.updated_utc_ms
                 WHERE local_settings.value <> excluded.value",
                params![req.key, encoded, now],
            )?,
        };
        Ok(CfgLocalSetRes { value: req.value })
    })
}

fn local_setting(key: &str, target: Option<ScopeTarget>) -> Result<&'static Setting, AppError> {
    if target.is_some() && key != JOURNAL_ENABLED {
        return Err(invalid(
            "target",
            format!("Local setting {key} does not support a scope"),
        ));
    }
    catalog()?
        .settings
        .local
        .get(key)
        .ok_or_else(|| invalid("key", format!("Unknown local setting {key}")))
}

/// Như `matches_setting`, thêm khoảng riêng của số phút ngừng tay (P-G98).
pub(super) fn matches_local_setting(key: &str, setting: &Setting, value: &Value) -> bool {
    matches_setting(setting, value)
        && (key != ACTIVE_GAP_MIN
            || value
                .as_i64()
                .is_some_and(|minutes| ACTIVE_GAP_MINUTES.contains(&minutes)))
}

pub(super) fn matches_setting(setting: &Setting, value: &Value) -> bool {
    match setting.kind {
        SettingKind::Bool => value.is_boolean(),
        SettingKind::Enum => value
            .as_str()
            .is_some_and(|text| setting.choices.iter().any(|choice| choice == text)),
        SettingKind::String => value.is_string(),
        SettingKind::Uuid => value.as_str().is_some_and(|text| {
            (text.is_empty() && setting.default.as_str() == Some(""))
                || Uuid::parse_str(text).is_ok_and(|id| id.hyphenated().to_string() == text)
        }),
        SettingKind::Int => {
            // Kiểm ở miền số nguyên an toàn qua JSON (MHT-01).
            const MAX_SAFE_INTEGER: i64 = (1_i64 << 53) - 1;
            value
                .as_i64()
                .is_some_and(|number| (-MAX_SAFE_INTEGER..=MAX_SAFE_INTEGER).contains(&number))
        }
    }
}
