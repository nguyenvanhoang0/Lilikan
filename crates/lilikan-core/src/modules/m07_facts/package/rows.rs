//! Danh sách cột dùng chung khi chụp, kiểm, so và nạp. Không dùng tên cột từ gói.
use super::*;
use crate::{
    common::clock::{Clock, SystemClock},
    foundation::n2_library::review::{ShiftReview, ShiftSubject},
};
use rusqlite::{
    Row, params_from_iter,
    types::{Value as Sql, ValueRef},
};
use serde_json::json;

pub(super) const SCENE_KIND: &str = "tl_scene";
const VERSION: i64 = 1;

pub(super) struct Table {
    pub kind: &'static str,
    name: &'static str,
    /// Khóa chính, đổi tên thành `id` khi trao đổi.
    key: &'static str,
    pub parent: &'static str,
    pub parent_kind: &'static str,
    /// Cột loại của cha. Không đi theo gói, `parent_kind` là giá trị duy nhất được nhận.
    kind_column: &'static str,
    columns: &'static [&'static str],
}

pub(super) const FACT: Table = Table {
    kind: "moc_fact_state",
    name: "moc_fact_states",
    key: "fact_id",
    parent: "profile_id",
    parent_kind: "wiki_profile",
    kind_column: "profile_kind",
    columns: &[
        "context_id",
        "profile_id",
        "attribute_code",
        "value",
        "start_mode",
        "start_chapter_id",
        "start_scene_id",
        "end_mode",
        "end_chapter_id",
        "end_scene_id",
        "basis_code",
        "evidence_id",
        "created_utc_ms",
        "removed_utc_ms",
        REMOVED_REASON,
    ],
};

/// Gói ghi trước P-G71 không có trường này: không rõ vì sao gỡ.
const REMOVED_REASON: &str = "removed_reason_code";

pub(super) const TABLES: [Table; 2] = [
    FACT,
    Table {
        kind: "moc_relation_state",
        name: "moc_relation_states",
        key: "state_id",
        parent: "relation_id",
        parent_kind: "rel_relation",
        kind_column: "relation_kind",
        columns: &[
            "context_id",
            "relation_id",
            "value",
            "start_mode",
            "start_chapter_id",
            "start_scene_id",
            "end_mode",
            "end_chapter_id",
            "end_scene_id",
            "evidence_id",
        ],
    },
];

pub(super) struct BoundFields {
    mode: &'static str,
    chapter: &'static str,
    pub scene: &'static str,
    /// Chỉ có khi cảnh của biên không nằm trong gói.
    pub external: &'static str,
    modes: &'static [&'static str],
}

pub(super) const BOUNDS: [BoundFields; 2] = [
    BoundFields {
        mode: "start_mode",
        chapter: "start_chapter_id",
        scene: "start_scene_id",
        external: "start_external",
        modes: &["chapter", "scene", "unknown"],
    },
    BoundFields {
        mode: "end_mode",
        chapter: "end_chapter_id",
        scene: "end_scene_id",
        external: "end_external",
        modes: &["chapter", "scene", "unknown", "ongoing"],
    },
];

/// Vì sao cảnh của biên không nằm trong gói.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum External {
    OutsidePackage,
    PurgedStub,
}

impl External {
    pub fn code(self) -> &'static str {
        match self {
            Self::OutsidePackage => "outside_package",
            Self::PurgedStub => "purged_stub",
        }
    }

    pub fn reason(self) -> &'static str {
        match self {
            Self::OutsidePackage => "Endpoint is outside the selected scope",
            Self::PurgedStub => "Endpoint has been purged",
        }
    }

    pub fn of(record: &Value, bound: &BoundFields) -> Result<Option<Self>, AppError> {
        let Some(value) = record.get(bound.external) else {
            return Ok(None);
        };
        [Self::OutsidePackage, Self::PurgedStub]
            .into_iter()
            .find(|state| value == state.code())
            .map(Some)
            .ok_or_else(|| bad(bound.external))
    }
}

fn bad(field: &str) -> AppError {
    unreadable(format!("Invalid fact field: {field}"))
}

pub(super) fn table(record: &Value) -> Result<&'static Table, AppError> {
    TABLES
        .iter()
        .find(|table| record["kind"] == table.kind)
        .ok_or_else(|| bad("kind"))
}

pub(super) fn id(record: &Value, field: &str) -> Result<Uuid, AppError> {
    record[field]
        .as_str()
        .and_then(|text| Uuid::parse_str(text).ok())
        .ok_or_else(|| bad(field))
}

pub(super) fn optional_id(record: &Value, field: &str) -> Result<Option<Uuid>, AppError> {
    if record[field].is_null() {
        Ok(None)
    } else {
        id(record, field).map(Some)
    }
}

/// Bảng codec chưa mang mà có hàng thì báo đủ tên bảng, xét toàn kho kể cả khi chọn một Truyện.
pub(super) fn check_tables(db: &Connection) -> Result<(), AppError> {
    let mut stmt = db.prepare(
        "SELECT name FROM sqlite_schema WHERE type='table' AND name GLOB 'moc_*' ORDER BY name",
    )?;
    let mut held = Vec::new();
    for name in stmt.query_map([], |r| r.get::<_, String>(0))? {
        let name = name?;
        if TABLES.iter().any(|table| table.name == name) {
            continue;
        }
        let quoted = name.replace('"', "\"\"");
        if db
            .prepare(&format!("SELECT 1 FROM \"{quoted}\""))?
            .exists([])?
        {
            held.push(name);
        }
    }
    if held.is_empty() {
        Ok(())
    } else {
        Err(refused(&held, "unsupported_table"))
    }
}

/// Cột làm M7 chưa đọc được hàng, trống là đọc được.
fn unsupported_column(has_line: bool, start_mode: &str, end_mode: &str) -> Option<&'static str> {
    if has_line {
        return Some("line_id");
    }
    BOUNDS
        .iter()
        .zip([start_mode, end_mode])
        .find(|(bound, mode)| !bound.modes.contains(mode))
        .map(|(bound, _)| bound.mode)
}

pub(super) struct StoredRow {
    pub record: Value,
    /// Cảnh ở biên đầu, biên cuối đã xóa vĩnh viễn.
    pub purged_scenes: [bool; 2],
    unsupported: Option<&'static str>,
    foreign_parent: Option<&'static str>,
}

impl StoredRow {
    /// Lý do codec không mang được hàng này.
    pub fn refusal(&self) -> Option<AppError> {
        self.foreign_parent
            .map(bad)
            .or_else(|| Some(refused(&[self.unsupported?], "mode_not_supported")))
    }
}

fn cell(row: &Row<'_>, index: usize, field: &str) -> Result<Value, AppError> {
    Ok(match row.get_ref(index)? {
        ValueRef::Null => Value::Null,
        ValueRef::Blob(bytes) => json!(Uuid::from_slice(bytes).map_err(|_| bad(field))?),
        ValueRef::Integer(number) => json!(number),
        ValueRef::Text(_) => json!(row.get::<_, String>(index)?),
        ValueRef::Real(_) => return Err(bad(field)),
    })
}

/// Đọc mọi hàng hoặc một hàng bằng đúng một câu SQL. `keep` nhận phạm vi và ID của cha.
pub(super) fn read(
    db: &Connection,
    table: &Table,
    only: Option<Uuid>,
    keep: impl Fn(Uuid, Uuid) -> bool,
) -> Result<Vec<StoredRow>, AppError> {
    let filter = if only.is_some() {
        format!("WHERE t.{}=?1", table.key)
    } else {
        String::new()
    };
    let mut stmt = db.prepare_cached(&format!(
        "SELECT c.scope_id, t.{parent}, t.{kind}, t.line_id IS NOT NULL,
                coalesce(s.lifecycle='purged_stub', 0), coalesce(e.lifecycle='purged_stub', 0),
                t.{key}, t.{columns}
         FROM {name} t JOIN contexts c USING(context_id)
         LEFT JOIN objects s ON s.object_id=t.start_scene_id
         LEFT JOIN objects e ON e.object_id=t.end_scene_id
         {filter} ORDER BY t.{key}",
        parent = table.parent,
        kind = table.kind_column,
        key = table.key,
        columns = table.columns.join(", t."),
        name = table.name,
    ))?;
    let mut rows = stmt.query(params_from_iter(only.map(Uuid::into_bytes)))?;
    let mut found = Vec::new();
    while let Some(row) = rows.next()? {
        if !keep(Uuid::from_bytes(row.get(0)?), Uuid::from_bytes(row.get(1)?)) {
            continue;
        }
        let mut record = json!({ "kind": table.kind, "codec_version": VERSION });
        for (index, field) in std::iter::once(&"id").chain(table.columns).enumerate() {
            record[*field] = cell(row, index + 6, field)?;
        }
        let mode = |bound: &BoundFields| record[bound.mode].as_str().unwrap_or_default();
        let unsupported = unsupported_column(row.get(3)?, mode(&BOUNDS[0]), mode(&BOUNDS[1]));
        found.push(StoredRow {
            unsupported,
            foreign_parent: (row.get::<_, String>(2)? != table.parent_kind)
                .then_some(table.kind_column),
            purged_scenes: [row.get(4)?, row.get(5)?],
            record,
        });
    }
    Ok(found)
}

pub(super) fn present(db: &Connection, record: &Value) -> Result<bool, AppError> {
    let table = table(record)?;
    Ok(db
        .prepare_cached(&format!(
            "SELECT 1 FROM {} WHERE {}=?1",
            table.name, table.key
        ))?
        .exists([id(record, "id")?.as_bytes()])?)
}

/// Kiểm bản ghi theo hợp đồng. Mọi cột phải có mặt, trường lạ bị từ chối để không mất lặng lẽ.
pub(super) fn validate(record: &Value) -> Result<(), AppError> {
    let table = table(record)?;
    if record["codec_version"] != VERSION {
        return Err(bad("codec_version"));
    }
    let fields = record.as_object().ok_or_else(|| bad("kind"))?;
    for (field, value) in fields {
        let known = matches!(field.as_str(), "kind" | "codec_version" | "id")
            || table.columns.contains(&field.as_str())
            || BOUNDS.iter().any(|bound| bound.external == field)
            || (field == table.kind_column && value == table.parent_kind);
        if !known {
            return Err(bad(field));
        }
    }
    id(record, "id")?;
    for &field in table.columns {
        if field == REMOVED_REASON && !fields.contains_key(field) {
            continue;
        }
        let value = fields.get(field).ok_or_else(|| bad(field))?;
        let nullable = matches!(field, "evidence_id" | "removed_utc_ms" | REMOVED_REASON)
            || BOUNDS
                .iter()
                .any(|bound| field == bound.chapter || field == bound.scene);
        if nullable && value.is_null() {
            continue;
        }
        let valid = match field {
            _ if field.ends_with("_id") => id(record, field).is_ok(),
            _ if field.ends_with("_utc_ms") => value.is_i64(),
            // Chuỗi JSON gốc, vì hoàn tác gộp so nguyên từng ký tự. Chuỗi "null" là «tác giả
            // chưa quyết» (P-M47 Bất biến 4), khác với trường bị trống.
            "value" => value
                .as_str()
                .is_some_and(|text| serde_json::from_str::<Value>(text).is_ok()),
            "basis_code" => matches!(value.as_str(), Some("author" | "event" | "anchor")),
            _ => value.is_string(),
        };
        if !valid {
            return Err(bad(field));
        }
    }
    for bound in &BOUNDS {
        let mode = record[bound.mode].as_str().unwrap_or_default();
        if matches!(mode, "anchor" | "world" | "event") {
            return Err(refused(&[bound.mode], "mode_not_supported"));
        }
        if !bound.modes.contains(&mode) {
            return Err(bad(bound.mode));
        }
        for (field, expected) in [(bound.chapter, "chapter"), (bound.scene, "scene")] {
            if record[field].is_null() == (mode == expected) {
                return Err(bad(field));
            }
        }
        if External::of(record, bound)?.is_some() && mode != "scene" {
            return Err(bad(bound.external));
        }
    }
    Ok(())
}

/// Đổi ID lựa chọn của trường trong một bản ghi, hoặc trong mọi dữ kiện của nhật ký gộp: hoàn tác
/// so nhật ký với hàng đang có nên hai nơi phải cùng giá trị. Giá trị của quan hệ không đến từ
/// trường Wiki, và giá trị không đổi ID thì giữ nguyên từng ký tự.
pub(super) fn remap_values(
    data: &mut Value,
    ids: &dyn Fn(Uuid) -> Option<Uuid>,
) -> Result<(), AppError> {
    let facts: Vec<&mut Value> = match data {
        Value::Array(log) => log
            .iter_mut()
            .filter_map(|entry| entry.get_mut("after"))
            .collect(),
        record if record["kind"] == FACT.kind => vec![record],
        _ => Vec::new(),
    };
    for fact in facts {
        let option = fact["value"]
            .as_str()
            .and_then(|text| serde_json::from_str::<Value>(text).ok())
            .and_then(|value| Uuid::parse_str(value.as_str()?).ok());
        if let Some(id) = option.and_then(ids) {
            fact["value"] = json!(json!(id).to_string());
        }
    }
    Ok(())
}

/// So mọi cột đã mang. Hàng ở kho mà codec chưa mang được thì luôn là khác.
pub(super) fn matches(db: &Connection, record: &Value) -> Result<bool, AppError> {
    let table = table(record)?;
    let Some(stored) = read(db, table, Some(id(record, "id")?), |_, _| true)?.pop() else {
        return Ok(false);
    };
    Ok(stored.refusal().is_none()
        && std::iter::once(&"id")
            .chain(table.columns)
            .all(|field| stored.record[*field] == record[*field]))
}

/// Chuỗi cần thay. Có hàng codec chưa mang được thì dừng, để không xóa thứ gói không có.
fn check_replaceable(
    tx: &Transaction<'_>,
    table: &Table,
    key: [[u8; 16]; 2],
) -> Result<(), AppError> {
    let blocked = tx
        .prepare_cached(&format!(
            "SELECT line_id IS NOT NULL, start_mode, end_mode FROM {}
             WHERE {}=?1 AND context_id=?2 AND NOT ({}) LIMIT 1",
            table.name,
            table.parent,
            storage::READABLE
        ))?
        .query_row(key, |r| {
            Ok(unsupported_column(
                r.get(0)?,
                &r.get::<_, String>(1)?,
                &r.get::<_, String>(2)?,
            ))
        })
        .optional()?
        .flatten();
    match blocked {
        Some(column) => Err(refused(&[column], "mode_not_supported")),
        None => Ok(()),
    }
}

/// Gộp hồ sơ chuyển bản ghi sang cha khác mà giữ ID. Bản ghi của gói đang nằm ở chuỗi không bị
/// thay thì dừng và nêu cha trong gói: giữ bản máy cho cha đó là đi tiếp được.
fn check_unclaimed(
    tx: &Transaction<'_>,
    table: &Table,
    record: &Value,
    replaced: &BTreeSet<[[u8; 16]; 2]>,
) -> Result<(), AppError> {
    let key = id(record, "id")?;
    let held: Option<[[u8; 16]; 2]> = tx
        .prepare_cached(&format!(
            "SELECT {}, context_id FROM {} WHERE {}=?1",
            table.parent, table.name, table.key
        ))?
        .query_row([key.as_bytes()], |r| Ok([r.get(0)?, r.get(1)?]))
        .optional()?;
    let Some(held) = held.filter(|held| !replaced.contains(held)) else {
        return Ok(());
    };
    let mut error = AppError::new("conflict.state").with_detail(format!(
        "{} {key} belongs to another {}: {}",
        table.key,
        table.parent_kind,
        Uuid::from_bytes(held[0])
    ));
    error.fields = Some(vec![FieldError {
        field: format!("{}:{}", table.parent_kind, id(record, table.parent)?),
        reason_key: "missing_record".into(),
    }]);
    Err(error)
}

/// Dữ kiện của các chuỗi sắp bị thay mà gói không có: ID, hồ sơ, ngữ cảnh, thuộc tính, phạm vi.
type Dropped = (Uuid, Uuid, ContextId, String, Uuid);

fn dropped_facts(
    tx: &Transaction<'_>,
    replaced: &BTreeSet<[[u8; 16]; 2]>,
    batch: &[&Value],
) -> Result<Vec<Dropped>, AppError> {
    let incoming = batch
        .iter()
        .map(|record| id(record, "id"))
        .collect::<Result<BTreeSet<_>, _>>()?;
    let mut stmt = tx.prepare_cached(
        "SELECT fact_id, profile_id, context_id, attribute_code, scope_id
         FROM moc_fact_states JOIN contexts USING(context_id)
         WHERE profile_id=?1 AND context_id=?2",
    )?;
    let mut dropped = Vec::new();
    for key in replaced {
        let mut rows = stmt.query(*key)?;
        while let Some(row) = rows.next()? {
            let fact = Uuid::from_bytes(row.get(0)?);
            if !incoming.contains(&fact) {
                dropped.push((
                    fact,
                    Uuid::from_bytes(row.get(1)?),
                    ContextId::from_bytes(row.get(2)?),
                    row.get(3)?,
                    Uuid::from_bytes(row.get(4)?),
                ));
            }
        }
    }
    Ok(dropped)
}

/// Việc Cần xử lý của dữ kiện đã bị thay không còn trỏ vào đâu, nên đóng cùng giao dịch.
/// Dữ kiện còn lại do lượt xét lại sau khi nhập lo.
fn close_reviews(tx: &Transaction<'_>, dropped: &[Dropped]) -> Result<(), AppError> {
    if dropped.is_empty() {
        return Ok(());
    }
    let now = SystemClock::default().utc_now_ms()?;
    for (fact, profile, context, attribute, scope) in dropped {
        ShiftReview {
            scope: *scope,
            context: *context,
            profile: *profile,
            subject: ShiftSubject::Fact {
                id: *fact,
                attribute,
                missing: None,
            },
        }
        .sync(tx, None, now, false)?;
    }
    Ok(())
}

/// Nạp cả lô. Cha được `replaces` chọn thì cả chuỗi cũ của nó bị thay, theo từng cặp cha và
/// ngữ cảnh có trong lô; ngữ cảnh khác của cùng cha giữ nguyên. Kiểm xong cả hai bảng mới xóa.
pub(super) fn write(
    tx: &Transaction<'_>,
    records: &[Value],
    replaces: impl Fn(Uuid) -> bool,
) -> Result<(), AppError> {
    let mut batches = Vec::new();
    for table in &TABLES {
        let batch: Vec<_> = records
            .iter()
            .filter(|record| record["kind"] == table.kind)
            .collect();
        let mut replaced = BTreeSet::new();
        for record in &batch {
            let parent = id(record, table.parent)?;
            if replaces(parent) {
                replaced.insert([parent, id(record, "context_id")?].map(Uuid::into_bytes));
            }
        }
        for &key in &replaced {
            check_replaceable(tx, table, key)?;
        }
        for record in &batch {
            check_unclaimed(tx, table, record, &replaced)?;
        }
        batches.push((table, batch, replaced));
    }
    for (table, batch, replaced) in batches {
        if table.kind == FACT.kind {
            close_reviews(tx, &dropped_facts(tx, &replaced, &batch)?)?;
        }
        let mut delete = tx.prepare_cached(&format!(
            "DELETE FROM {} WHERE {}=?1 AND context_id=?2",
            table.name, table.parent
        ))?;
        for key in replaced {
            delete.execute(key)?;
        }
        let marks = vec!["?"; table.columns.len() + 2].join(",");
        let mut insert = tx.prepare_cached(&format!(
            "INSERT INTO {}({},{},{}) VALUES({marks})",
            table.name,
            table.key,
            table.kind_column,
            table.columns.join(",")
        ))?;
        for record in batch {
            let mut values = vec![
                sql_value(record, "id")?,
                table.parent_kind.to_owned().into(),
            ];
            for field in table.columns {
                values.push(sql_value(record, field)?);
            }
            insert.execute(params_from_iter(values))?;
        }
    }
    Ok(())
}

fn sql_value(record: &Value, field: &str) -> Result<Sql, AppError> {
    Ok(match &record[field] {
        Value::Null => Sql::Null,
        Value::Number(number) => Sql::Integer(number.as_i64().ok_or_else(|| bad(field))?),
        _ if field == "id" || field.ends_with("_id") => {
            Sql::Blob(id(record, field)?.into_bytes().to_vec())
        }
        Value::String(text) => Sql::Text(text.clone()),
        _ => return Err(bad(field)),
    })
}
