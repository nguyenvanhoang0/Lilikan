//! Đồ thị sở hữu của gói. Nhập lan xuống con, xem trước tìm ngược các lựa chọn bị chặn.
use super::super::ImportCopyRestriction;
use super::{
    AppError, BTreeMap, BTreeSet, Connection, CopyGraph, ImportLocalState, ImportRows, OBJECTS,
    Reconciliation, RecordKey, Uuid, Value, copied_id, read_object, record_key, uuid,
};
use crate::common::error::FieldError;

pub(super) fn ignored_choice(db: &Connection, id: Uuid) -> Result<bool, AppError> {
    Ok(read_object(db, id)?.is_some_and(|local| {
        matches!(
            local.import_state(),
            Some(ImportLocalState::Placeholder | ImportLocalState::Purged)
        )
    }))
}

impl<'a> Reconciliation<'a> {
    fn copy_graph(&self, records: impl Iterator<Item = &'a Value>) -> CopyGraph<'a> {
        let mut children = BTreeMap::<RecordKey<'_>, Vec<RecordKey<'_>>>::new();
        for (&doc, &chapter) in &self.chapters {
            children
                .entry((OBJECTS, chapter))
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
            let parent_field = match record["kind"].as_str() {
                Some("context") => "scope_id",
                Some("volume" | "chapter") => "story_id",
                Some("doc_version" | "doc_revision" | "text_anchor" | "doc_checkpoint") => "doc_id",
                Some("provenance") => "dest_object_id",
                _ => "owner_scope_id",
            };
            if let Some(parent) = uuid(record, parent_field) {
                children.entry((OBJECTS, parent)).or_default().push(child);
            }
        }
        children
    }

    pub(super) fn extend_copies(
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

    pub(in crate::foundation::n1_vault::import) fn check_copy_blocks(
        &self,
    ) -> Result<(), AppError> {
        for &((kind, id), reason) in &self.copy_blocks {
            if self.copies.contains_key(&(OBJECTS, id)) {
                let mut error = AppError::new("conflict.state")
                    .with_detail(format!("Copy blocked for parent {kind} {id}"));
                error.fields = Some(vec![FieldError {
                    field: "decisions".into(),
                    reason_key: reason.into(),
                }]);
                return Err(error);
            }
        }
        Ok(())
    }

    pub(in crate::foundation::n1_vault::import) fn copy_restrictions(
        &self,
        db: &Connection,
        source: ImportRows<'a>,
    ) -> Result<Vec<ImportCopyRestriction>, AppError> {
        if self.copy_blocks.is_empty() {
            return Ok(Vec::new());
        }
        let graph = self.copy_graph(source.core.iter().chain(source.modules.values().flatten()));
        let mut parents = BTreeMap::<Uuid, Vec<Uuid>>::new();
        for ((_, owner), children) in graph {
            for (space, id) in children {
                if space == OBJECTS {
                    parents.entry(id).or_default().push(owner);
                }
            }
        }
        let mut choices = BTreeMap::new();
        let mut restrictions = Vec::new();
        for &((kind, id), reason) in &self.copy_blocks {
            let mut seen = BTreeSet::new();
            let mut pending = vec![id];
            while let Some(source_id) = pending.pop() {
                if !seen.insert(source_id) {
                    continue;
                }
                // Dòng giữ chỗ bỏ qua lựa chọn trực tiếp nhưng vẫn nhận bản sao từ tổ tiên.
                pending.extend(parents.get(&source_id).into_iter().flatten());
                if let std::collections::btree_map::Entry::Vacant(entry) = choices.entry(source_id)
                {
                    entry.insert(
                        self.namespaces
                            .get(&source_id)
                            .is_some_and(|s| s.contains(OBJECTS))
                            && !ignored_choice(db, source_id)?,
                    );
                }
                if choices[&source_id] {
                    restrictions.push(ImportCopyRestriction {
                        source_id,
                        parent_kind: kind.into(),
                        parent_id: id,
                        reason_key: reason.into(),
                    });
                }
            }
        }
        Ok(restrictions)
    }
}
