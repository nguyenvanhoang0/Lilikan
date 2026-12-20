//! Đưa cột trong bản ghi gói vào đúng bảng mà phần sở hữu đã chọn.

use std::collections::BTreeMap;

use rusqlite::{Connection, Transaction, params_from_iter, types::Value as SqlValue};
use serde_json::Value;
use uuid::Uuid;

use crate::common::error::AppError;

pub(in crate::foundation) struct RestoreRows<'a> {
    connection: &'a Connection,
    loading: bool,
    columns: BTreeMap<&'static str, BTreeMap<String, String>>,
}

impl<'a> RestoreRows<'a> {
    pub(in crate::foundation::n1_vault) fn loading(transaction: &'a Transaction<'_>) -> Self {
        Self {
            connection: transaction,
            loading: true,
            columns: BTreeMap::new(),
        }
    }

    pub(super) fn verifying(connection: &'a Connection) -> Self {
        Self {
            connection,
            loading: false,
            columns: BTreeMap::new(),
        }
    }

    pub(in crate::foundation::n1_vault) fn connection(&self) -> &Connection {
        self.connection
    }

    /// Kiểm bản ghi phụ mà không lặp lần nạp dòng vật lý.
    pub(in crate::foundation) fn verify(
        &mut self,
        table: &'static str,
        record: &Value,
        aliases: &[(&str, &str)],
        metadata: &[&str],
    ) -> Result<(), AppError> {
        let loading = std::mem::replace(&mut self.loading, false);
        let result = self.apply(table, record, aliases, metadata);
        self.loading = loading;
        result
    }

    /// Ghi hoặc đọc lại một dòng. Chỉ chấp nhận tên cột trong schema của bảng
    /// do phần sở hữu chọn. Các giá trị từ gói đi qua tham số SQLite.
    pub(in crate::foundation) fn apply(
        &mut self,
        table: &'static str,
        record: &Value,
        aliases: &[(&str, &str)],
        metadata: &[&str],
    ) -> Result<(), AppError> {
        let fields = record
            .as_object()
            .ok_or_else(|| unreadable("Expected an object record"))?;
        let columns = match self.columns.entry(table) {
            std::collections::btree_map::Entry::Occupied(entry) => entry.into_mut(),
            std::collections::btree_map::Entry::Vacant(entry) => {
                let mut statement = self
                    .connection
                    .prepare("SELECT name, type FROM pragma_table_xinfo(?1) WHERE hidden = 0")?;
                let rows = statement.query_map([table], |row| Ok((row.get(0)?, row.get(1)?)))?;
                entry.insert(rows.collect::<Result<_, _>>()?)
            }
        };
        let mut values = BTreeMap::new();
        for (name, value) in fields {
            if matches!(name.as_str(), "kind" | "codec_version")
                || metadata.contains(&name.as_str())
            {
                continue;
            }
            let name = aliases
                .iter()
                .find_map(|(input, output)| (name == input).then_some(*output))
                .unwrap_or(name);
            let (name, sql_type) = columns
                .get_key_value(name)
                .ok_or_else(|| unreadable(format!("Unsupported field {table}.{name}")))?;
            let value = if table == "doc_pins" && name == "reason_ref" && value.is_null() {
                SqlValue::Blob(Vec::new())
            } else {
                sql_value(table, name, sql_type, value)?
            };
            if values.insert(name, value).is_some() {
                return Err(unreadable(format!("Duplicate field {table}.{name}")));
            }
        }
        if values.is_empty() {
            return Err(unreadable(format!("Empty record for {table}")));
        }
        let count: i64 = if self.loading {
            let columns = values.keys().map(|name| quote(name)).collect::<Vec<_>>();
            let parameters = vec!["?"; columns.len()].join(", ");
            self.connection.execute(
                &format!(
                    "INSERT INTO {} ({}) VALUES ({parameters})",
                    quote(table),
                    columns.join(", ")
                ),
                params_from_iter(values.values()),
            )? as i64
        } else {
            let predicate = values
                .keys()
                .map(|name| format!("{} IS ?", quote(name)))
                .collect::<Vec<_>>()
                .join(" AND ");
            self.connection.query_row(
                &format!("SELECT count(*) FROM {} WHERE {predicate}", quote(table)),
                params_from_iter(values.values()),
                |row| row.get(0),
            )?
        };
        if count != 1 {
            return Err(unreadable(format!(
                "Expected one restored record for {table}"
            )));
        }
        Ok(())
    }
}

fn quote(identifier: &str) -> String {
    format!("\"{}\"", identifier.replace('"', "\"\""))
}

fn sql_value(
    table: &str,
    column: &str,
    sql_type: &str,
    value: &Value,
) -> Result<SqlValue, AppError> {
    let invalid = || unreadable(format!("Invalid value for {table}.{column}"));
    if matches!(
        column,
        "value" | "kit" | "style" | "allowed_values" | "condition" | "effects" | "last_check"
    ) && sql_type == "TEXT"
        && (!value.is_null() || matches!(column, "value" | "kit"))
    {
        return Ok(SqlValue::Text(value.to_string()));
    }
    match (sql_type, value) {
        (_, Value::Null) => Ok(SqlValue::Null),
        ("INTEGER", number) => number.as_i64().map(SqlValue::Integer).ok_or_else(invalid),
        ("REAL", number) => number.as_f64().map(SqlValue::Real).ok_or_else(invalid),
        ("TEXT", Value::String(text)) => Ok(SqlValue::Text(text.clone())),
        ("BLOB", Value::String(text)) => Uuid::parse_str(text)
            .map(|id| SqlValue::Blob(id.as_bytes().to_vec()))
            .map_err(|_| invalid()),
        _ => Err(invalid()),
    }
}

pub(super) fn unreadable(detail: impl Into<String>) -> AppError {
    AppError::new("io.unreadable").with_detail(detail.into())
}
