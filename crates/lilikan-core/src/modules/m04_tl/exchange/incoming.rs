//! Hòa giải lô M4 sau khi N1 đã kiểm tham chiếu trên chính gói nguồn.
use super::*;
use std::collections::{BTreeMap, BTreeSet};

type Key = (Uuid, Uuid);

/// Timeline Truyện là duy nhất trong ngữ cảnh. Thư viện giữ ID từng Timeline.
pub(super) fn timeline(db: &Connection, v: &Value) -> Result<Uuid> {
    let key = if v["kind"] == "tl_timeline" {
        "id"
    } else {
        "timeline_id"
    };
    let source = id(v, key)?;
    if v["scope_kind"] != "story" {
        return Ok(source);
    }
    Ok(db
        .query_row(
            "SELECT timeline_id FROM tl_timelines WHERE context_id=?1 AND timeline_kind='story'
         ORDER BY timeline_id LIMIT 1",
            [id(v, "context_id")?.as_bytes()],
            |r| r.get(0).map(Uuid::from_bytes),
        )
        .optional()?
        .unwrap_or(source))
}

pub(super) fn normalize(db: &Connection, v: &mut Value) -> Result<()> {
    match v["kind"].as_str() {
        Some("tl_timeline") => v["id"] = json!(timeline(db, v)?),
        Some("tl_scene") => {
            v["timeline_id"] = json!(timeline(db, v)?);
            if !v["lane_id"].is_null()
                && !db.query_row(
                    "SELECT EXISTS(SELECT 1 FROM tl_lanes WHERE context_id=?1 AND lane_id=?2)",
                    params![
                        id(v, "context_id")?.as_bytes(),
                        id(v, "lane_id")?.as_bytes()
                    ],
                    |r| r.get::<_, bool>(0),
                )?
            {
                v["lane_id"] = Value::Null;
            }
            if !v["type_code"].is_null() && !db.query_row(
                "SELECT EXISTS(SELECT 1 FROM tl_scene_types WHERE scope_id=?1 AND type_code=?2)",
                params![id(v,"scope_id")?.as_bytes(),text(v,"type_code")?],
                |r|r.get::<_,bool>(0))? {
v["type_code"]=Value::Null;}
        }
        _ => {}
    }
    Ok(())
}

fn key(v: &Value, field: &str) -> Result<Key> {
    Ok((id(v, "context_id")?, id(v, field)?))
}

// N1 không nạp nhóm con khi Giữ. Chỉ bổ sung chỗ đứng bắt buộc cho cảnh
// và thành viên của Arc mới. Các dòng bổ sung vẫn đi qua bộ nạp theo thứ tự.
pub(super) fn prepare(
    tx: &Transaction,
    rows: &[Value],
    ctx: &ImportLoadContext,
) -> Result<Vec<Value>> {
    let mut extra = Vec::new();
    let mut timelines = BTreeMap::new();
    let mut arcs = BTreeSet::new();
    let mut scenes = BTreeSet::new();
    let mut scopes = BTreeSet::new();
    for v in ctx.module_records() {
        let scope = id(v, "scope_id")?;
        if ctx.takes_incoming(scope) {
            scopes.insert(scope);
        }
        match v["kind"].as_str() {
            Some("tl_timeline") => {
                timelines.insert(key(v, "id")?, v);
            }
            Some("tl_scene") => {
                scenes.insert(key(v, "id")?);
            }
            Some("tl_arc") if ctx.takes_incoming(scope) => {
                arcs.insert(key(v, "id")?);
            }
            _ => {}
        }
    }
    let mut new_arcs = BTreeSet::new();
    let mut loaded = BTreeSet::new();
    for v in rows {
        match v["kind"].as_str() {
            Some("tl_timeline") => {
                loaded.insert(key(v, "id")?);
            }
            Some("tl_arc") => {
                let (c, a) = key(v, "id")?;
                // Sao chép riêng Arc không sao chép nhóm thành viên của Truyện.
                if ctx.copy_source_id(a).is_none()
                    && !ctx.takes_incoming(id(v, "scope_id")?)
                    && !tx.query_row(
                        "SELECT EXISTS(SELECT 1 FROM tl_arcs WHERE context_id=?1 AND arc_id=?2)",
                        params![c.as_bytes(), a.as_bytes()],
                        |r| r.get::<_, bool>(0),
                    )?
                {
                    new_arcs.insert((c, a));
                }
            }
            _ => {}
        }
    }
    for v in rows.iter().filter(|v| v["kind"] == "tl_scene") {
        let k = key(v, "timeline_id")?;
        if loaded.insert(k)
            && let Some(source) = timelines.get(&k)
            && !tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM tl_timelines WHERE context_id=?1 AND timeline_id=?2)",
                params![k.0.as_bytes(), timeline(tx, v)?.as_bytes()],
                |r| r.get::<_, bool>(0),
            )?
        {
            extra.push((*source).clone());
        }
    }
    if !new_arcs.is_empty() {
        let present = rows
            .iter()
            .filter(|v| v["kind"] == "tl_arc_member")
            .map(|v| id(v, "id"))
            .collect::<Result<BTreeSet<_>>>()?;
        for v in ctx
            .module_records()
            .iter()
            .filter(|v| v["kind"] == "tl_arc_member")
        {
            if new_arcs.contains(&key(v, "arc_id")?) && !present.contains(&id(v, "id")?) {
                extra.push(v.clone());
            }
        }
    }
    if !scopes.is_empty() {
        reset_groups(tx, ctx, &scopes, &arcs, &scenes)?;
    }
    Ok(extra)
}

// Duyệt cả nhóm rỗng. Bản ghi chỉ có ở máy được nhận diện từ tập đích
// trong toàn gói, độc lập với các hàng mà N1 yêu cầu nạp.
fn reset_groups(
    tx: &Transaction,
    ctx: &ImportLoadContext,
    scopes: &BTreeSet<Uuid>,
    arcs: &BTreeSet<Key>,
    scenes: &BTreeSet<Key>,
) -> Result<()> {
    let mut members = tx.prepare_cached(
        "SELECT member_id,scene_id,chapter_id FROM tl_arc_members WHERE context_id=?1 AND
         arc_id=?2",
    )?;
    let mut remove = tx.prepare_cached("DELETE FROM tl_arc_members WHERE member_id=?1")?;
    for &(c, a) in arcs {
        let ids = members
            .query_map(params![c.as_bytes(), a.as_bytes()], |r| {
                Ok((
                    r.get::<_, [u8; 16]>(0)?,
                    r.get::<_, Option<[u8; 16]>>(1)?,
                    r.get::<_, Option<[u8; 16]>>(2)?,
                ))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        for (member, scene, ch) in ids {
            if scene.is_some_and(|s| scenes.contains(&(c, Uuid::from_bytes(s))))
                || ch.is_some_and(|h| ctx.contains_chapter(Uuid::from_bytes(h)))
            {
                remove.execute([member])?;
            }
        }
    }
    let mut query = tx.prepare_cached(
        "SELECT DISTINCT m.context_id,m.chapter_id FROM tl_mentions m JOIN contexts c
         USING(context_id) WHERE c.scope_id=?1 AND m.chapter_id IS NOT NULL",
    )?;
    let mut delete =
        tx.prepare_cached("DELETE FROM tl_mentions WHERE context_id=?1 AND chapter_id=?2")?;
    for scope in scopes {
        let keys = query
            .query_map([scope.as_bytes()], |r| {
                Ok((r.get::<_, [u8; 16]>(0)?, r.get::<_, [u8; 16]>(1)?))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        for (c, h) in keys {
            if ctx.contains_chapter(Uuid::from_bytes(h)) {
                delete.execute(params![c, h])?;
            }
        }
    }
    Ok(())
}

pub(super) fn clear_scene(
    tx: &Transaction,
    c: Uuid,
    s: Uuid,
    old: &mut BTreeSet<Uuid>,
) -> Result<()> {
    let mut q = tx.prepare_cached(
        "SELECT dedupe_key FROM review_queue WHERE source_part='m04_tl' AND
         item_kind='anchor_relink' AND state='open' AND target_id=?1 AND context_id=?2",
    )?;
    for k in q.query_map(params![s.as_bytes(), c.as_bytes()], |r| {
        r.get::<_, String>(0)
    })? {
        if let Some(a) = k?
            .strip_prefix("anchor:")
            .and_then(|x| Uuid::parse_str(x).ok())
        {
            old.insert(a);
        }
    }
    for sql in [
        "DELETE FROM tl_anchor_issues WHERE context_id=?1 AND scene_part_id IN (SELECT scene_part_id FROM tl_scene_parts WHERE context_id=?1 AND scene_id=?2)",
        "DELETE FROM tl_mentions WHERE context_id=?1 AND scene_id=?2",
        "DELETE FROM tl_scene_parts WHERE context_id=?1 AND scene_id=?2",
    ] {
        tx.prepare_cached(sql)?
            .execute(params![c.as_bytes(), s.as_bytes()])?;
    }
    Ok(())
}

pub(super) fn purged_member(db: &Connection, v: &Value) -> Result<bool> {
    if v["kind"] != "tl_arc_member" || v["scene_id"].is_null() {
        return Ok(false);
    }
    Ok(db.query_row(
        "SELECT EXISTS(SELECT 1 FROM objects WHERE object_id=?1 AND kind='tl_scene' AND
         lifecycle='purged_stub')",
        [id(v, "scene_id")?.as_bytes()],
        |r| r.get(0),
    )?)
}
