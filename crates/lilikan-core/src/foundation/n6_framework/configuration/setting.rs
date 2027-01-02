//! Ghi thiết lập nghiệp vụ riêng của một Truyện hoặc Quyển (P-C40).

use rusqlite::{OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;
use uuid::Uuid;

use super::{
    ScopeTarget,
    catalog::{Catalog, catalog, invalid},
    language::translate_templates,
    local::matches_setting,
    scope::{Effective, ScopeSource, decode, scope_path, selections_at},
};
use crate::{
    common::{UtcMs, error::AppError, id::OpId, language::is_well_formed},
    contracts::templates::TemplateHook,
    foundation::n1_vault::{
        core_events::{NewCoreEvent, append_core_event},
        storage::{DbFile, Vault},
    },
};

// Loại riêng: lượt hoàn tác công cụ coi mọi nội dung lạ ở `scope.level_changed` là đã chạm.
const SETTING_CHANGED: &str = "scope.setting_changed";
pub(super) const LANG_DEFAULT: &str = "lang.default";
pub(super) const QUOTE_STYLE: &str = "ed.quote_style";
const FIRST_CHAPTER_NO: &str = "lib.first_chapter_no";
/// Số đầu lớn nhất tác giả đặt được (P-G69, ca 7). 0 dành cho bộ có Chương 0.
const MAX_FIRST_CHAPTER_NO: i64 = 99_999;

/// Yêu cầu cfg_scope_set. Giữ op_id khi gửi lại cùng yêu cầu.
#[derive(Clone, Debug, Deserialize, Serialize, TS)]
#[ts(export)]
pub struct CfgScopeSetReq {
    pub op_id: OpId,
    /// Truyện hoặc Quyển. Chưa nhận Thư viện.
    pub target: ScopeTarget,
    /// Khóa ở `[setting.scope]`. Nhận `lang.default`; riêng Truyện nhận thêm `ed.quote_style`, `lib.first_chapter_no`.
    pub key: String,
    /// Giá trị riêng, hoặc `null` để bỏ giá trị riêng và theo cấp trên.
    pub value: Value,
}

/// Giá trị hiệu lực sau lệnh, như một mục `settings` của cfg_scope_get.
#[derive(Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[ts(export)]
pub struct CfgScopeSetRes {
    pub value: Value,
    pub source: ScopeSource,
}

/// Đặt hoặc bỏ giá trị riêng và ghi một sự kiện cùng giao dịch. Dòng không đổi thì không ghi gì.
/// Đích, khóa, giá trị sai trả `input.invalid`; đích vắng hoặc ở Lưu trữ trả `notfound.*`;
/// op_id đã dùng cho nội dung khác trả `conflict.state`.
pub fn cfg_scope_set(
    vault: &Vault,
    req: CfgScopeSetReq,
    now: UtcMs,
) -> Result<CfgScopeSetRes, AppError> {
    cfg_scope_set_with_hooks(vault, req, now, &[])
}

/// Như [`cfg_scope_set`]. Đổi ngôn ngữ của Truyện chưa có hồ sơ, quan hệ nào thì `hooks` đổi chữ của mẫu còn
/// nguyên, cùng giao dịch (P-U06).
pub fn cfg_scope_set_with_hooks(
    vault: &Vault,
    req: CfgScopeSetReq,
    now: UtcMs,
    hooks: &[&dyn TemplateHook],
) -> Result<CfgScopeSetRes, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        set_scope_setting(tx, req, now, hooks)
    })
}

/// Như [`cfg_scope_set_with_hooks`] trong giao dịch của bên gọi, ví dụ lượt nhập tệp tạo Truyện mới.
pub(in crate::foundation) fn set_scope_setting(
    tx: &Transaction<'_>,
    req: CfgScopeSetReq,
    now: UtcMs,
    hooks: &[&dyn TemplateHook],
) -> Result<CfgScopeSetRes, AppError> {
    let catalog = catalog()?;
    validate(catalog, &req)?;
    let CfgScopeSetReq {
        op_id,
        target,
        key,
        value,
    } = req;
    let id = target.id();
    let payload = setting_payload(op_id, &key, &value);
    let path = scope_path(tx, target)?;
    let recorded: Option<(Option<[u8; 16]>, String)> = tx
        .query_row(
            "SELECT object_id, payload FROM core_events
             WHERE event_kind = ?1 AND json_extract(payload, '$.op_id') = ?2",
            params![SETTING_CHANGED, op_id.0.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    if let Some((object_id, recorded)) = recorded {
        if object_id != Some(*id.as_bytes()) || decode::<Value>(&recorded)? != payload {
            return Err(AppError::new("conflict.state")
                .with_detail("Operation ID was used for another change"));
        }
    } else {
        let change = ScopeChange {
            op_id,
            target,
            scope_id: path.scope_id(),
            key: &key,
            value: &value,
        };
        let changed = store_scope_setting(tx, &change, now)?;
        if changed && key == LANG_DEFAULT && matches!(target, ScopeTarget::Story(_)) {
            translate_templates(tx, id, hooks)?;
        }
    }
    let Effective { value, source } = selections_at(tx, catalog, &path, target, None)?
        .settings
        .remove(&key)
        .ok_or_else(|| {
            AppError::new("internal.bug").with_detail(format!("Unknown scope setting: {key}"))
        })?;
    Ok(CfgScopeSetRes { value, source })
}

fn setting_payload(op_id: OpId, key: &str, value: &Value) -> Value {
    json!({ "op_id": op_id, "key": key, "value": value })
}

/// Một lượt đặt thiết lập riêng; `value` là `null` thì bỏ.
pub(super) struct ScopeChange<'a> {
    pub(super) op_id: OpId,
    pub(super) target: ScopeTarget,
    pub(super) scope_id: Uuid,
    pub(super) key: &'a str,
    pub(super) value: &'a Value,
}

/// Ghi dòng thiết lập và một sự kiện. Trả `false` và không ghi gì khi giá trị đã đúng.
pub(super) fn store_scope_setting(
    tx: &Transaction<'_>,
    change: &ScopeChange<'_>,
    now: UtcMs,
) -> Result<bool, AppError> {
    let ScopeChange {
        op_id,
        target,
        scope_id,
        key,
        value,
    } = *change;
    let id = target.id();
    let changed = if value.is_null() {
        tx.execute(
            "DELETE FROM scope_settings
             WHERE target_id = ?1 AND target_kind = ?2 AND setting_key = ?3",
            params![id.as_bytes(), target.kind(), key],
        )?
    } else {
        tx.execute(
            "INSERT INTO scope_settings (target_id, target_kind, setting_key, value, updated_utc_ms)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT (target_id, setting_key) DO UPDATE SET
                 value = excluded.value, updated_utc_ms = excluded.updated_utc_ms
             WHERE scope_settings.value <> excluded.value",
            params![id.as_bytes(), target.kind(), key, value.to_string(), now],
        )?
    };
    if changed == 0 {
        return Ok(false);
    }
    append_core_event(
        tx,
        &NewCoreEvent {
            event_kind: SETTING_CHANGED,
            scope_id: Some(scope_id),
            context_id: None,
            object_id: Some(id),
            object_kind: Some(target.kind()),
            payload: Some(&setting_payload(op_id, key, value)),
        },
        now,
    )?;
    Ok(true)
}

/// Chỉ khóa đã có phần đọc mới ghi được. Mở thêm khóa thì thêm phép kiểm giá trị của khóa đó ở đây.
fn validate(catalog: &Catalog, req: &CfgScopeSetReq) -> Result<(), AppError> {
    let allowed = match req.key.as_str() {
        LANG_DEFAULT => !matches!(req.target, ScopeTarget::Library(_)),
        // Hai khóa này đi theo cả Truyện; Quyển không có giá trị riêng.
        QUOTE_STYLE | FIRST_CHAPTER_NO => matches!(req.target, ScopeTarget::Story(_)),
        _ => {
            return Err(invalid(
                "key",
                format!("Scope setting {} cannot be set", req.key),
            ));
        }
    };
    if !allowed {
        return Err(invalid(
            "target",
            format!("Scope setting {} cannot be set at this target", req.key),
        ));
    }
    let valid = req.value.is_null()
        || match req.key.as_str() {
            LANG_DEFAULT => req.value.as_str().is_some_and(is_well_formed),
            FIRST_CHAPTER_NO => req
                .value
                .as_i64()
                .is_some_and(|number| (0..=MAX_FIRST_CHAPTER_NO).contains(&number)),
            key => catalog
                .settings
                .scope
                .get(key)
                .is_some_and(|setting| matches_setting(setting, &req.value)),
        };
    if !valid {
        return Err(invalid(
            "value",
            format!("Invalid value for scope setting {}", req.key),
        ));
    }
    Ok(())
}
