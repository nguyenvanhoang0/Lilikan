//! Ca nghiệm thu P-C44 phần 2: chữ gõ lúc còn là bản thảo độc lập tính cho Truyện đang giữ bản thảo đó.

use std::{cell::Cell, fs, time::Instant};

use rusqlite::trace::TraceEventCodes;

use super::super::{OutputAmounts, OutputDayStatus, OutputQuery, OutputScope, SessionDoc};
use super::goal_tests::{OTHER_STORY, STORY_SCOPE, VOLUME, seed_goal, seed_other_story};
use super::output_tests::{amounts, day, journal, read};
use super::{
    DAY, DOC, DbFile, DocId, FIRST_CUTOFF, Journey, LIBRARY, LIBRARY_CONTEXT, MINUTE_MS, NEXT_DAY,
    START, STORY, Scope, SessionRecorder, SpanRetention, TempDir, Uuid, Vault, create_standalone,
    finish_session, listed, observation, open_vault, params, record_typing,
};
use crate::{
    common::{
        clock::SystemClock,
        id::{ChapterId, ContextId, OpId, VolumeId},
    },
    foundation::{
        n1_vault::rebuild::carry_journal,
        n2_library::{
            DraftMove, LibDraftToChapterReq, LibDraftsMoveReq, LibDraftsMoveUndoReq, LifecycleReq,
            archive_chapter, lib_draft_to_chapter, lib_drafts_move, lib_drafts_move_undo,
        },
        n3_editor::Editor,
    },
};

const DAY_MS: i64 = 24 * 60 * MINUTE_MS;
const IN_STORY: OutputScope = OutputScope::Story(STORY);
const IN_VOLUME: OutputScope = OutputScope::Volume(VOLUME);
const STORY_CONTEXT: ContextId = ContextId(Uuid::from_u128(0x11));

/// Một phiên gõ mỗi phút một lượt, bắt đầu 22:00 ngày thứ `days` kể từ `DAY`.
fn write_evening(vault: &Vault, parts: &[(DocId, Scope, i64, u32)], days: i64) {
    let mut recorder = SessionRecorder::open(vault).unwrap();
    let mut from = days * DAY_MS - 110 * MINUTE_MS;
    for &(doc, scope, minutes, words) in parts {
        let marks: Vec<_> = (0..=minutes)
            .map(|minute| {
                (
                    from + minute * MINUTE_MS,
                    if minute == 0 { words } else { 0 },
                )
            })
            .collect();
        record_typing(&mut recorder, doc, scope, None, &marks);
        from += (minutes + 2) * MINUTE_MS;
    }
    finish_session(&mut recorder);
}

/// Ba tối ở cùng một nháp: 670 tiếng, 10 phút mỗi tối.
fn three_evenings(vault: &Vault) -> DocId {
    let draft = create_standalone(vault, "Nháp");
    for days in 0..3 {
        write_evening(vault, &[(draft, Scope::Standalone(draft), 10, 670)], days);
    }
    draft
}

fn move_to_volume(vault: &Vault, draft: DocId) -> OpId {
    move_to_story(vault, draft, Some(VOLUME))
}

fn move_to_story(vault: &Vault, draft: DocId, volume_id: Option<VolumeId>) -> OpId {
    let op_id = OpId::new();
    lib_drafts_move(
        &Editor::new(vault.clone()),
        LibDraftsMoveReq {
            op_id,
            from_context_id: LIBRARY_CONTEXT,
            story_id: STORY,
            volume_id,
            moves: vec![DraftMove {
                doc_id: draft,
                before_doc_id: None,
            }],
        },
        1,
        &[],
    )
    .unwrap();
    op_id
}

fn move_back(vault: &Vault, move_op_id: OpId) {
    lib_drafts_move_undo(
        &Editor::new(vault.clone()),
        LibDraftsMoveUndoReq {
            op_id: OpId::new(),
            move_op_id,
        },
        2,
        &[],
    )
    .unwrap();
}

fn prune(vault: &Vault, now: i64) {
    SessionRecorder::open(vault)
        .unwrap()
        .prune_spans(observation(now), SpanRetention::ThreeMonths)
        .unwrap();
}

/// Tổng ba ngày của từng phạm vi: Truyện, Quyển, Bản thảo độc lập, Tất cả.
fn totals(vault: &Vault) -> [OutputAmounts; 4] {
    let journey = Journey::new(vault, LIBRARY);
    [
        IN_STORY,
        IN_VOLUME,
        OutputScope::Standalone,
        OutputScope::All,
    ]
    .map(|scope| read(&journey, scope, DAY, "2026-12-18").total)
}

// Ca 1, 3, 8, Bất biến 1, 2: viết ba tối ở nháp rồi đưa vào Quyển 1 thì tiếng, phút, phiên sang Truyện và
// rời «Bản thảo độc lập», «Tất cả» không đổi; hoàn tác thì về như trước.
#[test]
fn a_moved_draft_takes_its_words_and_minutes_to_the_story() {
    let (_dir, vault) = open_vault();
    let draft = three_evenings(&vault);
    let none = amounts(0, 0.0, 0);
    let all = amounts(2_010, 30.0, 3);
    let before = [none, amounts(0, None, 0), all, all];
    assert_eq!(totals(&vault), before);

    let moved = move_to_volume(&vault, draft);
    assert_eq!(totals(&vault), [all, amounts(2_010, None, 3), none, all]);

    move_back(&vault, moved);
    assert_eq!(totals(&vault), before);

    // Đưa vào Truyện mà chưa chọn Quyển cũng vậy.
    move_to_story(&vault, draft, None);
    assert_eq!(totals(&vault), [all, amounts(0, None, 0), none, all]);
}

// Ca 2: viết tiếp 500 tiếng sau khi đưa vào, không lượt nào tính hai lần. Phiên đang mở cũng vậy.
#[test]
fn writing_on_after_the_move_adds_up() {
    let (_dir, vault) = open_vault();
    let draft = three_evenings(&vault);
    move_to_volume(&vault, draft);
    write_evening(&vault, &[(draft, Scope::Story(STORY), 5, 500)], 2);
    let all = amounts(2_510, 35.0, 4);
    assert_eq!(
        totals(&vault),
        [all, amounts(2_510, None, 4), amounts(0, 0.0, 0), all]
    );
}

// Ca 8 lúc phiên viết nháp còn mở: số của nó cũng theo nháp.
#[test]
fn an_open_session_follows_the_moved_draft() {
    let (_dir, vault) = open_vault();
    let draft = create_standalone(&vault, "Nháp");
    let mut recorder = SessionRecorder::open(&vault).unwrap();
    record_typing(
        &mut recorder,
        draft,
        Scope::Standalone(draft),
        None,
        &[(0, 3), (MINUTE_MS, 4)],
    );
    recorder.flush().unwrap();
    move_to_volume(&vault, draft);
    let journey = Journey::new(&vault, LIBRARY);
    assert_eq!(day(&journey, IN_STORY, DAY).amounts, amounts(7, 1.0, 1));
    assert_eq!(
        day(&journey, OutputScope::Standalone, DAY).amounts,
        amounts(0, 0.0, 0)
    );
    let session = listed(&journey, DAY, IN_STORY).remove(0);
    assert!(session.open);
    assert_eq!(session.active_ms, Some(MINUTE_MS));
}

// Ca 4, 8c, Bất biến 3: phiên chỉ viết ở nháp có trong danh sách của Truyện dù Truyện chưa có ngày nào, ghi nơi
// viết lúc đó là bản thảo độc lập, và rời danh sách của «Bản thảo độc lập».
#[test]
fn the_story_lists_sessions_written_in_the_moved_draft() {
    let (_dir, vault) = open_vault();
    let draft = three_evenings(&vault);
    let other = create_standalone(&vault, "Nháp khác");
    write_evening(
        &vault,
        &[
            (other, Scope::Standalone(other), 3, 30),
            (draft, Scope::Standalone(draft), 4, 40),
        ],
        1,
    );
    let journey = Journey::new(&vault, LIBRARY);
    let count = |scope| [DAY, NEXT_DAY].map(|on| listed(&journey, on, scope).len());
    assert_eq!(count(IN_STORY), [0, 0]);
    assert_eq!(count(OutputScope::Standalone), [1, 2]);

    move_to_volume(&vault, draft);
    assert_eq!(count(IN_STORY), [1, 2]);
    assert_eq!(count(IN_VOLUME), [1, 2]);
    assert_eq!(count(OutputScope::Standalone), [0, 1]);
    let session = listed(&journey, DAY, IN_STORY).remove(0);
    assert_eq!((session.scope_id, session.doc_id), (None, Some(draft)));
    assert_eq!(
        session.docs,
        [SessionDoc {
            doc_id: draft,
            story_id: None,
            words: 670,
            active_ms: Some(10 * MINUTE_MS),
        }]
    );
    assert_eq!(session.active_ms, Some(10 * MINUTE_MS));
    // Phiên hai nháp: mỗi phạm vi chỉ tính phút của nháp thuộc về nó, và cùng số với Sản lượng.
    let shared = |scope| {
        let mut sessions = listed(&journey, NEXT_DAY, scope);
        sessions.retain(|session| session.docs.len() == 2);
        sessions.remove(0).active_ms
    };
    assert_eq!(shared(IN_STORY), Some(4 * MINUTE_MS));
    assert_eq!(shared(OutputScope::Standalone), Some(3 * MINUTE_MS));
    assert_eq!(
        day(&journey, IN_STORY, NEXT_DAY).amounts,
        amounts(710, 14.0, 2)
    );
    assert_eq!(
        day(&journey, OutputScope::Standalone, NEXT_DAY).amounts,
        amounts(30, 3.0, 1)
    );

    // Kỳ không có phiên thì phiên gần nhất cũng xét theo nơi đang giữ nháp.
    let nearest = journey
        .list_sessions("2026-12-25", "2026-12-26", IN_STORY)
        .unwrap();
    assert_eq!(nearest.nearest_before_day.as_deref(), Some("2026-12-18"));
}

// Ca 5: nháp thành Chương, rồi Chương vào Lưu trữ, vẫn tính cho Truyện.
#[test]
fn a_draft_turned_chapter_still_counts_even_when_archived() {
    let (_dir, vault) = open_vault();
    let draft = three_evenings(&vault);
    move_to_volume(&vault, draft);
    let moved = totals(&vault);
    let op_id = OpId::new();
    lib_draft_to_chapter(
        &vault,
        LibDraftToChapterReq {
            op_id,
            context_id: STORY_CONTEXT,
            doc_id: draft,
            volume_id: Some(VOLUME),
            after_chapter_id: None,
        },
        3,
    )
    .unwrap();
    assert_eq!(totals(&vault), moved);
    let request = LifecycleReq {
        op_id: OpId::new(),
        story_id: STORY,
        context_id: Some(STORY_CONTEXT),
        id: ChapterId(op_id.0),
    };
    archive_chapter(&vault, request, 4, &[]).unwrap();
    assert_eq!(totals(&vault), moved);
}

// Ca 6, hồi quy, xanh trên mã cũ: Mục tiêu viết của Truyện không tính ngược.
#[test]
fn goals_keep_the_place_of_the_time() {
    let (_dir, vault) = open_vault();
    let draft = three_evenings(&vault);
    move_to_volume(&vault, draft);
    let journey = Journey::new(&vault, LIBRARY);
    for measure in ["words", "minutes", "sessions"] {
        let goal = seed_goal(&vault, measure, "day", STORY_SCOPE);
        let progress = journey.read_goal_progress(goal, DAY, 420).unwrap();
        assert_eq!(progress.days[0].value, Some(0.0), "{measure}");
    }
}

// Ca 7: bản sao của kho mang theo nhật ký cho cùng số.
#[test]
fn a_restored_vault_with_its_journal_reads_the_same() {
    let (dir, vault) = open_vault();
    let draft = three_evenings(&vault);
    move_to_volume(&vault, draft);
    let expected = totals(&vault);
    assert_eq!(expected[0], amounts(2_010, 30.0, 3));
    drop(vault);
    let copy = TempDir::new();
    fs::create_dir_all(&copy.0).unwrap();
    drop(Vault::open(&dir.0).unwrap());
    fs::copy(
        dir.0.join("workspace.sqlite3"),
        copy.0.join("workspace.sqlite3"),
    )
    .unwrap();
    assert!(carry_journal(&dir.0, &copy.0, &SystemClock::default()).unwrap());
    assert_eq!(totals(&Vault::open(&copy.0).unwrap()), expected);
}

// Ca 8b: chi tiết của hai tối đầu đã hết hạn giữ. Tiếng vẫn sang đủ; phút của hai tối đó ở Truyện để trống,
// không ghi 0, và không làm trống tổng. Phút không rõ thuộc nháp nào thì ở lại «Bản thảo độc lập».
#[test]
fn minutes_without_details_stay_empty_and_do_not_empty_the_total() {
    let (_dir, vault) = open_vault();
    let draft = three_evenings(&vault);
    prune(&vault, FIRST_CUTOFF + DAY_MS);
    move_to_volume(&vault, draft);
    let journey = Journey::new(&vault, LIBRARY);
    let untimed = |amounts| OutputAmounts {
        drafts_untimed: true,
        ..amounts
    };
    for on in [DAY, NEXT_DAY] {
        assert_eq!(
            day(&journey, IN_STORY, on).amounts,
            untimed(amounts(670, None, 1)),
            "{on}"
        );
        assert_eq!(
            day(&journey, OutputScope::Standalone, on).amounts,
            amounts(0, 10.0, 0)
        );
        assert_eq!(listed(&journey, on, IN_STORY)[0].active_ms, None);
    }
    let [story, volume, standalone, all] = totals(&vault);
    assert_eq!(story, untimed(amounts(2_010, 10.0, 3)));
    assert_eq!(volume, amounts(2_010, None, 3));
    assert_eq!(standalone, amounts(0, 20.0, 0));
    assert_eq!(all, amounts(2_010, 30.0, 3));

    prune(&vault, FIRST_CUTOFF + 2 * DAY_MS);
    assert_eq!(totals(&vault)[0], untimed(amounts(2_010, None, 3)));
}

// Ca 8d: hai giờ ở Chương và nửa giờ ở nháp, chi tiết đã hết hạn giữ: Truyện ghi hai giờ kèm dấu thiếu.
#[test]
fn a_pruned_day_keeps_the_story_minutes_and_says_the_draft_is_missing() {
    let (_dir, vault) = open_vault();
    let draft = create_standalone(&vault, "Nháp");
    for days in [0, 1] {
        write_evening(&vault, &[(DOC, Scope::Story(STORY), 60, 900)], days);
        write_evening(&vault, &[(DOC, Scope::Story(STORY), 60, 900)], days);
    }
    write_evening(&vault, &[(draft, Scope::Standalone(draft), 30, 300)], 0);
    prune(&vault, FIRST_CUTOFF + 2 * DAY_MS);
    let journey = Journey::new(&vault, LIBRARY);
    assert_eq!(
        day(&journey, IN_STORY, DAY).amounts,
        amounts(1_800, 120.0, 2)
    );

    move_to_volume(&vault, draft);
    let missing = OutputAmounts {
        drafts_untimed: true,
        ..amounts(2_100, 120.0, 3)
    };
    let read_day = day(&journey, IN_STORY, DAY);
    assert_eq!(
        (read_day.amounts, read_day.status),
        (missing, OutputDayStatus::Measured)
    );
    assert_eq!(
        day(&journey, IN_STORY, NEXT_DAY).amounts,
        amounts(1_800, 120.0, 2)
    );
    assert_eq!(
        totals(&vault)[0],
        OutputAmounts {
            drafts_untimed: true,
            ..amounts(3_900, 240.0, 5)
        }
    );
}

// Kề ca 8b: phiên bị ngắt không có phút ở đâu cả, khác với hết hạn giữ: tổng cũng trống, ở nơi đang giữ nháp.
#[test]
fn an_interrupted_draft_session_leaves_its_new_story_without_minutes() {
    let (_dir, vault) = open_vault();
    let draft = create_standalone(&vault, "Nháp");
    let mut recorder = SessionRecorder::open(&vault).unwrap();
    record_typing(
        &mut recorder,
        draft,
        Scope::Standalone(draft),
        None,
        &[(0, 3), (MINUTE_MS, 4)],
    );
    recorder.flush().unwrap();
    drop(recorder);
    drop(SessionRecorder::open(&vault).unwrap());
    move_to_volume(&vault, draft);
    let [story, _, standalone, all] = totals(&vault);
    assert_eq!(story, amounts(7, None, 1));
    assert_eq!(standalone, amounts(0, 0.0, 0));
    assert_eq!(all, amounts(7, None, 1));
}

// Dòng đếm và phiên cũ chưa ghi phạm vi lấy phạm vi của phiên, như lúc đọc các phạm vi khác.
#[test]
fn old_rows_without_a_scope_follow_the_draft() {
    let (_dir, vault) = open_vault();
    let draft = three_evenings(&vault);
    move_to_volume(&vault, draft);
    let expected = totals(&vault);
    journal(
        &vault,
        "UPDATE act_counts SET scope_kind = NULL, scope_id = NULL;
         DELETE FROM act_session_day_scope_totals;",
    );
    assert_eq!(totals(&vault), expected);
    let journey = Journey::new(&vault, LIBRARY);
    assert_eq!(listed(&journey, DAY, IN_STORY).len(), 1);
    assert!(listed(&journey, DAY, OutputScope::Standalone).is_empty());
}

// Bất biến 1: Truyện không giữ nháp thì không nhận gì.
#[test]
fn another_story_gets_nothing() {
    let (_dir, vault) = open_vault();
    seed_other_story(&vault);
    let draft = three_evenings(&vault);
    move_to_volume(&vault, draft);
    let journey = Journey::new(&vault, LIBRARY);
    let other = OutputScope::Story(OTHER_STORY);
    assert_eq!(day(&journey, other, DAY).amounts, amounts(0, 0.0, 0));
    assert!(listed(&journey, DAY, other).is_empty());
}

thread_local! {static QUERIES: Cell<usize> = const { Cell::new(0) };}

// Ca 9: nhật ký ba năm, ngày nào cũng viết 98 phút ở nháp, mỗi 5 giây một lô, rồi đưa nháp vào Truyện 3.000 bài.
// Số câu SQL không theo số phiên. Ngưỡng của P-M95 và P-G20 chỉ xét ở bản phát hành, nên bản gỡ lỗi dùng ít lô
// hơn. Đo: cargo test --release -p lilikan-core three_years_in_a_moved_draft -- --nocapture
#[test]
fn three_years_in_a_moved_draft_use_a_fixed_number_of_queries() {
    let (batches, shelf) = if cfg!(debug_assertions) {
        (20, 100)
    } else {
        (1_176, 3_000)
    };
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let draft = create_standalone(&vault, "Nháp");
    let doc = format!("X'{}'", draft.0.simple());
    journal(
        &vault,
        &format!(
            "CREATE TEMP TABLE seeds AS
             WITH RECURSIVE n(i) AS (SELECT 0 UNION ALL SELECT i + 1 FROM n WHERE i < 1094)
             SELECT randomblob(16) AS id, date('2024-01-01', i || ' days') AS day,
                    unixepoch(date('2024-01-01', i || ' days')) * 1000 AS start FROM n;
             INSERT INTO act_sessions (session_id, session_kind, source_code, started_utc_ms,
                 ended_utc_ms, local_day, tz_offset_min, rule_version, scope_id, doc_id)
             SELECT id, 'writing', 'auto', start, start + 5880000, day, 0, 1, NULL, {doc} FROM seeds;
             INSERT INTO act_session_day_totals SELECT id, day, 5880000 FROM seeds;
             INSERT INTO act_session_day_scope_totals
             SELECT id, day, 'standalone', {doc}, 5880000 FROM seeds;
             INSERT INTO act_daily_totals (day, scope_kind, scope_id, words_added, rule_version)
             SELECT day, 'standalone', {doc}, 1, 1 FROM seeds;
             WITH RECURSIVE part(n) AS (SELECT 0 UNION ALL SELECT n + 1 FROM part WHERE n < 19)
             INSERT INTO act_spans SELECT id, n, start + n * 294000, start + (n + 1) * 294000, 294000,
                 0, 'editor', 'writing', NULL, {doc} FROM seeds CROSS JOIN part;
             WITH RECURSIVE batch(n) AS (SELECT 0 UNION ALL SELECT n + 1 FROM batch WHERE n < {batches} - 1)
             INSERT INTO act_counts (session_id, batch_seq, item_no, day, txn_kind, added,
                 rule_version, doc_id, scope_kind, scope_id)
             SELECT id, n, 0, day, 'typing', 1, 1, {doc}, 'standalone', {doc}
             FROM seeds CROSS JOIN batch;
             DROP TABLE seeds;"
        ),
    );
    move_to_story(&vault, draft, None);
    vault
        .write(DbFile::Workspace, |tx| {
            let mut object = tx.prepare(
                "INSERT INTO objects
                 (object_id, kind, owner_part, owner_scope_id, created_utc_ms, updated_utc_ms)
                 VALUES (?1, 'doc', 'n3_editor', ?2, 1, 1)",
            )?;
            let mut doc = tx.prepare(
                "INSERT INTO docs (doc_id, title, doc_kind, language_tag, created_utc_ms, updated_utc_ms)
                 VALUES (?1, '', 'prose', 'vi', 1, 1)",
            )?;
            let mut place = tx.prepare(
                "INSERT INTO doc_placements (context_id, doc_id, scope_id, volume_id, sort_key)
                 VALUES (?1, ?2, ?3, NULL, 'a')",
            )?;
            for _ in 0..shelf {
                let id = Uuid::new_v4().into_bytes();
                object.execute(params![id, STORY.to_bytes()])?;
                doc.execute([id])?;
                place.execute(params![STORY_CONTEXT.to_bytes(), id, STORY.to_bytes()])?;
            }
            Ok(())
        })
        .unwrap();

    // Cả lượt đọc nơi đang giữ bài ở Workspace.
    let measure = |scope, from: &str, to: &str| {
        vault
            .read(DbFile::Journal, |conn| {
                QUERIES.set(0);
                conn.trace_v2(
                    TraceEventCodes::SQLITE_TRACE_STMT,
                    Some(|_| QUERIES.set(QUERIES.get() + 1)),
                );
                let clock = Instant::now();
                let query = OutputQuery {
                    scope,
                    include_wiki: false,
                    from,
                    to,
                    tz_offset_min: 420,
                };
                let output = journey.read_output(conn, query, START)?;
                let output_time = (clock.elapsed(), QUERIES.replace(0));
                let clock = Instant::now();
                let docs = journey.output_place(scope)?.docs;
                let sessions = journey.read_sessions(conn, (from, to), scope, &docs)?;
                let session_time = (clock.elapsed(), QUERIES.get());
                conn.trace_v2(TraceEventCodes::empty(), None);
                Ok((
                    output.total,
                    sessions.sessions.len(),
                    output_time,
                    session_time,
                ))
            })
            .unwrap()
    };
    for (scope, factor) in [(IN_STORY, 1), (OutputScope::Standalone, 0)] {
        let (week, listed, output, sessions) = measure(scope, "2025-06-01", "2025-06-07");
        let (year, _, year_output, _) = measure(scope, "2025-01-01", "2025-12-31");
        eprintln!("{scope:?}: output {output:?}, year {year_output:?}, sessions {sessions:?}");
        let expected = |days: i64| {
            amounts(
                factor * days * batches,
                (factor * days * 98) as f64,
                factor * days,
            )
        };
        assert_eq!((week, year), (expected(7), expected(365)), "{scope:?}");
        assert_eq!(listed as i64, factor * 7);
        assert_eq!(output.1, year_output.1, "{scope:?}");
        if factor == 1 {
            let (_, _, _, month) = measure(scope, "2025-06-01", "2025-06-30");
            assert_eq!(sessions.1, month.1);
        }
        if !cfg!(debug_assertions) {
            assert!(output.0.as_millis() < 300, "{scope:?} output {output:?}");
            assert!(
                sessions.0.as_millis() < 100,
                "{scope:?} sessions {sessions:?}"
            );
        }
    }
}
