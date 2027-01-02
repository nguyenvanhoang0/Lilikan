//! Nạp một nhóm trong giao dịch N1. Chỉ dữ liệu đã khai trong Shape được ghi.
use super::super::parts::{self, PartKey, Problem, Role};
use super::verify::has_review;
use super::*;
use crate::{
    common::{
        clock::{Clock, SystemClock},
        id::ContextId,
    },
    foundation::{
        n1_vault::object_registry::create_object,
        n2_library::{invalidate_volume_undo_placement, review},
    },
};
use rusqlite::{params_from_iter, types::Value as Sql};
use std::collections::BTreeSet;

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
enum Write {
    Insert,
    Keep,
    Update,
}
fn insert(
    tx: &Transaction,
    s: &Shape,
    v: &Value,
    keys: &[(&str, Uuid)],
    mode: Write,
) -> Result<()> {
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
    let suffix = match mode {
        Write::Insert => String::new(),
        Write::Keep => " ON CONFLICT(scope_id,type_code) DO NOTHING".to_owned(),
        Write::Update => {
            let assignments = s
                .columns
                .iter()
                .map(|k| format!("{k}=excluded.{k}"))
                .collect::<Vec<_>>()
                .join(",");
            format!(
                " ON CONFLICT({},{}) DO UPDATE SET {assignments}",
                keys[0].0, s.key
            )
        }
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
fn ledger(tx: &Transaction, v: &Value, scope: Uuid, object: Uuid, kind: &str) -> Result<()> {
    let existing = tx
        .query_row(
            "SELECT kind=?3 AND owner_scope_id IS ?2 FROM objects WHERE object_id=?1",
            params![object.as_bytes(), scope.as_bytes(), kind],
            |r| r.get::<_, bool>(0),
        )
        .optional()?;
    match existing {
        Some(true) => Ok(()),
        Some(false) => {
            Err(AppError::new("db.integrity").with_detail("Timeline object ledger mismatch"))
        }
        None => {
            // Chỉ Arc được thiếu giờ tạo: gói trước P-M49 hoặc Arc chưa đăng ký ở kho nguồn.
            let created = if kind == ARC_KIND && v["created_utc_ms"].is_null() {
                SystemClock::default().utc_now_ms()?
            } else {
                number(v, "created_utc_ms")?
            };
            create_object(tx, object, kind, Some(scope), created)
        }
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
    let (outside, purged): (bool, bool) = tx.query_row(
        "SELECT presence='outside_package', lifecycle='purged_stub' FROM objects WHERE
         object_id=?1 AND kind='wiki_profile'",
        [target.as_bytes()],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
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

pub(super) fn last_live_binding(db: &Connection, anchor: Uuid, doc: Uuid) -> Result<Option<i64>> {
    Ok(db.query_row(
        "SELECT max(binding_no) FROM anchor_revisions WHERE anchor_id=?1 AND doc_id=?2
         AND attachment_code<>'lost'",
        params![anchor.as_bytes(), doc.as_bytes()],
        |r| r.get(0),
    )?)
}

fn has_pair(db: &Connection, a: Uuid, b: i64, d: Uuid, require_live: bool) -> Result<bool> {
    Ok(db.query_row(
        "SELECT EXISTS(SELECT 1 FROM anchor_revisions WHERE anchor_id=?1 AND
             binding_no=?2 AND doc_id=?3 AND (NOT ?4 OR attachment_code<>'lost'))",
        params![a.as_bytes(), b, d.as_bytes(), require_live],
        |r| r.get(0),
    )?)
}

/// Lần gắn hiện hành của máy, khi neo chưa mất chỗ. Lượt lưu chỉ theo lần này, nên cảnh của gói trỏ
/// lần cũ hơn sẽ không bao giờ được báo «Cần gắn lại».
pub(super) fn current_live_binding(
    db: &Connection,
    anchor: Uuid,
    doc: Uuid,
) -> Result<Option<i64>> {
    Ok(db
        .query_row(
            "SELECT r.binding_no FROM text_anchors a JOIN anchor_revisions r
             ON r.anchor_id=a.anchor_id AND r.binding_no=a.current_binding_no
             WHERE a.anchor_id=?1 AND a.doc_id=?2 AND r.attachment_code<>'lost'",
            params![anchor.as_bytes(), doc.as_bytes()],
            |r| r.get(0),
        )
        .optional()?)
}

// Kết quả cho hàng Có mặt khi Doc giữ bản máy. Hai trường luôn đi cùng nhau.
pub(super) fn mention_pair(
    db: &Connection,
    ctx: Uuid,
    scene: Uuid,
    item: &Value,
) -> Result<(Value, Value)> {
    let anchor = id(item, "anchor_id")?;
    let doc = id(item, "doc_id")?;
    // Như Phần: lần nguồn còn dùng được thì theo lần hiện hành của máy, neo đã mất thì giữ lần nguồn.
    if has_pair(db, anchor, number(item, "binding_no")?, doc, true)? {
        let binding = match current_live_binding(db, anchor, doc)? {
            Some(current) => json!(current),
            None => item["binding_no"].clone(),
        };
        return Ok((item["anchor_id"].clone(), binding));
    }
    let last: Option<i64> = db.query_row(
        "SELECT max(r.binding_no) FROM anchor_revisions r
         JOIN text_anchors a USING(anchor_id,doc_id)
         JOIN tl_scenes s ON s.context_id=a.context_id
         WHERE a.context_id=?1 AND s.scene_id=?2 AND a.doc_id=?3
           AND a.anchor_id=?4 AND r.attachment_code<>'lost'",
        params![
            ctx.as_bytes(),
            scene.as_bytes(),
            doc.as_bytes(),
            anchor.as_bytes()
        ],
        |r| r.get(0),
    )?;
    Ok(match last {
        Some(n) => (item["anchor_id"].clone(), json!(n)),
        None => (Value::Null, Value::Null),
    })
}

struct Group<'a> {
    tx: &'a Transaction<'a>,
    scope: Uuid,
    context: Uuid,
    import: Option<&'a ImportLoadContext<'a>>,
    needed: &'a mut incoming::Relinks,
    replace: bool,
}
impl Group<'_> {
    fn local_doc(&self, d: Uuid) -> Result<()> {
        if !self.import.is_some_and(|ctx| ctx.keeps_local_doc(d)) {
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
        // Khi nhập, số trùng nhưng lần gắn máy đã mất không còn là căn cứ.
        let kept = self.import.is_some_and(|ctx| ctx.keeps_local_doc(d));
        if has_pair(self.tx, a, number(v, bk)?, d, kept)? {
            if kept && let Some(current) = current_live_binding(self.tx, a, d)? {
                v[bk] = json!(current);
            }
            return Ok(None);
        }
        self.local_doc(d)?;
        let last = last_live_binding(self.tx, a, d)?;
        v[bk] = json!(last);
        if last.is_none() {
            v[ak] = Value::Null;
        }
        Ok(Some((a, last)))
    }
    fn relink(&mut self, scene: Uuid, a: Uuid, part: Uuid, role: &str) -> Result<()> {
        self.needed.record(a, self.context, scene, part, role);
        if !has_review(self.tx, a, false)? {
            review::enqueue_anchor_relink(
                self.tx,
                self.scope,
                ContextId(self.context),
                a,
                scene,
                SystemClock::default().utc_now_ms()?,
            )?;
        }
        Ok(())
    }
    /// Neo đi theo Doc vừa nhận có thể đã mất chỗ từ trong gói, hay vừa mất khi đặt vào bản nhận. Lúc đó
    /// cảnh chưa vào kho nên lượt dò không báo được: báo ở đây, mỗi neo một việc.
    fn report_placed_lost(&self, v: &Value, scene: Uuid) -> Result<()> {
        let Some(import) = self.import else {
            return Ok(());
        };
        let now = SystemClock::default().utc_now_ms()?;
        for part in items(v, "parts")? {
            let p = id(part, "scene_part_id")?;
            for (role, name) in [(Role::Outline, "outline"), (Role::Prose, "prose")] {
                let anchor = format!("{name}_anchor_id");
                if part[&anchor].is_null() {
                    continue;
                }
                let a = id(part, &anchor)?;
                let d = id(part, &format!("{name}_doc_id"))?;
                if !import.places_anchor(a) || current_live_binding(self.tx, a, d)?.is_some() {
                    continue;
                }
                let b = number(part, &format!("{name}_binding_no"))?;
                if !self.known(p, name, a, b)? {
                    let key = PartKey {
                        context_id: crate::common::id::ContextId(self.context),
                        part_id: p,
                    };
                    parts::report(self.tx, key, role, Problem::Lost, now)?;
                }
                if !has_review(self.tx, a, false)? {
                    let context = crate::common::id::ContextId(self.context);
                    review::enqueue_anchor_relink(self.tx, self.scope, context, a, scene, now)?;
                }
            }
        }
        Ok(())
    }
    fn known(&self, p: Uuid, role: &str, a: Uuid, b: i64) -> Result<bool> {
        Ok(self.tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM tl_anchor_issues WHERE context_id=?1 AND
             scene_part_id=?2 AND anchor_role=?3 AND original_anchor_id=?4 AND
             original_binding_no=?5)",
            params![self.context.as_bytes(), p.as_bytes(), role, a.as_bytes(), b],
            |r| r.get(0),
        )?)
    }
    fn children(&mut self, v: &Value, scene: Uuid) -> Result<()> {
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
                Write::Insert,
            )?;
            for (role, change) in [(Role::Outline, outline), (Role::Prose, prose)] {
                if let Some((a, last)) = change {
                    let name = if role == Role::Prose {
                        "prose"
                    } else {
                        "outline"
                    };
                    if let Some(b) = last {
                        if !self.known(p, name, a, b)? {
                            parts::report(
                                self.tx,
                                PartKey {
                                    context_id: ContextId(self.context),
                                    part_id: p,
                                },
                                role,
                                Problem::Lost,
                                SystemClock::default().utc_now_ms()?,
                            )?;
                        }
                    } else {
                        self.relink(scene, a, p, name)?;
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
            if !has_pair(self.tx, a, b, d, false)? {
                self.local_doc(d)?;
                self.relink(
                    scene,
                    a,
                    id(item, "scene_part_id")?,
                    text(item, "anchor_role")?,
                )?;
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
                Write::Insert,
            )?;
        }
        self.report_placed_lost(v, scene)?;
        for item in items(v, "mentions")? {
            let mut row = item.clone();
            let key = id(item, "mention_id")?;
            subject(self.tx, &mut row, self.scope, key)?;
            if !item["anchor_id"].is_null()
                && let Some(import) = self.import
                && import.keeps_local_doc(id(item, "doc_id")?)
            {
                let (anchor, binding) = mention_pair(self.tx, self.context, scene, item)?;
                row["anchor_id"] = anchor;
                row["binding_no"] = binding;
            } else {
                self.reconcile(&mut row, "anchor_id", "binding_no", "doc_id")?;
            }
            insert(
                self.tx,
                &MENTION,
                &row,
                &[
                    ("context_id", self.context),
                    ("scene_id", scene),
                    ("mention_id", key),
                ],
                Write::Insert,
            )?;
        }
        Ok(())
    }
    fn stored_arc(&self, arc: Uuid) -> Result<bool> {
        Ok(self.tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM tl_arcs WHERE context_id=?1 AND arc_id=?2)",
            params![self.context.as_bytes(), arc.as_bytes()],
            |r| r.get(0),
        )?)
    }
    // Lượt hoàn tác của Quyển ghi lại chỗ cũ của cảnh, nên gói dời cảnh cũng phải báo như khi dời tay.
    // Quyển không đổi thì không báo, để lấy lại Quyển vẫn đủ cảnh.
    fn report_moved_volume(&self, scene: Uuid, row: &Value) -> Result<()> {
        let moved: bool = self.tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM tl_scenes
             WHERE context_id=?1 AND scene_id=?2 AND volume_id IS NOT ?3)",
            params![
                self.context.as_bytes(),
                scene.as_bytes(),
                sql_value(row, "volume_id")?
            ],
            |r| r.get(0),
        )?;
        if moved {
            invalidate_volume_undo_placement(self.tx, ContextId(self.context), scene)?;
        }
        Ok(())
    }
    fn load(&mut self, s: &Shape, record: &Value) -> Result<()> {
        let mut row = record.clone();
        if self.import.is_some() {
            if incoming::purged_member(self.tx, record)? {
                return Ok(());
            }
            incoming::normalize(self.tx, &mut row)?;
        }
        let key = id(&row, "id")?;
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
                ledger(self.tx, &row, self.scope, key, SCENE_KIND)?;
                if let Some(source) = self.import.and_then(|ctx| ctx.copy_origin(key)) {
                    if source == key {
                        return Err(bad("id"));
                    }
                    remap_children(&mut row, key)?;
                }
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
                if self.replace {
                    self.report_moved_volume(key, &row)?;
                }
            }
            ARC_KIND => {
                ledger(self.tx, &row, self.scope, key, ARC_KIND)?;
                // Kho có thể giữ Arc chưa đăng ký mà N1 không thấy khi so với gói.
                if !self.replace && self.stored_arc(key)? {
                    return match matching::compare(self.tx, &row)? {
                        ImportComparison::Same => Ok(()),
                        _ => Err(AppError::new("conflict.state")
                            .with_detail(format!("Unregistered arc differs: {key}"))),
                    };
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
            if self.replace {
                Write::Update
            } else {
                Write::Insert
            },
        )?;
        if s.kind == "tl_scene" {
            self.children(&row, key)?;
        }
        Ok(())
    }
}
pub(super) fn apply(
    tx: &Transaction,
    rows: &[Value],
    import: Option<&ImportLoadContext>,
) -> Result<()> {
    batch(tx, rows, import, &BTreeSet::new())
}
pub(super) fn batch(
    tx: &Transaction,
    rows: &[Value],
    import: Option<&ImportLoadContext>,
    replace: &BTreeSet<Uuid>,
) -> Result<()> {
    let extra = match import {
        Some(ctx) => incoming::prepare(tx, rows, ctx)?,
        None => Vec::new(),
    };
    let mut needed = incoming::Relinks::default();
    for row in rows.iter().chain(&extra) {
        validate(row)?;
        if row["kind"] == "tl_scene" && replace.contains(&id(row, "id")?) {
            needed.clear_scene(tx, id(row, "context_id")?, id(row, "id")?)?;
        }
    }
    for shape in RECORDS {
        for row in rows
            .iter()
            .chain(&extra)
            .filter(|v| v["kind"] == shape.kind)
        {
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
                    if import.is_some_and(|ctx| ctx.takes_incoming(scope)) {
                        Write::Update
                    } else if import.is_some() && row["builtin"] == 1 {
                        Write::Keep
                    } else {
                        Write::Insert
                    },
                )?;
            } else {
                Group {
                    tx,
                    scope,
                    context: id(row, "context_id")?,
                    import,
                    needed: &mut needed,
                    replace: replace.contains(&id(row, "id")?)
                        || (matches!(shape.kind, "tl_timeline" | "tl_lane")
                            && import.is_some_and(|ctx| ctx.takes_incoming(scope))),
                }
                .load(shape, row)?;
            }
        }
    }
    needed.finish(tx)
}
pub(super) fn placed(db: &Connection, ctx: Uuid, ch: Uuid) -> Result<bool> {
    Ok(db.query_row(
        "SELECT EXISTS(SELECT 1 FROM chapter_placements WHERE context_id=?1 AND
             chapter_id=?2)",
        params![ctx.as_bytes(), ch.as_bytes()],
        |r| r.get(0),
    )?)
}

// Không suy Sao chép từ việc trùng khóa. Chỉ N1 biết cảnh đích nào đã được cấp ID mới,
// kể cả cảnh đi theo Truyện hay một lượt Lưu trữ được chép.
pub(super) fn copy_id(scene: Uuid, field: &str, original: Uuid) -> Uuid {
    Uuid::new_v5(&scene, format!("{field}:{original}").as_bytes())
}
fn remap_children(v: &mut Value, scene: Uuid) -> Result<()> {
    for (group, key) in [
        ("parts", "scene_part_id"),
        ("mentions", "mention_id"),
        ("issues", "issue_id"),
    ] {
        for item in v[group].as_array_mut().ok_or_else(|| bad(group))? {
            item[key] = json!(copy_id(scene, key, id(item, key)?));
            if key != "scene_part_id" && !item["scene_part_id"].is_null() {
                item["scene_part_id"] =
                    json!(copy_id(scene, "scene_part_id", id(item, "scene_part_id")?));
            }
        }
    }
    Ok(())
}
