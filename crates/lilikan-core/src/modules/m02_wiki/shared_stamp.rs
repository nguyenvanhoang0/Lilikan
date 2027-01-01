use rusqlite::{Transaction, params};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::common::error::AppError;

use super::PROFILE_KIND;

/// Đọc dấu Wiki Dùng chung, kể cả hồ sơ Thư viện tự đi theo ref.
/// Trả `None` khi Truyện không có phụ thuộc Wiki Thư viện.
/// Hồ sơ đã xóa vĩnh viễn chỉ góp dòng sổ. Lỗi đọc dùng mã SQLite chung của lõi.
pub fn shared_wiki_stamp(
    tx: &Transaction<'_>,
    using_scope: Uuid,
) -> Result<Option<String>, AppError> {
    // Đưa cả định nghĩa và tùy chọn đang dùng của codec vào dấu, kể cả khi không đổi mốc.
    let mut statement = tx.prepare_cached(
        "WITH RECURSIVE library_links (source_id, owner_id, target_id) AS (
            SELECT a.profile_id, source.owner_scope_id, r.target_id
            FROM wiki_attributes a JOIN wiki_attribute_refs r USING(attribute_id)
            JOIN objects source ON source.object_id=a.profile_id
            JOIN objects target ON target.object_id=r.target_id
            JOIN scopes library ON library.scope_id=target.owner_scope_id AND library.scope_kind='library'
            WHERE source.lifecycle<>'purged_stub' AND source.presence='present' AND r.target_kind=?2
         ), shared (object_id) AS (
            SELECT object_id FROM scope_shared_refs WHERE using_scope_id=?1 AND object_kind=?2
            UNION SELECT target_id FROM library_links WHERE owner_id=?1
            UNION SELECT link.target_id FROM shared JOIN library_links link ON link.source_id=shared.object_id
         )
         SELECT json_array(
            hex(o.object_id), o.lifecycle, o.updated_utc_ms,
            p.title, p.summary, hex(p.body_doc_id), hex(p.cover_asset_id), p.updated_utc_ms,
            (SELECT json_group_array(
                json_array(hex(n.name_id), n.language_tag, n.name_text, n.name_role,
                           n.review_code) ORDER BY n.name_id)
               FROM wiki_names n WHERE n.profile_id=p.profile_id),
            (SELECT json_group_array(
                json_array(hex(t.tag_id), t.name, t.color, t.builtin, t.hidden) ORDER BY t.tag_id)
               FROM wiki_tag_links l JOIN wiki_tags t USING(tag_id) WHERE l.profile_id=p.profile_id),
            (SELECT json_group_array(
                json_array(hex(h.context_id), hex(h.working_revision_id), r.content_key) ORDER BY h.context_id)
               FROM doc_heads h JOIN doc_revisions r ON r.revision_id=h.working_revision_id
               JOIN contexts c ON c.context_id=h.context_id
               WHERE h.doc_id=p.body_doc_id AND c.scope_id IN (owner.scope_id, ?1)),
            (SELECT json_array(a.current_ver, v.sha256)
               FROM asset_items a JOIN asset_versions v ON v.asset_id=a.asset_id AND v.ver=a.current_ver
               WHERE a.asset_id=p.cover_asset_id),
            (SELECT json_group_array(t.type_code ORDER BY t.type_code)
               FROM wiki_profile_types AS t WHERE t.profile_id = p.profile_id),
            (SELECT json_group_array(
                json_array(s.section_code, s.position, s.collapsed, s.name,
                           s.parent_section_code, s.hidden, hex(s.body_doc_id),
                           (SELECT json_group_array(
                               json_array(hex(h.context_id), hex(h.working_revision_id), r.content_key)
                               ORDER BY h.context_id)
                              FROM doc_heads h JOIN doc_revisions r ON r.revision_id=h.working_revision_id
                              JOIN contexts c ON c.context_id=h.context_id
                              WHERE h.doc_id=s.body_doc_id AND c.scope_id IN (owner.scope_id, ?1)))
                ORDER BY s.section_code)
               FROM wiki_sections AS s WHERE s.profile_id = p.profile_id),
            (SELECT json_group_array(
                json_array(hex(a.attribute_id), a.section_code, a.attribute_code, a.value,
                           a.position, a.updated_utc_ms,
                           json_array(d.name, d.value_kind || CASE d.many WHEN 1 THEN ':many' ELSE '' END, d.ref_kind, d.unit, d.function_key,
                               d.time_varying, d.hidden, d.builtin, d.sort, d.created_utc_ms),
                           CASE WHEN op.option_id IS NOT NULL THEN
                               json_array(hex(op.option_id), op.name, op.sort, op.hidden, op.builtin) END,
                           (SELECT json_group_array(
                               json_array(r.position, hex(r.target_id), r.target_kind)
                               ORDER BY r.position)
                              FROM wiki_attribute_refs AS r WHERE r.attribute_id = a.attribute_id))
                ORDER BY a.attribute_id)
               FROM wiki_attributes AS a
               LEFT JOIN wiki_attribute_defs d ON d.scope_id=o.owner_scope_id AND d.attribute_code=a.attribute_code
               LEFT JOIN wiki_attribute_options op ON d.value_kind='option'
                   AND op.scope_id=d.scope_id AND op.attribute_code=d.attribute_code
                   AND op.option_id=unhex(replace(json_extract(a.value,'$'),'-',''))
               WHERE a.profile_id = p.profile_id)
         )
         FROM shared
         JOIN objects AS o ON o.object_id=shared.object_id AND o.kind=?2
         JOIN scopes AS owner ON owner.scope_id = o.owner_scope_id AND owner.scope_kind = 'library'
         LEFT JOIN wiki_profiles AS p ON p.profile_id = o.object_id AND o.lifecycle <> 'purged_stub'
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
