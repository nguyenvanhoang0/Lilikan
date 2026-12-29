//! Nhịp của gói Toàn Thư viện tự động (17 §7.3, phiếu P-A92).

use std::path::Path;

use rusqlite::Transaction;

use super::{Backup, PackageScope, StagingIo, publications, support};
use crate::{common::error::AppError, foundation::n1_vault::storage::DbFile};

impl Backup<'_> {
    /// Nơi lưu đang thiếu gói Toàn Thư viện hoặc gói gần nhất đã quá nhịp, và kho có dữ liệu để giữ.
    /// Chỉ đọc chỉ dấu và giờ công bố, không đọc kiểm gói. Trả lỗi `io.*` khi nơi lưu không đọc được.
    pub fn library_is_due(&self, destination: &Path) -> Result<bool, AppError> {
        let io = StagingIo(Some(self.clock));
        let source = support::source(self.vault, PackageScope::Library)?;
        let root = support::root(io, &support::destination(io, destination)?, source)?;
        if let Some(published) = publications::current_publication_time(io, &root)? {
            // Giờ công bố ở tương lai nghĩa là đồng hồ từng bị lùi: không tin, để không ngừng tạo mãi.
            let age = self.vault.utc_now_ms()?.saturating_sub(published);
            if (0..support::limits()?.library_interval_ms).contains(&age) {
                return Ok(false);
            }
        }
        self.has_content()
    }

    /// Kho có thứ tác giả đã làm ra: Truyện, bản thảo, hoặc đối tượng ở Thư viện như ý tưởng, hồ sơ Dùng chung.
    fn has_content(&self) -> Result<bool, AppError> {
        Ok(!self.automatic_scopes()?.is_empty()
            || self
                .vault
                .read_transaction(DbFile::Workspace, has_library_objects)?)
    }
}

/// Truyện và bản thảo rỗng đã được `automatic_scopes` lọc, nên không tính lại ở đây.
fn has_library_objects(tx: &Transaction<'_>) -> Result<bool, AppError> {
    Ok(tx.query_row(
        "SELECT EXISTS (
           SELECT 1 FROM objects o JOIN scopes s ON s.scope_id = o.owner_scope_id
           WHERE s.scope_kind = 'library' AND o.lifecycle <> 'purged_stub'
             AND o.kind NOT IN ('library', 'context', 'doc', 'doc_version'))",
        [],
        |row| row.get(0),
    )?)
}
