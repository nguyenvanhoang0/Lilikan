//! Phụ thuộc giữa các bản ghi phải được giải quyết trước lần ghi M9 đầu tiên.
use super::*;
use crate::foundation::n1_vault::object_registry::create_object;
use rusqlite::{OptionalExtension, params, params_from_iter, types::Value as Sql};
use std::collections::BTreeMap;

fn ordered<'a>(
    db: &Connection,
    rows: &'a [Value],
    reset: &BTreeSet<Uuid>,
) -> Result<Vec<&'a Value>, AppError> {
    let mut result = vec![];
    let mut pending = BTreeMap::new();
    for r in rows {
        validate(r)?;
        if r["kind"] == "pub_record" && pending.insert(uuid(&r["id"])?, r).is_some() {
            return Err(invalid());
        }
    }
    for t in &TABLES[..4] {
        result.extend(rows.iter().filter(|r| r["kind"] == t.kind));
    }
    // Đi ngược tới gốc của từng chuỗi rồi đảo lại, không dựa vào thời điểm hay thứ tự UUID.
    // Mỗi chuỗi chỉ thuộc một đích sau ánh xạ. Giữ cả đích của phần
    // đã xếp để kiểm liên kết kể cả khi gặp lại một tiền nhiệm cũ.
    let mut done = BTreeMap::new();
    while let Some((&start, first)) = pending.first_key_value() {
        let mut id = start;
        let target = uuid(&first["target_id"])?;
        let mut chain = vec![];
        let mut visiting = BTreeSet::new();
        loop {
            if let Some(previous_target) = done.get(&id) {
                if *previous_target != target {
                    return Err(invalid());
                }
                break;
            }
            if !visiting.insert(id) {
                return Err(invalid());
            }
            let Some(v) = pending.remove(&id) else {
                let parent = db
                    .query_row(
                        "SELECT target_id FROM pub_records WHERE publication_id=?1",
                        [id.as_bytes()],
                        |r| r.get::<_, [u8; 16]>(0),
                    )
                    .optional()?;
                if parent != Some(*target.as_bytes()) || reset.contains(&target) {
                    return Err(invalid());
                }
                break;
            };
            if uuid(&v["target_id"])? != target {
                return Err(invalid());
            }
            chain.push(v);
            if v["replaces_publication_id"].is_null() {
                break;
            }
            id = uuid(&v["replaces_publication_id"])?;
        }
        result.extend(chain.into_iter().rev());
        done.extend(visiting.into_iter().map(|key| (key, target)));
    }
    Ok(result)
}
fn bind(k: &str, v: &Value) -> Result<Sql, AppError> {
    let x = &v[k];
    if x.is_null() {
        return Ok(Sql::Null);
    }
    if k == "id" || k.ends_with("_id") {
        return Ok(Sql::Blob(uuid(x)?.as_bytes().to_vec()));
    }
    if let Some(i) = x.as_i64() {
        return Ok(Sql::Integer(i));
    }
    Ok(Sql::Text(x.as_str().ok_or_else(invalid)?.to_owned()))
}
fn insert(c: &Connection, v: &Value) -> Result<(), AppError> {
    let t = table(v)?;
    let args = t
        .fields()
        .map(|k| bind(k, v))
        .collect::<Result<Vec<_>, _>>()?;
    let marks = vec!["?"; args.len()].join(",");
    let sql = format!("INSERT INTO {} ({}) VALUES ({marks})", t.name, t.columns);
    c.prepare_cached(&sql)?.execute(params_from_iter(args))?;
    if t.kind == "pub_record"
        && let Some(revs) = v["revisions"].as_array()
    {
        for r in revs {
            c.execute(
                "INSERT INTO pub_record_revisions(publication_id,position,doc_id,revision_id)
  VALUES(?1,?2,?3,?4)",
                params![
                    uuid(&v["id"])?.as_bytes(),
                    r["position"].as_i64(),
                    uuid(&r["doc_id"])?.as_bytes(),
                    uuid(&r["revision_id"])?.as_bytes()
                ],
            )?;
        }
    }
    Ok(())
}
pub(super) fn write(
    c: &Transaction<'_>,
    rows: &[Value],
    replace: &BTreeSet<Uuid>,
    ctx: &ImportLoadContext,
    importing: bool,
) -> Result<(), AppError> {
    let mut reset = replace.clone();
    for v in rows {
        if v["kind"] != "pub_target" {
            let t = uuid(&v["target_id"])?;
            if ctx.takes_incoming(t) {
                reset.insert(t);
            }
        }
    }
    let batch = ordered(c, rows, &reset)?;
    let mut defaults = BTreeMap::new();
    let mut local = BTreeMap::new();
    for v in rows.iter().filter(|v| v["kind"] == "pub_target") {
        let id = uuid(&v["id"])?;
        let story = uuid(&v["story_id"])?;
        if importing && let std::collections::btree_map::Entry::Vacant(entry) = local.entry(story) {
            let prior = c
                .query_row(
                    "SELECT target_id FROM pub_targets WHERE story_id=?1 AND is_default=1",
                    [story.as_bytes()],
                    |r| r.get::<_, [u8; 16]>(0),
                )
                .optional()?
                .map(Uuid::from_bytes);
            entry.insert(prior);
        }
        let existing = c
            .query_row(
                "SELECT kind='pub_target' AND owner_scope_id IS ?2 FROM objects WHERE object_id=?1",
                params![id.as_bytes(), story.as_bytes()],
                |r| r.get::<_, bool>(0),
            )
            .optional()?;
        match existing {
            Some(false) => return Err(AppError::new("db.integrity")),
            None => create_object(
                c,
                id,
                "pub_target",
                Some(story),
                v["created_utc_ms"].as_i64().ok_or_else(invalid)?,
            )?,
            _ => {}
        }
        if v["is_default"] == 1 && defaults.insert(story, id).is_some() {
            return Err(invalid());
        }
    }
    for id in reset {
        let p = [id.as_bytes()];
        c.execute("DELETE FROM pub_record_revisions WHERE publication_id IN (SELECT publication_id FROM pub_records WHERE target_id=?1)",p)?;
        for name in [
            "pub_records",
            "pub_readiness",
            "pub_schedule",
            "pub_editions",
        ] {
            c.execute(&format!("DELETE FROM {name} WHERE target_id=?1"), p)?;
        }
    }
    // Đích mới hoặc được chọn từ gói thắng. Chỉ hạ cờ máy khi
    // thay chính đích đó hoặc khi có một mặc định mới.
    for (&story, &prior) in &local {
        if let Some(id) = prior
            && replace.contains(&id)
        {
            defaults.entry(story).or_insert(id);
        }
    }
    for story in defaults.keys() {
        c.execute(
            "UPDATE pub_targets SET is_default=0 WHERE story_id=?1 AND is_default=1",
            [story.as_bytes()],
        )?;
    }
    for v in batch {
        if v["kind"] != "pub_target" {
            insert(c, v)?;
            continue;
        }
        let id = uuid(&v["id"])?;
        if replace.contains(&id) {
            let changed = c.execute(
                "UPDATE pub_targets SET name=?2,platform_code=?3,created_utc_ms=?4,is_default=0
  WHERE target_id=?1 AND story_id=?5",
                params![
                    id.as_bytes(),
                    v["name"].as_str(),
                    v["platform_code"].as_str(),
                    v["created_utc_ms"].as_i64(),
                    uuid(&v["story_id"])?.as_bytes()
                ],
            )?;
            if changed != 1 {
                return Err(AppError::new("db.integrity"));
            }
        } else {
            let mut target = v.clone();
            target["is_default"] = json!(0);
            insert(c, &target)?;
        }
    }
    for id in defaults.values() {
        c.execute(
            "UPDATE pub_targets SET is_default=1 WHERE target_id=?1",
            [id.as_bytes()],
        )?;
    }
    // Kiểm sau câu lệnh cuối trong cùng giao dịch. Chỉ mục duy nhất
    // chặn hai mặc định nhưng vẫn cho phép không có mặc định.
    for (story, prior) in local {
        let chosen = defaults
            .get(&story)
            .copied()
            .or(prior)
            .ok_or_else(invalid)?;
        let valid = c.query_row(
            "SELECT count(*)=1 AND count(*) FILTER (WHERE target_id=?2)=1
             FROM pub_targets WHERE story_id=?1 AND is_default=1",
            params![story.as_bytes(), chosen.as_bytes()],
            |r| r.get::<_, bool>(0),
        )?;
        if !valid {
            return Err(AppError::new("db.integrity").with_detail("Incorrect publication default"));
        }
    }
    Ok(())
}
