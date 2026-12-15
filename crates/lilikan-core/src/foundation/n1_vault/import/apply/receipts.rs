//! Kết quả từng mục và kết cục của lượt nhập ghi cùng giao dịch lô.

use rusqlite::{Transaction, params};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::{
    common::{UtcMs, breakpoint::breakpoint, error::AppError},
    foundation::n1_vault::core_events::{NewCoreEvent, append_core_event},
};

use super::StagedImport;

pub(super) fn complete(
    tx: &Transaction<'_>,
    staged: &StagedImport,
    scope_id: Option<Uuid>,
    changed: bool,
    now: UtcMs,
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
    let report =
        json!({ "scope": manifest.scope, "unsupported_codecs": staged.unsupported_codecs() });
    tx.execute(
        "INSERT INTO import_receipts
         (receipt_id, job_id, source_kind, source_name, source_hash, target_scope_id, result, imported_utc_ms)
         VALUES (?1, ?2, 'package', ?3, ?4, ?5, ?6, ?7)",
        params![
            Uuid::new_v4().as_bytes(), staged.job_id.as_bytes(), manifest.package_id.to_string(),
            hex(&staged.manifest_sha256()), scope_id.as_ref().map(Uuid::as_bytes), report.to_string(), now,
        ],
    )?;
    Ok(report)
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

fn hex(hash: &[u8]) -> String {
    hash.iter().map(|byte| format!("{byte:02x}")).collect()
}
