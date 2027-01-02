//! Cầu IPC cho thiết lập cục bộ do N6 sở hữu.

use lilikan_core::{
    common::{
        error::AppError,
        id::{LibraryId, OpId, StoryId, VolumeId},
    },
    foundation::n6_framework::configuration::{
        self, AppliedKit, ScopeTarget, ToolsAction, ToolsState, ToolsTarget, VolumeTools,
    },
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::State;

use crate::{
    backup::manual::DESTINATION,
    journal::{ACTIVE_GAP_SETTING, RECORDING_SETTING},
    state::{AppState, utc_now_ms},
    vault::{machine_settings, recheck_stories},
};

#[derive(Deserialize)]
#[serde(tag = "kind", content = "id", rename_all = "snake_case")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
enum CfgLocalTarget {
    Library(LibraryId),
    Story(StoryId),
    Volume(VolumeId),
}

impl From<CfgLocalTarget> for ScopeTarget {
    fn from(target: CfgLocalTarget) -> Self {
        match target {
            CfgLocalTarget::Library(id) => Self::Library(id),
            CfgLocalTarget::Story(id) => Self::Story(id),
            CfgLocalTarget::Volume(id) => Self::Volume(id),
        }
    }
}

#[derive(Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct CfgLocalSetReq {
    op_id: OpId,
    key: String,
    target: Option<CfgLocalTarget>,
    value: Value,
}

#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct CfgLocalSetRes {
    value: Value,
}

/// Ghi thiết lập cục bộ theo danh mục N6. Lỗi khóa, đích và kiểu giữ nguyên mã lõi.
#[tauri::command(async)]
pub(crate) fn cfg_local_set(
    state: State<'_, AppState>,
    req: CfgLocalSetReq,
) -> Result<CfgLocalSetRes, AppError> {
    let session = state.session()?;
    let is_destination = req.key == DESTINATION;
    let is_recording = req.key == RECORDING_SETTING;
    let is_active_gap = req.key == ACTIVE_GAP_SETTING;
    let target = req.target.map(Into::into);
    let result = configuration::cfg_local_set(
        &session.vault,
        configuration::CfgLocalSetReq {
            op_id: req.op_id,
            key: req.key,
            target,
            value: req.value,
        },
        utc_now_ms()?,
    )?;
    if is_recording && let Some(journal) = &session.journal {
        journal.setting_changed(&session.editor, &session.vault, target);
    }
    if is_active_gap && let Some(journal) = &session.journal {
        journal.active_gap_changed(&session.vault);
    }
    if is_destination && let Some(destination) = result.value.as_str() {
        session.automatic.destination_saved(destination);
    }
    machine_settings::keep_copy(state.data_directory(), session.vault_id, &session.vault);
    Ok(CfgLocalSetRes {
        value: result.value,
    })
}

#[derive(Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct CfgLocalGetReq {
    key: String,
    target: Option<CfgLocalTarget>,
}

#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct CfgLocalGetRes {
    value: Value,
}

/// Đọc thiết lập cục bộ theo danh mục N6. Lỗi khóa và đích giữ nguyên mã lõi.
#[tauri::command(async)]
pub(crate) fn cfg_local_get(
    state: State<'_, AppState>,
    req: CfgLocalGetReq,
) -> Result<CfgLocalGetRes, AppError> {
    let session = state.session()?;
    let result = configuration::cfg_local_get(
        &session.vault,
        configuration::CfgLocalGetReq {
            key: req.key,
            target: req.target.map(Into::into),
        },
    )?;
    Ok(CfgLocalGetRes {
        value: result.value,
    })
}

/// Đọc giá trị hiệu lực của một phạm vi qua N6. Đích dùng cùng dạng dây với `cfg_local_*`; lỗi đi nguyên mã.
#[tauri::command(async)]
pub(crate) fn cfg_scope_get(
    state: State<'_, AppState>,
    req: configuration::CfgScopeGetReq,
) -> Result<configuration::CfgScopeGetRes, AppError> {
    configuration::cfg_scope_get(&state.session()?.vault, req)
}

/// Đặt hoặc bỏ thiết lập riêng của Truyện, Quyển. Lỗi đi nguyên mã lõi.
#[tauri::command(async)]
pub(crate) fn cfg_scope_set(
    state: State<'_, AppState>,
    req: configuration::CfgScopeSetReq,
) -> Result<configuration::CfgScopeSetRes, AppError> {
    configuration::cfg_scope_set(&state.session()?.vault, req, utc_now_ms()?)
}

#[derive(Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct CfgToolsGetReq {
    target: ToolsTarget,
}

#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct CfgToolsGetRes {
    configuration: configuration::CfgScopeGetRes,
    /// Rỗng khi tác giả chưa áp bộ nào tại đúng phạm vi hỏi.
    kit: Option<AppliedKit>,
    own_modules: Vec<String>,
    stamp: String,
}

/// Đọc cấu hình, bộ đang áp, mục tự chỉnh và dấu của một phạm vi cho màn Bộ công cụ. Lỗi đi nguyên mã lõi.
#[tauri::command(async)]
pub(crate) fn cfg_tools_get(
    state: State<'_, AppState>,
    req: CfgToolsGetReq,
) -> Result<CfgToolsGetRes, AppError> {
    let read = configuration::read_tools(&state.session()?.vault, req.target)?;
    Ok(CfgToolsGetRes {
        configuration: read.configuration,
        kit: read.kit,
        own_modules: read.own_modules,
        stamp: read.stamp,
    })
}

#[derive(Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct CfgToolsChangeReq {
    op_id: OpId,
    target: ToolsTarget,
    /// Dấu của bản xem trước. Chỉ `apply` cần.
    stamp: Option<String>,
    action: ToolsAction,
}

#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct CfgToolsChangeRes {
    before: ToolsState,
    after: ToolsState,
    volumes: Vec<VolumeTools>,
    stamp: String,
}

/// Xem trước, áp hoặc hoàn tác một lần đổi công cụ. Lỗi đi nguyên mã lõi.
/// Lượt làm một công cụ của Truyện bật lên thì xét lại Truyện đó: lúc công cụ tắt, mô-đun không được báo gì.
#[tauri::command(async)]
pub(crate) fn cfg_tools_change(
    state: State<'_, AppState>,
    req: CfgToolsChangeReq,
) -> Result<CfgToolsChangeRes, AppError> {
    let session = state.session()?;
    // Các mô-đun có việc Cần xử lý chỉ hỏi tính năng ở Truyện. Mặc định cho Truyện mới không đổi Truyện nào.
    let story = match (&req.target, &req.action) {
        (ToolsTarget::Story(story), ToolsAction::Apply { .. } | ToolsAction::Undo { .. }) => {
            Some(*story)
        }
        _ => None,
    };
    let result = configuration::change_tools(
        &session.vault,
        configuration::ChangeToolsReq {
            op_id: req.op_id,
            target: req.target,
            stamp: req.stamp,
            action: req.action,
        },
        utc_now_ms()?,
    )?;
    if let Some(story) = story
        && turned_on(&result.before, &result.after)
    {
        recheck_stories(&session.vault, &[story]);
    }
    Ok(CfgToolsChangeRes {
        before: result.before,
        after: result.after,
        volumes: result.volumes,
        stamp: result.stamp,
    })
}

fn turned_on(before: &ToolsState, after: &ToolsState) -> bool {
    after
        .features
        .iter()
        .any(|(key, on)| *on && before.features.get(key) != Some(&true))
}
