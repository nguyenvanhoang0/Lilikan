//! N1 công bố byte ảnh theo SHA-256 trước khi lưu tham chiếu (17 §5.4).

use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, Read, Seek, Write};
use std::path::{Path, PathBuf};

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use super::storage::{DbFile, Vault};
use crate::common::{breakpoint::breakpoint, error::AppError};

/// Metadata đầu vào của ca nhập; hash có sẵn thì đối chiếu với byte đã đọc.
pub struct AssetInput<'a> {
    pub byte_size: u64,
    pub mime_type: &'a str,
    pub sha256: Option<&'a str>,
}

/// Metadata của byte đã công bố trong kho.
#[derive(Debug, PartialEq, Eq)]
pub struct AssetObject {
    pub sha256: String,
    pub byte_size: i64,
    pub mime_type: String,
}

/// Byte đã xác thực và flush vào tệp tạm của kho; hủy lượt nhập thì bỏ tệp tạm.
pub struct StagedAsset {
    temporary: TemporaryAsset,
    object: AssetObject,
    // Giữ khóa kho khi còn tệp tạm có chủ trong tiến trình.
    _vault: Vault,
}

struct TemporaryAsset {
    path: PathBuf,
    #[cfg(test)]
    preserve_after_interruption: bool,
}

impl Drop for TemporaryAsset {
    fn drop(&mut self) {
        #[cfg(test)]
        if self.preserve_after_interruption {
            return;
        }
        // Sau đổi tên đường dẫn này không còn; chỉ dọn tệp tạm do lượt nhập tạo.
        let _ = fs::remove_file(&self.path);
    }
}

impl Vault {
    /// Ghi theo luồng vào vùng tạm và gọi bộ xác thực kiểu của ca nhập trên byte đã ghi.
    /// Sai độ dài, hash hoặc kiểu ảnh trả `io.unreadable`; độ dài vượt SQLite trả `input.too_large`.
    pub fn stage_asset(
        &self,
        source: impl Read,
        input: AssetInput<'_>,
        validate_type: impl FnOnce(&mut dyn Read, &str) -> Result<(), AppError>,
    ) -> Result<StagedAsset, AppError> {
        let byte_size = i64::try_from(input.byte_size)
            .map_err(|error| AppError::new("input.too_large").with_detail(error.to_string()))?;
        if input
            .mime_type
            .strip_prefix("image/")
            .is_none_or(str::is_empty)
        {
            return Err(AppError::new("io.unreadable").with_detail("Expected an image MIME type"));
        }
        let directory = self.directory().join("assets");
        fs::create_dir_all(&directory)?;
        let path = directory.join(format!(".{}.tmp", Uuid::new_v4()));
        let mut file = OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(&path)?;
        let temporary = TemporaryAsset {
            path,
            #[cfg(test)]
            preserve_after_interruption: false,
        };
        let result = (|| {
            // Đọc thêm tối đa một byte để phát hiện nguồn dài hơn metadata.
            let mut reader = BufReader::new(source.take(input.byte_size + 1));
            let mut digest = Sha256::new();
            let mut written = 0u64;
            loop {
                let bytes = reader.fill_buf()?;
                if bytes.is_empty() {
                    break;
                }
                file.write_all(bytes)?;
                digest.update(bytes);
                let length = bytes.len();
                written += length as u64;
                reader.consume(length);
            }
            let sha256 = format!("{:x}", digest.finalize());
            if written != input.byte_size || input.sha256.is_some_and(|expected| expected != sha256)
            {
                return Err(
                    AppError::new("io.unreadable").with_detail("Asset size or hash mismatch")
                );
            }
            file.rewind()?;
            validate_type(&mut file, input.mime_type)?;
            // Đóng tệp sau flush để Windows có thể đổi tên tệp trong bước công bố.
            file.sync_all()?;
            Ok(AssetObject {
                sha256,
                byte_size,
                mime_type: input.mime_type.to_owned(),
            })
        })();
        drop(file);
        result.map(|object| StagedAsset {
            temporary,
            object,
            _vault: self.clone(),
        })
    }

    /// Công bố byte và đăng ký trong giao dịch ghi workspace được cấp bởi chính kho này.
    /// Ca dùng gắn tham chiếu trong cùng giao dịch. Rollback có thể để lại tệp hợp lệ cho lượt sau dùng lại.
    /// Byte cũ thiếu hoặc sai hash trả `io.unreadable`. Giao dịch sai đích hoặc tệp tạm
    /// của kho khác trả `conflict.state` trước khi công bố.
    pub fn publish_asset(
        &self,
        tx: &Transaction<'_>,
        staged: StagedAsset,
    ) -> Result<AssetObject, AppError> {
        self.require_workspace_write(tx)?;
        let StagedAsset {
            temporary, object, ..
        } = staged;
        #[cfg(test)]
        let mut temporary = temporary;
        let directory = self.directory().join("assets");
        if temporary.path.parent() != Some(directory.as_path()) {
            return Err(
                AppError::new("conflict.state").with_detail("Asset belongs to another vault")
            );
        }
        let (shard, path) = hash_path(&directory, &object.sha256)?;
        let existing = asset_object(tx, &object.sha256)?;
        if let Some(existing) = existing {
            if existing.byte_size != object.byte_size {
                return Err(
                    AppError::new("io.unreadable").with_detail("Stored asset size mismatch")
                );
            }
            verify_file(&path, &existing)?;
            return Ok(existing);
        }

        if path.try_exists()? {
            // Có thể tiến trình trước dừng sau khi đổi tên và trước khi commit.
            verify_file(&path, &object)?;
        } else {
            breakpoint!("vault.after_tmp_write", {
                // Giữ trạng thái đĩa sau đồng bộ tệp tạm như khi tiến trình bị ngắt.
                temporary.preserve_after_interruption = true;
            });
            fs::create_dir_all(&shard)?;
            #[cfg(test)]
            crate::common::file_ops::rename("vault.rename_tmp", &temporary.path, &path)?;
            #[cfg(not(test))]
            fs::rename(&temporary.path, &path)?;
        }
        // Trên Unix, flush cả tên vừa công bố và các thư mục có thể vừa tạo.
        #[cfg(unix)]
        {
            File::open(&shard)?.sync_all()?;
            File::open(&directory)?.sync_all()?;
            File::open(self.directory())?.sync_all()?;
        }
        tx.execute(
            "INSERT INTO asset_objects (sha256, byte_size, mime_type, first_seen_utc_ms)
             VALUES (?1, ?2, ?3, ?4)",
            params![
                object.sha256,
                object.byte_size,
                object.mime_type,
                self.utc_now_ms()?
            ],
        )?;
        Ok(object)
    }

    /// Mở byte đã đăng ký, kiểm tra độ dài và SHA-256 rồi đưa con trỏ về đầu tệp.
    /// Thiếu metadata, thiếu byte hoặc hash sai trả `io.unreadable`.
    pub fn read_asset(&self, sha256: &str) -> Result<(AssetObject, File), AppError> {
        let (_, path) = hash_path(&self.directory().join("assets"), sha256)?;
        let object = self
            .read(DbFile::Workspace, |conn| asset_object(conn, sha256))?
            .ok_or_else(|| AppError::new("io.unreadable").with_detail("Asset is not registered"))?;
        let file = verify_file(&path, &object)?;
        Ok((object, file))
    }
}

pub(super) fn remove_interrupted_staging(workspace: &Path) -> Result<(), AppError> {
    let directory = workspace.join("assets");
    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error.into()),
    };
    for entry in entries {
        let entry = entry?;
        let name = entry.file_name();
        if name
            .to_str()
            .and_then(|name| name.strip_prefix('.')?.strip_suffix(".tmp"))
            .and_then(|id| Uuid::parse_str(id).ok())
            .is_some_and(|id| name == format!(".{id}.tmp").as_str())
            && entry.file_type()?.is_file()
        {
            fs::remove_file(entry.path())?;
        }
    }
    Ok(())
}

fn hash_path(directory: &Path, sha256: &str) -> Result<(PathBuf, PathBuf), AppError> {
    // DDL v0: assets/<2 ký tự đầu>/<sha256>.
    if sha256.len() != 2 * <Sha256 as Digest>::output_size()
        || !sha256
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
    {
        return Err(AppError::new("io.unreadable").with_detail("Invalid asset hash"));
    }
    let shard = directory.join(&sha256[..2]);
    let path = shard.join(sha256);
    Ok((shard, path))
}

fn asset_object(conn: &Connection, sha256: &str) -> Result<Option<AssetObject>, AppError> {
    Ok(conn
        .query_row(
            "SELECT byte_size, mime_type FROM asset_objects WHERE sha256 = ?1",
            [sha256],
            |row| {
                Ok(AssetObject {
                    sha256: sha256.to_owned(),
                    byte_size: row.get(0)?,
                    mime_type: row.get(1)?,
                })
            },
        )
        .optional()?)
}

fn verify_file(path: &Path, object: &AssetObject) -> Result<File, AppError> {
    let mut file = File::open(path)?;
    let mut digest = Sha256::new();
    let count = io::copy(&mut file, &mut digest)?;
    if i64::try_from(count).ok() != Some(object.byte_size)
        || format!("{:x}", digest.finalize()) != object.sha256
    {
        return Err(
            AppError::new("io.unreadable").with_detail("Stored asset size or hash mismatch")
        );
    }
    file.rewind()?;
    Ok(file)
}
