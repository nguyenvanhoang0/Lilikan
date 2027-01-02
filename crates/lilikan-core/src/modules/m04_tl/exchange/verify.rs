//! Kiểm dấu vết sau hòa giải, kể cả khi N1 so bản nhập lại với bản máy.
use super::load::placed;
use super::*;

pub(super) fn has_review(db: &Connection, anchor: Uuid, history: bool) -> Result<bool> {
    Ok(db.query_row(
        "SELECT EXISTS(SELECT 1 FROM review_queue
         WHERE source_part='m04_tl' AND item_kind='anchor_relink' AND dedupe_key=?1 AND (?2 OR state='open'))",
        params![format!("anchor:{anchor}"),history],
        |r| r.get(0),
    )?)
}

pub(super) fn verify_link(
    db: &Connection,
    ctx: Uuid,
    scene: Uuid,
    p: &Value,
    part: Uuid,
    role: &str,
    history: bool,
) -> Result<()> {
    let field = format!("{role}_anchor_id");
    if p[&field].is_null() {
        return Ok(());
    }
    let anchor = id(p, &field)?;
    let binding = number(p, &format!("{role}_binding_no"))?;
    // Vai chỉ lấy từ hai hằng ở vòng lặp bên dưới.
    let sql = format!(
        "SELECT {role}_anchor_id,{role}_binding_no FROM tl_scene_parts
        WHERE context_id=?1 AND scene_id=?2 AND scene_part_id=?3"
    );
    let actual = db
        .query_row(
            &sql,
            params![ctx.as_bytes(), scene.as_bytes(), part.as_bytes()],
            |r| {
                Ok((
                    r.get::<_, Option<[u8; 16]>>(0)?,
                    r.get::<_, Option<i64>>(1)?,
                ))
            },
        )
        .optional()?
        .ok_or_else(|| bad("scene_part_id"))?;
    if actual == (Some(anchor.into_bytes()), Some(binding)) {
        return Ok(());
    }
    // Giữ Doc của máy thì cảnh vừa nhận theo lần gắn hiện hành còn sống của máy (P-A86).
    if !history
        && let (Some(local), Some(number)) = actual
        && local == anchor.into_bytes()
        && load::current_live_binding(db, anchor, id(p, &format!("{role}_doc_id"))?)?
            == Some(number)
    {
        return Ok(());
    }
    // So lượt cũ chấp nhận dấu vết đã xử lý. Sau khi vừa nạp một cặp
    // bị xóa vì mất neo, việc của lần mất mới phải đang mở.
    if actual.0.is_none() {
        if has_review(db, anchor, history)? {
            return Ok(());
        }
        if !history {
            return Err(bad(&field));
        }
    }
    let tracked: bool = db.query_row(
        "SELECT EXISTS(SELECT 1 FROM tl_anchor_issues
         WHERE context_id=?1 AND scene_part_id=?2 AND anchor_role=?3
           AND original_anchor_id=?4 AND (resolved_utc_ms IS NOT NULL OR
           (original_binding_no=?5 AND issue_code='lost')))",
        params![
            ctx.as_bytes(),
            part.as_bytes(),
            role,
            anchor.as_bytes(),
            actual.1
        ],
        |r| r.get(0),
    )?;
    if !tracked {
        return Err(bad(&field));
    }
    Ok(())
}

pub(super) fn verify(
    db: &Connection,
    rows: &[Value],
    import: Option<&ImportLoadContext>,
) -> Result<()> {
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
        if incoming::purged_member(db, v)? {
            continue;
        }
        let key = if shape.kind == "tl_timeline" {
            incoming::timeline(db, v)?
        } else {
            id(v, "id")?
        };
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
        if shape.kind == ARC_KIND
            && !db.query_row(
                "SELECT EXISTS(SELECT 1 FROM objects WHERE object_id=?1 AND kind=?2
                 AND owner_scope_id=?3)",
                params![key.as_bytes(), ARC_KIND, id(v, "scope_id")?.as_bytes()],
                |r| r.get::<_, bool>(0),
            )?
        {
            return Err(bad("owner_scope_id"));
        }
        if shape.kind == "tl_scene" {
            let scope = id(v, "owner_scope_id")?;
            if !db.query_row(
                "SELECT EXISTS(SELECT 1 FROM tl_scenes WHERE context_id=?1 AND scene_id=?2 AND
                 timeline_id=?3)",
                params![
                    ctx.as_bytes(),
                    key.as_bytes(),
                    incoming::timeline(db, v)?.as_bytes()
                ],
                |r| r.get::<_, bool>(0),
            )? {
                return Err(bad("timeline_id"));
            }
            if !db.query_row(
                "SELECT EXISTS(SELECT 1 FROM tl_scenes s JOIN objects o ON
                 o.object_id=s.scene_id WHERE s.scene_id=?1 AND context_id=?2 AND
                 o.owner_scope_id=?3 AND o.kind='tl_scene' AND (volume_id IS NULL OR volume_id
                 IN (SELECT volume_id FROM volumes WHERE story_id=?3)))",
                params![key.as_bytes(), ctx.as_bytes(), scope.as_bytes()],
                |r| r.get::<_, bool>(0),
            )? {
                return Err(bad("owner_scope_id"));
            }
            // N1 hậu kiểm bằng bản ghi đầu vào, trước khi M4 cấp ID con cho bản sao.
            let copied = import.is_some_and(|ctx| ctx.copy_origin(key).is_some());
            for p in items(v, "parts")? {
                let original = id(p, "scene_part_id")?;
                let part = if copied {
                    load::copy_id(key, "scene_part_id", original)
                } else {
                    original
                };
                if !db.query_row(
                    "SELECT EXISTS(SELECT 1 FROM tl_scene_parts WHERE context_id=?1 AND
                     scene_id=?2 AND scene_part_id=?3 AND description IS ?4)",
                    params![
                        ctx.as_bytes(),
                        key.as_bytes(),
                        part.as_bytes(),
                        p["description"].as_str()
                    ],
                    |r| r.get::<_, bool>(0),
                )? {
                    return Err(bad("description"));
                }
                for role in ["outline", "prose"] {
                    verify_link(db, ctx, key, p, part, role, false)?;
                }
            }
        }
    }
    Ok(())
}
