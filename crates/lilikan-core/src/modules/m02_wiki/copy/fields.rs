//! Ánh xạ định nghĩa, tùy chọn và đích tham chiếu trong giao dịch sao chép.
use super::super::{
    PROFILE_KIND,
    definition::{ValueKind, read_definition},
    lifecycle::resolve_profile_in,
    profile::{ProfileHead, read_head},
    scope::TARGETS,
    wiki_reader::VISIBLE,
};
use super::{Copy, Omissions, OmittedField};
use crate::common::error::AppError;
use rusqlite::{OptionalExtension, params};
use std::collections::{BTreeMap, BTreeSet};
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
            let new = match self.destination(target, &kind)? {
                Destination::One(own) => own,
                Destination::Same if keep => target,
                Destination::Same => {
                    report.omit(target, title.unwrap_or_default());
                    continue;
                }
                Destination::Many(shared) => {
                    report.omit(shared.id, shared.title);
                    continue;
                }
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

    /// Nơi trường của bản sao trỏ tới. Truyện đã có đúng một bản riêng của hồ sơ Dùng chung thì theo
    /// bản riêng đó; có nhiều bản thì không đoán tác giả muốn bản nào (P-G82).
    fn destination(&self, target: Uuid, kind: &str) -> Result<Destination, AppError> {
        if kind != PROFILE_KIND {
            return Ok(Destination::Same);
        }
        let current = resolve_profile_in(self.tx, target)?;
        if current == self.source {
            return Ok(Destination::One(self.id));
        }
        let own = self.own_copies(current)?;
        Ok(match own.len() {
            0 => Destination::Same,
            1 => own
                .first()
                .copied()
                .map_or(Destination::Same, Destination::One),
            _ => Destination::Many(read_head(self.tx, current)?),
        })
    }

    /// Các bản riêng đang dùng của Truyện được chép thẳng từ một hồ sơ Dùng chung, theo các lượt gộp ở
    /// cả hai phía.
    fn own_copies(&self, shared: Uuid) -> Result<BTreeSet<Uuid>, AppError> {
        let copies = self
            .tx
            .prepare(&format!(
                "{TARGETS} SELECT p.dest_object_id FROM provenance p
                 JOIN objects dest ON dest.object_id = p.dest_object_id AND dest.kind = ?3
                 JOIN objects source ON source.object_id = ?2 AND source.presence = 'present'
                     AND source.lifecycle <> 'purged_stub'
                 JOIN scopes library ON library.scope_id = source.owner_scope_id
                     AND library.scope_kind = 'library'
                 WHERE p.operation_kind = 'copy' AND p.source_object_id IN targets
                   AND dest.owner_scope_id = ?1"
            ))?
            .query_map(
                params![self.story.as_bytes(), shared.as_bytes(), PROFILE_KIND],
                |row| row.get(0).map(Uuid::from_bytes),
            )?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let mut in_use = self.tx.prepare(
            "SELECT 1 FROM objects WHERE object_id = ?1 AND lifecycle = 'active'
             AND presence = 'present'",
        )?;
        let mut own = BTreeSet::new();
        for copy in copies {
            let current = resolve_profile_in(self.tx, copy)?;
            if in_use.exists([current.as_bytes()])? {
                own.insert(current);
            }
        }
        Ok(own)
    }
}

enum Destination {
    /// Không có bản riêng nào để trỏ sang.
    Same,
    One(Uuid),
    Many(ProfileHead),
}
