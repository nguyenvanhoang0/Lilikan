//! Nạp một nhóm trong giao dịch N1. Chỉ dữ liệu đã khai trong Shape được ghi.
use super::super::parts::{self, PartKey, Problem, Role};
use super::*;
use crate::{
    common::clock::{Clock, SystemClock},
    foundation::{n1_vault::object_registry::create_object, n2_library::review},
};
use rusqlite::{params_from_iter, types::Value as Sql};

fn sql_value(v: &Value, k: &str) -> Result<Sql> {
    if v[k].is_null() {
        Ok(Sql::Null)
    } else if k.ends_with("_id") {
        Ok(Sql::Blob(id(v, k)?.as_bytes().to_vec()))
    } else if let Some(n) = v[k].as_i64() {
        Ok(Sql::Integer(n))
    } else {
        Ok(Sql::Text(text(v, k)?.to_owned()))
    }
}
fn insert(tx: &Transaction, s: &Shape, v: &Value, keys: &[(&str, Uuid)], keep: bool) -> Result<()> {
    let mut names: Vec<_> = keys.iter().map(|(name, _)| *name).collect();
    let mut values: Vec<_> = keys
        .iter()
        .map(|(_, id)| Sql::Blob(id.as_bytes().to_vec()))
        .collect();
    if s.key == "type_code" {
        names.push("type_code");
        values.push(sql_value(v, "type_code")?);
    }
    for &k in s.columns {
        names.push(k);
        values.push(sql_value(v, k)?);
    }
    let suffix = if keep {
        " ON CONFLICT(scope_id,type_code) DO NOTHING"
    } else {
        ""
    };
    let query = format!(
        "INSERT INTO {} ({}) VALUES ({}){suffix}",
        s.table,
        names.join(","),
        vec!["?"; names.len()].join(",")
    );
    tx.execute(&query, params_from_iter(values))?;
    Ok(())
}
fn ledger(tx: &Transaction, v: &Value, scope: Uuid, scene: Uuid) -> Result<()> {
    let existing = tx
        .query_row(
            "SELECT kind='tl_scene' AND owner_scope_id IS ?2 FROM objects WHERE object_id=?1",
            params![scene.as_bytes(), scope.as_bytes()],
            |r| r.get::<_, bool>(0),
        )
        .optional()?;
    match existing {
        Some(true) => Ok(()),
        Some(false) => {
            Err(AppError::new("db.integrity").with_detail("Timeline scene ledger mismatch"))
        }
        None => create_object(
            tx,
            scene,
            "tl_scene",
            Some(scope),
            number(v, "created_utc_ms")?,
        ),
    }
}
fn subject(tx: &Transaction, v: &mut Value, scope: Uuid, key: Uuid) -> Result<()> {
    if v["subject_id"].is_null() {
        return Ok(());
    }
    for k in ["wiki_id", "scene_subject_id"] {
        if !v[k].is_null() {
            v["subject_id"] = v[k].clone();
        }
    }
    if v["external"].is_null() {
        return Ok(());
    }
    let target = id(v, "subject_id")?;
    let (outside,purged):(bool,bool)=tx.query_row("SELECT presence='outside_package',lifecycle='purged_stub' FROM objects WHERE object_id=?1 AND kind='wiki_profile'",[target.as_bytes()],|r|Ok((r.get(0)?,r.get(1)?)))?;
    if purged {
        review::enqueue_wiki_ref_review(
            tx,
            &review::WikiRefReview {
                scope_id: scope,
                owner_id: target,
                attribute_id: key,
                purged_profile_id: target,
                referenced_profiles: &[target],
            },
            SystemClock::default().utc_now_ms()?,
        )?;
    } else if outside {
        review::enqueue_outside_wiki_ref_review(
            tx,
            &review::OutsideWikiRefReview {
                scope_id: scope,
                owner_id: target,
                attribute_id: key,
                outside_profile_id: target,
            },
            SystemClock::default().utc_now_ms()?,
        )?;
    }
    Ok(())
}

struct Group<'a> {
    tx: &'a Transaction<'a>,
    scope: Uuid,
    context: Uuid,
    import: bool,
}
impl Group<'_> {
    fn has_pair(&self, a: Uuid, b: i64, d: Uuid) -> Result<bool> {
        Ok(self.tx.query_row("SELECT EXISTS(SELECT 1 FROM anchor_revisions WHERE anchor_id=?1 AND binding_no=?2 AND doc_id=?3)",params![a.as_bytes(),b,d.as_bytes()],|r|r.get(0))?)
    }
    fn local_doc(&self, d: Uuid) -> Result<()> {
        if !self.import
            || !self.tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM docs WHERE doc_id=?1)",
                [d.as_bytes()],
                |r| r.get::<_, bool>(0),
            )?
        {
            return Err(bad("anchor_revisions"));
        }
        Ok(())
    }
    // Khi giữ Doc máy, N1 không chèn lần gắn nguồn. Chỉ chọn lần còn căn cứ ở đúng Doc.
    fn reconcile(
        &self,
        v: &mut Value,
        ak: &str,
        bk: &str,
        dk: &str,
    ) -> Result<Option<(Uuid, Option<i64>)>> {
        if v[ak].is_null() {
            return Ok(None);
        }
        let a = id(v, ak)?;
        let d = id(v, dk)?;
        if self.has_pair(a, number(v, bk)?, d)? {
            return Ok(None);
        }
        self.local_doc(d)?;
        let last:Option<i64>=self.tx.query_row("SELECT max(binding_no) FROM anchor_revisions WHERE anchor_id=?1 AND doc_id=?2 AND attachment_code<>'lost'",params![a.as_bytes(),d.as_bytes()],|r|r.get(0))?;
        v[bk] = json!(last);
        if last.is_none() {
            v[ak] = Value::Null;
        }
        Ok(Some((a, last)))
    }
    fn relink(&self, scene: Uuid, a: Uuid) -> Result<()> {
        if !self.tx.query_row("SELECT EXISTS(SELECT 1 FROM review_queue WHERE source_part='m04_tl' AND dedupe_key=?1)",[format!("anchor:{a}")],|r|r.get::<_,bool>(0))?{
 review::enqueue_anchor_relink(self.tx,self.scope,scene,a,SystemClock::default().utc_now_ms()?)?;
 }
        Ok(())
    }
    fn known(&self, p: Uuid, role: &str, a: Uuid, b: i64) -> Result<bool> {
        Ok(self.tx.query_row("SELECT EXISTS(SELECT 1 FROM tl_anchor_issues WHERE context_id=?1 AND scene_part_id=?2 AND anchor_role=?3 AND original_anchor_id=?4 AND original_binding_no=?5)",params![self.context.as_bytes(),p.as_bytes(),role,a.as_bytes(),b],|r|r.get(0))?)
    }
    fn children(&self, v: &Value, scene: Uuid) -> Result<()> {
        for part in items(v, "parts")? {
            let mut row = part.clone();
            let p = id(part, "scene_part_id")?;
            let outline = self.reconcile(
                &mut row,
                "outline_anchor_id",
                "outline_binding_no",
                "outline_doc_id",
            )?;
            let prose = self.reconcile(
                &mut row,
                "prose_anchor_id",
                "prose_binding_no",
                "prose_doc_id",
            )?;
            insert(
                self.tx,
                &PART,
                &row,
                &[
                    ("context_id", self.context),
                    ("scene_id", scene),
                    ("scene_part_id", p),
                ],
                false,
            )?;
            for (role, change) in [(Role::Outline, outline), (Role::Prose, prose)] {
                if let Some((a, last)) = change {
                    if let Some(b) = last {
                        if !self.known(
                            p,
                            if role == Role::Prose {
                                "prose"
                            } else {
                                "outline"
                            },
                            a,
                            b,
                        )? {
                            parts::report(
                                self.tx,
                                PartKey {
                                    context_id: crate::common::id::ContextId(self.context),
                                    part_id: p,
                                },
                                role,
                                Problem::Lost,
                                SystemClock::default().utc_now_ms()?,
                            )?;
                        }
                    } else {
                        self.relink(scene, a)?;
                    }
                }
            }
        }
        for item in items(v, "issues")? {
            let a = id(item, "original_anchor_id")?;
            let b = number(item, "original_binding_no")?;
            let d = id(item, "original_doc_id")?;
            if self.known(id(item, "scene_part_id")?, text(item, "anchor_role")?, a, b)? {
                continue;
            }
            if !self.has_pair(a, b, d)? {
                self.local_doc(d)?;
                self.relink(scene, a)?;
                continue;
            }
            insert(
                self.tx,
                &ISSUE,
                item,
                &[
                    ("context_id", self.context),
                    ("issue_id", id(item, "issue_id")?),
                ],
                false,
            )?;
        }
        for item in items(v, "mentions")? {
            let mut row = item.clone();
            let key = id(item, "mention_id")?;
            subject(self.tx, &mut row, self.scope, key)?;
            self.reconcile(&mut row, "anchor_id", "binding_no", "doc_id")?;
            insert(
                self.tx,
                &MENTION,
                &row,
                &[
                    ("context_id", self.context),
                    ("scene_id", scene),
                    ("mention_id", key),
                ],
                false,
            )?;
        }
        Ok(())
    }
    fn load(&self, s: &Shape, record: &Value) -> Result<()> {
        let mut row = record.clone();
        let key = id(record, "id")?;
        if !self.tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM contexts WHERE context_id=?1 AND scope_id=?2)",
            params![self.context.as_bytes(), self.scope.as_bytes()],
            |r| r.get::<_, bool>(0),
        )? {
            return Err(bad("context_id"));
        }
        if let Some(ch) = chapter(&row)? {
            if !placed(self.tx, self.context, ch)? {
                return Ok(());
            }
            row["chapter_id"] = json!(ch);
        }
        match s.kind {
            "tl_scene" => {
                ledger(self.tx, &row, self.scope, key)?;
                if !row["outside_volume_id"].is_null() {
                    row["volume_id"] = Value::Null;
                }
                if !row["volume_id"].is_null()
                    && !self.tx.query_row(
                        "SELECT EXISTS(SELECT 1 FROM volumes WHERE volume_id=?1 AND story_id=?2)",
                        params![id(&row, "volume_id")?.as_bytes(), self.scope.as_bytes()],
                        |r| r.get::<_, bool>(0),
                    )?
                {
                    row["volume_id"] = Value::Null;
                }
            }
            "tl_lane" | "tl_chapter_mention" => {
                subject(self.tx, &mut row, self.scope, key)?;
                self.reconcile(&mut row, "anchor_id", "binding_no", "doc_id")?;
            }
            _ => {}
        }
        insert(
            self.tx,
            s,
            &row,
            &[("context_id", self.context), (s.key, key)],
            false,
        )?;
        if s.kind == "tl_scene" {
            self.children(&row, key)?;
        }
        Ok(())
    }
}
pub(super) fn apply(tx: &Transaction, rows: &[Value], import: bool) -> Result<()> {
    for row in rows {
        validate(row)?;
    }
    for shape in RECORDS {
        for row in rows.iter().filter(|v| v["kind"] == shape.kind) {
            let scope = id(
                row,
                if shape.kind == "tl_scene" {
                    "owner_scope_id"
                } else {
                    "scope_id"
                },
            )?;
            if shape.kind == "tl_scene_type" {
                insert(
                    tx,
                    shape,
                    row,
                    &[("scope_id", scope)],
                    import && row["builtin"] == 1,
                )?;
            } else {
                Group {
                    tx,
                    scope,
                    context: id(row, "context_id")?,
                    import,
                }
                .load(shape, row)?;
            }
        }
    }
    Ok(())
}
pub(super) fn verify(db: &Connection, rows: &[Value]) -> Result<()> {
    for v in rows {
        let shape = RECORDS
            .iter()
            .find(|s| v["kind"] == s.kind)
            .ok_or_else(|| bad("kind"))?;
        if shape.kind == "tl_scene_type" {
            if !db.query_row(
                "SELECT EXISTS(SELECT 1 FROM tl_scene_types WHERE scope_id=?1 AND type_code=?2)",
                params![id(v, "scope_id")?.as_bytes(), text(v, "type_code")?],
                |r| r.get::<_, bool>(0),
            )? {
                return Err(bad("type_code"));
            }
            continue;
        }
        let ctx = id(v, "context_id")?;
        let key = id(v, "id")?;
        if let Some(ch) = chapter(v)?
            && !placed(db, ctx, ch)?
        {
            continue;
        }
        let query = format!(
            "SELECT EXISTS(SELECT 1 FROM {} WHERE context_id=?1 AND {}=?2)",
            shape.table, shape.key
        );
        if !db.query_row(&query, params![ctx.as_bytes(), key.as_bytes()], |r| {
            r.get::<_, bool>(0)
        })? {
            return Err(bad(shape.kind));
        }
        if shape.kind == "tl_scene" {
            let scope = id(v, "owner_scope_id")?;
            if !db.query_row("SELECT EXISTS(SELECT 1 FROM tl_scenes s JOIN objects o ON o.object_id=s.scene_id WHERE s.scene_id=?1 AND context_id=?2 AND o.owner_scope_id=?3 AND o.kind='tl_scene' AND (volume_id IS NULL OR volume_id IN (SELECT volume_id FROM volumes WHERE story_id=?3)))",params![key.as_bytes(),ctx.as_bytes(),scope.as_bytes()],|r|r.get::<_,bool>(0))?{return Err(bad("owner_scope_id"))}
            for p in items(v, "parts")? {
                let part = id(p, "scene_part_id")?;
                if !db.query_row("SELECT EXISTS(SELECT 1 FROM tl_scene_parts WHERE context_id=?1 AND scene_id=?2 AND scene_part_id=?3 AND description IS ?4)",params![ctx.as_bytes(),key.as_bytes(),part.as_bytes(),p["description"].as_str()],|r|r.get::<_,bool>(0))?{return Err(bad("description"))}
            }
        }
    }
    Ok(())
}

fn placed(db: &Connection, ctx: Uuid, ch: Uuid) -> Result<bool> {
    Ok(db.query_row(
        "SELECT EXISTS(SELECT 1 FROM chapter_placements WHERE context_id=?1 AND chapter_id=?2)",
        params![ctx.as_bytes(), ch.as_bytes()],
        |r| r.get(0),
    )?)
}
