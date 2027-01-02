//! Mẫu có sẵn đã gieo vào một phạm vi: đang ở ngôn ngữ nào, và điểm nối đổi chữ của mẫu (P-U06).

use rusqlite::{Connection, Transaction};
use uuid::Uuid;

use crate::{
    common::{
        core_text::{TextLanguage, core_text},
        error::AppError,
    },
    foundation::n6_framework::configuration::scope_text_language,
};

/// Mô-đun gieo mẫu vào Truyện hay Thư viện. N6 gọi trong giao dịch đổi ngôn ngữ, khi phạm vi chưa có hồ sơ,
/// quan hệ nào.
pub trait TemplateHook {
    /// Đổi chữ của mẫu còn nguyên sang `language`. Mẫu tác giả đã sửa giữ nguyên; mã và ID không đổi.
    fn translate(
        &self,
        tx: &Transaction<'_>,
        scope_id: Uuid,
        language: TextLanguage,
    ) -> Result<(), AppError>;
}

/// Ngôn ngữ của mẫu đang có trong phạm vi, để mẫu gieo thêm không lẫn hai thứ tiếng khi Truyện đã đổi ngôn ngữ
/// mà mẫu giữ chữ cũ. Chưa gieo mẫu nào thì theo ngôn ngữ của phạm vi. Dựa vào tên mục Wiki có sẵn: mọi phạm vi
/// đều có, và tác giả không đổi được tên.
pub(crate) fn template_language(
    conn: &Connection,
    scope_id: Uuid,
) -> Result<TextLanguage, AppError> {
    let sections = &core_text()?.wiki_section;
    let mut stmt = conn.prepare_cached(
        "SELECT section_code, name FROM wiki_section_catalog WHERE scope_id = ?1 AND builtin = 1",
    )?;
    let mut rows = stmt.query([scope_id.as_bytes()])?;
    while let Some(row) = rows.next()? {
        let (code, name): (String, String) = (row.get(0)?, row.get(1)?);
        if let Some(language) = sections.get(&code).and_then(|text| text.language_of(&name)) {
            return Ok(language);
        }
    }
    scope_text_language(conn, scope_id)
}
