use std::num::NonZeroU32;

use serde_json::{Value, json};

use super::{AppError, DbFile, TempDir, Transaction, Vault};
use crate::common::{UtcMs, id::DocId};
use crate::foundation::n1_vault::core_events::{
    CoreEvent, NewCoreEvent, advance_event_consumer, append_core_event,
};

fn record_event(
    tx: &Transaction<'_>,
    doc: DocId,
    now: UtcMs,
    payload: Option<&Value>,
) -> Result<i64, AppError> {
    append_core_event(
        tx,
        &NewCoreEvent {
            event_kind: "doc.saved",
            scope_id: None,
            context_id: None,
            object_id: Some(doc.0),
            object_kind: Some("doc"),
            payload,
        },
        now,
    )
}

fn sequences(events: &[CoreEvent]) -> Vec<i64> {
    events.iter().map(|event| event.seq).collect()
}

// Nghiệm thu P-A02: kết nối đọc riêng chỉ thấy sự kiện đã commit; rollback không để lại dòng.
#[test]
fn events_are_visible_only_after_commit() {
    let directory = TempDir::new();
    let writer = Vault::open(&directory.0).unwrap();
    let reader = Vault::open(&directory.0).unwrap();
    let doc = DocId::new();
    let limit = NonZeroU32::new(2).unwrap();
    writer.register_event_consumer("search", 1).unwrap();

    let result: Result<(), _> = writer.write(DbFile::Workspace, |tx| {
        record_event(tx, doc, 2, None)?;
        assert!(reader.read_core_events("search", limit)?.events.is_empty());
        Err(AppError::new("conflict.state"))
    });
    assert_eq!(result.unwrap_err().code, "conflict.state");
    assert!(
        reader
            .read_core_events("search", limit)
            .unwrap()
            .events
            .is_empty()
    );

    let seq = writer
        .write(DbFile::Workspace, |tx| {
            let seq = record_event(tx, doc, 3, None)?;
            assert!(reader.read_core_events("search", limit)?.events.is_empty());
            Ok(seq)
        })
        .unwrap();
    let batch = reader.read_core_events("search", limit).unwrap();
    assert_eq!(sequences(&batch.events), [seq]);
    assert_eq!(batch.events[0].object_id, Some(doc.0));
    assert_eq!(batch.events[0].committed_utc_ms, 3);
}

#[test]
fn rejects_event_payloads_that_do_not_match_the_schema() {
    let directory = TempDir::new();
    let vault = Vault::open(&directory.0).unwrap();
    let doc = DocId::new();
    for invalid in [
        json!([]),
        json!({"op_id": "missing-hyphens"}),
        json!({"level": null}),
        json!({"items": {}}),
    ] {
        let error = vault
            .write(DbFile::Workspace, |tx| {
                record_event(tx, doc, 1, Some(&invalid))
            })
            .unwrap_err();
        assert_eq!(error.code, "internal.bug");
    }
}

// Nghiệm thu P-A02: mỗi bên nhận tiếp tục từ last_seq của mình, theo thứ tự seq.
#[test]
fn resumes_independent_consumers_from_their_last_acknowledged_sequence() {
    let directory = TempDir::new();
    let vault = Vault::open(&directory.0).unwrap();
    let doc = DocId::new();
    let first_page = NonZeroU32::new(1).unwrap();
    let next_page = NonZeroU32::new(2).unwrap();
    vault.register_event_consumer("search", 1).unwrap();
    vault.register_event_consumer("backup", 1).unwrap();
    let (first, second, third) = vault
        .write(DbFile::Workspace, |tx| {
            Ok((
                record_event(tx, doc, 2, None)?,
                record_event(tx, doc, 3, None)?,
                record_event(tx, doc, 4, None)?,
            ))
        })
        .unwrap();

    let page = vault.read_core_events("search", first_page).unwrap();
    assert_eq!(page.last_seq, 0);
    assert_eq!(sequences(&page.events), [first]);
    assert_eq!(vault.read_core_events("search", first_page).unwrap(), page);

    vault
        .write(DbFile::Workspace, |tx| {
            advance_event_consumer(tx, "search", 0, first, 5)
        })
        .unwrap();
    vault.register_event_consumer("search", 6).unwrap();
    let page = vault.read_core_events("search", next_page).unwrap();
    assert_eq!(page.last_seq, first);
    assert_eq!(sequences(&page.events), [second, third]);
    assert_eq!(
        sequences(&vault.read_core_events("backup", next_page).unwrap().events),
        [first, second]
    );

    for (expected, proposed) in [(0, second), (first, third + 1), (first, 0)] {
        let error = vault
            .write(DbFile::Workspace, |tx| {
                advance_event_consumer(tx, "search", expected, proposed, 7)
            })
            .unwrap_err();
        assert_eq!(error.code, "conflict.state");
    }
}

// Nghiệm thu P-A02: mốc cắt đánh dấu cả bên nhận chậm đã dừng; đúng biên giữ lại.
#[test]
fn pruning_marks_consumers_that_missed_any_expired_event() {
    let directory = TempDir::new();
    let vault = Vault::open(&directory.0).unwrap();
    let doc = DocId::new();
    let defaults: toml::Value = toml::from_str(include_str!(
        "../../../../../../../docs/phat-trien/sqlite/tham_so_mac_dinh.toml"
    ))
    .unwrap();
    let days = defaults["su_kien"]["giu_su_kien_nen"]["gia_tri"]
        .as_integer()
        .unwrap();
    let retention_ms = days * 24 * 60 * 60 * 1000;
    let now = 4 + retention_ms;
    let limit = NonZeroU32::new(3).unwrap();
    vault.register_event_consumer("search", 1).unwrap();
    vault.register_event_consumer("backup", 1).unwrap();

    let (boundary, expired, fresh) = vault
        .write(DbFile::Workspace, |tx| {
            // Đồng hồ lùi có thể làm sự kiện quá hạn mang seq lớn hơn sự kiện còn hạn.
            let boundary = record_event(tx, doc, 4, None)?;
            let expired = record_event(tx, doc, 3, None)?;
            let fresh = record_event(tx, doc, 5, None)?;
            advance_event_consumer(tx, "search", 0, expired, 6)?;
            tx.execute(
                "UPDATE event_consumers SET state = 'paused' WHERE consumer_key = 'backup'",
                [],
            )?;
            Ok((boundary, expired, fresh))
        })
        .unwrap();
    assert_eq!(vault.prune_core_events(now).unwrap(), 1);

    let current = vault.read_core_events("search", limit).unwrap();
    assert_eq!(current.state, "running");
    assert_eq!(current.last_seq, expired);
    assert_eq!(sequences(&current.events), [fresh]);
    let lagging = vault.read_core_events("backup", limit).unwrap();
    assert_eq!(lagging.state, "rebuild_needed");
    assert_eq!(lagging.last_seq, 0);
    assert!(lagging.events.is_empty());

    let kept = vault
        .read(DbFile::Workspace, |conn| {
            let mut stmt = conn.prepare("SELECT seq FROM core_events ORDER BY seq")?;
            let rows = stmt
                .query_map([], |row| row.get(0))?
                .collect::<Result<Vec<i64>, _>>()?;
            Ok(rows)
        })
        .unwrap();
    assert_eq!(kept, [boundary, fresh]);

    assert_eq!(vault.prune_core_events(now + 2).unwrap(), 2);
    vault.register_event_consumer("m02_wiki", now + 2).unwrap();
    assert_eq!(
        vault.read_core_events("m02_wiki", limit).unwrap().state,
        "rebuild_needed"
    );
}
