//! Kiểm các lựa chọn với nhau trước lô ghi đầu, và kiểm lại khi chạy tiếp.

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::Connection;
use serde_json::Value;
use uuid::Uuid;

use super::{
    super::{
        ImportChoices,
        records::{require_uuid, text},
        reference_path,
    },
    ImportDecision, ImportRun, Reconciliation, conflict,
    modules::ModuleChoice,
};
use crate::{
    common::error::{AppError, FieldError},
    foundation::n1_vault::{
        import::parents::Parent,
        object_registry::{ImportLocalState, read_object},
        package::{RestoreCodec, RestoreCodecRegistry},
    },
};

impl ImportRun<'_> {
    /// Từ chối khi một bản ghi sắp nạp cần phần mà lựa chọn của mục khác không đem vào.
    /// Bản ghi đã có biên nhận không kiểm lại, vì nội dung của nó đã ở trong kho.
    pub(super) fn check_choices(
        &self,
        db: &Connection,
        plan: &Reconciliation<'_>,
        codecs: &RestoreCodecRegistry<'_>,
    ) -> Result<(), AppError> {
        let mut choices = ImportChoices::default();
        let mut batches = Vec::new();
        for (name, records) in &self.source.module_records {
            let codec = codecs
                .get(name)
                .ok_or_else(|| conflict(format!("Restore codec missing: {name}")))?;
            let mut loads = Vec::new();
            for record in records {
                let (kind, id) = (text(record, "kind")?, require_uuid(record, "id")?);
                if self
                    .committed
                    .contains_key(&plan.module_receipt_key(name, kind, id))
                {
                    continue;
                }
                let mapped = plan.remap_module(record, codec)?;
                let accepted = if let Some(parent) = plan.child_parent(kind, id) {
                    self.loads_children(db, plan, name, parent)?
                } else {
                    let choice = self.module_choice(db, plan, codec, record, &mapped)?;
                    if choice == ModuleChoice::Replace && codec.asks_target_owners() {
                        check_targets(db, codec, &mapped, codecs)?;
                    }
                    matches!(
                        choice,
                        ModuleChoice::Copy | ModuleChoice::New | ModuleChoice::Replace
                    )
                };
                if accepted {
                    if let Some(chapter) = plan.withheld_target(record, codec) {
                        return Err(missing_record("chapter", chapter));
                    }
                    choices
                        .loads
                        .insert((kind.to_owned(), require_uuid(&mapped, "id")?));
                    loads.push(mapped);
                }
            }
            batches.push((codec, loads));
        }
        for (codec, records) in batches {
            if records.is_empty() {
                continue;
            }
            if let Some((kind, id)) = codec.missing_choice(db, &records, &choices)? {
                return Err(missing_record(kind, id));
            }
        }
        Ok(())
    }

    // Cùng kết quả với `ParentEffects::action`, đoán được trước khi cha có biên nhận.
    fn loads_children(
        &self,
        db: &Connection,
        plan: &Reconciliation<'_>,
        name: &str,
        parent: Parent,
    ) -> Result<bool, AppError> {
        if plan.unfinished_group(name, parent) || plan.copies_object(parent.1) {
            return Ok(true);
        }
        if plan.withholds(parent.1) {
            return Ok(false);
        }
        let state = read_object(db, parent.1)?.and_then(|object| object.import_state());
        Ok(match state {
            Some(ImportLocalState::Purged) => false,
            Some(ImportLocalState::Present) if !self.created_objects.contains(&parent.1) => {
                plan.parent_decision(parent) == Some(ImportDecision::TakeIncoming)
            }
            _ => true,
        })
    }
}

/// Mục mà lựa chọn của tác giả không đem vào trong khi bản ghi khác sắp nạp cần nó.
fn missing_record(kind: &str, id: Uuid) -> AppError {
    let mut error = conflict(id.to_string());
    error.fields = Some(vec![FieldError {
        field: format!("{kind}:{id}"),
        reason_key: "missing_record".into(),
    }]);
    error
}

/// Hỏi codec chủ của từng loại đích. Bản ghi mang ID đích nên bản sao không bị tính nhầm.
fn check_targets(
    db: &Connection,
    codec: &dyn RestoreCodec,
    record: &Value,
    codecs: &RestoreCodecRegistry<'_>,
) -> Result<(), AppError> {
    let mut targets = BTreeMap::<&str, BTreeSet<Uuid>>::new();
    for &(path, kind) in codec.reference_targets(record) {
        reference_path::visit(record, path, &mut |leaf: &Value| {
            if let Some(id) = leaf.as_str().and_then(|text| Uuid::parse_str(text).ok()) {
                targets.entry(kind).or_default().insert(id);
            }
            Ok::<_, AppError>(())
        })?;
    }
    for (kind, ids) in targets {
        for owner in codecs.iter() {
            if let Some(id) = owner.refused_target(db, kind, &ids)? {
                return Err(conflict(id.to_string()));
            }
        }
    }
    Ok(())
}
