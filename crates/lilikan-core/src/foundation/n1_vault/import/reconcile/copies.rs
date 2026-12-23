//! Giới hạn Sao chép theo cha. Xem trước tìm ngược các lựa chọn bị chặn.
use super::super::ImportCopyRestriction;
use super::{
    AppError, BTreeMap, BTreeSet, Connection, ImportLocalState, ImportRows, OBJECTS,
    Reconciliation, Uuid, read_object,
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
    pub(in crate::foundation::n1_vault::import) fn check_copy_blocks(
        &self,
    ) -> Result<(), AppError> {
        for &((kind, id), reason) in &self.copy_blocks {
            if self.copies_object(id) {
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
