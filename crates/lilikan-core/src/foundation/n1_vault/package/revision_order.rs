//! Khóa thứ tự trong gói và thứ tự dự phòng của revision v2 cũ.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;
use uuid::Uuid;

use crate::common::error::AppError;

/// Chẩn đoán nội bộ tại biên nạp gói.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackageDiagnostic {
    /// Gói thiếu khóa bền. Thứ tự dự phòng chỉ dựa trên các revision còn trong gói.
    LegacyRevisionOrder,
}

#[derive(Default)]
pub(in crate::foundation::n1_vault) struct RevisionOrder {
    sequences: BTreeMap<Uuid, i64>,
    legacy: bool,
}

struct LegacyRevision {
    saved: i64,
    parent: Option<Uuid>,
}

impl RevisionOrder {
    pub(super) fn read(records: &[Value]) -> Result<Self, AppError> {
        let mut sequences = BTreeMap::new();
        let mut explicit = BTreeSet::new();
        let mut legacy: BTreeMap<_, BTreeMap<_, _>> = BTreeMap::new();
        for record in records
            .iter()
            .filter(|record| record["kind"] == "doc_revision" && record["codec_version"] == 1)
        {
            let id = uuid(&record["id"]).ok_or_else(|| unreadable("Invalid revision ID"))?;
            let doc =
                uuid(&record["doc_id"]).ok_or_else(|| unreadable("Invalid revision Doc ID"))?;
            if let Some(value) = record.get("write_seq") {
                let seq = value
                    .as_i64()
                    .filter(|seq| *seq > 0)
                    .ok_or_else(|| unreadable("Invalid revision write_seq"))?;
                if !explicit.insert((doc, seq)) {
                    return Err(unreadable("Duplicate revision write_seq in a Doc"));
                }
                sequences.insert(id, seq);
            } else {
                let saved = record["saved_utc_ms"]
                    .as_i64()
                    .ok_or_else(|| unreadable("Invalid revision saved_utc_ms"))?;
                let parent = uuid(&record["parent_revision_id"]);
                legacy
                    .entry(doc)
                    .or_default()
                    .insert(id, LegacyRevision { saved, parent });
            }
        }
        if explicit.iter().any(|(doc, _)| legacy.contains_key(doc)) {
            return Err(unreadable("Mixed revision write_seq in a Doc"));
        }
        let uses_legacy = !legacy.is_empty();
        for revisions in legacy.into_values() {
            order_legacy(&revisions, &mut sequences)?;
        }
        Ok(Self {
            sequences,
            legacy: uses_legacy,
        })
    }

    pub(in crate::foundation::n1_vault) fn sequence(&self, record: &Value) -> Option<i64> {
        if record["kind"] != "doc_revision" {
            return None;
        }
        uuid(&record["id"]).and_then(|id| self.sequences.get(&id).copied())
    }

    pub(in crate::foundation::n1_vault) fn diagnostic(&self) -> Option<PackageDiagnostic> {
        self.legacy
            .then_some(PackageDiagnostic::LegacyRevisionOrder)
    }
}

fn order_legacy(
    revisions: &BTreeMap<Uuid, LegacyRevision>,
    sequences: &mut BTreeMap<Uuid, i64>,
) -> Result<(), AppError> {
    let mut ready = BTreeSet::new();
    let mut children: BTreeMap<_, Vec<_>> = BTreeMap::new();
    for (&id, revision) in revisions {
        if let Some(parent) = revision
            .parent
            .filter(|parent| revisions.contains_key(parent))
        {
            children
                .entry(parent)
                .or_default()
                .push((revision.saved, id));
        } else {
            ready.insert((revision.saved, id));
        }
    }
    // Chỉ thêm con vào tập có thể xếp sau khi cha trong gói đã được xếp.
    let mut seq = 0;
    while let Some((_, id)) = ready.pop_first() {
        seq += 1;
        sequences.insert(id, seq);
        if let Some(children) = children.remove(&id) {
            ready.extend(children);
        }
    }
    if children.is_empty() {
        Ok(())
    } else {
        Err(unreadable("Cycle in legacy revision parents"))
    }
}

fn uuid(value: &Value) -> Option<Uuid> {
    value.as_str().and_then(|id| Uuid::parse_str(id).ok())
}

fn unreadable(detail: &str) -> AppError {
    AppError::new("io.unreadable").with_detail(detail)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn revision(id: u128, parent: Option<u128>, saved: i64) -> Value {
        json!({
            "id": Uuid::from_u128(id), "kind": "doc_revision", "codec_version": 1,
            "doc_id": Uuid::from_u128(100), "saved_utc_ms": saved,
            "parent_revision_id": parent.map(Uuid::from_u128),
        })
    }

    // Ca kề P-A38: cha bị dọn, hai con cùng cha và giờ trùng.
    #[test]
    fn sorts_ready_legacy_revisions_by_utc_then_id() {
        let records = [
            revision(30, None, 6),
            revision(40, Some(30), 2),
            revision(20, Some(30), 2),
            revision(10, Some(50), 5),
        ];
        let order = RevisionOrder::read(&records).unwrap();
        assert_eq!(
            records.each_ref().map(|row| order.sequence(row)),
            [Some(2), Some(4), Some(3), Some(1)]
        );
    }

    // Ca kề P-A38: chuỗi cha vòng và một Doc có khóa bền bị trùng.
    #[test]
    fn rejects_ambiguous_revision_order() {
        let mut records = [revision(10, Some(20), 1), revision(20, Some(10), 2)];
        assert_eq!(
            RevisionOrder::read(&records).err().unwrap().code,
            "io.unreadable"
        );
        records[0]["write_seq"] = json!(1);
        assert_eq!(
            RevisionOrder::read(&records).err().unwrap().code,
            "io.unreadable"
        );
        records[1]["write_seq"] = json!(1);
        assert_eq!(
            RevisionOrder::read(&records).err().unwrap().code,
            "io.unreadable"
        );
    }
}
