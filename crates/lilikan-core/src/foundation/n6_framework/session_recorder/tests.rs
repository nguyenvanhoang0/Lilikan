//! Bộ thử bộ ghi qua Vault và DDL thật của journal.sqlite3.

use std::fs;
use std::path::PathBuf;

use crate::foundation::n1_vault::storage::DbFile;
use rusqlite::params;

use super::*;

mod active_gap;
mod scope_totals;
pub(super) mod session_day_totals;
mod wiki;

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
        SessionRecorder::open(self.vault.as_ref().unwrap()).unwrap()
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
        monotonic_ms: utc_ms - LOCAL_MIDNIGHT,
        recording_enabled: true,
        active_gap_ms: DEFAULT_ACTIVE_GAP_MS,
    }
}

fn typing(doc: DocId, scope: Scope) -> Edit {
    Edit {
        doc,
        place: EditPlace::Text(scope),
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
    storage::write_batch(recorder.vault, batch).unwrap();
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
            // P-C31, ca 5: gửi lại lô cũng không cộng tiếng gõ hai lần.
            "SELECT count(*) FROM act_daily_totals
             WHERE sessions = 1 AND words_added = 3 AND words_typed = 3",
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
    recorder.close(SessionBoundary::Closed);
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
            "SELECT ended_utc_ms FROM act_sessions WHERE session_kind = 'usage' AND end_reason = 'idle'",
        ),
        last
    );
    assert_eq!(
        journal.scalar::<i64>(
            "SELECT ended_utc_ms FROM act_sessions WHERE session_kind = 'writing' AND end_reason = 'idle'",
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
        2
    );
    recorder.record_edit(at(start + WRITING_LIMIT_MS + 1), typing(doc, Scope::All));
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
fn disabling_recording_closes_at_the_last_signal_and_skips_edits() {
    // Nghiệm thu P-C03: khoảng tắt không phát sinh thời lượng hoặc bộ đếm.
    let journal = Journal::new();
    let mut recorder = journal.recorder();
    let doc = DocId::new();
    let start = LOCAL_MIDNIGHT;
    recorder.record_edit(at(start), typing(doc, Scope::All));
    recorder.record_edit(at(start + 1_000), typing(doc, Scope::All));
    recorder.tick(Observation {
        recording_enabled: false,
        ..at(start + 2_000)
    });
    recorder.flush().unwrap();
    assert_eq!(
        journal.scalar::<i64>("SELECT max(ended_utc_ms) FROM act_sessions"),
        start + 1_000
    );

    recorder.record_edit(
        Observation {
            recording_enabled: false,
            ..at(start + 3_000)
        },
        typing(doc, Scope::All),
    );
    let mut recorder = journal.recorder();
    recorder.record_edit(
        Observation {
            recording_enabled: false,
            ..at(start + 4_000)
        },
        typing(doc, Scope::All),
    );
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
    assert_eq!(
        recorder.prune_spans(now, SpanRetention::default()).unwrap(),
        0
    );
    assert_eq!(recorder.prune_spans(now, SpanRetention::All).unwrap(), 0);
    assert_eq!(
        recorder
            .prune_spans(now, SpanRetention::ThreeMonths)
            .unwrap(),
        1
    );
    assert_eq!(
        recorder
            .prune_spans(now, SpanRetention::ThreeMonths)
            .unwrap(),
        0
    );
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
        ("cap_thao_tac_tich_cuc", DEFAULT_ACTIVE_GAP_MS, 1_000),
        ("cum_go", TYPING_GAP_MS, 1_000),
    ] {
        assert_eq!(
            session[key]["gia_tri"].as_integer().unwrap() * unit_ms,
            value
        );
    }
    let retention = format!("{}m", SpanRetention::default().months().unwrap());
    assert_eq!(
        session["giu_quang_viet"]["gia_tri"].as_str(),
        Some(retention.as_str())
    );
}

#[test]
fn review_clock_rollback_preserves_the_old_session_and_span() {
    // Nghiệm thu P-C03: lùi đồng hồ khép phiên tại mốc hợp lệ cuối.
    let journal = Journal::new();
    let mut recorder = journal.recorder();
    let doc = DocId::new();
    let start = LOCAL_MIDNIGHT + 10 * HOUR_MS;
    for (utc_ms, monotonic_ms) in [
        (start, 0),
        (start + 40_000, 40_000),
        (start - 20_000, 41_000),
    ] {
        recorder.record_edit(
            Observation {
                monotonic_ms,
                ..at(utc_ms)
            },
            typing(doc, Scope::All),
        );
    }
    recorder.close(SessionBoundary::Closed);
    recorder.flush().unwrap();

    assert_eq!(journal.scalar::<i64>(
        "SELECT count(*) FROM act_sessions WHERE ended_utc_ms < started_utc_ms",
    ), 0);
    assert_eq!(
        journal.scalar::<i64>("SELECT count(*) FROM act_sessions"),
        4
    );
    assert_eq!(
        journal.scalar::<i64>("SELECT sum(measured_ms) FROM act_spans"),
        40_000
    );
}

#[test]
fn review_switching_away_and_back_breaks_the_edit_pair() {
    // Nghiệm thu P-C03: thời gian mở Doc khác không nhập vào quãng của Doc cũ.
    let journal = Journal::new();
    let mut recorder = journal.recorder();
    let doc = DocId::new();
    let start = LOCAL_MIDNIGHT + 10 * HOUR_MS;
    recorder.record_edit(at(start), typing(doc, Scope::All));
    recorder.observe_doc_change(at(start + 5_000));
    recorder.observe_doc_change(at(start + 25_000));
    recorder.record_edit(at(start + 30_000), typing(doc, Scope::All));
    recorder.flush().unwrap();

    assert_eq!(
        journal.scalar::<i64>("SELECT coalesce(sum(measured_ms), 0) FROM act_spans"),
        0
    );
    assert_eq!(
        journal.scalar::<i64>("SELECT count(*) FROM act_sessions WHERE session_kind = 'usage'"),
        1
    );
}

#[test]
fn review_writing_limit_keeps_the_crossing_pair_once_in_the_old_session() {
    // Nghiệm thu P-C03: tính cặp qua mốc 4 giờ trước khi mở phiên viết mới.
    let journal = Journal::new();
    let mut recorder = journal.recorder();
    let doc = DocId::new();
    let start = LOCAL_MIDNIGHT + 8 * HOUR_MS;
    let limit = start + WRITING_LIMIT_MS;
    recorder.record_edit(at(start), typing(doc, Scope::All));
    for time in (start + 10 * MINUTE_MS..limit).step_by((10 * MINUTE_MS) as usize) {
        recorder.observe_activity(at(time));
    }
    recorder.record_edit(at(limit - 2_000), typing(doc, Scope::All));
    let crossing = recorder.record_edit(at(limit + 1_000), typing(doc, Scope::All));
    recorder.flush().unwrap();

    assert_eq!(crossing, Some(Duration::from_secs(3)));
    assert_eq!(journal.scalar::<i64>("SELECT count(*) FROM act_spans"), 1);
    assert_eq!(journal.scalar::<i64>(
        "SELECT started_utc_ms FROM act_spans JOIN act_sessions USING (session_id) WHERE measured_ms = 3000",
    ), start);
    assert_eq!(journal.scalar::<i64>(
        "SELECT started_utc_ms FROM act_counts JOIN act_sessions USING (session_id) WHERE added = 1",
    ), limit + 1_000);
}

#[test]
fn review_disabled_gap_survives_reopening_an_empty_journal() {
    // Nghiệm thu P-C03: phân biệt tắt ghi và không có hoạt động.
    let mut disabled = Journal::new();
    let enabled = Journal::new();
    let scope = RecordingScope::Library(LibraryId::new());
    let start = LOCAL_MIDNIGHT + 10 * HOUR_MS;
    {
        let mut recorder = disabled.recorder();
        recorder.observe_recording_setting(
            Observation {
                recording_enabled: false,
                ..at(start)
            },
            scope,
        );
        recorder.record_edit(
            Observation {
                recording_enabled: false,
                ..at(start + 1_000)
            },
            typing(DocId::new(), Scope::All),
        );
        recorder.observe_recording_setting(at(start + 2_000), scope);
        recorder.flush().unwrap();
        enabled.recorder().tick(at(start + 2_000));
    }
    drop(disabled.vault.take());
    disabled.vault = Some(Vault::open(&disabled.path).unwrap());
    let reader = disabled.recorder();
    let gaps = reader.unmeasured_gaps(scope).unwrap();
    assert_eq!(gaps.len(), 1);
    assert_eq!(gaps[0].start_utc_ms, start);
    assert_eq!(gaps[0].end_utc_ms, Some(start + 2_000));
    assert!(!gaps[0].end_estimated);
    assert_eq!(gaps[0].tz_offset_min, OFFSET_MIN);
    assert_eq!(
        disabled.scalar::<i64>(
            "SELECT count(*) FROM act_unmeasured WHERE reason_code = 'recording_off'",
        ),
        1
    );
    assert!(
        enabled
            .recorder()
            .unmeasured_gaps(scope)
            .unwrap()
            .is_empty()
    );
    for journal in [&disabled, &enabled] {
        assert_eq!(
            journal.scalar::<i64>("SELECT count(*) FROM act_sessions"),
            0
        );
        assert_eq!(journal.scalar::<i64>("SELECT count(*) FROM act_counts"), 0);
        assert_eq!(journal.scalar::<i64>("SELECT count(*) FROM act_spans"), 0);
    }
}

#[test]
fn review_disabled_gap_uses_elapsed_time_after_clock_rollback() {
    // Nghiệm thu P-C03: đổi đồng hồ không tách khoảng chưa đo trong một lần mở kho.
    let mut journal = Journal::new();
    let scope = RecordingScope::Library(LibraryId::new());
    let start = UTC_MIDNIGHT + 10 * HOUR_MS;
    let observation = |wall, elapsed, recording_enabled| Observation {
        utc_ms: start + wall,
        tz_offset_min: 0,
        monotonic_ms: elapsed,
        recording_enabled,
        active_gap_ms: DEFAULT_ACTIVE_GAP_MS,
    };
    let gap_id = {
        let mut recorder = journal.recorder();
        let disabled = observation(0, 0, false);
        recorder.tick(disabled);
        recorder.observe_recording_setting(disabled, scope);
        recorder.flush().unwrap();
        let gap_id = recorder.unmeasured_gaps(scope).unwrap()[0].gap_id;

        recorder.tick(observation(2 * MINUTE_MS, 2 * MINUTE_MS, false));
        recorder.close(SessionBoundary::ClockChanged);
        recorder.tick(observation(2 * MINUTE_MS - HOUR_MS, 2 * MINUTE_MS, false));

        let enabled = observation(4 * MINUTE_MS - HOUR_MS, 4 * MINUTE_MS, true);
        recorder.tick(enabled);
        recorder.observe_recording_setting(enabled, scope);
        recorder.flush().unwrap();
        gap_id
    };

    drop(journal.vault.take());
    journal.vault = Some(Vault::open(&journal.path).unwrap());
    let gaps = journal.recorder().unmeasured_gaps(scope).unwrap();
    assert_eq!(gaps.len(), 1);
    assert_eq!(gaps[0].gap_id, gap_id);
    assert_eq!(gaps[0].start_utc_ms, start);
    assert_eq!(gaps[0].end_utc_ms, Some(start + 4 * MINUTE_MS));
}

#[test]
fn unmeasured_gaps_keep_one_open_row_per_scope() {
    // Nghiệm thu P-C03: các tín hiệu tắt lặp lại giữ nguyên khoảng mở của từng phạm vi.
    let journal = Journal::new();
    let story = RecordingScope::Story(StoryId::new());
    let volume = RecordingScope::Volume(VolumeId::new());
    let start = LOCAL_MIDNIGHT + HOUR_MS;
    let disabled_at = |utc_ms| Observation {
        recording_enabled: false,
        ..at(utc_ms)
    };
    let mut recorder = journal.recorder();
    recorder.observe_recording_setting(disabled_at(start), story);
    recorder.observe_recording_setting(disabled_at(start + 1), volume);
    recorder.flush().unwrap();
    let story_id = recorder.unmeasured_gaps(story).unwrap()[0].gap_id;
    let volume_id = recorder.unmeasured_gaps(volume).unwrap()[0].gap_id;

    recorder.observe_recording_setting(disabled_at(start + 2), story);
    recorder.observe_recording_setting(disabled_at(start + 2), volume);
    recorder.record_edit(
        at(start + 3),
        typing(DocId::new(), Scope::Story(StoryId::new())),
    );
    recorder.flush().unwrap();

    for (scope, gap_id, started) in [(story, story_id, start), (volume, volume_id, start + 1)] {
        let gaps = recorder.unmeasured_gaps(scope).unwrap();
        assert_eq!(gaps.len(), 1);
        assert_eq!(gaps[0].gap_id, gap_id);
        assert_eq!(gaps[0].start_utc_ms, started);
        assert_eq!(gaps[0].end_utc_ms, None);
        assert!(!gaps[0].end_estimated);
    }
    assert_eq!(
        journal.scalar::<i64>("SELECT sum(added) FROM act_counts"),
        1
    );
}

#[test]
fn review_close_ends_all_gaps_at_the_monotonic_observation() {
    // Nghiệm thu P-C03: đóng kho khép mọi phạm vi, kể cả khi đồng hồ lịch đã lùi.
    let journal = Journal::new();
    let story = RecordingScope::Story(StoryId::new());
    let volume = RecordingScope::Volume(VolumeId::new());
    let start = UTC_MIDNIGHT + 10 * HOUR_MS;
    let observation = |wall, elapsed| Observation {
        utc_ms: start + wall,
        tz_offset_min: 0,
        monotonic_ms: elapsed,
        recording_enabled: false,
        active_gap_ms: DEFAULT_ACTIVE_GAP_MS,
    };
    let mut recorder = journal.recorder();
    recorder.observe_recording_setting(observation(0, 0), story);
    recorder.observe_recording_setting(observation(MINUTE_MS, MINUTE_MS), volume);
    recorder.flush().unwrap();
    let story_id = recorder.unmeasured_gaps(story).unwrap()[0].gap_id;
    let volume_id = recorder.unmeasured_gaps(volume).unwrap()[0].gap_id;

    recorder.tick(observation(2 * MINUTE_MS - HOUR_MS, 2 * MINUTE_MS));
    recorder.close(SessionBoundary::Closed);
    journal.execute(
        "CREATE TRIGGER reject_gap_update BEFORE UPDATE ON act_unmeasured
         BEGIN SELECT raise(ABORT, 'reject gap update'); END;",
    );
    assert!(recorder.flush().is_err());
    assert_eq!(recorder.unmeasured_gaps(story).unwrap()[0].end_utc_ms, None);
    journal.execute("DROP TRIGGER reject_gap_update");
    recorder.flush().unwrap();

    for (scope, gap_id) in [(story, story_id), (volume, volume_id)] {
        let gaps = recorder.unmeasured_gaps(scope).unwrap();
        assert_eq!(gaps.len(), 1);
        assert_eq!(gaps[0].gap_id, gap_id);
        assert_eq!(gaps[0].end_utc_ms, Some(start + 2 * MINUTE_MS));
        assert!(!gaps[0].end_estimated);
    }
}

#[test]
fn review_reopening_while_disabled_starts_a_new_gap_after_clock_rollback() {
    // Nghiệm thu P-C03: đóng kho lúc 10:02, mở lại lúc 09:03, bật ghi lúc 09:04.
    let mut journal = Journal::new();
    let scope = RecordingScope::Library(LibraryId::new());
    let start = UTC_MIDNIGHT + 10 * HOUR_MS;
    let observation = |wall, elapsed, recording_enabled| Observation {
        utc_ms: start + wall,
        tz_offset_min: 0,
        monotonic_ms: elapsed,
        recording_enabled,
        active_gap_ms: DEFAULT_ACTIVE_GAP_MS,
    };
    let first_id = {
        let mut recorder = journal.recorder();
        let disabled = observation(0, 0, false);
        recorder.tick(disabled);
        recorder.observe_recording_setting(disabled, scope);
        recorder.flush().unwrap();
        let first_id = recorder.unmeasured_gaps(scope).unwrap()[0].gap_id;
        recorder.tick(observation(2 * MINUTE_MS, 2 * MINUTE_MS, false));
        recorder.close(SessionBoundary::Closed);
        recorder.flush().unwrap();
        first_id
    };

    drop(journal.vault.take());
    journal.vault = Some(Vault::open(&journal.path).unwrap());
    let mut recorder = journal.recorder();
    let reopened = observation(3 * MINUTE_MS - HOUR_MS, 3 * MINUTE_MS, false);
    recorder.tick(reopened);
    recorder.observe_recording_setting(reopened, scope);
    let enabled = observation(4 * MINUTE_MS - HOUR_MS, 4 * MINUTE_MS, true);
    recorder.tick(enabled);
    recorder.observe_recording_setting(enabled, scope);
    recorder.flush().unwrap();

    let gaps = recorder.unmeasured_gaps(scope).unwrap();
    assert_eq!(gaps.len(), 2);
    let reopened_gap = &gaps[0];
    assert_ne!(reopened_gap.gap_id, first_id);
    assert_eq!(reopened_gap.start_utc_ms, reopened.utc_ms);
    assert_eq!(reopened_gap.end_utc_ms, Some(enabled.utc_ms));
    let first = &gaps[1];
    assert_eq!(first.gap_id, first_id);
    assert_eq!(first.start_utc_ms, start);
    assert_eq!(first.end_utc_ms, Some(start + 2 * MINUTE_MS));
}

#[test]
fn review_gap_can_end_in_the_millisecond_it_started() {
    // Nghiệm thu P-C03: hai tín hiệu cùng mili giây đơn điệu tạo khoảng dài 0.
    let journal = Journal::new();
    let scope = RecordingScope::Library(LibraryId::new());
    let start = UTC_MIDNIGHT + 10 * HOUR_MS;
    let mut disabled = at(start);
    disabled.recording_enabled = false;
    let mut recorder = journal.recorder();
    recorder.observe_recording_setting(disabled, scope);
    recorder.observe_recording_setting(
        Observation {
            utc_ms: start - HOUR_MS,
            recording_enabled: true,
            ..disabled
        },
        scope,
    );
    recorder.flush().unwrap();

    let gaps = recorder.unmeasured_gaps(scope).unwrap();
    assert_eq!(gaps.len(), 1);
    assert_eq!(gaps[0].end_utc_ms, Some(start));
}

#[test]
fn review_interrupted_gap_closes_at_the_last_durable_observation() {
    // Nghiệm thu P-C07: mốc ghi bền cuối có thể đến từ lô chỉ có khoảng đang mở.
    let mut journal = Journal::new();
    let scope = RecordingScope::Library(LibraryId::new());
    let start = UTC_MIDNIGHT + 10 * HOUR_MS;
    let disabled_at = |utc_ms| Observation {
        recording_enabled: false,
        ..at(utc_ms)
    };
    let gap_id = {
        let mut recorder = journal.recorder();
        recorder.observe_recording_setting(disabled_at(start), scope);
        recorder.flush().unwrap();
        recorder.tick(disabled_at(start + 2 * MINUTE_MS));
        recorder.flush().unwrap();
        let gap_id = recorder.unmeasured_gaps(scope).unwrap()[0].gap_id;
        recorder.tick(disabled_at(start + 3 * MINUTE_MS));
        gap_id
    };

    drop(journal.vault.take());
    journal.vault = Some(Vault::open(&journal.path).unwrap());
    let mut recorder = journal.recorder();
    let gaps = recorder.unmeasured_gaps(scope).unwrap();
    assert_eq!(gaps.len(), 1);
    assert_eq!(gaps[0].gap_id, gap_id);
    assert_eq!(gaps[0].end_utc_ms, Some(start + 2 * MINUTE_MS));
    assert!(gaps[0].end_estimated);

    // Tín hiệu đầu tiên khi mở lại cho biết phạm vi vẫn tắt ghi.
    let reopened_at = start + HOUR_MS;
    recorder.observe_recording_setting(disabled_at(reopened_at), scope);
    recorder.flush().unwrap();
    let gaps = recorder.unmeasured_gaps(scope).unwrap();
    assert_eq!(gaps.len(), 2);
    assert_eq!(gaps[0].gap_id, gap_id);
    assert_ne!(gaps[1].gap_id, gap_id);
    assert_eq!(gaps[1].start_utc_ms, reopened_at);
    assert_eq!(gaps[1].end_utc_ms, None);
    assert!(!gaps[1].end_estimated);
}

#[test]
fn interrupted_gap_closes_at_start_when_only_start_is_durable() {
    // Nghiệm thu P-C07: trước lần ghi mốc tiếp theo, chỉ có mốc đầu để phục hồi.
    let mut journal = Journal::new();
    let scope = RecordingScope::Library(LibraryId::new());
    let legacy_scope = RecordingScope::Story(StoryId::new());
    let unflushed_scope = RecordingScope::Volume(VolumeId::new());
    let start = UTC_MIDNIGHT + 10 * HOUR_MS;
    let disabled = Observation {
        recording_enabled: false,
        ..at(start)
    };
    {
        let mut recorder = journal.recorder();
        recorder.observe_recording_setting(disabled, scope);
        recorder.observe_recording_setting(disabled, legacy_scope);
        recorder.flush().unwrap();
        // Hàng mở từ migration 0002 có mốc quan sát NULL sau khi thêm cột.
        journal.execute(
            "UPDATE act_unmeasured SET last_seen_utc_ms = NULL WHERE scope_kind = 'story'",
        );
        let later = Observation {
            recording_enabled: false,
            ..at(start + MINUTE_MS)
        };
        recorder.tick(later);
        recorder.observe_recording_setting(later, unflushed_scope);
    }

    drop(journal.vault.take());
    journal.vault = Some(Vault::open(&journal.path).unwrap());
    let recorder = journal.recorder();
    for scope in [scope, legacy_scope] {
        let gaps = recorder.unmeasured_gaps(scope).unwrap();
        assert_eq!(gaps.len(), 1);
        assert_eq!(gaps[0].start_utc_ms, start);
        assert_eq!(gaps[0].end_utc_ms, Some(start));
        assert!(gaps[0].end_estimated);
    }
    assert!(
        recorder
            .unmeasured_gaps(unflushed_scope)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn interrupted_gap_recovers_monotonic_time_after_clock_rollback() {
    // Nghiệm thu P-C07: đồng hồ lịch lùi và lô thất bại không đổi mốc bền cuối.
    let mut journal = Journal::new();
    let scope = RecordingScope::Library(LibraryId::new());
    let start = UTC_MIDNIGHT + 10 * HOUR_MS;
    let disabled = Observation {
        recording_enabled: false,
        ..at(start)
    };
    {
        let mut recorder = journal.recorder();
        recorder.tick(disabled);
        recorder.observe_recording_setting(disabled, scope);
        recorder.flush().unwrap();

        let rolled_back = Observation {
            utc_ms: start - HOUR_MS,
            monotonic_ms: disabled.monotonic_ms + 2 * MINUTE_MS,
            ..disabled
        };
        recorder.tick(rolled_back);
        recorder.flush().unwrap();

        journal.execute(
            "CREATE TEMP TRIGGER reject_gap_checkpoint BEFORE UPDATE ON act_unmeasured
             BEGIN SELECT raise(ABORT, 'reject gap checkpoint'); END;",
        );
        recorder.tick(Observation {
            utc_ms: rolled_back.utc_ms + MINUTE_MS,
            monotonic_ms: rolled_back.monotonic_ms + MINUTE_MS,
            ..rolled_back
        });
        assert_eq!(recorder.flush().unwrap_err().code, "db.integrity");
    }

    drop(journal.vault.take());
    journal.vault = Some(Vault::open(&journal.path).unwrap());
    let gaps = journal.recorder().unmeasured_gaps(scope).unwrap();
    assert_eq!(gaps.len(), 1);
    assert_eq!(gaps[0].start_utc_ms, start);
    assert_eq!(gaps[0].end_utc_ms, Some(start + 2 * MINUTE_MS));
    assert!(gaps[0].end_estimated);
}

#[test]
fn review_reopening_closes_interrupted_sessions_from_durable_spans() {
    // Nghiệm thu P-C03: phục hồi phiên chưa chốt chỉ dựa trên dấu vết bền.
    let journal = Journal::new();
    let doc = DocId::new();
    let start = LOCAL_MIDNIGHT + 10 * HOUR_MS;
    {
        let mut recorder = journal.recorder();
        recorder.record_edit(at(start), typing(doc, Scope::All));
        recorder.record_edit(at(start + 15_000), typing(doc, Scope::All));
        recorder.observe_activity(at(start + 25_000));
        recorder.flush().unwrap();
    }

    let mut recorder = journal.recorder();
    recorder.tick(at(start + HOUR_MS));
    recorder.record_edit(at(start + HOUR_MS), typing(doc, Scope::All));
    recorder.close(SessionBoundary::Closed);
    recorder.flush().unwrap();

    assert_eq!(
        journal.scalar::<i64>("SELECT count(*) FROM act_sessions WHERE ended_utc_ms IS NULL"),
        0
    );
    assert_eq!(
        journal.scalar::<i64>(
            "SELECT count(*) FROM act_sessions WHERE ended_utc_ms - started_utc_ms = 15000
         AND end_reason = 'interrupted_estimated'",
        ),
        2
    );
}

#[test]
fn review_reopening_uses_the_last_durable_count_day() {
    // Nghiệm thu P-C03: phiên chỉ có dòng đếm vẫn giữ cận dưới qua nửa đêm.
    for (midnight, offset) in [(UTC_MIDNIGHT, 0), (LOCAL_MIDNIGHT, OFFSET_MIN)] {
        let mut journal = Journal::new();
        let doc = DocId::new();
        {
            let mut recorder = journal.recorder();
            for utc_ms in [midnight - 5_000, midnight + 5_000] {
                recorder.record_edit(
                    Observation {
                        tz_offset_min: offset,
                        ..at(utc_ms)
                    },
                    Edit {
                        kind: TransactionKind::Paste,
                        ..typing(doc, Scope::All)
                    },
                );
            }
            recorder.flush().unwrap();
        }
        assert_eq!(journal.scalar::<i64>("SELECT count(*) FROM act_spans"), 0);
        assert_eq!(
            journal.scalar::<String>("SELECT max(day) FROM act_counts"),
            "2026-01-02"
        );

        drop(journal.vault.take());
        journal.vault = Some(Vault::open(&journal.path).unwrap());
        let _recorder = journal.recorder();
        assert_eq!(
            journal.scalar::<i64>(
                "SELECT count(*) FROM act_sessions WHERE end_reason = 'interrupted_estimated'",
            ),
            2
        );
        assert_eq!(
            journal.scalar::<i64>("SELECT min(ended_utc_ms) FROM act_sessions"),
            midnight
        );
    }
}

#[test]
fn review_count_detail_retains_the_story_at_the_edit() {
    // Nghiệm thu P-C03: Doc chuyển Truyện thì dòng đếm giữ phạm vi của giao dịch.
    let journal = Journal::new();
    let mut recorder = journal.recorder();
    let doc = DocId::new();
    let story_a = StoryId::new();
    let story_b = StoryId::new();
    for (offset, added, story) in [(0, 2, story_a), (100_000, 3, story_b)] {
        recorder.record_edit(
            at(LOCAL_MIDNIGHT + offset),
            Edit {
                kind: TransactionKind::Paste,
                added,
                ..typing(doc, Scope::Story(story))
            },
        );
    }
    recorder.flush().unwrap();

    let session_id = Uuid::from_bytes(journal.scalar("SELECT session_id FROM act_counts LIMIT 1"));
    let details = recorder.count_details(session_id).unwrap();
    assert_eq!(details.len(), 2);
    assert!(
        details
            .iter()
            .any(|row| row.added == 2 && row.scope == Scope::Story(story_a))
    );
    assert!(
        details
            .iter()
            .any(|row| row.added == 3 && row.scope == Scope::Story(story_b))
    );
    assert_eq!(
        journal.scalar::<i64>("SELECT count(DISTINCT session_id) FROM act_counts"),
        1
    );
    assert_eq!(
        journal.scalar::<i64>("SELECT words_added FROM act_daily_totals WHERE scope_kind = 'all'",),
        5
    );
}

#[test]
fn review_count_detail_retains_library_scope_in_story_session() {
    // Nghiệm thu P-C03: dòng đếm toàn Thư viện không kế thừa Truyện của phiên.
    let journal = Journal::new();
    let mut recorder = journal.recorder();
    let doc = DocId::new();
    let story = Scope::Story(StoryId::new());
    for (offset, added, scope) in [(0, 2, story), (MINUTE_MS, 3, Scope::All)] {
        recorder.record_edit(
            at(LOCAL_MIDNIGHT + offset),
            Edit {
                kind: TransactionKind::Paste,
                added,
                ..typing(doc, scope)
            },
        );
    }
    recorder.close(SessionBoundary::Closed);
    recorder.flush().unwrap();

    assert_eq!(
        journal.scalar::<i64>("SELECT count(*) FROM act_sessions WHERE session_kind = 'writing'"),
        1
    );
    let session_id = Uuid::from_bytes(journal.scalar("SELECT session_id FROM act_counts LIMIT 1"));
    let details = recorder.count_details(session_id).unwrap();
    assert_eq!(details.len(), 2);
    assert!(
        details
            .iter()
            .any(|row| row.added == 2 && row.scope == story)
    );
    assert_eq!(
        journal.scalar::<i64>("SELECT words_added FROM act_daily_totals WHERE scope_kind = 'all'"),
        5
    );
    assert_eq!(
        journal
            .scalar::<i64>("SELECT words_added FROM act_daily_totals WHERE scope_kind = 'story'"),
        2
    );
    assert!(
        details
            .iter()
            .any(|row| row.added == 3 && row.scope == Scope::All)
    );
}

#[test]
fn review_hour_hist_preserves_one_minute_split_between_hours() {
    // Nghiệm thu P-C03: chia phút theo phần dư lớn nhất tại biên giờ.
    let journal = Journal::new();
    let mut recorder = journal.recorder();
    let doc = DocId::new();
    let boundary = LOCAL_MIDNIGHT + 9 * HOUR_MS;
    for time in [boundary - MINUTE_MS / 2, boundary + MINUTE_MS / 2] {
        recorder.record_edit(at(time), typing(doc, Scope::All));
    }
    let later = at(UTC_MIDNIGHT + 400 * DAY_MS);
    assert_eq!(
        recorder
            .prune_spans(later, SpanRetention::default())
            .unwrap(),
        1
    );
    assert_eq!(
        journal.scalar::<i64>("SELECT active_min FROM act_daily_totals"),
        1
    );
    let hours: [i64; 24] =
        serde_json::from_str(&journal.scalar::<String>("SELECT hour_hist FROM act_daily_totals"))
            .unwrap();
    assert_eq!(hours.iter().sum::<i64>(), 1);
    assert_eq!(hours[8] + hours[9], 1);
}

#[test]
fn monotonic_time_controls_active_and_typing_thresholds() {
    // Nghiệm thu P-C03: hiệu mốc UTC không thay cho số đo trong tiến trình.
    let journal = Journal::new();
    let mut recorder = journal.recorder();
    let doc = DocId::new();
    let start = LOCAL_MIDNIGHT + 10 * HOUR_MS;
    for (index, (wall, elapsed)) in [(0, 0), (179_999, 180_001), (185_001, 185_001)]
        .into_iter()
        .enumerate()
    {
        let pair = recorder.record_edit(
            Observation {
                monotonic_ms: elapsed,
                ..at(start + wall)
            },
            typing(doc, Scope::All),
        );
        assert_eq!(pair, (index == 2).then_some(Duration::from_secs(5)));
    }
    recorder.flush().unwrap();
    assert_eq!(journal.scalar::<i64>("SELECT count(*) FROM act_spans"), 1);
    assert_eq!(
        journal.scalar::<i64>("SELECT measured_ms FROM act_spans"),
        5_000
    );
    assert_eq!(
        journal.scalar::<i64>("SELECT end_utc_ms - start_utc_ms FROM act_spans"),
        5_002
    );
}

#[test]
fn retention_clamps_to_month_end_and_expires_at_local_midnight() {
    // Nghiệm thu P-C03: quãng kết thúc đúng cutoff được gộp, ngày kế vẫn giữ.
    let journal = Journal::new();
    let mut recorder = journal.recorder();
    let doc = DocId::new();
    let offset = i64::from(OFFSET_MIN) * MINUTE_MS;
    let february_28 = 1_772_236_800_000 - offset;
    for time in [
        february_28 - MINUTE_MS,
        february_28,
        february_28 + HOUR_MS,
        february_28 + HOUR_MS + MINUTE_MS,
    ] {
        recorder.record_edit(at(time), typing(doc, Scope::All));
    }
    let may_28 = 1_779_926_400_000 - offset;
    let prune = |recorder: &mut SessionRecorder<'_>, time| {
        recorder
            .prune_spans(at(time), SpanRetention::ThreeMonths)
            .unwrap()
    };
    assert_eq!(prune(&mut recorder, may_28 - 1), 0);
    assert_eq!(prune(&mut recorder, may_28), 1);
    assert_eq!(prune(&mut recorder, may_28 + 3 * DAY_MS), 0);
    assert_eq!(
        journal.scalar::<i64>("SELECT start_utc_ms FROM act_spans"),
        february_28 + HOUR_MS
    );
}

#[test]
fn journal_codes_match_the_catalog() {
    let source = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/sqlite/danh_muc_ma.toml",
    ));
    let catalog: toml::Table = source.parse().unwrap();
    let journal = &catalog["n6"]["journal"];
    for (key, code) in [
        ("source_code", SOURCE_CODE),
        ("area_code", AREA_CODE),
        ("activity_code", ACTIVITY_CODE),
    ] {
        assert_eq!(journal[key].as_str(), Some(code));
    }
    assert_eq!(journal["rule_version"].as_integer(), Some(RULE_VERSION));
    let reasons = [
        EndReason::Boundary(SessionBoundary::Closed),
        EndReason::Boundary(SessionBoundary::Sleep),
        EndReason::Boundary(SessionBoundary::ClockChanged),
        EndReason::Idle,
        EndReason::WritingLimit,
        EndReason::RecordingDisabled,
        EndReason::InterruptedEstimated,
    ];
    let catalog_reasons: Vec<_> = journal["end_reason"]
        .as_array()
        .unwrap()
        .iter()
        .map(|value| value.as_str().unwrap())
        .collect();
    assert_eq!(catalog_reasons, reasons.map(EndReason::code));
}

// P-B14: mã `kind` của dấu thao tác qua IPC khớp `[n6.journal] txn_kind` (cùng tập với CHECK của act_counts).
#[test]
fn transaction_kind_codes_match_the_catalog() {
    let source = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/sqlite/danh_muc_ma.toml",
    ));
    let catalog: toml::Table = source.parse().unwrap();
    let codes: Vec<_> = catalog["n6"]["journal"]["txn_kind"]
        .as_array()
        .unwrap()
        .iter()
        .map(|value| value.as_str().unwrap().to_owned())
        .collect();
    let kinds = [
        TransactionKind::Typing,
        TransactionKind::Paste,
        TransactionKind::Delete,
        TransactionKind::Import,
        TransactionKind::Undo,
    ];
    let serialized: Vec<_> = kinds
        .iter()
        .map(|kind| {
            serde_json::to_value(kind)
                .unwrap()
                .as_str()
                .unwrap()
                .to_owned()
        })
        .collect();
    assert_eq!(serialized, codes);
    for (kind, code) in kinds.iter().zip(&codes) {
        let read: TransactionKind = serde_json::from_value(serde_json::json!(code)).unwrap();
        assert_eq!(read, *kind);
    }
}
