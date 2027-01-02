//! Kiểm tổng phiên và độ phủ qua khép, phục hồi và đổi đồng hồ.

use std::{
    env,
    io::ErrorKind,
    num::NonZeroUsize,
    process::{Command, Stdio},
    thread,
    time::Instant,
};

use rusqlite::Transaction;

use crate::common::breakpoint::{breakpoint, with_breakpoints};

use super::*;

const FIRST_DAY: &str = "2026-01-01";
const SECOND_DAY: &str = "2026-01-02";
const CHILD_DIR: &str = "LILIKAN_C17_CLOSE_DIR";
const BEFORE_COMMIT: &str = "journal.before_session_batch_commit";
const READY: &str = "c17-before-commit";

pub(super) fn totals(journal: &Journal) -> Vec<(String, String, Option<i64>)> {
    journal
        .vault
        .as_ref()
        .unwrap()
        .read(DbFile::Journal, |conn| {
            let mut stmt = conn.prepare(
                "SELECT hex(session_id), day, active_ms FROM act_session_day_totals ORDER BY day, session_id",
            )?;
            Ok(stmt
                .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?
                .collect::<Result<_, _>>()?)
        })
        .unwrap()
}

fn writing_id(journal: &Journal) -> String {
    journal.scalar("SELECT hex(session_id) FROM act_sessions WHERE session_kind = 'writing'")
}

fn across_midnight(recorder: &mut SessionRecorder<'_>, doc: DocId) {
    for delta in [-500, 500] {
        recorder.record_edit(at(LOCAL_MIDNIGHT + delta), typing(doc, Scope::All));
    }
    recorder.flush().unwrap();
}

#[test]
fn c17_interrupted_session_leaves_a_null_total_for_each_day() {
    // Nghiệm thu P-C17, ca 3: lô sau nửa đêm còn trong bộ nhớ khi ngắt.
    let mut journal = Journal::new();
    {
        let mut recorder = journal.recorder();
        let doc = DocId::new();
        across_midnight(&mut recorder, doc);
        assert_eq!(
            journal.scalar::<i64>("SELECT sum(measured_ms) FROM act_spans"),
            1_000
        );
        assert_eq!(
            recorder.record_edit(at(LOCAL_MIDNIGHT + 1_000), typing(doc, Scope::All)),
            Some(Duration::from_millis(500))
        );
    }
    let session_id = writing_id(&journal);
    drop(journal.vault.take());
    journal.vault = Some(Vault::open(&journal.path).unwrap());
    let _recovered = journal.recorder();
    assert_eq!(
        journal.scalar::<i64>(
            "SELECT ended_utc_ms FROM act_sessions
             WHERE session_kind = 'writing' AND end_reason = 'interrupted_estimated'",
        ),
        LOCAL_MIDNIGHT + 500
    );
    assert_eq!(
        totals(&journal),
        vec![
            (session_id.clone(), FIRST_DAY.to_owned(), None),
            (session_id, SECOND_DAY.to_owned(), None),
        ]
    );
}

#[test]
fn c17_stale_close_preserves_recovered_totals() {
    // Điều kiện duyệt kế hoạch P-C17: lô khép cũ đến sau khi N6 đã phục hồi phiên.
    let journal = Journal::new();
    let mut original = journal.recorder();
    let doc = DocId::new();
    across_midnight(&mut original, doc);
    original.record_edit(at(LOCAL_MIDNIGHT + 1_000), typing(doc, Scope::All));
    original.close(SessionBoundary::Closed);

    let _recovered = journal.recorder();
    let recovered_totals = totals(&journal);
    original.flush().unwrap();
    assert_eq!(
        journal.scalar::<i64>(
            "SELECT ended_utc_ms FROM act_sessions
             WHERE session_kind = 'writing' AND end_reason = 'interrupted_estimated'",
        ),
        LOCAL_MIDNIGHT + 500
    );
    let session_id = writing_id(&journal);
    assert_eq!(totals(&journal), recovered_totals);
    assert_eq!(
        recovered_totals,
        vec![
            (session_id.clone(), FIRST_DAY.to_owned(), None),
            (session_id, SECOND_DAY.to_owned(), None),
        ]
    );
}

fn pending_close(recorder: &mut SessionRecorder<'_>, start: i64) {
    let doc = DocId::new();
    for delta in [0, 500] {
        recorder.record_edit(at(start + delta), typing(doc, Scope::All));
    }
    recorder.flush().unwrap();
    recorder.close(SessionBoundary::Closed);
}

pub(in crate::foundation::n6_framework::session_recorder) fn before_commit(
    tx: &Transaction<'_>,
) -> Result<(), AppError> {
    breakpoint!(BEFORE_COMMIT, {
        if let Some(directory) = env::var_os(CHILD_DIR) {
            let ended: i64 = tx
                .query_row(
                    "SELECT ended_utc_ms FROM act_sessions WHERE session_kind = 'writing'",
                    [],
                    |row| row.get(0),
                )
                .unwrap();
            let count: i64 = tx
                .query_row("SELECT count(*) FROM act_session_day_totals", [], |row| {
                    row.get(0)
                })
                .unwrap();
            tx.cache_flush().unwrap();
            fs::write(
                PathBuf::from(directory).join(READY),
                format!("{ended}:{count}"),
            )
            .unwrap();
            loop {
                thread::park();
            }
        }
    });
    Ok(())
}

#[test]
fn c17_close_and_total_commit_together() {
    // Nghiệm thu P-C17, ca 4: ngắt tiến trình sau các lệnh ghi và trước commit.
    let start = LOCAL_MIDNIGHT + HOUR_MS;
    if let Some(directory) = env::var_os(CHILD_DIR) {
        let vault = Vault::open(PathBuf::from(directory)).unwrap();
        let mut recorder = SessionRecorder::open(&vault).unwrap();
        pending_close(&mut recorder, start);
        let result = with_breakpoints(&[(BEFORE_COMMIT, NonZeroUsize::MIN)], || recorder.flush());
        panic!("Journal close returned before the process was stopped: {result:?}");
    }

    let mut journal = Journal::new();
    drop(journal.vault.take());
    let (_, module) = module_path!().split_once("::").unwrap();
    let mut child = Command::new(env::current_exe().unwrap())
        .args([
            "--exact",
            &format!("{module}::c17_close_and_total_commit_together"),
        ])
        .env(CHILD_DIR, &journal.path)
        .stdin(Stdio::null())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(15);
    let ready = journal.path.join(READY);
    let signal = loop {
        match fs::read_to_string(&ready) {
            Ok(signal) if signal.contains(':') => break signal,
            Ok(_) => {}
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => break error.to_string(),
        }
        if child.try_wait().unwrap().is_some() || Instant::now() >= deadline {
            break String::new();
        }
        thread::sleep(Duration::from_millis(10));
    };
    let killed = child.kill();
    let status = child.wait().unwrap();
    assert!(
        killed.is_ok() && !status.success(),
        "child must stop before commit"
    );

    // Hồi quy xanh trên mã cũ: đọc Journal trước khi SessionRecorder::open phục hồi.
    journal.vault = Some(Vault::open(&journal.path).unwrap());
    assert_eq!(
        journal.scalar::<Option<i64>>(
            "SELECT ended_utc_ms FROM act_sessions WHERE session_kind = 'writing'",
        ),
        None
    );
    assert!(totals(&journal).is_empty());

    let control = Journal::new();
    let mut recorder = control.recorder();
    pending_close(&mut recorder, start);
    recorder.flush().unwrap();
    let ended: i64 =
        control.scalar("SELECT ended_utc_ms FROM act_sessions WHERE session_kind = 'writing'");
    assert_eq!(
        (signal, ended, totals(&control)),
        (
            format!("{}:1", start + 500),
            start + 500,
            vec![(writing_id(&control), SECOND_DAY.to_owned(), Some(500))],
        )
    );
}

#[test]
fn c17_splits_duration_at_midnight_without_splitting_the_session() {
    // Nghiệm thu P-C17, ca 5: 6 phút trước, 8 phút sau nửa đêm.
    let midnight = 1_796_317_200_000; // 04/12 00:00 ở UTC+07:00.
    let journal = Journal::new();
    let mut recorder = journal.recorder();
    let doc = DocId::new();
    for minute in std::iter::once(-10).chain(-6..=8).chain([20]) {
        recorder.record_edit(at(midnight + minute * MINUTE_MS), typing(doc, Scope::All));
    }
    recorder.close(SessionBoundary::Closed);
    recorder.flush().unwrap();
    let id = writing_id(&journal);
    assert_eq!(
        totals(&journal),
        vec![
            (id.clone(), "2026-12-03".to_owned(), Some(6 * MINUTE_MS)),
            (id, "2026-12-04".to_owned(), Some(8 * MINUTE_MS)),
        ]
    );
}

#[test]
fn c17_day_without_an_active_pair_has_a_measured_zero() {
    // Nghiệm thu P-C17: ngày phiên chạm vẫn có hàng nếu ngày đó đo được 0 ms.
    let journal = Journal::new();
    let mut recorder = journal.recorder();
    let doc = DocId::new();
    for delta in [-2_000, -1_000, 3 * MINUTE_MS] {
        recorder.record_edit(at(LOCAL_MIDNIGHT + delta), typing(doc, Scope::All));
    }
    recorder.close(SessionBoundary::Closed);
    recorder.flush().unwrap();
    let id = writing_id(&journal);
    assert_eq!(
        totals(&journal),
        vec![
            (id.clone(), FIRST_DAY.to_owned(), Some(1_000)),
            (id, SECOND_DAY.to_owned(), Some(0)),
        ]
    );
}

#[test]
fn c17_forward_clock_jump_retains_monotonic_duration() {
    // Nghiệm thu P-C17, ca 6: lịch nhảy một giờ trong hai giây đơn điệu.
    let journal = Journal::new();
    let mut recorder = journal.recorder();
    let doc = DocId::new();
    let start = LOCAL_MIDNIGHT + 10 * HOUR_MS;
    for (wall, elapsed) in [(0, 0), (HOUR_MS, 2_000)] {
        recorder.record_edit(
            Observation {
                monotonic_ms: elapsed,
                ..at(start + wall)
            },
            typing(doc, Scope::All),
        );
    }
    recorder.close(SessionBoundary::Closed);
    recorder.flush().unwrap();
    // Hồi quy xanh trên mã cũ: quãng đã dùng thời lượng đơn điệu.
    assert_eq!(
        journal.scalar::<i64>("SELECT measured_ms FROM act_spans"),
        2_000
    );
    assert_eq!(
        totals(&journal),
        vec![(writing_id(&journal), SECOND_DAY.to_owned(), Some(2_000))]
    );
}

#[test]
fn c17_clock_rollback_keeps_separate_totals() {
    // Nghiệm thu P-C17, ca 6: lùi giờ khép phiên trước.
    clock_change_totals(-500);
}

#[test]
fn offset_change_before_local_midnight_keeps_earlier_day_totals() {
    // Nghiệm thu P-M29: đổi độ lệch lùi ngày lịch không được mất tổng của phiên đang mở.
    let journal = Journal::new();
    let mut recorder = journal.recorder();
    let doc = DocId::new();
    let start = LOCAL_MIDNIGHT + MINUTE_MS;
    for (delta, offset) in [
        (0, OFFSET_MIN),
        (500, OFFSET_MIN),
        (1_000, OFFSET_MIN - 60),
        (1_500, OFFSET_MIN - 60),
    ] {
        recorder.record_edit(
            Observation {
                tz_offset_min: offset,
                ..at(start + delta)
            },
            typing(doc, Scope::All),
        );
    }
    recorder.close(SessionBoundary::Closed);
    recorder.flush().unwrap();
    assert_eq!(
        journal.scalar::<i64>("SELECT count(*) FROM act_sessions WHERE session_kind = 'writing'"),
        1
    );
    let id = writing_id(&journal);
    assert_eq!(
        totals(&journal),
        vec![
            (id.clone(), FIRST_DAY.to_owned(), Some(500)),
            (id, SECOND_DAY.to_owned(), Some(500)),
        ]
    );
    assert_eq!(
        journal.scalar::<i64>(
            "SELECT COUNT(*) FROM act_session_day_scope_totals AS parts
             JOIN act_session_day_totals AS totals USING (session_id, day)
             WHERE parts.scope_kind = 'all' AND parts.active_ms = totals.active_ms",
        ),
        2
    );
}

#[test]
fn interrupted_session_keeps_unknown_totals_on_each_observed_offset_day() {
    // Nghiệm thu P-M29: lô chỉ có dòng đếm qua đổi độ lệch và bị ngắt.
    let mut journal = Journal::new();
    let start = LOCAL_MIDNIGHT + MINUTE_MS;
    {
        let mut recorder = journal.recorder();
        let doc = DocId::new();
        for (delta, offset) in [(0, OFFSET_MIN), (1_000, OFFSET_MIN - 60)] {
            recorder.record_edit(
                Observation {
                    tz_offset_min: offset,
                    ..at(start + delta)
                },
                Edit {
                    kind: TransactionKind::Paste,
                    ..typing(doc, Scope::All)
                },
            );
        }
        recorder.flush().unwrap();
    }
    drop(journal.vault.take());
    journal.vault = Some(Vault::open(&journal.path).unwrap());
    let _recovered = journal.recorder();

    assert_eq!(
        journal.scalar::<i64>("SELECT count(*) FROM act_sessions WHERE session_kind = 'writing'"),
        1
    );
    let id = writing_id(&journal);
    assert_eq!(
        totals(&journal),
        vec![
            (id.clone(), FIRST_DAY.to_owned(), None),
            (id, SECOND_DAY.to_owned(), None),
        ]
    );
    assert_eq!(
        journal.scalar::<i64>(
            "SELECT COUNT(*) FROM act_session_day_scope_totals
             WHERE scope_kind = 'all' AND active_ms IS NULL",
        ),
        2
    );
}

fn clock_change_totals(wall_delta: i64) {
    let start = LOCAL_MIDNIGHT + 10 * HOUR_MS;
    let journal = Journal::new();
    let mut recorder = journal.recorder();
    let doc = DocId::new();
    for (wall, elapsed) in [(0, 0), (1_000, 1_000), (wall_delta, 2_000)] {
        recorder.record_edit(
            Observation {
                monotonic_ms: elapsed,
                ..at(start + wall)
            },
            typing(doc, Scope::All),
        );
    }
    recorder.close(SessionBoundary::Closed);
    recorder.flush().unwrap();
    assert_eq!(journal.scalar::<i64>(
        "SELECT count(*) FROM act_sessions WHERE session_kind = 'writing' AND end_reason = 'clock_changed'",
    ), 1);
    let mut rows = totals(&journal);
    rows.sort_by_key(|row| row.2);
    assert_eq!(rows.len(), 2);
    assert_ne!(rows[0].0, rows[1].0);
    assert_eq!((rows[0].2, rows[1].2), (Some(0), Some(1_000)));
}
