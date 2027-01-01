//! Giới hạn Sao chép theo cha. Xem trước tìm ngược các lựa chọn bị chặn.
use super::super::ImportCopyRestriction;
use super::{
    AppError, BTreeMap, BTreeSet, Connection, ImportLocalState, ImportRows, OBJECTS,
    Reconciliation, Uuid, read_object, require_uuid, text, uuid,
};
use crate::{common::error::FieldError, foundation::n1_vault::package::RestoreCodec};
use serde_json::Value;

// Bộ đọc đã kiểm mỗi lượt có đúng một gốc. Tra theo ID lượt, không dựa vào thứ tự dòng.
pub(super) fn archive_children(rows: &[Value]) -> BTreeMap<Uuid, Vec<Uuid>> {
    let roots: BTreeMap<_, _> = rows
        .iter()
        .filter(|r| r["kind"] == "archive_op")
        .filter_map(|r| Some((uuid(r, "op_id")?, uuid(r, "root_object_id")?)))
        .collect();
    let mut groups = BTreeMap::<_, Vec<_>>::new();
    if !roots.is_empty() {
        for row in rows {
            if row["kind"] == "archive_op_item"
                && row["item_role"] == "child"
                && let Some(root) = uuid(row, "op_id").and_then(|op| roots.get(&op))
                && let Some(id) = uuid(row, "object_id")
            {
                groups.entry(*root).or_default().push(id);
            }
        }
    }
    groups
}

/// Thêm các Doc mà codec khai bản ghi này sở hữu.
pub(super) fn owned_docs<'a>(
    codec: &dyn RestoreCodec,
    row: &'a Value,
    owned: &mut Vec<(&'a str, Uuid, Uuid)>,
) -> Result<(), AppError> {
    for path in codec.owned_documents(row) {
        super::super::reference_path::visit(row, path, &mut |leaf: &Value| {
            // Trường trống là bản ghi chưa có nội dung. ID hỏng đã bị bước kiểm gói từ chối.
            if let Some(doc) = leaf.as_str().and_then(|id| Uuid::parse_str(id).ok()) {
                owned.push((text(row, "kind")?, require_uuid(row, "id")?, doc));
            }
            Ok::<_, AppError>(())
        })?;
    }
    Ok(())
}

// Các lựa chọn trực tiếp hoặc gián tiếp làm phát sinh bản sao của đối tượng.
fn sources(parents: &BTreeMap<Uuid, Vec<Uuid>>, id: Uuid) -> BTreeSet<Uuid> {
    let mut seen = BTreeSet::new();
    let mut pending = vec![id];
    while let Some(current) = pending.pop() {
        if seen.insert(current) {
            pending.extend(parents.get(&current).into_iter().flatten());
        }
    }
    seen
}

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
        for (&root, members) in &self.archive_children {
            if !self.copies_object(root) && members.iter().any(|&id| self.copies_object(id)) {
                return Err(super::super::apply::conflict(format!(
                    "Copy requires archive root {root}"
                )));
            }
        }
        // Hai bản sao sẽ trỏ chung một Doc: sửa một bản là đổi cả bản kia. Codec chủ cũng từ
        // chối, nhưng chỉ sau khi chữ và Truyện đã chép.
        let mut owners = BTreeMap::new();
        for &(kind, id, doc) in &self.owned_docs {
            if self.copies.contains_key(&(self.namespace(kind, id), id))
                && let Some(other) = owners.insert(doc, id)
                && other != id
            {
                return Err(super::unreadable(format!(
                    "Copied records {other} and {id} share document {doc}"
                )));
            }
        }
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
        if self.copy_blocks.is_empty() && self.archive_children.is_empty() {
            return Ok(Vec::new());
        }
        let graph = self.copy_graph(source.core.iter().chain(source.modules.values().flatten()));
        let mut parents = BTreeMap::<Uuid, Vec<Uuid>>::new();
        for ((owner_space, owner), children) in graph {
            for (space, id) in children {
                if space == OBJECTS && owner_space == OBJECTS {
                    parents.entry(id).or_default().push(owner);
                }
            }
        }
        let mut choices = BTreeMap::new();
        let mut restrictions = BTreeSet::new();
        let mut add = |source_id, kind: &str, parent_id, reason: &str| -> Result<(), AppError> {
            // Dòng giữ chỗ vẫn nhận bản sao từ tổ tiên nhưng bỏ qua lựa chọn trực tiếp.
            if let std::collections::btree_map::Entry::Vacant(entry) = choices.entry(source_id) {
                entry.insert(
                    self.namespaces
                        .get(&source_id)
                        .is_some_and(|s| s.contains(OBJECTS))
                        && !ignored_choice(db, source_id)?,
                );
            }
            if choices[&source_id] {
                restrictions.insert(ImportCopyRestriction {
                    source_id,
                    parent_kind: kind.into(),
                    parent_id,
                    reason_key: reason.into(),
                });
            }
            Ok(())
        };
        for &((kind, id), reason) in &self.copy_blocks {
            for source_id in sources(&parents, id) {
                add(source_id, kind, id, reason)?;
            }
        }
        for (&root, members) in &self.archive_children {
            // Chọn cả Truyện hoặc gốc cũng kéo con, nhưng không làm tách nhóm.
            let with_root = sources(&parents, root);
            let kind = self
                .source_kinds
                .get(&root)
                .ok_or_else(|| super::unreadable(format!("Missing archive root {root}")))?;
            for &member in members {
                for &source_id in sources(&parents, member).difference(&with_root) {
                    add(source_id, kind, root, "conflict.state")?;
                }
            }
        }
        Ok(restrictions.into_iter().collect())
    }
}
