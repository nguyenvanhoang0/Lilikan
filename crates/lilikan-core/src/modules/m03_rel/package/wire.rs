//! Dạng trao đổi v1. Tên trường trùng tên cột, trừ `id` và đầu quan hệ ở ngoài gói.

use super::*;

pub(super) const OUTSIDE: &str = "outside_package";
pub(super) const PURGED: &str = "purged_stub";

pub(super) const TYPE_COLUMNS: [&str; 19] = [
    "scope_id",
    "family_no",
    "name",
    "inverse_name",
    "from_types",
    "to_types",
    "directed",
    "half_edge",
    "important",
    "max_count",
    "max_side",
    "must_coexist",
    "acyclic",
    "transitive",
    "min_age_gap",
    "variants",
    "builtin",
    "builtin_code",
    "created_utc_ms",
];
pub(super) const RELATION_COLUMNS: [&str; 12] = [
    "context_id",
    "type_id",
    "source_id",
    "source_kind",
    "target_id",
    "target_kind",
    "variant",
    "scope_note",
    "important",
    "secret",
    "is_real",
    "created_utc_ms",
];
pub(super) const SPAN_COLUMNS: [&str; 12] = [
    "span_id",
    "start_mode",
    "start_chapter_id",
    "start_scene_id",
    "start_world_min",
    "end_mode",
    "end_chapter_id",
    "end_scene_id",
    "end_world_min",
    "note",
    BEFORE_STORY,
    END_REASON,
];
/// Gói trước 0007 không có trường này. Vắng nghĩa là không phải «Trước truyện».
pub(super) const BEFORE_STORY: &str = "before_story";
/// Chỉ có trong gói khi khoảng ghi lý do kết thúc, để gói không dùng tới vẫn như trước 0009.
pub(super) const END_REASON: &str = "end_reason";
pub(super) const CHANGE_COLUMNS: [&str; 5] = [
    "op_id",
    "from_type_id",
    "to_type_id",
    "reversed",
    "old_variant",
];

pub(super) const SCENE_FIELDS: [&str; 2] = ["start_scene_id", "end_scene_id"];

/// Khoảng có biên ở cảnh nạp sau mọi mô-đun, vì M4 đứng sau M3.
pub(super) fn at_scene(span: &Value) -> bool {
    SCENE_FIELDS.iter().any(|field| !span[*field].is_null())
}

/// Trường của một đầu quan hệ. N1 buộc mọi lá đã khai phải có trong gói, nên đầu ở ngoài
/// gói nằm ở trường riêng và trường chính để trống.
pub(super) struct End {
    pub id: &'static str,
    pub kind: &'static str,
    pub outside: &'static str,
    pub state: &'static str,
    /// Hồ sơ Thư viện ở đây luôn đi qua tham chiếu Dùng chung, nên phải có trong gói.
    pub shared: bool,
}
/// Hồ sơ riêng của một kỹ năng (P-M96), ra ngoài gói theo đúng cách của đầu quan hệ.
pub(super) const NODE_PROFILE: End = End {
    id: "profile_id",
    kind: "profile_kind",
    outside: "outside_profile_id",
    state: "outside_profile_state",
    // M3 cho gắn thẳng hồ sơ Thư viện vào kỹ năng mà không cần tham chiếu Dùng chung.
    shared: false,
};
pub(super) const ENDS: [End; 2] = [
    End {
        id: "source_id",
        kind: "source_kind",
        outside: "outside_source_id",
        state: "outside_source_state",
        shared: true,
    },
    End {
        id: "target_id",
        kind: "target_kind",
        outside: "outside_target_id",
        state: "outside_target_state",
        shared: true,
    },
];

pub(super) fn targets(record: &Value) -> &'static [(&'static str, &'static str)] {
    match record["kind"].as_str() {
        Some(TYPE_KIND) => return &[("owner_scope_id", "scope"), ("scope_id", "scope")],
        Some(kind @ (SYSTEM_KIND | TREE_KIND | HOLDER_KIND)) => {
            return progress_wire::targets(kind);
        }
        _ => {}
    }
    &[
        ("owner_scope_id", "scope"),
        ("context_id", "context"),
        ("type_id", TYPE_KIND),
        ("source_id", PROFILE_KIND),
        ("target_id", PROFILE_KIND),
        ("spans[].start_chapter_id", "chapter"),
        ("spans[].end_chapter_id", "chapter"),
        ("spans[].start_scene_id", SCENE_KIND),
        ("spans[].end_scene_id", SCENE_KIND),
        ("type_changes[].op_id", "archive_op"),
        ("type_changes[].from_type_id", TYPE_KIND),
        ("type_changes[].to_type_id", TYPE_KIND),
    ]
}

/// Mã bậc và mã kỹ năng cũng kết thúc bằng `_id` nhưng là chữ.
pub(super) fn is_uuid_field(field: &str) -> bool {
    field.ends_with("_id")
        && !matches!(
            field,
            "rank_id" | "parent_rank_id" | "node_id" | "requires_node_id"
        )
}

fn labels(value: &Value) -> bool {
    value
        .as_str()
        .is_some_and(|text| serde_json::from_str::<Vec<String>>(text).is_ok())
}

fn column(field: &str, value: &Value) -> bool {
    let flag = value == 0 || value == 1;
    match field {
        "inverse_name" | "builtin_code" | "variant" | "scope_note" | "note" | "old_variant"
        | "parent_rank_id" | "name_pattern" | "color" => value.is_null() || value.is_string(),
        "max_side" => value.is_null() || value == "source" || value == "target",
        "sub_no" => value.is_null() || value.is_i64(),
        "sort" => value.is_i64(),
        "context_names" | "sub_spec" => {
            value.is_null()
                || value
                    .as_str()
                    .is_some_and(|text| serde_json::from_str::<Value>(text).is_ok())
        }
        "mode" => value == "all" || value == "any",
        "profile_kind" => value.is_null() || value == PROFILE_KIND,
        "max_count" => value.is_null() || value.as_i64().is_some_and(|n| n >= 1),
        "min_age_gap" => value.is_null() || value.is_i64(),
        "variants" => value.is_null() || labels(value),
        "from_types" | "to_types" => labels(value),
        "family_no" => value.as_i64().is_some_and(|n| n >= 1),
        "directed" | "half_edge" | "important" | "must_coexist" | "acyclic" | "transitive"
        | "builtin" | "secret" | "is_real" | "reversed" | "is_branch_root" | "lost" => flag,
        "created_utc_ms" | "updated_utc_ms" => value.is_i64(),
        "source_kind" | "target_kind" => value == PROFILE_KIND,
        _ if is_uuid_field(field) => value
            .as_str()
            .is_some_and(|text| Uuid::parse_str(text).is_ok()),
        _ => value.is_string(),
    }
}

pub(super) fn columns(record: &Value, fields: &[&str]) -> Result<(), AppError> {
    for &field in fields {
        let value = record.get(field).ok_or_else(|| bad(field))?;
        if !column(field, value) {
            return Err(bad(field));
        }
    }
    Ok(())
}

// Mỗi chế độ có đúng một cột giá trị, như CHECK của 0003.
fn bound(span: &Value, side: &str) -> Result<(), AppError> {
    let mode_field = format!("{side}_mode");
    let mode = span[&mode_field].as_str().ok_or_else(|| bad(&mode_field))?;
    if !matches!(mode, "chapter" | "scene" | "world" | "unknown" | "ongoing")
        || (side == "start" && mode == "ongoing")
    {
        return Err(bad(&mode_field));
    }
    for (name, suffix) in [("chapter", "_id"), ("scene", "_id"), ("world", "_min")] {
        let field = format!("{side}_{name}{suffix}");
        let value = span.get(&field).ok_or_else(|| bad(&field))?;
        let valid = if mode != name {
            value.is_null()
        } else if name == "world" {
            value.as_f64().is_some_and(f64::is_finite)
        } else {
            id(span, &field).is_ok()
        };
        if !valid {
            return Err(bad(&field));
        }
    }
    Ok(())
}

/// Đầu ở trong gói nằm ở trường chính; ở ngoài thì trường chính trống và có trạng thái.
pub(super) fn endpoint(row: &Value, end: &End, optional: bool) -> Result<(), AppError> {
    let inside = row.get(end.id).ok_or_else(|| bad(end.id))?;
    let outside = row.get(end.outside).ok_or_else(|| bad(end.outside))?;
    let state = row.get(end.state).ok_or_else(|| bad(end.state))?;
    let valid = if outside.is_null() {
        state.is_null() && (id(row, end.id).is_ok() || (optional && inside.is_null()))
    } else {
        inside.is_null() && id(row, end.outside).is_ok() && (state == OUTSIDE || state == PURGED)
    };
    if valid { Ok(()) } else { Err(bad(end.id)) }
}

pub(super) fn validate(record: &Value) -> Result<(), AppError> {
    if record["codec_version"] != 1 {
        return Err(bad("codec_version"));
    }
    columns(record, &["id"])?;
    if record["kind"] == HOLDER_KIND {
        return progress_wire::validate(record);
    }
    columns(record, &["owner_scope_id", "updated_utc_ms"])?;
    if record["kind"] != RELATION_KIND {
        if record["kind"] == TYPE_KIND {
            columns(record, &TYPE_COLUMNS)?;
        } else {
            progress_wire::validate(record)?;
        }
        // Loại, hệ, cây và chủ của nó trong sổ luôn cùng phạm vi.
        return if id(record, "owner_scope_id")? == id(record, "scope_id")? {
            Ok(())
        } else {
            Err(bad("owner_scope_id"))
        };
    }
    for field in RELATION_COLUMNS {
        match field {
            "source_id" | "target_id" => {}
            // Trống nghĩa là theo loại.
            "important" if record.get(field).is_some_and(Value::is_null) => {}
            _ => columns(record, &[field])?,
        }
    }
    for end in &ENDS {
        endpoint(record, end, false)?;
    }
    let mut seen = BTreeSet::new();
    for span in items(record, "spans")? {
        columns(span, &["span_id", "note"])?;
        bound(span, "start")?;
        bound(span, "end")?;
        if let Some(before) = span.get(BEFORE_STORY) {
            let open = span["start_mode"] == "unknown" && span["end_mode"] == "unknown";
            if !(before == 0 || (before == 1 && open)) {
                return Err(bad(BEFORE_STORY));
            }
        }
        // Mã lạ là của bản app mới hơn: nhận và giữ, đọc như chấm dứt.
        if let Some(reason) = span.get(END_REASON) {
            let text = reason.as_str().is_some_and(|code| !code.is_empty());
            if !text || span["end_mode"] == "ongoing" {
                return Err(bad(END_REASON));
            }
        }
        if !seen.insert(id(span, "span_id")?) {
            return Err(bad("span_id"));
        }
    }
    let mut operations = BTreeSet::new();
    for change in items(record, "type_changes")? {
        columns(change, &CHANGE_COLUMNS)?;
        if !operations.insert(id(change, "op_id")?) {
            return Err(bad("op_id"));
        }
    }
    Ok(())
}
