//! So dữ liệu nghiệp vụ trước khi nhập. Hậu kiểm sau hòa giải vẫn ở verify.
use super::*;
use ImportComparison::{Different, Same};

fn load_row(db: &Connection, v: &Value) -> Result<Option<(&'static Shape, Value)>> {
    let shape = RECORDS
        .iter()
        .find(|s| v["kind"] == s.kind)
        .ok_or_else(|| bad("kind"))?;
    let scope = id(v, "scope_id")?;
    let key = id(v, "id")?;
    let mut query = db.prepare_cached(&format!(
        "SELECT {} FROM {} WHERE {}",
        shape.columns.join(","),
        shape.table,
        if shape.kind == "tl_scene_type" {
            "scope_id=?1 AND type_code=?2".to_owned()
        } else {
            format!("context_id=?1 AND {}=?2", shape.key)
        }
    ))?;
    let mut rows = if shape.kind == "tl_scene_type" {
        query.query(params![scope.as_bytes(), text(v, "type_code")?])?
    } else {
        query.query(params![id(v, "context_id")?.as_bytes(), key.as_bytes()])?
    };
    let Some(row) = rows.next()? else {
        return Ok(None);
    };
    Ok(Some((shape, capture::row(row)?)))
}

pub(super) fn present(db: &Connection, record: &Value) -> Result<bool> {
    Ok(load_row(db, record)?.is_some())
}

fn keeps_doc(context: &ImportCompareContext, item: &Value, doc_field: &str) -> Result<bool> {
    Ok(!item[doc_field].is_null() && context.keeps_local_doc(id(item, doc_field)?))
}

fn same_kept_anchor(
    db: &Connection,
    item: &Value,
    local: &Value,
    anchor_key: &str,
    doc_key: &str,
) -> Result<bool> {
    if item[anchor_key].is_null() {
        return Ok(local[anchor_key].is_null());
    }
    if local[anchor_key].is_null() {
        // Chỉ coi neo trống là giống khi máy không còn lần gắn nào khác 'lost'.
        return Ok(
            load::last_live_binding(db, id(item, anchor_key)?, id(item, doc_key)?)?.is_none(),
        );
    }
    Ok(local[anchor_key] == item[anchor_key])
}

pub(super) fn compare(db: &Connection, v: &Value) -> Result<ImportComparison> {
    let Some((shape, local)) = load_row(db, v)? else {
        return Ok(Different);
    };
    if shape.columns.iter().any(|&field| local[field] != v[field]) {
        return Ok(Different);
    }
    if shape.kind == "tl_scene" {
        let ctx = id(v, "context_id")?;
        let key = id(v, "id")?;
        if !same_children(db, v, ctx, key, None)? {
            return Ok(Different);
        }
    }
    Ok(Same)
}

pub(super) fn compare_import(
    db: &Connection,
    v: &Value,
    context: &ImportCompareContext,
) -> Result<ImportComparison> {
    let mut mapped = v.clone();
    incoming::normalize(db, &mut mapped)?;
    let v = &mapped;
    // Theo mục 4 của TL: chạy phép so cũ trước để chọn Giữ không bao giờ sinh xung đột mới.
    if compare(db, v)? == Same {
        return Ok(Same);
    }
    if !matches!(v["kind"].as_str(), Some("tl_scene" | "tl_chapter_mention")) {
        return Ok(Different);
    }
    let Some((shape, local)) = load_row(db, v)? else {
        return Ok(Different);
    };
    if shape.kind == "tl_chapter_mention" {
        if !keeps_doc(context, v, "doc_id")? {
            return Ok(Different);
        }
        if shape
            .columns
            .iter()
            .any(|&field| !matches!(field, "anchor_id" | "binding_no") && local[field] != v[field])
        {
            return Ok(Different);
        }
        return Ok(if same_kept_anchor(db, v, &local, "anchor_id", "doc_id")? {
            Same
        } else {
            Different
        });
    }
    if shape.columns.iter().any(|&field| local[field] != v[field]) {
        return Ok(Different);
    }
    let ctx = id(v, "context_id")?;
    let key = id(v, "id")?;
    Ok(if same_children(db, v, ctx, key, Some(context))? {
        Same
    } else {
        Different
    })
}

fn same_children(
    db: &Connection,
    v: &Value,
    ctx: Uuid,
    scene: Uuid,
    kept: Option<&ImportCompareContext>,
) -> Result<bool> {
    for (name, shape) in [("parts", PART), ("mentions", MENTION), ("issues", ISSUE)] {
        let filter = if name == "issues" {
            "scene_part_id IN (SELECT scene_part_id FROM tl_scene_parts WHERE context_id=?1 AND scene_id=?2)"
        } else {
            "scene_id=?2"
        };
        let mut stmt = db.prepare_cached(&format!(
            "SELECT {},{} FROM {} WHERE context_id=?1 AND {filter}",
            shape.key,
            shape.columns.join(","),
            shape.table
        ))?;
        let mut rows = stmt.query(params![ctx.as_bytes(), scene.as_bytes()])?;
        let mut expected = std::collections::BTreeMap::new();
        for item in items(v, name)? {
            expected.insert(id(item, shape.key)?, item);
        }
        while let Some(row) = rows.next()? {
            let local = capture::row(row)?;
            let Some(item) = expected.remove(&id(&local, shape.key)?) else {
                // Việc mất neo do giữ Doc máy có ID riêng ở đích.
                if name == "issues" {
                    let role = local["anchor_role"].as_str().unwrap_or_default();
                    let part = items(v, "parts")?
                        .iter()
                        .find(|p| p["scene_part_id"] == local["scene_part_id"]);
                    let kept_role = match (kept, part) {
                        (Some(kept), Some(p)) if matches!(role, "outline" | "prose") => {
                            keeps_doc(kept, p, &format!("{role}_doc_id"))?
                        }
                        _ => false,
                    };
                    if kept_role {
                        // TL mục 1: chấp nhận việc dư 'lost'/'ambiguous' cùng Phần, vai và neo
                        // của Doc đang giữ bản máy, không so original_binding_no.
                        if matches!(local["issue_code"].as_str(), Some("lost" | "ambiguous"))
                            && part.is_some_and(|p| {
                                p[format!("{role}_anchor_id")] == local["original_anchor_id"]
                            })
                        {
                            continue;
                        }
                        return Ok(false);
                    }
                    if local["issue_code"] == "lost"
                        && part.is_some_and(|p| {
                            p[format!("{role}_anchor_id")] == local["original_anchor_id"]
                                && p[format!("{role}_binding_no")] != local["original_binding_no"]
                        })
                    {
                        continue;
                    }
                }
                return Ok(false);
            };
            if name == "parts" {
                for role in ["outline", "prose"] {
                    let field = format!("{role}_anchor_id");
                    let doc_field = format!("{role}_doc_id");
                    if let Some(kept) = kept
                        && keeps_doc(kept, item, &doc_field)?
                    {
                        if !same_kept_anchor(db, item, &local, &field, &doc_field)? {
                            return Ok(false);
                        }
                        continue;
                    }
                    // Một vai mới ở bản máy là chỉnh sửa. Với vai đã có, chấp nhận
                    // khác lần gắn chỉ khi có việc tương ứng từ lần hòa giải trước.
                    if item[&field].is_null() {
                        if !local[&field].is_null() {
                            return Ok(false);
                        }
                        continue;
                    }
                    match verify::verify_link(
                        db,
                        ctx,
                        scene,
                        item,
                        id(item, "scene_part_id")?,
                        role,
                        true,
                    ) {
                        Err(e) if e.code == "io.unreadable" => return Ok(false),
                        Err(e) => return Err(e),
                        Ok(()) => {}
                    }
                }
            }
            let kept_mention = if name == "mentions"
                && let Some(kept) = kept
            {
                keeps_doc(kept, item, "doc_id")?
            } else {
                false
            };
            if kept_mention && !same_kept_anchor(db, item, &local, "anchor_id", "doc_id")? {
                return Ok(false);
            }
            let reconciled = name == "mentions"
                && !kept_mention
                && (item["anchor_id"] != local["anchor_id"]
                    || item["binding_no"] != local["binding_no"])
                && reconciled_mention(db, v, item, &local)?;
            let skip_resolution = if name == "issues"
                && let Some(kept) = kept
            {
                keeps_doc(kept, item, "original_doc_id")?
            } else {
                false
            };
            for &field in shape.columns {
                if name == "parts"
                    && (field.ends_with("_anchor_id") || field.ends_with("_binding_no"))
                {
                    continue;
                }
                if (kept_mention || reconciled) && matches!(field, "anchor_id" | "binding_no") {
                    continue;
                }
                if skip_resolution && matches!(field, "resolution_code" | "resolved_utc_ms") {
                    continue;
                }
                if item[field] != local[field] {
                    return Ok(false);
                }
            }
        }
        if !expected.is_empty() {
            return Ok(false);
        }
    }
    Ok(true)
}

// N1 so trước khi nạp. Chỉ dùng lại lần gắn đã hòa giải cho cùng bộ
// Doc, neo, lần gắn nguồn của một Phần trong chính cảnh này.
fn reconciled_mention(db: &Connection, scene: &Value, item: &Value, local: &Value) -> Result<bool> {
    if item["anchor_id"].is_null() {
        return Ok(false);
    }
    let ctx = id(scene, "context_id")?;
    let key = id(scene, "id")?;
    let (anchor, binding) = load::mention_pair(db, ctx, key, item)?;
    if local["anchor_id"] != anchor || local["binding_no"] != binding {
        return Ok(false);
    }
    let source = id(item, "anchor_id")?;
    for part in items(scene, "parts")? {
        for role in ["outline", "prose"] {
            if part[format!("{role}_anchor_id")] != item["anchor_id"]
                || part[format!("{role}_doc_id")] != item["doc_id"]
                || part[format!("{role}_binding_no")] != item["binding_no"]
            {
                continue;
            }
            // Không lọc trạng thái việc: đóng việc không làm mất dấu vết.
            let tracked: bool = db.query_row(
                &format!(
                    "SELECT EXISTS(SELECT 1 FROM tl_scene_parts p
                    WHERE p.context_id=?1 AND p.scene_id=?2 AND p.scene_part_id=?3
                    AND p.{role}_anchor_id IS ?4 AND p.{role}_binding_no IS ?5
                    AND (EXISTS(SELECT 1 FROM tl_anchor_issues i
                         WHERE i.context_id=?1 AND i.scene_part_id=?3 AND i.anchor_role=?6
                         AND i.issue_code='lost' AND i.original_anchor_id=?7
                         AND i.original_binding_no=coalesce(?5,?8))
                    OR (?4 IS NULL AND EXISTS(SELECT 1 FROM review_queue
                         WHERE context_id=?1 AND target_id=?2 AND source_part='m04_tl'
                         AND item_kind='anchor_relink' AND dedupe_key=?9))))"
                ),
                params![
                    ctx.as_bytes(),
                    key.as_bytes(),
                    id(part, "scene_part_id")?.as_bytes(),
                    binding.as_i64().map(|_| source.into_bytes()),
                    binding.as_i64(),
                    role,
                    source.as_bytes(),
                    number(item, "binding_no")?,
                    format!("anchor:{source}")
                ],
                |r| r.get(0),
            )?;
            if tracked {
                return Ok(true);
            }
        }
    }
    Ok(false)
}
