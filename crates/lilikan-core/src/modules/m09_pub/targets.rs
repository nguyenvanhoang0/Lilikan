//! Đích đăng của Truyện và lựa chọn đích mặc định.

use rusqlite::{Connection, OptionalExtension, params};
use uuid::Uuid;

use super::{invalid, replayed, require_enabled};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{OpId, StoryId},
    },
    foundation::{
        n1_vault::{
            object_registry::create_object,
            storage::{DbFile, Vault},
        },
        n6_framework::configuration::ScopeTarget,
    },
};

/// Đích mặc định cùng nhãn do tác giả đặt.
#[derive(Debug, PartialEq, Eq)]
pub struct PublicationTarget {
    pub target_id: Uuid,
    pub name: String,
}

/// Tạo đích với ID là `op_id`. Đích đầu tiên tự làm mặc định; sổ đối tượng và đích ghi cùng giao dịch.
/// Gửi lại cùng Truyện và tên trả ID cũ, khác với đích đang lưu trả `conflict.state` (MHT-06).
/// Truyện thiếu trả `notfound.object`, tên rỗng trả `input.invalid`, tính năng tắt trả `module.off`.
pub fn create_target(
    vault: &Vault,
    op_id: OpId,
    story_id: StoryId,
    name: &str,
    now: UtcMs,
) -> Result<Uuid, AppError> {
    let target_id = op_id.0;
    vault.write(DbFile::Workspace, |tx| {
        let same: Option<bool> = tx
            .query_row(
                "SELECT EXISTS (SELECT 1 FROM pub_targets
                    WHERE target_id = ?1 AND story_id = ?2 AND name = ?3)
                 FROM objects WHERE object_id = ?1",
                params![target_id.as_bytes(), story_id.to_bytes(), name],
                |row| row.get(0),
            )
            .optional()?;
        if let Some(same) = same {
            return replayed(target_id, same);
        }
        require_enabled(tx, ScopeTarget::Story(story_id))?;
        require_name(name)?;
        create_object(tx, target_id, "pub_target", Some(story_id.0), now)?;
        tx.execute(
            "INSERT INTO pub_targets (target_id, story_id, name, is_default, created_utc_ms)
             VALUES (?1, ?2, ?3, NOT EXISTS (
                 SELECT 1 FROM pub_targets WHERE story_id = ?2
             ), ?4)",
            params![target_id.as_bytes(), story_id.to_bytes(), name, now],
        )?;
        Ok(target_id)
    })
}

/// Đọc đích mặc định của Truyện cả khi tính năng đã tắt. Lỗi đọc trả mã `db.*`.
pub fn default_target(
    vault: &Vault,
    story_id: StoryId,
) -> Result<Option<PublicationTarget>, AppError> {
    vault.read(DbFile::Workspace, |conn| {
        Ok(conn
            .query_row(
                "SELECT target_id, name FROM pub_targets WHERE story_id = ?1 AND is_default = 1",
                [story_id.to_bytes()],
                |row| {
                    Ok(PublicationTarget {
                        target_id: Uuid::from_bytes(row.get(0)?),
                        name: row.get(1)?,
                    })
                },
            )
            .optional()?)
    })
}

/// Đổi nhãn đích, giữ ID để lịch sử vẫn dùng được.
/// Đích thiếu trả `notfound.object`, tên rỗng trả `input.invalid`, tính năng tắt trả `module.off`.
pub fn rename_target(vault: &Vault, target_id: Uuid, name: &str) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        require_enabled(tx, ScopeTarget::Story(target_story(tx, target_id)?))?;
        require_name(name)?;
        tx.execute(
            "UPDATE pub_targets SET name = ?2 WHERE target_id = ?1 AND name <> ?2",
            params![target_id.as_bytes(), name],
        )?;
        Ok(())
    })
}

/// Chọn đích mặc định và bỏ cờ ở đích trước trong cùng giao dịch.
/// Đích thiếu trả `notfound.object`; tính năng tắt trả `module.off`.
pub fn set_default_target(vault: &Vault, target_id: Uuid) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let story_id = target_story(tx, target_id)?;
        require_enabled(tx, ScopeTarget::Story(story_id))?;
        tx.execute(
            "UPDATE pub_targets SET is_default = 0
             WHERE story_id = ?1 AND is_default = 1 AND target_id <> ?2",
            params![story_id.to_bytes(), target_id.as_bytes()],
        )?;
        tx.execute(
            "UPDATE pub_targets SET is_default = 1 WHERE target_id = ?1 AND is_default = 0",
            [target_id.as_bytes()],
        )?;
        Ok(())
    })
}

fn target_story(conn: &Connection, target_id: Uuid) -> Result<StoryId, AppError> {
    conn.query_row(
        "SELECT story_id FROM pub_targets WHERE target_id = ?1",
        [target_id.as_bytes()],
        |row| Ok(StoryId::from_bytes(row.get(0)?)),
    )
    .optional()?
    .ok_or_else(|| AppError::new("notfound.object"))
}

fn require_name(name: &str) -> Result<(), AppError> {
    if name.trim().is_empty() {
        return Err(invalid("name", "required", "A target name is required"));
    }
    Ok(())
}
