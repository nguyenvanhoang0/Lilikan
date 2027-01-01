//! Neo và ghi chú của gói đi theo Doc vừa nhận chữ của gói (P-A86).

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::Transaction;
use serde_json::Value;
use uuid::Uuid;

use super::{
    super::{
        records::{self, Match, require_uuid, text, unreadable, uuid},
        reference_path,
    },
    ImportRun, Reconciliation, conflict,
    receipts::{binding_receipts, receipt_item},
};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ContextId, DocId},
    },
    foundation::{
        n1_vault::{package::RestoreCodecRegistry, rebuild::rows::RestoreRows},
        n3_editor::{
            DocTarget,
            anchor::{
                AnchorBinding, AnchorRange, Attachment, Boundary, IncomingAnchor, take_incoming,
            },
        },
    },
};

impl ImportRun<'_> {
    /// Hàng phải đợi mọi đầu Doc được ghi xong, vì neo của gói chỉ vào kho qua mốc vừa tạo.
    pub(super) fn follows_taken_head(&self, record: &Value) -> bool {
        matches!(
            record["kind"].as_str(),
            Some("text_anchor" | "anchor_revision" | "doc_note")
        ) && uuid(record, "doc_id").is_some_and(|doc| {
            let contexts = (doc, Uuid::nil())..=(doc, Uuid::max());
            self.taken_heads.range(contexts).next().is_some()
        })
    }

    /// Gắn neo của gói vào các mốc vừa tạo, dò lại neo của máy, rồi nạp ghi chú. Chạy cùng giao dịch
    /// với đầu Doc, trước mọi lô mô-đun. Trả số biên nhận.
    pub(super) fn take_anchors(
        &mut self,
        tx: &Transaction<'_>,
        codecs: &RestoreCodecRegistry<'_>,
        plan: &mut Reconciliation<'_>,
        rows: &mut RestoreRows<'_>,
        records: &[&Value],
        now: UtcMs,
    ) -> Result<usize, AppError> {
        if self.taken_heads.is_empty() {
            return Ok(0);
        }
        let mut history: BTreeMap<Uuid, Vec<&Value>> = BTreeMap::new();
        for record in records
            .iter()
            .filter(|record| record["kind"] == "anchor_revision")
        {
            let anchor = require_uuid(record, "anchor_id")?;
            history.entry(anchor).or_default().push(record);
        }
        let mut apart = self.bindings_apart(codecs)?;
        let mut groups: BTreeMap<(Uuid, Uuid), (DocTarget, Vec<IncomingAnchor>)> = BTreeMap::new();
        for &key in self.taken_heads.keys() {
            let target = DocTarget {
                doc_id: DocId(plan.remap_object(key.0)),
                context_id: ContextId(plan.remap_object(key.1)),
            };
            groups.insert(key, (target, Vec::new()));
        }
        for record in records
            .iter()
            .filter(|record| record["kind"] == "text_anchor")
        {
            let key = (
                require_uuid(record, "doc_id")?,
                require_uuid(record, "context_id")?,
            );
            let id = require_uuid(record, "anchor_id")?;
            if let Some((target, anchors)) = groups.get_mut(&key)
                && let Some(bindings) = history.get(&id)
            {
                let apart = apart.remove(&id).unwrap_or_default();
                anchors.extend(incoming_anchor(id, *target, record, bindings, apart)?);
            }
        }

        let source = self.source;
        let keys: BTreeMap<_, _> = source
            .package
            .records
            .iter()
            .filter(|record| record["kind"] == "doc_revision")
            .filter_map(|record| Some((uuid(record, "id")?, record["content_key"].as_str()?)))
            .collect();
        let package_text = |revision: Uuid| {
            let key = keys.get(&revision)?;
            source.package.content.get(*key)
        };
        let mut count = 0;
        for (key, (target, anchors)) in &groups {
            let revision = self.taken_heads[key];
            let numbers = take_incoming(
                tx,
                *target,
                revision,
                anchors,
                &package_text,
                self.hooks,
                now,
            )?;
            count += binding_receipts(tx, self.staged.job_id, &numbers)?;
            plan.bindings.place(numbers);
        }
        for &record in records {
            let kind = text(record, "kind")?;
            let comparison = self.probe.compare(tx, record)?;
            if self.committed.contains_key(&comparison.key) {
                return Err(conflict("Anchor record was committed before its Doc head"));
            }
            let (result, target) = if kind == "doc_note" {
                {
                    let mapped = plan.remap(record);
                    let state = self.probe.compare(tx, &mapped)?.state;
                    let doc = require_uuid(record, "doc_id")?;
                    let context = require_uuid(record, "context_id")?;
                    if state == Match::New && !self.taken_heads.contains_key(&(doc, context)) {
                        ("keep_local", None)
                    } else {
                        take_note(tx, rows, &mapped, state, now)?
                    }
                }
            } else {
                let anchor = require_uuid(record, "anchor_id")?;
                if plan.bindings.is_placed(anchor) {
                    ("take_incoming", Some(anchor))
                } else {
                    ("keep_local", Some(anchor))
                }
            };
            receipt_item(
                tx,
                self.staged.job_id,
                &comparison.key,
                result,
                target,
                Some(kind),
            )?;
            count += 1;
        }
        Ok(count)
    }

    /// Số lần gắn phải còn khác nhau sau khi đổi. Một bảng của mô-đun có thể giữ nhiều hàng của cùng neo,
    /// mỗi hàng một lần gắn (quyết định cũ của tên, việc «Cần gắn lại» đã xong), và cấm hai hàng trùng
    /// số. Số lớn nhất đi với lần hiện hành nên không nằm ở đây.
    fn bindings_apart(
        &self,
        codecs: &RestoreCodecRegistry<'_>,
    ) -> Result<BTreeMap<Uuid, BTreeSet<i64>>, AppError> {
        let mut rows: BTreeMap<(Uuid, &str, &str, &str), BTreeSet<i64>> = BTreeMap::new();
        for (name, records) in &self.source.module_records {
            let codec = codecs
                .get(name)
                .ok_or_else(|| conflict(format!("Restore codec missing: {name}")))?;
            for record in records {
                let kind = text(record, "kind")?;
                for &(path, anchor, binding, _) in codec.anchor_bindings(record) {
                    let mut add = |item: &Value| {
                        if let Some((id, number)) = uuid(item, anchor).zip(item[binding].as_i64()) {
                            let place = if path.is_empty() { anchor } else { path };
                            rows.entry((id, name, kind, place))
                                .or_default()
                                .insert(number);
                        }
                    };
                    if path.is_empty() {
                        add(record);
                    } else {
                        let Ok(()) = reference_path::visit(record, path, &mut |item| {
                            add(item);
                            Ok::<_, std::convert::Infallible>(())
                        });
                    }
                }
            }
        }
        let mut apart: BTreeMap<Uuid, BTreeSet<i64>> = BTreeMap::new();
        for ((id, ..), numbers) in rows {
            if numbers.len() > 1 {
                apart.entry(id).or_default().extend(numbers);
            }
        }
        for numbers in apart.values_mut() {
            numbers.pop_last();
        }
        Ok(apart)
    }
}

/// Ghi chú mới theo Chương. Ghi chú đã có ở máy giữ nguyên khi khác gói, như trước P-A86.
fn take_note(
    tx: &Transaction<'_>,
    rows: &mut RestoreRows<'_>,
    note: &Value,
    state: Match,
    now: UtcMs,
) -> Result<(&'static str, Option<Uuid>), AppError> {
    let id = require_uuid(note, "note_id")?;
    let anchor_is_here = match uuid(note, "anchor_id") {
        Some(anchor) => tx
            .prepare_cached("SELECT 1 FROM text_anchors WHERE anchor_id = ?1")?
            .exists([anchor.as_bytes()])?,
        None => true,
    };
    Ok(match state {
        Match::Same => ("reuse", Some(id)),
        Match::New if anchor_is_here => {
            records::load(tx, rows, note, now)?;
            ("take_incoming", Some(id))
        }
        Match::New | Match::Different => ("keep_local", None),
    })
}

fn incoming_anchor(
    anchor_id: Uuid,
    target: DocTarget,
    record: &Value,
    bindings: &[&Value],
    apart: BTreeSet<i64>,
) -> Result<Option<IncomingAnchor>, AppError> {
    let Some(current) = record["current_binding_no"].as_i64() else {
        return Ok(None);
    };
    let mut history = bindings
        .iter()
        .filter(|binding| {
            binding["binding_no"]
                .as_i64()
                .is_some_and(|no| no <= current)
        })
        .map(|binding| read_binding(target, record, binding))
        .collect::<Result<Vec<_>, _>>()?;
    history.sort_by_key(|binding| binding.binding_no);
    if history.last().is_none_or(|last| last.binding_no != current) {
        return Err(unreadable(format!(
            "Missing current binding of anchor {anchor_id}"
        )));
    }
    Ok(Some(IncomingAnchor {
        anchor_id,
        created_utc_ms: number(record, "created_utc_ms")?,
        history,
        apart,
    }))
}

fn read_binding(
    target: DocTarget,
    anchor: &Value,
    record: &Value,
) -> Result<AnchorBinding, AppError> {
    let boundary = |paragraph: &str, offset: &str| {
        Ok::<_, AppError>(Boundary {
            paragraph_id: text(record, paragraph)?.to_owned(),
            offset: number(record, offset)?,
        })
    };
    Ok(AnchorBinding {
        binding_no: number(record, "binding_no")?,
        target,
        anchor_role: text(anchor, "anchor_role")?.to_owned(),
        owner_part: text(anchor, "owner_part")?.to_owned(),
        range: AnchorRange {
            revision_id: require_uuid(record, "revision_id")?,
            start: boundary("start_paragraph_id", "start_offset")?,
            end: boundary("end_paragraph_id", "end_offset")?,
        },
        attachment: Attachment::from_code(text(record, "attachment_code")?)
            .ok_or_else(|| unreadable("Unknown anchor attachment"))?,
        boundary_excerpt: record["boundary_excerpt"].as_str().map(str::to_owned),
    })
}

fn number(record: &Value, field: &str) -> Result<i64, AppError> {
    record[field]
        .as_i64()
        .ok_or_else(|| unreadable(format!("Missing number field: {field}")))
}
