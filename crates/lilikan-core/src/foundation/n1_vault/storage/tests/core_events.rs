use std::num::NonZeroU32;

use serde_json::{Value, json};

use super::{AppError, DbFile, TempDir, Transaction, Vault, load_workspace_sample};
use crate::common::{UtcMs, id::DocId};
use crate::foundation::n1_vault::core_events::{
    CoreEvent, NewCoreEvent, advance_event_consumer, append_core_event,
    complete_event_consumer_rebuild, rewind_event_consumer,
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

fn retention_ms() -> i64 {
    let defaults: toml::Value = toml::from_str(include_str!(
        "../../../../../../../docs/phat-trien/sqlite/tham_so_mac_dinh.toml"
    ))
    .unwrap();
    let days = defaults["su_kien"]["giu_su_kien_nen"]["gia_tri"]
        .as_integer()
        .unwrap();
    days * 24 * 60 * 60 * 1000
}

// Nghiệm thu P-A02: kết nối đọc riêng chỉ thấy sự kiện đã commit; rollback không để lại dòng.
#[test]
fn events_are_visible_only_after_commit() {
    let directory = TempDir::with_vault();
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
    let directory = TempDir::with_vault();
    let vault = Vault::open(&directory.0).unwrap();
    let doc = DocId::new();
    for invalid in [
        json!([]),
        json!({"module": 1}),
        json!({"op_id": "00000000000000000000000000000001"}),
        json!({"revision_id": "00000000-0000-0000-0000-00000000000A"}),
        json!({"job_id": 1}),
        json!({"level": null}),
        json!({"level": "unknown"}),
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
    let directory = TempDir::with_vault();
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
    let directory = TempDir::with_vault();
    let vault = Vault::open(&directory.0).unwrap();
    let doc = DocId::new();
    let now = 4 + retention_ms();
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
    let new_consumer = vault.read_core_events("m02_wiki", limit).unwrap();
    assert_eq!(new_consumer.state, "running");
    assert_eq!(new_consumer.last_seq, fresh);
}

// Nghiệm thu P-A02 · A02-2: nhận lại được sự kiện phát sinh khi đối chiếu.
#[test]
fn rebuild_resumes_at_the_scanned_sequence() {
    let directory = TempDir::with_vault();
    let vault = Vault::open(&directory.0).unwrap();
    load_workspace_sample(&vault).unwrap();
    let doc = DocId(super::Uuid::from_u128(0x14));
    let limit = NonZeroU32::new(2).unwrap();
    let now = 10 + retention_ms();
    vault
        .write(DbFile::Workspace, |tx| record_event(tx, doc, 9, None))
        .unwrap();
    assert_eq!(vault.prune_core_events(now).unwrap(), 1);
    assert_eq!(
        vault.read_core_events("search", limit).unwrap().state,
        "rebuild_needed"
    );

    let scanned = vault
        .write(DbFile::Workspace, |tx| record_event(tx, doc, now, None))
        .unwrap();
    // Dùng kết nối SQLite riêng để tái hiện một lần commit ngay lúc quét WAL.
    let mut writer =
        rusqlite::Connection::open(directory.0.join(DbFile::Workspace.name())).unwrap();
    let (new_event, snapshot) = vault
        .read_event_snapshot(|scan| {
            let found: bool = scan.query_row(
                "SELECT EXISTS (SELECT 1 FROM docs WHERE doc_id = ?1)",
                [doc.0.as_bytes()],
                |row| row.get(0),
            )?;
            assert!(found);
            let write = writer.transaction()?;
            let seq = record_event(&write, doc, now + 1, None)?;
            write.commit()?;
            let scan_head: i64 =
                scan.query_row("SELECT MAX(seq) FROM core_events", [], |row| row.get(0))?;
            assert_eq!(scan_head, scanned);
            Ok(seq)
        })
        .unwrap();

    vault
        .write(DbFile::Workspace, |tx| {
            complete_event_consumer_rebuild(tx, "search", snapshot, now + 2)
        })
        .unwrap();
    let batch = vault.read_core_events("search", limit).unwrap();
    assert_eq!(batch.state, "running");
    assert_eq!(batch.last_seq, scanned);
    assert_eq!(sequences(&batch.events), [new_event]);
    vault
        .write(DbFile::Workspace, |tx| {
            advance_event_consumer(tx, "search", scanned, new_event, now + 3)
        })
        .unwrap();
}

// Nghiệm thu P-A02 · XN-04: bên nhận mới bắt đầu ở mốc hiện tại.
#[test]
fn new_consumer_starts_at_current_sequence() {
    let directory = TempDir::with_vault();
    let vault = Vault::open(&directory.0).unwrap();
    let seq = vault
        .write(DbFile::Workspace, |tx| {
            record_event(tx, DocId::new(), 1, None)
        })
        .unwrap();
    vault.register_event_consumer("search", 2).unwrap();
    let batch = vault
        .read_core_events("search", NonZeroU32::new(1).unwrap())
        .unwrap();
    assert_eq!(batch.last_seq, seq);
    assert!(batch.events.is_empty());

    let ((), snapshot) = vault.read_event_snapshot(|_| Ok(())).unwrap();
    let next = vault
        .write(DbFile::Workspace, |tx| {
            let next = record_event(tx, DocId::new(), 3, None)?;
            complete_event_consumer_rebuild(tx, "backup", snapshot, 4)?;
            Ok(next)
        })
        .unwrap();
    let batch = vault
        .read_core_events("backup", NonZeroU32::new(2).unwrap())
        .unwrap();
    assert_eq!(batch.last_seq, seq);
    assert_eq!(batch.state, "running");
    assert_eq!(sequences(&batch.events), [next]);
}

// Nghiệm thu P-A02 · XN-04: cắt phần cần đọc sau snapshot thì vẫn cần đối chiếu.
#[test]
fn rebuild_requires_a_new_snapshot_if_later_events_expire() {
    let directory = TempDir::with_vault();
    let vault = Vault::open(&directory.0).unwrap();
    let doc = DocId::new();
    let now = 3 + retention_ms();
    vault.register_event_consumer("search", 1).unwrap();
    vault
        .write(DbFile::Workspace, |tx| record_event(tx, doc, 2, None))
        .unwrap();
    assert_eq!(vault.prune_core_events(now).unwrap(), 1);
    let ((), snapshot) = vault.read_event_snapshot(|_| Ok(())).unwrap();
    vault
        .write(DbFile::Workspace, |tx| record_event(tx, doc, now, None))
        .unwrap();
    assert_eq!(
        vault.prune_core_events(now + retention_ms() + 1).unwrap(),
        1
    );

    let error = vault
        .write(DbFile::Workspace, |tx| {
            complete_event_consumer_rebuild(tx, "search", snapshot, now + retention_ms() + 1)
        })
        .unwrap_err();
    assert_eq!(error.code, "conflict.state");
    let batch = vault
        .read_core_events("search", NonZeroU32::new(1).unwrap())
        .unwrap();
    assert_eq!(batch.state, "rebuild_needed");
    assert_eq!(batch.last_seq, 0);
}

// Nghiệm thu P-G16 Phần 2 ca 1, 5c: chỉ lùi khi con trỏ còn đúng chỗ đã đọc và sự kiện sau mốc còn đủ.
#[test]
fn a_consumer_rewinds_only_over_retained_events() {
    let directory = TempDir::with_vault();
    let vault = Vault::open(&directory.0).unwrap();
    vault.register_event_consumer("search", 1).unwrap();
    let doc = DocId::new();
    let old = vault
        .write(DbFile::Workspace, |tx| record_event(tx, doc, 2, None))
        .unwrap();
    let now = 3 + retention_ms();
    let [kept, last] = [(); 2].map(|()| {
        vault
            .write(DbFile::Workspace, |tx| record_event(tx, doc, now, None))
            .unwrap()
    });
    vault
        .write(DbFile::Workspace, |tx| {
            advance_event_consumer(tx, "search", 0, last, now)
        })
        .unwrap();
    assert_eq!(vault.prune_core_events(now).unwrap(), 1);
    let rewind = |expected, seq| {
        vault.write(DbFile::Workspace, |tx| {
            rewind_event_consumer(tx, "search", expected, seq, now)
        })
    };
    let batch = || {
        vault
            .read_core_events("search", NonZeroU32::new(9).unwrap())
            .unwrap()
    };

    assert!(!rewind(last, 0).unwrap(), "event {old} is gone");
    assert_eq!(rewind(kept, old).unwrap_err().code, "conflict.state");
    assert_eq!(rewind(last, last).unwrap_err().code, "conflict.state");
    assert_eq!(batch().last_seq, last);

    assert!(rewind(last, old).unwrap());
    assert_eq!(batch().last_seq, old);
    assert_eq!(sequences(&batch().events), [kept, last]);

    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute("UPDATE event_consumers SET state = 'paused'", [])?;
            Ok(())
        })
        .unwrap();
    assert!(!rewind(old, 0).unwrap());
    assert_eq!(rewind(kept, old).unwrap_err().code, "conflict.state");
}
