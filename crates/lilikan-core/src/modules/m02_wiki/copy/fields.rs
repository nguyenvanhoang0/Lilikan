//! Ánh xạ định nghĩa, tùy chọn và đích tham chiếu trong giao dịch sao chép.
use super::super::{
    definition::{ValueKind, read_definition},
    wiki_reader::VISIBLE,
};
use super::{Copy, Omissions, OmittedField, OmittedRef};
use crate::common::error::AppError;
use rusqlite::{OptionalExtension, params};
use std::collections::BTreeMap;
use uuid::Uuid;

impl Copy<'_> {
    pub(super) fn fields(&self, report: &mut Omissions) -> Result<BTreeMap<Uuid, Uuid>, AppError> {
        let mut copied = BTreeMap::new();
        let mut query = self.tx.prepare(
            "SELECT attribute_id, attribute_code, value FROM wiki_attributes
             WHERE profile_id = ?1 ORDER BY section_code, position, attribute_id",
        )?;
        let mut options = BTreeMap::new();
        for row in query.query_map([self.source.as_bytes()], |r| {
            Ok((
                r.get::<_, [u8; 16]>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
            ))
        })? {
            let (old, code, mut value) = row?;
            let inserted = self.tx.execute(
                "INSERT INTO wiki_attribute_defs(scope_id, attribute_code, name, value_kind, ref_kind,
                 unit, function_key, time_varying, hidden, builtin, sort, created_utc_ms, many)
                 SELECT ?2, attribute_code, name, value_kind, ref_kind, unit, function_key, time_varying,
                 hidden, builtin, sort, ?4, many
                 FROM wiki_attribute_defs WHERE scope_id = ?1 AND attribute_code = ?3
                 ON CONFLICT(scope_id, attribute_code) DO NOTHING",
                params![self.owner.as_bytes(), self.story.as_bytes(), code, self.now],
            )?;
            let src = read_definition(self.tx, self.owner, &code)?;
            let dst = read_definition(self.tx, self.story, &code)?;
            if src.kind != dst.kind || src.ref_kind != dst.ref_kind {
                if !report.omitted_fields.iter().any(|field| field.code == code) {
                    report.omitted_fields.push(OmittedField {
                        code,
                        name: src.name,
                    });
                }
                continue;
            }
            if src.kind == ValueKind::Option {
                let mapping = match options.entry(code) {
                    std::collections::btree_map::Entry::Occupied(e) => e.into_mut(),
                    std::collections::btree_map::Entry::Vacant(e) => {
                        let ids = self.options(e.key(), dst.builtin, inserted != 0)?;
                        e.insert(ids)
                    }
                };
                let selected: Uuid =
                    serde_json::from_str(&value).map_err(|_| AppError::new("db.integrity"))?;
                let target = mapping.get(&selected).ok_or_else(|| {
                    AppError::new("db.integrity").with_detail("Missing source option")
                })?;
                value = serde_json::json!(target).to_string();
            }
            let id = Uuid::new_v4();
            self.tx.execute(
                "INSERT INTO wiki_attributes(attribute_id, profile_id, section_code, attribute_code,
                 value, position, updated_utc_ms)
                 SELECT ?2, ?3, section_code, attribute_code, ?4, position, ?5 FROM wiki_attributes
                 WHERE attribute_id = ?1",
                params![old, id.as_bytes(), self.id.as_bytes(), value, self.now],
            )?;
            if src.kind == ValueKind::Ref {
                self.references(old, id, report)?;
            }
            copied.insert(Uuid::from_bytes(old), id);
        }
        Ok(copied)
    }

    fn options(
        &self,
        code: &str,
        builtin: bool,
        new_field: bool,
    ) -> Result<BTreeMap<Uuid, Uuid>, AppError> {
        let mut map = BTreeMap::new();
        let mut query = self.tx.prepare(
            "SELECT option_id, name, builtin_code FROM wiki_attribute_options WHERE scope_id = ?1
             AND attribute_code = ?2 ORDER BY sort, option_id",
        )?;
        for row in query.query_map(params![self.owner.as_bytes(), code], |r| {
            Ok((
                r.get::<_, [u8; 16]>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, Option<String>>(2)?,
            ))
        })? {
            let (old, name, source_key) = row?;
            // Khi chép trong kho, tên tự đặt không được nhận mã của lựa chọn đích.
            let key = source_key.as_deref().filter(|_| builtin);
            // Trường mặc định vừa tạo chưa có lựa chọn đích nào để khớp.
            // Mỗi hàng nguồn cần ID riêng dù trùng tên với hàng vừa chép.
            let found = if new_field && builtin {
                None
            } else {
                self
                .tx
                .query_row(
                    "SELECT option_id FROM wiki_attribute_options WHERE scope_id = ?1 AND attribute_code = ?2
                     AND (builtin_code=?4 OR (builtin_code IS NULL AND name=?3))
                     ORDER BY builtin_code IS NULL, sort, option_id LIMIT 1",
                    params![self.story.as_bytes(), code, name,key],
                    |r| r.get::<_, [u8; 16]>(0),
                )
                .optional()?
            };
            let target = if let Some(id) = found {
                Uuid::from_bytes(id)
            } else {
                let id = Uuid::new_v4();
                self.tx.execute(
                    "INSERT INTO wiki_attribute_options(option_id, scope_id, attribute_code, name, sort,
                     hidden, builtin,builtin_code)
                     SELECT ?2, ?3, attribute_code, name, sort, hidden,
                     CASE WHEN builtin_code IS NOT NULL AND ?4 IS NULL THEN 0 ELSE builtin END,?4 FROM wiki_attribute_options
                     WHERE option_id = ?1",
                    params![old, id.as_bytes(), self.story.as_bytes(),key],
                )?;
                id
            };
            map.insert(Uuid::from_bytes(old), target);
        }
        Ok(map)
    }

    fn references(&self, old: [u8; 16], id: Uuid, report: &mut Omissions) -> Result<(), AppError> {
        // Giá trị ref luôn là []; chỉ các hàng con giữ thứ tự và đích thật.
        let mut query = self.tx.prepare(&format!(
            "{VISIBLE}
             SELECT r.target_id, r.target_kind, o.presence = 'present' AND o.lifecycle<>'purged_stub'
             AND (o.owner_scope_id IS ?1 OR o.object_id IN shared),
             CASE WHEN o.lifecycle<>'purged_stub' THEN p.title END
             FROM wiki_attribute_refs r JOIN objects o ON o.object_id = r.target_id
             LEFT JOIN wiki_profiles p ON p.profile_id = r.target_id
             WHERE r.attribute_id = ?2 ORDER BY r.position"
        ))?;
        let mut pos = 0;
        for row in query.query_map(params![self.story.as_bytes(), old], |r| {
            Ok((
                Uuid::from_bytes(r.get(0)?),
                r.get::<_, String>(1)?,
                r.get::<_, bool>(2)?,
                r.get::<_, Option<String>>(3)?,
            ))
        })? {
            let (target, kind, keep, title) = row?;
            let new = if target == self.source {
                self.id
            } else if keep {
                target
            } else {
                if !report
                    .omitted_refs
                    .iter()
                    .any(|omitted| omitted.id == target)
                {
                    report.omitted_refs.push(OmittedRef {
                        id: target,
                        title: title.unwrap_or_default(),
                    });
                }
                continue;
            };
            self.tx.execute(
                "INSERT INTO wiki_attribute_refs(attribute_id, position, target_id,
                 target_kind) VALUES(?1, ?2, ?3, ?4)",
                params![id.as_bytes(), pos, new.as_bytes(), kind],
            )?;
            pos += 1;
        }
        Ok(())
    }
}
