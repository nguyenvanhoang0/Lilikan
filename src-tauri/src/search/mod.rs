//! Adapter IPC Tìm kiếm của kho đang mở (P-B29).

pub(crate) mod indexing;
mod wire;
pub(crate) mod worker;

use lilikan_core::{
    common::error::AppError,
    foundation::n5_search::{self, resolve_search_target_for_open},
};
use tauri::{State, async_runtime::spawn_blocking};

use crate::state::AppState;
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
        let result = req.with_query(|query| {
            let text = query.query;
            let result = n5_search::search_query(&session.vault, query);
            // Trả kết quả của chỉ mục cũ, lượt thử lại chạy nền cho lần tìm sau.
            session.retry_stalled_search(text);
            result
        })?;
        Ok(SearchQueryRes {
            hits: result.hits.into_iter().map(Into::into).collect(),
            counts: result.counts,
            counts_capped: result.counts_capped,
        })
    })
    .await
    .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?
}

/// Đọc trạng thái chỉ mục hiện tại, kể cả khi bộ nhận N5 chưa bắt kịp.
#[tauri::command]
pub(crate) async fn search_status(
    state: State<'_, AppState>,
    req: SearchStatusReq,
) -> Result<SearchStatusRes, AppError> {
    let SearchStatusReq {} = req;
    let session = state.session()?;
    spawn_blocking(move || {
        let status = n5_search::search_status(&session.vault)?;
        let stalled = session.search_is_stalled(&status);
        Ok(SearchStatusRes::new(status, stalled))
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
