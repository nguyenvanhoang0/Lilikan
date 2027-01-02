//! Ngôn ngữ của chữ do lõi sinh ra: theo Truyện, hoặc theo giao diện (P-U06).

use rusqlite::{Connection, OptionalExtension};
use serde_json::Value;
use uuid::Uuid;

use super::{
    ScopeTarget,
    catalog::catalog,
    local::stored_on_machine,
    scope::{ScopeSource, resolve_scope_path, selections_at},
    setting::LANG_DEFAULT,
};
use crate::common::{
    core_text::TextLanguage,
    error::AppError,
    id::{LibraryId, StoryId},
};

const INTERFACE_LANGUAGE: &str = "ui.lang";

/// Ngôn ngữ giao diện của kho đang mở. Giao diện hiện chỉ sang tiếng Anh khi tác giả đã chọn «en»: «sys» và
/// chưa chọn vẫn là tiếng Việt. P-U05 nối «sys» với Windows thì sửa ở đây.
pub fn interface_language(conn: &Connection) -> Result<TextLanguage, AppError> {
    let chosen = stored_on_machine(conn, INTERFACE_LANGUAGE)?;
    Ok(match chosen.as_ref().and_then(Value::as_str) {
        Some("en") => TextLanguage::English,
        _ => TextLanguage::Vietnamese,
    })
}

/// Ngôn ngữ của mẫu trong Truyện hay Thư viện, kể cả Truyện ở Lưu trữ. Thư viện không có chỗ đặt ngôn ngữ
/// riêng nên theo giao diện. Phạm vi không có hoặc đã xóa vĩnh viễn trả `notfound.object`.
pub(crate) fn scope_text_language(
    conn: &Connection,
    scope_id: Uuid,
) -> Result<TextLanguage, AppError> {
    let scope: Option<(String, bool)> = conn
        .prepare_cached(
            "SELECT scope_kind, EXISTS (SELECT 1 FROM scopes WHERE scope_kind = 'library')
             FROM scopes WHERE scope_id = ?1",
        )?
        .query_row([scope_id.as_bytes()], |row| Ok((row.get(0)?, row.get(1)?)))
        .optional()?;
    let target = match scope {
        Some((kind, _)) if kind == "library" => ScopeTarget::Library(LibraryId(scope_id)),
        Some((_, true)) => ScopeTarget::Story(StoryId(scope_id)),
        // Kho cũ chưa có phạm vi Thư viện thì chưa lớp nào đặt được ngôn ngữ.
        Some((_, false)) => return Ok(TextLanguage::default()),
        None => return Err(AppError::new("notfound.object")),
    };
    let path = resolve_scope_path(conn, target, true)?;
    let setting = selections_at(conn, catalog()?, &path, target, None)?
        .settings
        .remove(LANG_DEFAULT);
    let Some(setting) = setting else {
        return Ok(TextLanguage::default());
    };
    if path.story.is_none() && setting.source == ScopeSource::Catalog {
        return interface_language(conn);
    }
    // Giá trị rỗng dùng mặc định danh mục, như `default_doc_language`.
    Ok(match setting.value.as_str() {
        None | Some("") => TextLanguage::default(),
        Some(tag) => TextLanguage::of_tag(tag),
    })
}
