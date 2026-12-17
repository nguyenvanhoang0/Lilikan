use rusqlite::{Transaction, params};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::common::error::AppError;

use super::PROFILE_KIND;

/// Đọc dấu Wiki Dùng chung tại giao dịch của bên gọi, hoặc `None` khi không có hồ sơ.
/// Hồ sơ đã xóa vĩnh viễn chỉ góp dòng sổ. Lỗi đọc dùng mã SQLite chung của lõi.
pub fn shared_wiki_stamp(
    tx: &Transaction<'_>,
    using_scope: Uuid,
) -> Result<Option<String>, AppError> {
    // Loại và mục không có mốc riêng. Băm cả giá trị để thấy thay đổi cùng mili giây.
    let mut statement = tx.prepare_cached(
        "SELECT json_array(
            hex(o.object_id), o.lifecycle, o.updated_utc_ms,
            p.title, p.summary, hex(p.body_doc_id), hex(p.cover_asset_id), p.updated_utc_ms,
            (SELECT json_group_array(t.type_code ORDER BY t.type_code)
               FROM wiki_profile_types AS t WHERE t.profile_id = p.profile_id),
            (SELECT json_group_array(
                json_array(s.section_code, s.position, s.collapsed, s.name,
                           s.parent_section_code, s.hidden) ORDER BY s.section_code)
               FROM wiki_sections AS s WHERE s.profile_id = p.profile_id),
            (SELECT json_group_array(
                json_array(hex(a.attribute_id), a.section_code, a.attribute_code, a.value,
                           a.position, a.updated_utc_ms,
                           (SELECT json_group_array(
                               json_array(r.position, hex(r.target_id), r.target_kind)
                               ORDER BY r.position)
                              FROM wiki_attribute_refs AS r WHERE r.attribute_id = a.attribute_id))
                ORDER BY a.attribute_id)
               FROM wiki_attributes AS a WHERE a.profile_id = p.profile_id)
         )
         FROM scope_shared_refs AS ref
         JOIN objects AS o ON o.object_id = ref.object_id AND o.kind = ref.object_kind
         JOIN scopes AS owner ON owner.scope_id = o.owner_scope_id AND owner.scope_kind = 'library'
         LEFT JOIN wiki_profiles AS p ON p.profile_id = o.object_id AND o.lifecycle <> 'purged_stub'
         WHERE ref.using_scope_id = ?1 AND ref.object_kind = ?2
         ORDER BY o.object_id",
    )?;
    let mut profiles = statement
        .query_map(params![using_scope.as_bytes(), PROFILE_KIND], |row| {
            row.get::<_, String>(0)
        })?
        .peekable();
    if profiles.peek().is_none() {
        return Ok(None);
    }

    // Mỗi hồ sơ là một dòng JSON; ký tự xuống dòng trong giá trị đã được escape.
    let mut hash = Sha256::new();
    for profile in profiles {
        hash.update(profile?.as_bytes());
        hash.update(b"\n");
    }
    Ok(Some(format!("{:x}", hash.finalize())))
}

#[cfg(test)]
mod tests;
