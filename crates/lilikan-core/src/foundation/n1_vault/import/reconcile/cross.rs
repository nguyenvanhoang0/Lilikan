//! P-A89: xét lựa chọn của mọi mục cùng lúc, trước khi lô nào của gói được ghi.

use std::collections::VecDeque;

use super::super::ImportChoices;
use super::{
    AppError, BTreeMap, BTreeSet, Connection, ImportComparison, ImportDecision, ImportLocalState,
    ImportRows, OBJECTS, Parent, Reconciliation, RecordKey, RestoreCodec, RestoreCodecRegistry,
    Uuid, Value, read_object, record_key, require_uuid, text,
};
use crate::{common::error::FieldError, foundation::n1_vault::package::IncomingSupport};

/// Việc sẽ xảy ra với một bản ghi mô-đun không có cha. Phép kiểm trước lô đầu và lúc ghi cùng
/// suy từ đây, để không từ chối một đằng, nạp một nẻo.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::foundation::n1_vault::import) enum Fate {
    Purged,
    Copy,
    New,
    Same,
    Keep,
    Take,
    Unresolved,
}

/// Mục giống hệt nhưng tham chiếu của nó đổi theo một bản sao, nên cũng phải chọn.
#[derive(Default)]
pub(in crate::foundation::n1_vault::import) struct Pulled {
    pub by: BTreeSet<Uuid>,
    pub support: Vec<IncomingSupport>,
}

struct Referrer<'a> {
    key: RecordKey<'a>,
    /// Mục mang lựa chọn của bản ghi: chính nó, hoặc cha.
    item: Uuid,
    codec: &'a str,
    record: &'a Value,
}

impl<'a> Reconciliation<'a> {
    /// `state` là dòng sổ ở ID đích. `created` nghĩa là chính lượt này đã tạo dòng sổ đó.
    pub(in crate::foundation::n1_vault::import) fn module_fate(
        &self,
        record: &Value,
        mapped_id: Uuid,
        state: Option<ImportLocalState>,
        created: bool,
    ) -> Result<Fate, AppError> {
        let id = require_uuid(record, "id")?;
        Ok(if state == Some(ImportLocalState::Purged) {
            Fate::Purged
        } else if mapped_id != id {
            Fate::Copy
        } else if state == Some(ImportLocalState::Placeholder)
            || created
            || !self.previously_had_module(record)
        {
            Fate::New
        } else if self.module_comparison(id) == Some(ImportComparison::Same) {
            Fate::Same
        } else {
            match self.record_decision(record) {
                Some(ImportDecision::KeepLocal) => Fate::Keep,
                Some(ImportDecision::TakeIncoming) if state == Some(ImportLocalState::Present) => {
                    Fate::Take
                }
                _ => Fate::Unresolved,
            }
        })
    }

    // Con theo cha: cha mới, được Lấy hay được chép thì con vào theo gói.
    fn child_enters(
        &self,
        db: &Connection,
        name: &str,
        parent: Parent,
        created: &BTreeSet<Uuid>,
    ) -> Result<bool, AppError> {
        if self.copies_object(parent.1)
            || created.contains(&parent.1)
            || self.unfinished_group(name, parent)
        {
            return Ok(true);
        }
        let state = read_object(db, self.remap_object(parent.1))?.and_then(|o| o.import_state());
        Ok(match state {
            Some(ImportLocalState::Purged) => false,
            Some(ImportLocalState::Placeholder) | None => true,
            Some(ImportLocalState::Present) => {
                self.parent_decision(parent) == Some(ImportDecision::TakeIncoming)
            }
        })
    }

    /// Từ chối khi hai lựa chọn không đi cùng nhau được. Lỗi là `conflict.state`, `detail` là ID
    /// của mục chặn. Bản ghi đã có biên nhận trong lượt thì không xét lại.
    pub(in crate::foundation::n1_vault::import) fn check_choices(
        &self,
        db: &Connection,
        source: ImportRows<'_>,
        codecs: &RestoreCodecRegistry<'_>,
        committed: impl Fn(&str) -> bool,
        created: &BTreeSet<Uuid>,
    ) -> Result<(), AppError> {
        let mut choices = ImportChoices::default();
        let mut groups = Vec::new();
        let mut targets = BTreeMap::<&str, BTreeSet<Uuid>>::new();
        for (name, records) in source.modules {
            let Some(codec) = codecs.get(name) else {
                continue;
            };
            let mut incoming = Vec::new();
            for record in records {
                let id = require_uuid(record, "id")?;
                let kind = text(record, "kind")?;
                let done = committed(&self.module_receipt_key(name, kind, id));
                let mapped = self.remapped_id(kind, id).unwrap_or(id);
                let (enters, taken) = if let Some(parent) = self.child_parent(kind, id) {
                    let enters = self.child_enters(db, name, parent, created)?;
                    let taken = self.parent_decision(parent) == Some(ImportDecision::TakeIncoming);
                    (enters, enters && taken)
                } else {
                    let state = if self.independent_module_item(kind, id) {
                        read_object(db, mapped)?.and_then(|local| local.import_state())
                    } else {
                        None
                    };
                    let fate = self.module_fate(record, mapped, state, created.contains(&id))?;
                    (
                        matches!(fate, Fate::Copy | Fate::New | Fate::Take),
                        fate == Fate::Take,
                    )
                };
                // Phần đã bền của lượt này đọc ở kho, vì tác giả có thể đã sửa khi lượt bị ngắt.
                // Bản sao mang ID khác nên codec không tìm được bằng ID nguồn.
                if enters && (!done || mapped != id) {
                    choices.from_package.insert((kind, id));
                }
                if done || !enters {
                    continue;
                }
                incoming.push(record);
                if taken && codec.asks_target_owners() {
                    self.collect_targets(record, codec, &mut targets);
                }
            }
            groups.push((codec, incoming));
        }
        for (codec, incoming) in groups {
            if !incoming.is_empty()
                && let Some(id) = codec.check_choices(db, &incoming, &choices)?
            {
                return Err(self.choice_conflict(id));
            }
        }
        for (kind, ids) in targets {
            for codec in codecs.iter() {
                if let Some(id) = codec.refused_target(db, kind, &ids)? {
                    return Err(AppError::new("conflict.state").with_detail(id.to_string()));
                }
            }
        }
        Ok(())
    }

    // ID sau ánh xạ: đích được Sao chép không còn là đối tượng ở máy.
    fn collect_targets(
        &self,
        record: &Value,
        codec: &dyn RestoreCodec,
        out: &mut BTreeMap<&'static str, BTreeSet<Uuid>>,
    ) {
        let mapped = self.remap_module(record, codec);
        for &(path, kind) in codec.reference_targets(record) {
            let Ok(()) = super::super::reference_path::visit(&mapped, path, &mut |leaf: &Value| {
                if let Some(id) = leaf.as_str().and_then(|id| Uuid::parse_str(id).ok()) {
                    out.entry(kind).or_default().insert(id);
                }
                Ok::<_, std::convert::Infallible>(())
            });
        }
    }

    fn choice_conflict(&self, id: Uuid) -> AppError {
        let mut error = AppError::new("conflict.state").with_detail(id.to_string());
        if let Some(kind) = self.source_kinds.get(&id) {
            error.fields = Some(vec![FieldError {
                field: format!("{kind}:{id}"),
                reason_key: "missing_record".into(),
            }]);
        }
        error
    }

    /// Các mục giống hệt nhưng sẽ phải chọn nếu một mục trong `listed` được Sao chép. Mục bị kéo
    /// cũng chép được nên tìm tiếp từ nó. `owner` đưa Doc về Chương của nó.
    pub(in crate::foundation::n1_vault::import) fn pulled_items(
        &self,
        db: &Connection,
        source: ImportRows<'a>,
        codecs: &RestoreCodecRegistry<'_>,
        listed: impl Iterator<Item = Uuid>,
        owner: &impl Fn(Uuid) -> Uuid,
    ) -> Result<BTreeMap<Uuid, Pulled>, AppError> {
        let mut pending: VecDeque<Uuid> = listed.collect();
        let mut seen: BTreeSet<Uuid> = pending.iter().copied().collect();
        let mut pulled = BTreeMap::<Uuid, Pulled>::new();
        if pending.is_empty() || source.modules.is_empty() {
            return Ok(pulled);
        }
        let mut referrers = Vec::new();
        let mut by_target = BTreeMap::<RecordKey<'a>, Vec<usize>>::new();
        for (name, records) in source.modules {
            let Some(codec) = codecs.get(name) else {
                continue;
            };
            for record in records {
                let kind = text(record, "kind")?;
                let id = require_uuid(record, "id")?;
                let item = match self.child_parent(kind, id) {
                    Some((_, parent)) => parent,
                    None if self.module_comparison(id) == Some(ImportComparison::Same) => id,
                    None => continue,
                };
                let Some(key) = record_key(record, &self.ledger_kinds, &self.child_parents) else {
                    continue;
                };
                let index = referrers.len();
                self.map_module(record, codec, &mut |space, target, _| {
                    // Không gian `OBJECTS` là hằng; loại khác lấy lại chuỗi sống cùng gói.
                    let space = self.namespaces.get(&target)?.get(space).copied()?;
                    if (space, target) != key
                        && !self.library_aliases.contains_key(&(space, target))
                    {
                        let list = by_target.entry((space, target)).or_default();
                        if list.last() != Some(&index) {
                            list.push(index);
                        }
                    }
                    None
                });
                referrers.push(Referrer {
                    key,
                    item: owner(item),
                    codec: name,
                    record,
                });
            }
        }
        let graph = self.copy_graph(source.core.iter().chain(source.modules.values().flatten()));
        while let Some(from) = pending.pop_front() {
            let mut copied = BTreeSet::from([(OBJECTS, from)]);
            let mut stack = vec![(OBJECTS, from)];
            while let Some(key) = stack.pop() {
                for &child in graph.get(&key).into_iter().flatten() {
                    if copied.insert(child) {
                        stack.push(child);
                    }
                }
            }
            for &index in copied.iter().filter_map(|key| by_target.get(key)).flatten() {
                let referrer = &referrers[index];
                if copied.contains(&referrer.key) || copied.contains(&(OBJECTS, referrer.item)) {
                    continue;
                }
                let entry = pulled.entry(referrer.item).or_default();
                if entry.by.insert(from) {
                    let group = &source.modules[referrer.codec];
                    if let Some(codec) = codecs.get(referrer.codec) {
                        entry
                            .support
                            .push(codec.supports_incoming(db, referrer.record, group)?);
                    }
                }
                if seen.insert(referrer.item) {
                    pending.push_back(referrer.item);
                }
            }
        }
        Ok(pulled)
    }
}
