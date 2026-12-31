//! Bố cục tab và khung của Soạn thảo, nhớ theo máy cho từng kho (P-E68).
//!
//! Mỗi kho một tệp trong vùng dữ liệu của app, không nằm trong bản làm việc: ghi bố cục không đổi mốc kho, không vào
//! gói sao lưu, và kho chỉ đọc vẫn nhớ được. Nội dung là chuỗi JSON của giao diện; adapter không đọc bên trong.

use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::{Mutex, PoisonError},
};

use lilikan_core::common::{error::AppError, id::OpId};
use serde::{Deserialize, Serialize};
use tauri::State;
use uuid::Uuid;

use crate::{default_parameter, state::AppState};

const DIRECTORY: &str = "studio-layouts";

/// Lượt ghi sau cùng đã nhận. Khóa này cũng xếp thứ tự các lượt ghi, vì chúng dùng chung tệp tạm.
static LAST_WRITE: Mutex<Option<OpId>> = Mutex::new(None);

#[derive(Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct EdLayoutGetReq {}

/// Bố cục đã nhớ của kho đang mở.
#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct EdLayoutGetRes {
    /// Kho mà bố cục thuộc về, gửi lại khi ghi; trống thì kho này không nhớ được bố cục.
    vault_id: Option<Uuid>,
    /// Trống khi chưa ghi lần nào hoặc tệp không đọc được thành chữ.
    layout: Option<String>,
}

/// Ghi bố cục của một kho.
#[derive(Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct EdLayoutSetReq {
    op_id: OpId,
    /// Mã kho nhận từ `ed_layout_get`; khác kho đang mở thì không ghi.
    vault_id: Uuid,
    /// Chuỗi JSON có số phiên bản.
    layout: String,
}

#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct EdLayoutSetRes {
    /// `false`: quá cỡ, hoặc kho đang mở không còn là kho đó. Bố cục trước giữ nguyên.
    saved: bool,
}

#[tauri::command(async)]
pub(crate) fn ed_layout_get(
    state: State<'_, AppState>,
    req: EdLayoutGetReq,
) -> Result<EdLayoutGetRes, AppError> {
    let EdLayoutGetReq {} = req;
    let vault_id = state.session()?.vault_id;
    let layout = match vault_id {
        Some(vault_id) => read(&path_of(state.data_directory(), vault_id))?,
        None => None,
    };
    Ok(EdLayoutGetRes { vault_id, layout })
}

#[tauri::command(async)]
pub(crate) fn ed_layout_set(
    state: State<'_, AppState>,
    req: EdLayoutSetReq,
) -> Result<EdLayoutSetRes, AppError> {
    let mut last = LAST_WRITE.lock().unwrap_or_else(PoisonError::into_inner);
    // Đọc phiên kho dưới khóa: lượt ghi chờ từ kho trước tới sau khi đã đổi kho thì bị bỏ.
    if state.session()?.vault_id != Some(req.vault_id) || req.layout.len() > size_limit()? {
        return Ok(EdLayoutSetRes { saved: false });
    }
    // Gửi lại lượt vừa ghi xong thì không ghi nữa.
    if *last != Some(req.op_id) {
        write(&path_of(state.data_directory(), req.vault_id), &req.layout)?;
        *last = Some(req.op_id);
    }
    Ok(EdLayoutSetRes { saved: true })
}

fn size_limit() -> Result<usize, AppError> {
    usize::try_from(default_parameter("luu", "bo_cuc_toi_da")?)
        .ok()
        .and_then(|limit| limit.checked_mul(1024))
        .ok_or_else(|| {
            AppError::new("internal.bug").with_detail("Invalid size [luu] bo_cuc_toi_da")
        })
}

fn path_of(data: &Path, vault_id: Uuid) -> PathBuf {
    data.join(DIRECTORY).join(format!("{vault_id}.json"))
}

fn read(path: &Path) -> Result<Option<String>, AppError> {
    match fs::read(path) {
        Ok(bytes) => Ok(String::from_utf8(bytes).ok()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.into()),
    }
}

/// Ghi tệp tạm rồi đổi tên, để lần mở sau không gặp tệp ghi dở.
fn write(path: &Path, layout: &str) -> Result<(), AppError> {
    if let Some(directory) = path.parent() {
        fs::create_dir_all(directory)?;
    }
    let staging = path.with_extension("json.tmp");
    fs::write(&staging, layout)?;
    fs::rename(&staging, path)?;
    Ok(())
}
