//! Hòa giải danh tính, đầu Doc và phạm vi ID của bản sao.

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{Connection, OptionalExtension, Transaction};
use serde_json::Value;
use uuid::Uuid;

use super::{
    super::package::RestorePackage,
    ImportDecision,
    records::{CompareRows, Match, object_exists, require_uuid, text, unreadable, uuid},
};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ContextId, DocId},
    },
    foundation::n4_versions::{ContentBlob, read_working_revision, write_revision},
};

pub(super) struct Reconciliation<'a> {
    decisions: &'a BTreeMap<Uuid, ImportDecision>,
    copies: BTreeMap<Uuid, Uuid>,
    library_aliases: BTreeMap<Uuid, Uuid>,
    chapters: BTreeMap<Uuid, Uuid>,
    blocked_docs: BTreeSet<Uuid>,
    changed_docs: BTreeSet<Uuid>,
    revision_docs: BTreeMap<Uuid, Uuid>,
    identity_conflicts: BTreeSet<Uuid>,
    module_ids: BTreeSet<Uuid>,
    existing_modules: BTreeSet<Uuid>,
}

impl<'a> Reconciliation<'a> {
    pub(super) fn inspect(
        db: &Connection,
        source: &RestorePackage,
        decisions: &'a BTreeMap<Uuid, ImportDecision>,
        probe: &mut CompareRows,
    ) -> Result<Self, AppError> {
        let records = &source.package.records;
        let chapters = records
            .iter()
            .filter(|record| record["kind"] == "chapter_doc")
            .filter_map(|record| Some((uuid(record, "doc_id")?, uuid(record, "chapter_id")?)))
            .collect::<BTreeMap<_, _>>();
        let mut plan = Self {
            decisions,
            copies: decisions
                .iter()
                .filter(|(_, decision)| **decision == ImportDecision::Copy)
                .map(|(id, _)| (*id, Uuid::new_v4()))
                .collect(),
            library_aliases: library_aliases(db, records)?,
            chapters,
            blocked_docs: BTreeSet::new(),
            changed_docs: BTreeSet::new(),
            revision_docs: BTreeMap::new(),
            identity_conflicts: BTreeSet::new(),
            module_ids: BTreeSet::new(),
            existing_modules: BTreeSet::new(),
        };
        for record in source.module_records.values().flatten() {
            let id = require_uuid(record, "id")?;
            plan.module_ids.insert(id);
            if object_exists(db, id)? {
                plan.existing_modules.insert(id);
            }
        }
        // Nhận diện xung đột trên ID nguồn trước khi xét ánh xạ sao chép.
        for record in records
            .iter()
            .filter(|record| record["kind"] == "doc_revision")
        {
            let id = require_uuid(record, "id")?;
            let doc = require_uuid(record, "doc_id")?;
            plan.revision_docs.insert(id, doc);
            if probe.compare(db, record)?.state == Match::Different {
                plan.identity_conflicts.insert(id);
                plan.blocked_docs.insert(doc);
            }
        }
        for record in records.iter().filter(|record| record["kind"] == "doc_head") {
            if probe.compare(db, record)?.state == Match::Different {
                plan.changed_docs.insert(require_uuid(record, "doc_id")?);
            }
        }
        // Phạm vi sở hữu phải đóng trước khi đổi bất kỳ tham chiếu nào.
        plan.extend_copies(
            records
                .iter()
                .chain(source.module_records.values().flatten()),
        );
        Ok(plan)
    }

    fn extend_copies<'r>(&mut self, records: impl Iterator<Item = &'r Value>) {
        let mut children = BTreeMap::<Uuid, Vec<Uuid>>::new();
        for (&doc, &chapter) in &self.chapters {
            children.entry(chapter).or_default().push(doc);
        }
        for record in records {
            let child = uuid(record, "id")
                .or_else(|| uuid(record, "object_id"))
                .or_else(|| uuid(record, "anchor_id").filter(|_| record["kind"] == "text_anchor"))
                .or_else(|| {
                    uuid(record, "checkpoint_id").filter(|_| record["kind"] == "doc_checkpoint")
                });
            let parent = match record["kind"].as_str() {
                Some("object" | "doc" | "asset") => uuid(record, "owner_scope_id"),
                Some("context") => uuid(record, "scope_id"),
                Some("volume" | "chapter") => uuid(record, "story_id"),
                Some("doc_version" | "doc_revision" | "text_anchor" | "doc_checkpoint") => {
                    uuid(record, "doc_id")
                }
                _ => uuid(record, "owner_scope_id"),
            };
            if let (Some(parent), Some(child)) = (parent, child) {
                children.entry(parent).or_default().push(child);
            }
        }
        let mut pending = self.copies.keys().copied().collect::<Vec<_>>();
        while let Some(id) = pending.pop() {
            for child in children.get(&id).into_iter().flatten() {
                if let std::collections::btree_map::Entry::Vacant(entry) = self.copies.entry(*child)
                {
                    entry.insert(Uuid::new_v4());
                    pending.push(*child);
                }
            }
        }
    }

    pub(super) fn previously_had_module(&self, id: Uuid) -> bool {
        self.existing_modules.contains(&id)
    }

    pub(super) fn refers_to_module(&self, record: &Value) -> bool {
        // Bản ghi sổ có thể được đặt trước. Quan hệ tới phần chi tiết đi sau codec.
        record["kind"] != "object"
            && record.as_object().is_some_and(|fields| {
                fields.iter().any(|(field, value)| {
                    is_reference(field)
                        && value
                            .as_str()
                            .and_then(|value| Uuid::parse_str(value).ok())
                            .is_some_and(|id| self.module_ids.contains(&id))
                })
            })
    }

    pub(super) fn remap(&self, record: &Value) -> Value {
        let mut copy = record.clone();
        if let Some(fields) = copy.as_object_mut() {
            for (field, value) in fields {
                if is_reference(field)
                    && let Some(id) = value.as_str().and_then(|value| Uuid::parse_str(value).ok())
                    && let Some(new) = self
                        .library_aliases
                        .get(&id)
                        .or_else(|| self.copies.get(&id))
                {
                    *value = Value::String(new.to_string());
                }
            }
        }
        copy
    }

    pub(super) fn is_copy(&self, record: &Value) -> bool {
        record.as_object().is_some_and(|fields| {
            fields.keys().any(|field| {
                is_reference(field)
                    && uuid(record, field).is_some_and(|id| self.copies.contains_key(&id))
            })
        })
    }

    pub(super) fn targets_local_library(&self, record: &Value) -> bool {
        let field = match record["kind"].as_str() {
            Some("object") => "object_id",
            Some("scope") => "scope_id",
            Some("library" | "context") => "id",
            _ => "target_id",
        };
        uuid(record, field).is_some_and(|id| self.library_aliases.contains_key(&id))
    }

    pub(super) fn decision(&self, id: Uuid) -> Option<ImportDecision> {
        self.decisions.get(&id).copied()
    }

    pub(super) fn doc_decision(&self, doc: Uuid) -> Option<ImportDecision> {
        self.decision(doc).or_else(|| {
            self.chapters
                .get(&doc)
                .and_then(|chapter| self.decision(*chapter))
        })
    }

    pub(super) fn identity_conflict(&self, record: &Value) -> bool {
        (record["kind"] == "doc_revision"
            && uuid(record, "id").is_some_and(|id| self.identity_conflicts.contains(&id)))
            || self
                .document(record)
                .is_some_and(|doc| self.blocked_docs.contains(&doc))
    }

    pub(super) fn changed_document(&self, record: &Value) -> Option<Uuid> {
        self.document(record)
            .filter(|doc| self.changed_docs.contains(doc))
    }

    fn document(&self, record: &Value) -> Option<Uuid> {
        uuid(record, "doc_id")
            .or_else(|| {
                (record["kind"] == "doc")
                    .then(|| uuid(record, "id"))
                    .flatten()
            })
            .or_else(|| {
                uuid(record, "revision_id").and_then(|id| self.revision_docs.get(&id).copied())
            })
    }
}

fn library_aliases(db: &Connection, records: &[Value]) -> Result<BTreeMap<Uuid, Uuid>, AppError> {
    let source = records
        .iter()
        .find(|record| record["kind"] == "scope" && record["scope_kind"] == "library")
        .map(|record| require_uuid(record, "scope_id"))
        .transpose()?;
    let target: Option<[u8; 16]> = db
        .query_row(
            "SELECT scope_id FROM scopes WHERE scope_kind = 'library'",
            [],
            |row| row.get(0),
        )
        .optional()?;
    let (Some(source), Some(target)) = (source, target.map(Uuid::from_bytes)) else {
        return Ok(BTreeMap::new());
    };
    if source == target {
        return Ok(BTreeMap::new());
    }
    let mut aliases = BTreeMap::from([(source, target)]);
    if let Some(context) = records.iter().find(|record| {
        record["kind"] == "context"
            && record["context_kind"] == "library"
            && uuid(record, "scope_id") == Some(source)
    }) {
        let target_context: Option<[u8; 16]> = db
            .query_row(
                "SELECT context_id FROM contexts WHERE scope_id = ?1 AND context_kind = 'library'",
                [target.as_bytes()],
                |row| row.get(0),
            )
            .optional()?;
        if let Some(id) = target_context {
            aliases.insert(require_uuid(context, "id")?, Uuid::from_bytes(id));
        }
    }
    Ok(aliases)
}

pub(super) fn apply_head(
    tx: &Transaction<'_>,
    record: &Value,
    source: &RestorePackage,
    now: UtcMs,
) -> Result<Option<Uuid>, AppError> {
    let context = require_uuid(record, "context_id")?;
    let doc = require_uuid(record, "doc_id")?;
    let incoming = require_uuid(record, "working_revision_id")?;
    let content_key = source
        .package
        .records
        .iter()
        .find(|record| record["kind"] == "doc_revision" && uuid(record, "id") == Some(incoming))
        .map(|record| text(record, "content_key"))
        .transpose()?
        .ok_or_else(|| unreadable(format!("Missing content of revision {incoming}")))?;
    let content = source
        .package
        .content
        .get(content_key)
        .ok_or_else(|| unreadable(format!("Missing content {content_key}")))?;
    let current = read_working_revision(tx, ContextId(context), DocId(doc))?;
    if current.content_key == content_key {
        return Ok(None);
    }
    let new = Uuid::new_v4();
    let blob = ContentBlob::from_content(content.clone())?;
    if blob.key() != content_key {
        return Err(unreadable(format!("Mismatched content key: {content_key}")));
    }
    write_revision(tx, &current, new, &blob, "import", now)?;
    Ok(Some(new))
}

fn is_reference(field: &str) -> bool {
    field == "id"
        || field.ends_with("_id")
        || matches!(field, "reason_ref" | "source_ref" | "target_ref")
}
