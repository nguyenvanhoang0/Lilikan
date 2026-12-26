//! Chụp theo phạm vi trên chính kết nối của N1.
use super::*;
use rusqlite::types::ValueRef;
use std::collections::BTreeSet;
pub(super) fn row(r: &rusqlite::Row) -> Result<Value> {
    let mut v = json!({});
    for (i, k) in r.as_ref().column_names().into_iter().enumerate() {
        v[k] = match r.get_ref(i)? {
            ValueRef::Blob(b) => json!(Uuid::from_slice(b).map_err(|_| bad(k))?),
            ValueRef::Integer(n) => json!(n),
            ValueRef::Text(_) => json!(r.get::<_, String>(i)?),
            ValueRef::Null => Value::Null,
            _ => return Err(bad(k)),
        };
    }
    Ok(v)
}
struct Snapshot<'a> {
    db: &'a Connection,
    selection: &'a PackageSelection,
    out: ModuleRecords,
    endpoints: BTreeSet<ExternalEndpoint>,
}
impl Snapshot<'_> {
    fn subject(&mut self, v: &mut Value) -> Result<()> {
        if v["subject_id"].is_null() {
            return Ok(());
        }
        let target = id(v, "subject_id")?;
        if v["subject_kind"] == "tl_scene" {
            v["scene_subject_id"] = json!(target);
        }
        if v["subject_kind"] != "wiki_profile" {
            return Ok(());
        }
        if self.selection.contains_object(target) {
            // Hàng nhúng có thể trộn nhiều loại chủ thể. Hàng riêng khai trực tiếp subject_id.
            if !v["mention_id"].is_null() {
                v["wiki_id"] = json!(target);
            }
            return Ok(());
        }
        let (purged, library): (bool, bool) = self.db.query_row(
            "SELECT lifecycle='purged_stub', coalesce(scope_kind='library', 0) FROM objects
             LEFT JOIN scopes ON owner_scope_id=scope_id WHERE object_id=?1 AND
             kind='wiki_profile'",
            [target.as_bytes()],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        // N1 chọn hồ sơ Thư viện qua tham chiếu Dùng chung trước khi chạy codec.
        if library && !purged {
            return Err(bad("scope_shared_refs"));
        }
        v["external"] = json!(if purged {
            "purged_stub"
        } else {
            "outside_package"
        });
        self.endpoints.insert(ExternalEndpoint {
            id: target,
            kind: "wiki_profile".into(),
            reason: if purged {
                "Endpoint has been purged"
            } else {
                "Endpoint is outside the selected scope"
            }
            .into(),
        });
        Ok(())
    }
    // Arc có trước P-M49 chưa có dòng sổ nên không có giờ tạo.
    fn created(&self, object: Uuid) -> Result<Option<i64>> {
        Ok(self
            .db
            .query_row(
                "SELECT created_utc_ms FROM objects WHERE object_id=?1 AND kind=?2",
                params![object.as_bytes(), ARC_KIND],
                |r| r.get(0),
            )
            .optional()?)
    }
    fn anchor(&mut self, v: &mut Value, key: &str, doc: &str) -> Result<()> {
        if !v[key].is_null() {
            let anchor = id(v, key)?;
            let d = self.db.query_row(
                "SELECT doc_id FROM text_anchors WHERE anchor_id=?1",
                [anchor.as_bytes()],
                |r| r.get(0).map(Uuid::from_bytes),
            )?;
            self.out.document_ids.insert(d);
            v[doc] = json!(d);
        }
        Ok(())
    }
    fn children(&mut self, v: &mut Value) -> Result<()> {
        v["owner_scope_id"] = v["scope_id"].clone();
        if !v["volume_id"].is_null() && !self.selection.contains_object(id(v, "volume_id")?) {
            v["outside_volume_id"] = v["volume_id"].take();
        }
        for (key, s) in [("parts", PART), ("mentions", MENTION), ("issues", ISSUE)] {
            let filter = if key == "issues" {
                "scene_part_id IN (SELECT scene_part_id FROM tl_scene_parts WHERE context_id=?1 AND scene_id=?2)"
            } else {
                "scene_id=?2"
            };
            let mut stmt = self.db.prepare(&format!(
                "SELECT {},{} FROM {} WHERE context_id=?1 AND {filter} ORDER BY {}",
                s.key,
                s.columns.join(","),
                s.table,
                s.key
            ))?;
            let mut rows = stmt.query(params![
                id(v, "context_id")?.as_bytes(),
                id(v, "id")?.as_bytes()
            ])?;
            let mut nested = vec![];
            while let Some(r) = rows.next()? {
                let mut item = row(r)?;
                for (a, d) in [
                    ("outline_anchor_id", "outline_doc_id"),
                    ("prose_anchor_id", "prose_doc_id"),
                    ("original_anchor_id", "original_doc_id"),
                    ("anchor_id", "doc_id"),
                ] {
                    self.anchor(&mut item, a, d)?;
                }
                self.subject(&mut item)?;
                nested.push(item);
            }
            v[key] = Value::Array(nested);
        }
        Ok(())
    }
    fn collect_table(&mut self, s: &Shape) -> Result<()> {
        let types = s.kind == "tl_scene_type";
        let join = if types {
            ""
        } else {
            "JOIN contexts c USING(context_id)"
        };
        let context = if types { "" } else { "t.context_id," };
        let filter = if s.kind == "tl_chapter_mention" {
            "WHERE t.scene_id IS NULL"
        } else {
            ""
        };
        let sql = format!(
            "SELECT s.scope_id, s.scope_kind, {context}t.{}, t.{} FROM {} t {join} JOIN
                 scopes s USING(scope_id) {filter} ORDER BY s.scope_id, t.{}",
            s.key,
            s.columns.join(",t."),
            s.table,
            s.key
        );
        let mut stmt = self.db.prepare(&sql)?;
        let mut rows = stmt.query([])?;
        while let Some(r) = rows.next()? {
            let scope = Uuid::from_bytes(r.get(0)?);
            if !self.selection.contains_scope(scope) {
                continue;
            }
            let mut v = row(r)?;
            let key = if types {
                Uuid::new_v5(&scope, text(&v, s.key)?.as_bytes())
            } else {
                let key = id(&v, s.key)?;
                v.as_object_mut().ok_or_else(|| bad(s.key))?.remove(s.key);
                key
            };
            if s.kind == "tl_scene" && !self.selection.contains_object(key) {
                continue;
            }
            v["kind"] = json!(s.kind);
            v["id"] = json!(key);
            v["codec_version"] = json!(1);
            if s.kind == "tl_scene" {
                self.children(&mut v)?;
            }
            if s.kind == ARC_KIND {
                v["owner_scope_id"] = json!(scope);
                v["created_utc_ms"] = json!(self.created(key)?);
            }
            if !v["chapter_id"].is_null() && !self.selection.contains_object(id(&v, "chapter_id")?)
            {
                v["outside_chapter_id"] = v["chapter_id"].take();
            }
            self.subject(&mut v)?;
            self.anchor(&mut v, "anchor_id", "doc_id")?;
            validate(&v)?;
            self.out.records.push(v);
        }
        Ok(())
    }
}
pub(super) fn collect(db: &Connection, selection: &PackageSelection) -> Result<ModuleRecords> {
    let mut snap = Snapshot {
        db,
        selection,
        out: ModuleRecords::default(),
        endpoints: BTreeSet::new(),
    };
    for s in RECORDS {
        snap.collect_table(s)?;
    }
    snap.out.external_endpoints = snap.endpoints.into_iter().collect();
    Ok(snap.out)
}
