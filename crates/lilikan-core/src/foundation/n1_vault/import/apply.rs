//! Ghi các nhóm phụ thuộc đã xác thực và biên nhận của chúng qua hàng việc N1.

use std::{
    collections::{BTreeMap, BTreeSet},
    num::NonZeroU32,
    sync::atomic::AtomicBool,
};

use rusqlite::{OptionalExtension, Transaction};
use serde::Serialize;
use serde_json::{Value, json};
use uuid::Uuid;

use super::{
    super::{
        jobs::{JobBatch, JobPhase, JobRequest, JobStatus},
        package::{
            PackageManifest, PackageScope, RestoreCodec, RestoreCodecRegistry, RestorePackage,
        },
        rebuild::rows::RestoreRows,
        storage::{DbFile, Vault},
    },
    ImportLoadContext, StagedImport, foreign,
    reconcile::{Reconciliation, apply_head},
    records::{self, CompareRows, Match, require_uuid, text, unreadable, uuid},
    resume::{ImportProof, completed_codec_names, job_status},
};
use crate::{
    common::{UtcMs, clock::SystemClock, error::AppError},
    foundation::n4_versions::rebuild_rows::restore_blob,
};

mod assets;
mod children;
mod receipts;

use children::{Action, ChildResult, ChildResults, ParentEffects};
use receipts::{
    CommittedItems, IDENTITY_CONFLICT, UNRESOLVED, accepted_heads, committed_items, complete,
    receipt_item, signal_index,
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

/// Phạm vi gói và kết quả việc đã ghi. Codec lạ được giữ để nhập lại sau.
#[derive(Debug)]
pub struct ImportResult {
    pub scope: PackageScope,
    pub unsupported_codecs: Vec<String>,
    pub status: JobStatus,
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
        proof.finish(vault, &staged, &status, &clock)?;
        return Ok(ImportResult {
            scope,
            unsupported_codecs,
            status,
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
    proof.bind(&staged, has_job, &clock)?;
    let foreign_records = foreign::read(source, path)?;
    let mut assets = assets::prepare(vault, source, path)?;
    vault.enqueue_job(JobRequest {
        job_id: staged.job_id,
        job_kind: "vault_import",
        scope_id: None,
        format_code: Some("package"),
    })?;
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
        created_objects: BTreeSet::new(),
        parent_effects: ParentEffects::default(),
        child_results: ChildResults::default(),
    };
    let mut batches = source.module_records.iter();
    let mut first = true;
    let mut foreign_records = Some(foreign_records);
    let status = vault.run_job(staged.job_id, cancel, |tx, _| {
        let now = vault.utc_now_ms()?;
        // Doc mới có khóa ngoại vòng giữa phiên bản, revision, tip và đầu.
        tx.pragma_update(None, "defer_foreign_keys", true)?;
        let mut count = 0;
        if first {
            first = false;
            import.committed = committed_items(tx, staged.job_id)?;
            let accepted = accepted_heads(tx, &staged)?;
            let plan = Reconciliation::inspect(
                tx,
                source,
                &request.decisions,
                &mut import.probe,
                &accepted,
                codecs,
                &|id, namespace| proof.copy_id(id, namespace),
            )?;
            // Kiểm lại ngay tại biên ghi. Lô đã bền không được tự xung đột khi tiếp tục.
            for (name, records) in &source.module_records {
                let codec = codecs
                    .get(name)
                    .ok_or_else(|| conflict(format!("Restore codec missing: {name}")))?;
                let mut pending = Vec::new();
                let group = if import.committed.is_empty() {
                    records
                } else {
                    for record in records {
                        let id = require_uuid(record, "id")?;
                        let key = plan.module_receipt_key(name, text(record, "kind")?, id);
                        if !import.committed.contains_key(&key) {
                            pending.push(record.clone());
                        }
                    }
                    &pending
                };
                if !group.is_empty()
                    && let Some(first_conflict) = codec.check_conflicts(tx, group)?.first()
                {
                    return Err(conflict(json!(first_conflict).to_string()));
                }
            }
            import.changed = import.committed.values().any(|item| item.changed());
            import.created_objects = import
                .committed
                .iter()
                .filter(|(key, item)| key.starts_with("object:") && item.changed())
                .filter_map(|(_, item)| item.target)
                .collect();
            count = import.core(tx, plan, &mut assets, now)?;
            if let Some(count) = NonZeroU32::new(count) {
                check_references(tx)?;
                return Ok(JobBatch::More(count));
            }
        }
        for (name, records) in batches.by_ref() {
            let codec = codecs
                .get(name)
                .ok_or_else(|| conflict(format!("Restore codec missing: {name}")))?;
            count = import.module(tx, codec, name, records, now)?;
            if let Some(count) = NonZeroU32::new(count) {
                check_references(tx)?;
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
        let report = complete(
            tx,
            &staged,
            proof.receipt_id(),
            import.scope_id,
            import.changed,
            now,
            (&import.child_results, &import.parent_effects),
        )?;
        check_references(tx)?;
        Ok(JobBatch::Done {
            item_count: count,
            receipt: Some(report),
        })
    })?;
    crate::common::breakpoint::breakpoint!("import.after_final_commit");
    proof.finish(vault, &staged, &status, &clock)?;
    Ok(ImportResult {
        scope,
        unsupported_codecs,
        status,
    })
}

fn require_matching_library(vault: &Vault, manifest: &PackageManifest) -> Result<(), AppError> {
    if manifest.scope == PackageScope::Library {
        let target = vault.read(DbFile::Workspace, |db| {
            Ok(db
                .query_row(
                    "SELECT vault_id FROM vault_info WHERE singleton = 1",
                    [],
                    |row| row.get::<_, [u8; 16]>(0).map(Uuid::from_bytes),
                )
                .optional()?)
        })?;
        if manifest.vault_id.is_none() || manifest.vault_id != target {
            return Err(conflict("Full library import requires the same vault ID"));
        }
    }
    Ok(())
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
    created_objects: BTreeSet<Uuid>,
    parent_effects: ParentEffects,
    child_results: ChildResults,
}

impl<'a> ImportRun<'a> {
    fn module(
        &mut self,
        tx: &Transaction<'_>,
        codec: &dyn RestoreCodec,
        name: &str,
        records: &[Value],
        now: UtcMs,
    ) -> Result<u32, AppError> {
        let plan = self
            .reconciliation
            .as_ref()
            .ok_or_else(|| conflict("Missing import reconciliation"))?;
        let mut to_load = Vec::new();
        let mut outcomes = Vec::new();
        let mut parent_actions = BTreeMap::new();
        let mut context = ImportLoadContext::default();
        let mut module_parents = BTreeMap::new();
        for record in records
            .iter()
            .filter(|record| plan.parent_row(record).is_some())
        {
            let id = require_uuid(record, "id")?;
            let kind = text(record, "kind")?;
            let key = plan.module_receipt_key(name, kind, id);
            if let Some(item) = self.committed.get(&key) {
                self.parent_effects
                    .observe(plan, record, &key, &item.result);
            } else {
                let mapped = plan.remap_module(record, codec);
                let result = self.standalone_module_result(tx, plan, codec, record, &mapped)?;
                self.parent_effects.observe(plan, record, &key, result);
                module_parents.insert((kind, id), result);
            }
        }
        for record in records {
            let id = require_uuid(record, "id")?;
            let kind = text(record, "kind")?;
            let key = plan.module_receipt_key(name, kind, id);
            let parent = plan.child_parent(kind, id);
            let mapped = plan.remap_module(record, codec);
            if let Some(item) = self.committed.get(&key) {
                item.require_copy_target(uuid(&mapped, "id"))?;
                if let Some(parent) = parent {
                    self.child_results.push(ChildResult {
                        parent,
                        key,
                        module: name.to_owned(),
                        kind: kind.to_owned(),
                        id,
                        result: item.result.clone(),
                        target: item.target,
                    });
                }
                continue;
            }
            let mapped_id = require_uuid(&mapped, "id")?;
            let (result, loads) = if let Some(parent) = parent {
                let action = match parent_actions.entry(parent) {
                    std::collections::btree_map::Entry::Occupied(entry) => *entry.get(),
                    std::collections::btree_map::Entry::Vacant(entry) => {
                        *entry.insert(self.parent_effects.action(tx, plan, parent)?)
                    }
                };
                if matches!(action, Action::Replace) {
                    context.take_incoming.insert(plan.remap_object(parent.1));
                }
                (action.result(), action.loads())
            } else {
                let result = if let Some(&result) = module_parents.get(&(kind, id)) {
                    result
                } else {
                    self.standalone_module_result(tx, plan, codec, record, &mapped)?
                };
                (result, matches!(result, "take_incoming" | "copy"))
            };
            if loads {
                codec.validate(&mapped)?;
                to_load.push(mapped);
            }
            let target = (loads || parent.is_none()).then_some(mapped_id);
            if let Some(parent) = parent {
                self.child_results.push(ChildResult {
                    parent,
                    key: key.clone(),
                    module: name.to_owned(),
                    kind: kind.to_owned(),
                    id,
                    result: result.to_owned(),
                    target,
                });
            }
            outcomes.push((key, result, target, kind));
        }
        // Chỉ codec biết thứ tự phụ thuộc. Biên nhận vẫn theo khóa nguồn.
        if !to_load.is_empty() {
            codec.load_import(tx, &to_load, &context)?;
            codec.verify(tx, &to_load)?;
        }
        let processed = outcomes.len();
        for (key, result, target, kind) in outcomes {
            receipt_item(tx, self.staged.job_id, &key, result, target, Some(kind))?;
        }
        if !to_load.is_empty() {
            signal_index(tx, now)?;
            self.changed = true;
        }
        item_count(processed)
    }

    fn standalone_module_result(
        &self,
        tx: &Transaction<'_>,
        plan: &Reconciliation<'_>,
        codec: &dyn RestoreCodec,
        record: &Value,
        mapped: &Value,
    ) -> Result<&'static str, AppError> {
        let id = require_uuid(record, "id")?;
        if require_uuid(mapped, "id")? != id {
            return Ok("copy");
        }
        if self.created_objects.contains(&id) || !plan.previously_had_module(record) {
            return Ok("take_incoming");
        }
        match codec.verify(tx, std::slice::from_ref(mapped)) {
            Ok(()) => Ok("reuse"),
            Err(error) if error.code == "io.unreadable" => {
                if plan.record_decision(record) == Some(ImportDecision::KeepLocal) {
                    Ok("keep_local")
                } else {
                    Ok(UNRESOLVED)
                }
            }
            Err(error) => Err(error),
        }
    }

    fn core(
        &mut self,
        tx: &Transaction<'_>,
        plan: Reconciliation<'a>,
        assets: &mut assets::Prepared,
        now: UtcMs,
    ) -> Result<u32, AppError> {
        let source = self.source;
        let mut ordered = source.package.records.iter().collect::<Vec<_>>();
        ordered.sort_by_key(|record| record_order(record["kind"].as_str().unwrap_or_default()));
        let mut rows = RestoreRows::loading(tx);
        let mut count = 0;
        let mut changed = false;
        for record in ordered {
            if plan.refers_to_module(record) {
                self.deferred.push(record);
            } else if let Some(wrote) =
                self.apply_record(tx, &mut rows, &plan, record, assets, now)?
            {
                changed |= wrote;
                count += 1;
            }
        }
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
        let record = plan.remap(original);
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
            self.parent_effects
                .observe(plan, original, &key, &item.result);
            return Ok(None);
        }
        let copied = plan.is_copy(original);
        let mut changed = false;
        let result = if plan.identity_conflict(original) {
            if comparison.state == Match::Same {
                "reuse"
            } else {
                IDENTITY_CONFLICT
            }
        } else if comparison.state == Match::Same {
            assets::publish_for(self.vault, tx, &record, assets)?;
            "reuse"
        } else if let Some(local) = if copied {
            None
        } else {
            plan.reused_working_target(tx, &mut self.probe, original, &record)?
        } {
            target = Some(local);
            "reuse"
        } else if let Some(doc) = plan
            .changed_document(original)
            .filter(|_| !copied && kind != "doc")
        {
            match plan.doc_decision(doc) {
                Some(ImportDecision::TakeIncoming) if kind == "doc_head" => {
                    if let Some(revision) = apply_head(tx, &record, source, now)? {
                        target = Some(revision);
                        changed = true;
                        "take_incoming"
                    } else {
                        UNRESOLVED
                    }
                }
                Some(ImportDecision::KeepLocal | ImportDecision::TakeIncoming) => "keep_local",
                _ => UNRESOLVED,
            }
        } else if comparison.state == Match::New
            && !copied
            && let Some(doc) = plan.missing_reused_revision_dependency(tx, original)?
        {
            if plan.doc_decision(doc) == Some(ImportDecision::KeepLocal) {
                "keep_local"
            } else {
                UNRESOLVED
            }
        } else if plan.targets_local_library(original) && comparison.state != Match::New {
            "keep_local"
        } else if comparison.state == Match::New
            && kind == "content_asset"
            && !content_exists(tx, text(&record, "content_key")?)?
        {
            // Nội dung của revision bỏ qua không kéo một tham chiếu ảnh mồ côi vào lô.
            "keep_local"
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
            }
            records::load(tx, rows, &record)?;
            changed = true;
            if copied { "copy" } else { "take_incoming" }
        } else if plan.record_decision(original) == Some(ImportDecision::KeepLocal) {
            "keep_local"
        } else {
            UNRESOLVED
        };
        self.parent_effects.observe(plan, original, &key, result);
        receipt_item(tx, self.staged.job_id, &key, result, target, Some(kind))?;
        Ok(Some(changed))
    }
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

pub(super) fn check_references(tx: &Transaction<'_>) -> Result<(), AppError> {
    let bad: Option<(String, String)> = tx
        .query_row(
            r#"SELECT "table", parent FROM pragma_foreign_key_check LIMIT 1"#,
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    if let Some((table, parent)) = bad {
        return Err(unreadable(format!(
            "Invalid reference from {table} to {parent}"
        )));
    }
    Ok(())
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
