//! N1 · Kiểm và xem trước gói nhập vào kho hiện có.

mod apply;
mod archive;
mod directory;
mod foreign;
mod legacy;
mod limits;
mod preview;
mod reconcile;
mod records;
mod resume;
mod staging;

pub use apply::{
    ImportDecision, ImportRequest, ImportResult, vault_import, vault_import_with_cancel,
};
pub use staging::{StagedImport, stage_import_package, stage_import_package_with_cancel};

use std::path::Path;

use uuid::Uuid;

use self::limits::Limits;
use super::{
    package::{CodecRegistry, ExternalEndpoint, PackageScope, RestoreCodecRegistry},
    storage::Vault,
};
use crate::common::error::AppError;

/// Xung đột cấp trường không có UUID để ghép vào `ImportMatch`.
#[derive(Debug, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export)]
pub struct ImportConflict {
    /// Mô-đun sở hữu trường.
    pub module: String,
    /// Mã trường trong gói nguồn.
    pub field_code: String,
    /// Khóa nguyên nhân để bên gọi chọn lời báo.
    pub reason_key: String,
    /// Chi tiết chẩn đoán bổ sung của codec.
    pub detail: Option<String>,
}

/// Báo cáo gói đã kiểm, đối chiếu theo một giao dịch đọc của kho hiện có.
#[derive(Debug)]
pub struct ImportPreview {
    /// Mọi trường xung đột, theo nhóm mô-đun.
    pub conflicts: Vec<ImportConflict>,
    pub scope: PackageScope,
    pub snapshot_commit_seq: i64,
    pub missing_endpoints: Vec<ExternalEndpoint>,
    pub matches: Vec<ImportMatch>,
    pub unsupported_codecs: Vec<String>,
}

/// Trạng thái cục bộ của bản ghi khớp ID khi xem trước.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportLocalState {
    Present,
    Placeholder,
    Purged,
}

/// ID đã có ở đích. Revision chỉ tái sử dụng được khi toàn bộ payload trùng.
#[derive(Debug, PartialEq, Eq)]
pub struct ImportMatch {
    pub id: Uuid,
    pub kind: String,
    pub can_reuse: bool,
    pub conflict: Option<AppError>,
    pub using_stories: Vec<Uuid>,
    pub local_state: ImportLocalState,
}

/// Kiểm và xem trước gói v2 dạng thư mục hoặc tệp ZIP; giữ nguyên byte của nguồn
/// và Workspace, không giải nén ra đĩa. Gói ZIP còn qua trần tỷ lệ nén và chỉ nhận
/// tên mục UTF-8, mục lưu thẳng hoặc deflate, không mã hóa.
/// Gói hỏng hoặc vượt trần trả `io.unreadable`; gói yêu cầu bản mới hơn trả
/// `vault.format_newer`; bảng mã cũ có căn cứ trả `io.legacy_encoding`.
pub fn vault_import_preview(
    vault: &Vault,
    source: &Path,
    codecs: &CodecRegistry<'_>,
    restore: &RestoreCodecRegistry<'_>,
) -> Result<ImportPreview, AppError> {
    preview_with_limits(vault, source, codecs, restore, Limits::from_catalog()?)
}

fn preview_with_limits(
    vault: &Vault,
    source: &Path,
    codecs: &CodecRegistry<'_>,
    restore: &RestoreCodecRegistry<'_>,
    limits: Limits,
) -> Result<ImportPreview, AppError> {
    preview_source(
        vault,
        source,
        codecs,
        restore,
        limits,
        &mut ZipProbe::default(),
    )
}

/// Số đo trên đường đọc ZIP thật: mục đã duyệt, lượt mở nội dung, byte giải nén đã đọc.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct ZipProbe {
    // Số mục crate đã lập chỉ mục; 0 khi dừng trước khi dựng chỉ mục.
    indexed: usize,
    listed: usize,
    opens: usize,
    bytes_read: u64,
}

fn preview_source(
    vault: &Vault,
    source: &Path,
    codecs: &CodecRegistry<'_>,
    restore: &RestoreCodecRegistry<'_>,
    limits: Limits,
    probe: &mut ZipProbe,
) -> Result<ImportPreview, AppError> {
    let display = source.display().to_string();
    let root = source
        .canonicalize()
        .map_err(|error| directory::unreadable(&display, error))?;
    directory::validate_location(&root)?;
    // Điểm nối với P-A18: thư mục đi đường cũ, tệp thường đi bộ đọc ZIP.
    let package = if root.is_dir() {
        directory::check_directory(&root, codecs, limits)?
    } else if root.is_file() {
        archive::check_zip(&root, codecs, limits, probe)?
    } else {
        return Err(directory::unreadable(
            &display,
            "Expected a v2 package directory or ZIP file",
        ));
    };
    preview::compare(vault, package, restore)
}

#[cfg(test)]
mod tests;
