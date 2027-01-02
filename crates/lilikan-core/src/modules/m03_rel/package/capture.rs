//! Đọc hàng của M3 thành bản ghi trao đổi, trên chính kết nối của N1.

use super::{wire::*, *};
use crate::foundation::n1_vault::package::ExternalEndpoint;
use rusqlite::{Params, types::ValueRef};

const TABLES: [&str; 11] = [
    "rel_types",
    "rel_relations",
    "rel_spans",
    "rel_type_changes",
    "rel_rank_systems",
    "rel_ranks",
    "rel_rank_holdings",
    "rel_skill_trees",
    "rel_skill_nodes",
    "rel_skill_prereqs",
    "rel_skill_learned",
];

pub(super) fn rows(
    db: &Connection,
    sql: &str,
    params: impl Params,
) -> Result<Vec<Value>, AppError> {
    let mut statement = db.prepare_cached(sql)?;
    let names: Vec<String> = statement
        .column_names()
        .into_iter()
        .map(str::to_owned)
        .collect();
    let mut rows = statement.query(params)?;
    let mut result = Vec::new();
    while let Some(row) = rows.next()? {
        let mut value = json!({});
        for (index, name) in names.iter().enumerate() {
            value[name] = match row.get_ref(index)? {
                ValueRef::Null => Value::Null,
                ValueRef::Integer(n) => json!(n),
                ValueRef::Real(n) => json!(n),
                ValueRef::Text(_) => json!(row.get::<_, String>(index)?),
                ValueRef::Blob(bytes) => json!(Uuid::from_slice(bytes).map_err(|_| bad(name))?),
            };
        }
        result.push(value);
    }
    Ok(result)
}

/// Đọc một loại. Không có thì trả `None`.
pub(super) fn read_type(db: &Connection, type_id: Uuid) -> Result<Option<Value>, AppError> {
    let columns = TYPE_COLUMNS.join(",");
    let mut found = rows(
        db,
        &format!(
            "SELECT 'rel_type' AS kind,1 AS codec_version,type_id AS id,scope_id AS owner_scope_id,
             updated_utc_ms,{} FROM rel_types t JOIN objects o ON o.object_id=t.type_id
             WHERE type_id=?1",
            columns.replace("created_utc_ms", "t.created_utc_ms")
        ),
        [type_id.as_bytes()],
    )?;
    Ok(found.pop())
}

/// Đọc một quan hệ với hai đầu nằm ở trường chính. Có hàng ở hơn một ngữ cảnh thì báo lỗi
/// vì gói v1 không có chỗ ghi nhánh phụ.
pub(super) fn read_relation(db: &Connection, relation: Uuid) -> Result<Option<Value>, AppError> {
    let columns = RELATION_COLUMNS.map(|name| format!("r.{name}")).join(",");
    let mut found = rows(
        db,
        &format!(
            "SELECT 'rel_relation' AS kind,1 AS codec_version,r.relation_id AS id,
             c.scope_id AS owner_scope_id,o.updated_utc_ms,{columns},
             NULL AS outside_source_id,NULL AS outside_source_state,
             NULL AS outside_target_id,NULL AS outside_target_state
             FROM rel_relations r JOIN contexts c USING(context_id)
             JOIN objects o ON o.object_id=r.relation_id WHERE r.relation_id=?1"
        ),
        [relation.as_bytes()],
    )?;
    if found.len() > 1 {
        return Err(bad("context_id"));
    }
    let Some(mut record) = found.pop() else {
        return Ok(None);
    };
    record["spans"] = json!(rows(
        db,
        &format!(
            "SELECT {} FROM rel_spans WHERE relation_id=?1 ORDER BY rowid",
            SPAN_COLUMNS.join(",")
        ),
        [relation.as_bytes()],
    )?);
    for span in record["spans"].as_array_mut().into_iter().flatten() {
        if span[END_REASON].is_null()
            && let Some(span) = span.as_object_mut()
        {
            span.remove(END_REASON);
        }
    }
    // Chỉ nhật ký của lượt đang giữ loại cũ mới còn dùng khi khôi phục (Bất biến 3).
    record["type_changes"] = json!(rows(
        db,
        &format!(
            "SELECT {} FROM rel_type_changes JOIN objects ON object_id=from_type_id
             WHERE relation_id=?1 AND lifecycle='archived' AND archive_op_id=op_id ORDER BY op_id",
            CHANGE_COLUMNS.join(",")
        ),
        [relation.as_bytes()],
    )?);
    Ok(Some(record))
}

// Bảng chưa mang chưa có hợp đồng phạm vi, nên kiểm cả kho kể cả khi chọn một Truyện.
fn check_tables(db: &Connection) -> Result<(), AppError> {
    let mut statement = db.prepare(
        "SELECT name FROM sqlite_schema WHERE type='table' AND name GLOB 'rel_*' ORDER BY name",
    )?;
    for name in statement.query_map([], |row| row.get::<_, String>(0))? {
        let name = name?;
        if TABLES.contains(&name.as_str()) {
            continue;
        }
        let quoted = name.replace('"', "\"\"");
        if db
            .prepare(&format!("SELECT 1 FROM \"{quoted}\" LIMIT 1"))?
            .exists([])?
        {
            return Err(unsupported(name));
        }
    }
    Ok(())
}

/// Dời đầu không có trong gói sang trường riêng và khai nó cho N1.
pub(super) fn outside(
    db: &Connection,
    selection: &PackageSelection,
    row: &mut Value,
    end: &End,
    endpoints: &mut BTreeSet<ExternalEndpoint>,
) -> Result<(), AppError> {
    if row[end.kind] != PROFILE_KIND {
        return Err(bad(end.kind));
    }
    let profile = id(row, end.id)?;
    if selection.contains_object(profile) {
        return Ok(());
    }
    let (purged, library): (bool, bool) = db
        .prepare_cached(
            "SELECT lifecycle='purged_stub',coalesce(scope_kind='library',0) FROM objects
             LEFT JOIN scopes ON owner_scope_id=scope_id WHERE object_id=?1",
        )?
        .query_row([profile.as_bytes()], |row| Ok((row.get(0)?, row.get(1)?)))?;
    // N1 chọn hồ sơ Thư viện qua tham chiếu Dùng chung trước khi chạy codec.
    if end.shared && library && !purged {
        return Err(bad("scope_shared_refs"));
    }
    row[end.outside] = row[end.id].take();
    row[end.state] = json!(if purged { PURGED } else { OUTSIDE });
    endpoints.insert(ExternalEndpoint {
        id: profile,
        kind: PROFILE_KIND.to_owned(),
        reason: if purged {
            "Endpoint has been purged"
        } else {
            "Endpoint is outside the selected scope"
        }
        .to_owned(),
    });
    Ok(())
}

pub(super) fn collect(
    db: &Connection,
    selection: &PackageSelection,
) -> Result<ModuleRecords, AppError> {
    check_tables(db)?;
    let mut result = ModuleRecords::default();
    for row in rows(
        db,
        "SELECT type_id,scope_id FROM rel_types ORDER BY type_id",
        [],
    )? {
        if selection.contains_scope(id(&row, "scope_id")?) {
            result.records.extend(read_type(db, id(&row, "type_id")?)?);
        }
    }
    let relations = rows(
        db,
        "SELECT DISTINCT relation_id,scope_id,proposition_id IS NOT NULL AS linked
         FROM rel_relations JOIN contexts USING(context_id) ORDER BY relation_id",
        [],
    )?;
    let mut endpoints = BTreeSet::new();
    for row in relations {
        if !selection.contains_scope(id(&row, "scope_id")?) {
            continue;
        }
        if row["linked"] == 1 {
            return Err(unsupported("rel_relations.proposition_id".to_owned()));
        }
        if let Some(mut record) = read_relation(db, id(&row, "relation_id")?)? {
            for end in &ENDS {
                outside(db, selection, &mut record, end, &mut endpoints)?;
            }
            result.records.push(record);
        }
    }
    progress::collect(db, selection, &mut result.records, &mut endpoints)?;
    result.external_endpoints.extend(endpoints);
    Ok(result)
}
