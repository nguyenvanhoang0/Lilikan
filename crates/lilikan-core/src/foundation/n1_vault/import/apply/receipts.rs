//! Kết quả từng mục và kết cục của lượt nhập ghi cùng giao dịch lô.

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{Connection, Transaction, params};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::{
    common::{UtcMs, breakpoint::breakpoint, error::AppError},
    foundation::{
        n1_vault::core_events::{NewCoreEvent, append_core_event},
        n3_editor::anchor::BindingNumbers,
    },
};

use super::{
    super::{ImportLeftover, reconcile::AcceptedItems},
    StagedImport, UnsourcedTranslation,
    children::{ChildResults, ParentEffects},
};

pub(super) const UNRESOLVED: &str = "conflict.state";
pub(super) const IDENTITY_CONFLICT: &str =
    r#"{"code":"conflict.state","detail":{"kind":"identity"}}"#;

pub(super) fn complete(
    tx: &Transaction<'_>,
    staged: &StagedImport,
    receipt_id: Uuid,
    scope_id: Option<Uuid>,
    changed: bool,
    now: UtcMs,
    (children, effects, leftovers, unsourced): (
        &ChildResults,
        &ParentEffects,
        &[ImportLeftover],
        &[UnsourcedTranslation],
    ),
) -> Result<Value, AppError> {
    if changed {
        signal_index(tx, now)?;
        append_core_event(
            tx,
            &NewCoreEvent {
                event_kind: "import.completed",
                scope_id,
                context_id: None,
                object_id: None,
                object_kind: None,
                payload: None,
            },
            now,
        )?;
    }
    let manifest = staged.manifest();
    let (grouped_keys, grouped_unresolved) = children.grouped_choices(effects);
    let mut unresolved = unresolved_items(tx, staged.job_id, &grouped_keys)?;
    unresolved.extend(grouped_unresolved);
    let mut report = json!({
        "scope": manifest.scope,
        "unsupported_codecs": staged.unsupported_codecs(),
        "unresolved_items": unresolved,
        "leftover_items": leftovers,
    });
    if !unsourced.is_empty() {
        report["unsourced_translations"] = json!(unsourced);
    }
    if !children.is_empty() {
        report["parent_results"] = json!(children.report());
    }
    tx.execute(
        "INSERT INTO import_receipts
         (receipt_id, job_id, source_kind, source_name, source_hash, target_scope_id, result, imported_utc_ms)
         VALUES (?1, ?2, 'package', ?3, ?4, ?5, ?6, ?7)",
        params![
            receipt_id.as_bytes(), staged.job_id.as_bytes(), manifest.package_id.to_string(),
            hex(&staged.manifest_sha256()), scope_id.as_ref().map(Uuid::as_bytes), report.to_string(), now,
        ],
    )?;
    Ok(report)
}

/// Đọc đầu đã nhận và hàng đã giữ như kho từ lượt hoàn tất của đúng gói trong giao dịch Workspace hiện tại.
pub(in crate::foundation::n1_vault::import) fn accepted_items(
    db: &Connection,
    package_id: Uuid,
    manifest_digest: &[u8; 32],
) -> Result<AcceptedItems, AppError> {
    let mut query = db.prepare_cached(
        "SELECT item.item_key, item.target_id, item.result = 'take_incoming' AND item.target_kind = 'doc_head'
         FROM import_receipts AS receipt
         JOIN op_jobs AS job ON job.job_id = receipt.job_id
         JOIN op_item_results AS item ON item.job_id = job.job_id
         WHERE receipt.source_kind = 'package' AND receipt.source_name = ?1 AND receipt.source_hash = ?2
           AND job.job_kind = 'vault_import' AND job.phase = 'done'
           AND ((item.target_kind = 'doc_head' AND item.result = 'take_incoming'
                 AND item.target_id IS NOT NULL)
             OR (item.target_kind = 'doc' AND item.result IN ('take_incoming', 'keep_local'))
             OR (item.target_kind IN ('chapter_placement', 'doc_placement', 'doc_head', 'work_progress',
                                      'chapter_doc')
                 AND item.result = 'keep_local')
             OR item.item_key GLOB 'binding:*')
         ORDER BY receipt.imported_utc_ms, receipt.rowid"
    )?;
    let mut rows = query.query(params![package_id.to_string(), hex(manifest_digest)])?;
    let mut accepted = AcceptedItems::default();
    while let Some(row) = rows.next()? {
        let key = row.get::<_, String>(0)?;
        if let Some((source, number)) = binding_number(&key) {
            accepted.bindings.insert(source, number);
        } else if row.get::<_, Option<bool>>(2)?.unwrap_or_default() {
            accepted
                .heads
                .entry(key)
                .or_default()
                .insert(Uuid::from_bytes(row.get(1)?));
        } else {
            accepted.kept.insert(key);
        }
    }
    Ok(accepted)
}

pub(super) struct ItemReceipt {
    pub(super) result: String,
    pub(super) target: Option<Uuid>,
}

impl ItemReceipt {
    pub(super) fn require_copy_target(&self, expected: Option<Uuid>) -> Result<(), AppError> {
        if self.result == "copy" && self.target != expected {
            return Err(super::conflict(
                "Copy target disagrees with the committed receipt",
            ));
        }
        Ok(())
    }

    pub(super) fn changed(&self) -> bool {
        matches!(self.result.as_str(), "copy" | "take_incoming")
    }
}

pub(super) type CommittedItems = BTreeMap<String, ItemReceipt>;

pub(super) fn committed_items(tx: &Transaction<'_>, job: Uuid) -> Result<CommittedItems, AppError> {
    let mut query = tx.prepare_cached(
        "SELECT item_key, result, target_id FROM op_item_results WHERE job_id=?1",
    )?;
    let items = query.query_map([job.as_bytes()], |row| {
        let target = row.get::<_, Option<[u8; 16]>>(2)?.map(Uuid::from_bytes);
        Ok((
            row.get(0)?,
            ItemReceipt {
                result: row.get(1)?,
                target,
            },
        ))
    })?;
    Ok(items.collect::<Result<_, _>>()?)
}

fn unresolved_items(
    tx: &Transaction<'_>,
    job: Uuid,
    grouped_keys: &BTreeSet<&str>,
) -> Result<Vec<Value>, AppError> {
    let mut query = tx.prepare_cached(
        "SELECT item_key, result FROM op_item_results
         WHERE job_id = ?1 AND result IN (?2, ?3) ORDER BY item_key",
    )?;
    let mut rows = query.query(params![job.as_bytes(), UNRESOLVED, IDENTITY_CONFLICT])?;
    let mut items = Vec::new();
    while let Some(row) = rows.next()? {
        let key: String = row.get(0)?;
        let result: String = row.get(1)?;
        if grouped_keys.contains(key.as_str()) {
            continue;
        }
        let outcome = if result == UNRESOLVED {
            json!({ "code": UNRESOLVED })
        } else {
            serde_json::from_str(&result).map_err(|error| {
                AppError::new("internal.bug")
                    .with_detail(format!("Invalid import item outcome: {error}"))
            })?
        };
        items.push(json!({ "item_key": key, "outcome": outcome }));
    }
    Ok(items)
}

pub(super) fn signal_index(tx: &Transaction<'_>, now: UtcMs) -> Result<(), AppError> {
    tx.execute(
        "INSERT INTO event_consumers (consumer_key, state, updated_utc_ms)
         VALUES ('search', 'rebuild_needed', ?1)
         ON CONFLICT(consumer_key) DO UPDATE SET state = 'rebuild_needed', updated_utc_ms = excluded.updated_utc_ms",
        [now],
    )?;
    Ok(())
}

pub(super) fn receipt_item(
    tx: &Transaction<'_>,
    job: Uuid,
    key: &str,
    result: &str,
    target: Option<Uuid>,
    kind: Option<&str>,
) -> Result<(), AppError> {
    tx.execute(
        "INSERT INTO op_item_results (job_id, item_key, result, target_id, target_kind)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            job.as_bytes(),
            key,
            result,
            target.as_ref().map(Uuid::as_bytes),
            kind
        ],
    )?;
    breakpoint!("import.after_item_result");
    Ok(())
}

const VALUE_ID: &str = "value:";

/// Ghi bảng `ImportLoadContext::map_value_id` của một lô, chỉ ID đã đổi. Trả số dòng.
pub(super) fn value_id_receipts(
    tx: &Transaction<'_>,
    job: Uuid,
    codec: &str,
    ids: &BTreeMap<Uuid, Uuid>,
) -> Result<usize, AppError> {
    let mut count = 0;
    for (source, target) in ids.iter().filter(|(source, target)| source != target) {
        let key = format!("{VALUE_ID}{codec}:{source}");
        receipt_item(tx, job, &key, "reuse", Some(*target), None)?;
        count += 1;
    }
    Ok(count)
}

/// Bảng ID của các lô đã xong trong lượt này.
pub(super) fn committed_value_ids(items: &CommittedItems) -> impl Iterator<Item = (Uuid, Uuid)> {
    items.iter().filter_map(|(key, item)| {
        let (_, source) = key.strip_prefix(VALUE_ID)?.split_once(':')?;
        Some((Uuid::parse_str(source).ok()?, item.target?))
    })
}

const BINDING: &str = "binding:";

/// Ghi số lần gắn mới của neo đi theo bản nhận từ gói, để lượt chạy tiếp và lượt nhập lại tra được.
/// Mỗi dòng tính vào `op_jobs.item_count` như mọi biên nhận khác. Trả số dòng.
pub(super) fn binding_receipts(
    tx: &Transaction<'_>,
    job: Uuid,
    numbers: &BindingNumbers,
) -> Result<usize, AppError> {
    for ((anchor, source), number) in numbers {
        let key = format!("{BINDING}{anchor}:{source}:{number}");
        receipt_item(tx, job, &key, "reuse", None, None)?;
    }
    Ok(numbers.len())
}

fn binding_number(key: &str) -> Option<((Uuid, i64), i64)> {
    let mut parts = key.strip_prefix(BINDING)?.splitn(3, ':');
    let anchor = Uuid::parse_str(parts.next()?).ok()?;
    Some((
        (anchor, parts.next()?.parse().ok()?),
        parts.next()?.parse().ok()?,
    ))
}

/// Các số lần gắn mà lô đã xong của lượt này đã cấp.
pub(super) fn committed_bindings(
    items: &CommittedItems,
) -> impl Iterator<Item = ((Uuid, i64), i64)> {
    items.keys().filter_map(|key| binding_number(key))
}

fn hex(hash: &[u8]) -> String {
    hash.iter().map(|byte| format!("{byte:02x}")).collect()
}
