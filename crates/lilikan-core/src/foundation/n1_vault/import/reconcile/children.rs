//! So các nhóm con trước khi hòa giải, trên cùng ánh xạ được dùng để nạp.

use serde_json::Value;
use uuid::Uuid;

use super::{
    AppError, BTreeMap, BTreeSet, CompareRows, Connection, ImportComparison, ImportDecision,
    ImportLocalState, ImportRows, Match, Parent, Reconciliation, RestoreCodec,
    RestoreCodecRegistry, parents, read_object, require_uuid, text,
};

use crate::foundation::n1_vault::package::IncomingSupport;

type ChildPreview<'a> = (
    &'a mut BTreeMap<Parent, Vec<Uuid>>,
    &'a mut BTreeMap<Uuid, IncomingSupport>,
);

fn collect_bound_kept_docs(
    record: &Value,
    codec: &dyn RestoreCodec,
    hypothetical: &super::super::ImportCompareContext,
    out: &mut BTreeSet<Uuid>,
) {
    let mut take = |item: &Value, doc_field: &str| {
        if let Some(doc) = super::uuid(item, doc_field)
            && hypothetical.keeps_local_doc(doc)
        {
            out.insert(doc);
        }
    };
    for &(path, _anchor, _binding, doc_field) in codec.anchor_bindings(record) {
        if path.is_empty() {
            take(record, doc_field);
        } else {
            let Ok(()) = super::super::reference_path::visit(record, path, &mut |item| {
                take(item, doc_field);
                Ok::<_, std::convert::Infallible>(())
            });
        }
    }
}

impl Reconciliation<'_> {
    /// Chỉ so đối tượng độc lập có thật ở đích. Khi tiếp tục, bỏ lô đã bền
    /// và dòng sổ vừa tạo ở lô lõi nhưng chưa có thân mô-đun.
    pub(in crate::foundation::n1_vault::import) fn compare_modules(
        &mut self,
        db: &Connection,
        source: ImportRows<'_>,
        codecs: &RestoreCodecRegistry<'_>,
        skip: impl Fn(&str, Uuid) -> bool,
        mut settled: Option<&mut BTreeMap<Uuid, Vec<Uuid>>>,
    ) -> Result<(), AppError> {
        let context = self.compare_context();
        let hypothetical = settled
            .is_some()
            .then(|| super::super::ImportCompareContext::new(self.kept_docs(true)));
        for (name, records) in source.modules {
            let Some(codec) = codecs.get(name) else {
                continue;
            };
            for record in records {
                let id = require_uuid(record, "id")?;
                let kind = text(record, "kind")?;
                if self.child_parent(kind, id).is_some()
                    || !self.previously_had_module(record)
                    || self.copies_object(id)
                    || skip(&self.module_receipt_key(name, kind, id), id)
                    || !read_object(db, id)?
                        .is_some_and(|o| o.import_state() == Some(ImportLocalState::Present))
                {
                    continue;
                }
                let mapped = self.remap_module(record, codec)?;
                let comparison = codec.matches_existing_import(db, &mapped, &context)?;
                if comparison == ImportComparison::Different
                    && let (Some(out), Some(hypothetical)) = (settled.as_deref_mut(), &hypothetical)
                    && !hypothetical.is_empty()
                    && codec.matches_existing_import(db, &mapped, hypothetical)?
                        == ImportComparison::Same
                {
                    let mut docs = BTreeSet::new();
                    collect_bound_kept_docs(&mapped, codec, hypothetical, &mut docs);
                    if !docs.is_empty() {
                        out.insert(id, docs.into_iter().collect());
                    }
                }
                self.module_comparisons.insert(id, comparison);
            }
        }
        Ok(())
    }

    /// Hỏi lại codec cho mọi mục khác nhau được chọn Lấy, trước khi lô đầu ghi Doc và hàng lõi.
    /// Mục không lấy được trả `conflict.state`. Mục đã có biên nhận không được so nên bỏ qua.
    pub(in crate::foundation::n1_vault::import) fn check_incoming(
        &self,
        db: &Connection,
        source: ImportRows<'_>,
        codecs: &RestoreCodecRegistry<'_>,
    ) -> Result<(), AppError> {
        for (name, records) in source.modules {
            let Some(codec) = codecs.get(name) else {
                continue;
            };
            for record in records {
                let id = require_uuid(record, "id")?;
                if !matches!(
                    self.module_comparison(id),
                    Some(ImportComparison::Different | ImportComparison::LegacyDifference)
                ) || !self.independent_module_item(text(record, "kind")?, id)
                    || self.record_decision(record) != Some(ImportDecision::TakeIncoming)
                {
                    continue;
                }
                let detail = match codec.supports_incoming(db, record, records)? {
                    IncomingSupport::Allowed => continue,
                    IncomingSupport::Unsupported => "Codec cannot replace existing records".into(),
                    IncomingSupport::Blocked { detail, .. } => detail,
                };
                return Err(AppError::new("conflict.state")
                    .with_detail(format!("Cannot take incoming {id}: {detail}")));
            }
        }
        Ok(())
    }

    pub(in crate::foundation::n1_vault::import) fn module_comparison(
        &self,
        id: Uuid,
    ) -> Option<ImportComparison> {
        self.module_comparisons.get(&id).copied()
    }

    pub(in crate::foundation::n1_vault::import) fn unresolved_module(&self) -> Option<Uuid> {
        self.module_comparisons.iter().find_map(|(&id, &state)| {
            (state == ImportComparison::Different && self.decision_for_object(id).is_none())
                .then_some(id)
        })
    }

    /// So con theo bản ghi đích, chỉ với cha đã khớp cả thân và đầu làm việc.
    pub(in crate::foundation::n1_vault::import) fn compare_child_groups<'r>(
        &self,
        db: &Connection,
        probe: &mut CompareRows,
        source: ImportRows<'_>,
        codecs: &RestoreCodecRegistry<'_>,
        result: impl Fn(&str) -> Option<&'r str>,
        mut settled: Option<ChildPreview<'_>>,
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
            // Hàng mà lượt trước của gói này đã để như kho thì coi như giống.
            let settled = self.metadata(record).is_some_and(|row| row.settled);
            if result(&key)
                .is_some_and(|state| state != "reuse" && !(settled && state == "keep_local"))
                || self.identity_conflict(record)
                || (comparison.state != Match::Same
                    && !settled
                    && self
                        .reused_working_target(db, probe, record, &mapped)?
                        .is_none())
            {
                parents.remove(&parent);
            }
        }
        for (name, records) in source.modules {
            if codecs.get(name).is_none() {
                continue;
            }
            for record in records {
                let Some(parent) = self
                    .parent_row(record)
                    .filter(|parent| parents.contains(parent))
                else {
                    continue;
                };
                let key = self.module_receipt_key(name, parent.0, parent.1);
                let same = match result(&key) {
                    Some(state) => state == "reuse",
                    None => self.module_comparison(parent.1) == Some(ImportComparison::Same),
                };
                if !same {
                    parents.remove(&parent);
                }
            }
        }

        let context = self.compare_context();
        let hypothetical = settled
            .is_some()
            .then(|| super::super::ImportCompareContext::new(self.kept_docs(true)));
        let mut different: BTreeMap<Parent, Vec<(&dyn RestoreCodec, Value)>> = BTreeMap::new();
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
                if self.unfinished_group(name, parent)
                    || result(&self.module_receipt_key(name, kind, id)).is_some()
                {
                    continue;
                }
                let mapped = self.mapped_child(parent, codec, record)?;
                let same =
                    codec.matches_existing_import(db, &mapped, &context)? == ImportComparison::Same;
                *groups.entry(parent).or_insert(true) &= same;
                if !same && let Some((_, blocked)) = settled.as_mut() {
                    let support = codec.supports_incoming(db, record, records)?;
                    if support != IncomingSupport::Allowed {
                        blocked.entry(parent.1).or_insert(support);
                    }
                    different.entry(parent).or_default().push((codec, mapped));
                }
            }
        }
        if let (Some((out, _)), Some(hypothetical)) = (settled, &hypothetical)
            && !hypothetical.is_empty()
        {
            for (parent, records) in different {
                let mut docs = BTreeSet::new();
                let mut all_same = true;
                for (codec, mapped) in records {
                    if codec.matches_existing_import(db, &mapped, hypothetical)?
                        != ImportComparison::Same
                    {
                        all_same = false;
                        break;
                    }
                    collect_bound_kept_docs(&mapped, codec, hypothetical, &mut docs);
                }
                if all_same && !docs.is_empty() {
                    out.insert(parent, docs.into_iter().collect());
                }
            }
        }
        Ok(groups)
    }

    /// Bản ghi con theo ID đích, phiên bản đang viết theo đầu đã dùng lại.
    pub(super) fn mapped_child(
        &self,
        parent: Parent,
        codec: &dyn RestoreCodec,
        record: &Value,
    ) -> Result<Value, AppError> {
        let mut mapped = self.remap_module(record, codec)?;
        parents::map_child_working_version(
            parent,
            codec,
            record,
            &mut mapped,
            |doc, context, version| Ok(self.reused_working_version(doc, context, version)),
        )?;
        Ok(mapped)
    }

    /// Mục đang có ở máy mà máy giữ thêm bản ghi con, còn gói thì không. Hỏi mọi codec đã đăng ký,
    /// vì gói có thể không mang mô-đun nào của codec đó.
    pub(in crate::foundation::n1_vault::import) fn extra_children(
        &self,
        db: &Connection,
        source: ImportRows<'_>,
        codecs: &RestoreCodecRegistry<'_>,
    ) -> Result<BTreeSet<Parent>, AppError> {
        // Chỉ mục có thân trong gói: dòng sổ giữ chỗ không nói gì về các con.
        let mut parents = BTreeMap::new();
        for record in source.core.iter().chain(source.modules.values().flatten()) {
            if let Some(kind) = record["kind"].as_str()
                && let Some(id) = super::uuid(record, "id")
                && self.source_kind(id) == Some(kind)
                && self.remap_object(id) == id
            {
                parents.insert(id, kind);
            }
        }
        let mut extras = BTreeSet::new();
        for codec in codecs.iter() {
            let records = source
                .modules
                .get(codec.name())
                .map_or(&[][..], Vec::as_slice);
            for parent in codec.extra_children(db, &parents, records)? {
                if read_object(db, parent.1)?.is_some_and(|local| {
                    local.kind == parent.0
                        && local.import_state() == Some(ImportLocalState::Present)
                }) {
                    extras.insert(parent);
                }
            }
        }
        Ok(extras)
    }

    fn reused_working_version(&self, doc: Uuid, context: Uuid, version: Uuid) -> Option<Uuid> {
        let address = (doc, context);
        let source = self.working_heads.get(&address)?;
        let reused = self.reused_heads.get(&address)?;
        // Chỉ tái dùng ánh xạ từ đầu đã được đối chiếu với đầu đang viết.
        (source.version == version && reused.across_versions).then_some(reused.local_version)
    }
}
