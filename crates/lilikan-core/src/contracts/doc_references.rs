//! Hợp đồng đọc tham chiếu Doc có khóa ngoại của các mô-đun trong kho.

use std::{collections::BTreeMap, sync::OnceLock};

use rusqlite::Connection;
use serde::Deserialize;

use crate::common::{error::AppError, id::DocId};

#[derive(Deserialize)]
struct Ownership {
    workspace: BTreeMap<String, Owner>,
}

#[derive(Deserialize)]
struct Owner {
    chu: String,
}

/// Kiểm các liên kết bền của mô-đun tới Doc hoặc sổ đối tượng trong ảnh chụp của bên gọi.
/// Đọc khai báo khóa ngoại hiện hành, kể cả khi mô-đun đã tắt mà dữ liệu vẫn còn.
pub(crate) fn has_module_reference(conn: &Connection, doc: DocId) -> Result<bool, AppError> {
    static OWNERS: OnceLock<Result<Ownership, AppError>> = OnceLock::new();
    let ownership = OWNERS
        .get_or_init(|| {
            toml::from_str(include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../docs/phat-trien/sqlite/so_chu_so_huu.toml"
            )))
            .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))
        })
        .as_ref()
        .map_err(Clone::clone)?;

    // Cùng cách N4 tìm căn cứ giữ revision: tên bảng/cột đến từ SQLite và được trích dẫn
    // bằng %w, còn ID là tham số. Chỉ đọc các bảng mô-đun đã đăng ký chủ sở hữu.
    let mut keys = conn.prepare(
        "SELECT DISTINCT s.name,
                printf('SELECT EXISTS (SELECT 1 FROM \"%w\" WHERE \"%w\" = ?1)', s.name, f.\"from\")
         FROM sqlite_schema s JOIN pragma_foreign_key_list(s.name) f
         WHERE s.type = 'table'
           AND ((f.\"table\" IN ('docs', 'doc_versions', 'doc_revisions') AND f.\"to\" = 'doc_id')
                OR (f.\"table\" = 'objects' AND f.\"to\" = 'object_id'))",
    )?;
    let rows = keys.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
    })?;
    for row in rows {
        let (table, sql) = row?;
        if ownership
            .workspace
            .get(&table)
            .is_some_and(|owner| owner.chu.starts_with('m'))
            && conn.query_row(&sql, [doc.to_bytes()], |row| row.get::<_, bool>(0))?
        {
            return Ok(true);
        }
    }
    Ok(false)
}
