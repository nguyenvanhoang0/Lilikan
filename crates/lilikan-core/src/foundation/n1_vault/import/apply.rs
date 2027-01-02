//! Ghi các nhóm phụ thuộc đã xác thực và biên nhận của chúng qua hàng việc N1.

use std::{
    collections::{BTreeMap, BTreeSet},
    num::NonZeroU32,
    sync::atomic::AtomicBool,
};

use rusqlite::{Connection, OptionalExtension, Transaction};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{
    super::{
        jobs::{JobBatch, JobPhase, JobRequest, JobStatus},
        object_registry::{
            ImportLocalState, Object, ensure_external_object, library_scope, owner_for_kind,
            read_object,
        },
        package::{
            ExternalObject, PackageDiagnostic, PackageManifest, PackageScope, RestoreCodecRegistry,
            RestorePackage,
            objects::{
                live_ledger_record, local_ledger_object, local_module_object,
                reconnect_ledger_object,
            },
        },
        rebuild::rows::RestoreRows,
        storage::{DbFile, Vault},
    },
    StagedImport, foreign, parents,
    reconcile::{
        ImportRows, Reconciliation, apply_head, chapter_of, is_removed_version, is_translation,
        metadata::MetadataAction, reject_moved_documents,
    },
    records::{self, CompareRows, Match, require_uuid, text, unreadable, uuid},
    resume::{ImportProof, completed_codec_names, job_status},
};
use crate::{
    common::{
        UtcMs,
        clock::SystemClock,
        error::AppError,
        id::{ContextId, DocId},
    },
    foundation::{
        n2_library::{
            leave_draft_place, place_without_chapter,
            review::{enqueue_shared_ref_missing, reopen_shared_ref_missing},
            shared_refs::{remove_shared_ref, remove_shared_refs_for_object},
            update::take_chapter_title,
        },
        n3_editor::{anchor::AnchorSaveHook, take_doc_title},
        n4_versions::{next_write_seq, rebuild_rows::restore_blob, take_label},
    },
};

mod anchors;
mod assets;
mod children;
mod choices;
mod leftovers;
mod modules;
mod receipts;

use children::{ChildResults, ParentEffects};
use leftovers::Leftovers;
pub(super) use receipts::accepted_items;
use receipts::{
    CommittedItems, IDENTITY_CONFLICT, UNRESOLVED, committed_items, complete, receipt_item,
    signal_index,
};

/// Quyết định áp dụng cho một ID nguồn có xung đột.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ImportDecision {
    KeepLocal,
    TakeIncoming,
    Copy,
}

/// Các quyết định của tác giả đối với gói đã vào vùng tạm.
#[derive(Default)]
pub struct ImportRequest {
    pub decisions: BTreeMap<Uuid, ImportDecision>,
    pub allow_partial: bool,
}

/// Bản dịch đã vào kho mà bản gốc thì không, nên nay là một bản thảo chưa có nguồn.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnsourcedTranslation {
    /// ID ở kho.
    pub doc_id: Uuid,
    /// Tên ở kho, có thể trống.
    pub title: String,
    pub language_tag: String,
}

/// Phạm vi gói và kết quả việc đã ghi. Codec lạ được giữ để nhập lại sau.
#[derive(Debug)]
pub struct ImportResult {
    pub scope: PackageScope,
    /// Truyện hay phạm vi đích đã nhận gói, kể cả bản sao vừa tạo. Trống với gói cả Thư viện.
    pub target_scope_id: Option<Uuid>,
    pub unsupported_codecs: Vec<String>,
    pub status: JobStatus,
    /// Giới hạn thứ tự nếu lượt này đã đọc lịch sử v2 cũ.
    pub diagnostic: Option<PackageDiagnostic>,
    /// Các bản dịch vào kho mà không kèm được nguồn, cũng có trong biên nhận của việc.
    pub unsourced_translations: Vec<UnsourcedTranslation>,
}

/// Ghi hoặc tiếp tục nhập cùng yêu cầu vào kho đích. Trả `conflict.state`
/// nếu yêu cầu không khớp hoặc tác giả chưa chấp thuận nhập phần hiểu được.
pub fn vault_import(
    vault: &Vault,
    staged: StagedImport,
    codecs: &RestoreCodecRegistry<'_>,
    request: &ImportRequest,
) -> Result<ImportResult, AppError> {
    vault_import_with_cancel(vault, staged, codecs, request, &AtomicBool::new(false))
}

/// Ghi hoặc tiếp tục nhập và đọc cờ hủy trước mỗi lô. Khi hủy trả
/// `op.cancelled` và giữ dữ liệu, ánh xạ và biên nhận của các lô đã commit.
pub fn vault_import_with_cancel(
    vault: &Vault,
    staged: StagedImport,
    codecs: &RestoreCodecRegistry<'_>,
    request: &ImportRequest,
    cancel: &AtomicBool,
) -> Result<ImportResult, AppError> {
    vault_import_with_anchors(vault, staged, codecs, request, &[], cancel)
}

/// Như `vault_import_with_cancel`, kèm các điểm nối neo của lượt lưu. Nhận bản gói của một Doc thì neo
/// của gói luôn đi theo; neo chỉ có ở máy và bản ghi của máy đang trỏ neo chung chỉ được dò lại, báo
/// lại khi phần sở hữu có điểm nối ở `hooks`.
pub fn vault_import_with_anchors(
    vault: &Vault,
    staged: StagedImport,
    codecs: &RestoreCodecRegistry<'_>,
    request: &ImportRequest,
    hooks: &[&dyn AnchorSaveHook],
    cancel: &AtomicBool,
) -> Result<ImportResult, AppError> {
    if staged.directory().parent() != Some(vault.directory()) {
        return Err(conflict("Import staging belongs to another vault"));
    }
    let manifest = staged.manifest();
    let scope = manifest.scope;
    let clock = SystemClock::default();
    let proof = ImportProof::new(vault, &staged, request)?;
    let previous = job_status(vault, staged.job_id)?;
    let has_job = previous.is_some();
    if let Some(status) = previous.filter(|status| status.phase == JobPhase::Done) {
        let unsupported_codecs = completed_codec_names(&status)?;
        let target_scope_id = proof.finish(vault, &staged, &status, &clock)?;
        return Ok(ImportResult {
            scope,
            target_scope_id,
            unsupported_codecs,
            unsourced_translations: unsourced_in(&status)?,
            status,
            diagnostic: staged
                .staged_source()
                .ok()
                .and_then(|(source, _)| source.revision_order.diagnostic()),
        });
    }
    require_matching_library(vault, manifest)?;
    let unsupported_codecs = staged.unsupported_codecs().to_vec();
    if !request.allow_partial && !unsupported_codecs.is_empty() {
        return Err(conflict("Partial import requires approval"));
    }
    let (source, path) = staged.staged_source()?;
    for (name, records) in &source.module_records {
        let codec = codecs
            .get(name)
            .ok_or_else(|| conflict(format!("Restore codec missing: {name}")))?;
        for record in records {
            codec.validate(record)?;
        }
    }
    codecs.check_required_targets(&source.package.records, &source.module_records)?;
    vault.read(DbFile::Workspace, |db| {
        reject_moved_documents(db, &source.package.records, &request.decisions)
    })?;
    proof.bind(&staged, has_job, &clock)?;
    let foreign_records = foreign::read(source, path)?;
    let mut assets = assets::prepare(vault, source, path)?;
    vault.enqueue_job(JobRequest {
        job_id: staged.job_id,
        job_kind: "vault_import",
        scope_id: None,
        format_code: Some("package"),
    })?;
    let purged_in_package = source
        .package
        .records
        .iter()
        .filter(|record| record["kind"] == "object" && record["lifecycle"] == "purged_stub")
        .filter_map(|record| uuid(record, "object_id"))
        .collect();
    let mut import = ImportRun {
        vault,
        staged: &staged,
        source,
        probe: CompareRows::default(),
        reconciliation: None,
        changed: false,
        scope_id: None,
        deferred: Vec::new(),
        committed: CommittedItems::new(),
        kept_docs: Default::default(),
        created_objects: BTreeSet::new(),
        created_docs: BTreeSet::new(),
        parent_effects: ParentEffects::default(),
        child_results: ChildResults::default(),
        reusable_child_groups: BTreeSet::new(),
        module_ledger: BTreeMap::new(),
        purged_in_package,
        undone_kit_targets: BTreeSet::new(),
        extra_parents: BTreeSet::new(),
        undecided_extras: BTreeSet::new(),
        leftovers: Leftovers::default(),
        hooks,
        taken_heads: BTreeMap::new(),
    };
    let mut batches = source.module_records.iter();
    let mut first = true;
    let mut trimmed = false;
    let mut linked = false;
    let mut foreign_records = Some(foreign_records);
    let status = vault.run_job(staged.job_id, cancel, |tx, _| {
        if !first {
            crate::common::breakpoint::breakpoint!("import.after_batch_commit");
        }
        let now = vault.utc_now_ms()?;
        // Doc mới có khóa ngoại vòng giữa phiên bản, revision, tip và đầu. Tham chiếu còn treo ở cuối lô bị
        // `write_batch` từ chối lúc chốt.
        tx.pragma_update(None, "defer_foreign_keys", true)?;
        let mut count = 0;
        if first {
            first = false;
            import.committed = committed_items(tx, staged.job_id)?;
            let accepted = accepted_items(tx, manifest.package_id, &staged.manifest_sha256())?;
            let rows = ImportRows {
                core: &source.package.records,
                modules: &source.module_records,
            };
            let mut plan = Reconciliation::inspect(
                tx,
                rows,
                &request.decisions,
                &mut import.probe,
                &accepted,
                codecs,
                &|id, namespace| proof.copy_id(id, namespace),
            )?;
            plan.value_ids
                .extend(receipts::committed_value_ids(&import.committed));
            plan.bindings
                .place(receipts::committed_bindings(&import.committed));
            plan.bindings.refresh(tx)?;
            plan.check_copy_blocks()?;
            let used_fields = source
                .module_records
                .iter()
                .filter_map(|(name, records)| Some((codecs.get(name)?, records)))
                .flat_map(|(codec, records)| {
                    records.iter().filter_map(|record| codec.used_field(record))
                })
                .collect::<BTreeSet<_>>();
            // Kiểm lại ngay tại biên ghi. Lô đã bền không được tự xung đột khi tiếp tục.
            for (name, records) in &source.module_records {
                let codec = codecs
                    .get(name)
                    .ok_or_else(|| conflict(format!("Restore codec missing: {name}")))?;
                let mut candidates = Vec::with_capacity(records.len());
                for record in records {
                    let id = require_uuid(record, "id")?;
                    let key = plan.module_receipt_key(name, text(record, "kind")?, id);
                    let local = local_module_object(tx, record)?;
                    if !import.committed.contains_key(&key)
                        && local.as_ref().and_then(Object::import_state)
                            != Some(ImportLocalState::Purged)
                    {
                        candidates.push(record);
                    }
                }
                let pending;
                let group = if candidates.len() == records.len() {
                    records
                } else {
                    pending = candidates.into_iter().cloned().collect::<Vec<_>>();
                    &pending
                };
                if !group.is_empty()
                    && let Some(first_conflict) = codec
                        .check_import_conflicts(tx, group, &used_fields)?
                        .first()
                {
                    return Err(conflict(json!(first_conflict).to_string()));
                }
            }
            import.created_objects = import
                .committed
                .iter()
                // Chủ mới có thể chỉ có biên nhận story:/volume: (không có object: trong gói).
                .filter(|(key, item)| {
                    (key.starts_with("object:")
                        || key.starts_with("story:")
                        || key.starts_with("volume:"))
                        && item.changed()
                })
                .filter_map(|(_, item)| item.target)
                .collect();
            import.created_docs = created_docs(&source.package.records, &import.committed);
            plan.compare_modules(
                tx,
                rows,
                codecs,
                |key, id| {
                    import.committed.contains_key(key) || import.created_objects.contains(&id)
                },
                None,
            )?;
            if !request.allow_partial
                && let Some(id) = plan.unresolved_module()
            {
                return Err(parents::module_conflict(id));
            }
            let groups = plan.compare_child_groups(
                tx,
                &mut import.probe,
                rows,
                codecs,
                |key| import.committed.get(key).map(|item| item.result.as_str()),
                None,
            )?;
            for (parent, same) in groups {
                if !same {
                    return Err(parents::child_conflict(parent));
                }
                import.reusable_child_groups.insert(parent);
            }
            for parent in plan.extra_children(tx, rows, codecs)? {
                match plan.parent_decision(parent) {
                    Some(ImportDecision::TakeIncoming) => {
                        plan.watch_parent(parent);
                        import.extra_parents.insert(parent);
                    }
                    Some(_) => {}
                    // Kho đổi sau khi xem trước: giữ con ở máy và kể lại, không chặn cả gói.
                    None => {
                        import.undecided_extras.insert(parent);
                    }
                }
            }
            plan.check_incoming(tx, rows, codecs)?;
            import.check_choices(tx, &plan, codecs)?;
            import.changed = import.committed.values().any(|item| item.changed());
            count = import.core(tx, codecs, plan, &mut assets, now)?;
            if let Some(count) = NonZeroU32::new(count) {
                return Ok(JobBatch::More(count));
            }
        }
        for (name, records) in batches.by_ref() {
            count = import.module(tx, codecs, name, records, now)?;
            if let Some(count) = NonZeroU32::new(count) {
                return Ok(JobBatch::More(count));
            }
        }
        if !trimmed {
            trimmed = true;
            count = import.drop_extras(tx, codecs, now)?;
            if let Some(count) = NonZeroU32::new(count) {
                return Ok(JobBatch::More(count));
            }
        }
        if !linked {
            linked = true;
            count = import.links(tx, codecs, now)?;
            if let Some(count) = NonZeroU32::new(count) {
                return Ok(JobBatch::More(count));
            }
        }
        if !import.deferred.is_empty() {
            count = import.apply_deferred(tx, &mut assets, now)?;
        }
        if let Some(records) = foreign_records.take() {
            for record in &records {
                let new = record.store(tx, manifest.package_id, now)?;
                receipt_item(
                    tx,
                    staged.job_id,
                    &format!("foreign:{}:{}", record.module, record.key),
                    if new { "keep_local" } else { "reuse" },
                    None,
                    None,
                )?;
            }
            count = count
                .checked_add(item_count(records.len())?)
                .ok_or_else(|| unreadable("Too many imported items"))?;
        }
        let leftovers = import.leftover_items(tx, codecs)?;
        let report = complete(
            tx,
            &staged,
            proof.receipt_id(),
            import.scope_id,
            import.changed,
            now,
            (
                &import.child_results,
                &import.parent_effects,
                &leftovers,
                &import.unsourced_translations(tx, codecs)?,
            ),
        )?;
        Ok(JobBatch::Done {
            item_count: count,
            receipt: Some(report),
        })
    })?;
    crate::common::breakpoint::breakpoint!("import.after_final_commit");
    let target_scope_id = proof.finish(vault, &staged, &status, &clock)?;
    Ok(ImportResult {
        scope,
        target_scope_id,
        unsupported_codecs,
        unsourced_translations: unsourced_in(&status)?,
        status,
        diagnostic: source.revision_order.diagnostic(),
    })
}

/// Đọc lại từ biên nhận, để lượt gửi lại trả đúng như lượt đầu.
fn unsourced_in(status: &JobStatus) -> Result<Vec<UnsourcedTranslation>, AppError> {
    let listed = status
        .receipt
        .as_ref()
        .and_then(|receipt| receipt.get("unsourced_translations"));
    listed.map_or(Ok(Vec::new()), |list| {
        serde_json::from_value(list.clone())
            .map_err(|error| AppError::new("db.integrity").with_detail(error.to_string()))
    })
}

fn require_matching_library(vault: &Vault, manifest: &PackageManifest) -> Result<(), AppError> {
    if vault.read(DbFile::Workspace, |db| other_library(db, manifest))? {
        return Err(conflict("Full library import requires the same vault ID"));
    }
    Ok(())
}

/// Gói cả Thư viện chỉ nhập lại được vào đúng kho đã tạo ra nó.
pub(super) fn other_library(db: &Connection, manifest: &PackageManifest) -> Result<bool, AppError> {
    if manifest.scope != PackageScope::Library {
        return Ok(false);
    }
    let target = db
        .query_row(
            "SELECT vault_id FROM vault_info WHERE singleton = 1",
            [],
            |row| row.get::<_, [u8; 16]>(0).map(Uuid::from_bytes),
        )
        .optional()?;
    Ok(manifest.vault_id.is_none() || manifest.vault_id != target)
}

struct ImportRun<'a> {
    vault: &'a Vault,
    staged: &'a StagedImport,
    source: &'a RestorePackage,
    probe: CompareRows,
    reconciliation: Option<Reconciliation<'a>>,
    changed: bool,
    scope_id: Option<Uuid>,
    deferred: Vec<&'a Value>,
    committed: CommittedItems,
    kept_docs: std::sync::Arc<BTreeSet<Uuid>>,
    created_objects: BTreeSet<Uuid>,
    /// Doc mà lượt bị ngắt của việc này đã tạo.
    created_docs: BTreeSet<Uuid>,
    parent_effects: ParentEffects,
    child_results: ChildResults,
    reusable_child_groups: BTreeSet<parents::Parent>,
    module_ledger: BTreeMap<Uuid, &'a Value>,
    purged_in_package: BTreeSet<Uuid>,
    undone_kit_targets: BTreeSet<Uuid>,
    /// Cha được Lấy mà máy có con còn gói thì không.
    extra_parents: BTreeSet<parents::Parent>,
    /// Như trên, mà tác giả chưa chọn.
    undecided_extras: BTreeSet<parents::Parent>,
    leftovers: Leftovers,
    hooks: &'a [&'a dyn AnchorSaveHook],
    /// Doc và ngữ cảnh nguồn vừa nhận chữ của gói, kèm mốc vừa tạo.
    taken_heads: BTreeMap<(Uuid, Uuid), Uuid>,
}

impl<'a> ImportRun<'a> {
    fn core(
        &mut self,
        tx: &Transaction<'_>,
        codecs: &RestoreCodecRegistry<'_>,
        mut plan: Reconciliation<'a>,
        assets: &mut assets::Prepared,
        now: UtcMs,
    ) -> Result<u32, AppError> {
        let source = self.source;
        let mut ordered = source.package.records.iter().collect::<Vec<_>>();
        ordered.sort_by_cached_key(|record| {
            (
                record_order(record["kind"].as_str().unwrap_or_default()),
                source.revision_order.sequence(record),
            )
        });
        let mut rows = RestoreRows::loading(tx);
        let mut count = 0;
        let mut changed = false;
        let mut anchored = Vec::new();
        for record in ordered {
            if live_ledger_record(record)
                && let Some(id) = uuid(record, "object_id")
                && plan.has_module_object(id)
                && local_ledger_object(tx, record)?
                    .as_ref()
                    .and_then(Object::import_state)
                    == Some(ImportLocalState::Placeholder)
            {
                // Dòng đã giữ được khóa ngoại. Chỉ đổi sang present cùng giao dịch ghi chi tiết.
                self.module_ledger.insert(id, record);
            } else if plan.waits_for_module(record) {
                self.deferred.push(record);
            } else if self.follows_taken_head(record) {
                anchored.push(record);
            } else if let Some(wrote) =
                self.apply_record(tx, &mut rows, &plan, record, assets, now)?
            {
                changed |= wrote;
                count += 1;
            }
        }
        count += self.take_anchors(tx, codecs, &mut plan, &mut rows, &anchored, now)?;
        let (kit_wrote, kit_count) = self.apply_empty_incoming_kits(tx, &plan, now)?;
        changed |= kit_wrote;
        count += kit_count;
        self.scope_id = target_scope(tx, source.package.manifest.scope, &plan)?;
        self.changed |= changed;
        if changed {
            signal_index(tx, now)?;
        }
        self.reconciliation = Some(plan);
        item_count(count)
    }

    fn apply_deferred(
        &mut self,
        tx: &Transaction<'_>,
        assets: &mut assets::Prepared,
        now: UtcMs,
    ) -> Result<u32, AppError> {
        let plan = self
            .reconciliation
            .take()
            .ok_or_else(|| conflict("Missing import reconciliation"))?;
        let pending = std::mem::take(&mut self.deferred);
        let mut rows = RestoreRows::loading(tx);
        let mut count = 0;
        for record in pending {
            if let Some(wrote) = self.apply_record(tx, &mut rows, &plan, record, assets, now)? {
                self.changed |= wrote;
                count += 1;
            }
        }
        self.reconciliation = Some(plan);
        item_count(count)
    }

    fn observe_head(
        kept_docs: &mut std::sync::Arc<BTreeSet<Uuid>>,
        plan: &Reconciliation<'_>,
        original: &Value,
        result: &str,
    ) {
        // Các hàng phụ của Lấy bản gói cũng có thể mang kết quả keep_local.
        if original["kind"] == "doc_head"
            && result == "keep_local"
            && let Some(doc) = plan.changed_document(original)
            && plan.doc_decision(doc) == Some(ImportDecision::KeepLocal)
        {
            std::sync::Arc::make_mut(kept_docs).insert(plan.remap_object(doc));
        }
    }

    fn apply_record(
        &mut self,
        tx: &Transaction<'_>,
        rows: &mut RestoreRows<'_>,
        plan: &Reconciliation<'_>,
        original: &Value,
        assets: &mut assets::Prepared,
        now: UtcMs,
    ) -> Result<Option<bool>, AppError> {
        let source = self.source;
        let kind = text(original, "kind")?;
        if original["codec_version"].as_u64() != Some(1) {
            return Err(unreadable(format!("Unsupported version of record: {kind}")));
        }
        let mut record = plan.remap(original);
        let mut target = uuid(&record, "id")
            .or_else(|| uuid(&record, "doc_id"))
            .or_else(|| match kind {
                "object" => uuid(&record, "object_id"),
                "scope" => uuid(&record, "scope_id"),
                _ => None,
            });
        let comparison = self.probe.compare(tx, &record)?;
        // Biên nhận mang khóa nguồn, kể cả khi đối tượng có ID đích mới.
        let key = if *original != record {
            self.probe.compare(tx, original)?.key
        } else {
            comparison.key
        };
        if let Some(item) = self.committed.get(&key) {
            item.require_copy_target(target)?;
            Self::observe_head(&mut self.kept_docs, plan, original, &item.result);
            self.leftovers.core(plan, original, &item.result);
            let effect = self.committed_effect(plan, original, &item.result);
            self.parent_effects.observe(plan, original, &key, effect);
            return Ok(None);
        }
        if let Some(action) = plan.withheld_action(original) {
            let result = match action {
                MetadataAction::KeepLocal => "keep_local",
                _ => UNRESOLVED,
            };
            self.parent_effects.observe(plan, original, &key, result);
            self.leftovers.core(plan, original, result);
            receipt_item(tx, self.staged.job_id, &key, result, None, Some(kind))?;
            return Ok(Some(false));
        }
        let explicit = kind == "object";
        let local = if explicit {
            local_ledger_object(tx, &record)?
        } else {
            local_module_object(tx, &record)?
        };
        let external_purged_stub = explicit
            && record["lifecycle"] == "purged_stub"
            && record["presence"] == "outside_package";
        let state = local.as_ref().and_then(Object::import_state);
        let copied = plan.is_copy(original);
        let purged_doc = !copied
            && plan
                .document(original)
                .map(|doc| read_object(tx, plan.remap_object(doc)))
                .transpose()?
                .flatten()
                .and_then(|obj| obj.import_state())
                == Some(ImportLocalState::Purged);
        // Chương đã bỏ (P-G44) vẫn nhận hàng mới, vì bản ghi mô-đun trong gói có thể trỏ tới các hàng đó. Tài liệu thì
        // không: nó đã về Bản thảo. Gói đã bỏ Chương mà kho còn dùng thì giữ nguyên Chương của kho.
        let chapter = (!copied).then(|| chapter_of(&record)).flatten();
        let chapter = chapter.map(|id| read_object(tx, id)).transpose()?.flatten();
        let keeps_chapter = match chapter.and_then(|chapter| chapter.import_state()) {
            Some(ImportLocalState::Purged) => {
                kind == "chapter_doc" || comparison.state != Match::New
            }
            Some(ImportLocalState::Present) => plan.drops_chapter(original),
            _ => false,
        };
        let asset_purged = !copied
            && matches!(kind, "asset_version" | "asset_use" | "content_asset")
            && uuid(&record, "asset_id")
                .map(|asset| read_object(tx, asset))
                .transpose()?
                .flatten()
                .and_then(|obj| obj.import_state())
                == Some(ImportLocalState::Purged);
        let purged_config_owner =
            !copied && records::is_config_kind(kind) && plan.is_purged_config_owner(original);
        // Dấu đã bỏ nạp trước dòng chi tiết, nên phiên bản hay Chương mới của gói đã mang dấu ở đây.
        let loads_removed =
            matches!(kind, "doc_version" | "chapter") && comparison.state == Match::New;
        let metadata = (!copied).then(|| plan.metadata_action(original)).flatten();
        let mut changed = false;
        let lost_chapter = !copied
            && is_translation(original)
            && read_object(tx, require_uuid(&record, "chapter_id")?)?
                .and_then(|chapter| chapter.import_state())
                == Some(ImportLocalState::Purged);
        let result = if (state == Some(ImportLocalState::Purged) && !loads_removed)
            || purged_doc
            || (is_removed_version(original) && state == Some(ImportLocalState::Present))
            || belongs_to_removed_version(tx, &record)?
            || keeps_chapter
            || asset_purged
            || purged_config_owner
            || (external_purged_stub && state == Some(ImportLocalState::Present))
        {
            "keep_local"
        } else if lost_chapter {
            // Chương của bản dịch đã xóa hẳn ở đây: bản dịch vào kho thành bản thảo.
            let context = ContextId(require_uuid(&record, "context_id")?);
            if place_without_chapter(tx, context, DocId(require_uuid(&record, "doc_id")?))? {
                changed = true;
                "take_incoming"
            } else {
                "keep_local"
            }
        } else if external_purged_stub
            && matches!(state, None | Some(ImportLocalState::Placeholder))
        {
            let endpoint = ExternalObject {
                id: require_uuid(&record, "object_id")?,
                kind: text(&record, "object_kind")?.to_owned(),
                owner_scope_id: uuid(&record, "owner_scope_id"),
                purged: true,
            };
            changed = ensure_external_object(tx, &endpoint, now)?;
            // Khi dòng giữ chỗ chuyển sang purged_stub, gỡ mọi tham chiếu cũ còn trỏ tới nó trong cùng giao dịch.
            if state == Some(ImportLocalState::Placeholder) && changed {
                for (using_scope, object_kind) in remove_shared_refs_for_object(tx, endpoint.id)? {
                    reopen_shared_ref_missing(tx, using_scope, endpoint.id, &object_kind, now)?;
                }
            }
            "take_incoming"
        } else if live_ledger_record(&record) && state == Some(ImportLocalState::Placeholder) {
            if let Some(local) = &local {
                reconnect_ledger_object(tx, local, &record, now)?;
            }
            changed = true;
            "take_incoming"
        } else if kind == "provenance"
            && (read_object(tx, require_uuid(&record, "dest_object_id")?)?
                .and_then(|dest| dest.import_state())
                == Some(ImportLocalState::Purged)
                || (!copied && plan.record_decision(original) == Some(ImportDecision::KeepLocal)))
        {
            "keep_local"
        } else if kind == "scope_shared_ref" {
            let using_scope = require_uuid(&record, "using_scope_id")?;
            let object_id = require_uuid(&record, "object_id")?;
            let object_kind = text(&record, "object_kind")?;
            let owner = owner_for_kind(object_kind)
                .ok_or_else(|| unreadable(format!("Unknown object kind: {object_kind}")))?;
            let endpoint = read_object(tx, object_id)?;
            if let Some(obj) = &endpoint {
                obj.check_identity(object_kind, owner)?;
            }
            let source_purged =
                uuid(original, "object_id").is_some_and(|id| self.purged_in_package.contains(&id));
            match (
                endpoint.as_ref().and_then(Object::import_state),
                source_purged,
            ) {
                (Some(ImportLocalState::Purged), _)
                | (Some(ImportLocalState::Placeholder) | None, true)
                | (Some(ImportLocalState::Present), true) => {
                    remove_shared_ref(tx, using_scope, object_id)?;
                    if source_purged {
                        reopen_shared_ref_missing(tx, using_scope, object_id, object_kind, now)?;
                    } else {
                        enqueue_shared_ref_missing(tx, using_scope, object_id, object_kind, now)?;
                    }
                    changed = true;
                    "keep_local"
                }
                (Some(ImportLocalState::Placeholder), false) => {
                    if endpoint
                        .as_ref()
                        .is_some_and(|obj| obj.owner_scope_id.is_none())
                    {
                        let placeholder = ExternalObject {
                            id: object_id,
                            kind: object_kind.to_owned(),
                            owner_scope_id: library_scope(tx)?,
                            purged: false,
                        };
                        changed |= ensure_external_object(tx, &placeholder, now)?;
                    }
                    if comparison.state == Match::New {
                        records::load(tx, rows, &record, now)?;
                        changed = true;
                    }
                    enqueue_shared_ref_missing(tx, using_scope, object_id, object_kind, now)?;
                    if copied { "copy" } else { "take_incoming" }
                }
                (None, false) => {
                    let placeholder = ExternalObject {
                        id: object_id,
                        kind: object_kind.to_owned(),
                        owner_scope_id: library_scope(tx)?,
                        purged: false,
                    };
                    ensure_external_object(tx, &placeholder, now)?;
                    if comparison.state == Match::New {
                        records::load(tx, rows, &record, now)?;
                    }
                    enqueue_shared_ref_missing(tx, using_scope, object_id, object_kind, now)?;
                    changed = true;
                    if copied { "copy" } else { "take_incoming" }
                }
                _ if comparison.state == Match::Same => "reuse",
                _ if comparison.state == Match::New => {
                    records::load(tx, rows, &record, now)?;
                    changed = true;
                    if copied { "copy" } else { "take_incoming" }
                }
                _ if plan.record_decision(original) == Some(ImportDecision::KeepLocal) => {
                    "keep_local"
                }
                _ => UNRESOLVED,
            }
        } else if plan.identity_conflict(original) {
            if comparison.state == Match::Same {
                "reuse"
            } else {
                IDENTITY_CONFLICT
            }
        } else if let Some(action) = metadata {
            match action {
                MetadataAction::TakeTitle => {
                    let id = require_uuid(&record, "id")?;
                    let title = text(&record, "title")?;
                    if kind == "chapter" {
                        take_chapter_title(tx, id, title, self.staged.job_id, now)?;
                    } else {
                        take_doc_title(tx, id, title, self.staged.job_id, now)?;
                    }
                    changed = true;
                    "take_incoming"
                }
                MetadataAction::TakeRole => {
                    let context = ContextId(require_uuid(&record, "context_id")?);
                    let doc = DocId(require_uuid(&record, "doc_id")?);
                    leave_draft_place(tx, context, doc, false)?;
                    records::load(tx, rows, &record, now)?;
                    changed = true;
                    "take_incoming"
                }
                MetadataAction::KeepLocal => "keep_local",
                MetadataAction::Unresolved => UNRESOLVED,
            }
        } else if comparison.state == Match::Same
            && !copied
            && plan.has_other_label(tx, original, &record)?
        {
            let doc = require_uuid(original, "doc_id")?;
            if plan.takes_document(doc) {
                take_label(
                    tx,
                    require_uuid(&record, "id")?,
                    record["label"].as_str(),
                    self.staged.job_id,
                    now,
                )?;
                changed = true;
                "take_incoming"
            } else {
                "reuse"
            }
        } else if comparison.state == Match::Same {
            if !copied
                && let Some((_, div)) = plan.kit_divergence(&record)
                && !div.has_row_change
            {
                match plan.record_decision(original) {
                    Some(ImportDecision::TakeIncoming) => {
                        if self.undo_divergent_kits(tx, plan, &record, now)? > 0 {
                            changed = true;
                            "take_incoming"
                        } else {
                            "reuse"
                        }
                    }
                    Some(ImportDecision::KeepLocal) => "reuse",
                    None if uuid(&record, "apply_id").is_some_and(|id| {
                        div.incoming_active.is_empty() || div.incoming_active.contains(&id)
                    }) =>
                    {
                        UNRESOLVED
                    }
                    _ => "reuse",
                }
            } else {
                assets::publish_for(self.vault, tx, &record, assets)?;
                "reuse"
            }
        } else if let Some(local) = if copied {
            None
        } else {
            plan.reused_working_target(tx, &mut self.probe, original, &record)?
        } {
            target = Some(local);
            "reuse"
        } else if plan.takes_draft(original) {
            leave_draft_place(
                tx,
                ContextId(require_uuid(&record, "context_id")?),
                DocId(require_uuid(&record, "doc_id")?),
                record["role"] == "main",
            )?;
            records::load(tx, rows, &record, now)?;
            changed = true;
            "take_incoming"
        } else if let Some(doc) = plan
            .changed_document(original)
            .filter(|_| !copied && kind != "doc")
        {
            match plan.doc_decision(doc) {
                Some(ImportDecision::TakeIncoming) if kind == "doc_head" => {
                    if !plan.takes_document(doc) {
                        // Mục bị khóa thì giữ trọn bản kho và kể lại, không nhận riêng phần chữ.
                        UNRESOLVED
                    } else if let Some(revision) = apply_head(tx, &record, source, now)? {
                        target = Some(revision);
                        self.taken_heads
                            .insert((doc, require_uuid(original, "context_id")?), revision);
                        changed = true;
                        "take_incoming"
                    } else {
                        UNRESOLVED
                    }
                }
                Some(ImportDecision::KeepLocal | ImportDecision::TakeIncoming) => "keep_local",
                None if plan.is_settled_document(doc) => "keep_local",
                _ => UNRESOLVED,
            }
        } else if !copied && plan.bindings.covers(original) {
            // Lượt trước của đúng gói này đã gắn neo vào đầu đang dùng lại.
            "reuse"
        } else if comparison.state == Match::New
            && !copied
            && let Some(doc) = plan.missing_reused_revision_dependency(tx, original)?
        {
            let decision = plan.doc_decision(doc);
            if decision == Some(ImportDecision::KeepLocal)
                || (decision.is_none() && plan.is_settled_document(doc))
            {
                "keep_local"
            } else {
                UNRESOLVED
            }
        } else if plan.targets_local_library(original) && comparison.state != Match::New {
            "keep_local"
        } else if plan.is_library_config(original) && comparison.state == Match::New {
            // Gói không bao giờ thêm dòng cấu hình mới vào Thư viện ở máy (Quyết định TL 25/12 #848).
            "keep_local"
        } else if comparison.state == Match::New
            && kind == "content_asset"
            && !content_exists(tx, text(&record, "content_key")?)?
        {
            // Nội dung của revision bỏ qua không kéo một tham chiếu ảnh mồ côi vào lô.
            "keep_local"
        } else if comparison.state == Match::New
            && !copied
            && records::is_config_kind(kind)
            && plan
                .existing_config_owner(original)
                .is_some_and(|owner| !self.created_objects.contains(&owner))
        {
            match plan.record_decision(original) {
                Some(ImportDecision::TakeIncoming) => {
                    records::replace(rows, &record)?;
                    if kind == "kit_apply" {
                        self.undo_divergent_kits(tx, plan, &record, now)?;
                    }
                    changed = true;
                    "take_incoming"
                }
                Some(ImportDecision::KeepLocal) => "keep_local",
                None | Some(ImportDecision::Copy) => UNRESOLVED,
            }
        } else if comparison.state == Match::New
            && let Some(local) = records::same_content_row(tx, &record)?
        {
            target = Some(local);
            "reuse"
        } else if comparison.state == Match::New {
            assets::publish_for(self.vault, tx, &record, assets)?;
            if kind == "doc_revision" {
                let key = text(&record, "content_key")?;
                let content = source
                    .package
                    .content
                    .get(key)
                    .ok_or_else(|| unreadable(format!("Missing content {key}")))?;
                restore_blob(tx, key, content)?;
                record["write_seq"] = json!(next_write_seq(tx)?);
            }
            records::load(tx, rows, &record, now)?;
            changed = true;
            if copied { "copy" } else { "take_incoming" }
        } else if !copied
            && records::is_config_kind(kind)
            && plan.record_decision(original) == Some(ImportDecision::TakeIncoming)
        {
            records::replace(rows, &record)?;
            if kind == "kit_apply" {
                self.undo_divergent_kits(tx, plan, &record, now)?;
            }
            changed = true;
            "take_incoming"
        } else if plan.record_decision(original) == Some(ImportDecision::KeepLocal) {
            "keep_local"
        } else {
            UNRESOLVED
        };
        if explicit
            && changed
            && let Some(id) = target
        {
            self.created_objects.insert(id);
        }
        Self::observe_head(&mut self.kept_docs, plan, original, result);
        // Tên đã nhận hay phần giữ như kho không làm Doc thành Doc mới, cũng không bỏ lựa chọn của nó.
        let effect = match metadata {
            Some(MetadataAction::TakeTitle | MetadataAction::TakeRole) => "reuse",
            Some(MetadataAction::KeepLocal)
                if plan.record_decision(original) != Some(ImportDecision::KeepLocal) =>
            {
                "reuse"
            }
            _ => result,
        };
        self.parent_effects.observe(plan, original, &key, effect);
        self.leftovers.core(plan, original, result);
        receipt_item(tx, self.staged.job_id, &key, result, target, Some(kind))?;
        Ok(Some(changed))
    }

    /// Kết quả của hàng đã ghi ở lượt bị ngắt, nhìn từ các bản ghi con, như lúc ghi hàng đó.
    /// Doc có sẵn trong kho trước việc này thì `take_incoming` chỉ là nhận tên.
    fn committed_effect<'r>(
        &self,
        plan: &Reconciliation<'_>,
        original: &Value,
        result: &'r str,
    ) -> &'r str {
        let kind = original["kind"].as_str();
        if !matches!(kind, Some("doc" | "doc_head")) {
            return result;
        }
        match result {
            "take_incoming"
                if kind == Some("doc")
                    && uuid(original, "id").is_some_and(|id| !self.created_docs.contains(&id)) =>
            {
                "reuse"
            }
            "keep_local" if plan.record_decision(original) != Some(ImportDecision::KeepLocal) => {
                "reuse"
            }
            _ => result,
        }
    }

    /// Bản dịch vừa được nhận mà liên kết nguồn của nó không nạp được, vì bản gốc không có trong kho. Tính
    /// từ kết quả từng bản ghi con, nên lượt chạy tiếp sau khi ngắt vẫn kể đủ.
    fn unsourced_translations(
        &self,
        tx: &Transaction<'_>,
        codecs: &RestoreCodecRegistry<'_>,
    ) -> Result<Vec<UnsourcedTranslation>, AppError> {
        let plan = self
            .reconciliation
            .as_ref()
            .ok_or_else(|| conflict("Missing import reconciliation"))?;
        let mut docs = BTreeSet::new();
        for (name, records) in &self.source.module_records {
            let Some(codec) = codecs.get(name) else {
                continue;
            };
            for record in records {
                let Some((translated, _)) = codec.language_pair(record) else {
                    continue;
                };
                let parent = ("doc", translated);
                let accepted = plan.copies_object(translated)
                    || self.parent_effects.is_new(parent)
                    || plan.takes_document(translated);
                let id = require_uuid(record, "id")?;
                if accepted && self.child_results.is_kept(parent, name, id) {
                    docs.insert(plan.remap_object(translated));
                }
            }
        }
        let mut read = tx.prepare(
            "SELECT title, language_tag FROM docs JOIN objects ON object_id = doc_id
             WHERE doc_id = ?1 AND lifecycle <> 'purged_stub'",
        )?;
        let mut found = Vec::new();
        for doc_id in docs {
            let row = read
                .query_row([doc_id.as_bytes()], |row| {
                    Ok(UnsourcedTranslation {
                        doc_id,
                        title: row.get(0)?,
                        language_tag: row.get(1)?,
                    })
                })
                .optional()?;
            found.extend(row);
        }
        Ok(found)
    }

    fn apply_empty_incoming_kits(
        &mut self,
        tx: &Transaction<'_>,
        plan: &Reconciliation<'_>,
        now: UtcMs,
    ) -> Result<(bool, usize), AppError> {
        let mut changed = false;
        let mut count = 0;
        for &(target_id, target_kind) in plan.empty_incoming_kit_targets() {
            if self.created_objects.contains(&target_id) {
                continue;
            }
            let key = format!(
                "kit_apply:{}",
                json!({ "target_id": target_id, "target_kind": target_kind })
            );
            if let Some(item) = self.committed.get(&key) {
                self.leftovers
                    .add(plan, target_id, target_kind, &item.result);
                continue;
            }
            let result = match plan.config_owner_decision(target_kind, target_id) {
                Some(ImportDecision::Copy) => continue,
                Some(ImportDecision::TakeIncoming) => {
                    if records::undo_kit_applies(tx, target_id, target_kind, &BTreeSet::new(), now)?
                        > 0
                    {
                        changed = true;
                        "take_incoming"
                    } else {
                        "reuse"
                    }
                }
                Some(ImportDecision::KeepLocal) => "keep_local",
                None => UNRESOLVED,
            };
            self.leftovers.add(plan, target_id, target_kind, result);
            receipt_item(
                tx,
                self.staged.job_id,
                &key,
                result,
                Some(target_id),
                Some("kit_apply"),
            )?;
            count += 1;
        }
        Ok((changed, count))
    }

    fn undo_divergent_kits(
        &mut self,
        tx: &Transaction<'_>,
        plan: &Reconciliation<'_>,
        record: &Value,
        now: UtcMs,
    ) -> Result<usize, AppError> {
        let Some((target_id, div)) = plan.kit_divergence(record) else {
            return Ok(0);
        };
        if !self.undone_kit_targets.insert(target_id) {
            return Ok(0);
        }
        records::undo_kit_applies(tx, target_id, div.target_kind, &div.incoming_ids, now)
    }
}

/// Đầu của Doc mới ghi biên nhận theo ID Doc, còn đầu nhận vào Doc có sẵn ghi ID mốc vừa tạo.
fn created_docs(records: &[Value], committed: &CommittedItems) -> BTreeSet<Uuid> {
    if committed.is_empty() {
        return BTreeSet::new();
    }
    records
        .iter()
        .filter(|record| record["kind"] == "doc_head")
        .filter_map(|record| {
            let doc = uuid(record, "doc_id")?;
            let key = |kind: &str, fields: Value| committed.get(&format!("{kind}:{fields}"));
            let head = key(
                "doc_head",
                json!({ "context_id": record["context_id"], "doc_id": record["doc_id"] }),
            )?;
            let target = key("doc", json!({ "doc_id": record["doc_id"] }))?.target;
            (head.changed() && target.is_some() && head.target == target).then_some(doc)
        })
        .collect()
}

fn target_scope(
    tx: &Transaction<'_>,
    scope: PackageScope,
    plan: &Reconciliation<'_>,
) -> Result<Option<Uuid>, AppError> {
    let id = match scope {
        PackageScope::Story(id) | PackageScope::LibraryItem(id) => id,
        PackageScope::Library => return Ok(None),
    };
    let id = plan.remap_object(id);
    Ok(tx.query_row(
        "SELECT scope_id FROM scopes WHERE scope_id = ?1
         UNION SELECT s.scope_id FROM objects o JOIN scopes s ON s.scope_id = o.owner_scope_id WHERE o.object_id = ?1",
        [id.as_bytes()], |row| Ok(Uuid::from_bytes(row.get(0)?)),
    ).optional()?)
}

/// Đầu và ghim nguồn của phiên bản đã bỏ trong kho. Hoàn tác đã gỡ hai dòng này nên gói cũ không được nạp lại.
fn belongs_to_removed_version(tx: &Transaction<'_>, record: &Value) -> Result<bool, AppError> {
    let field = match record["kind"].as_str() {
        Some("doc_version_tip") => "version_id",
        Some("doc_pin") if record["reason_code"] == "version_source" => "reason_ref",
        _ => return Ok(false),
    };
    let Some(version) = uuid(record, field) else {
        return Ok(false);
    };
    Ok(
        read_object(tx, version)?.and_then(|local| local.import_state())
            == Some(ImportLocalState::Purged),
    )
}

fn record_order(kind: &str) -> u8 {
    match kind {
        "object" => 0,
        "scope" => 1,
        "library" | "story" | "context" | "chapter_kind" | "format_role_set" | "asset" => 2,
        "volume" | "chapter" | "doc" | "archive_op" => 3,
        "doc_version" => 4,
        "doc_revision" => 5,
        "doc_head" => 6,
        "content_asset" => 8,
        _ => 7,
    }
}

fn content_exists(tx: &Transaction<'_>, key: &str) -> Result<bool, AppError> {
    Ok(tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM content_blobs WHERE content_key = ?1)",
        [key],
        |row| row.get(0),
    )?)
}

fn item_count(count: usize) -> Result<u32, AppError> {
    u32::try_from(count).map_err(|_| unreadable("Too many imported items"))
}

pub(super) fn conflict(detail: impl Into<String>) -> AppError {
    AppError::new("conflict.state").with_detail(detail.into())
}
