//! Ca nghiệm thu P-C32 ở Sản lượng: hai cách đọc trên nhật ký do N6 ghi thật.

use super::super::{
    GoalScope, OutputAmounts, OutputDayStatus as Status, OutputQuery, OutputReport, OutputScope,
};
use super::goal_tests::{OTHER_STORY, STORY_SCOPE, VOLUME, seed_gap, seed_goal, seed_other_story};
use super::{
    Connection, DAY, DOC, DbFile, DocId, Edit, EditPlace, Journey, LIBRARY, MINUTE_MS, NEXT_DAY,
    START, STORY, Scope, SessionRecorder, TransactionKind, Uuid, Vault, finish_session,
    observation, open_vault,
};

const HOUR_MS: i64 = 60 * MINUTE_MS;
const DAY_MS: i64 = 24 * HOUR_MS;
/// 8 giờ sáng ngày `DAY`.
const MORNING: i64 = START - 15 * HOUR_MS - 50 * MINUTE_MS;
const LATER: i64 = START + 10 * DAY_MS;
const PROFILE_DOC: DocId = DocId(Uuid::from_u128(0x30));
const STORY_OUTPUT: OutputScope = OutputScope::Story(STORY);
const CHAPTER: EditPlace = EditPlace::Text(Scope::Story(STORY));
const PROFILE: EditPlace = EditPlace::Wiki(Some(STORY));
const SHARED: EditPlace = EditPlace::Wiki(None);

fn query(scope: OutputScope, include_wiki: bool) -> OutputQuery<'static> {
    OutputQuery {
        scope,
        include_wiki,
        from: DAY,
        to: NEXT_DAY,
        tz_offset_min: 420,
    }
}

fn read(vault: &Vault, scope: OutputScope, include_wiki: bool) -> OutputReport {
    Journey::new(vault, LIBRARY)
        .output_by_day(query(scope, include_wiki), LATER)
        .unwrap()
}

/// Số của ngày `DAY`: tiếng, phút, phiên.
fn story(vault: &Vault, scope: OutputScope) -> (Option<i64>, Option<f64>, Option<i64>) {
    let amounts = read(vault, scope, false).days[0].amounts;
    assert_eq!((amounts.wiki_words, amounts.wiki_minutes), (None, None));
    (amounts.words, amounts.minutes, amounts.sessions)
}

fn both(
    words: i64,
    minutes: Option<f64>,
    sessions: i64,
    wiki_words: i64,
    wiki_minutes: Option<f64>,
) -> OutputAmounts {
    OutputAmounts {
        words: Some(words),
        minutes,
        sessions: Some(sessions),
        wiki_words: Some(wiki_words),
        wiki_minutes,
        drafts_untimed: false,
    }
}

fn edit(place: EditPlace, kind: TransactionKind, added: u32) -> Edit {
    Edit {
        doc: match place {
            EditPlace::Text(_) => DOC,
            EditPlace::Wiki(_) => PROFILE_DOC,
        },
        place,
        version_id: None,
        kind,
        added,
        removed: 0,
    }
}

/// Gõ mỗi phút một lượt, hết `words` tiếng trong `minutes` phút.
fn write(
    recorder: &mut SessionRecorder<'_>,
    place: EditPlace,
    start: i64,
    minutes: i64,
    words: u32,
) {
    for minute in 0..=minutes {
        let added = if minute == 0 { words } else { 0 };
        recorder.record_edit(
            observation(start + minute * MINUTE_MS),
            edit(place, TransactionKind::Typing, added),
        );
    }
}

fn session(vault: &Vault, place: EditPlace, start: i64, minutes: i64, words: u32) {
    let mut recorder = SessionRecorder::open(vault).unwrap();
    write(&mut recorder, place, start, minutes, words);
    finish_session(&mut recorder);
}

#[test]
fn reads_the_story_alone_or_with_its_profiles() {
    // Ca 1: Chương 1.000 tiếng 40 phút, rồi hồ sơ 300 tiếng 15 phút. Mục tiêu viết vẫn thấy 1.000.
    let (_dir, vault) = open_vault();
    let mut recorder = SessionRecorder::open(&vault).unwrap();
    write(&mut recorder, CHAPTER, MORNING, 40, 1_000);
    write(&mut recorder, PROFILE, MORNING + 41 * MINUTE_MS, 15, 300);
    finish_session(&mut recorder);
    for scope in [STORY_OUTPUT, OutputScope::All] {
        assert_eq!(
            story(&vault, scope),
            (Some(1_000), Some(40.0), Some(1)),
            "{scope:?}"
        );
        let report = read(&vault, scope, true);
        let expected = both(1_300, Some(55.0), 1, 300, Some(15.0));
        assert_eq!(report.days[0].amounts, expected, "{scope:?}");
        assert_eq!(report.days[1].amounts, both(0, Some(0.0), 0, 0, Some(0.0)));
        assert_eq!(report.total, expected);
    }
    let journey = Journey::new(&vault, LIBRARY);
    for (measure, expected) in [("words", 1_000.0), ("minutes", 40.0), ("sessions", 1.0)] {
        for scope in [STORY_SCOPE, GoalScope::All] {
            let goal = seed_goal(&vault, measure, "day", scope);
            let progress = journey.read_goal_progress(goal, DAY, 420).unwrap();
            assert_eq!(progress.days[0].value, Some(expected), "{measure}");
        }
    }
}

#[test]
fn profile_only_day_has_no_writing_session() {
    // Ca 3.
    let (_dir, vault) = open_vault();
    session(&vault, PROFILE, MORNING, 15, 300);
    assert_eq!(story(&vault, STORY_OUTPUT), (Some(0), Some(0.0), Some(0)));
    assert_eq!(
        read(&vault, STORY_OUTPUT, true).total,
        both(300, Some(15.0), 0, 300, Some(15.0))
    );
    assert!(
        Journey::new(&vault, LIBRARY)
            .list_sessions(DAY, NEXT_DAY, OutputScope::All)
            .unwrap()
            .sessions
            .is_empty()
    );
}

#[test]
fn shared_profiles_count_for_the_library_only() {
    // Ca 4, và hồ sơ của Truyện khác không vào Truyện đang đọc.
    let (_dir, vault) = open_vault();
    seed_other_story(&vault);
    session(&vault, SHARED, MORNING, 10, 200);
    let other = EditPlace::Wiki(Some(OTHER_STORY));
    session(&vault, other, MORNING + HOUR_MS, 5, 50);
    assert_eq!(story(&vault, STORY_OUTPUT), (Some(0), Some(0.0), Some(0)));
    assert_eq!(
        read(&vault, STORY_OUTPUT, true).total,
        both(0, Some(0.0), 0, 0, Some(0.0))
    );
    assert_eq!(
        read(&vault, OutputScope::Story(OTHER_STORY), true).total,
        both(50, Some(5.0), 0, 50, Some(5.0))
    );
    assert_eq!(
        story(&vault, OutputScope::All),
        (Some(0), Some(0.0), Some(0))
    );
    assert_eq!(
        read(&vault, OutputScope::All, true).total,
        both(250, Some(15.0), 0, 250, Some(15.0))
    );
}

#[test]
fn only_typed_words_count_in_a_profile() {
    // Ca 5: dán 500 tiếng vào hồ sơ. Số dán vẫn nằm trong nhật ký với loại của nó.
    let (_dir, vault) = open_vault();
    let mut recorder = SessionRecorder::open(&vault).unwrap();
    for (second, kind, added) in [
        (0, TransactionKind::Typing, 7),
        (1, TransactionKind::Paste, 500),
        (2, TransactionKind::Import, 40),
        (3, TransactionKind::Undo, 30),
    ] {
        recorder.record_edit(
            observation(MORNING + second * 1_000),
            edit(PROFILE, kind, added),
        );
    }
    finish_session(&mut recorder);
    assert_eq!(
        read(&vault, STORY_OUTPUT, true).total,
        both(7, Some(0.0), 0, 7, Some(0.0))
    );
    let pasted: i64 = vault
        .read(DbFile::Journal, |conn| {
            Ok(conn.query_row(
                "SELECT added FROM act_wiki_counts WHERE txn_kind = 'paste'",
                [],
                |row| row.get(0),
            )?)
        })
        .unwrap();
    assert_eq!(pasted, 500);
}

#[test]
fn profile_time_splits_at_midnight() {
    // Ca 6.
    let (_dir, vault) = open_vault();
    session(&vault, PROFILE, START, 30, 90);
    let report = read(&vault, STORY_OUTPUT, true);
    let minutes: Vec<_> = report.days.iter().map(|day| day.amounts.minutes).collect();
    assert_eq!(minutes, [Some(10.0), Some(20.0)]);
    assert_eq!(report.total, both(90, Some(30.0), 0, 90, Some(30.0)));
}

#[test]
fn interrupted_profile_work_empties_minutes_only() {
    // Ca 8: chỉ cách đọc gồm Wiki mất phút, ở ngày đó và ở tổng. Truyện khác không bị ảnh hưởng.
    let (_dir, vault) = open_vault();
    seed_other_story(&vault);
    session(&vault, CHAPTER, MORNING, 40, 1_000);
    let mut recorder = SessionRecorder::open(&vault).unwrap();
    write(&mut recorder, PROFILE, MORNING + 2 * HOUR_MS, 15, 300);
    recorder.flush().unwrap();
    drop(recorder);
    session(&vault, PROFILE, START + 12 * HOUR_MS, 5, 10);

    assert_eq!(
        story(&vault, STORY_OUTPUT),
        (Some(1_000), Some(40.0), Some(1))
    );
    let report = read(&vault, STORY_OUTPUT, true);
    assert_eq!(report.days[0].amounts, both(1_300, None, 1, 300, None));
    assert_eq!(
        report.days[1].amounts,
        both(10, Some(5.0), 0, 10, Some(5.0))
    );
    assert_eq!(report.total, both(1_310, None, 1, 310, None));
    assert_eq!(
        read(&vault, OutputScope::Story(OTHER_STORY), true).total,
        both(0, Some(0.0), 0, 0, Some(0.0))
    );
}

#[test]
fn interrupted_chapter_keeps_the_profile_share_known() {
    // Ca 8, bên Truyện thiếu căn cứ: tổng trống, phần Wiki vẫn có số.
    let (_dir, vault) = open_vault();
    let mut recorder = SessionRecorder::open(&vault).unwrap();
    write(&mut recorder, CHAPTER, MORNING, 40, 1_000);
    recorder.flush().unwrap();
    drop(recorder);
    session(&vault, PROFILE, MORNING + 2 * HOUR_MS, 15, 300);
    assert_eq!(
        read(&vault, STORY_OUTPUT, true).total,
        both(1_300, None, 1, 300, Some(15.0))
    );
}

#[test]
fn an_open_profile_session_is_not_missing_data() {
    // Ca 14 và Bất biến 7: phiên viết 40 phút đã khép, đang viết ở hồ sơ. Tiếng có ngay, phút chờ khép.
    let (_dir, vault) = open_vault();
    session(&vault, CHAPTER, MORNING, 40, 1_000);
    let mut recorder = SessionRecorder::open(&vault).unwrap();
    write(&mut recorder, PROFILE, MORNING + HOUR_MS, 15, 300);
    recorder.flush().unwrap();
    assert_eq!(
        read(&vault, STORY_OUTPUT, true).total,
        both(1_300, Some(40.0), 1, 300, Some(0.0))
    );
    finish_session(&mut recorder);
    assert_eq!(
        read(&vault, STORY_OUTPUT, true).total,
        both(1_300, Some(55.0), 1, 300, Some(15.0))
    );
}

#[test]
fn moving_straight_to_a_profile_leaves_only_its_time_pending() {
    // Bất biến 7, 8, đổi theo P-G20: phiên viết chưa khép đã có phút; phút ở hồ sơ còn chờ khép, không trống.
    let (_dir, vault) = open_vault();
    let mut recorder = SessionRecorder::open(&vault).unwrap();
    write(&mut recorder, CHAPTER, MORNING, 40, 1_000);
    write(&mut recorder, PROFILE, MORNING + 41 * MINUTE_MS, 15, 300);
    recorder.flush().unwrap();
    assert_eq!(
        read(&vault, STORY_OUTPUT, true).total,
        both(1_300, Some(40.0), 1, 300, Some(0.0))
    );
}

#[test]
fn a_journal_from_before_this_table_reads_the_same_both_ways() {
    // Ca 10, hồi quy: gỡ migration để dựng lại nhật ký cũ, rồi mở kho để nâng cấp.
    let (dir, vault) = open_vault();
    session(&vault, CHAPTER, MORNING, 40, 1_000);
    drop(vault);
    let conn = Connection::open(dir.0.join("journal.sqlite3")).unwrap();
    conn.execute_batch(
        "DROP TABLE act_wiki_counts;
         DROP TABLE act_wiki_day_totals;
         DELETE FROM schema_migrations WHERE owner = 'nen' AND seq = 7;",
    )
    .unwrap();
    drop(conn);
    let vault = Vault::open(&dir.0).unwrap();
    for scope in [STORY_OUTPUT, OutputScope::All] {
        assert_eq!(story(&vault, scope), (Some(1_000), Some(40.0), Some(1)));
        assert_eq!(
            read(&vault, scope, true).total,
            both(1_000, Some(40.0), 1, 0, Some(0.0))
        );
    }
}

#[test]
fn volume_and_standalone_refuse_the_wiki_view() {
    // Ca 11.
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    for scope in [OutputScope::Volume(VOLUME), OutputScope::Standalone] {
        let error = journey
            .output_by_day(query(scope, true), LATER)
            .unwrap_err();
        assert_eq!(error.code, "input.invalid", "{scope:?}");
        assert_eq!(error.fields.unwrap()[0].field, "include_wiki");
        assert!(journey.output_by_day(query(scope, false), LATER).is_ok());
    }
}

#[test]
fn an_unrecorded_day_has_no_wiki_numbers() {
    // Ngày tắt ghi trọn vẫn là chưa đo ở cách đọc gồm Wiki, không phải 0.
    let (_dir, vault) = open_vault();
    session(&vault, PROFILE, MORNING, 15, 300);
    let next = START + 10 * MINUTE_MS;
    seed_gap(&vault, "story", STORY.0, next, Some(next + DAY_MS));
    let report = read(&vault, STORY_OUTPUT, true);
    assert_eq!(report.days[1].status, Status::Unmeasured);
    assert_eq!(report.days[1].amounts, OutputAmounts::default());
    assert_eq!(report.total, both(300, Some(15.0), 0, 300, Some(15.0)));
}

#[test]
fn words_in_a_profile_make_a_gap_day_partially_measured_only_in_the_wiki_view() {
    // Nghiệm thu P-E34 phần 2, 3: cùng một ngày có khoảng tắt, chỉ viết ở hồ sơ.
    let (_dir, vault) = open_vault();
    session(&vault, PROFILE, MORNING, 15, 300);
    let gap = MORNING - 60 * MINUTE_MS;
    seed_gap(&vault, "story", STORY.0, gap, Some(gap + 30 * MINUTE_MS));
    let first = |wiki| read(&vault, STORY_OUTPUT, wiki).days.remove(0);
    assert_eq!(first(false).status, Status::Unmeasured);
    assert_eq!(first(false).amounts, OutputAmounts::default());
    assert_eq!(first(true).status, Status::PartiallyMeasured);
    assert_eq!(
        first(true).amounts,
        both(300, Some(15.0), 0, 300, Some(15.0))
    );
}

#[test]
fn the_wiki_view_uses_a_fixed_number_of_queries() {
    // Nghiệm thu: số câu SQL không tăng theo số ngày. Phiên sử dụng mở từ 10 ngày trước vẫn được đọc,
    // vì phiên sử dụng không có giới hạn 4 giờ.
    use rusqlite::trace::TraceEventCodes;
    use std::cell::Cell;
    thread_local! {static COUNT: Cell<usize> = const { Cell::new(0) };}

    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let id = STORY.0.simple();
    vault
        .write(DbFile::Journal, |tx| {
            Ok(tx.execute_batch(&format!(
                "INSERT INTO act_sessions (session_id, session_kind, source_code, started_utc_ms,
                     ended_utc_ms, local_day, tz_offset_min, rule_version)
                 VALUES (X'{id}', 'usage', 'auto', 1, 2, '2025-12-22', 420, 1);
                 WITH RECURSIVE n(i) AS (SELECT 0 UNION ALL SELECT i + 1 FROM n WHERE i < 365)
                 INSERT INTO act_wiki_counts (session_id, batch_seq, item_no, day, txn_kind, added,
                     rule_version, story_id, doc_id)
                 SELECT X'{id}', i, 0, date('2026-01-01', i || ' days'), 'typing', 2, 1, X'{id}',
                     X'{id}' FROM n;
                 INSERT INTO act_wiki_day_totals
                 SELECT session_id, day, story_id, 60000 FROM act_wiki_counts;"
            ))?)
        })
        .unwrap();
    let measure = |scope, from, to| {
        vault
            .read(DbFile::Journal, |conn| {
                COUNT.set(0);
                conn.trace_v2(
                    TraceEventCodes::SQLITE_TRACE_STMT,
                    Some(|_| COUNT.set(COUNT.get() + 1)),
                );
                let query = OutputQuery {
                    from,
                    to,
                    ..query(scope, true)
                };
                let report = journey.read_output(conn, query, LATER + 30 * DAY_MS)?;
                conn.trace_v2(TraceEventCodes::empty(), None);
                Ok((COUNT.get(), report.total))
            })
            .unwrap()
    };
    for scope in [STORY_OUTPUT, OutputScope::All] {
        let (week_queries, week) = measure(scope, "2026-01-01", "2026-01-07");
        let (year_queries, year) = measure(scope, "2026-01-01", "2027-01-01");
        assert!(week_queries > 0);
        assert_eq!(week_queries, year_queries, "{scope:?}");
        assert_eq!(week, both(14, Some(7.0), 0, 14, Some(7.0)));
        assert_eq!(year, both(732, Some(366.0), 0, 732, Some(366.0)));
    }
}
