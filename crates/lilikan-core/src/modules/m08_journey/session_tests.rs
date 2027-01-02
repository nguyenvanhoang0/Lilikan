//! Ca nghiệm thu P-G20 ở lõi: phiên đang mở, từng bài trong phiên, bốn phạm vi, phiên gần nhất.

use std::{cell::Cell, time::Instant};

use rusqlite::trace::TraceEventCodes;

use super::super::{OutputScope, SessionDoc, SessionReport, WritingSession};
use super::goal_tests::{OTHER_STORY, STORY_SCOPE, VOLUME, progress, seed_goal, seed_other_story};
use super::output_tests::{OTHER_VOLUME, VOLUME_DOC, amounts, day, journal, seed_volume_docs};
use super::{
    DAY, DOC, DbFile, DocId, FIRST_CUTOFF, Journey, LIBRARY, MINUTE_MS, NEXT_DAY, START, STORY,
    Scope, SessionRecorder, SpanRetention, StoryId, Uuid, Vault, create_standalone, finish_session,
    fixture_session, listed, observation, open_vault, record_typing,
};
use crate::common::id::VolumeId;

const OTHER_DOC: DocId = DocId(Uuid::from_u128(0x21));
const IN_STORY: Scope = Scope::Story(STORY);
const DAY_MS: i64 = 24 * 60 * MINUTE_MS;

/// Gõ mỗi phút một lượt trong `minutes` phút, mỗi lượt `words` tiếng.
fn write(
    recorder: &mut SessionRecorder<'_>,
    doc: DocId,
    scope: Scope,
    from: i64,
    minutes: i64,
    words: u32,
) {
    let marks: Vec<_> = (0..=minutes)
        .map(|minute| (from + minute * MINUTE_MS, words))
        .collect();
    record_typing(recorder, doc, scope, None, &marks);
}

fn doc(doc_id: DocId, story: StoryId, words: i64, active_ms: Option<i64>) -> SessionDoc {
    SessionDoc {
        doc_id,
        story_id: Some(story),
        words,
        active_ms,
    }
}

fn only(journey: &Journey<'_>, scope: OutputScope) -> WritingSession {
    let mut sessions = listed(journey, DAY, scope);
    assert_eq!(sessions.len(), 1, "{scope:?}");
    sessions.remove(0)
}

// Nghiệm thu P-G20, ca 1, 3, bất biến 1, 2, 3: phiên bắt đầu 23:50 đọc được khi còn mở, chia hai ngày
// như lúc đã khép; đọc không khép phiên. Mục tiêu theo phút cùng số với Sản lượng từ lúc phiên còn mở (P-G98,
// ca 9b); mục tiêu theo phiên vẫn đợi phiên khép.
#[test]
fn an_open_session_reads_the_same_once_it_is_closed() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let goals =
        ["minutes", "sessions"].map(|measure| seed_goal(&vault, measure, "day", STORY_SCOPE));
    let goal_values = || goals.map(|goal| progress(&journey, goal, DAY).days[0].value);
    let mut recorder = SessionRecorder::open(&vault).unwrap();
    write(&mut recorder, DOC, IN_STORY, 0, 25, 2);
    recorder.flush().unwrap();

    let numbers = || {
        [OutputScope::Story(STORY), OutputScope::All].map(|scope| {
            (
                day(&journey, scope, DAY).amounts,
                day(&journey, scope, NEXT_DAY).amounts,
            )
        })
    };
    let split = (amounts(20, 10.0, 1), amounts(32, 15.0, 0));
    assert_eq!(numbers(), [split, split]);
    let open = only(&journey, OutputScope::Story(STORY));
    assert!(open.open && !open.end_estimated);
    assert_eq!(open.ended_utc_ms, None);
    assert_eq!(open.active_ms, Some(25 * MINUTE_MS));
    assert_eq!(goal_values(), [Some(10.0), Some(0.0)]);

    finish_session(&mut recorder);
    assert_eq!(numbers(), [split, split]);
    let closed = only(&journey, OutputScope::Story(STORY));
    assert_eq!(
        closed,
        WritingSession {
            open: false,
            ended_utc_ms: Some(START + 25 * MINUTE_MS),
            ..open
        }
    );
    assert_eq!(goal_values(), [Some(10.0), Some(1.0)]);
}

// Nghiệm thu P-G20, ca 2: phần bộ ghi còn giữ chưa ghi xuống kho thì chưa thấy, ghi xong mới thấy.
#[test]
fn an_open_session_shows_only_what_is_already_stored() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let mut recorder = SessionRecorder::open(&vault).unwrap();
    write(&mut recorder, DOC, IN_STORY, 0, 2, 5);
    recorder.flush().unwrap();
    write(&mut recorder, DOC, IN_STORY, 3 * MINUTE_MS, 1, 5);
    let read = || {
        let session = only(&journey, OutputScope::All);
        (session.docs[0].words, session.active_ms)
    };
    assert_eq!(read(), (15, Some(2 * MINUTE_MS)));
    recorder.flush().unwrap();
    assert_eq!(read(), (25, Some(4 * MINUTE_MS)));
}

// Nghiệm thu P-G20, ca 4: phiên gần nhất ở hai phía theo phạm vi; phiên trong kỳ không tính.
#[test]
fn nearest_days_follow_the_scope() {
    let (_dir, vault) = open_vault();
    seed_other_story(&vault);
    let journey = Journey::new(&vault, LIBRARY);
    let draft = create_standalone(&vault, "Bản thảo");
    let nearest = |scope| {
        let SessionReport {
            sessions,
            nearest_before_day,
            nearest_after_day,
        } = journey
            .list_sessions("2026-12-20", "2026-12-26", scope)
            .unwrap();
        assert!(sessions.is_empty(), "{scope:?}");
        (nearest_before_day, nearest_after_day)
    };
    assert_eq!(nearest(OutputScope::All), (None, None));

    for (days, doc, scope) in [
        (0, DOC, IN_STORY),
        (1, draft, Scope::Standalone(draft)),
        (12, OTHER_DOC, Scope::Story(OTHER_STORY)),
        (14, DOC, IN_STORY),
    ] {
        let mut recorder = SessionRecorder::open(&vault).unwrap();
        record_typing(&mut recorder, doc, scope, None, &[(days * DAY_MS, 1)]);
        finish_session(&mut recorder);
    }
    let days = |before: Option<&str>, after: Option<&str>| {
        (before.map(str::to_owned), after.map(str::to_owned))
    };
    for (scope, expected) in [
        (OutputScope::All, days(Some(NEXT_DAY), Some("2026-12-28"))),
        (
            OutputScope::Story(STORY),
            days(Some(DAY), Some("2026-12-30")),
        ),
        (
            OutputScope::Story(OTHER_STORY),
            days(None, Some("2026-12-28")),
        ),
        (OutputScope::Standalone, days(Some(NEXT_DAY), None)),
        (OutputScope::Volume(VOLUME), days(None, None)),
    ] {
        assert_eq!(nearest(scope), expected, "{scope:?}");
    }
}

// Nghiệm thu P-G20, ca 5: 30 giây ở bài A rồi 98 phút ở bài B. Dọn quãng, kể cả mới dọn một nửa, thì chỉ
// còn tiếng và xếp theo tiếng; tổng của phiên giữ nguyên.
#[test]
fn docs_are_ordered_by_time_and_then_by_words() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let mut recorder = SessionRecorder::open(&vault).unwrap();
    record_typing(
        &mut recorder,
        DOC,
        IN_STORY,
        None,
        &[(0, 400), (30_000, 100)],
    );
    write(&mut recorder, OTHER_DOC, IN_STORY, MINUTE_MS, 98, 1);
    finish_session(&mut recorder);

    let session = only(&journey, OutputScope::Story(STORY));
    assert_eq!(session.doc_id, Some(DOC));
    let by_time = [
        doc(OTHER_DOC, STORY, 99, Some(98 * MINUTE_MS)),
        doc(DOC, STORY, 500, Some(30_000)),
    ];
    assert_eq!(session.docs, by_time);

    let by_words = [doc(DOC, STORY, 500, None), doc(OTHER_DOC, STORY, 99, None)];
    for now in [FIRST_CUTOFF, FIRST_CUTOFF + DAY_MS] {
        recorder
            .prune_spans(observation(now), SpanRetention::ThreeMonths)
            .unwrap();
        let pruned = only(&journey, OutputScope::Story(STORY));
        assert_eq!(pruned.docs, by_words);
        assert_eq!(pruned.active_ms, Some(98 * MINUTE_MS + 30_000));
    }
}

// Nghiệm thu P-G20, ca 5: bản thảo độc lập được xếp vào Truyện giữa phiên giữ cả hai nơi lúc viết.
#[test]
fn a_doc_moved_mid_session_keeps_both_places() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let draft = create_standalone(&vault, "Bản thảo");
    let mut recorder = SessionRecorder::open(&vault).unwrap();
    write(&mut recorder, draft, Scope::Standalone(draft), 0, 2, 1);
    write(&mut recorder, draft, IN_STORY, 3 * MINUTE_MS, 5, 1);
    finish_session(&mut recorder);

    let alone = SessionDoc {
        story_id: None,
        ..doc(draft, STORY, 3, Some(2 * MINUTE_MS))
    };
    let session = only(&journey, OutputScope::Standalone);
    assert_eq!(
        session.docs,
        [doc(draft, STORY, 6, Some(5 * MINUTE_MS)), alone]
    );
    assert_eq!(session.targets.len(), 1);
    assert_eq!(session.active_ms, Some(2 * MINUTE_MS));
}

// Nghiệm thu P-G20, ca 6, 6b: 5 phút ở Truyện A, 90 phút ở Truyện B, 3 phút ở bản thảo độc lập. Phiên có ở
// mọi phạm vi đã sửa, phút là phút trong phạm vi, lúc còn mở cũng như đã khép.
#[test]
fn every_edited_scope_lists_the_session_with_its_own_minutes() {
    let (_dir, vault) = open_vault();
    seed_other_story(&vault);
    let journey = Journey::new(&vault, LIBRARY);
    let (volume_draft, _) = seed_volume_docs(&vault);
    let draft = create_standalone(&vault, "Bản thảo");
    let mut recorder = SessionRecorder::open(&vault).unwrap();
    let minute = |n: i64| n * MINUTE_MS;
    write(&mut recorder, DOC, IN_STORY, 0, 2, 1);
    write(&mut recorder, VOLUME_DOC, IN_STORY, minute(4), 2, 1);
    write(&mut recorder, volume_draft, IN_STORY, minute(8), 1, 1);
    let other = Scope::Story(OTHER_STORY);
    write(&mut recorder, OTHER_DOC, other, minute(10), 90, 1);
    write(
        &mut recorder,
        draft,
        Scope::Standalone(draft),
        minute(102),
        3,
        1,
    );
    recorder.flush().unwrap();

    let expected = [
        (OutputScope::All, 98),
        (OutputScope::Story(STORY), 5),
        (OutputScope::Story(OTHER_STORY), 90),
        (OutputScope::Volume(VOLUME), 3),
        (OutputScope::Standalone, 3),
    ];
    let check = |open: bool| {
        for (scope, minutes) in expected {
            let session = only(&journey, scope);
            assert_eq!(session.open, open);
            assert_eq!(session.active_ms, Some(minute(minutes)), "{scope:?}");
            assert_eq!(session.total_active_ms, Some(minute(98)));
            assert_eq!(session.docs.len(), 5);
            // Cùng số phút với Sản lượng của phạm vi đó; Quyển không có phút ở Sản lượng.
            if !matches!(scope, OutputScope::Volume(_)) {
                let days = [DAY, NEXT_DAY].map(|on| day(&journey, scope, on).amounts.minutes);
                assert_eq!(days[0].unwrap() + days[1].unwrap(), minutes as f64);
            }
        }
        for scope in [
            OutputScope::Volume(OTHER_VOLUME),
            OutputScope::Story(StoryId(Uuid::nil())),
        ] {
            assert!(listed(&journey, DAY, scope).is_empty(), "{scope:?}");
        }
    };
    check(true);
    finish_session(&mut recorder);
    check(false);

    // Hết hạn giữ quãng: Truyện còn phút vì N6 giữ tổng theo phạm vi, Quyển thì không.
    recorder
        .prune_spans(
            observation(FIRST_CUTOFF + DAY_MS),
            SpanRetention::ThreeMonths,
        )
        .unwrap();
    for (scope, minutes) in expected {
        let session = only(&journey, scope);
        let kept = !matches!(scope, OutputScope::Volume(_));
        assert_eq!(
            session.active_ms,
            kept.then(|| minute(minutes)),
            "{scope:?}"
        );
        assert_eq!(session.total_active_ms, Some(minute(98)));
    }
    let missing = OutputScope::Volume(VolumeId(Uuid::nil()));
    let error = journey.list_sessions(DAY, DAY, missing).unwrap_err();
    assert_eq!(error.code, "notfound.object");
}

// Nghiệm thu P-G20, ca 7: app sập thì lần mở sau khép ước tính, còn tiếng, không còn phút ở đâu cả.
#[test]
fn a_crashed_session_keeps_its_words_without_minutes() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let mut recorder = SessionRecorder::open(&vault).unwrap();
    write(&mut recorder, DOC, IN_STORY, 0, 5, 1);
    write(&mut recorder, OTHER_DOC, IN_STORY, 6 * MINUTE_MS, 1, 10);
    recorder.flush().unwrap();
    assert_eq!(only(&journey, OutputScope::All).docs[0].doc_id, DOC);
    drop(recorder);
    drop(SessionRecorder::open(&vault).unwrap());

    for scope in [OutputScope::All, OutputScope::Story(STORY)] {
        let session = only(&journey, scope);
        assert!(!session.open && session.end_estimated);
        assert_eq!(session.ended_utc_ms, Some(START + 7 * MINUTE_MS));
        assert_eq!((session.active_ms, session.total_active_ms), (None, None));
        assert_eq!(
            session.docs,
            [doc(OTHER_DOC, STORY, 20, None), doc(DOC, STORY, 6, None)]
        );
    }
    assert_eq!(
        day(&journey, OutputScope::All, DAY).amounts,
        amounts(26, None, 1)
    );
}

// P-G20, ca 7: kho chỉ đọc không có bộ ghi để khép phiên bị ngắt, nên không gọi nó là đang viết.
#[test]
fn a_read_only_vault_has_no_open_session() {
    let (dir, vault) = open_vault();
    fixture_session(&vault, "writing", START, None);
    assert!(only(&Journey::new(&vault, LIBRARY), OutputScope::All).open);
    vault
        .write(DbFile::Workspace, |tx| {
            // Kho cần khả năng ghi mà bản app này không biết thì mở chỉ đọc.
            tx.execute(
                "INSERT INTO vault_capabilities (capability_key, owner_part, format_version,
                     need_to_write, first_app_version, added_utc_ms)
                 VALUES ('test.unknown', 'test', 1, 1, '9.0.0', 1)",
                [],
            )?;
            Ok(())
        })
        .unwrap();
    drop(vault);
    let vault = Vault::open(&dir.0).unwrap();
    assert!(vault.is_read_only());
    let journey = Journey::new(&vault, LIBRARY);
    assert!(listed(&journey, DAY, OutputScope::All).is_empty());
}

thread_local! {static QUERIES: Cell<usize> = const { Cell::new(0) };}

// Nghiệm thu P-G20, ca 8: nhật ký ba năm, ngày nào cũng viết 98 phút, mỗi 5 giây một lô; 30 ngày đầu viết
// Quyển nay đã xong. Số câu SQL không theo số phiên. Kỳ có phiên dưới 100 ms; Quyển không có phiên trong kỳ
// phải dò xa hơn, dưới 400 ms (Quyết định TL 31/12). Ngưỡng chỉ xét ở bản phát hành, nên bản gỡ lỗi dùng ít
// lô hơn. Đo: cargo test --release -p lilikan-core three_years_of_sessions -- --nocapture
#[test]
fn three_years_of_sessions_use_a_fixed_number_of_queries() {
    let batches = if cfg!(debug_assertions) { 20 } else { 1_176 };
    let (_dir, vault) = open_vault();
    seed_other_story(&vault);
    let journey = Journey::new(&vault, LIBRARY);
    let (own_draft, idle_draft) = seed_volume_docs(&vault);
    let hex = |id: Uuid| format!("X'{}'", id.simple());
    let (story, doc, written_first) = (hex(STORY.0), hex(own_draft.0), hex(idle_draft.0));
    journal(
        &vault,
        &format!(
            "CREATE TEMP TABLE seeds AS
             WITH RECURSIVE n(i) AS (SELECT 0 UNION ALL SELECT i + 1 FROM n WHERE i < 1094)
             SELECT i, randomblob(16) AS id, date('2024-01-01', i || ' days') AS day,
                    unixepoch(date('2024-01-01', i || ' days')) * 1000 AS start,
                    iif(i < 30, {written_first}, {doc}) AS doc FROM n;
             INSERT INTO act_sessions (session_id, session_kind, source_code, started_utc_ms,
                 ended_utc_ms, local_day, tz_offset_min, rule_version, scope_id, doc_id)
             SELECT id, 'writing', 'auto', start, start + 5880000, day, 0, 1, {story}, doc FROM seeds;
             INSERT INTO act_session_day_totals SELECT id, day, 5880000 FROM seeds;
             INSERT INTO act_session_day_scope_totals
             SELECT id, day, 'story', {story}, 5880000 FROM seeds;
             INSERT INTO act_daily_totals (day, scope_kind, scope_id, words_added, rule_version)
             SELECT day, 'story', {story}, 1, 1 FROM seeds;
             WITH RECURSIVE part(n) AS (SELECT 0 UNION ALL SELECT n + 1 FROM part WHERE n < 19)
             INSERT INTO act_spans SELECT id, n, start + n * 294000, start + (n + 1) * 294000, 294000,
                 0, 'editor', 'writing', {story}, doc FROM seeds CROSS JOIN part;
             WITH RECURSIVE batch(n) AS (SELECT 0 UNION ALL SELECT n + 1 FROM batch WHERE n < {batches} - 1)
             INSERT INTO act_counts (session_id, batch_seq, item_no, day, txn_kind, added,
                 rule_version, doc_id, scope_kind, scope_id)
             SELECT id, n, 0, day, 'typing', 1, 1, doc, 'story', {story}
             FROM seeds CROSS JOIN batch;
             DROP TABLE seeds;"
        ),
    );
    let measure = |scope, from: &str, to: &str| {
        let docs = journey.output_place(scope).unwrap().docs;
        vault
            .read(DbFile::Journal, |conn| {
                QUERIES.set(0);
                conn.trace_v2(
                    TraceEventCodes::SQLITE_TRACE_STMT,
                    Some(|_| QUERIES.set(QUERIES.get() + 1)),
                );
                let clock = Instant::now();
                let report = journey.read_sessions(conn, (from, to), scope, &docs)?;
                let elapsed = clock.elapsed();
                conn.trace_v2(TraceEventCodes::empty(), None);
                Ok((QUERIES.get(), elapsed, report))
            })
            .unwrap()
    };
    assert_eq!(
        journey
            .output_place(OutputScope::Volume(OTHER_VOLUME))
            .unwrap()
            .docs,
        [idle_draft.0]
    );
    let check = |scope, (from, week_to, month_to): (&str, &str, &str), listed, nearest| {
        let (week_queries, week_time, week) = measure(scope, from, week_to);
        let (month_queries, _, month) = measure(scope, from, month_to);
        let label = format!("{scope:?} from {from}");
        assert_eq!(
            [week.sessions.len(), month.sessions.len()],
            listed,
            "{label}"
        );
        let written = listed != [0, 0];
        let limit = match scope {
            OutputScope::Volume(_) if !written => 400,
            _ => 100,
        };
        eprintln!("{label}: {week_time:?}");
        if !cfg!(debug_assertions) {
            assert!(week_time.as_millis() < limit, "{label} took {week_time:?}");
        }
        let found = [&week.nearest_before_day, &week.nearest_after_day].map(Option::as_deref);
        assert_eq!(found, nearest, "{label}");
        if written {
            assert_eq!(week_queries, month_queries, "{label}");
            assert_eq!(week.sessions[0].active_ms, Some(5_880_000));
            assert_eq!(week.sessions[0].docs[0].words, batches);
        }
    };
    let recent = ("2025-06-01", "2025-06-07", "2025-06-30");
    let finished = OutputScope::Volume(OTHER_VOLUME);
    let nowhere = [None, None];
    for (scope, period, listed, nearest) in [
        // Quyển đã viết xong: xem lại tuần cuối đang viết, tuần kế, và rất lâu sau.
        (
            finished,
            ("2024-01-24", "2024-01-30", "2024-02-22"),
            [7, 7],
            nowhere,
        ),
        (
            finished,
            ("2024-01-31", "2024-02-06", "2024-02-29"),
            [0, 0],
            [Some("2024-01-30"), None],
        ),
        (finished, recent, [0, 0], [Some("2024-01-30"), None]),
        (OutputScope::All, recent, [7, 30], nowhere),
        (OutputScope::Story(STORY), recent, [7, 30], nowhere),
        (OutputScope::Volume(VOLUME), recent, [7, 30], nowhere),
        (OutputScope::Story(OTHER_STORY), recent, [0, 0], nowhere),
        (OutputScope::Standalone, recent, [0, 0], nowhere),
        // Quyển đang viết, xem lại lúc chưa bắt đầu.
        (
            OutputScope::Volume(VOLUME),
            ("2024-01-01", "2024-01-07", "2024-01-30"),
            [0, 0],
            [None, Some("2024-01-31")],
        ),
    ] {
        check(scope, period, listed, nearest);
    }

    // Cùng nhật ký, Quyển có bài mà chưa viết bao giờ.
    journal(
        &vault,
        &["act_sessions", "act_spans", "act_counts"]
            .map(|table| {
                format!("UPDATE {table} SET doc_id = {doc} WHERE doc_id = {written_first};")
            })
            .concat(),
    );
    check(finished, recent, [0, 0], nowhere);
}

// Nghiệm thu P-F49, ca 9: ghi chú mới nhất theo giờ tạo rồi số, ở mọi phiên có sửa bài kể cả phiên đang mở và
// phiên bắt đầu ở bài khác; phiên không sửa bài thì không tính.
#[test]
fn the_latest_note_belongs_to_a_session_that_edited_the_doc() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    assert_eq!(journey.latest_session_note(OTHER_DOC).unwrap(), None);

    let old = fixture_session(&vault, "writing", START - DAY_MS, Some(START - DAY_MS + 1));
    let mut recorder = SessionRecorder::open(&vault).unwrap();
    write(&mut recorder, DOC, IN_STORY, 0, 2, 1);
    write(&mut recorder, OTHER_DOC, IN_STORY, 3 * MINUTE_MS, 2, 1);
    recorder.flush().unwrap();
    let open = listed(&journey, DAY, OutputScope::All)
        .into_iter()
        .find(|session| session.open)
        .unwrap()
        .session_id;

    let latest = |doc| {
        journey
            .latest_session_note(doc)
            .unwrap()
            .map(|found| (found.session_id, found.note.note_no, found.note.body))
    };
    // Phiên cũ chỉ có bài lúc bắt đầu, không có dòng đếm.
    journey.add_session_note(old, "older", START).unwrap();
    assert_eq!(latest(DOC), Some((old, 1, "older".into())));
    assert_eq!(latest(OTHER_DOC), None);

    journey.add_session_note(open, "first", START + 5).unwrap();
    journey.add_session_note(open, "second", START + 5).unwrap();
    for doc in [DOC, OTHER_DOC] {
        assert_eq!(latest(doc), Some((open, 2, "second".into())));
    }
    // Giờ tạo đứng trước số thứ tự: ghi chú được Hoàn tác mang giờ cũ nên không nhảy lên đầu.
    journey
        .add_session_note(open, "restored", START + 1)
        .unwrap();
    assert_eq!(latest(DOC), Some((open, 2, "second".into())));
    let found = journey.latest_session_note(DOC).unwrap().unwrap();
    assert_eq!(
        (found.local_day.as_str(), found.note.created_utc_ms),
        (DAY, START + 5)
    );
}

// Nghiệm thu P-G98, ca 9c: quãng chi tiết hết hạn giữ thì phút của bản thảo độc lập vẫn còn, vì tổng theo từng bài của
// phiên không bị dọn. Hồi quy: xanh trên mã cũ.
#[test]
fn draft_minutes_stay_after_the_detail_is_pruned() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let [first, second] = ["Nháp một", "Nháp hai"].map(|title| create_standalone(&vault, title));
    let mut recorder = SessionRecorder::open(&vault).unwrap();
    write(&mut recorder, first, Scope::Standalone(first), 0, 3, 1);
    let later = 4 * MINUTE_MS;
    write(
        &mut recorder,
        second,
        Scope::Standalone(second),
        later,
        2,
        1,
    );
    finish_session(&mut recorder);
    let read = || {
        [OutputScope::Standalone, OutputScope::All]
            .map(|scope| day(&journey, scope, DAY).amounts.minutes)
    };
    assert_eq!(read(), [Some(5.0), Some(5.0)]);
    recorder
        .prune_spans(observation(FIRST_CUTOFF), SpanRetention::ThreeMonths)
        .unwrap();
    let (spans, kept) = vault
        .read(DbFile::Journal, |conn| {
            let count = |sql| conn.query_row(sql, [], |row| row.get::<_, i64>(0));
            Ok((
                count("SELECT COUNT(*) FROM act_spans")?,
                count(
                    "SELECT COUNT(*) FROM act_session_day_scope_totals
                     WHERE scope_kind = 'standalone' AND active_ms > 0",
                )?,
            ))
        })
        .unwrap();
    assert_eq!((spans, kept), (0, 2));
    assert_eq!(read(), [Some(5.0), Some(5.0)]);
}
