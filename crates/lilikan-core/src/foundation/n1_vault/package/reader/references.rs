//! Kiểm các đầu và đích bắt buộc của những bản ghi đã đọc.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use super::{DecodedContent, invalid};
use crate::{
    common::error::AppError,
    foundation::n1_vault::package::{PackageManifest, PackageScope},
};

pub(super) fn verify(
    manifest: &PackageManifest,
    records: &[Value],
    content: &DecodedContent<'_>,
    assets: &BTreeSet<&str>,
) -> Result<(), AppError> {
    let mut docs = BTreeSet::new();
    let mut contexts = BTreeSet::new();
    let mut scope_kinds = BTreeMap::new();
    let mut versions = BTreeMap::new();
    let mut revisions = BTreeMap::new();
    let mut referenced_content = BTreeSet::new();
    let mut tips = BTreeSet::new();
    let mut heads = BTreeSet::new();
    let mut asset_ids = BTreeSet::new();
    let mut asset_versions = BTreeSet::new();
    for record in records {
        let kind = required(record, "kind")?;
        match kind {
            "scope" => {
                scope_kinds.insert(
                    required(record, "scope_id")?,
                    required(record, "scope_kind")?,
                );
            }
            "doc" => {
                docs.insert(required(record, "id")?);
            }
            "context" => {
                contexts.insert(required(record, "id")?);
            }
            "doc_version" => {
                versions.insert(required(record, "id")?, required(record, "doc_id")?);
            }
            "doc_revision" => {
                let id = required(record, "id")?;
                let doc = required(record, "doc_id")?;
                let version = required(record, "version_id")?;
                let context = required(record, "context_id")?;
                revisions.insert(id, (doc, version, context));
                let key = required(record, "content_key")?;
                referenced_content.insert(key);
                if !content.contains_key(key) {
                    return Err(invalid(
                        "content/",
                        format!("Missing required content: {key}"),
                    ));
                }
            }
            "doc_version_tip" => {
                if !tips.insert((
                    required(record, "context_id")?,
                    required(record, "doc_id")?,
                    required(record, "version_id")?,
                )) {
                    return Err(invalid("records/documents", "Duplicate version tip"));
                }
            }
            "doc_head" => {
                if !heads.insert((required(record, "doc_id")?, required(record, "context_id")?)) {
                    return Err(invalid("records/documents", "Duplicate document head"));
                }
            }
            "asset" | "asset_version" => {
                let hash = required(record, "sha256")?;
                if !assets.contains(hash) {
                    return Err(invalid(
                        "assets/",
                        format!("Missing required asset: {hash}"),
                    ));
                }
                let id = if kind == "asset" {
                    required(record, "id")?
                } else {
                    required(record, "asset_id")?
                };
                if kind == "asset" {
                    asset_ids.insert(id);
                }
                let ver = record["ver"]
                    .as_u64()
                    .ok_or_else(|| invalid("records/assets", "Missing asset version"))?;
                if !asset_versions.insert((id, ver)) {
                    return Err(invalid(
                        "records/assets",
                        format!("Duplicate version: {id}/{ver}"),
                    ));
                }
            }
            _ => {}
        }
    }
    if let Some((key, (_, file))) = content
        .iter()
        .find(|(key, _)| !referenced_content.contains(key.as_str()))
    {
        return Err(invalid(file, format!("Unreferenced content row: {key}")));
    }
    verify_archive_groups(records)?;
    let scope_found = match manifest.scope {
        PackageScope::Story(id) => records
            .iter()
            .any(|r| r["kind"] == "story" && r["id"] == id.to_string()),
        PackageScope::LibraryItem(id) => docs.contains(id.to_string().as_str()),
        PackageScope::Library => records.iter().any(|r| r["kind"] == "library"),
    };
    if !scope_found {
        return Err(invalid("manifest.json", "Missing selected scope"));
    }
    let docs_with_heads: BTreeSet<_> = heads.iter().map(|(doc, _)| *doc).collect();
    if let Some(doc) = docs.difference(&docs_with_heads).next() {
        return Err(invalid(
            "records/documents",
            format!("Missing required head: {doc}"),
        ));
    }
    for (id, &(doc, version, context)) in &revisions {
        if !docs.contains(doc) || versions.get(version) != Some(&doc) || !contexts.contains(context)
        {
            return Err(invalid(
                "records/documents",
                format!("Missing target of revision: {id}"),
            ));
        }
    }
    for record in records {
        match required(record, "kind")? {
            "doc_head" | "doc_version_tip" => {
                let doc = required(record, "doc_id")?;
                let context = required(record, "context_id")?;
                let head = record["kind"] == "doc_head";
                let rev = required(
                    record,
                    if head {
                        "working_revision_id"
                    } else {
                        "revision_id"
                    },
                )?;
                let version = required(
                    record,
                    if head {
                        "main_version_id"
                    } else {
                        "version_id"
                    },
                )?;
                if !contexts.contains(context)
                    || !tips.contains(&(context, doc, version))
                    || !revisions
                        .get(rev)
                        .is_some_and(|entry| entry.0 == doc && (head || entry.1 == version))
                {
                    return Err(invalid(
                        "records/documents",
                        format!("Invalid head or tip: {doc}/{rev}"),
                    ));
                }
            }
            "doc_checkpoint" | "doc_pin" | "branch_fork_head" | "anchor_revision" => {
                let rev = required(record, "revision_id")?;
                if !revisions.contains_key(rev)
                    || record["doc_id"]
                        .as_str()
                        .is_some_and(|id| revisions[rev].0 != id)
                {
                    return Err(invalid(
                        "records/documents",
                        format!("Missing retained revision: {rev}"),
                    ));
                }
            }
            "doc_version" => {
                let doc = required(record, "doc_id")?;
                if !docs.contains(doc) {
                    return Err(invalid(
                        "records/documents",
                        format!("Missing parent document: {doc}"),
                    ));
                }
                if let Some(rev) = record["source_revision_id"].as_str()
                    && revisions
                        .get(rev)
                        .is_none_or(|entry| Some(entry.0) != record["doc_id"].as_str())
                {
                    return Err(invalid(
                        "records/documents",
                        format!("Missing source revision: {rev}"),
                    ));
                }
            }
            "asset_use" | "asset_version" | "content_asset" => {
                let id = required(record, "asset_id")?;
                if !asset_ids.contains(id)
                    || record["pinned_ver"]
                        .as_u64()
                        .is_some_and(|ver| !asset_versions.contains(&(id, ver)))
                {
                    return Err(invalid(
                        "records/assets",
                        format!("Missing required asset ID: {id}"),
                    ));
                }
            }
            "scope_shared_ref" => {
                let using_scope = required(record, "using_scope_id")?;
                if scope_kinds
                    .get(using_scope)
                    .is_some_and(|kind| *kind != "story")
                {
                    return Err(invalid(
                        "records/references",
                        format!("Shared reference scope must be a story: {using_scope}"),
                    ));
                }
            }
            _ => {}
        }
        if let Some(id) = record["cover_asset_id"].as_str()
            && !asset_ids.contains(id)
        {
            return Err(invalid(
                "records/assets",
                format!("Missing cover asset ID: {id}"),
            ));
        }
    }
    Ok(())
}

fn verify_archive_groups(records: &[Value]) -> Result<(), AppError> {
    let mut objects = BTreeMap::new();
    let mut operations = BTreeMap::new();
    let mut items = BTreeMap::new();
    for record in records {
        match required(record, "kind")? {
            "object" => {
                let id = required(record, "object_id")?;
                let op = record["archive_op_id"].as_str();
                let lifecycle = required(record, "lifecycle")?;
                if (lifecycle == "archived") != op.is_some() || objects.insert(id, op).is_some() {
                    return Err(invalid(
                        "records/core",
                        format!("Invalid object lifecycle: {id}"),
                    ));
                }
            }
            "archive_op" => {
                let id = required(record, "op_id")?;
                let root = required(record, "root_object_id")?;
                if record["op_kind"] != "archive" || operations.insert(id, root).is_some() {
                    return Err(invalid(
                        "records/references",
                        format!("Invalid archive operation: {id}"),
                    ));
                }
            }
            "archive_op_item" => {
                let id = required(record, "op_id")?;
                let object = required(record, "object_id")?;
                let role = required(record, "item_role")?;
                if items.insert((id, object), role).is_some() {
                    return Err(invalid(
                        "records/references",
                        format!("Duplicate archive item: {id}/{object}"),
                    ));
                }
            }
            _ => {}
        }
    }
    for (&op, &root) in &operations {
        if items.get(&(op, root)) != Some(&"root") {
            return Err(invalid(
                "records/references",
                format!("Missing archive root: {op}/{root}"),
            ));
        }
    }
    for (&(op, member), &role) in &items {
        if !objects.contains_key(member)
            || operations
                .get(op)
                .is_none_or(|root| role != if *root == member { "root" } else { "child" })
        {
            return Err(invalid(
                "records/references",
                format!("Invalid archive item: {op}/{member}"),
            ));
        }
    }
    for (object, op) in objects {
        if let Some(op) = op
            && !items.contains_key(&(op, object))
        {
            return Err(invalid(
                "records/references",
                format!("Missing archive item: {op}/{object}"),
            ));
        }
    }
    Ok(())
}

fn required<'a>(record: &'a Value, key: &str) -> Result<&'a str, AppError> {
    record
        .get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| invalid("records/", format!("Missing required field: {key}")))
}
