//! Trần kiểm gói lấy từ bảng tham số; mọi lỗi vượt trần xảy ra trước khi đọc payload.

use serde::Deserialize;
use serde_json::json;
use std::sync::OnceLock;

use crate::common::error::AppError;

pub(in crate::foundation::n1_vault) const DEFAULTS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/phat-trien/sqlite/tham_so_mac_dinh.toml"
));
const GIB: u64 = 1024 * 1024 * 1024;

#[derive(Clone, Copy)]
pub(in crate::foundation::n1_vault) struct Limits {
    pub bytes: u64,
    pub files: u64,
    pub version: u32,
    /// Trần tỷ lệ byte giải nén thực đọc trên byte tệp ZIP (chỉ gói ZIP).
    pub ratio: u64,
}

#[derive(Deserialize)]
struct Catalog {
    goi: PackageDefaults,
}

#[derive(Deserialize)]
struct PackageDefaults {
    giai_nen_byte_toi_da: DefaultValue<u64>,
    giai_nen_so_tep_toi_da: DefaultValue<u64>,
    giai_nen_ti_le_toi_da: DefaultValue<u64>,
    phien_ban_dinh_dang: DefaultValue<u32>,
}

#[derive(Deserialize)]
struct DefaultValue<T> {
    gia_tri: T,
}

impl Limits {
    pub(in crate::foundation::n1_vault) fn from_catalog() -> Result<Self, AppError> {
        static LIMITS: OnceLock<Result<Limits, AppError>> = OnceLock::new();
        LIMITS
            .get_or_init(|| {
                let catalog: Catalog = toml::from_str(DEFAULTS).map_err(|error| {
                    AppError::new("internal.bug").with_detail(error.to_string())
                })?;
                let bytes = catalog.goi.giai_nen_byte_toi_da.gia_tri.checked_mul(GIB);
                let files = catalog.goi.giai_nen_so_tep_toi_da.gia_tri;
                let version = catalog.goi.phien_ban_dinh_dang.gia_tri;
                let ratio = catalog.goi.giai_nen_ti_le_toi_da.gia_tri;
                let Some(bytes) =
                    bytes.filter(|bytes| *bytes > 0 && files > 0 && version > 0 && ratio > 0)
                else {
                    return Err(AppError::new("internal.bug").with_detail("Invalid import limits"));
                };
                Ok(Self {
                    bytes,
                    files,
                    version,
                    ratio,
                })
            })
            .clone()
    }

    pub(super) fn check(self, bytes: u64, files: u64, path: &str) -> Result<(), AppError> {
        if bytes > self.bytes || files > self.files {
            return Err(limit_error(path));
        }
        Ok(())
    }
}

pub(in crate::foundation::n1_vault) fn limit_error(path: &str) -> AppError {
    AppError::new("io.unreadable").with_detail(json!({"reason": "limit", "path": path}).to_string())
}
