//! Trần đọc tệp rời, lấy từ bảng tham số.

use std::sync::OnceLock;

use serde::Deserialize;

use crate::{
    common::error::AppError,
    foundation::n1_vault::import::limits::{DEFAULTS, limit_error},
};

const GIB: u64 = 1024 * 1024 * 1024;

/// Độ sâu XML tối đa. Bảng lồng bảng của Word sâu nhất cũng chỉ vài chục cấp.
pub(super) const XML_DEPTH: usize = 256;

#[derive(Clone, Copy, Debug)]
pub(super) struct Limits {
    /// Byte giải nén của các phần thật sự đọc, cũng là trần bộ nhớ của kết quả.
    pub bytes: u64,
    /// Byte giải nén trên byte nén của chính các phần đó.
    pub ratio: u64,
    /// Số mục trong thư mục trung tâm của ZIP.
    pub entries: u64,
    pub chapters: usize,
    pub title: usize,
}

#[derive(Deserialize)]
struct Catalog {
    goi: Package,
    thu_vien: Library,
}

#[derive(Deserialize)]
struct Package {
    giai_nen_so_tep_toi_da: Value<u64>,
    tep_roi_byte_toi_da: Value<u64>,
    tep_roi_ti_le_toi_da: Value<u64>,
    tep_roi_so_chuong_toi_da: Value<usize>,
}

#[derive(Deserialize)]
struct Library {
    ten_toi_da: Value<usize>,
}

#[derive(Deserialize)]
struct Value<T> {
    gia_tri: T,
}

impl Limits {
    pub(super) fn from_catalog() -> Result<Self, AppError> {
        static LIMITS: OnceLock<Result<Limits, AppError>> = OnceLock::new();
        LIMITS
            .get_or_init(|| {
                let catalog: Catalog = toml::from_str(DEFAULTS).map_err(|error| {
                    AppError::new("internal.bug").with_detail(error.to_string())
                })?;
                Ok(Self {
                    bytes: catalog.goi.tep_roi_byte_toi_da.gia_tri.saturating_mul(GIB),
                    ratio: catalog.goi.tep_roi_ti_le_toi_da.gia_tri,
                    entries: catalog.goi.giai_nen_so_tep_toi_da.gia_tri,
                    chapters: catalog.goi.tep_roi_so_chuong_toi_da.gia_tri,
                    title: catalog.thu_vien.ten_toi_da.gia_tri,
                })
            })
            .clone()
    }
}

/// Ngân sách bộ nhớ của danh sách khối. Tệp toàn đoạn rỗng tốn bộ nhớ gấp nhiều lần
/// chữ của nó, nên trần byte đọc chưa đủ chặn.
pub(super) struct Budget {
    used: u64,
    limit: u64,
}

impl Budget {
    pub(super) fn new(limits: Limits) -> Self {
        Self {
            used: 0,
            limit: limits.bytes,
        }
    }

    pub(super) fn spend(&mut self, bytes: usize) -> Result<(), AppError> {
        self.used = self.used.saturating_add(bytes as u64);
        if self.used > self.limit {
            return Err(limit_error("blocks"));
        }
        Ok(())
    }
}
