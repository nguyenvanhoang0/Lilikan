//! Adapter IPC Tìm kiếm của kho đang mở (P-B29).

mod wire;

use std::{num::NonZeroU32, sync::atomic::AtomicBool};

use lilikan_core::{
    common::error::AppError,
    foundation::n5_search::{
        self, SearchIndex, SearchProjectors, resolve_search_target_for_open, run_search_index,
    },
};
use tauri::{State, async_runtime::spawn_blocking};

use crate::state::{AppState, utc_now_ms};
use wire::{
    SearchQueryReq, SearchQueryRes, SearchStatusReq, SearchStatusRes, SearchTargetResolveReq,
    SearchTargetResolveRes,
};

/// Đọc hit và số đếm N5 trong cùng lần tìm. Trả lỗi của kho hoặc phạm vi không tồn tại.
#[tauri::command]
pub(crate) async fn search_query(
    state: State<'_, AppState>,
    req: SearchQueryReq,
) -> Result<SearchQueryRes, AppError> {
    let session = state.session()?;
    spawn_blocking(move || {
        let result = req.with_query(|query| n5_search::search_query(&session.vault, query))?;
        Ok(SearchQueryRes {
            hits: result.hits.into_iter().map(Into::into).collect(),
            counts: result.counts,
        })
    })
    .await
    .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?
}

/// Đọc trạng thái chỉ mục. Khi bản dẫn xuất tụt lại, cho bộ chạy N5 bắt kịp ngoài luồng giao diện.
#[tauri::command]
pub(crate) async fn search_status(
    state: State<'_, AppState>,
    req: SearchStatusReq,
) -> Result<SearchStatusRes, AppError> {
    let SearchStatusReq {} = req;
    let session = state.session()?;
    spawn_blocking(move || {
        let vault = &session.vault;
        let status = n5_search::search_status(vault)?;
        if !status.updating || vault.is_read_only() {
            return Ok(status.into());
        }
        let index = match SearchIndex::for_vault(vault) {
            Err(error) if error.code == "conflict.state" => {
                // Hai cửa sổ có thể cùng đọc trạng thái lúc kho chưa chốt sổ bộ chiếu.
                SearchIndex::bind(vault, SearchProjectors::default())
                    .or_else(|_| SearchIndex::for_vault(vault))?
            }
            other => other?,
        };
        // Chạy từng sự kiện để nhường hàng ghi Workspace giữa các lượt xác nhận con trỏ.
        run_search_index(
            &index,
            NonZeroU32::MIN,
            utc_now_ms()?,
            &AtomicBool::new(false),
        )?;
        Ok(n5_search::search_status(vault)?.into())
    })
    .await
    .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?
}

/// Giải lại mốc và vị trí từ hit, giữ nguyên mã trạng thái và mã lỗi của P-C15.
#[tauri::command]
pub(crate) async fn search_target_resolve(
    state: State<'_, AppState>,
    req: SearchTargetResolveReq,
) -> Result<SearchTargetResolveRes, AppError> {
    let session = state.session()?;
    spawn_blocking(move || {
        let hit = req.hit.into();
        let target = resolve_search_target_for_open(&session.vault, &hit, req.version.into())?;
        Ok(target.into())
    })
    .await
    .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?
}
