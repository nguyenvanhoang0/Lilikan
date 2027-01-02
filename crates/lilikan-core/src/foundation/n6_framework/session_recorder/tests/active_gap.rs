//! Nghiệm thu P-G98: ngừng tay tới ba phút vẫn là đang viết, tác giả chỉnh được số phút.
use super::*;

const START: i64 = LOCAL_MIDNIGHT + 9 * HOUR_MS;

/// Gõ ở các mốc cho trước (ms từ `start`) trong cùng một bài rồi khép phiên.
fn typed_at(journal: &Journal, start: i64, marks: &[i64]) {
    let mut recorder = journal.recorder();
    let doc = DocId::new();
    for &mark in marks {
        recorder.record_edit(at(start + mark), typing(doc, Scope::Story(STORY)));
    }
    finish(&mut recorder);
}

const STORY: StoryId = StoryId(Uuid::from_u128(1));

fn finish(recorder: &mut SessionRecorder<'_>) {
    recorder.close(SessionBoundary::Closed);
    recorder.flush().unwrap();
}

fn measured(journal: &Journal) -> i64 {
    journal.scalar("SELECT COALESCE(SUM(measured_ms), 0) FROM act_spans")
}

// Ca 1: sửa bài kiểu đọc hai phút, sửa mười giây, trong hai giờ. Ghi gần đủ hai giờ chứ không chỉ lúc gõ.
#[test]
fn reading_for_two_minutes_between_edits_counts_as_writing() {
    let journal = Journal::new();
    let round = 2 * MINUTE_MS + 10_000;
    let marks: Vec<i64> = (0..55)
        .flat_map(|n| [n * round, n * round + 10_000])
        .collect();
    typed_at(&journal, START, &marks);
    assert_eq!(measured(&journal), 54 * round + 10_000);
}

// Ca 1: nghỉ bốn phút thì không tính phút nào của khoảng đó, hai bên vẫn tính.
#[test]
fn a_four_minute_break_is_left_out_entirely() {
    let journal = Journal::new();
    typed_at(
        &journal,
        START,
        &[0, 2 * MINUTE_MS, 6 * MINUTE_MS, 8 * MINUTE_MS],
    );
    assert_eq!(measured(&journal), 4 * MINUTE_MS);
}

// Ca 4: đúng ba phút thì tính; ba phút một giây thì không.
#[test]
fn exactly_three_minutes_counts_and_one_second_more_does_not() {
    for (gap, expected) in [
        (3 * MINUTE_MS, 3 * MINUTE_MS),
        (3 * MINUTE_MS + 1, 0),
        (3 * MINUTE_MS + 1_000, 0),
    ] {
        let journal = Journal::new();
        typed_at(&journal, START, &[0, gap]);
        assert_eq!(measured(&journal), expected, "{gap}");
    }
}

// Ca 5: nửa đêm nằm giữa khoảng đọc hai phút thì mỗi ngày nhận đúng phần của mình.
#[test]
fn a_reading_pause_over_midnight_is_split_between_the_days() {
    let journal = Journal::new();
    typed_at(
        &journal,
        LOCAL_MIDNIGHT + DAY_MS - 30_000,
        &[0, 2 * MINUTE_MS],
    );
    let days: Vec<i64> = ["2026-01-02", "2026-01-03"]
        .iter()
        .map(|day| {
            journal.scalar(&format!(
                "SELECT COALESCE(SUM(active_ms), 0) FROM act_session_day_totals WHERE day = '{day}'"
            ))
        })
        .collect();
    assert_eq!(days, [30_000, 90_000]);
}

// Ca 5 và Bất biến 2: máy ngủ, đổi đồng hồ, đổi múi giờ hay sang bài khác trong hai phút đó thì không tính.
// Hồi quy: mã cũ cũng bỏ các khoảng này.
#[test]
fn a_pause_cut_by_sleep_clock_or_another_doc_is_not_counted() {
    type Cut = fn(&mut SessionRecorder<'_>);
    let cuts: [(&str, Cut); 4] = [
        ("sleep", |r| r.close(SessionBoundary::Sleep)),
        ("clock", |r| r.close(SessionBoundary::ClockChanged)),
        ("doc", |r| r.observe_doc_change(at(START + MINUTE_MS))),
        ("time zone", |r| {
            r.tick(Observation {
                tz_offset_min: OFFSET_MIN - 60,
                ..at(START + MINUTE_MS)
            });
            r.tick(at(START + MINUTE_MS + 1));
        }),
    ];
    for (name, cut) in cuts {
        let journal = Journal::new();
        let mut recorder = journal.recorder();
        let doc = DocId::new();
        recorder.record_edit(at(START), typing(doc, Scope::Story(STORY)));
        cut(&mut recorder);
        recorder.record_edit(at(START + 2 * MINUTE_MS), typing(doc, Scope::Story(STORY)));
        finish(&mut recorder);
        assert_eq!(measured(&journal), 0, "{name}");
    }
}

fn with_gap(utc_ms: i64, minutes: i64) -> Observation {
    Observation {
        active_gap_ms: minutes * MINUTE_MS,
        ..at(utc_ms)
    }
}

// Ca 3, Bất biến 1, 3: đổi 3 sang 5 giữa buổi. Khoảng 4 phút trước lúc đổi vẫn không tính, khoảng 4 phút sau lúc đổi
// thì tính; phần đã đo còn nguyên và vẫn là một phiên.
#[test]
fn a_new_limit_applies_from_then_on_and_keeps_what_was_measured() {
    let journal = Journal::new();
    let mut recorder = journal.recorder();
    let doc = DocId::new();
    for (minute, limit) in [(0, 3), (2, 3), (6, 3), (7, 3), (11, 5)] {
        recorder.record_edit(
            with_gap(START + minute * MINUTE_MS, limit),
            typing(doc, Scope::Story(STORY)),
        );
        recorder.flush().unwrap();
    }
    finish(&mut recorder);
    assert_eq!(measured(&journal), (2 + 1 + 4) * MINUTE_MS);
    assert_eq!(
        journal.scalar::<i64>("SELECT COUNT(*) FROM act_sessions WHERE session_kind = 'writing'"),
        1
    );
}

// Hợp đồng: hồ sơ Wiki dùng chung ngưỡng với bản văn.
#[test]
fn a_wiki_profile_follows_the_same_limit() {
    for (limit, expected) in [(3, 0), (5, 4 * MINUTE_MS)] {
        let journal = Journal::new();
        let mut recorder = journal.recorder();
        let profile = DocId::new();
        for minute in [0, 4] {
            recorder.record_edit(
                with_gap(START + minute * MINUTE_MS, limit),
                Edit {
                    place: EditPlace::Wiki(Some(STORY)),
                    ..typing(profile, Scope::All)
                },
            );
        }
        finish(&mut recorder);
        assert_eq!(
            journal.scalar::<i64>("SELECT SUM(active_ms) FROM act_wiki_day_totals"),
            expected,
            "{limit}"
        );
    }
}
