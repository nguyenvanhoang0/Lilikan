//! Lệnh `lib_image_*` (P-B58). Adapter mở hộp chọn, điền phạm vi Thư viện và trả byte ảnh thô.

use std::io::Read;

use lilikan_core::{
    common::{error::AppError, id::OpId},
    foundation::n2_library::{
        self, LibImageListReq, LibImageListRes, LibImageReadReq, LibraryImage,
    },
};
use serde::{Deserialize, Serialize};
use tauri::{State, ipc::Response};

use crate::state::{AppState, utc_now_ms};

/// Giao diện không gửi và không nhận đường dẫn của tệp nguồn.
#[derive(Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct LibImageImportReq {
    op_id: OpId,
    #[serde(default)]
    #[cfg_attr(test, ts(optional))]
    display_name: Option<String>,
}

#[derive(Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) enum LibImageImportRes {
    Imported { image: LibraryImage, reused: bool },
    Cancelled,
}

/// Nhập một tệp do tác giả chọn. Gửi lại cùng `op_id` dùng lại lựa chọn cũ (MHT-06).
#[tauri::command(async)]
pub(crate) fn lib_image_import(
    state: State<'_, AppState>,
    req: LibImageImportReq,
) -> Result<LibImageImportRes, AppError> {
    // Lấy phiên trước khi mở hộp: đổi kho trong lúc chọn không đưa ảnh sang kho mới.
    let session = state.session()?;
    let Some(source) = state.pick_image(&session, req.op_id)? else {
        return Ok(LibImageImportRes::Cancelled);
    };
    let path = source
        .into_os_string()
        .into_string()
        .map_err(|_| AppError::new("input.invalid").with_detail("Image path is not Unicode"))?;
    // Lõi giữ kết quả theo `op_id`, nên gửi lại trả đúng mục đã nhập.
    let imported = n2_library::lib_image_import(
        &session.vault,
        n2_library::LibImageImportReq {
            op_id: req.op_id,
            scope_id: session.library_id()?.0,
            path,
            display_name: req.display_name,
        },
        utc_now_ms()?,
    )?;
    Ok(LibImageImportRes::Imported {
        image: imported.image,
        reused: imported.reused,
    })
}

#[tauri::command]
pub(crate) fn lib_image_list(
    state: State<'_, AppState>,
    req: LibImageListReq,
) -> Result<LibImageListRes, AppError> {
    n2_library::lib_image_list(&state.session()?.vault, req)
}

/// Byte thô, không mang MIME; giao diện dựng `Blob` từ phần thân này.
#[tauri::command(async)]
pub(crate) fn lib_image_read(
    state: State<'_, AppState>,
    req: LibImageReadReq,
) -> Result<Response, AppError> {
    let mut image = n2_library::lib_image_read(&state.session()?.vault, req)?;
    let mut bytes = Vec::new();
    image.bytes.read_to_end(&mut bytes)?;
    Ok(Response::new(bytes))
}
