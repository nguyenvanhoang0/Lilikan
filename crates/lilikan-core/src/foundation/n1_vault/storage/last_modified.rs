//! Lần sửa cuối của cả kho, để tác giả nhận ra kho khi danh sách kho bị mất (P-C47, ca 2b).

use super::{DbFile, Vault};
use crate::common::{UtcMs, error::AppError};

impl Vault {
    /// Giờ sửa muộn nhất của mọi đối tượng. Chữ của Doc không tính vào đây mà vào `last_edited` của Kệ.
    /// Đọc cả bảng đối tượng, nên không gọi ở đường mở kho thường.
    pub fn last_modified_utc_ms(&self) -> Result<Option<UtcMs>, AppError> {
        self.read(DbFile::Workspace, |conn| {
            Ok(
                conn.query_row("SELECT max(updated_utc_ms) FROM objects", [], |row| {
                    row.get(0)
                })?,
            )
        })
    }
}
