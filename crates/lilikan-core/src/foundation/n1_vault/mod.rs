//! N1 · Kho và dữ liệu.
//!
//! Chủ của các bảng ghi ở `docs/phat-trien/sqlite/so_chu_so_huu.toml`. Đặc tả: `docs/quy-trinh/chi-duong.md`.

pub mod archive;
pub mod assets;
pub mod core_events;
pub mod jobs;
pub mod object_registry;
pub mod opening;
pub mod storage;

mod catalog {
    include!(concat!(env!("OUT_DIR"), "/vault_catalog.rs"));
}

use std::time::{SystemTime, UNIX_EPOCH};

use crate::common::{UtcMs, error::AppError};

fn utc_now_ms() -> Result<UtcMs, AppError> {
    let millis = match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(elapsed) => elapsed.as_millis() as i128,
        Err(error) => -(error.duration().as_nanos().div_ceil(1_000_000) as i128),
    };
    UtcMs::try_from(millis)
        .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))
}
