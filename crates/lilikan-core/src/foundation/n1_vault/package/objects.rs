//! Đối chiếu bản ghi nguồn với sổ và nạp đầu mút ngoài gói qua N1.

use rusqlite::{Connection, Transaction};
use serde_json::Value;
use uuid::Uuid;

use super::RestoreCodec;
use crate::{
    common::{UtcMs, error::AppError},
    foundation::n1_vault::object_registry::{
        Object, ensure_external_object, owner_for_kind, read_object, reconnect_object,
    },
};

pub(in crate::foundation::n1_vault) fn ensure_external_objects(
    tx: &Transaction<'_>,
    codec: &dyn RestoreCodec,
    records: &[Value],
    now: UtcMs,
) -> Result<bool, AppError> {
    let mut changed = false;
    for record in records {
        for endpoint in codec.external_objects(record)? {
            changed |= ensure_external_object(tx, &endpoint, now)?;
        }
    }
    Ok(changed)
}

pub(in crate::foundation::n1_vault) fn local_module_object(
    db: &Connection,
    record: &Value,
) -> Result<Option<Object>, AppError> {
    let Some(kind) = record["kind"].as_str() else {
        return Ok(None);
    };
    let Some(owner) = owner_for_kind(kind) else {
        return Ok(None);
    };
    let local = read_object(db, required_id(record, "id")?)?;
    if let Some(local) = &local {
        let part = if record["owner_part"].is_null() {
            owner
        } else {
            required_text(record, "owner_part")?
        };
        local.check_identity(kind, part)?;
    }
    Ok(local)
}

pub(in crate::foundation::n1_vault) fn live_ledger_record(record: &Value) -> bool {
    record["kind"] == "object"
        && (record.get("presence").is_none() || record["presence"] == "present")
        && record["lifecycle"] != "purged_stub"
}

pub(in crate::foundation::n1_vault) fn local_ledger_object(
    db: &Connection,
    record: &Value,
) -> Result<Option<Object>, AppError> {
    let local = read_object(db, required_id(record, "object_id")?)?;
    if let Some(local) = &local {
        local.check_identity(
            required_text(record, "object_kind")?,
            required_text(record, "owner_part")?,
        )?;
    }
    Ok(local)
}

pub(in crate::foundation::n1_vault) fn reconnect_module_object(
    tx: &Transaction<'_>,
    local: &Object,
    record: &Value,
    now: UtcMs,
) -> Result<(), AppError> {
    let incoming = Object {
        owner_scope_id: optional_id(record, "owner_scope_id")?,
        created_utc_ms: required_time(record, "created_utc_ms")?,
        updated_utc_ms: required_time(record, "updated_utc_ms")?,
        ..local.clone()
    };
    reconnect_object(tx, local, &incoming, now)
}

pub(in crate::foundation::n1_vault) fn reconnect_ledger_object(
    tx: &Transaction<'_>,
    local: &Object,
    record: &Value,
    now: UtcMs,
) -> Result<(), AppError> {
    let incoming = Object {
        kind: required_text(record, "object_kind")?.to_owned(),
        owner_part: required_text(record, "owner_part")?.to_owned(),
        owner_scope_id: optional_id(record, "owner_scope_id")?,
        lifecycle: required_text(record, "lifecycle")?.to_owned(),
        archive_op_id: optional_id(record, "archive_op_id")?,
        created_utc_ms: required_time(record, "created_utc_ms")?,
        updated_utc_ms: required_time(record, "updated_utc_ms")?,
        ..local.clone()
    };
    reconnect_object(tx, local, &incoming, now)
}

fn required_text<'a>(record: &'a Value, key: &str) -> Result<&'a str, AppError> {
    record[key].as_str().ok_or_else(|| invalid_field(key))
}

fn required_id(record: &Value, key: &str) -> Result<Uuid, AppError> {
    required_text(record, key)?
        .parse()
        .map_err(|_| invalid_field(key))
}

fn optional_id(record: &Value, key: &str) -> Result<Option<Uuid>, AppError> {
    if record[key].is_null() {
        return Ok(None);
    }
    required_id(record, key).map(Some)
}

fn required_time(record: &Value, key: &str) -> Result<UtcMs, AppError> {
    record[key].as_i64().ok_or_else(|| invalid_field(key))
}

fn invalid_field(key: &str) -> AppError {
    AppError::new("io.unreadable").with_detail(format!("Invalid object field: {key}"))
}
