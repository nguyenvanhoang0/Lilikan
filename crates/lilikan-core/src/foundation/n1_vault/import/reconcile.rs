//! Hòa giải danh tính, đầu Doc và phạm vi ID của bản sao.

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde_json::Value;
use uuid::Uuid;

use super::{
    super::object_registry::{ImportLocalState, read_object},
    ImportComparison, ImportDecision,
    parents::{self, Parent},
    records::{CompareRows, Match, is_config_kind, require_uuid, text, unreadable, uuid},
    reference_revision,
};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ContextId, DocId},
    },
    foundation::{
        n3_editor::anchor::BindingNumbers,
        n4_versions::{
            ContentBlob, find_revision, has_other_label, read_working_revision, write_revision,
        },
    },
};

use super::super::package::{
    RestoreCodec, RestoreCodecRegistry, RestorePackage,
    identity::{OBJECTS, namespace, object_kinds, record_id_field},
};

pub(super) mod bindings;
mod children;
mod copies;
mod drafts;
pub(super) mod metadata;
mod pulls;
mod unfinished;

type CopyGraph<'a> = BTreeMap<RecordKey<'a>, Vec<RecordKey<'a>>>;

type RecordKey<'a> = (&'a str, Uuid);

pub(super) type AcceptedHeads = BTreeMap<String, BTreeSet<Uuid>>;

/// Kết quả các lượt đã hoàn tất của đúng gói đang xét, theo khóa mục nguồn.
#[derive(Default)]
pub(super) struct AcceptedItems {
    pub(super) heads: AcceptedHeads,
    /// Hàng siêu dữ liệu và đầu Doc mà lượt trước đã để như kho.
    pub(super) kept: BTreeSet<String>,
    /// Số lần gắn mà lượt trước đã cấp cho neo của gói, theo (neo, số trong gói).
    pub(super) bindings: BindingNumbers,
}

pub(super) struct KitDivergence {
    pub(super) target_kind: &'static str,
    pub(super) incoming_ids: BTreeSet<Uuid>,
    pub(super) incoming_active: BTreeSet<Uuid>,
    pub(super) has_row_change: bool,
}

#[derive(Clone, Copy)]
pub(super) struct ImportRows<'a> {
    pub(super) core: &'a [Value],
    pub(super) modules: &'a BTreeMap<String, Vec<Value>>,
}

pub(super) struct Reconciliation<'a> {
    archive_children: BTreeMap<Uuid, Vec<Uuid>>,
    /// Loại và ID bản ghi mô-đun, rồi Doc mà nó sở hữu.
    owned_docs: Vec<(&'a str, Uuid, Uuid)>,
    copy_blocks: BTreeSet<(Parent, &'static str)>,
    decisions: BTreeMap<RecordKey<'a>, ImportDecision>,
    copies: BTreeMap<RecordKey<'a>, Uuid>,
    library_aliases: BTreeMap<RecordKey<'static>, Uuid>,
    namespaces: BTreeMap<Uuid, BTreeSet<&'a str>>,
    ledger_kinds: BTreeSet<&'a str>,
    source_kinds: BTreeMap<Uuid, &'a str>,
    version_source_targets: BTreeMap<(Uuid, Option<Uuid>), &'a str>,
    /// Chương của Doc chính và các phần: chúng đi theo lựa chọn của Chương.
    chapters: BTreeMap<Uuid, Uuid>,
    /// Chương của từng bản dịch. Bản dịch là một mục riêng, chỉ đi theo khi Chương được Sao chép.
    translations: BTreeMap<Uuid, Uuid>,
    volume_stories: BTreeMap<Uuid, Uuid>,
    context_stories: BTreeMap<Uuid, Uuid>,
    library_contexts: BTreeSet<Uuid>,
    existing_config_owners: BTreeSet<Uuid>,
    purged_config_owners: BTreeSet<Uuid>,
    kit_divergences: BTreeMap<Uuid, KitDivergence>,
    empty_incoming_kit_targets: Vec<(Uuid, &'static str)>,
    blocked_docs: BTreeSet<Uuid>,
    pub(super) moved_docs: BTreeSet<Uuid>,
    changed_heads: BTreeMap<Uuid, BTreeSet<Uuid>>,
    reused_heads: BTreeMap<(Uuid, Uuid), ReusedHead>,
    /// Đầu đã đổi mà lượt nhập trước của đúng gói này đã quyết.
    settled_heads: BTreeSet<(Uuid, Uuid)>,
    working_heads: BTreeMap<(Uuid, Uuid), SourceWorkingHead>,
    revision_docs: BTreeMap<Uuid, (Uuid, Uuid)>,
    revisions: BTreeMap<Uuid, &'a Value>,
    /// Mốc của gói mà bản ghi mô-đun cần, và mốc cùng chữ ở kho thay cho nó.
    references: BTreeMap<Uuid, Uuid>,
    version_docs: BTreeMap<Uuid, Uuid>,
    /// Phiên bản mà gói ghi là đã bỏ, theo ID nguồn.
    removed_versions: BTreeSet<Uuid>,
    removed_chapters: BTreeSet<Uuid>,
    identity_conflicts: BTreeSet<Uuid>,
    module_ids: BTreeSet<RecordKey<'a>>,
    module_comparisons: BTreeMap<Uuid, ImportComparison>,
    unfinished_objects: BTreeSet<Uuid>,
    unfinished_children: BTreeSet<(&'a str, Parent)>,
    existing_modules: BTreeSet<RecordKey<'a>>,
    child_parents: BTreeMap<RecordKey<'a>, Parent>,
    parent_kinds: BTreeMap<Uuid, &'static str>,
    metadata: metadata::ItemMetadata<'a>,
    drafts: drafts::ChapterDrafts<'a>,
    /// ID dùng làm giá trị ở codec khác đã đổi khi vào kho này.
    pub(super) value_ids: BTreeMap<Uuid, Uuid>,
    /// Số lần gắn ở kho này của các neo đi theo bản nhận từ gói.
    pub(super) bindings: bindings::Rebound,
}

/// Codec khai tham chiếu này buộc có trong gói hay không.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Reference {
    Required,
    Optional,
}

struct SourceWorkingHead {
    version: Uuid,
    item_key: String,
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
        source: ImportRows<'a>,
        decisions: &BTreeMap<Uuid, ImportDecision>,
        probe: &mut CompareRows,
        accepted: &AcceptedItems,
        codecs: &RestoreCodecRegistry<'_>,
        copy_id: &impl Fn(Uuid, Option<&str>) -> Uuid,
    ) -> Result<Self, AppError> {
        let records = source.core;
        let (mut chapters, mut translations) = (BTreeMap::new(), BTreeMap::new());
        for record in records.iter().filter(|row| row["kind"] == "chapter_doc") {
            if let Some((doc, chapter)) = uuid(record, "doc_id").zip(uuid(record, "chapter_id")) {
                if is_translation(record) {
                    translations.insert(doc, chapter);
                } else {
                    chapters.insert(doc, chapter);
                }
            }
        }
        let volume_stories = records
            .iter()
            .filter(|record| record["kind"] == "volume")
            .filter_map(|record| Some((uuid(record, "id")?, uuid(record, "story_id")?)))
            .collect::<BTreeMap<_, _>>();
        let story_scopes = records
            .iter()
            .filter(|record| record["kind"] == "story")
            .filter_map(|record| uuid(record, "id"))
            .collect::<BTreeSet<_>>();
        let mut library_contexts = records
            .iter()
            .filter(|record| record["kind"] == "context" && record["context_kind"] == "library")
            .filter_map(|record| uuid(record, "id"))
            .collect::<BTreeSet<_>>();
        if let Some(local_ctx) = db
            .query_row(
                "SELECT context_id FROM contexts WHERE context_kind = 'library'",
                [],
                |row| row.get::<_, [u8; 16]>(0),
            )
            .optional()?
        {
            library_contexts.insert(Uuid::from_bytes(local_ctx));
        }
        let context_stories = records
            .iter()
            .filter(|record| record["kind"] == "context" && record["context_kind"] != "library")
            .filter_map(|record| {
                let scope_id = uuid(record, "scope_id")?;
                story_scopes
                    .contains(&scope_id)
                    .then_some((uuid(record, "id")?, scope_id))
            })
            .collect::<BTreeMap<_, _>>();
        let source_records = records.iter().chain(source.modules.values().flatten());
        let ledger_kinds = object_kinds(records.iter());
        let source_kinds = parents::source_kinds(records);
        let mut copy_blocks = BTreeSet::new();
        let mut child_parents = BTreeMap::new();
        let mut parent_kinds = BTreeMap::new();
        let mut owned_docs = Vec::new();
        for (name, rows) in source.modules {
            let codec = codecs.get(name);
            for row in rows {
                if let Some(codec) = codec {
                    copies::owned_docs(codec, row, &mut owned_docs)?;
                }
                if let Some(codec) = codec
                    && let Some((kind, parent)) =
                        parents::declared_parent(codec, row, &source_kinds)?
                {
                    let key = (text(row, "kind")?, require_uuid(row, "id")?);
                    if let Some(reason) = codec.parent_copy_block_reason(row) {
                        copy_blocks.insert(((kind, parent), reason));
                    }
                    child_parents.insert(key, (kind, parent));
                    parent_kinds.insert(parent, kind);
                }
            }
        }
        let mut namespaces = BTreeMap::<_, BTreeSet<_>>::new();
        for (space, id) in source_records
            .clone()
            .filter_map(|row| record_key(row, &ledger_kinds, &child_parents))
        {
            namespaces.entry(id).or_default().insert(space);
        }
        let mut typed_decisions = BTreeMap::new();
        for (&id, &decision) in decisions {
            let Some(kinds) = namespaces.get(&id) else {
                continue;
            };
            // ID công khai còn là UUID. Khi nó cũng là mốc, quyết định thuộc đối tượng.
            let space = if kinds.contains(OBJECTS) {
                OBJECTS
            } else {
                let mut candidates = kinds
                    .iter()
                    .copied()
                    .filter(|kind| !child_parents.contains_key(&(*kind, id)));
                let Some(space) = candidates.next() else {
                    continue;
                };
                if candidates.next().is_some() {
                    return Err(AppError::new("conflict.state")
                        .with_detail(format!("Ambiguous import decision for {id}")));
                }
                space
            };
            if space == OBJECTS && copies::ignored_choice(db, id)? {
                continue;
            }
            typed_decisions.insert((space, id), decision);
        }
        let copies = typed_decisions
            .iter()
            .filter(|(_, decision)| **decision == ImportDecision::Copy)
            .map(|(&key, _)| (key, copied_id(&namespaces, key, copy_id)))
            .collect();
        let mut plan = Self {
            archive_children: copies::archive_children(records),
            owned_docs,
            copy_blocks,
            decisions: typed_decisions,
            copies,
            library_aliases: library_aliases(db, records)?,
            namespaces,
            ledger_kinds,
            source_kinds,
            version_source_targets: records.iter().filter_map(version_source_target).collect(),
            chapters,
            translations,
            volume_stories,
            context_stories,
            library_contexts,
            existing_config_owners: BTreeSet::new(),
            purged_config_owners: BTreeSet::new(),
            kit_divergences: BTreeMap::new(),
            empty_incoming_kit_targets: Vec::new(),
            blocked_docs: BTreeSet::new(),
            moved_docs: BTreeSet::new(),
            changed_heads: BTreeMap::new(),
            reused_heads: BTreeMap::new(),
            settled_heads: BTreeSet::new(),
            working_heads: BTreeMap::new(),
            revision_docs: BTreeMap::new(),
            revisions: BTreeMap::new(),
            references: BTreeMap::new(),
            version_docs: records
                .iter()
                .filter(|record| record["kind"] == "doc_version")
                .filter_map(|record| Some((uuid(record, "id")?, uuid(record, "doc_id")?)))
                .collect(),
            removed_versions: records
                .iter()
                .filter(|record| is_removed_version(record))
                .filter_map(|record| uuid(record, "object_id"))
                .collect(),
            removed_chapters: records
                .iter()
                .filter(|record| record["lifecycle"] == "purged_stub")
                .filter_map(|record| chapter_of(record).filter(|_| record["kind"] == OBJECTS))
                .collect(),
            identity_conflicts: BTreeSet::new(),
            module_ids: BTreeSet::new(),
            unfinished_objects: BTreeSet::new(),
            unfinished_children: BTreeSet::new(),
            existing_modules: BTreeSet::new(),
            module_comparisons: BTreeMap::new(),
            child_parents,
            parent_kinds,
            metadata: metadata::ItemMetadata::default(),
            drafts: drafts::ChapterDrafts::default(),
            value_ids: BTreeMap::new(),
            bindings: bindings::Rebound::known(accepted.bindings.clone()),
        };
        let mut config_owners = BTreeSet::new();
        let mut incoming_kits = BTreeMap::<Uuid, (&'static str, Vec<&Value>)>::new();
        for record in records {
            let Some(kind) = record["kind"].as_str() else {
                continue;
            };
            if is_config_kind(kind)
                && let Some((_, owner)) = plan.config_owner(record)
            {
                config_owners.insert(owner);
                if kind == "kit_apply" {
                    let target_kind = match record["target_kind"].as_str() {
                        Some("story") => "story",
                        Some("volume") => "volume",
                        _ => continue,
                    };
                    incoming_kits
                        .entry(owner)
                        .or_insert_with(|| (target_kind, Vec::new()))
                        .1
                        .push(record);
                }
            }
        }
        for owner in config_owners {
            match read_object(db, owner)?.and_then(|local| local.import_state()) {
                Some(ImportLocalState::Present) => {
                    plan.existing_config_owners.insert(owner);
                }
                Some(ImportLocalState::Purged) => {
                    plan.purged_config_owners.insert(owner);
                }
                Some(ImportLocalState::Placeholder) | None => {}
            }
        }
        let incoming_kit_targets: BTreeSet<Uuid> = incoming_kits.keys().copied().collect();
        for (target_id, (target_kind, rows)) in incoming_kits {
            if !plan.existing_config_owners.contains(&target_id) {
                continue;
            }
            let incoming_edges = rows
                .iter()
                .filter_map(|row| {
                    Some((
                        uuid(row, "apply_id")?,
                        uuid(row, "prev_apply_id"),
                        !row["undone_utc_ms"].is_null(),
                    ))
                })
                .collect::<Vec<_>>();
            let incoming_ids = incoming_edges.iter().map(|(id, _, _)| *id).collect();
            let incoming_active = active_kit_heads(&incoming_edges);
            let mut stmt = db.prepare_cached(
                "SELECT apply_id, prev_apply_id, undone_utc_ms IS NOT NULL
                 FROM kit_applies WHERE target_id = ?1 AND target_kind = ?2",
            )?;
            let local_edges = stmt
                .query_map(params![target_id.as_bytes(), target_kind], |row| {
                    let id = Uuid::from_bytes(row.get(0)?);
                    let prev = row.get::<_, Option<[u8; 16]>>(1)?.map(Uuid::from_bytes);
                    let undone = row.get::<_, bool>(2)?;
                    Ok((id, prev, undone))
                })?
                .collect::<Result<Vec<_>, _>>()?;
            let local_active = active_kit_heads(&local_edges);
            if local_active != incoming_active {
                let mut has_row_change = false;
                for row in rows {
                    if probe.compare(db, row)?.state != Match::Same {
                        has_row_change = true;
                        break;
                    }
                }
                plan.kit_divergences.insert(
                    target_id,
                    KitDivergence {
                        target_kind,
                        incoming_ids,
                        incoming_active,
                        has_row_change,
                    },
                );
            }
        }
        // Gói chưa có dòng kit_apply nào cho Truyện/Quyển nhưng máy đang áp bộ công cụ (Quyết định TL 25/12 #848).
        let kit_candidates = story_scopes
            .iter()
            .map(|id| (*id, "story"))
            .chain(plan.volume_stories.keys().map(|id| (*id, "volume")));
        for (target_id, target_kind) in kit_candidates {
            if incoming_kit_targets.contains(&target_id) {
                continue;
            }
            if read_object(db, target_id)?.and_then(|local| local.import_state())
                != Some(ImportLocalState::Present)
            {
                continue;
            }
            let has_active_local_kit: bool = db.query_row(
                "SELECT EXISTS(SELECT 1 FROM kit_applies
                 WHERE target_id = ?1 AND target_kind = ?2 AND undone_utc_ms IS NULL)",
                params![target_id.as_bytes(), target_kind],
                |row| row.get(0),
            )?;
            if has_active_local_kit {
                plan.empty_incoming_kit_targets
                    .push((target_id, target_kind));
            }
        }
        for record in source.modules.values().flatten() {
            let id = require_uuid(record, "id")?;
            let kind = text(record, "kind")?;
            let space = plan.namespace(kind, id);
            plan.module_ids.insert((space, id));
            if space == OBJECTS {
                plan.source_kinds.entry(id).or_insert(kind);
            }
            if space == OBJECTS
                && read_object(db, id)?.is_some_and(|local| {
                    local.import_state() != Some(ImportLocalState::Placeholder)
                })
            {
                plan.existing_modules.insert((space, id));
            }
        }
        // Nhận diện xung đột trên ID nguồn trước khi xét ánh xạ sao chép.
        for record in records
            .iter()
            .filter(|record| record["kind"] == "doc_revision")
        {
            let id = require_uuid(record, "id")?;
            let doc = require_uuid(record, "doc_id")?;
            let context = require_uuid(record, "context_id")?;
            plan.revision_docs.insert(id, (doc, context));
            plan.revisions.insert(id, record);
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
            let incoming = plan
                .revisions
                .get(&revision)
                .copied()
                .ok_or_else(|| missing_revision(revision))?;
            let kept = accepted.kept.contains(&key);
            let reused = equivalent_working_revision(
                db,
                probe,
                &target,
                incoming,
                accepted.heads.get(&key),
                kept,
            )?;
            if plan.parent_kinds.get(&doc) == Some(&"doc") {
                plan.working_heads.insert(
                    (doc, context),
                    SourceWorkingHead {
                        version: require_uuid(incoming, "version_id")?,
                        item_key: key,
                    },
                );
            }
            match reused {
                Some((reused, same_main, decided)) if same_main || decided => {
                    // Khi nhận vào phiên bản đích, chỉ đầu đã nhận được dùng lại. Hàng lịch sử của phiên bản
                    // nguồn vẫn không vào kho, nhưng lượt trước của gói này đã quyết nên không hỏi lại.
                    if reused.across_versions || !same_main {
                        plan.changed_heads.entry(doc).or_default().insert(context);
                        plan.settled_heads.insert((doc, context));
                    }
                    plan.reused_heads.insert((doc, context), reused);
                }
                other => {
                    plan.changed_heads.entry(doc).or_default().insert(context);
                    let same_text = other.is_some() || {
                        let local = read_working_revision(
                            db,
                            ContextId(require_uuid(&target, "context_id")?),
                            DocId(require_uuid(&target, "doc_id")?),
                        )?;
                        local.content_key == text(incoming, "content_key")?
                    };
                    if same_text {
                        let item = plan.item_of(doc);
                        plan.metadata.keep_main(doc, context, item);
                    } else {
                        let item = plan.item_of(doc);
                        plan.metadata.offer(item);
                    }
                }
            }
        }
        plan.keep_moved_documents(db, records)?;
        // Phạm vi sở hữu phải đóng trước khi đổi bất kỳ tham chiếu nào.
        plan.extend_copies(source_records, copy_id);
        plan.inspect_metadata(db, probe, records, accepted)?;
        plan.find_chapter_drafts(db, probe, records, decisions, accepted)?;
        plan.find_unfinished(db, source, codecs)?;
        for (name, rows) in source.modules {
            if let Some(codec) = codecs.get(name) {
                let ids = codec.local_value_ids(db, rows, &|id| plan.remap_object(id))?;
                plan.value_ids.extend(ids);
                plan.find_references(db, codec, rows)?;
            }
        }
        plan.offer_changed_children(db, source, codecs)?;
        Ok(plan)
    }

    /// Mốc của gói không có ở kho mà kho có mốc cùng chữ thay được. So và nạp cùng đi qua bảng này.
    fn find_references(
        &mut self,
        db: &Connection,
        codec: &dyn RestoreCodec,
        rows: &[Value],
    ) -> Result<(), AppError> {
        for row in rows {
            for &(_, field) in codec.reference_revisions(row) {
                let Some(revision) = uuid(row, field) else {
                    continue;
                };
                if !self.references.contains_key(&revision)
                    && let Some(source) = self.revision_row(revision)
                    && let Some(local) = reference_revision::find(db, &source)?
                    && uuid(&source, "id") != Some(local)
                {
                    self.references.insert(revision, local);
                }
            }
        }
        Ok(())
    }

    /// Mốc của gói theo ID đích.
    pub(super) fn revision_row(&self, revision: Uuid) -> Option<Value> {
        self.revisions.get(&revision).map(|row| self.remap(row))
    }

    /// Chương của bản dịch trong gói.
    pub(super) fn translated_chapter(&self, doc: Uuid) -> Option<Uuid> {
        self.translations.get(&doc).copied()
    }

    /// Doc có chủ trong kho khác chủ trong gói đã được dời sau khi xuất gói (P-A52). Đầu của gói ở
    /// ngữ cảnh kia chưa có trong kho nên trông như mới, và nạp vào sẽ làm Doc mở được ở hai nơi.
    /// Tính là đầu đã đổi để giữ bản kho; Lấy bản gói là dời ngược nên trả `conflict.state`.
    fn keep_moved_documents(&mut self, db: &Connection, records: &[Value]) -> Result<(), AppError> {
        for doc in moved_documents(db, records, &self.library_aliases)? {
            self.moved_docs.insert(doc);
            match self.doc_decision(doc) {
                Some(ImportDecision::Copy) => continue,
                Some(ImportDecision::TakeIncoming) => return Err(moved_conflict(doc)),
                Some(ImportDecision::KeepLocal) | None => {}
            }
            let contexts = self.changed_heads.entry(doc).or_default();
            for record in records {
                if uuid(record, "doc_id") == Some(doc)
                    && let Some(context) = uuid(record, "context_id")
                {
                    contexts.insert(context);
                }
            }
        }
        Ok(())
    }

    // Một đồ thị cho cả lan truyền bản sao khi nhập và truy ngược khi xem trước.
    fn copy_graph(&self, records: impl Iterator<Item = &'a Value>) -> CopyGraph<'a> {
        let mut children = BTreeMap::<RecordKey<'_>, Vec<RecordKey<'_>>>::new();
        for (&doc, &chapter) in self.chapters.iter().chain(&self.translations) {
            children
                .entry((OBJECTS, chapter))
                .or_default()
                .push((OBJECTS, doc));
        }
        // Gốc kéo cả nhóm. Mục không có UUID riêng, không dùng ID lượt làm ID đối tượng.
        for (&root, members) in &self.archive_children {
            children
                .entry((OBJECTS, root))
                .or_default()
                .extend(members.iter().map(|&id| (OBJECTS, id)));
        }
        // Bản sao phải có Doc riêng. Cạnh này đè lựa chọn Giữ của Doc như mọi cạnh chép khác.
        for &(kind, id, doc) in &self.owned_docs {
            children
                .entry((self.namespace(kind, id), id))
                .or_default()
                .push((OBJECTS, doc));
        }
        for record in records {
            let Some(child) = record_key(record, &self.ledger_kinds, &self.child_parents) else {
                continue;
            };
            if let Some(&(_, parent)) = self.child_parents.get(&child) {
                children.entry((OBJECTS, parent)).or_default().push(child);
                continue;
            }
            let fields = match copy_rule(record["kind"].as_str().unwrap_or_default()) {
                Some(CopyRule::Parents(fields)) => fields,
                Some(CopyRule::Root | CopyRule::Borrowed) => continue,
                // Bản ghi mô-đun chưa khai cha qua codec vẫn đi theo phạm vi sở hữu.
                None => &["owner_scope_id"][..],
            };
            for &field in fields {
                if let Some(parent) = uuid(record, field)
                    && let Some(target) = core_reference_kind(record, field)
                {
                    let space = self.namespace(target, parent);
                    children.entry((space, parent)).or_default().push(child);
                }
            }
        }
        children
    }

    fn extend_copies(
        &mut self,
        records: impl Iterator<Item = &'a Value>,
        copy_id: &impl Fn(Uuid, Option<&str>) -> Uuid,
    ) {
        if self.copies.is_empty() {
            return;
        }
        let children = self.copy_graph(records);
        let mut pending = self.copies.keys().copied().collect::<Vec<_>>();
        while let Some(key) = pending.pop() {
            for &child in children.get(&key).into_iter().flatten() {
                if let std::collections::btree_map::Entry::Vacant(entry) = self.copies.entry(child)
                {
                    entry.insert(copied_id(&self.namespaces, child, copy_id));
                    pending.push(child);
                }
            }
        }
    }

    fn namespace<'r>(&self, kind: &'r str, id: Uuid) -> &'r str {
        if self.child_parents.contains_key(&(kind, id)) {
            kind
        } else {
            namespace(kind, &self.ledger_kinds)
        }
    }

    // Dùng đúng không gian ID khi nhập: loại chỉ có trong sổ của gói cũng có
    // thể đứng riêng, còn con mượn quyết định của cha dù trùng UUID.
    pub(super) fn independent_module_item(&self, kind: &str, id: Uuid) -> bool {
        self.namespace(kind, id) == OBJECTS
    }

    pub(super) fn child_parent(&self, kind: &str, id: Uuid) -> Option<Parent> {
        self.child_parents.get(&(kind, id)).copied()
    }

    pub(super) fn parent_row(&self, row: &Value) -> Option<Parent> {
        let kind = row["kind"].as_str()?;
        let id = uuid(row, record_id_field(kind)).or_else(|| match kind {
            "doc_head" => uuid(row, "doc_id"),
            _ => None,
        })?;
        let &parent_kind = self.parent_kinds.get(&id)?;
        if kind == parent_kind
            || kind == OBJECTS
            || (kind == "scope" && row["scope_kind"] == parent_kind)
            || (kind == "doc_head" && parent_kind == "doc")
        {
            return Some((parent_kind, id));
        }
        None
    }

    pub(super) fn parent_decision(&self, (kind, id): Parent) -> Option<ImportDecision> {
        if kind == "doc" {
            self.doc_decision(id)
        } else {
            self.decision_for_object(id)
        }
    }

    /// Theo dõi kết quả của cha này khi ghi, dù gói không có bản ghi con nào của nó.
    pub(super) fn watch_parent(&mut self, (kind, id): Parent) {
        self.parent_kinds.insert(id, kind);
    }

    /// Loại của mục theo gói.
    pub(super) fn source_kind(&self, id: Uuid) -> Option<&'a str> {
        self.source_kinds.get(&id).copied()
    }

    /// Mục mà hàng lõi này thuộc về, theo cách xem trước gom mục: chữ của Chương thuộc Chương.
    pub(super) fn row_item(&self, row: &Value) -> Option<Uuid> {
        let kind = row["kind"].as_str().unwrap_or_default();
        match kind {
            "object" => uuid(row, "object_id"),
            "scope" => uuid(row, "scope_id"),
            "chapter_placement" | "work_progress" | "chapter_note" => uuid(row, "chapter_id"),
            "story" | "volume" | "chapter" | "asset" => uuid(row, "id"),
            "provenance" => uuid(row, "dest_object_id"),
            "scope_shared_ref" => uuid(row, "using_scope_id"),
            _ if is_config_kind(kind) => self.config_owner(row).map(|(_, id)| id),
            _ => self
                .document(row)
                .or_else(|| uuid(row, "story_id"))
                .or_else(|| uuid(row, "asset_id")),
        }
        .map(|id| self.item_of(id))
    }

    pub(super) fn copies_object(&self, id: Uuid) -> bool {
        self.copies.contains_key(&(OBJECTS, id))
    }

    pub(super) fn previously_had_module(&self, record: &Value) -> bool {
        record_key(record, &self.ledger_kinds, &self.child_parents)
            .is_some_and(|key| self.existing_modules.contains(&key))
    }

    pub(super) fn module_receipt_key(&self, codec: &str, kind: &str, id: Uuid) -> String {
        if self
            .namespaces
            .get(&id)
            .is_some_and(|kinds| kinds.len() > 1)
            || self.child_parents.contains_key(&(kind, id))
        {
            format!("{codec}:{kind}:{id}")
        } else {
            format!("{codec}:{id}")
        }
    }

    pub(super) fn has_module_object(&self, id: Uuid) -> bool {
        self.module_ids.contains(&(OBJECTS, id))
    }

    /// Bản ghi nền phải chờ thân mô-đun vào kho mới ghi được.
    /// Lượt Lưu trữ và các mục của lượt đi cùng lô đầu: chúng chỉ trỏ dòng `objects`, đã có ở
    /// lô đó, còn `objects.archive_op_id` trỏ ngược lại lượt nên tách lô là treo tham chiếu.
    pub(super) fn waits_for_module(&self, record: &Value) -> bool {
        !matches!(
            record["kind"].as_str(),
            Some("archive_op" | "archive_op_item")
        ) && self.refers_to_module(record)
    }

    pub(super) fn refers_to_module(&self, record: &Value) -> bool {
        record["kind"] != OBJECTS
            && record.as_object().is_some_and(|fields| {
                fields.keys().any(|field| {
                    self.field_key(record, field, None, &[])
                        .is_some_and(|key| self.module_ids.contains(&key))
                })
            })
    }

    fn field_key<'r>(
        &'r self,
        record: &'r Value,
        field: &str,
        module_targets: Option<&[(&str, &'static str)]>,
        optional: &[(&str, &str)],
    ) -> Option<RecordKey<'r>> {
        let kind = record["kind"].as_str()?;
        let id = uuid(record, field)?;
        if field == record_id_field(kind) {
            return Some((self.namespace(kind, id), id));
        }
        if module_targets.is_none()
            && kind == "doc_pin"
            && field == "reason_ref"
            && record["reason_part"] == "n4"
            && record["reason_code"] == "version_source"
        {
            let source = uuid(record, "revision_id")?;
            // Cặp phiên bản và mốc nguồn xác định ghim tạo bản. Ghim còn lại trỏ mốc khôi phục.
            let target = self
                .version_source_targets
                .get(&(id, Some(source)))
                .or_else(|| self.version_source_targets.get(&(id, None)))?;
            return Some((self.namespace(target, id), id));
        }
        let target = match module_targets {
            Some(targets) => targets
                .iter()
                .find_map(|(name, kind)| (*name == field).then_some(*kind)),
            None => core_reference_kind(record, field),
        };
        if let Some(target) = target {
            return Some((self.namespace(target, id), id));
        }
        // Codec cũ chưa khai báo và trường đa loại của nền chỉ được chuyển khi ID có một đích.
        let legacy = match module_targets {
            Some(targets) => {
                targets.is_empty()
                    && is_legacy_reference(field)
                    && !optional.iter().any(|&(path, _)| path == field)
            }
            None => matches!(field, "reason_ref" | "source_ref" | "target_ref"),
        };
        if legacy {
            return Some((only_namespace(self.namespaces.get(&id)?)?, id));
        }
        None
    }

    /// ID đích của một tham chiếu trong lượt này. Trường tùy chọn không đi theo bí danh Thư viện.
    fn new_id(&self, key: RecordKey<'_>, reference: Reference) -> Option<Uuid> {
        let alias = match reference {
            Reference::Required => self.library_aliases.get(&key),
            Reference::Optional => None,
        };
        alias.or_else(|| self.copies.get(&key)).copied()
    }

    fn remap_fields(
        &self,
        record: &Value,
        module_targets: Option<&[(&str, &'static str)]>,
        optional: &[(&str, &str)],
        new_id: &mut dyn FnMut(RecordKey<'_>, Reference) -> Option<Uuid>,
    ) -> Value {
        let mut copy = record.clone();
        if let Some(fields) = copy.as_object_mut() {
            for (field, value) in fields {
                if let Some(key) = self.field_key(record, field, module_targets, optional)
                    && let Some(new) = new_id(key, Reference::Required)
                {
                    *value = Value::String(new.to_string());
                }
            }
        }
        copy
    }

    pub(super) fn remap(&self, record: &Value) -> Value {
        self.remap_fields(record, None, &[], &mut |key, kind| self.new_id(key, kind))
    }

    pub(super) fn remap_module(
        &self,
        record: &Value,
        codec: &dyn RestoreCodec,
    ) -> Result<Value, AppError> {
        let mut mapped = self.map_module(record, codec, &mut |key, kind| self.new_id(key, kind));
        if !self.value_ids.is_empty() {
            codec.remap_values(&mut mapped, &|id| self.value_ids.get(&id).copied())?;
        }
        if !self.references.is_empty() {
            for &(_, field) in codec.reference_revisions(record) {
                if let Some(local) = uuid(record, field).and_then(|id| self.references.get(&id)) {
                    mapped[field] = Value::String(local.to_string());
                }
            }
        }
        self.bindings.apply(&mut mapped, codec);
        Ok(mapped)
    }

    /// Đi qua mọi tham chiếu mà codec khai và đổi theo `new_id`. Một phép duyệt cho cả lúc nhập
    /// và lúc xem trước tìm mục bị kéo theo, nên hai bên không thể nói khác nhau.
    fn map_module(
        &self,
        record: &Value,
        codec: &dyn RestoreCodec,
        new_id: &mut dyn FnMut(RecordKey<'_>, Reference) -> Option<Uuid>,
    ) -> Value {
        let targets = codec.reference_targets(record);
        let optional = codec.optional_reference_targets(record);
        let parent = codec.import_parent(record);
        let mut mapped = if let Some(parent) = parent {
            let mut declared = Vec::with_capacity(targets.len() + 1);
            declared.push(parent);
            declared.extend_from_slice(targets);
            self.remap_fields(record, Some(&declared), optional, new_id)
        } else {
            self.remap_fields(record, Some(targets), optional, new_id)
        };
        let required_paths = targets
            .iter()
            .copied()
            .filter(|(path, _)| path.contains('.') || path.contains("[]"))
            .map(|(path, kind)| (path, kind, Reference::Required));
        let optional_paths = optional
            .iter()
            .copied()
            .filter(|(path, _)| {
                !parent
                    .iter()
                    .chain(targets)
                    .any(|(required, _)| required == path)
            })
            .map(|(path, kind)| (path, kind, Reference::Optional));
        for (path, kind, reference) in required_paths.chain(optional_paths) {
            let Ok(()) = super::reference_path::visit(&mut mapped, path, &mut |value| {
                if let Some(id) = value.as_str().and_then(|text| Uuid::parse_str(text).ok()) {
                    let key = (self.namespace(kind, id), id);
                    // Truyện và cha mô-đun cùng dùng không gian ID của sổ.
                    let other_kind = reference == Reference::Optional
                        && key.0 == OBJECTS
                        && self.source_kinds.get(&id).copied() != Some(kind);
                    if !other_kind && let Some(new) = new_id(key, reference) {
                        *value = Value::String(new.to_string());
                    }
                }
                Ok::<_, std::convert::Infallible>(())
            });
        }
        mapped
    }

    pub(super) fn accepted_working_version(
        &self,
        tx: &Transaction<'_>,
        job: Uuid,
        doc: Uuid,
        context: Uuid,
        version: Uuid,
    ) -> Result<Option<Uuid>, AppError> {
        let Some(source) = self.working_heads.get(&(doc, context)) else {
            return Ok(None);
        };
        if source.version != version {
            return Ok(None);
        }
        let reused_revision = self
            .reused_heads
            .get(&(doc, context))
            .filter(|head| head.across_versions)
            .map(|head| *head.local_revision.as_bytes());
        // Lô cha đã bền trước lô codec. ID revision trong biên nhận còn dùng
        // được khi khởi động lại, và thuộc đúng Doc, ngữ cảnh của đầu nguồn.
        let target = tx
            .prepare_cached(
                "SELECT revision.version_id
             FROM op_item_results AS item
             JOIN doc_revisions AS revision ON revision.revision_id = item.target_id
             WHERE item.job_id = ?1 AND item.item_key = ?2 AND item.target_kind = 'doc_head'
               AND revision.doc_id = ?3 AND revision.context_id = ?4
               AND (item.result = 'take_incoming'
                 OR (item.result = 'reuse' AND item.target_id = ?5))",
            )?
            .query_row(
                params![
                    job.as_bytes(),
                    &source.item_key,
                    self.remap_object(doc).as_bytes(),
                    self.remap_object(context).as_bytes(),
                    reused_revision,
                ],
                |row| row.get(0).map(Uuid::from_bytes),
            )
            .optional()?;
        Ok(target)
    }

    pub(super) fn remap_object(&self, id: Uuid) -> Uuid {
        let key = (OBJECTS, id);
        self.library_aliases
            .get(&key)
            .or_else(|| self.copies.get(&key))
            .copied()
            .unwrap_or(id)
    }

    /// ID mới của đúng loại này. Trả `None` khi ID không đổi trong lượt.
    pub(super) fn remapped_id(&self, kind: &str, id: Uuid) -> Option<Uuid> {
        let key = (self.namespace(kind, id), id);
        self.library_aliases
            .get(&key)
            .or_else(|| self.copies.get(&key))
            .copied()
    }

    /// Như `remapped_id` khi bên gọi không biết loại. ID trong sổ đi trước; ngoài sổ
    /// thì chỉ nhận khi ID có đúng một loại, để không đoán giữa hai bản ghi trùng UUID.
    pub(super) fn remapped_any(&self, id: Uuid) -> Option<Uuid> {
        self.remapped_id(OBJECTS, id)
            .or_else(|| self.remapped_id(only_namespace(self.namespaces.get(&id)?)?, id))
    }

    pub(super) fn is_copy(&self, record: &Value) -> bool {
        record.as_object().is_some_and(|fields| {
            fields.keys().any(|field| {
                self.field_key(record, field, None, &[])
                    .is_some_and(|key| self.copies.contains_key(&key))
            })
        })
    }

    pub(super) fn targets_local_library(&self, record: &Value) -> bool {
        let field = match record["kind"].as_str() {
            Some(OBJECTS) => "object_id",
            Some("scope") => "scope_id",
            Some("library" | "context") => "id",
            _ => "target_id",
        };
        self.field_key(record, field, None, &[])
            .is_some_and(|key| self.library_aliases.contains_key(&key))
    }

    pub(super) fn record_decision(&self, original: &Value) -> Option<ImportDecision> {
        match original["kind"].as_str() {
            Some("doc") => self.doc_decision(uuid(original, "id")?),
            Some("chapter_placement" | "work_progress" | "chapter_note") => {
                self.decision_for_object(uuid(original, "chapter_id")?)
            }
            Some("doc_placement" | "doc_head" | "doc_origin") => {
                self.doc_decision(uuid(original, "doc_id")?)
            }
            Some("provenance") => self.doc_decision(uuid(original, "dest_object_id")?),
            Some(kind) if is_config_kind(kind) => self.config_decision(original),
            _ => self
                .decisions
                .get(&record_key(
                    original,
                    &self.ledger_kinds,
                    &self.child_parents,
                )?)
                .copied(),
        }
    }

    pub(super) fn config_owner(&self, original: &Value) -> Option<(&'static str, Uuid)> {
        match original["kind"].as_str()? {
            "story_received_default" => Some(("story", uuid(original, "story_id")?)),
            "scope_setting" | "module_preference" | "feature_override" | "policy_rule"
            | "kit_apply" => match original["target_kind"].as_str()? {
                "story" => Some(("story", uuid(original, "target_id")?)),
                "volume" => Some(("volume", uuid(original, "target_id")?)),
                _ => None,
            },
            "policy_exception" => {
                let story = *self.context_stories.get(&uuid(original, "context_id")?)?;
                Some(("story", story))
            }
            _ => None,
        }
    }

    fn config_decision(&self, original: &Value) -> Option<ImportDecision> {
        let (kind, owner) = self.config_owner(original)?;
        self.config_owner_decision(kind, owner)
    }

    pub(super) fn config_owner_decision(&self, kind: &str, owner: Uuid) -> Option<ImportDecision> {
        if self.purged_config_owners.contains(&owner) {
            return None;
        }
        match kind {
            "story" => self.decision_for_object(owner),
            "volume" => self.decision_for_object(owner).or_else(|| {
                self.volume_stories
                    .get(&owner)
                    .and_then(|story| self.decision_for_object(*story))
            }),
            _ => None,
        }
    }

    pub(super) fn is_library_config(&self, original: &Value) -> bool {
        match original["kind"].as_str() {
            Some(
                "scope_setting" | "module_preference" | "feature_override" | "policy_rule"
                | "kit_apply",
            ) => original["target_kind"] == "library",
            Some("policy_exception") => {
                uuid(original, "context_id").is_some_and(|ctx| self.library_contexts.contains(&ctx))
            }
            _ => false,
        }
    }

    pub(super) fn empty_incoming_kit_targets(&self) -> &[(Uuid, &'static str)] {
        &self.empty_incoming_kit_targets
    }

    pub(super) fn is_purged_config_owner(&self, original: &Value) -> bool {
        self.config_owner(original)
            .is_some_and(|(_, owner)| self.purged_config_owners.contains(&owner))
    }

    pub(super) fn existing_config_owner(&self, original: &Value) -> Option<Uuid> {
        let (_, owner) = self.config_owner(original)?;
        self.existing_config_owners
            .contains(&owner)
            .then_some(owner)
    }

    pub(super) fn kit_divergence(&self, record: &Value) -> Option<(Uuid, &KitDivergence)> {
        if record["kind"] != "kit_apply" {
            return None;
        }
        let target_id = uuid(record, "target_id")?;
        let div = self.kit_divergences.get(&target_id)?;
        Some((target_id, div))
    }

    pub(super) fn decision_for_object(&self, id: Uuid) -> Option<ImportDecision> {
        self.decisions.get(&(OBJECTS, id)).copied()
    }

    pub(super) fn doc_decision(&self, doc: Uuid) -> Option<ImportDecision> {
        self.decision_for_object(doc).or_else(|| {
            self.chapters
                .get(&doc)
                .and_then(|chapter| self.decision_for_object(*chapter))
        })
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

    /// Mọi đầu đã đổi của Doc đều được quyết ở lượt nhập trước của đúng gói này.
    pub(super) fn is_settled_document(&self, doc: Uuid) -> bool {
        self.changed_heads.get(&doc).is_some_and(|contexts| {
            contexts
                .iter()
                .all(|&context| self.settled_heads.contains(&(doc, context)))
        })
    }

    /// Các Doc giữ đầu bản máy theo ID đích, khớp điều kiện `apply::observe_head`.
    /// Khi `hypothetical` đúng (xem trước), coi mọi Doc đủ điều kiện như đã chọn Giữ.
    pub(super) fn kept_docs(&self, hypothetical: bool) -> BTreeSet<Uuid> {
        self.changed_heads
            .iter()
            .filter(|(doc, contexts)| {
                !self.copies_object(**doc)
                    && !self.blocked_docs.contains(doc)
                    && (hypothetical || self.doc_decision(**doc) == Some(ImportDecision::KeepLocal))
                    && contexts
                        .iter()
                        .any(|context| !self.reused_heads.contains_key(&(**doc, *context)))
            })
            .map(|(doc, _)| self.remap_object(*doc))
            .collect()
    }

    pub(super) fn compare_context(&self) -> super::ImportCompareContext {
        super::ImportCompareContext::new(self.kept_docs(false))
    }

    pub(super) fn document(&self, record: &Value) -> Option<Uuid> {
        uuid(record, "doc_id")
            .or_else(|| {
                (record["kind"] == "doc")
                    .then(|| uuid(record, "id"))
                    .flatten()
            })
            .or_else(|| self.revision_address(record).map(|(doc, _)| doc))
            .or_else(|| {
                (record["kind"] == OBJECTS)
                    .then(|| self.version_docs.get(&uuid(record, "object_id")?).copied())
                    .flatten()
            })
    }

    /// Phiên bản dùng được ở cả hai bên mà tên khác nhau, `target` là bản ghi đã đổi sang ID đích.
    pub(super) fn has_other_label(
        &self,
        db: &Connection,
        original: &Value,
        target: &Value,
    ) -> Result<bool, AppError> {
        if original["kind"] != "doc_version"
            || uuid(original, "id").is_some_and(|id| self.removed_versions.contains(&id))
        {
            return Ok(false);
        }
        has_other_label(db, require_uuid(target, "id")?, target["label"].as_str())
    }

    /// Gói mang dấu đã bỏ của Chương mà bản ghi thuộc về.
    pub(super) fn drops_chapter(&self, record: &Value) -> bool {
        chapter_of(record).is_some_and(|id| self.removed_chapters.contains(&id))
    }

    /// Chương của bản ghi đã bỏ ở gói hoặc ở kho (P-G44), nên không có gì để hỏi tác giả.
    pub(super) fn is_removed_chapter(
        &self,
        db: &Connection,
        record: &Value,
    ) -> Result<bool, AppError> {
        Ok(self.drops_chapter(record) || removed_here(db, chapter_of(record))?)
    }

    fn revision_address(&self, record: &Value) -> Option<(Uuid, Uuid)> {
        uuid(record, "revision_id").and_then(|id| self.revision_docs.get(&id).copied())
    }
}

/// Đầu ở kho mang cùng chữ với đầu của gói, kèm bản chính và chế độ chọn có khớp không, và lượt trước của
/// đúng gói này đã quyết đầu đó chưa: đã giữ, hoặc đã nhận chữ thành đúng mốc đang viết. Nhận chữ là giữ
/// bản chính của kho (P-G28 Bất biến 1), nên khác bản chính sau đó không phải câu hỏi mới.
fn equivalent_working_revision(
    db: &Connection,
    probe: &mut CompareRows,
    head: &Value,
    incoming: &Value,
    accepted: Option<&BTreeSet<Uuid>>,
    kept: bool,
) -> Result<Option<(ReusedHead, bool, bool)>, AppError> {
    let mut head = head.clone();
    let context = ContextId(require_uuid(&head, "context_id")?);
    let doc = DocId(require_uuid(&head, "doc_id")?);
    let local = read_working_revision(db, context, doc)?;
    if local.content_key != text(incoming, "content_key")? {
        return Ok(None);
    }
    let incoming_version = require_uuid(incoming, "version_id")?;
    let across_versions = local.version_id != incoming_version;
    let taken = accepted.is_some_and(|heads| heads.contains(&local.revision_id));
    if across_versions {
        if !(taken && local.save_kind == "import") && !kept {
            return Ok(None);
        }
        if uuid(&head, "main_version_id") == Some(incoming_version) {
            head["main_version_id"] = Value::String(local.version_id.to_string());
        }
    }
    // ID và giờ ghi của đầu sinh riêng ở mỗi kho.
    head["working_revision_id"] = Value::String(local.revision_id.to_string());
    if let Some(fields) = head.as_object_mut() {
        fields.remove("last_content_write_utc_ms");
    }
    let same_main = probe.compare(db, &head)?.state == Match::Same;
    let reused = ReusedHead {
        source_revision: require_uuid(incoming, "id")?,
        local_revision: local.revision_id,
        local_version: local.version_id,
        across_versions,
    };
    Ok(Some((reused, same_main, taken || kept)))
}

/// Từ chối Lấy bản gói cho Doc đã dời trước khi tạo việc nhập, để lượt bị từ chối không ghi gì.
/// `inspect` kiểm lại tại biên ghi cho trường hợp Doc được dời xen giữa.
pub(super) fn reject_moved_documents(
    db: &Connection,
    records: &[Value],
    decisions: &BTreeMap<Uuid, ImportDecision>,
) -> Result<(), AppError> {
    // Cùng thứ tự với `doc_decision`: quyết định của Doc trước, rồi của Chương chứa Doc.
    let decision = |doc| {
        decisions.get(&doc).or_else(|| {
            records
                .iter()
                .find(|record| {
                    record["kind"] == "chapter_doc"
                        && !is_translation(record)
                        && uuid(record, "doc_id") == Some(doc)
                })
                .and_then(|record| decisions.get(&uuid(record, "chapter_id")?))
        })
    };
    match moved_documents(db, records, &library_aliases(db, records)?)?
        .into_iter()
        .find(|doc| decision(*doc) == Some(&ImportDecision::TakeIncoming))
    {
        Some(doc) => Err(moved_conflict(doc)),
        None => Ok(()),
    }
}

fn moved_conflict(doc: Uuid) -> AppError {
    AppError::new("conflict.state")
        .with_detail(format!("Document {doc} has moved to another place"))
}

fn moved_documents(
    db: &Connection,
    records: &[Value],
    aliases: &BTreeMap<RecordKey<'static>, Uuid>,
) -> Result<Vec<Uuid>, AppError> {
    let mut moved = Vec::new();
    for record in records.iter().filter(|record| record["kind"] == "doc") {
        let Some(incoming) = uuid(record, "owner_scope_id") else {
            continue;
        };
        let incoming = aliases
            .get(&(OBJECTS, incoming))
            .copied()
            .unwrap_or(incoming);
        let doc = require_uuid(record, "id")?;
        if read_object(db, doc)?.is_some_and(|local| {
            local.import_state() == Some(ImportLocalState::Present)
                && local.owner_scope_id.is_some_and(|owner| owner != incoming)
        }) {
            moved.push(doc);
        }
    }
    for record in records
        .iter()
        .filter(|record| record["kind"] == "chapter_doc")
    {
        let doc = require_uuid(record, "doc_id")?;
        if metadata::is_present(db, doc)? && metadata::has_other_place(db, record)? {
            moved.push(doc);
        }
    }
    Ok(moved)
}

/// Chương mà bản ghi mô tả hoặc thuộc về.
pub(super) fn chapter_of(record: &Value) -> Option<Uuid> {
    match record["kind"].as_str()? {
        "chapter" => uuid(record, "id"),
        OBJECTS if record["object_kind"] == "chapter" => uuid(record, "object_id"),
        _ => uuid(record, "chapter_id"),
    }
}

fn removed_here(db: &Connection, object: Option<Uuid>) -> Result<bool, AppError> {
    let local = object.map(|id| read_object(db, id)).transpose()?.flatten();
    Ok(local.and_then(|local| local.import_state()) == Some(ImportLocalState::Purged))
}

/// Dòng nối Chương với một bản dịch của nó.
pub(super) fn is_translation(record: &Value) -> bool {
    record["kind"] == "chapter_doc" && record["role"] == "translation"
}

/// Dòng sổ mang dấu đã bỏ của một phiên bản.
pub(super) fn is_removed_version(record: &Value) -> bool {
    record["kind"] == OBJECTS
        && record["object_kind"] == "doc_version"
        && record["lifecycle"] == "purged_stub"
}

fn missing_revision(revision: Uuid) -> AppError {
    unreadable(format!("Missing content of revision {revision}"))
}

fn library_aliases(
    db: &Connection,
    records: &[Value],
) -> Result<BTreeMap<RecordKey<'static>, Uuid>, AppError> {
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
    let mut aliases = BTreeMap::from([((OBJECTS, source), target)]);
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
            aliases.insert(
                (OBJECTS, require_uuid(context, "id")?),
                Uuid::from_bytes(id),
            );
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

pub(super) enum CopyRule {
    Root,
    Borrowed,
    Parents(&'static [&'static str]),
}

pub(super) fn copy_rule(kind: &str) -> Option<CopyRule> {
    use CopyRule::*;
    Some(match kind {
        "library" | "scope" | "story" => Root,
        "branch_meta" => Borrowed,
        "object" | "asset" | "doc" => Parents(&["owner_scope_id"]),
        "context" | "format_role_set" => Parents(&["scope_id"]),
        "work_progress" | "chapter_note" => Parents(&["chapter_id"]),
        "relation_evidence" => Parents(&["anchor_id"]),
        // Dòng của cả Truyện không có Doc nên tìm cha theo cả ngữ cảnh.
        "check_dismissal" => Parents(&["context_id", "doc_id"]),
        "policy_exception" => Parents(&["context_id", "object_id"]),
        "asset_use" | "kit_apply" => Parents(&["target_id"]),
        "archive_op" => Parents(&["root_object_id"]),
        "volume" | "chapter" => Parents(&["story_id"]),
        "doc_note" | "doc_origin" | "doc_version" | "doc_revision" | "text_anchor"
        | "doc_checkpoint" => Parents(&["doc_id"]),
        "provenance" => Parents(&["dest_object_id"]),
        _ => return None,
    })
}

fn record_key<'a>(
    record: &'a Value,
    ledger_kinds: &BTreeSet<&str>,
    children: &BTreeMap<RecordKey<'_>, Parent>,
) -> Option<RecordKey<'a>> {
    let kind = record["kind"].as_str()?;
    let id = uuid(record, record_id_field(kind))?;
    let space = if children.contains_key(&(kind, id)) {
        kind
    } else {
        namespace(kind, ledger_kinds)
    };
    Some((space, id))
}

fn version_source_target(record: &Value) -> Option<((Uuid, Option<Uuid>), &str)> {
    let kind = record["kind"].as_str()?;
    let source = match kind {
        "doc_version" => Some(uuid(record, "source_revision_id")?),
        "doc_revision" if record["save_kind"] == "restore" => None,
        _ => return None,
    };
    Some(((uuid(record, "id")?, source), kind))
}

fn only_namespace<'a>(kinds: &BTreeSet<&'a str>) -> Option<&'a str> {
    (kinds.len() == 1).then(|| kinds.first().copied()).flatten()
}

fn copied_id(
    namespaces: &BTreeMap<Uuid, BTreeSet<&str>>,
    (space, id): RecordKey<'_>,
    copy_id: &impl Fn(Uuid, Option<&str>) -> Uuid,
) -> Uuid {
    // Giữ ID của lượt nhập cũ. Chỉ thêm loại cho bản ghi mới được phép dùng chung UUID.
    let overlapping = namespaces.get(&id).is_some_and(|kinds| kinds.len() > 1);
    copy_id(id, (overlapping && space != OBJECTS).then_some(space))
}

fn core_reference_kind<'a>(record: &'a Value, field: &str) -> Option<&'a str> {
    if record["kind"] == "provenance" {
        return (field == "dest_object_id").then_some(OBJECTS);
    }
    Some(match field {
        "doc_id"
        | "story_id"
        | "chapter_id"
        | "volume_id"
        | "fork_after_chapter_id"
        | "version_id"
        | "main_version_id"
        | "asset_id"
        | "cover_asset_id"
        | "context_id"
        | "parent_context_id"
        | "fork_context_id"
        | "target_context_id"
        | "scope_id"
        | "owner_scope_id"
        | "using_scope_id"
        | "target_scope_id"
        | "object_id"
        | "root_object_id"
        | "source_object_id"
        | "origin_doc_id"
        | "dest_object_id"
        | "link_object_id"
        | "scene_id" => OBJECTS,
        "revision_id"
        | "working_revision_id"
        | "source_revision_id"
        | "origin_revision_id"
        | "parent_revision_id"
        | "base_revision_id" => "doc_revision",
        "anchor_id" | "fork_anchor_id" => "text_anchor",
        "checkpoint_id" => "doc_checkpoint",
        // Mã lượt là ID của nhãn đầu lượt (P-G61), nên bản sao của Truyện có mã lượt riêng.
        "batch_id" if record["kind"] == "work_progress" => "work_progress",
        "format_set_id" | "set_id" => "format_role_set",
        "prev_apply_id" => "kit_apply",
        "pack_id" => "asset_pack",
        "archive_op_id" | "undo_of_op_id" => "archive_op",
        "op_id" if record["kind"] == "archive_op_item" => "archive_op",
        "target_id" => record["target_kind"].as_str()?,
        _ => return None,
    })
}

fn is_legacy_reference(field: &str) -> bool {
    field.ends_with("_id") || matches!(field, "reason_ref" | "source_ref" | "target_ref")
}

fn active_kit_heads(rows: &[(Uuid, Option<Uuid>, bool)]) -> BTreeSet<Uuid> {
    let active: Vec<_> = rows.iter().filter(|(_, _, undone)| !*undone).collect();
    let parents: BTreeSet<Uuid> = active.iter().filter_map(|(_, prev, _)| *prev).collect();
    active
        .iter()
        .filter(|(id, _, _)| !parents.contains(id))
        .map(|(id, _, _)| *id)
        .collect()
}
