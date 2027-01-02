//! Chọn, nạp và ghi biên nhận cho từng lô codec.

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{Connection, Transaction};
use serde_json::Value;

use super::{
    super::{
        ImportLoadContext, Remapped,
        records::{require_uuid, text, uuid},
        reference_revision,
    },
    ImportDecision, ImportRun, Reconciliation,
    children::{Action, ChildResult},
    conflict, item_count,
    receipts::{
        ItemReceipt, UNRESOLVED, committed_items, receipt_item, signal_index, value_id_receipts,
    },
};
use crate::{
    common::{UtcMs, error::AppError},
    foundation::n1_vault::{
        object_registry::{ImportLocalState, Object},
        package::{
            RestoreCodec, RestoreCodecRegistry,
            objects::{
                ensure_external_objects, local_module_object, reconnect_ledger_object,
                reconnect_module_object,
            },
        },
    },
};

#[derive(Clone, Copy)]
enum ModuleAction {
    Load(&'static str),
    Retain(&'static str),
    Refresh,
    Replace,
}

impl ModuleAction {
    fn result(self) -> &'static str {
        match self {
            Self::Load(result) | Self::Retain(result) => result,
            Self::Refresh | Self::Replace => "take_incoming",
        }
    }
}

/// Đường đi của một bản ghi độc lập, trước khi kể tới việc phải ghi gì.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum ModuleChoice {
    Purged,
    Copy,
    New,
    Same,
    Keep,
    Replace,
    Unresolved,
}

// Suy lại được từ ánh xạ của lượt nhập, nên bước nạp liên kết dựng lại được khi chạy tiếp.
fn note_copy(
    context: &mut ImportLoadContext<'_>,
    plan: &Reconciliation<'_>,
    record: &Value,
    mapped: &Value,
) -> Result<(), AppError> {
    let (id, mapped_id) = (require_uuid(record, "id")?, require_uuid(mapped, "id")?);
    if mapped_id == id {
        return Ok(());
    }
    context.copy_origins.insert(mapped_id, id);
    // M4 phân biệt Arc được chọn riêng với Arc đi theo Truyện.
    if plan.record_decision(record) == Some(ImportDecision::Copy) {
        context.copy_sources.insert(mapped_id, id);
    }
    if let (Some(source), Some(target)) = (
        uuid(record, "owner_scope_id"),
        uuid(mapped, "owner_scope_id"),
    ) && source != target
        && plan.remap_object(source) == target
    {
        context.copy_origins.insert(target, source);
    }
    Ok(())
}

impl ImportRun<'_> {
    pub(super) fn module(
        &mut self,
        tx: &Transaction<'_>,
        codecs: &RestoreCodecRegistry<'_>,
        name: &str,
        records: &[Value],
        now: UtcMs,
    ) -> Result<u32, AppError> {
        let codec = codecs
            .get(name)
            .ok_or_else(|| conflict(format!("Restore codec missing: {name}")))?;
        if let Some(plan) = &mut self.reconciliation
            && records
                .iter()
                .any(|record| !codec.anchor_bindings(record).is_empty())
        {
            plan.bindings.refresh(tx)?;
        }
        let plan = self
            .reconciliation
            .as_ref()
            .ok_or_else(|| conflict("Missing import reconciliation"))?;
        let mut to_load = Vec::new();
        let mut refreshed = false;
        let mut replacements = BTreeSet::new();
        let mut outcomes = Vec::new();
        let mut parent_actions = BTreeMap::new();
        let mut context = ImportLoadContext {
            kept_docs: self.kept_docs.clone(),
            remapped: Some(Remapped { plan, codecs }),
            ..Default::default()
        };
        let mut module_parents = BTreeMap::new();
        for record in records
            .iter()
            .filter(|record| plan.parent_row(record).is_some())
        {
            let id = require_uuid(record, "id")?;
            let kind = text(record, "kind")?;
            let key = plan.module_receipt_key(name, kind, id);
            if let Some(item) = self.committed.get(&key) {
                // Biên nhận dùng chung take_incoming cho tạo và thay. Khi tiếp tục,
                // dòng sổ đã tạo trong việc này vẫn mang hiệu lực tạo của lô lõi.
                let result = if item.result == "take_incoming"
                    && plan.record_decision(record) == Some(ImportDecision::TakeIncoming)
                    && !self.created_objects.contains(&id)
                {
                    "reuse"
                } else {
                    &item.result
                };
                self.parent_effects.observe(plan, record, &key, result);
            } else {
                let mapped = plan.remap_module(record, codec)?;
                let action =
                    self.standalone_module_action(tx, plan, codec, record, &mapped, now)?;
                // Thân cha đã được nhận nhưng ID đã có, để con đi qua Replace.
                let parent_result =
                    if matches!(action, ModuleAction::Refresh | ModuleAction::Replace) {
                        "reuse"
                    } else {
                        action.result()
                    };
                self.parent_effects
                    .observe(plan, record, &key, parent_result);
                module_parents.insert((kind, id), action);
            }
        }
        for record in records {
            let id = require_uuid(record, "id")?;
            let kind = text(record, "kind")?;
            let key = plan.module_receipt_key(name, kind, id);
            let parent = plan.child_parent(kind, id);
            let mut mapped = plan.remap_module(record, codec)?;
            context.module_records.push(mapped.clone());
            if let Some(item) = self.committed.get(&key) {
                item.require_copy_target(uuid(&mapped, "id"))?;
                self.leftovers.module(plan, parent, id, kind, &item.result);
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
                let action = if plan.unfinished_group(name, parent) {
                    Action::Add
                } else {
                    match parent_actions.entry(parent) {
                        std::collections::btree_map::Entry::Occupied(entry) => *entry.get(),
                        std::collections::btree_map::Entry::Vacant(entry) => {
                            *entry.insert(self.parent_effects.action(
                                tx,
                                plan,
                                parent,
                                self.reusable_child_groups.contains(&parent),
                            )?)
                        }
                    }
                };
                if matches!(action, Action::Replace) {
                    context.take_incoming.insert(plan.remap_object(parent.1));
                    super::parents::map_child_working_version(
                        parent,
                        codec,
                        record,
                        &mut mapped,
                        |doc, context, version| {
                            plan.accepted_working_version(
                                tx,
                                self.staged.job_id,
                                doc,
                                context,
                                version,
                            )
                        },
                    )?;
                }
                (action.result(), action.loads())
            } else {
                let action = if let Some(&action) = module_parents.get(&(kind, id)) {
                    action
                } else {
                    self.standalone_module_action(tx, plan, codec, record, &mapped, now)?
                };
                refreshed |= matches!(action, ModuleAction::Refresh);
                if matches!(action, ModuleAction::Replace) {
                    replacements.insert(mapped_id);
                }
                (
                    action.result(),
                    matches!(action, ModuleAction::Load(_) | ModuleAction::Replace),
                )
            };
            if loads {
                // Bản ghi độc lập cũng có thể đi theo phạm vi được chép.
                // Con có cha khai riêng vẫn dùng quyết định của cha.
                if parent.is_none() {
                    note_copy(&mut context, plan, record, &mapped)?;
                }
                // Mốc nguồn không vào kho cùng lô lõi khi Doc của nó giữ bản máy hay chỉ nhận chữ.
                for &(_, field) in codec.reference_revisions(record) {
                    if let Some(revision) = uuid(record, field)
                        && let Some(local) =
                            reference_revision::ensure(tx, plan, self.source, revision, now)?
                    {
                        mapped[field] = Value::String(local.to_string());
                    }
                }
                codec.validate(&mapped)?;
                to_load.push(mapped);
            }
            let target = (loads || parent.is_none() || result == "reuse").then_some(mapped_id);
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
            self.leftovers.module(plan, parent, id, kind, result);
            outcomes.push((key, result, target, kind, parent));
        }
        // Chỉ codec biết thứ tự phụ thuộc. Biên nhận vẫn theo khóa nguồn.
        let mut ledger_count = 0;
        let mut value_ids = BTreeMap::new();
        if !to_load.is_empty() {
            context.package_chapters = self
                .source
                .package
                .records
                .iter()
                .filter(|r| r["kind"] == "chapter")
                .filter_map(|r| uuid(r, "id"))
                .map(|id| plan.remap_object(id))
                .collect();
            ensure_external_objects(tx, codec, &to_load, now)?;
            for record in &to_load {
                let Some(local) = local_module_object(tx, record)? else {
                    continue;
                };
                match local.import_state() {
                    Some(ImportLocalState::Placeholder) => {
                        if let Some(source) = self.module_ledger.get(&local.object_id) {
                            let key = self.probe.compare(tx, source)?.key;
                            reconnect_ledger_object(tx, &local, &plan.remap(source), now)?;
                            receipt_item(
                                tx,
                                self.staged.job_id,
                                &key,
                                "take_incoming",
                                Some(local.object_id),
                                Some("object"),
                            )?;
                            ledger_count += 1;
                        } else {
                            reconnect_module_object(tx, &local, record, now)?;
                        }
                    }
                    Some(ImportLocalState::Purged) => {
                        return Err(super::unreadable(
                            "Module payload also declares its object as purged",
                        ));
                    }
                    _ => {}
                }
            }
            if replacements.is_empty() {
                codec.load_import(tx, &to_load, &context)?;
            } else {
                codec.load_import_with_replacements(tx, &to_load, &replacements, &context)?;
            }
            let skipped = context.skipped.take();
            if !skipped.is_empty() {
                let mut kept = Vec::with_capacity(to_load.len());
                for record in to_load {
                    let key = (
                        text(&record, "kind")?.to_owned(),
                        require_uuid(&record, "id")?,
                    );
                    if !skipped.contains(&key) {
                        kept.push(record);
                    }
                }
                to_load = kept;
                for (key, result, target, kind, parent) in &mut outcomes {
                    if target.is_some_and(|id| skipped.contains(&((*kind).to_owned(), id))) {
                        if let Some(parent) = *parent {
                            // Con chỉ được bỏ khi cha đang Lấy: phần con dựa vào có thể
                            // không vào kho cùng cha. Cha mới hay bản sao thì luôn đủ, trừ loại
                            // mà codec khai rằng thiếu vẫn đúng.
                            if !context.takes_incoming(plan.remap_object(parent.1))
                                && !codec.may_skip_child(kind)
                            {
                                return Err(AppError::new("internal.bug")
                                    .with_detail(format!("Codec skipped a child record: {key}")));
                            }
                            self.child_results.keep_local(parent, key);
                        }
                        (*result, *target) = ("keep_local", None);
                    }
                }
            }
            codec.verify_import(tx, &to_load, &context)?;
            value_ids = context.value_ids.take();
        }
        let mut processed = outcomes.len() + ledger_count;
        for (key, result, target, kind, _) in outcomes {
            receipt_item(tx, self.staged.job_id, &key, result, target, Some(kind))?;
        }
        if !value_ids.is_empty() {
            processed += value_id_receipts(tx, self.staged.job_id, name, &value_ids)?;
            if let Some(plan) = &mut self.reconciliation {
                plan.value_ids.extend(value_ids);
            }
        }
        if !to_load.is_empty() || refreshed {
            signal_index(tx, now)?;
            self.changed = true;
        }
        item_count(processed)
    }

    /// Bỏ các con mà gói không có của những cha được Lấy, ở mọi codec đã đăng ký. Cha không nhận
    /// được thân thì con ở máy ở lại. Chỉ bỏ con cũng là đã đổi nên có biên nhận riêng. Cha chưa
    /// được chọn thì không bỏ gì, ghi là chưa xử lý.
    pub(super) fn drop_extras(
        &mut self,
        tx: &Transaction<'_>,
        codecs: &RestoreCodecRegistry<'_>,
        now: UtcMs,
    ) -> Result<u32, AppError> {
        let plan = self
            .reconciliation
            .as_ref()
            .ok_or_else(|| conflict("Missing import reconciliation"))?;
        let mut count = 0;
        for &(kind, id) in &self.undecided_extras {
            self.leftovers.add(plan, id, kind, UNRESOLVED);
            let key = format!("{kind}:{id}");
            if !self.committed.contains_key(&key) {
                receipt_item(tx, self.staged.job_id, &key, UNRESOLVED, None, Some(kind))?;
                count += 1;
            }
        }
        let mut parents = BTreeMap::new();
        for &parent in &self.extra_parents {
            if matches!(
                self.parent_effects.action(tx, plan, parent, false)?,
                Action::Replace
            ) {
                parents.insert(parent.1, parent.0);
            }
        }
        let mut dropped = false;
        for codec in codecs.iter() {
            let name = codec.name();
            let records = self.source.module_records.get(name);
            let records = records.map_or(&[][..], Vec::as_slice);
            for (kind, id) in codec.drop_extra_children(tx, &parents, records)? {
                let key = format!("{name}:{kind}:{id}:removed");
                receipt_item(
                    tx,
                    self.staged.job_id,
                    &key,
                    "take_incoming",
                    Some(id),
                    Some(kind),
                )?;
                count += 1;
                dropped = true;
            }
        }
        if dropped {
            signal_index(tx, now)?;
            self.changed = true;
        }
        item_count(count)
    }

    /// Bước sau mọi lô mô-đun: nạp liên kết cho bản ghi đã nhận trong việc này. Đọc lại biên
    /// nhận trong kho để gồm cả bản ghi của lượt bị ngắt. Không thêm gì thì không ghi biên nhận,
    /// vì `take_incoming` mà kho không đổi là bằng chứng nhập sai (`ImportProof::finish`).
    pub(super) fn links(
        &mut self,
        tx: &Transaction<'_>,
        codecs: &RestoreCodecRegistry<'_>,
        now: UtcMs,
    ) -> Result<u32, AppError> {
        let plan = self
            .reconciliation
            .as_ref()
            .ok_or_else(|| conflict("Missing import reconciliation"))?;
        let mut receipts = None;
        let mut count = 0;
        for (name, records) in &self.source.module_records {
            let codec = codecs
                .get(name)
                .ok_or_else(|| conflict(format!("Restore codec missing: {name}")))?;
            let Some(key) = codec.links_receipt_key() else {
                continue;
            };
            let receipts = match &mut receipts {
                Some(receipts) => receipts,
                empty => empty.insert(committed_items(tx, self.staged.job_id)?),
            };
            if receipts.contains_key(key) {
                continue;
            }
            let mut context = ImportLoadContext {
                kept_docs: self.kept_docs.clone(),
                remapped: Some(Remapped { plan, codecs }),
                ..Default::default()
            };
            let mut accepted = Vec::new();
            for record in records {
                let id = require_uuid(record, "id")?;
                let kind = text(record, "kind")?;
                let mapped = plan.remap_module(record, codec)?;
                context.module_records.push(mapped.clone());
                if receipts
                    .get(&plan.module_receipt_key(name, kind, id))
                    .is_some_and(ItemReceipt::changed)
                {
                    if plan.child_parent(kind, id).is_none() {
                        note_copy(&mut context, plan, record, &mapped)?;
                    }
                    // Biên nhận dùng chung take_incoming cho tạo và thay, như ở `module`.
                    if plan.record_decision(record) == Some(ImportDecision::TakeIncoming)
                        && !self.created_objects.contains(&id)
                    {
                        context.take_incoming.insert(require_uuid(&mapped, "id")?);
                    }
                    accepted.push(mapped);
                }
            }
            if accepted.is_empty() || codec.load_links(tx, &accepted, Some(&context))? == 0 {
                continue;
            }
            receipt_item(tx, self.staged.job_id, key, "take_incoming", None, None)?;
            signal_index(tx, now)?;
            self.changed = true;
            count += 1;
        }
        Ok(count)
    }

    fn standalone_module_action(
        &self,
        tx: &Transaction<'_>,
        plan: &Reconciliation<'_>,
        codec: &dyn RestoreCodec,
        record: &Value,
        mapped: &Value,
        now: UtcMs,
    ) -> Result<ModuleAction, AppError> {
        Ok(match self.module_choice(tx, plan, codec, record, mapped)? {
            ModuleChoice::Purged | ModuleChoice::Keep => ModuleAction::Retain("keep_local"),
            ModuleChoice::Copy => ModuleAction::Load("copy"),
            ModuleChoice::New => ModuleAction::Load("take_incoming"),
            ModuleChoice::Same => {
                if ensure_external_objects(tx, codec, std::slice::from_ref(mapped), now)? {
                    ModuleAction::Refresh
                } else {
                    ModuleAction::Retain("reuse")
                }
            }
            ModuleChoice::Replace => ModuleAction::Replace,
            ModuleChoice::Unresolved => ModuleAction::Retain(UNRESOLVED),
        })
    }

    /// Bản ghi độc lập này sẽ đi đường nào. Chỉ đọc, để lúc kiểm lựa chọn trước lô đầu và lúc
    /// ghi dùng đúng một luật.
    pub(super) fn module_choice(
        &self,
        db: &Connection,
        plan: &Reconciliation<'_>,
        codec: &dyn RestoreCodec,
        record: &Value,
        mapped: &Value,
    ) -> Result<ModuleChoice, AppError> {
        let id = require_uuid(record, "id")?;
        let local = local_module_object(db, mapped)?;
        let state = local.as_ref().and_then(Object::import_state);
        if state == Some(ImportLocalState::Purged) {
            return Ok(ModuleChoice::Purged);
        }
        if require_uuid(mapped, "id")? != id {
            return Ok(ModuleChoice::Copy);
        }
        if state == Some(ImportLocalState::Placeholder)
            || self.created_objects.contains(&id)
            || !plan.previously_had_module(record)
        {
            // Bản ghi không có dòng ở sổ thì chỉ codec biết máy đã có nó chưa.
            return Ok(if codec.already_stored(db, mapped)? == Some(true) {
                ModuleChoice::Same
            } else {
                ModuleChoice::New
            });
        }
        if plan.module_comparison(id) == Some(super::super::ImportComparison::Same) {
            return Ok(ModuleChoice::Same);
        }
        Ok(match plan.record_decision(record) {
            Some(ImportDecision::KeepLocal) => ModuleChoice::Keep,
            Some(ImportDecision::TakeIncoming) if state == Some(ImportLocalState::Present) => {
                ModuleChoice::Replace
            }
            _ => ModuleChoice::Unresolved,
        })
    }
}
