//! Đối chiếu gói đã kiểm với đúng một giao dịch đọc của Workspace.

use rusqlite::{Connection, OptionalExtension, Row, params};
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

use super::{ImportMatch, ImportPreview, RestoreCodecRegistry};
use crate::{
    common::error::AppError,
    foundation::n1_vault::{
        package::{
            ExternalEndpoint, VerifiedPackage,
            identity::{OBJECTS, namespace, object_kinds},
        },
        storage::{DbFile, Vault},
    },
};

pub(super) fn compare(
    vault: &Vault,
    mut package: VerifiedPackage,
    restore: &RestoreCodecRegistry<'_>,
) -> Result<ImportPreview, AppError> {
    vault.read(DbFile::Workspace, |db| {
        let missing_endpoints = missing_endpoints(db, package.manifest.external_endpoints)?;
        let matches = matches(db, &package.records)?;
        let mut conflicts = Vec::new();
        let source = super::parents::source_kinds(&package.records);
        let mut child_groups = super::parents::PreviewGroups::default();
        let mut module_groups = Vec::new();
        for (name, ranges) in package.module_ranges {
            let codec = restore
                .get(&name)
                .ok_or_else(|| super::apply::conflict(format!("Restore codec missing: {name}")))?;
            for range in &ranges {
                for record in &package.records[range.clone()] {
                    if let Some(parent) = super::parents::declared_parent(codec, record, &source)? {
                        child_groups.add(parent, &name, record)?;
                    }
                }
            }
            module_groups.push((codec, ranges));
        }
        for (codec, ranges) in module_groups {
            // Đã ghép UUID xong, chuyển từng nhóm sang codec mà không sao chép JSON.
            let mut records = Vec::new();
            for range in ranges {
                records.extend(package.records[range].iter_mut().map(Value::take));
            }
            conflicts.extend(codec.check_conflicts(db, &records)?);
        }
        Ok(ImportPreview {
            conflicts,
            scope: package.manifest.scope,
            snapshot_commit_seq: package.manifest.snapshot_commit_seq,
            missing_endpoints,
            matches,
            child_groups: child_groups.finish(),
            unsupported_codecs: package.unsupported_codecs,
        })
    })
}

fn missing_endpoints(
    db: &Connection,
    endpoints: Vec<ExternalEndpoint>,
) -> Result<Vec<ExternalEndpoint>, AppError> {
    let mut lookup = db.prepare_cached(
        "SELECT EXISTS (SELECT 1 FROM objects WHERE object_id = ?1 AND kind = ?2
                        AND presence = 'present' AND lifecycle <> 'purged_stub')",
    )?;
    let mut missing = Vec::new();
    for endpoint in endpoints {
        let present: bool = lookup
            .query_row(params![endpoint.id.as_bytes(), endpoint.kind], |row| {
                row.get(0)
            })?;
        if !present {
            missing.push(endpoint);
        }
    }
    Ok(missing)
}

fn matches(db: &Connection, records: &[Value]) -> Result<Vec<ImportMatch>, AppError> {
    let mut revision = db.prepare_cached(
        "SELECT doc_id, version_id, context_id, content_key, parent_revision_id,
                save_kind, is_content_write, saved_utc_ms
         FROM doc_revisions WHERE revision_id = ?1",
    )?;
    let mut object = db.prepare_cached("SELECT kind FROM objects WHERE object_id = ?1")?;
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
                });
            }
        } else if namespace(kind, &ledger_kinds) == OBJECTS
            && object
                .query_row([id.as_bytes()], |row| row.get::<_, String>(0))
                .optional()?
                .is_some()
        {
            let using_stories = shared_stories
                .query_map([id.as_bytes()], |row| Ok(Uuid::from_bytes(row.get(0)?)))?
                .collect::<Result<Vec<_>, _>>()?;
            matches.push(ImportMatch {
                id,
                kind: record["object_kind"].as_str().unwrap_or(kind).to_owned(),
                can_reuse: false,
                conflict: None,
                using_stories,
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
