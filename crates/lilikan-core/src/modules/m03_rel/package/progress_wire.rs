//! Dạng trao đổi của hệ cấp bậc, cây kỹ năng và danh sách của một người (P-M96).
//! Mã bậc, mã kỹ năng là chữ, chỉ có nghĩa trong một hệ hay một cây.

use super::{wire::columns, *};

pub(super) const SYSTEM_COLUMNS: [&str; 5] = [
    "scope_id",
    "name",
    "applies_to",
    "context_names",
    "created_utc_ms",
];
pub(super) const RANK_COLUMNS: [&str; 6] = [
    "rank_id",
    "parent_rank_id",
    "name",
    "name_pattern",
    "sub_spec",
    "sort",
];
pub(super) const TREE_COLUMNS: [&str; 3] = ["scope_id", "name", "created_utc_ms"];
pub(super) const NODE_COLUMNS: [&str; 7] = [
    "node_id",
    "name",
    "profile_id",
    "profile_kind",
    "is_branch_root",
    "color",
    "sort",
];
pub(super) const PREREQ_COLUMNS: [&str; 3] = ["node_id", "requires_node_id", "mode"];

const START_COLUMNS: [&str; 4] = [
    "from_mode",
    "from_chapter_id",
    "from_scene_id",
    "from_world_min",
];
/// Cờ «chỉ trong Chương này». Gói ghi trước P-G48 không có trường này.
pub(super) const ONLY_HERE: &str = "only_here";
pub(super) const SCENE_FIELD: &str = START_COLUMNS[2];

/// Một danh sách của người giữ: lần giữ bậc hoặc lần học.
pub(super) struct List {
    /// Tên trường trong bản ghi.
    pub name: &'static str,
    pub table: &'static str,
    pub key: &'static str,
    pub holder: &'static str,
    pub holder_kind: &'static str,
    /// Cột trỏ tới hệ hoặc cây, và loại của nó trong sổ.
    pub owner: &'static str,
    pub owner_kind: &'static str,
    pub owner_table: &'static str,
    /// Bậc hoặc kỹ năng trong hệ, cây đó.
    pub part: &'static str,
    pub part_table: &'static str,
    pub columns: [&'static str; 10],
}
pub(super) const LISTS: [List; 2] = [
    List {
        name: "holdings",
        table: "rel_rank_holdings",
        key: "holding_id",
        holder: "holder_id",
        holder_kind: "holder_kind",
        owner: "system_id",
        owner_kind: SYSTEM_KIND,
        owner_table: "rel_rank_systems",
        part: "rank_id",
        part_table: "rel_ranks",
        columns: [
            "holding_id",
            "context_id",
            "system_id",
            "rank_id",
            "sub_no",
            START_COLUMNS[0],
            START_COLUMNS[1],
            START_COLUMNS[2],
            START_COLUMNS[3],
            ONLY_HERE,
        ],
    },
    List {
        name: "learned",
        table: "rel_skill_learned",
        key: "learn_id",
        holder: "learner_id",
        holder_kind: "learner_kind",
        owner: "tree_id",
        owner_kind: TREE_KIND,
        owner_table: "rel_skill_trees",
        part: "node_id",
        part_table: "rel_skill_nodes",
        columns: [
            "learn_id",
            "context_id",
            "tree_id",
            "node_id",
            "lost",
            START_COLUMNS[0],
            START_COLUMNS[1],
            START_COLUMNS[2],
            START_COLUMNS[3],
            ONLY_HERE,
        ],
    },
];

pub(super) fn targets(kind: &str) -> &'static [(&'static str, &'static str)] {
    match kind {
        SYSTEM_KIND => &[("owner_scope_id", "scope"), ("scope_id", "scope")],
        TREE_KIND => &[
            ("owner_scope_id", "scope"),
            ("scope_id", "scope"),
            ("nodes[].profile_id", PROFILE_KIND),
        ],
        _ => &[
            ("holder_id", PROFILE_KIND),
            ("holdings[].context_id", "context"),
            ("holdings[].system_id", SYSTEM_KIND),
            ("holdings[].from_chapter_id", "chapter"),
            ("holdings[].from_scene_id", SCENE_KIND),
            ("learned[].context_id", "context"),
            ("learned[].tree_id", TREE_KIND),
            ("learned[].from_chapter_id", "chapter"),
            ("learned[].from_scene_id", SCENE_KIND),
        ],
    }
}

pub(super) fn text<'a>(row: &'a Value, field: &str) -> Result<&'a str, AppError> {
    row[field].as_str().ok_or_else(|| bad(field))
}

/// Bậc xếp cha trước con để khóa ngoại nhận từng hàng. Cha thiếu hoặc vòng thì báo lỗi.
pub(super) fn parents_first(ranks: &[Value]) -> Result<Vec<&Value>, AppError> {
    let mut waiting: Vec<&Value> = ranks.iter().collect();
    let mut placed = BTreeSet::new();
    let mut ordered = Vec::with_capacity(ranks.len());
    while !waiting.is_empty() {
        let before = waiting.len();
        waiting.retain(|rank| {
            let ready = rank["parent_rank_id"]
                .as_str()
                .is_none_or(|parent| placed.contains(parent));
            if ready {
                placed.extend(rank["rank_id"].as_str());
                ordered.push(*rank);
            }
            !ready
        });
        if waiting.len() == before {
            return Err(bad("parent_rank_id"));
        }
    }
    Ok(ordered)
}

fn unique_parts<'a>(rows: &'a [Value], field: &str) -> Result<BTreeSet<&'a str>, AppError> {
    let mut seen = BTreeSet::new();
    for row in rows {
        if !seen.insert(text(row, field)?) {
            return Err(bad(field));
        }
    }
    Ok(seen)
}

fn validate_system(record: &Value) -> Result<(), AppError> {
    columns(record, &SYSTEM_COLUMNS)?;
    let ranks = items(record, "ranks")?;
    for rank in ranks {
        for field in RANK_COLUMNS {
            // Bậc chỉ có mẫu tên thì tên trống.
            let by_pattern = field == "name" && rank["name_pattern"].is_string();
            if !(by_pattern && rank.get(field).is_some_and(Value::is_null)) {
                columns(rank, &[field])?;
            }
        }
    }
    unique_parts(ranks, "rank_id")?;
    parents_first(ranks).map(drop)
}

fn validate_tree(record: &Value) -> Result<(), AppError> {
    columns(record, &TREE_COLUMNS)?;
    let nodes = items(record, "nodes")?;
    for node in nodes {
        for field in NODE_COLUMNS {
            if field != "profile_id" {
                columns(node, &[field])?;
            }
        }
        wire::endpoint(node, &wire::NODE_PROFILE, true)?;
        let linked = !node["profile_id"].is_null() || !node["outside_profile_id"].is_null();
        if linked == node["profile_kind"].is_null() {
            return Err(bad("profile_kind"));
        }
    }
    let known = unique_parts(nodes, "node_id")?;
    let mut pairs = BTreeSet::new();
    for prereq in items(record, "prereqs")? {
        columns(prereq, &PREREQ_COLUMNS)?;
        let pair = (text(prereq, "node_id")?, text(prereq, "requires_node_id")?);
        if !known.contains(pair.0) || !known.contains(pair.1) || !pairs.insert(pair) {
            return Err(bad("requires_node_id"));
        }
    }
    Ok(())
}

// Mỗi chế độ có đúng một cột giá trị, như CHECK của 0005 và 0006.
fn start(row: &Value) -> Result<(), AppError> {
    let mode = text(row, "from_mode")?;
    if !matches!(mode, "chapter" | "scene" | "world" | "unknown") {
        return Err(bad("from_mode"));
    }
    for (name, field) in [
        ("chapter", START_COLUMNS[1]),
        ("scene", START_COLUMNS[2]),
        ("world", START_COLUMNS[3]),
    ] {
        let value = row.get(field).ok_or_else(|| bad(field))?;
        let valid = if mode != name {
            value.is_null()
        } else if name == "world" {
            value.as_f64().is_some_and(f64::is_finite)
        } else {
            id(row, field).is_ok()
        };
        if !valid {
            return Err(bad(field));
        }
    }
    Ok(())
}

// Như CHECK của 0008: thiếu nghĩa là 0, và chỉ mốc Chương mới được bật.
fn only_here(row: &Value) -> Result<(), AppError> {
    match row.get(ONLY_HERE) {
        None => Ok(()),
        Some(flag) if flag == 0 => Ok(()),
        Some(flag) if flag == 1 && row[START_COLUMNS[0]] == "chapter" => Ok(()),
        Some(_) => Err(bad(ONLY_HERE)),
    }
}

// Không so ID bản ghi với người giữ: phép kiểm chạy cả sau khi N1 cấp hai ID khác nhau.
fn validate_holder(record: &Value) -> Result<(), AppError> {
    id(record, "holder_id")?;
    let mut seen = BTreeSet::new();
    for list in &LISTS {
        for row in items(record, list.name)? {
            for field in list.columns {
                match field {
                    // Trống nghĩa là rời hệ.
                    "rank_id" if row.get(field).is_some_and(Value::is_null) => {}
                    _ if START_COLUMNS.contains(&field) => {}
                    ONLY_HERE => {}
                    _ => columns(row, &[field])?,
                }
            }
            start(row)?;
            only_here(row)?;
            if !seen.insert((list.key, id(row, list.key)?)) {
                return Err(bad(list.key));
            }
        }
    }
    Ok(())
}

/// Kiểm phần riêng của từng loại; `wire::validate` đã kiểm phần chung.
pub(super) fn validate(record: &Value) -> Result<(), AppError> {
    match record["kind"].as_str() {
        Some(SYSTEM_KIND) => validate_system(record),
        Some(TREE_KIND) => validate_tree(record),
        Some(HOLDER_KIND) => validate_holder(record),
        _ => Err(bad("kind")),
    }
}

/// Mã các bậc (`ranks`) hoặc kỹ năng (`nodes`) mà bản ghi nêu.
pub(super) fn part_ids<'a>(record: &'a Value, name: &str) -> Result<BTreeSet<&'a str>, AppError> {
    let field = if name == "ranks" {
        "rank_id"
    } else {
        "node_id"
    };
    unique_parts(items(record, name)?, field)
}
