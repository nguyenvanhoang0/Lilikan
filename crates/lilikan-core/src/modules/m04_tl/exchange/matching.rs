//! So dữ liệu nghiệp vụ trước khi nhập. Hậu kiểm sau hòa giải vẫn ở verify.
use super::*;
use ImportComparison::{Different, Same};

pub(super) fn compare(db: &Connection, v: &Value) -> Result<ImportComparison> {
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
        return Ok(Different);
    };
    let local = capture::row(row)?;
    if shape.columns.iter().any(|&field| local[field] != v[field]) {
        return Ok(Different);
    }
    if shape.kind == "tl_scene" {
        let ctx = id(v, "context_id")?;
        if !same_children(db, v, ctx, key)? {
            return Ok(Different);
        }
    }
    Ok(Same)
}

fn same_children(db: &Connection, v: &Value, ctx: Uuid, scene: Uuid) -> Result<bool> {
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
                if name == "issues"
                    && local["issue_code"] == "lost"
                    && items(v, "parts")?.iter().any(|p| {
                        let role = local["anchor_role"].as_str().unwrap_or_default();
                        p["scene_part_id"] == local["scene_part_id"]
                            && p[format!("{role}_anchor_id")] == local["original_anchor_id"]
                            && p[format!("{role}_binding_no")] != local["original_binding_no"]
                    })
                {
                    continue;
                }
                return Ok(false);
            };
            if name == "parts" {
                for role in ["outline", "prose"] {
                    let field = format!("{role}_anchor_id");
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
                    ) {
                        Err(e) if e.code == "io.unreadable" => return Ok(false),
                        Err(e) => return Err(e),
                        Ok(()) => {}
                    }
                }
            }
            for &field in shape.columns {
                if name == "parts"
                    && (field.ends_with("_anchor_id") || field.ends_with("_binding_no"))
                {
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
