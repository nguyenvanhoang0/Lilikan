//! Mục đang giống hệt nhưng sẽ thành khác khi một mục khác được Sao chép.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;
use uuid::Uuid;

use super::{
    AppError, CopyGraph, ImportRows, OBJECTS, Reconciliation, RecordKey, RestoreCodecRegistry,
    require_uuid, text,
};

/// Mục nào kéo mục nào, dựng một lần cho cả bản xem trước.
pub(in crate::foundation::n1_vault::import) struct CopyPulls<'a> {
    graph: CopyGraph<'a>,
    /// Đích được trỏ tới, rồi các bản ghi mô-đun trỏ tới nó.
    referrers: BTreeMap<RecordKey<'a>, BTreeSet<Referrer<'a>>>,
}

/// Bản ghi mô-đun và mục mang quyết định của nó: cha đã khai, hoặc chính nó.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(in crate::foundation::n1_vault::import) struct Referrer<'a> {
    pub(in crate::foundation::n1_vault::import) item: Uuid,
    key: RecordKey<'a>,
}

impl<'a> Reconciliation<'a> {
    pub(in crate::foundation::n1_vault::import) fn copy_pulls(
        &self,
        source: ImportRows<'a>,
        codecs: &RestoreCodecRegistry<'_>,
    ) -> Result<CopyPulls<'a>, AppError> {
        let mut referrers = BTreeMap::<_, BTreeSet<_>>::new();
        for (name, records) in source.modules {
            let Some(codec) = codecs.get(name) else {
                continue;
            };
            for record in records {
                let referrer = self.referrer(record)?;
                self.map_module(record, codec, &mut |(space, id), _| {
                    // Lấy lại tên loại sống cùng gói; đích ngoài gói thì không chép được.
                    let space = *self.namespaces.get(&id)?.get(space)?;
                    referrers.entry((space, id)).or_default().insert(referrer);
                    None
                });
            }
        }
        Ok(CopyPulls {
            graph: self.copy_graph(source.core.iter().chain(source.modules.values().flatten())),
            referrers,
        })
    }

    fn referrer(&self, record: &'a Value) -> Result<Referrer<'a>, AppError> {
        let (kind, id) = (text(record, "kind")?, require_uuid(record, "id")?);
        let item = self.child_parent(kind, id).map_or(id, |(_, parent)| parent);
        Ok(Referrer {
            item,
            key: (self.namespace(kind, id), id),
        })
    }
}

impl CopyPulls<'_> {
    /// Mục cần quyết định thêm khi chỉ Sao chép `id`: có bản ghi trỏ vào phần được chép mà
    /// chính nó không đi theo.
    pub(in crate::foundation::n1_vault::import) fn pulled(&self, id: Uuid) -> BTreeSet<Uuid> {
        let mut copied = BTreeSet::from([(OBJECTS, id)]);
        let mut pending = vec![(OBJECTS, id)];
        while let Some(key) = pending.pop() {
            for &child in self.graph.get(&key).into_iter().flatten() {
                if copied.insert(child) {
                    pending.push(child);
                }
            }
        }
        copied
            .iter()
            .filter_map(|key| self.referrers.get(key))
            .flatten()
            .filter(|from| !copied.contains(&from.key) && !copied.contains(&(OBJECTS, from.item)))
            .map(|from| from.item)
            .collect()
    }
}
