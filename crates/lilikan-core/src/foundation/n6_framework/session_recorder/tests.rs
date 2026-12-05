//! Bộ thử bộ ghi qua Vault và DDL thật của journal.sqlite3.

use std::fs;
use std::path::PathBuf;

use crate::foundation::n1_vault::storage::DbFile;
use rusqlite::params;

use super::*;

const UTC_MIDNIGHT: i64 = 1_767_312_000_000; // 2026-01-02 00:00 UTC
const OFFSET_MIN: i32 = 7 * 60;
const LOCAL_MIDNIGHT: i64 = UTC_MIDNIGHT - OFFSET_MIN as i64 * MINUTE_MS;

struct Journal {
    path: PathBuf,
    vault: Option<Vault>,
}

impl Journal {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("lilikan-session-{}", Uuid::new_v4()));
        let vault = Vault::open(&path).unwrap();
        Self {
            path,
            vault: Some(vault),
        }
    }

    fn recorder(&self) -> SessionRecorder<'_> {
        SessionRecorder::open(
            self.vault.as_ref().unwrap(),
            RecorderCodes {
                source: "fixture_source",
                area: "fixture_area",
                activity: "fixture_activity",
                idle: "fixture_idle",
                writing_limit: "fixture_limit",
                recording_disabled: "fixture_disabled",
            },
            1,
        )
        .unwrap()
    }

    fn scalar<T: rusqlite::types::FromSql>(&self, sql: &str) -> T {
        self.vault
            .as_ref()
            .unwrap()
            .read(DbFile::Journal, |db| {
                Ok(db.query_row(sql, [], |row| row.get(0))?)
            })
            .unwrap()
    }

    fn execute(&self, sql: &str) {
        self.vault
            .as_ref()
            .unwrap()
            .write(DbFile::Journal, |db| Ok(db.execute_batch(sql)?))
            .unwrap();
    }
}

impl Drop for Journal {
    fn drop(&mut self) {
        drop(self.vault.take());
        fs::remove_dir_all(&self.path).unwrap();
    }
}

fn at(utc_ms: i64) -> Observation {
    Observation {
        utc_ms,
        tz_offset_min: OFFSET_MIN,
    }
}

fn typing(doc: DocId, scope: Scope) -> Edit {
    Edit {
        doc,
        scope,
        version_id: None,
        kind: TransactionKind::Typing,
        added: 1,
        removed: 0,
    }
}

#[test]
fn batches_aggregate_and_replay_without_double_counting() {
    // Nghiệm thu P-C03: ghi lô nguyên tử với khóa không đổi khi thử lại.
    let journal = Journal::new();
    let mut recorder = journal.recorder();
    let doc = DocId::new();
    let scope = Scope::Story(StoryId::new());
    let start = LOCAL_MIDNIGHT + HOUR_MS;
    recorder.record_edit(at(start), typing(doc, scope));
    recorder.record_edit(at(start + 1_000), typing(doc, scope));
    assert_eq!(journal.scalar::<i64>("SELECT count(*) FROM act_counts"), 0);

    journal.execute(
        "CREATE TRIGGER reject_counts BEFORE INSERT ON act_counts
         BEGIN SELECT RAISE(ABORT, 'fixture failure'); END;",
    );
    assert_eq!(recorder.flush().unwrap_err().code, "db.integrity");
    assert_eq!(
        journal.scalar::<i64>("SELECT count(*) FROM act_sessions"),
        0
    );
    assert_eq!(journal.scalar::<i64>("SELECT count(*) FROM act_spans"), 0);
    assert_eq!(
        journal.scalar::<i64>("SELECT count(*) FROM act_daily_totals"),
        0
    );

    recorder.record_edit(at(start + 2_000), typing(doc, scope));
    journal.execute("DROP TRIGGER reject_counts");
    let batch = recorder.retry.as_ref().unwrap();
    assert_eq!(batch.counts.len(), 1);
    assert_ne!(batch.seq, recorder.pending.seq);
    // Mô phỏng đã ghi thành công nhưng nơi gọi chưa nhận được xác nhận.
    storage::write_batch(
        recorder.vault,
        batch,
        &recorder.codes,
        recorder.rule_version,
    )
    .unwrap();
    recorder.flush().unwrap();
    assert_eq!(journal.scalar::<i64>("SELECT count(*) FROM act_counts"), 2);
    assert_eq!(
        journal.scalar::<i64>("SELECT sum(added) FROM act_counts"),
        3
    );
    assert_eq!(journal.scalar::<i64>("SELECT count(*) FROM act_spans"), 1);
    assert_eq!(
        journal.scalar::<i64>("SELECT measured_ms FROM act_spans"),
        2_000
    );
    assert_eq!(
        journal.scalar::<i64>(
            "SELECT count(*) FROM act_daily_totals WHERE sessions = 1 AND words_added = 3",
        ),
        2
    );
}

#[test]
fn midnight_keeps_the_start_day_and_splits_the_measured_span() {
    // Nghiệm thu P-C03: phiên qua nửa đêm tính vào ngày bắt đầu theo giờ gốc.
    let journal = Journal::new();
    let mut recorder = journal.recorder();
    let doc = DocId::new();
    for time in [
        LOCAL_MIDNIGHT - MINUTE_MS / 2,
        LOCAL_MIDNIGHT + MINUTE_MS / 2,
    ] {
        recorder.record_edit(at(time), typing(doc, Scope::All));
    }
    recorder.close("fixture_close");
    recorder.flush().unwrap();

    assert_eq!(
        journal.scalar::<i64>("SELECT count(*) FROM act_sessions"),
        2
    );
    assert_eq!(
        journal
            .scalar::<String>("SELECT local_day FROM act_sessions WHERE session_kind = 'writing'"),
        "2026-01-01"
    );
    assert_eq!(
        journal.scalar::<String>("SELECT day FROM act_daily_totals WHERE sessions = 1"),
        "2026-01-01"
    );
    assert_eq!(
        journal.scalar::<i64>("SELECT count(*) FROM act_daily_totals WHERE words_added = 1"),
        2
    );
    assert_eq!(
        journal.scalar::<i64>("SELECT count(*) FROM act_spans WHERE measured_ms = 30000"),
        2
    );
    assert_eq!(
        journal.scalar::<i64>("SELECT count(doc_id) FROM act_counts"),
        0
    );
}

#[test]
fn idle_closes_at_the_last_observation_only_after_fifteen_minutes() {
    // Nghiệm thu P-C03: rảnh quá 15 phút thì khép phiên theo mốc cuối.
    let journal = Journal::new();
    let mut recorder = journal.recorder();
    let doc = DocId::new();
    let start = LOCAL_MIDNIGHT;
    recorder.record_edit(at(start), typing(doc, Scope::All));
    recorder.observe_activity(at(start + MINUTE_MS));
    let last = start + MINUTE_MS;
    recorder.tick(at(last + USAGE_IDLE_MS));
    recorder.flush().unwrap();
    assert_eq!(
        journal.scalar::<i64>("SELECT count(ended_utc_ms) FROM act_sessions"),
        0
    );

    recorder.tick(at(last + USAGE_IDLE_MS + 1));
    recorder.record_edit(at(last + USAGE_IDLE_MS + 2), typing(doc, Scope::All));
    recorder.flush().unwrap();
    assert_eq!(
        journal.scalar::<i64>("SELECT count(*) FROM act_sessions"),
        4
    );
    assert_eq!(
        journal.scalar::<i64>(
            "SELECT ended_utc_ms FROM act_sessions WHERE session_kind = 'usage' AND end_reason = 'fixture_idle'",
        ),
        last
    );
    assert_eq!(
        journal.scalar::<i64>(
            "SELECT ended_utc_ms FROM act_sessions WHERE session_kind = 'writing' AND end_reason = 'fixture_idle'",
        ),
        start
    );
}

#[test]
fn writing_limit_splits_only_the_writing_session_on_the_next_edit() {
    // Nghiệm thu P-C03: tách phiên thống kê khi đến ngưỡng 4 giờ.
    let journal = Journal::new();
    let mut recorder = journal.recorder();
    let doc = DocId::new();
    let start = LOCAL_MIDNIGHT;
    recorder.record_edit(at(start), typing(doc, Scope::All));
    for time in (start + USAGE_IDLE_MS..=start + WRITING_LIMIT_MS).step_by(USAGE_IDLE_MS as usize) {
        recorder.observe_activity(at(time));
    }
    recorder.flush().unwrap();
    assert_eq!(
        journal.scalar::<i64>("SELECT count(*) FROM act_sessions"),
        2
    );

    recorder.record_edit(at(start + WRITING_LIMIT_MS), typing(doc, Scope::All));
    recorder.flush().unwrap();
    assert_eq!(
        journal.scalar::<i64>("SELECT count(*) FROM act_sessions"),
        3
    );
    assert_eq!(
        journal.scalar::<i64>(
            "SELECT count(DISTINCT usage_session_id) FROM act_sessions WHERE session_kind = 'writing'",
        ),
        1
    );
}

#[test]
fn paste_and_undo_keep_separate_counts_and_do_not_form_typing_pairs() {
    // Nghiệm thu P-C03: dán và undo không tính là gõ, vẫn giữ số thêm và bỏ.
    let journal = Journal::new();
    let mut recorder = journal.recorder();
    let doc = DocId::new();
    let start = LOCAL_MIDNIGHT;
    let edits = [
        (TransactionKind::Typing, 2, 0),
        (TransactionKind::Paste, 10, 0),
        (TransactionKind::Undo, 0, 10),
        (TransactionKind::Typing, 1, 0),
        (TransactionKind::Typing, 1, 0),
    ];
    for (index, (kind, added, removed)) in edits.into_iter().enumerate() {
        let duration = recorder.record_edit(
            at(start + index as i64 * 1_000),
            Edit {
                kind,
                added,
                removed,
                ..typing(doc, Scope::All)
            },
        );
        assert_eq!(duration, (index == 4).then_some(Duration::from_secs(1)));
    }
    recorder.flush().unwrap();
    assert_eq!(
        journal.scalar::<i64>("SELECT added FROM act_counts WHERE txn_kind = 'typing'"),
        4
    );
    assert_eq!(
        journal.scalar::<i64>("SELECT added FROM act_counts WHERE txn_kind = 'paste'"),
        10
    );
    assert_eq!(
        journal.scalar::<i64>("SELECT removed FROM act_counts WHERE txn_kind = 'undo'"),
        10
    );
    assert_eq!(
        journal.scalar::<i64>("SELECT sum(measured_ms) FROM act_spans"),
        1_000
    );
}

#[test]
fn disabling_recording_leaves_an_unmeasured_gap_even_after_reopening() {
    // Nghiệm thu P-C03: khoảng tắt không phát sinh thời lượng hoặc bộ đếm.
    let journal = Journal::new();
    let mut recorder = journal.recorder();
    let doc = DocId::new();
    let start = LOCAL_MIDNIGHT;
    recorder.record_edit(at(start), typing(doc, Scope::All));
    recorder.record_edit(at(start + 1_000), typing(doc, Scope::All));
    recorder
        .set_recording_enabled(false, at(start + 2_000))
        .unwrap();
    assert_eq!(
        journal.scalar::<i64>("SELECT max(ended_utc_ms) FROM act_sessions"),
        start + 1_000
    );

    recorder.record_edit(at(start + 3_000), typing(doc, Scope::All));
    let mut recorder = journal.recorder();
    recorder.record_edit(at(start + 4_000), typing(doc, Scope::All));
    recorder
        .set_recording_enabled(true, at(start + 5_000))
        .unwrap();
    recorder.record_edit(at(start + 6_000), typing(doc, Scope::All));
    recorder.record_edit(at(start + 7_000), typing(doc, Scope::All));
    recorder.flush().unwrap();
    assert_eq!(
        journal.scalar::<i64>("SELECT count(*) FROM act_sessions"),
        4
    );
    assert_eq!(
        journal.scalar::<i64>("SELECT sum(added) FROM act_counts"),
        4
    );
    assert_eq!(
        journal.scalar::<i64>("SELECT sum(measured_ms) FROM act_spans"),
        2_000
    );
}

#[test]
fn retention_folds_the_elapsed_minutes_into_local_hours_only_once() {
    // Nghiệm thu P-C03: giữ theo lựa chọn, gộp quãng cũ mà không mất phiên hay số từ.
    let journal = Journal::new();
    let mut recorder = journal.recorder();
    let doc = DocId::new();
    let start = LOCAL_MIDNIGHT + 9 * HOUR_MS - MINUTE_MS;
    for elapsed in [0, MINUTE_MS / 2, MINUTE_MS, 2 * MINUTE_MS] {
        recorder.record_edit(at(start + elapsed), typing(doc, Scope::Standalone(doc)));
    }
    // 2026-05-31 00:00 UTC. Ngày của quãng cũ hơn 3 tháng nhưng chưa đến 12 tháng.
    let now = at(1_780_185_600_000);
    assert_eq!(recorder.prune_spans(now).unwrap(), 0);
    journal.execute(
        "INSERT INTO act_prefs (singleton, detail_keep, updated_utc_ms) VALUES (1, 'all', 0)",
    );
    assert_eq!(recorder.prune_spans(now).unwrap(), 0);
    journal.execute("UPDATE act_prefs SET detail_keep = '3m'");

    assert_eq!(recorder.prune_spans(now).unwrap(), 1);
    assert_eq!(recorder.prune_spans(now).unwrap(), 0);
    assert_eq!(journal.scalar::<i64>("SELECT count(*) FROM act_spans"), 0);
    assert_eq!(
        journal.scalar::<i64>("SELECT count(*) FROM act_sessions"),
        2
    );
    let mut expected = [0; 24];
    expected[8] = 1;
    expected[9] = 1;
    journal
        .vault
        .as_ref()
        .unwrap()
        .read(DbFile::Journal, |db| {
            let mut stmt = db.prepare(
                "SELECT hour_hist, active_min, words_added, sessions FROM act_daily_totals
             WHERE day = '2026-01-02' AND (scope_kind = 'all' OR scope_id = ?1)",
            )?;
            let mut rows = stmt.query(params![doc.to_bytes()])?;
            for _ in 0..2 {
                let row = rows.next()?.unwrap();
                assert_eq!(
                    serde_json::from_str::<[i64; 24]>(&row.get::<_, String>(0)?).unwrap(),
                    expected
                );
                assert_eq!(row.get::<_, i64>(1)?, 2);
                assert_eq!(row.get::<_, i64>(2)?, 4);
                assert_eq!(row.get::<_, i64>(3)?, 1);
            }
            assert!(rows.next()?.is_none());
            Ok(())
        })
        .unwrap();
}

#[test]
fn session_parameters_match_the_catalog() {
    let source = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/sqlite/tham_so_mac_dinh.toml",
    ));
    let parameters: toml::Table = source.parse().unwrap();
    let session = &parameters["phien"];
    for (key, value, unit_ms) in [
        ("phien_su_dung_ranh", USAGE_IDLE_MS, MINUTE_MS),
        ("tach_phien_viet", WRITING_LIMIT_MS, HOUR_MS),
        ("cap_thao_tac_tich_cuc", ACTIVE_GAP_MS, 1_000),
        ("cum_go", TYPING_GAP_MS, 1_000),
    ] {
        assert_eq!(
            session[key]["gia_tri"].as_integer().unwrap() * unit_ms,
            value
        );
    }
    assert_eq!(session["giu_quang_viet"]["gia_tri"].as_str(), Some("12m"));
}
