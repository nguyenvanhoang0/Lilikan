//! Đối chiếu kiểu trường trước lô nhập nghiệp vụ của N1.

use std::collections::BTreeMap;

use rusqlite::{Connection, OptionalExtension};
use serde_json::Value;
use uuid::Uuid;

use super::{
    load::local_field,
    records::{Record, ScopeKind, unreadable},
};
use crate::{common::error::AppError, foundation::n1_vault::import::ImportConflict};

pub(super) fn check(
    db: &Connection,
    module: &str,
    records: &[Value],
) -> Result<Vec<ImportConflict>, AppError> {
    let local_library: Option<[u8; 16]> = db
        .query_row(
            "SELECT scope_id FROM scopes WHERE scope_kind='library'",
            [],
            |row| row.get(0),
        )
        .optional()?;
    let mut incoming = BTreeMap::<(Uuid, String), String>::new();
    for record in records {
        let Record::Profile(_, profile) = Record::decode(record)? else {
            continue;
        };
        let Some(details) = profile.details else {
            continue;
        };
        // P-A42 đưa bản ghi gốc vào đây; việc đổi ID Thư viện xảy ra ở lô sau.
        let scope = match (&profile.owner_scope_kind, local_library) {
            (Some(ScopeKind::Library), Some(library)) => Uuid::from_bytes(library),
            _ => profile.owner_scope_id,
        };
        for field in details.attributes {
            let kind = field.definition.value_kind;
            let key = (scope, field.attribute_code);
            if let Some(prior) = incoming.insert(key, kind.clone())
                && prior != kind
            {
                return Err(unreadable("Inconsistent Wiki attribute types in package"));
            }
        }
    }
    let mut conflicts = Vec::new();
    for ((scope, code), incoming_kind) in incoming {
        if let Some(local) = local_field(db, scope, &code)?
            && local.value_kind != incoming_kind
        {
            conflicts.push(ImportConflict {
                module: module.to_owned(),
                field_code: code,
                field_label: local.name,
                local_kind: local.value_kind,
                incoming_kind,
                reason_key: "field_kind".to_owned(),
            });
        }
    }
    Ok(conflicts)
}
