//! N2 quản lý mục Ảnh, N1 công bố và kiểm byte theo hash.
mod normalize;
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{OpId, StoryId},
    },
    foundation::n1_vault::{
        assets::AssetInput,
        object_registry::create_object,
        storage::{DbFile, Vault},
    },
};
use rusqlite::{Connection, OptionalExtension, Row, Transaction, params};
use serde::{Deserialize, Serialize};
use std::{fs::File, path::Path};
use ts_rs::TS;
use uuid::Uuid;

/// Phiên bản hiện hành của mục Ảnh.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibraryImage {
    pub asset_id: Uuid,
    pub display_name: String,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub mime: String,
    pub byte_size: i64,
    pub created_utc_ms: UtcMs,
}
/// Nhập một nguồn chỉ đọc vào phạm vi đã chọn.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibImageImportReq {
    pub op_id: OpId,
    pub scope_id: Uuid,
    pub path: String,
    pub display_name: Option<String>,
}
/// Mục mới hoặc mục trùng trong cùng phạm vi.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibImageImportRes {
    pub image: LibraryImage,
    pub reused: bool,
}
/// Lọc theo chuỗi con và phân trang sau khi lọc.
#[derive(Default, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibImageListReq {
    pub story_id: Option<StoryId>,
    pub offset: Option<u32>,
    pub limit: Option<u32>,
    pub name_filter: Option<String>,
}
/// Tổng trước phân trang và các mục trên trang.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibImageListRes {
    pub images: Vec<LibraryImage>,
    pub total: i64,
}
/// Đọc theo ID ổn định của mục.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibImageReadReq {
    pub asset_id: Uuid,
}
/// Luồng tệp N1 đã kiểm, adapter chuyển thẳng byte.
#[derive(Debug)]
pub struct LibImageReadRes {
    pub mime: String,
    pub bytes: File,
}

const SELECT:&str="SELECT i.asset_id,i.display_name,v.width,v.height,b.mime_type,b.byte_size,i.created_utc_ms,v.sha256
 FROM asset_items i JOIN objects o ON o.object_id=i.asset_id
 JOIN asset_versions v ON v.asset_id=i.asset_id AND v.ver=i.current_ver
 JOIN asset_objects b ON b.sha256=v.sha256
 JOIN scopes s ON s.scope_id=i.owner_scope_id
 WHERE i.folder='images' AND o.lifecycle='active' AND o.presence='present'";
fn image(r: &Row<'_>) -> rusqlite::Result<LibraryImage> {
    Ok(LibraryImage {
        asset_id: Uuid::from_bytes(r.get(0)?),
        display_name: r.get(1)?,
        width: r.get(2)?,
        height: r.get(3)?,
        mime: r.get(4)?,
        byte_size: r.get(5)?,
        created_utc_ms: r.get(6)?,
    })
}
fn existing(db: &Connection, req: &LibImageImportReq) -> Result<Option<LibraryImage>, AppError> {
    Ok(db
        .query_row(
            &format!("{SELECT} AND i.owner_scope_id=? AND i.asset_id=?"),
            params![req.scope_id.as_bytes(), req.op_id.to_bytes()],
            image,
        )
        .optional()?)
}
/// Liệt kê ảnh còn hoạt động của Thư viện và Truyện. Chuyển tiếp lỗi đọc kho.
pub fn lib_image_list(vault: &Vault, req: LibImageListReq) -> Result<LibImageListRes, AppError> {
    vault.read(DbFile::Workspace, |db| {
        let mut q = db.prepare(&format!(
            "{SELECT} AND (s.scope_kind='library' OR (s.scope_kind='story' AND s.scope_id=?))
 ORDER BY i.created_utc_ms DESC,i.asset_id"
        ))?;
        let filter = req
            .name_filter
            .as_deref()
            .unwrap_or_default()
            .to_lowercase();
        let mut images = Vec::new();
        let mut total = 0i64;
        for row in q.query_map([req.story_id.map(|id| id.to_bytes())], image)? {
            let item = row?;
            if !filter.is_empty() && !item.display_name.to_lowercase().contains(&filter) {
                continue;
            }
            if total >= i64::from(req.offset.unwrap_or_default())
                && req.limit.is_none_or(|n| images.len() < n as usize)
            {
                images.push(item);
            }
            total += 1;
        }
        Ok(LibImageListRes { images, total })
    })
}
/// Thiếu mục, byte hoặc hash sai trả io.unreadable.
pub fn lib_image_read(vault: &Vault, req: LibImageReadReq) -> Result<LibImageReadRes, AppError> {
    let hash: String = vault.read(DbFile::Workspace, |db| {
        db.query_row(
            &format!("{SELECT} AND i.asset_id=?"),
            [req.asset_id.as_bytes()],
            |r| r.get(7),
        )
        .optional()?
        .ok_or_else(|| AppError::new("io.unreadable"))
    })?;
    let (obj, bytes) = vault.read_asset(&hash)?;
    Ok(LibImageReadRes {
        mime: obj.mime_type,
        bytes,
    })
}
/// Nhập ảnh. Nguồn sai loại trả input.invalid, vượt trần trả input.too_large.
pub fn lib_image_import(
    vault: &Vault,
    req: LibImageImportReq,
    now: UtcMs,
) -> Result<LibImageImportRes, AppError> {
    import(vault, req, now, |_, _| Ok(()))
}
fn import(
    vault: &Vault,
    req: LibImageImportReq,
    now: UtcMs,
    after: impl FnOnce(&Transaction<'_>, &str) -> Result<(), AppError>,
) -> Result<LibImageImportRes, AppError> {
    if let Some(image) = vault.read(DbFile::Workspace, |db| existing(db, &req))? {
        return Ok(LibImageImportRes {
            image,
            reused: false,
        });
    }
    let path = Path::new(&req.path);
    let source = File::open(path)?;
    let size = source.metadata()?.len();
    let data = normalize::read(source, size, || {})?;
    let staged = vault.stage_asset(
        data.bytes.as_slice(),
        AssetInput {
            byte_size: data.bytes.len() as u64,
            mime_type: data.mime,
            sha256: None,
        },
        |_, _| Ok(()),
    )?;
    // Một lượt khác có thể đã commit trong lúc giải mã.
    vault.write(DbFile::Workspace, |tx| {
        if let Some(image) = existing(tx, &req)? {
            return Ok(LibImageImportRes {
                image,
                reused: false,
            });
        }
        let scope = req.scope_id.as_bytes();
        let allowed: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM scopes
             WHERE scope_id=? AND scope_kind IN ('library','story'))",
            [scope],
            |r| r.get(0),
        )?;
        if !allowed {
            return Err(AppError::new("input.invalid"));
        }
        let obj = vault.publish_asset(tx, staged)?;
        let sql = format!(
            "{SELECT} AND i.owner_scope_id=? AND v.sha256=?
             ORDER BY i.created_utc_ms,i.asset_id LIMIT 1"
        );
        let duplicate = tx
            .query_row(&sql, params![scope, obj.sha256], image)
            .optional()?;
        if let Some(image) = duplicate {
            return Ok(LibImageImportRes {
                image,
                reused: true,
            });
        }
        let id = req.op_id.0;
        let name = req
            .display_name
            .as_deref()
            .or_else(|| path.file_stem()?.to_str())
            .ok_or_else(normalize::invalid)?;
        create_object(tx, id, "asset", Some(req.scope_id), now)?;
        tx.execute(
            "INSERT INTO asset_items(asset_id,owner_scope_id,display_name,created_utc_ms)
             VALUES(?,?,?,?)",
            params![id.as_bytes(), scope, name, now],
        )?;
        tx.execute(
            "INSERT INTO asset_versions
             (asset_id,ver,sha256,width,height,exif_stripped,created_utc_ms)
             VALUES(?,1,?,?,?,1,?)",
            params![id.as_bytes(), obj.sha256, data.width, data.height, now],
        )?;
        after(tx, &obj.sha256)?;
        let image = existing(tx, &req)?.ok_or_else(|| AppError::new("internal.bug"))?;
        Ok(LibImageImportRes {
            image,
            reused: false,
        })
    })
}

#[cfg(test)]
mod tests;
