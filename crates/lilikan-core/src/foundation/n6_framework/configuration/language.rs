//! Ngôn ngữ của chữ do lõi sinh ra: theo Truyện, hoặc theo giao diện (P-U06).

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde_json::Value;
use uuid::Uuid;

use super::{
    ScopeTarget,
    catalog::catalog,
    local::stored_on_machine,
    scope::{resolve_scope_path, selections_at},
    setting::{LANG_DEFAULT, ScopeChange, store_scope_setting},
};
use crate::{
    common::{
        UtcMs,
        core_text::TextLanguage,
        error::AppError,
        id::{LibraryId, OpId, StoryId},
    },
    contracts::templates::TemplateHook,
    foundation::n2_library::{is_unwritten, translate_chapter_kinds},
};

pub(super) const INTERFACE_LANGUAGE: &str = "ui.lang";

/// Ngôn ngữ giao diện của kho đang mở; chưa chọn là tiếng Việt.
pub fn interface_language(conn: &Connection) -> Result<TextLanguage, AppError> {
    Ok(chosen_interface_language(conn)?.unwrap_or_default())
}

/// Như [`interface_language`], trống khi tác giả chưa chọn. Giao diện hiện chỉ sang tiếng Anh khi đã chọn «en»:
/// «sys» vẫn là tiếng Việt. P-U05 nối «sys» với Windows thì sửa ở đây.
pub(super) fn chosen_interface_language(
    conn: &Connection,
) -> Result<Option<TextLanguage>, AppError> {
    let chosen = stored_on_machine(conn, INTERFACE_LANGUAGE)?;
    Ok(chosen.map(|value| match value.as_str() {
        Some("en") => TextLanguage::English,
        _ => TextLanguage::Vietnamese,
    }))
}

/// Ngôn ngữ đặt cho Truyện hay Thư viện, kể cả Truyện ở Lưu trữ. Chữ của mẫu đã gieo thì hỏi
/// [`template_language`](crate::contracts::templates::template_language).
/// Phạm vi không có hoặc đã xóa vĩnh viễn trả `notfound.object`.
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
    // Giá trị rỗng dùng mặc định danh mục, như `default_doc_language`.
    Ok(match setting.as_ref().and_then(|set| set.value.as_str()) {
        None | Some("") => TextLanguage::default(),
        Some(tag) => TextLanguage::of_tag(tag),
    })
}

/// Đưa mẫu còn nguyên về ngôn ngữ hiện hành của phạm vi (ca 4b). Đã có hồ sơ hoặc quan hệ, kể cả ở Lưu trữ, thì
/// giữ mọi chữ.
pub(in crate::foundation) fn translate_templates(
    tx: &Transaction<'_>,
    scope_id: Uuid,
    hooks: &[&dyn TemplateHook],
) -> Result<(), AppError> {
    let in_use: bool = tx.query_row(
        "SELECT EXISTS (SELECT 1 FROM objects WHERE owner_scope_id = ?1
                        AND kind IN ('wiki_profile', 'rel_relation') AND lifecycle <> 'purged_stub')",
        [scope_id.as_bytes()],
        |row| row.get(0),
    )?;
    if in_use {
        return Ok(());
    }
    let language = scope_text_language(tx, scope_id)?;
    translate_chapter_kinds(tx, scope_id, language)?;
    for hook in hooks {
        hook.translate(tx, scope_id, language)?;
    }
    Ok(())
}

/// Ngôn ngữ giao diện vừa đổi: kho chưa có chữ nào thì Thư viện đổi theo (ca 1b), nên nháp rời và hồ sơ Dùng
/// chung theo nó. Kho đã có chữ thì Thư viện giữ nguyên (ca 1c).
pub(super) fn interface_changed(
    tx: &Transaction<'_>,
    op_id: OpId,
    hooks: &[&dyn TemplateHook],
    now: UtcMs,
) -> Result<(), AppError> {
    let library: Option<[u8; 16]> = tx
        .query_row(
            "SELECT scope_id FROM scopes WHERE scope_kind = 'library'",
            params![],
            |row| row.get(0),
        )
        .optional()?;
    let Some(library) = library.map(LibraryId::from_bytes) else {
        return Ok(());
    };
    if !is_unwritten(tx)? {
        return Ok(());
    }
    // Tiếng Việt là mặc định của danh mục nên chỉ cần bỏ dòng đã đặt.
    let value = match interface_language(tx)? {
        TextLanguage::Vietnamese => Value::Null,
        language => language.tag().into(),
    };
    let change = ScopeChange {
        op_id,
        target: ScopeTarget::Library(library),
        scope_id: library.0,
        key: LANG_DEFAULT,
        value: &value,
    };
    if store_scope_setting(tx, &change, now)? {
        translate_templates(tx, library.0, hooks)?;
    }
    Ok(())
}
