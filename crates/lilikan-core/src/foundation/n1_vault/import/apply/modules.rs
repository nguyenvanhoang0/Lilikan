//! Chọn, nạp và ghi biên nhận cho từng lô codec.

use std::collections::BTreeMap;

use rusqlite::Transaction;
use serde_json::Value;

use super::{
    super::{
        ImportLoadContext,
        records::{require_uuid, text, uuid},
    },
    ImportDecision, ImportRun, Reconciliation,
    children::{Action, ChildResult},
    conflict, item_count,
    receipts::{UNRESOLVED, receipt_item, signal_index},
};
use crate::{
    common::{UtcMs, error::AppError},
    foundation::n1_vault::package::RestoreCodec,
};

impl ImportRun<'_> {
    pub(super) fn module(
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
            let mut mapped = plan.remap_module(record, codec);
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
                    if parent.0 == "doc"
                        && let Some((version_field, context_field)) =
                            codec.import_working_version(record)
                        && let Some(version) = plan.accepted_working_version(
                            tx,
                            self.staged.job_id,
                            parent.1,
                            require_uuid(record, context_field)?,
                            require_uuid(record, version_field)?,
                        )?
                    {
                        mapped[version_field] = Value::String(version.to_string());
                    }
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
}
