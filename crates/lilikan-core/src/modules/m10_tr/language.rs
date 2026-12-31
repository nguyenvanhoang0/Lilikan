//! Giữ hai đầu của liên kết dịch khác ngôn ngữ khi N3 đổi ngôn ngữ của một Doc.

use rusqlite::{Transaction, params};

use crate::{
    common::{error::AppError, id::DocId, language::same_language},
    contracts::doc_language::DocLanguageHook,
};

/// Phần của M10 trong lệnh đổi ngôn ngữ. Không xét `lang.pair` hay Lưu trữ: liên kết còn hiệu lực trong
/// kho sẽ dùng lại được ngay khi bật tính năng hoặc khôi phục Doc.
pub struct TranslationLinks;

impl DocLanguageHook for TranslationLinks {
    fn conflicts(
        &self,
        tx: &Transaction<'_>,
        doc_id: DocId,
        language_tag: &str,
    ) -> Result<Vec<DocId>, AppError> {
        let mut statement = tx.prepare(
            "SELECT DISTINCT other.doc_id, other.language_tag
             FROM tr_sources s
             JOIN docs other ON other.doc_id = CASE WHEN s.source_doc_id = ?1
                  THEN s.translated_doc_id ELSE s.source_doc_id END
             JOIN objects o ON o.object_id = other.doc_id AND o.lifecycle <> 'purged_stub'
             WHERE s.active = 1 AND (s.source_doc_id = ?1 OR s.translated_doc_id = ?1)
             ORDER BY other.doc_id",
        )?;
        let linked = statement
            .query_map(params![doc_id.to_bytes()], |row| {
                Ok((DocId::from_bytes(row.get(0)?), row.get::<_, String>(1)?))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(linked
            .into_iter()
            .filter(|(_, tag)| same_language(tag, language_tag))
            .map(|(id, _)| id)
            .collect())
    }
}
