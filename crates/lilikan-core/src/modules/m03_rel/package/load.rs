//! Nạp, thay tại chỗ và so bản ghi trong giao dịch của N1.

use super::{wire::*, *};
use crate::foundation::n1_vault::object_registry::create_object;
use rusqlite::{params, params_from_iter, types::Value as Sql};

pub(super) fn sql_value(record: &Value, field: &str) -> Result<Sql, AppError> {
    let value = &record[field];
    Ok(match value {
        Value::Null => Sql::Null,
        Value::Number(number) => match number.as_i64() {
            Some(n) if !field.ends_with("_world_min") => Sql::Integer(n),
            _ => Sql::Real(number.as_f64().ok_or_else(|| bad(field))?),
        },
        _ if is_uuid_field(field) => Sql::Blob(id(record, field)?.as_bytes().to_vec()),
        _ => Sql::Text(value.as_str().ok_or_else(|| bad(field))?.to_owned()),
    })
}

pub(super) fn insert(
    tx: &Transaction<'_>,
    table: &str,
    keys: &[(&str, Uuid)],
    fields: &[&str],
    record: &Value,
) -> Result<(), AppError> {
    let names: Vec<_> = keys
        .iter()
        .map(|(name, _)| *name)
        .chain(fields.iter().copied())
        .collect();
    let values = keys
        .iter()
        .map(|(_, key)| Ok(Sql::Blob(key.as_bytes().to_vec())))
        .chain(fields.iter().map(|field| sql_value(record, field)))
        .collect::<Result<Vec<_>, AppError>>()?;
    let sql = format!(
        "INSERT INTO {table}({}) VALUES({})",
        names.join(","),
        vec!["?"; names.len()].join(",")
    );
    tx.prepare_cached(&sql)?.execute(params_from_iter(values))?;
    Ok(())
}

// Hàng cha đang được trỏ tới nên chỉ sửa tại chỗ. Phạm vi và ngữ cảnh là danh tính, không đổi.
pub(super) fn update(
    tx: &Transaction<'_>,
    table: &str,
    keys: [(&str, Uuid); 2],
    fields: &[&str],
    record: &Value,
) -> Result<(), AppError> {
    let fields: Vec<_> = fields.iter().filter(|name| **name != keys[1].0).collect();
    let mut values = fields
        .iter()
        .map(|field| sql_value(record, field))
        .collect::<Result<Vec<_>, _>>()?;
    values.extend(keys.map(|(_, key)| Sql::Blob(key.as_bytes().to_vec())));
    let sets: Vec<_> = fields.iter().map(|name| format!("{name}=?")).collect();
    let sql = format!(
        "UPDATE {table} SET {} WHERE {}=? AND {}=?",
        sets.join(","),
        keys[0].0,
        keys[1].0
    );
    if tx.prepare_cached(&sql)?.execute(params_from_iter(values))? != 1 {
        return Err(AppError::new("db.integrity").with_detail(format!("Missing row in {table}")));
    }
    Ok(())
}

fn clear(tx: &Transaction<'_>, table: &str, keys: [(&str, Uuid); 2]) -> Result<(), AppError> {
    let [(first, _), (second, _)] = keys;
    tx.prepare_cached(&format!(
        "DELETE FROM {table} WHERE {first}=?1 AND {second}=?2"
    ))?
    .execute(keys.map(|(_, key)| key.into_bytes()))?;
    Ok(())
}

pub(super) fn register(tx: &Transaction<'_>, record: &Value, kind: &str) -> Result<(), AppError> {
    let object = id(record, "id")?;
    let scope = id(record, "owner_scope_id")?;
    let same = tx
        .query_row(
            "SELECT kind=?2 AND owner_scope_id IS ?3 FROM objects WHERE object_id=?1",
            params![object.as_bytes(), kind, scope.as_bytes()],
            |row| row.get::<_, bool>(0),
        )
        .optional()?;
    match same {
        Some(true) => Ok(()),
        Some(false) => {
            Err(AppError::new("db.integrity").with_detail("Relation object ledger mismatch"))
        }
        None => create_object(
            tx,
            object,
            kind,
            Some(scope),
            record["created_utc_ms"]
                .as_i64()
                .ok_or_else(|| bad("created_utc_ms"))?,
        ),
    }
}

// Hai máy tự gieo cùng loại mẫu với ID khác nhau (Bất biến 6).
fn code_taken(db: &Connection, record: &Value) -> Result<bool, AppError> {
    Ok(db
        .prepare_cached(
            "SELECT 1 FROM rel_types WHERE scope_id=?1 AND builtin_code=?2 AND type_id<>?3",
        )?
        .exists(params![
            id(record, "scope_id")?.as_bytes(),
            record["builtin_code"].as_str(),
            id(record, "id")?.as_bytes()
        ])?)
}

// Dấu loại mẫu là của từng máy (Bất biến 6).
const BUILTIN_COLUMNS: [&str; 2] = ["builtin", "builtin_code"];

fn demote(record: &mut Value) {
    record["builtin"] = json!(0);
    record["builtin_code"] = Value::Null;
}

/// Đầu ngoài gói về lại trường chính, như hàng trong kho.
pub(super) fn rejoin(row: &mut Value, end: &End) {
    if !row[end.outside].is_null() {
        row[end.id] = row[end.outside].take();
        row[end.state] = Value::Null;
    }
}

/// Đưa về dạng của `capture::read_*`: hai đầu ở trường chính, chỉ giữ nhật ký mà loại cũ
/// còn được đúng lượt đó giữ trong kho này. Phép đổi ID khoảng chỉ áp cho quan hệ được chép.
fn expected(
    db: &Connection,
    record: &Value,
    context: Option<&ImportLoadContext>,
) -> Result<Value, AppError> {
    let mut row = record.clone();
    if row["kind"] != RELATION_KIND {
        progress::expected(&mut row, context)?;
        return Ok(row);
    }
    for end in &ENDS {
        rejoin(&mut row, end);
    }
    let relation = id(&row, "id")?;
    for span in row["spans"].as_array_mut().into_iter().flatten() {
        if span.get(BEFORE_STORY).is_none() {
            span[BEFORE_STORY] = json!(0);
        }
    }
    if context.is_some_and(|ctx| ctx.copy_origin(relation).is_some())
        && let Some(spans) = row["spans"].as_array_mut()
    {
        for span in spans {
            span["span_id"] = json!(copied_span(relation, id(span, "span_id")?));
        }
    }
    let mut held = db.prepare_cached(
        "SELECT 1 FROM objects WHERE object_id=?1 AND lifecycle='archived' AND archive_op_id=?2",
    )?;
    let mut changes = Vec::new();
    for change in items(&row, "type_changes")? {
        if held.exists(params![
            id(change, "from_type_id")?.as_bytes(),
            id(change, "op_id")?.as_bytes()
        ])? {
            changes.push(change.clone());
        }
    }
    changes.sort_by_key(|change| change["op_id"].as_str().map(str::to_owned));
    row["type_changes"] = Value::Array(changes);
    Ok(row)
}

fn write_type(
    tx: &Transaction<'_>,
    record: &Value,
    replace: bool,
    importing: bool,
) -> Result<(), AppError> {
    let key = id(record, "id")?;
    if replace {
        // Giữ dấu loại mẫu của máy, vì gói đi một vòng qua máy khác về đã mất mã.
        let fields: Vec<_> = TYPE_COLUMNS
            .into_iter()
            .filter(|name| !BUILTIN_COLUMNS.contains(name))
            .collect();
        return update(
            tx,
            "rel_types",
            [("type_id", key), ("scope_id", id(record, "scope_id")?)],
            &fields,
            record,
        );
    }
    let mut row = record.clone();
    if importing && code_taken(tx, &row)? {
        demote(&mut row);
    }
    register(tx, &row, TYPE_KIND)?;
    insert(tx, "rel_types", &[("type_id", key)], &TYPE_COLUMNS, &row)
}

// Khoảng ở cảnh để lại cho `write_scene_spans`.
fn write_relation(tx: &Transaction<'_>, row: &Value, replace: bool) -> Result<(), AppError> {
    let relation = id(row, "id")?;
    let context = id(row, "context_id")?;
    if !tx
        .prepare_cached("SELECT 1 FROM contexts WHERE context_id=?1 AND scope_id=?2")?
        .exists(params![
            context.as_bytes(),
            id(row, "owner_scope_id")?.as_bytes()
        ])?
    {
        return Err(bad("context_id"));
    }
    let keys = [("relation_id", relation), ("context_id", context)];
    if replace {
        update(tx, "rel_relations", keys, &RELATION_COLUMNS, row)?;
        for table in ["rel_spans", "rel_type_changes"] {
            clear(tx, table, keys)?;
        }
    } else {
        register(tx, row, RELATION_KIND)?;
        insert(tx, "rel_relations", &keys[..1], &RELATION_COLUMNS, row)?;
    }
    for span in items(row, "spans")?.iter().filter(|span| !at_scene(span)) {
        insert(tx, "rel_spans", &keys, &SPAN_COLUMNS, span)?;
    }
    for change in items(row, "type_changes")? {
        insert(tx, "rel_type_changes", &keys, &CHANGE_COLUMNS, change)?;
    }
    Ok(())
}

/// Ghi loại trước quan hệ. `context` chỉ có ở đường nhập, là nơi duy nhất được hạ mã loại mẫu:
/// phục hồi vào kho trống mà trùng mã là gói hỏng và chỉ mục duy nhất từ chối.
pub(super) fn write(
    tx: &Transaction<'_>,
    records: &[Value],
    replacements: &BTreeSet<Uuid>,
    context: Option<&ImportLoadContext>,
) -> Result<(), AppError> {
    for record in records {
        validate(record)?;
    }
    for kind in [TYPE_KIND, RELATION_KIND] {
        for record in records.iter().filter(|record| record["kind"] == kind) {
            let replace = replacements.contains(&id(record, "id")?);
            if kind == TYPE_KIND {
                write_type(tx, record, replace, context.is_some())?;
            } else {
                write_relation(tx, &expected(tx, record, context)?, replace)?;
            }
        }
    }
    progress::write(tx, records, replacements, context)
}

/// Thêm khoảng ở cảnh còn thiếu, đúng chỗ của nó trong gói, và trả số khoảng đã thêm. Khoảng
/// đang có trong kho giữ nguyên, vì tác giả có thể đã sửa quan hệ khi lượt nhập trước bị ngắt.
pub(super) fn write_scene_spans(
    tx: &Transaction<'_>,
    records: &[Value],
    context: Option<&ImportLoadContext>,
) -> Result<usize, AppError> {
    let mut added = 0;
    for record in records.iter().filter(|row| row["kind"] == RELATION_KIND) {
        if !items(record, "spans")?.iter().any(at_scene) {
            continue;
        }
        let relation = id(record, "id")?;
        // Quan hệ nhận ở lượt trước có thể đã bị xóa vĩnh viễn trước khi chạy tiếp.
        let Some(stored) = capture::read_relation(tx, relation)? else {
            continue;
        };
        let row = expected(tx, record, context)?;
        let mut present = items(&stored, "spans")?.to_vec();
        let mut spans = Vec::new();
        let mut missing = 0;
        for span in items(&row, "spans")? {
            if let Some(at) = present
                .iter()
                .position(|old| old["span_id"] == span["span_id"])
            {
                spans.push(present.remove(at));
            } else if at_scene(span) {
                spans.push(span.clone());
                missing += 1;
            }
        }
        if missing == 0 {
            continue;
        }
        spans.append(&mut present);
        // Thứ tự khoảng là thứ tự ghi, nên chèn giữa phải ghi lại cả quan hệ.
        let keys = [
            ("relation_id", relation),
            ("context_id", id(&stored, "context_id")?),
        ];
        clear(tx, "rel_spans", keys)?;
        for span in &spans {
            insert(tx, "rel_spans", &keys, &SPAN_COLUMNS, span)?;
        }
        let written = capture::read_relation(tx, relation)?;
        if written.is_none_or(|written| written["spans"] != Value::Array(spans)) {
            return Err(differs(record));
        }
        added += missing;
    }
    Ok(added)
}

pub(super) fn differs(record: &Value) -> AppError {
    AppError::new("io.unreadable")
        .with_detail(format!("Stored relation data differs: {}", record["id"]))
}

fn drop_scene_spans(row: &mut Value) {
    if let Some(spans) = row["spans"].as_array_mut() {
        spans.retain(|span| !at_scene(span));
    }
}

fn read_stored(db: &Connection, row: &Value) -> Result<Option<Value>, AppError> {
    let key = id(row, "id")?;
    match row["kind"].as_str() {
        Some(TYPE_KIND) => capture::read_type(db, key),
        Some(RELATION_KIND) => capture::read_relation(db, key),
        _ => progress::read(db, row),
    }
}

/// `importing` bỏ qua dấu loại mẫu; phục hồi thì so đủ mọi cột.
fn same(mut row: Value, mut stored: Value, importing: bool) -> bool {
    for value in [&mut row, &mut stored] {
        // Giờ sửa nằm ở sổ của N1, không thuộc nội dung quan hệ.
        value["updated_utc_ms"] = Value::Null;
        if importing && value["kind"] == TYPE_KIND {
            demote(value);
        }
    }
    row == stored
}

/// So bản ghi đã ánh xạ với kho, cả khoảng và nhật ký.
pub(super) fn matches(db: &Connection, record: &Value) -> Result<bool, AppError> {
    let row = expected(db, record, None)?;
    Ok(read_stored(db, &row)?.is_some_and(|stored| same(row, stored, true)))
}

/// Ở đường nhập, khoảng ở cảnh chưa nạp nên không so; `write_scene_spans` tự hậu kiểm.
pub(super) fn verify(
    db: &Connection,
    records: &[Value],
    context: Option<&ImportLoadContext>,
) -> Result<(), AppError> {
    for record in records {
        let mut row = expected(db, record, context)?;
        let mut stored = read_stored(db, &row)?.ok_or_else(|| differs(record))?;
        if context.is_some() {
            drop_scene_spans(&mut row);
            drop_scene_spans(&mut stored);
            progress::settle(&mut row, &mut stored)?;
        }
        if !same(row, stored, context.is_some()) {
            return Err(differs(record));
        }
    }
    Ok(())
}
