//! M2 · Wiki. Định nghĩa theo phạm vi, giá trị nền và mục riêng của hồ sơ.

use rusqlite::{Connection, OptionalExtension};
use uuid::Uuid;

use crate::common::error::{AppError, FieldError};

pub mod catalog;
pub mod definition;
pub mod section;
pub mod value;

#[cfg(test)]
mod tests;

const PROFILE_KIND: &str = "wiki_profile";

fn invalid(field: &str) -> AppError {
    let mut error = AppError::new("input.invalid");
    error.fields = Some(vec![FieldError {
        field: field.into(),
        reason_key: "invalid".into(),
    }]);
    error
}

fn require_scope(conn: &Connection, scope_id: Uuid) -> Result<(), AppError> {
    let exists = conn
        .prepare("SELECT 1 FROM scopes WHERE scope_id = ?1")?
        .exists([scope_id.as_bytes()])?;
    if !exists {
        return Err(AppError::new("notfound.object").with_detail("Wiki scope not found"));
    }
    Ok(())
}

fn profile_scope(conn: &Connection, profile_id: Uuid) -> Result<Uuid, AppError> {
    let scope: Option<[u8; 16]> = conn.query_row(
        "SELECT o.owner_scope_id FROM wiki_profiles AS p JOIN objects AS o ON o.object_id = p.profile_id
         WHERE p.profile_id = ?1 AND o.kind = ?2",
        rusqlite::params![profile_id.as_bytes(), PROFILE_KIND],
        |row| row.get(0),
    ).optional()?.flatten();
    scope
        .map(Uuid::from_bytes)
        .ok_or_else(|| AppError::new("notfound.object").with_detail("Wiki profile scope not found"))
}
