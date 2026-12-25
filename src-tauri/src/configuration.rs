//! Cầu IPC cho thiết lập cục bộ do N6 sở hữu.

use lilikan_core::{
    common::{
        error::AppError,
        id::{LibraryId, OpId, StoryId, VolumeId},
    },
    foundation::n6_framework::configuration::{self, ScopeTarget},
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::State;

use crate::{
    backup::manual::DESTINATION,
    state::{AppState, utc_now_ms},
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
    let result = configuration::cfg_local_set(
        &session.vault,
        configuration::CfgLocalSetReq {
            op_id: req.op_id,
            key: req.key,
            target: req.target.map(Into::into),
            value: req.value,
        },
        utc_now_ms()?,
    )?;
    if is_destination && let Some(destination) = result.value.as_str() {
        session.automatic.destination_saved(destination);
    }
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
