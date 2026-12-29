//! Quy tắc định danh chung cho trình đọc gói, dựng kho và nhập.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;
use uuid::Uuid;

use crate::common::error::AppError;
use crate::foundation::n1_vault::catalog::OBJECT_OWNERS;

use super::invalid;

pub(in crate::foundation::n1_vault) const OBJECTS: &str = "object";

pub(in crate::foundation::n1_vault) fn record_uuid(record: &Value, field: &str) -> Option<Uuid> {
    Uuid::parse_str(record[field].as_str()?).ok()
}

pub(in crate::foundation::n1_vault) enum ObjectOwner {
    Library,
    Field(&'static str),
    Document,
}

// D03 có thể thiếu dòng sổ. Cùng bảng này điều khiển nhận diện và dựng lại dòng sổ.
pub(in crate::foundation::n1_vault) fn object_owner(kind: &str) -> Option<ObjectOwner> {
    Some(match kind {
        "library" => ObjectOwner::Library,
        "story" => ObjectOwner::Field("id"),
        "context" => ObjectOwner::Field("scope_id"),
        "volume" | "chapter" => ObjectOwner::Field("story_id"),
        "doc" | "asset" => ObjectOwner::Field("owner_scope_id"),
        "doc_version" => ObjectOwner::Document,
        _ => return None,
    })
}

pub(in crate::foundation::n1_vault) fn object_kinds<'a>(
    records: impl Iterator<Item = &'a Value>,
) -> BTreeSet<&'a str> {
    records
        .filter(|row| row["kind"] == OBJECTS)
        .filter_map(|row| row["object_kind"].as_str())
        .collect()
}

pub(in crate::foundation::n1_vault) fn namespace<'a>(
    kind: &'a str,
    ledger_kinds: &BTreeSet<&str>,
) -> &'a str {
    if matches!(kind, OBJECTS | "scope")
        || object_owner(kind).is_some()
        || ledger_kinds.contains(kind)
        || OBJECT_OWNERS.iter().any(|(name, _)| *name == kind)
    {
        OBJECTS
    } else {
        kind
    }
}

pub(in crate::foundation::n1_vault) fn record_id_field(kind: &str) -> &str {
    match kind {
        OBJECTS => "object_id",
        "scope" => "scope_id",
        "text_anchor" => "anchor_id",
        "doc_checkpoint" => "checkpoint_id",
        "archive_op" => "op_id",
        "chapter_note" | "doc_note" => "note_id",
        "check_dismissal" => "dismissal_id",
        "format_role_set" => "set_id",
        "relation_evidence" => "evidence_id",
        "policy_exception" => "exception_id",
        "kit_apply" => "apply_id",
        "work_progress" => "progress_id",
        _ => "id",
    }
}

pub(super) fn verify(records: &[Value]) -> Result<BTreeSet<(&str, Uuid)>, AppError> {
    let mut ledger = BTreeMap::new();
    let mut definitions = BTreeSet::new();
    let mut by_kind = BTreeSet::new();
    let kinds = object_kinds(records.iter());
    for record in records {
        let Some(kind) = record["kind"].as_str() else {
            continue;
        };
        let field = record_id_field(kind);
        let Some(id) = record[field].as_str() else {
            continue;
        };
        let uuid =
            Uuid::parse_str(id).map_err(|_| invalid("records/", format!("Invalid ID: {id}")))?;
        let space = namespace(kind, &kinds);
        if kind == OBJECTS || kind == "scope" {
            let kind_field = if kind == OBJECTS {
                "object_kind"
            } else {
                "scope_kind"
            };
            if let Some(described) = record[kind_field].as_str() {
                register_object(&mut ledger, uuid, described)?;
            }
        } else {
            if !definitions.insert((space, uuid)) {
                return Err(duplicate(uuid));
            }
            if space == OBJECTS {
                register_object(&mut ledger, uuid, kind)?;
            }
        }
        if !by_kind.insert((kind, uuid)) && kind == OBJECTS {
            return Err(duplicate(uuid));
        }
    }
    Ok(by_kind)
}

fn register_object<'a>(
    ledger: &mut BTreeMap<Uuid, &'a str>,
    id: Uuid,
    kind: &'a str,
) -> Result<(), AppError> {
    if ledger
        .insert(id, kind)
        .is_some_and(|existing| existing != kind)
    {
        return Err(duplicate(id));
    }
    Ok(())
}

fn duplicate(id: Uuid) -> AppError {
    invalid("records/", format!("Duplicate ID: {id}"))
}
