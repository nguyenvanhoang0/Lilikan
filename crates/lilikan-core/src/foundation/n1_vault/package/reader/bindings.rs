//! Chỉ lấy bằng chứng từ bản ghi lõi của gói, trước khi đổi ID hay ghi kho.
use super::{ReadError, identity::record_uuid};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use uuid::Uuid;

#[derive(Default)]
pub(super) struct Bindings {
    docs: BTreeSet<Uuid>,
    anchors: BTreeMap<Uuid, Uuid>,
    revisions: BTreeMap<(Uuid, u64), Option<Uuid>>,
}
impl Bindings {
    pub(super) fn collect<'a>(rows: impl Iterator<Item = &'a Value>) -> Self {
        let mut index = Self::default();
        for row in rows {
            match row["kind"].as_str() {
                Some("doc") => {
                    if let Some(id) = record_uuid(row, "id") {
                        index.docs.insert(id);
                    }
                }
                Some("text_anchor") => {
                    if let (Some(a), Some(d)) =
                        (record_uuid(row, "anchor_id"), record_uuid(row, "doc_id"))
                    {
                        index.anchors.insert(a, d);
                    }
                }
                Some("anchor_revision") => {
                    if let (Some(a), Some(n)) =
                        (record_uuid(row, "anchor_id"), row["binding_no"].as_u64())
                    {
                        // Khóa lặp không xác định duy nhất một lần gắn.
                        index
                            .revisions
                            .entry((a, n))
                            .and_modify(|doc| *doc = None)
                            .or_insert_with(|| record_uuid(row, "doc_id"));
                    }
                }
                _ => {}
            }
        }
        index
    }
    pub(super) fn check(
        &self,
        codec: &str,
        row: &Value,
        (path, anchor, binding, doc): (&str, &str, &str, &str),
    ) -> Result<(), ReadError> {
        let mut verify = |item: &Value| {
            if [anchor, binding, doc]
                .iter()
                .all(|&field| item[field].is_null())
            {
                return Ok(());
            }
            if let (Some(a), Some(n), Some(d)) = (
                record_uuid(item, anchor),
                item[binding].as_u64(),
                record_uuid(item, doc),
            ) && self.docs.contains(&d)
                && self.anchors.get(&a) == Some(&d)
                && self.revisions.get(&(a, n)) == Some(&Some(d))
            {
                return Ok(());
            }
            Err(ReadError::invalid(
                codec,
                format!("Invalid anchor binding at {path}.{anchor}"),
            ))
        };
        if path.is_empty() {
            verify(row)
        } else {
            super::super::super::import::reference_path::visit(row, path, &mut verify)
        }
    }
}
