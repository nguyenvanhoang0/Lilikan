//! Kiểu manifest và ngưỡng lô của bộ tệp v2.

use std::{collections::BTreeMap, sync::OnceLock};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::common::error::AppError;

const DEFAULTS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/phat-trien/sqlite/tham_so_mac_dinh.toml"
));

/// Ba phạm vi chụp của bộ tệp. Mục cấp Thư viện dùng ID của Doc độc lập.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", content = "id", rename_all = "snake_case")]
pub enum PackageScope {
    Story(Uuid),
    LibraryItem(Uuid),
    Library,
}

impl PackageScope {
    pub(super) fn kind(self) -> &'static str {
        match self {
            Self::Story(_) => "story",
            Self::LibraryItem(_) => "library_item",
            Self::Library => "library",
        }
    }
}

/// Chính sách chọn lịch sử của bên gọi cho cùng một phạm vi.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HistoryPolicy {
    /// Giữ đầu, tip, mốc có căn cứ bảo vệ và mốc phiên còn lưu.
    Automatic,
    /// Mang cả lịch sử kỹ thuật còn lưu ở mốc chụp.
    Full,
}

impl HistoryPolicy {
    pub(super) fn level(self) -> &'static str {
        match self {
            Self::Automatic => "automatic",
            Self::Full => "full",
        }
    }
}

/// Loại tệp được kê khai. Markdown chỉ có ở gói cung cấp bản đọc nhanh.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PackageFileKind {
    Records,
    Content,
    Asset,
    Readable,
}

/// Đường dẫn tương đối và dấu toàn vẹn tính trên byte của đúng một tệp.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct PackageFile {
    pub path: String,
    pub kind: PackageFileKind,
    pub bytes: u64,
    pub sha256: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub codec: Option<String>,
}

/// Tham chiếu có chủ đích tới một đối tượng ngoài phạm vi đã chụp.
#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub struct ExternalEndpoint {
    pub id: Uuid,
    pub kind: String,
    pub reason: String,
}

/// Kê khai bộ tệp thư mục. Dấu mốc lấy từ cùng giao dịch với các bản ghi.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct PackageManifest {
    pub format_version: u32,
    pub min_reader_format_version: u32,
    pub package_id: Uuid,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vault_id: Option<Uuid>,
    pub kind: String,
    pub scope: PackageScope,
    pub created_utc_ms: i64,
    pub snapshot_commit_seq: i64,
    pub policy_version: u32,
    pub config_version: u32,
    pub history_level: String,
    pub external_endpoints: Vec<ExternalEndpoint>,
    pub module_codecs: BTreeMap<String, String>,
    pub files: Vec<PackageFile>,
}

#[derive(Clone, Copy)]
pub(super) struct Limits {
    pub version: u32,
    pub bytes: usize,
    pub records: usize,
}

#[derive(Deserialize)]
struct Catalog {
    goi: PackageDefaults,
}

#[derive(Deserialize)]
struct PackageDefaults {
    lo_byte: DefaultValue<usize>,
    lo_ban_ghi: DefaultValue<usize>,
    phien_ban_dinh_dang: DefaultValue<u32>,
}

#[derive(Deserialize)]
struct DefaultValue<T> {
    gia_tri: T,
}

pub(super) fn limits() -> Result<Limits, AppError> {
    static LIMITS: OnceLock<Result<Limits, AppError>> = OnceLock::new();
    LIMITS
        .get_or_init(|| {
            let catalog: Catalog = toml::from_str(DEFAULTS)
                .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?;
            let goi = catalog.goi;
            let bytes = goi.lo_byte.gia_tri.checked_mul(1024 * 1024);
            let bytes = bytes.filter(|value| *value > 0).ok_or_else(|| {
                AppError::new("internal.bug").with_detail("Invalid package byte limit")
            })?;
            if goi.lo_ban_ghi.gia_tri == 0 {
                return Err(
                    AppError::new("internal.bug").with_detail("Invalid package record limit")
                );
            }
            Ok(Limits {
                version: goi.phien_ban_dinh_dang.gia_tri,
                bytes,
                records: goi.lo_ban_ghi.gia_tri,
            })
        })
        .clone()
}

pub(super) fn codec_directory(name: &str) -> String {
    format!("records/modules/{name}")
}

pub(super) fn valid_codec_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
}

pub(super) fn asset_path(hash: &str) -> Option<String> {
    if hash.len() == 64
        && hash
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
    {
        Some(format!("assets/{}/{hash}", &hash[..2]))
    } else {
        None
    }
}
