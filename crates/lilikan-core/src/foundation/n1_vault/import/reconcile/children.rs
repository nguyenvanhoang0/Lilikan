//! So các nhóm con trước khi hòa giải, trên cùng ánh xạ được dùng để nạp.

use uuid::Uuid;

use super::{
    AppError, BTreeMap, BTreeSet, CompareRows, Connection, ImportLocalState, ImportRows, Match,
    Parent, Reconciliation, RestoreCodecRegistry, parents, read_object, require_uuid, text,
};

impl Reconciliation<'_> {
    /// So con theo bản ghi đích, chỉ với cha đã khớp cả thân và đầu làm việc.
    pub(in crate::foundation::n1_vault::import) fn compare_child_groups<'r>(
        &self,
        db: &Connection,
        probe: &mut CompareRows,
        source: ImportRows<'_>,
        codecs: &RestoreCodecRegistry<'_>,
        result: impl Fn(&str) -> Option<&'r str>,
    ) -> Result<BTreeMap<Parent, bool>, AppError> {
        let mut parents = BTreeSet::new();
        for (&id, &kind) in &self.parent_kinds {
            let parent = (kind, id);
            if self.parent_decision(parent).is_none()
                && !self.copies_object(id)
                && read_object(db, self.remap_object(id))?.is_some_and(|local| {
                    local.kind == kind && local.import_state() == Some(ImportLocalState::Present)
                })
            {
                parents.insert(parent);
            }
        }
        if parents.is_empty() {
            return Ok(BTreeMap::new());
        }

        for record in source.core {
            let Some(parent) = self
                .parent_row(record)
                .filter(|parent| parents.contains(parent))
            else {
                continue;
            };
            let mapped = self.remap(record);
            let comparison = probe.compare(db, &mapped)?;
            let key = if mapped == *record {
                comparison.key
            } else {
                probe.compare(db, record)?.key
            };
            // Cha vừa được tạo ở lô trước vẫn phải nạp con khi tiếp tục cùng việc.
            if result(&key).is_some_and(|state| state != "reuse")
                || self.identity_conflict(record)
                || (comparison.state != Match::Same
                    && self
                        .reused_working_target(db, probe, record, &mapped)?
                        .is_none())
            {
                parents.remove(&parent);
            }
        }
        for (name, records) in source.modules {
            let Some(codec) = codecs.get(name) else {
                continue;
            };
            for record in records {
                let Some(parent) = self
                    .parent_row(record)
                    .filter(|parent| parents.contains(parent))
                else {
                    continue;
                };
                let key = self.module_receipt_key(name, parent.0, parent.1);
                if result(&key).is_some_and(|state| state != "reuse")
                    || !parents::module_matches(db, codec, &self.remap_module(record, codec))?
                {
                    parents.remove(&parent);
                }
            }
        }

        let mut groups = BTreeMap::new();
        for (name, records) in source.modules {
            let Some(codec) = codecs.get(name) else {
                continue;
            };
            for record in records {
                let kind = text(record, "kind")?;
                let id = require_uuid(record, "id")?;
                let Some(parent) = self
                    .child_parent(kind, id)
                    .filter(|parent| parents.contains(parent))
                else {
                    continue;
                };
                if result(&self.module_receipt_key(name, kind, id)).is_some() {
                    continue;
                }
                let mut mapped = self.remap_module(record, codec);
                parents::map_child_working_version(
                    parent,
                    codec,
                    record,
                    &mut mapped,
                    |doc, context, version| Ok(self.reused_working_version(doc, context, version)),
                )?;
                let same = parents::module_matches(db, codec, &mapped)?;
                *groups.entry(parent).or_insert(true) &= same;
            }
        }
        Ok(groups)
    }

    fn reused_working_version(&self, doc: Uuid, context: Uuid, version: Uuid) -> Option<Uuid> {
        let address = (doc, context);
        let source = self.working_heads.get(&address)?;
        let reused = self.reused_heads.get(&address)?;
        // Chỉ tái dùng ánh xạ từ đầu đã được đối chiếu với đầu đang viết.
        (source.version == version && reused.across_versions).then_some(reused.local_version)
    }
}
