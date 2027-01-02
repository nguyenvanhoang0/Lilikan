//! Giá trị nền của Wiki. Đích tham chiếu được ghi cùng giao dịch với hàng giá trị.

use rusqlite::{Connection, OptionalExtension, Row, Transaction, params};
use serde_json::Number;
use uuid::Uuid;

use super::{
    PROFILE_KIND,
    definition::{ValueKind, find_option, read_definition},
    invalid,
    lifecycle::record_replacement,
    profile_scope,
};
use crate::{
    common::{UtcMs, breakpoint::breakpoint, error::AppError},
    foundation::n1_vault::storage::{DbFile, Vault},
};

#[cfg(test)]
pub(super) const AFTER_VALUE_WRITE: &str = "m02_wiki.after_ref_value_write";

/// Giá trị trường thuộc một kiểu đã khai báo. UUID của tùy chọn lưu dưới dạng chuỗi JSON;
/// danh sách đích trỏ hồ sơ lưu theo thứ tự ở bảng khóa ngoại.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AttributeValue {
    Text(String),
    Number(Number),
    Date(String),
    Option(Uuid),
    Ref(Vec<Uuid>),
}

impl AttributeValue {
    fn kind(&self) -> ValueKind {
        match self {
            Self::Text(_) => ValueKind::Text,
            Self::Number(_) => ValueKind::Number,
            Self::Date(_) => ValueKind::Date,
            Self::Option(_) => ValueKind::Option,
            Self::Ref(_) => ValueKind::Ref,
        }
    }

    fn encode(&self) -> Result<String, AppError> {
        match self {
            Self::Text(text) | Self::Date(text) => serde_json::to_string(text),
            Self::Number(number) => serde_json::to_string(number),
            Self::Option(id) => serde_json::to_string(id),
            Self::Ref(_) => Ok("[]".into()),
        }
        .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))
    }
}

/// ID do bên gọi giữ để đặt lại cùng hàng. Phạm vi được suy từ hồ sơ.
#[derive(Debug)]
pub struct SetAttribute<'a> {
    pub id: Uuid,
    pub profile_id: Uuid,
    pub section_code: &'a str,
    pub attribute_code: &'a str,
    pub position: i64,
    pub value: &'a AttributeValue,
}

/// Giá trị đọc lại và tên hiện hành của tùy chọn, kể cả khi trường hay mục đã ẩn.
#[derive(Debug, Eq, PartialEq)]
pub struct StoredAttribute {
    pub id: Uuid,
    pub profile_id: Uuid,
    pub section_code: String,
    pub attribute_code: String,
    pub position: i64,
    pub updated_utc_ms: UtcMs,
    pub value: AttributeValue,
    pub option_name: Option<String>,
    /// ID đích đã dọn trong giá trị `ref`.
    pub purged_ref_targets: Vec<Uuid>,
}

/// Đặt giá trị theo ID, kiểm định nghĩa trong phạm vi và ghi đích cùng giao dịch.
/// Trả `notfound.object` khi thiếu hồ sơ, định nghĩa hoặc đích; `input.invalid` khi
/// sai kiểu hay gắn tùy chọn ẩn; `conflict.state` khi ID thuộc một hàng khác.
/// Khi Wiki tắt trả `module.off`.
pub fn set_attribute(vault: &Vault, req: &SetAttribute<'_>, now: UtcMs) -> Result<(), AppError> {
    write_attribute(
        vault,
        OpId::new(),
        &WriteAttribute {
            id: req.id,
            profile_id: req.profile_id,
            section_code: req.section_code,
            attribute_code: req.attribute_code,
            position: Some(req.position),
            exact: true,
            value: Some(req.value),
        },
        now,
    )
}
use super::{edit, profile::ProfileHead};
use crate::common::id::OpId;
pub(super) struct WriteAttribute<'a> {
    pub id: Uuid,
    pub profile_id: Uuid,
    pub section_code: &'a str,
    pub attribute_code: &'a str,
    pub position: Option<i64>,
    pub exact: bool,
    pub value: Option<&'a AttributeValue>,
}
pub(super) fn write_attribute(
    vault: &Vault,
    op: OpId,
    req: &WriteAttribute<'_>,
    now: UtcMs,
) -> Result<(), AppError> {
    edit::edit(vault, op, req.profile_id, now, |tx, head| {
        write_attribute_in(tx, head, req, now)
    })
}

/// Như `write_attribute` trong giao dịch và hồ sơ đã kiểm của bên gọi. Trả `true` khi có hàng đổi;
/// bên gọi phát sự kiện. `req.profile_id` không dùng ở đây vì `h` đã đi theo chuyển hướng.
pub(super) fn write_attribute_in(
    tx: &Transaction<'_>,
    h: &ProfileHead,
    req: &WriteAttribute<'_>,
    now: UtcMs,
) -> Result<bool, AppError> {
    let previous = read_row(tx, req.id)?;
    if previous.as_ref().is_some_and(|r| {
        r.profile_id != h.id
            || r.section_code != req.section_code
            || r.attribute_code != req.attribute_code
    }) {
        return Err(edit::conflict(req.id));
    }
    let id = req.id.as_bytes();
    let order = |remove: bool| -> Result<bool, AppError> {
        // Ca dùng cũ nhận số thứ tự lưu sẵn, kể cả khi nạp các hàng ngược thứ tự.
        if req.exact {
            return Ok(tx.execute(
                "UPDATE wiki_attributes SET position=?1 WHERE attribute_id=?2 AND position<>?1",
                params![req.position, id],
            )? != 0);
        }
        let rows=tx.prepare("SELECT attribute_id,position FROM wiki_attributes WHERE profile_id=? AND section_code=? ORDER BY position,attribute_code,attribute_id")?.query_map(params![h.id.as_bytes(),req.section_code],|r|Ok((Uuid::from_bytes(r.get(0)?),r.get(1)?)))?.collect::<Result<Vec<_>,_>>()?;
        edit::reorder(rows, &req.id, req.position, remove, |attr, i| {
            tx.execute(
                "UPDATE wiki_attributes SET position=? WHERE attribute_id=?",
                params![i, attr.as_bytes()],
            )?;
            Ok(())
        })
    };
    let Some(value) = req.value else {
        if previous.is_none() {
            return Ok(false);
        }
        record_replacement(tx, req.id)?;
        tx.execute("DELETE FROM wiki_attribute_refs WHERE attribute_id=?", [id])?;
        // Nguồn của trường đi theo trường. Màn giữ danh sách đã đọc để Hoàn tác gắn lại.
        tx.execute("DELETE FROM wiki_citations WHERE attribute_id=?", [id])?;
        tx.execute("DELETE FROM wiki_attributes WHERE attribute_id=?", [id])?;
        order(true)?;
        return Ok(true);
    };
    if !tx
        .prepare("SELECT 1 FROM wiki_sections WHERE profile_id=? AND section_code=?")?
        .exists(params![h.id.as_bytes(), req.section_code])?
    {
        return Err(invalid("section_code"));
    }
    let scope_id = h.scope;
    let definition = read_definition(tx, scope_id, req.attribute_code)?;
    if definition.kind != value.kind() || (definition.hidden && previous.is_none()) {
        return Err(invalid("value"));
    }
    let json = value.encode()?;
    let same = if let Some(row) = &previous {
        row.json == json
            && (!matches!(value, AttributeValue::Ref(_))
                || decode_references(tx, req.id, &row.json)?.0 == *value)
    } else {
        false
    };
    if same {
        return order(false);
    }
    if let AttributeValue::Option(id) = value {
        let option =
            find_option(tx, scope_id, req.attribute_code, *id)?.ok_or_else(|| invalid("value"))?;
        let same_option = previous.as_ref().is_some_and(|row| row.json == json);
        if option.hidden && !same_option {
            return Err(invalid("value"));
        }
    }
    if let AttributeValue::Ref(targets) = value {
        let Some(kind @ PROFILE_KIND) = definition.ref_kind.as_deref() else {
            return Err(AppError::new("db.integrity").with_detail("Unsupported reference kind"));
        };
        for target_id in targets {
            validate_target(tx, *target_id, kind)?;
        }
    }

    tx.execute(
            "INSERT INTO wiki_attributes (attribute_id, profile_id, section_code, attribute_code, value, position, updated_utc_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT (attribute_id) DO UPDATE SET value = excluded.value, position = excluded.position,
               updated_utc_ms = excluded.updated_utc_ms",
            params![req.id.as_bytes(), h.id.as_bytes(), req.section_code,
                req.attribute_code, json, req.position.unwrap_or_default(), now],
        )?;
    if previous.is_some() {
        record_replacement(tx, req.id)?;
    }
    if let AttributeValue::Ref(targets) = value {
        breakpoint!(AFTER_VALUE_WRITE);
        tx.execute(
            "DELETE FROM wiki_attribute_refs WHERE attribute_id = ?1",
            [req.id.as_bytes()],
        )?;
        let mut stmt = tx.prepare(
                "INSERT INTO wiki_attribute_refs (attribute_id, position, target_id, target_kind) VALUES (?1, ?2, ?3, ?4)",
            )?;
        for (position, target) in (0_i64..).zip(targets) {
            stmt.execute(params![
                req.id.as_bytes(),
                position,
                target.as_bytes(),
                definition.ref_kind
            ])?;
        }
    }
    order(false)?;
    Ok(true)
}

/// Một hàng đang có của trường, giải mã theo kiểu trong từ điển.
pub(super) struct CurrentValue {
    pub id: Uuid,
    pub section_code: String,
    pub position: i64,
    pub value: AttributeValue,
}

/// Mọi hàng của hồ sơ cùng mã trường, theo thứ tự trên trang.
/// Trường không có trong từ điển trả `notfound.object`.
pub(super) fn read_current_values(
    conn: &Connection,
    profile: &ProfileHead,
    attribute_code: &str,
) -> Result<Vec<CurrentValue>, AppError> {
    let kind = read_definition(conn, profile.scope, attribute_code)?.kind;
    let mut stmt = conn.prepare(
        "SELECT attribute_id, section_code, position, value FROM wiki_attributes
         WHERE profile_id = ?1 AND attribute_code = ?2
         ORDER BY section_code, position, attribute_id",
    )?;
    let rows = stmt.query_map(params![profile.id.as_bytes(), attribute_code], |row| {
        Ok((
            Uuid::from_bytes(row.get(0)?),
            row.get(1)?,
            row.get(2)?,
            row.get::<_, String>(3)?,
        ))
    })?;
    rows.map(|row| {
        let (id, section_code, position, json) = row?;
        Ok(CurrentValue {
            id,
            section_code,
            position,
            value: decode(conn, id, kind, &json)?.0,
        })
    })
    .collect()
}

fn validate_target(conn: &Connection, target: Uuid, ref_kind: &str) -> Result<(), AppError> {
    let (kind, is_available) = conn
        .query_row(
            "SELECT o.kind, (o.presence = 'present' AND o.lifecycle <> 'purged_stub'
           AND EXISTS (SELECT 1 FROM wiki_profiles WHERE profile_id = o.object_id))
         FROM objects AS o WHERE o.object_id = ?1",
            [target.as_bytes()],
            |row| Ok((row.get::<_, String>(0)?, row.get::<_, bool>(1)?)),
        )
        .optional()?
        .ok_or_else(|| {
            AppError::new("notfound.object").with_detail("Reference target not found")
        })?;
    if kind != ref_kind {
        return Err(invalid("value"));
    }
    if !is_available {
        return Err(
            AppError::new("notfound.object").with_detail("Reference profile is not available")
        );
    }
    Ok(())
}

/// Đọc giá trị theo ID và nhãn tùy chọn hiện hành. ID hoặc định nghĩa thiếu trả
/// `notfound.object`; dữ liệu lưu sai kiểu hoặc mất tùy chọn trả `db.integrity`.
pub fn get_attribute(vault: &Vault, id: Uuid) -> Result<StoredAttribute, AppError> {
    vault.read(DbFile::Workspace, |conn| {
        let row = read_row(conn, id)?.ok_or_else(|| {
            AppError::new("notfound.object").with_detail("Wiki attribute not found")
        })?;
        let scope_id = profile_scope(conn, row.profile_id)?;
        let definition = read_definition(conn, scope_id, &row.attribute_code)?;
        let (value, purged_ref_targets) = decode(conn, id, definition.kind, &row.json)?;
        let option_name = if let AttributeValue::Option(option_id) = &value {
            let option =
                find_option(conn, scope_id, &row.attribute_code, *option_id)?.ok_or_else(|| {
                    AppError::new("db.integrity").with_detail("Missing option for wiki attribute")
                })?;
            Some(option.name)
        } else {
            None
        };
        Ok(StoredAttribute {
            id,
            profile_id: row.profile_id,
            section_code: row.section_code,
            attribute_code: row.attribute_code,
            position: row.position,
            updated_utc_ms: row.updated_utc_ms,
            value,
            option_name,
            purged_ref_targets,
        })
    })
}

pub(super) fn decode(
    conn: &Connection,
    id: Uuid,
    kind: ValueKind,
    json: &str,
) -> Result<(AttributeValue, Vec<Uuid>), AppError> {
    let error =
        |error: serde_json::Error| AppError::new("db.integrity").with_detail(error.to_string());
    let value = match kind {
        ValueKind::Text => AttributeValue::Text(serde_json::from_str(json).map_err(error)?),
        ValueKind::Number => AttributeValue::Number(serde_json::from_str(json).map_err(error)?),
        ValueKind::Date => AttributeValue::Date(serde_json::from_str(json).map_err(error)?),
        ValueKind::Option => AttributeValue::Option(serde_json::from_str(json).map_err(error)?),
        ValueKind::Ref => return decode_references(conn, id, json),
    };
    Ok((value, Vec::new()))
}

fn decode_references(
    conn: &Connection,
    id: Uuid,
    json: &str,
) -> Result<(AttributeValue, Vec<Uuid>), AppError> {
    if json != "[]" {
        return Err(AppError::new("db.integrity")
            .with_detail("Reference value must have an empty JSON array"));
    }
    let mut stmt = conn.prepare(
        "SELECT r.target_id, o.lifecycle = 'purged_stub'
         FROM wiki_attribute_refs AS r
         JOIN objects AS o ON o.object_id = r.target_id AND o.kind = r.target_kind
         WHERE r.attribute_id = ?1 ORDER BY r.position",
    )?;
    let rows = stmt.query_map([id.as_bytes()], |row| {
        Ok((Uuid::from_bytes(row.get(0)?), row.get::<_, bool>(1)?))
    })?;
    let mut targets = Vec::new();
    let mut purged = Vec::new();
    for row in rows {
        let (target, is_purged) = row?;
        targets.push(target);
        if is_purged {
            purged.push(target);
        }
    }
    Ok((AttributeValue::Ref(targets), purged))
}

struct ValueRow {
    profile_id: Uuid,
    section_code: String,
    attribute_code: String,
    json: String,
    position: i64,
    updated_utc_ms: UtcMs,
}

fn read_row(conn: &Connection, id: Uuid) -> Result<Option<ValueRow>, AppError> {
    let map = |row: &Row<'_>| -> rusqlite::Result<ValueRow> {
        Ok(ValueRow {
            profile_id: Uuid::from_bytes(row.get(0)?),
            section_code: row.get(1)?,
            attribute_code: row.get(2)?,
            json: row.get(3)?,
            position: row.get(4)?,
            updated_utc_ms: row.get(5)?,
        })
    };
    Ok(conn.query_row(
        "SELECT profile_id, section_code, attribute_code, value, position, updated_utc_ms FROM wiki_attributes
         WHERE attribute_id = ?1",
        [id.as_bytes()],
        map,
    ).optional()?)
}
