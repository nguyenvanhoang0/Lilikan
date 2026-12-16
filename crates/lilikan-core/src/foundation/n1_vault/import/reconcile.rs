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
    foundation::n4_versions::{ContentBlob, find_revision, read_working_revision, write_revision},
};

pub(super) type AcceptedHeads = BTreeMap<String, BTreeSet<Uuid>>;

pub(super) struct Reconciliation<'a> {
    decisions: &'a BTreeMap<Uuid, ImportDecision>,
    copies: BTreeMap<Uuid, Uuid>,
    library_aliases: BTreeMap<Uuid, Uuid>,
    chapters: BTreeMap<Uuid, Uuid>,
    blocked_docs: BTreeSet<Uuid>,
    changed_heads: BTreeMap<Uuid, BTreeSet<Uuid>>,
    reused_heads: BTreeMap<(Uuid, Uuid), ReusedHead>,
    revision_docs: BTreeMap<Uuid, (Uuid, Uuid)>,
    identity_conflicts: BTreeSet<Uuid>,
    module_ids: BTreeSet<Uuid>,
    existing_modules: BTreeSet<Uuid>,
}

struct ReusedHead {
    source_revision: Uuid,
    local_revision: Uuid,
    local_version: Uuid,
    across_versions: bool,
}

impl<'a> Reconciliation<'a> {
    pub(super) fn inspect(
        db: &Connection,
        source: &RestorePackage,
        decisions: &'a BTreeMap<Uuid, ImportDecision>,
        probe: &mut CompareRows,
        accepted: &AcceptedHeads,
        copy_id: &impl Fn(Uuid) -> Uuid,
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
                .map(|(id, _)| (*id, copy_id(*id)))
                .collect(),
            library_aliases: library_aliases(db, records)?,
            chapters,
            blocked_docs: BTreeSet::new(),
            changed_heads: BTreeMap::new(),
            reused_heads: BTreeMap::new(),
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
        let mut revisions = BTreeMap::new();
        // Nhận diện xung đột trên ID nguồn trước khi xét ánh xạ sao chép.
        for record in records
            .iter()
            .filter(|record| record["kind"] == "doc_revision")
        {
            let id = require_uuid(record, "id")?;
            let doc = require_uuid(record, "doc_id")?;
            let context = require_uuid(record, "context_id")?;
            plan.revision_docs.insert(id, (doc, context));
            revisions.insert(id, record);
            if probe.compare(db, record)?.state == Match::Different {
                plan.identity_conflicts.insert(id);
                plan.blocked_docs.insert(doc);
            }
        }
        for record in records.iter().filter(|record| record["kind"] == "doc_head") {
            let doc = require_uuid(record, "doc_id")?;
            let context = require_uuid(record, "context_id")?;
            if plan.blocked_docs.contains(&doc) {
                continue;
            }
            let target = plan.remap(record);
            let comparison = probe.compare(db, &target)?;
            if comparison.state != Match::Different {
                continue;
            }
            let key = if target == *record {
                comparison.key
            } else {
                probe.compare(db, record)?.key
            };
            let revision = require_uuid(record, "working_revision_id")?;
            let incoming = revisions
                .get(&revision)
                .ok_or_else(|| missing_revision(revision))?;
            let reused =
                equivalent_working_revision(db, probe, target, incoming, accepted.get(&key))?;
            // Khi nhận vào phiên bản đích, chỉ đầu đã nhận được dùng lại.
            // Những hàng lịch sử của phiên bản nguồn vẫn cần quyết định của lượt nhập.
            if reused.as_ref().is_none_or(|head| head.across_versions) {
                plan.changed_heads.entry(doc).or_default().insert(context);
            }
            if let Some(reused) = reused {
                plan.reused_heads.insert((doc, context), reused);
            }
        }
        // Phạm vi sở hữu phải đóng trước khi đổi bất kỳ tham chiếu nào.
        plan.extend_copies(
            records
                .iter()
                .chain(source.module_records.values().flatten()),
            copy_id,
        );
        Ok(plan)
    }

    fn extend_copies<'r>(
        &mut self,
        records: impl Iterator<Item = &'r Value>,
        copy_id: &impl Fn(Uuid) -> Uuid,
    ) {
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
                    entry.insert(copy_id(*child));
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

    pub(super) fn record_decision(&self, original: &Value) -> Option<ImportDecision> {
        match original["kind"].as_str() {
            Some("doc") => self.doc_decision(uuid(original, "id")?),
            Some("chapter_placement") => self.decision(uuid(original, "chapter_id")?),
            _ => self.decision(uuid(original, "id")?),
        }
    }

    pub(super) fn identity_conflict(&self, record: &Value) -> bool {
        (record["kind"] == "doc_revision"
            && uuid(record, "id").is_some_and(|id| self.identity_conflicts.contains(&id)))
            || self
                .document(record)
                .is_some_and(|doc| self.blocked_docs.contains(&doc))
    }

    pub(super) fn reused_working_target(
        &self,
        db: &Connection,
        probe: &mut CompareRows,
        original: &Value,
        target: &Value,
    ) -> Result<Option<Uuid>, AppError> {
        let address = uuid(original, "doc_id").zip(uuid(original, "context_id"));
        let Some(reused) = address.and_then(|address| self.reused_heads.get(&address)) else {
            return Ok(None);
        };
        Ok(match original["kind"].as_str() {
            Some("doc_revision") if uuid(original, "id") == Some(reused.source_revision) => {
                Some(reused.local_revision)
            }
            Some("doc_head")
                if uuid(original, "working_revision_id") == Some(reused.source_revision) =>
            {
                Some(reused.local_revision)
            }
            Some("doc_version_tip")
                if uuid(original, "revision_id") == Some(reused.source_revision) =>
            {
                // Chỉ dùng lại tip nếu nó vẫn trỏ tới đúng đầu đã đối chiếu.
                let mut tip = target.clone();
                tip["version_id"] = Value::String(reused.local_version.to_string());
                tip["revision_id"] = Value::String(reused.local_revision.to_string());
                if probe.compare(db, &tip)?.state == Match::Same {
                    uuid(target, "doc_id")
                } else {
                    None
                }
            }
            _ => None,
        })
    }

    pub(super) fn missing_reused_revision_dependency(
        &self,
        db: &Connection,
        record: &Value,
    ) -> Result<Option<Uuid>, AppError> {
        let Some(revision) = uuid(record, "revision_id") else {
            return Ok(None);
        };
        let Some((doc, context)) = self.revision_address(record) else {
            return Ok(None);
        };
        let equivalent = self.reused_heads.get(&(doc, context)).is_some_and(|head| {
            head.source_revision == revision && head.local_revision != revision
        });
        // Dùng lại nội dung không đổi ID của mốc hay tham chiếu lịch sử đi kèm gói.
        Ok((equivalent && find_revision(db, revision)?.is_none()).then_some(doc))
    }

    pub(super) fn changed_document(&self, record: &Value) -> Option<Uuid> {
        let doc = self.document(record)?;
        let contexts = self.changed_heads.get(&doc)?;
        let context = uuid(record, "context_id")
            .or_else(|| self.revision_address(record).map(|(_, context)| context));
        context
            .is_none_or(|context| contexts.contains(&context))
            .then_some(doc)
    }

    fn document(&self, record: &Value) -> Option<Uuid> {
        uuid(record, "doc_id")
            .or_else(|| {
                (record["kind"] == "doc")
                    .then(|| uuid(record, "id"))
                    .flatten()
            })
            .or_else(|| self.revision_address(record).map(|(doc, _)| doc))
    }

    fn revision_address(&self, record: &Value) -> Option<(Uuid, Uuid)> {
        uuid(record, "revision_id").and_then(|id| self.revision_docs.get(&id).copied())
    }
}

fn equivalent_working_revision(
    db: &Connection,
    probe: &mut CompareRows,
    mut head: Value,
    incoming: &Value,
    accepted: Option<&BTreeSet<Uuid>>,
) -> Result<Option<ReusedHead>, AppError> {
    let context = ContextId(require_uuid(&head, "context_id")?);
    let doc = DocId(require_uuid(&head, "doc_id")?);
    let local = read_working_revision(db, context, doc)?;
    if local.content_key != text(incoming, "content_key")? {
        return Ok(None);
    }
    let incoming_version = require_uuid(incoming, "version_id")?;
    let across_versions = local.version_id != incoming_version;
    if across_versions {
        if local.save_kind != "import"
            || !accepted.is_some_and(|heads| heads.contains(&local.revision_id))
        {
            return Ok(None);
        }
        if uuid(&head, "main_version_id") == Some(incoming_version) {
            head["main_version_id"] = Value::String(local.version_id.to_string());
        }
    }
    // ID và giờ ghi của đầu sinh riêng ở mỗi kho. Bản chính và chế độ chọn vẫn phải khớp.
    head["working_revision_id"] = Value::String(local.revision_id.to_string());
    if let Some(fields) = head.as_object_mut() {
        fields.remove("last_content_write_utc_ms");
    }
    if probe.compare(db, &head)?.state != Match::Same {
        return Ok(None);
    }
    Ok(Some(ReusedHead {
        source_revision: require_uuid(incoming, "id")?,
        local_revision: local.revision_id,
        local_version: local.version_id,
        across_versions,
    }))
}

fn missing_revision(revision: Uuid) -> AppError {
    unreadable(format!("Missing content of revision {revision}"))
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
        .ok_or_else(|| missing_revision(incoming))?;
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
