//! Đối chiếu kiểu trường trước lô nhập nghiệp vụ của N1.

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{Connection, OptionalExtension};
use serde_json::Value;
use uuid::Uuid;

use super::{
    load::local_field,
    records::{Record, ScopeKind, unreadable},
};
use crate::{common::error::AppError, foundation::n1_vault::import::ImportConflict};

/// Lệch kiểu ở mọi trường mà gói có dùng: giá trị ở hồ sơ, và các cặp (hồ sơ, mã trường) ở `used`
/// do mô-đun khác khai. Dòng từ điển không ai dùng thì giữ định nghĩa ở máy, không chặn gói.
pub(super) fn check(
    db: &Connection,
    module: &str,
    records: &[Value],
    used: &BTreeSet<(Uuid, String)>,
) -> Result<Vec<ImportConflict>, AppError> {
    let local_library: Option<[u8; 16]> = db
        .query_row(
            "SELECT scope_id FROM scopes WHERE scope_kind='library'",
            [],
            |row| row.get(0),
        )
        .optional()?;
    let mut fields = Vec::new();
    let mut owners = BTreeMap::new();
    let mut dictionary = BTreeMap::new();
    for record in records {
        match Record::decode(record)? {
            Record::Profile(_, profile) => {
                // P-A42 đưa bản ghi gốc vào đây; việc đổi ID Thư viện xảy ra ở lô sau.
                let scope = match (&profile.owner_scope_kind, local_library) {
                    (Some(ScopeKind::Library), Some(library)) => Uuid::from_bytes(library),
                    _ => profile.owner_scope_id,
                };
                owners.insert(profile.id, (profile.owner_scope_id, scope));
                for field in profile.details.into_iter().flat_map(|d| d.attributes) {
                    let key = (scope, field.attribute_code);
                    fields.push((key, field.definition.value_kind));
                }
            }
            Record::Catalog(catalog) => {
                for field in catalog.attribute_defs {
                    let key = (catalog.owner_scope_id, field.attribute_code);
                    dictionary.insert(key, field.definition.value_kind);
                }
            }
            _ => {}
        }
    }
    for (profile, code) in used {
        if let Some(&(source, scope)) = owners.get(profile)
            && let Some(kind) = dictionary.get(&(source, code.clone()))
        {
            fields.push(((scope, code.clone()), kind.clone()));
        }
    }
    let mut incoming = BTreeMap::<(Uuid, String), String>::new();
    for (key, kind) in fields {
        if let Some(prior) = incoming.insert(key, kind.clone())
            && prior != kind
        {
            return Err(unreadable("Inconsistent Wiki attribute types in package"));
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
