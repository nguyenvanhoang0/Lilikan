//! Chuyển các phép chiếu SQL cố định của N1 sang bản ghi trao đổi.

use std::collections::BTreeSet;

use rusqlite::{Connection, types::ValueRef};
use serde_json::{Map, Value, json};
use uuid::Uuid;

use crate::common::error::AppError;

pub(super) fn ids(
    conn: &Connection,
    select: &str,
    keys: &BTreeSet<Uuid>,
) -> Result<BTreeSet<Uuid>, AppError> {
    let mut statement = conn.prepare(&format!(
        "WITH ids AS (SELECT unhex(value) AS id FROM json_each(?1)) {select}"
    ))?;
    let rows = statement.query_map([uuid_list(keys)], |row| row.get::<_, [u8; 16]>(0))?;
    Ok(rows
        .map(|row| row.map(Uuid::from_bytes))
        .collect::<Result<_, _>>()?)
}

pub(super) fn records(
    conn: &Connection,
    kind: &str,
    select: &str,
    keys: &str,
) -> Result<Vec<Value>, AppError> {
    records_in(conn, kind, select, keys, "[]")
}

pub(super) fn records_in(
    conn: &Connection,
    kind: &str,
    select: &str,
    keys: &str,
    scope_ids: &str,
) -> Result<Vec<Value>, AppError> {
    let mut statement = conn.prepare(&format!(
        "WITH ids AS (SELECT unhex(value) AS id FROM json_each(?1)),
              visible AS (SELECT context_id FROM contexts WHERE scope_id IN
                          (SELECT unhex(value) FROM json_each(?2))) {select}"
    ))?;
    let columns: Vec<_> = statement
        .column_names()
        .iter()
        .map(|name| (*name).to_owned())
        .collect();
    let mut rows = statement.query([keys, scope_ids])?;
    let mut records = Vec::new();
    while let Some(row) = rows.next()? {
        let mut record = Map::new();
        record.insert("kind".to_owned(), json!(kind));
        record.insert("codec_version".to_owned(), json!(1));
        for (index, name) in columns.iter().enumerate() {
            let value = match row.get_ref(index)? {
                ValueRef::Null | ValueRef::Blob([]) => Value::Null,
                ValueRef::Integer(number) => json!(number),
                ValueRef::Real(number) => json!(number),
                ValueRef::Text(_) => {
                    let text: String = row.get(index)?;
                    if matches!(
                        name.as_str(),
                        "value"
                            | "kit"
                            | "style"
                            | "allowed_values"
                            | "condition"
                            | "effects"
                            | "last_check"
                    ) {
                        serde_json::from_str(&text).map_err(|error| {
                            AppError::new("db.integrity").with_detail(error.to_string())
                        })?
                    } else {
                        Value::String(text)
                    }
                }
                ValueRef::Blob(raw) => json!(Uuid::from_slice(raw).map_err(|error| {
                    AppError::new("db.integrity").with_detail(error.to_string())
                })?),
            };
            record.insert(name.clone(), value);
        }
        records.push(Value::Object(record));
    }
    Ok(records)
}

pub(super) fn uuid_list(values: &BTreeSet<Uuid>) -> String {
    // Danh sách ID nhị phân đi qua một tham số, tránh giới hạn số biến SQL.
    Value::Array(
        values
            .iter()
            .map(|id| Value::String(id.simple().to_string()))
            .collect(),
    )
    .to_string()
}

pub(super) fn encode<T: serde::Serialize>(values: &T) -> Result<String, AppError> {
    serde_json::to_string(values)
        .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))
}
