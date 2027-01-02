//! Đối chiếu gói đã kiểm với đúng một giao dịch đọc của Workspace.

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{Connection, OptionalExtension, Row};
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

use super::{
    ImportLocalState, ImportMatch, ImportPreview, RestoreCodecRegistry,
    apply::{accepted_items, other_library},
    parents::{self, PreviewGroups, child_conflict},
    reconcile::{ImportRows, Reconciliation},
    records::CompareRows,
};
use crate::{
    common::error::AppError,
    foundation::n1_vault::{
        object_registry::read_object,
        package::{
            ExternalEndpoint, VerifiedPackage,
            identity::{OBJECTS, namespace, object_kinds, record_uuid},
            objects::{live_ledger_record, local_module_object},
        },
        storage::{DbFile, Vault},
    },
};

pub(super) fn compare(
    vault: &Vault,
    mut package: VerifiedPackage,
    manifest_digest: &[u8; 32],
    restore: &RestoreCodecRegistry<'_>,
) -> Result<ImportPreview, AppError> {
    vault.read(DbFile::Workspace, |db| {
        let other_library = other_library(db, &package.manifest)?;
        let missing_endpoints =
            missing_endpoints(db, package.manifest.external_endpoints, &package.records)?;
        let mut matches = matches(db, &package.records)?;
        let purged = matches
            .iter()
            .filter(|item| item.local_state == Some(ImportLocalState::Purged))
            .map(|item| (item.kind.as_str(), item.id))
            .collect::<BTreeSet<_>>();
        let mut conflicts = Vec::new();
        let source = parents::source_kinds(&package.records);
        let mut child_groups = PreviewGroups::default();
        let mut module_groups = Vec::new();
        let mut used_fields = BTreeSet::new();
        for (name, ranges) in package.module_ranges {
            let codec = restore
                .get(&name)
                .ok_or_else(|| super::apply::conflict(format!("Restore codec missing: {name}")))?;
            for range in &ranges {
                for record in &package.records[range.clone()] {
                    used_fields.extend(codec.used_field(record));
                    if let Some(parent) = parents::declared_parent(codec, record, &source)? {
                        child_groups.add(parent, &name, record)?;
                    }
                }
            }
            module_groups.push((name, codec, ranges));
        }
        let mut modules = BTreeMap::new();
        for (name, codec, ranges) in module_groups {
            // Đã ghép UUID xong, chuyển từng nhóm sang codec mà không sao chép JSON.
            let mut records = Vec::new();
            for range in ranges {
                for record in &mut package.records[range] {
                    let key = record["kind"].as_str().zip(record_uuid(record, "id"));
                    let include = key.is_none_or(|key| !purged.contains(&key));
                    let record = record.take();
                    if include {
                        records.push(record);
                    }
                }
            }
            if !records.is_empty() {
                conflicts.extend(codec.check_import_conflicts(db, &records, &used_fields)?);
                modules.insert(name, records);
            }
        }
        let child_groups = child_groups.finish();
        package.records.retain(|record| !record.is_null());
        let source = ImportRows {
            core: &package.records,
            modules: &modules,
        };
        let mut probe = CompareRows::default();
        let accepted = accepted_items(db, package.manifest.package_id, manifest_digest)?;
        let mut plan = Reconciliation::inspect(
            db,
            source,
            &BTreeMap::new(),
            &mut probe,
            &accepted,
            restore,
            &|id, _| id,
        )?;
        matches.retain(|item| !plan.unfinished_object(item.id));
        let copy_restrictions = plan.copy_restrictions(db, source)?;
        let mut settled_modules = BTreeMap::new();
        let mut blocked_children = BTreeMap::new();
        let mut settled_groups = BTreeMap::new();
        plan.compare_modules(
            db,
            source,
            restore,
            |_, _| false,
            Some(&mut settled_modules),
        )?;
        let mut groups = plan.compare_child_groups(
            db,
            &mut probe,
            source,
            restore,
            |_| None,
            Some((&mut settled_groups, &mut blocked_children)),
        )?;
        for parent in plan.extra_children(db, source, restore)? {
            groups.insert(parent, false);
            // Giữ đầu Doc không làm con thừa ở máy biến mất.
            settled_groups.remove(&parent);
            settled_modules.remove(&parent.1);
        }
        for item in &mut matches {
            if item.local_state == Some(ImportLocalState::Present)
                && plan.module_comparison(item.id) == Some(super::ImportComparison::Different)
            {
                item.can_reuse = false;
                item.conflict = Some(parents::module_conflict(item.id));
                item.settled_by_keeping = settled_modules.remove(&item.id).unwrap_or_default();
                continue;
            }
            let Some((&parent, &same)) = groups
                .iter()
                .find(|((kind, id), _)| *kind == item.kind.as_str() && *id == item.id)
            else {
                continue;
            };
            if !same {
                item.can_reuse = false;
                item.conflict = Some(child_conflict(parent));
                item.settled_by_keeping = settled_groups.remove(&parent).unwrap_or_default();
            }
        }

        let summary = super::items::PreviewRows {
            rows: source,
            scope: package.manifest.scope,
            matches: &matches,
            restrictions: &copy_restrictions,
            conflicts: &conflicts,
            blocked_children,
        }
        .summarize(db, &plan, &mut probe, restore)?;
        Ok(ImportPreview {
            story_title: summary.story_title,
            package_utc_ms: package.manifest.created_utc_ms,
            new_count: summary.new_count,
            same_count: summary.same_count,
            kind_counts: summary.kind_counts,
            items: summary.items,
            pulled_items: summary.pulled_items,
            story_copy_blocked: summary.story_copy_blocked,
            other_library,
            copy_restrictions,
            conflicts,
            scope: package.manifest.scope,
            snapshot_commit_seq: package.manifest.snapshot_commit_seq,
            missing_endpoints,
            matches,
            child_groups,
            unsupported_codecs: package.unsupported_codecs,
        })
    })
}

fn missing_endpoints(
    db: &Connection,
    endpoints: Vec<ExternalEndpoint>,
    records: &[Value],
) -> Result<Vec<ExternalEndpoint>, AppError> {
    let mut missing = Vec::new();
    let mut seen = BTreeSet::new();
    for endpoint in endpoints {
        if !seen.insert((endpoint.id, endpoint.kind.clone())) {
            continue;
        }
        let present = read_object(db, endpoint.id)?.is_some_and(|object| {
            object.kind == endpoint.kind && object.import_state() == Some(ImportLocalState::Present)
        });
        if !present {
            missing.push(endpoint);
        }
    }
    let ledger_kinds = object_kinds(records.iter());
    let mut live_in_package = BTreeSet::new();
    for record in records {
        if live_ledger_record(record)
            && let (Some(kind), Some(id)) = (
                record["object_kind"].as_str(),
                record_uuid(record, "object_id"),
            )
        {
            live_in_package.insert((id, kind));
        } else if let Some(kind) = record["kind"].as_str()
            && kind != OBJECTS
            && kind != "scope"
            && namespace(kind, &ledger_kinds) == OBJECTS
            && let Some(id) = record_uuid(record, "id")
        {
            live_in_package.insert((id, kind));
        }
    }
    for record in records
        .iter()
        .filter(|record| record["kind"] == "scope_shared_ref")
    {
        let (Some(id), Some(kind)) = (
            record_uuid(record, "object_id"),
            record["object_kind"].as_str(),
        ) else {
            continue;
        };
        let local_state = read_object(db, id)?.and_then(|object| {
            (object.kind == kind)
                .then(|| object.import_state())
                .flatten()
        });
        if local_state == Some(ImportLocalState::Present) {
            continue;
        }
        if local_state != Some(ImportLocalState::Purged) && live_in_package.contains(&(id, kind)) {
            continue;
        }
        if !seen.insert((id, kind.to_owned())) {
            continue;
        }
        missing.push(ExternalEndpoint {
            id,
            kind: kind.to_owned(),
            reason: "Endpoint is outside the selected scope".to_owned(),
        });
    }
    Ok(missing)
}

fn matches(db: &Connection, records: &[Value]) -> Result<Vec<ImportMatch>, AppError> {
    let mut revision = db.prepare_cached(
        "SELECT doc_id, version_id, context_id, content_key, parent_revision_id,
                save_kind, is_content_write, saved_utc_ms
         FROM doc_revisions WHERE revision_id = ?1",
    )?;
    let mut shared_stories = db.prepare_cached(
        "SELECT r.using_scope_id FROM scope_shared_refs r JOIN stories s
           ON s.story_id = r.using_scope_id WHERE r.object_id = ?1 ORDER BY r.using_scope_id",
    )?;
    let mut matches = Vec::new();
    let ledger_kinds = object_kinds(records.iter());
    for record in records {
        let Some(key) = record.get("id") else {
            continue;
        };
        let id = key
            .as_str()
            .and_then(|id| Uuid::parse_str(id).ok())
            .ok_or_else(|| AppError::new("io.unreadable").with_detail("Invalid record ID"))?;
        let kind = record["kind"].as_str().unwrap_or_default();
        if kind == "doc_revision" {
            let incoming: RevisionPayload =
                serde_json::from_value(record.clone()).map_err(|error| {
                    AppError::new("io.unreadable")
                        .with_detail(format!("Invalid revision {id}: {error}"))
                })?;
            if let Some(local) = revision
                .query_row([id.as_bytes()], RevisionPayload::from_row)
                .optional()?
            {
                let can_reuse = local == incoming;
                matches.push(ImportMatch {
                    id,
                    kind: kind.to_owned(),
                    can_reuse,
                    conflict: (!can_reuse).then(|| {
                        AppError::new("conflict.state")
                            .with_detail(json!({"kind": "identity"}).to_string())
                    }),
                    using_stories: Vec::new(),
                    local_state: Some(ImportLocalState::Present),
                    settled_by_keeping: Vec::new(),
                });
            }
        } else if namespace(kind, &ledger_kinds) == OBJECTS {
            let local = if kind == OBJECTS {
                read_object(db, id)?
            } else {
                local_module_object(db, record)?
            };
            let Some(local) = local else { continue };
            let using_stories = shared_stories
                .query_map([id.as_bytes()], |row| Ok(Uuid::from_bytes(row.get(0)?)))?
                .collect::<Result<Vec<_>, _>>()?;
            matches.push(ImportMatch {
                id,
                kind: record["object_kind"].as_str().unwrap_or(kind).to_owned(),
                can_reuse: false,
                conflict: None,
                using_stories,
                local_state: local.import_state(),
                settled_by_keeping: Vec::new(),
            });
        }
    }
    Ok(matches)
}

#[derive(Deserialize, PartialEq, Eq)]
struct RevisionPayload {
    doc_id: Uuid,
    version_id: Uuid,
    context_id: Uuid,
    content_key: String,
    parent_revision_id: Option<Uuid>,
    save_kind: String,
    is_content_write: i64,
    saved_utc_ms: i64,
}

impl RevisionPayload {
    fn from_row(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            doc_id: Uuid::from_bytes(row.get(0)?),
            version_id: Uuid::from_bytes(row.get(1)?),
            context_id: Uuid::from_bytes(row.get(2)?),
            content_key: row.get(3)?,
            parent_revision_id: row.get::<_, Option<[u8; 16]>>(4)?.map(Uuid::from_bytes),
            save_kind: row.get(5)?,
            is_content_write: row.get(6)?,
            saved_utc_ms: row.get(7)?,
        })
    }
}
