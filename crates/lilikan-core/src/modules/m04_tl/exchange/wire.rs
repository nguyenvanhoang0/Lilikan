//! Danh sách cột cố định dùng chung khi chụp, kiểm và nạp. Không dùng tên cột từ gói.
use super::*;
pub(super) struct Shape {
    pub kind: &'static str,
    pub table: &'static str,
    pub key: &'static str,
    pub columns: &'static [&'static str],
}
pub(super) const PART: Shape = Shape {
    kind: "part",
    table: "tl_scene_parts",
    key: "scene_part_id",
    columns: &[
        "part_order",
        "description",
        "outline_anchor_id",
        "outline_binding_no",
        "prose_anchor_id",
        "prose_binding_no",
    ],
};
pub(super) const ISSUE: Shape = Shape {
    kind: "issue",
    table: "tl_anchor_issues",
    key: "issue_id",
    columns: &[
        "scene_part_id",
        "anchor_role",
        "original_anchor_id",
        "original_binding_no",
        "issue_code",
        "resolution_code",
        "created_utc_ms",
        "resolved_utc_ms",
    ],
};
pub(super) const MENTION: Shape = Shape {
    kind: "mention",
    table: "tl_mentions",
    key: "mention_id",
    columns: &[
        "subject_id",
        "subject_kind",
        "mention_code",
        "scene_part_id",
        "anchor_id",
        "binding_no",
        "confirm_code",
    ],
};
// Thứ tự này cũng là thứ tự ghi khóa ngoại. Thành viên luôn sau cả Arc và cảnh.
pub(super) const RECORDS: &[Shape] = &[
    Shape {
        kind: "tl_timeline",
        table: "tl_timelines",
        key: "timeline_id",
        columns: &["timeline_kind", "name"],
    },
    Shape {
        kind: "tl_scene_type",
        table: "tl_scene_types",
        key: "type_code",
        columns: &["name", "color", "builtin"],
    },
    Shape {
        kind: "tl_lane",
        table: "tl_lanes",
        key: "lane_id",
        columns: &["lane_kind", "name", "subject_id", "subject_kind", "sort"],
    },
    Shape {
        kind: "tl_arc",
        table: "tl_arcs",
        key: "arc_id",
        columns: &["title", "color", "open_mark", "close_mark"],
    },
    Shape {
        kind: "tl_scene",
        table: "tl_scenes",
        key: "scene_id",
        columns: &[
            "timeline_id",
            "title",
            "summary",
            "planning_code",
            "volume_id",
            "type_code",
            "lane_id",
            "plan_sort_key",
            "created_utc_ms",
        ],
    },
    Shape {
        kind: "tl_arc_member",
        table: "tl_arc_members",
        key: "member_id",
        columns: &["arc_id", "scene_id", "chapter_id", "sort"],
    },
    Shape {
        kind: "tl_chapter_mention",
        table: "tl_mentions",
        key: "mention_id",
        columns: &[
            "subject_id",
            "subject_kind",
            "mention_code",
            "chapter_id",
            "anchor_id",
            "binding_no",
            "confirm_code",
        ],
    },
];

pub(super) fn targets(v: &Value) -> &'static [(&'static str, &'static str)] {
    // Các đích có thể vắng hợp lệ dùng trường riêng khi ngoài gói. N1 kiểm chặt mọi lá được khai.
    match v["kind"].as_str() {
        Some("tl_scene") => &[
            ("owner_scope_id", "scope"),
            ("scope_id", "scope"),
            ("context_id", "context"),
            ("timeline_id", "tl_timeline"),
            ("lane_id", "tl_lane"),
            ("volume_id", "volume"),
            ("parts[].outline_anchor_id", "text_anchor"),
            ("parts[].prose_anchor_id", "text_anchor"),
            ("issues[].original_anchor_id", "text_anchor"),
            ("mentions[].anchor_id", "text_anchor"),
            ("parts[].outline_doc_id", "doc"),
            ("parts[].prose_doc_id", "doc"),
            ("issues[].original_doc_id", "doc"),
            ("mentions[].doc_id", "doc"),
            ("mentions[].wiki_id", "wiki_profile"),
            ("mentions[].scene_subject_id", "tl_scene"),
        ],
        Some("tl_scene_type") => &[],
        Some("tl_arc") if owned_arc(v) => &[
            ("owner_scope_id", "scope"),
            ("scope_id", "scope"),
            ("context_id", "context"),
        ],
        Some("tl_arc_member") => &[
            ("context_id", "context"),
            ("arc_id", "tl_arc"),
            ("scene_id", "tl_scene"),
            ("chapter_id", "chapter"),
        ],
        Some("tl_lane" | "tl_chapter_mention")
            if v["subject_kind"] == "wiki_profile" && v["external"].is_null() =>
        {
            &[
                ("context_id", "context"),
                ("subject_id", "wiki_profile"),
                ("chapter_id", "chapter"),
                ("anchor_id", "text_anchor"),
                ("doc_id", "doc"),
            ]
        }
        Some("tl_lane" | "tl_chapter_mention") => &[
            ("context_id", "context"),
            ("scene_subject_id", "tl_scene"),
            ("chapter_id", "chapter"),
            ("anchor_id", "text_anchor"),
            ("doc_id", "doc"),
        ],
        _ => &[("context_id", "context")],
    }
}
fn pair(v: &Value, a: &str, b: &str) -> Result<()> {
    if v[a].is_null() != v[b].is_null() {
        return Err(bad(a));
    }
    Ok(())
}
fn check(v: &Value, s: &Shape) -> Result<()> {
    for &k in s.columns {
        if v[k].is_null()
            && matches!(
                k,
                "summary"
                    | "description"
                    | "type_code"
                    | "color"
                    | "timeline_id"
                    | "lane_id"
                    | "volume_id"
                    | "open_mark"
                    | "close_mark"
                    | "anchor_id"
                    | "binding_no"
                    | "prose_anchor_id"
                    | "prose_binding_no"
                    | "outline_anchor_id"
                    | "outline_binding_no"
                    | "resolution_code"
                    | "resolved_utc_ms"
                    | "scene_id"
                    | "chapter_id"
                    | "scene_part_id"
                    | "subject_id"
                    | "subject_kind"
            )
        {
            continue;
        }
        if k.ends_with("_id") {
            id(v, k)?;
        } else if k.ends_with("binding_no")
            || k.ends_with("_ms")
            || matches!(k, "builtin" | "sort" | "part_order")
        {
            number(v, k)?;
        } else {
            text(v, k)?;
        }
    }
    for (k, allowed) in [
        (
            "planning_code",
            &["planned", "drafted", "written", "cut"][..],
        ),
        ("timeline_kind", &["story", "standalone"]),
        ("mention_code", &["present", "mentioned", "pov"]),
        ("confirm_code", &["confirmed", "suggested", "rejected"]),
        ("anchor_role", &["outline", "prose"]),
        ("external", &["outside_package", "purged_stub"]),
    ] {
        if !v[k].is_null() && !allowed.contains(&text(v, k)?) {
            return Err(bad(k));
        }
    }
    for (a, d) in [
        ("outline_anchor_id", "outline_doc_id"),
        ("prose_anchor_id", "prose_doc_id"),
        ("original_anchor_id", "original_doc_id"),
        ("anchor_id", "doc_id"),
    ] {
        pair(v, a, d)?;
        if !v[d].is_null() {
            id(v, d)?;
        }
    }
    match s.table {
        "tl_mentions" | "tl_lanes" => {
            if s.table == "tl_lanes" {
                let kind = text(v, "lane_kind")?;
                if kind.is_empty()
                    || !kind
                        .bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
                {
                    return Err(bad("lane_kind"));
                }
            }
            pair(v, "subject_id", "subject_kind")?;
            if s.table == "tl_mentions" {
                id(v, "subject_id")?;
                pair(v, "anchor_id", "binding_no")?;
                if s.kind == "tl_chapter_mention" {
                    chapter(v)?.ok_or_else(|| bad("chapter_id"))?;
                }
            }
            if !v["external"].is_null() && v["subject_kind"] != "wiki_profile" {
                return Err(bad("external"));
            }
        }
        "tl_scene_parts" => {
            pair(v, "outline_anchor_id", "outline_binding_no")?;
            pair(v, "prose_anchor_id", "prose_binding_no")?;
        }
        "tl_anchor_issues" => {
            id(v, "scene_part_id")?;
        }
        "tl_arc_members" if v["scene_id"].is_null() == chapter(v)?.is_none() => {
            return Err(bad("chapter_id"));
        }
        "tl_scene_types" if !matches!(number(v, "builtin")?, 0 | 1) => return Err(bad("builtin")),
        "tl_arcs" => {
            for k in ["open_mark", "close_mark"] {
                if !v[k].is_null() {
                    serde_json::from_str::<Value>(text(v, k)?).map_err(|_| bad(k))?;
                }
            }
        }
        _ => {}
    }
    Ok(())
}
pub(super) fn validate(v: &Value) -> Result<()> {
    let s = RECORDS
        .iter()
        .find(|s| v["kind"] == s.kind)
        .ok_or_else(|| bad("kind"))?;
    if v["codec_version"] != 1 {
        return Err(bad("codec_version"));
    }
    id(v, "id")?;
    id(v, "scope_id")?;
    if !matches!(text(v, "scope_kind")?, "story" | "library") {
        return Err(bad("scope_kind"));
    }
    if s.kind == "tl_scene_type" {
        text(v, "type_code")?;
    } else {
        id(v, "context_id")?;
    }
    check(v, s)?;
    if owned_arc(v) {
        if id(v, "owner_scope_id")? != id(v, "scope_id")? {
            return Err(bad("owner_scope_id"));
        }
        if !v["created_utc_ms"].is_null() {
            number(v, "created_utc_ms")?;
        }
    }
    if s.kind == "tl_scene" {
        if id(v, "owner_scope_id")? != id(v, "scope_id")? {
            return Err(bad("owner_scope_id"));
        }
        if !v["outside_volume_id"].is_null() {
            id(v, "outside_volume_id")?;
            if !v["volume_id"].is_null() {
                return Err(bad("volume_id"));
            }
        }
        let mut parts = std::collections::BTreeSet::new();
        for (k, shape) in [("parts", PART), ("issues", ISSUE), ("mentions", MENTION)] {
            for item in items(v, k)? {
                id(item, shape.key)?;
                check(item, &shape)?;
                if k == "parts" {
                    if !parts.insert(id(item, "scene_part_id")?) {
                        return Err(bad("scene_part_id"));
                    }
                } else if !item["scene_part_id"].is_null()
                    && !parts.contains(&id(item, "scene_part_id")?)
                {
                    return Err(bad("scene_part_id"));
                }
            }
        }
    }
    Ok(())
}

/// Bản ghi Arc có chủ, tức gói do bản từ P-M49 ghi. Gói cũ thiếu trường này.
pub(super) fn owned_arc(v: &Value) -> bool {
    v["kind"] == ARC_KIND && !v["owner_scope_id"].is_null()
}

pub(super) fn chapter(v: &Value) -> Result<Option<Uuid>> {
    match (v["chapter_id"].is_null(), v["outside_chapter_id"].is_null()) {
        (true, true) => Ok(None),
        (false, true) => id(v, "chapter_id").map(Some),
        (true, false) => id(v, "outside_chapter_id").map(Some),
        _ => Err(bad("chapter_id")),
    }
}

// Dùng chung cho đọc gói, xem trước, dựng kho và nhập để kiểm trên dữ liệu nguồn.
type Binding = (&'static str, &'static str, &'static str, &'static str);
pub(super) fn bindings(v: &Value) -> &'static [Binding] {
    match v["kind"].as_str() {
        Some("tl_scene") => &[
            (
                "parts[]",
                "outline_anchor_id",
                "outline_binding_no",
                "outline_doc_id",
            ),
            (
                "parts[]",
                "prose_anchor_id",
                "prose_binding_no",
                "prose_doc_id",
            ),
            ("mentions[]", "anchor_id", "binding_no", "doc_id"),
            (
                "issues[]",
                "original_anchor_id",
                "original_binding_no",
                "original_doc_id",
            ),
        ],
        Some("tl_chapter_mention") => &[("", "anchor_id", "binding_no", "doc_id")],
        _ => &[],
    }
}
