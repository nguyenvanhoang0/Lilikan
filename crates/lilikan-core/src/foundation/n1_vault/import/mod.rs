//! N1 · Kiểm và xem trước gói nhập vào kho hiện có.

mod apply;
mod directory;
mod foreign;
mod legacy;
mod limits;
mod preview;
mod reconcile;
mod records;
mod staging;

pub use apply::{ImportDecision, ImportRequest, ImportResult, vault_import};
pub use staging::{StagedImport, stage_import_package};

use std::path::Path;

use uuid::Uuid;

use self::limits::Limits;
use super::{
    package::{CodecRegistry, ExternalEndpoint, PackageScope},
    storage::Vault,
};
use crate::common::error::AppError;

/// Báo cáo gói đã kiểm, đối chiếu theo một giao dịch đọc của kho hiện có.
#[derive(Debug)]
pub struct ImportPreview {
    pub scope: PackageScope,
    pub snapshot_commit_seq: i64,
    pub missing_endpoints: Vec<ExternalEndpoint>,
    pub matches: Vec<ImportMatch>,
    pub unsupported_codecs: Vec<String>,
}

/// ID đã có ở đích. Revision chỉ tái sử dụng được khi toàn bộ payload trùng.
#[derive(Debug, PartialEq, Eq)]
pub struct ImportMatch {
    pub id: Uuid,
    pub kind: String,
    pub can_reuse: bool,
    pub conflict: Option<AppError>,
    pub using_stories: Vec<Uuid>,
}

/// Kiểm và xem trước gói thư mục v2; giữ nguyên byte của nguồn và Workspace.
/// Gói hỏng hoặc vượt trần trả `io.unreadable`; gói yêu cầu bản mới hơn trả
/// `vault.format_newer`; bảng mã cũ có căn cứ trả `io.legacy_encoding`.
pub fn vault_import_preview(
    vault: &Vault,
    source: &Path,
    codecs: &CodecRegistry<'_>,
) -> Result<ImportPreview, AppError> {
    preview_with_limits(vault, source, codecs, Limits::from_catalog()?)
}

fn preview_with_limits(
    vault: &Vault,
    source: &Path,
    codecs: &CodecRegistry<'_>,
    limits: Limits,
) -> Result<ImportPreview, AppError> {
    preview_source(vault, source, codecs, limits, &mut ZipProbe::default())
}

/// Số đo trên đường đọc ZIP thật: mục đã duyệt, lượt mở nội dung, byte giải nén đã đọc.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct ZipProbe {
    listed: usize,
    opens: usize,
    bytes_read: u64,
}

fn preview_source(
    vault: &Vault,
    source: &Path,
    codecs: &CodecRegistry<'_>,
    limits: Limits,
    probe: &mut ZipProbe,
) -> Result<ImportPreview, AppError> {
    let _ = probe;
    let package = directory::check_directory(source, codecs, limits)?;
    preview::compare(vault, package)
}

#[cfg(test)]
mod tests;
