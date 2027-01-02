//! Ca nghiệm thu P-M29 trên kho thật, với ngày và múi giờ điều khiển được.

use super::super::{
    CreateGoal, GoalDayProgress, GoalDayStatus, GoalMeasure, GoalPeriod, GoalProgress, GoalScope,
};
use super::{
    DAY, DOC, DbFile, END, Journey, LIBRARY, MINUTE_MS, NEXT_DAY, START, STORY, Scope,
    SessionRecorder, Uuid, Vault, finish_session, fixture_session, open_vault, params,
    record_typing, set_journey_feature,
};
use crate::common::id::{StoryId, VolumeId};

pub(super) const VOLUME: VolumeId = VolumeId(Uuid::from_u128(0x12));
pub(super) const OTHER_STORY: StoryId = StoryId(Uuid::from_u128(0x100));
pub(super) const STORY_SCOPE: GoalScope = GoalScope::Story(STORY);
const MONTH_START: &str = "2026-12-01";

pub(super) fn create(
    journey: &Journey<'_>,
    measure: GoalMeasure,
    period: GoalPeriod,
    target: f64,
) -> Uuid {
    journey
        .create_goal(CreateGoal {
            goal_id: Uuid::new_v4(),
            measure,
            scope: STORY_SCOPE,
            period,
            start_day: MONTH_START,
            target,
            created_utc_ms: START,
            pin: false,
        })
        .unwrap()
}

pub(super) fn seed_goal(vault: &Vault, measure: &str, period: &str, scope: GoalScope) -> Uuid {
    let id = Uuid::new_v4();
    let (kind, scope_id) = match scope {
        GoalScope::All => ("all", None),
        GoalScope::Story(story) => ("story", Some(story.to_bytes())),
        GoalScope::Volume(volume) => ("volume", Some(volume.to_bytes())),
    };
    vault
        .write(DbFile::Journal, |tx| {
            tx.execute(
                "INSERT INTO journey_goals
                 (goal_id, measure, scope_kind, scope_id, period_kind, created_utc_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![id.as_bytes(), measure, kind, scope_id, period, START],
            )?;
            tx.execute(
                "INSERT INTO journey_goal_periods (goal_id, period_no, start_day, target)
                 VALUES (?1, 1, ?2, 500)",
                params![id.as_bytes(), MONTH_START],
            )?;
            Ok(())
        })
        .unwrap();
    id
}

pub(super) fn progress(journey: &Journey<'_>, goal: Uuid, day: &str) -> GoalProgress {
    journey.read_goal_progress(goal, day, 420).unwrap()
}

pub(super) fn daily(journey: &Journey<'_>, goal: Uuid, day: &str) -> GoalDayProgress {
    let mut report = progress(journey, goal, day);
    assert_eq!(report.days.len(), 1, "expected a goal segment on {day}");
    report.days.remove(0)
}

pub(super) fn seed_gap(
    vault: &Vault,
    kind: &str,
    scope: Uuid,
    start: i64,
    end: Option<i64>,
) -> Uuid {
    let id = Uuid::new_v4();
    vault
        .write(DbFile::Journal, |tx| {
            tx.execute(
                "INSERT INTO act_unmeasured
                 (gap_id, start_utc_ms, end_utc_ms, tz_offset_min, reason_code, scope_kind, scope_id)
                 VALUES (?1, ?2, ?3, 420, 'recording_off', ?4, ?5)",
                params![id.as_bytes(), start, end, kind, scope.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    id
}

fn seed_confirmation(vault: &Vault, lang: &str, confirmed: i64, revoked: Option<i64>) {
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO work_progress
                 (progress_id, context_id, chapter_id, language_tag, stage_code, doc_id,
                  revision_id, confirmed_utc_ms, revoked_utc_ms)
                 SELECT ?1, context_id, chapter_id, ?2, 'draft_done', doc_id, revision_id, ?3, ?4
                 FROM work_progress WHERE progress_id = X'000000000000000000000000000000F1'",
                params![Uuid::new_v4().as_bytes(), lang, confirmed, revoked],
            )?;
            Ok(())
        })
        .unwrap();
}

pub(super) fn seed_other_story(vault: &Vault) {
    vault
        .write(DbFile::Workspace, |tx| {
            let id = OTHER_STORY.to_bytes();
            tx.execute(
                "INSERT INTO objects
                 (object_id, kind, owner_part, owner_scope_id, created_utc_ms, updated_utc_ms)
                 VALUES (?1, 'story', 'n2_library', ?1, 1, 1)",
                [id],
            )?;
            tx.execute("INSERT INTO scopes VALUES (?1, 'story', 1)", [id])?;
            tx.execute(
                "INSERT INTO stories (story_id, title, created_utc_ms, updated_utc_ms)
                 VALUES (?1, 'B', 1, 1)",
                [id],
            )?;
            Ok(())
        })
        .unwrap();
}

// Nghiệm thu P-M29: đổi từ 05/12 và giữ kỳ cũ, tạm dừng 10–12/12.
#[test]
fn keeps_old_target_and_pause_days() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let goal = create(&journey, GoalMeasure::Words, GoalPeriod::Day, 500.0);
    journey
        .change_goal_target(goal, "2026-12-05", Some("2026-12-05"), 800.0)
        .unwrap();
    journey.set_goal_paused(goal, "2026-12-10", true).unwrap();
    journey.set_goal_paused(goal, "2026-12-13", false).unwrap();

    for day in ["2026-12-01", "2026-12-04"] {
        assert_eq!(daily(&journey, goal, day).segment_target, 500.0);
    }
    assert_eq!(daily(&journey, goal, "2026-12-05").segment_target, 800.0);
    for day in ["2026-12-10", "2026-12-11", "2026-12-12"] {
        assert_eq!(daily(&journey, goal, day).status, GoalDayStatus::Paused);
        assert_eq!(progress(&journey, goal, day).target, 0.0);
    }
    assert_eq!(progress(&journey, goal, "2026-12-13").target, 800.0);
}

// Nghiệm thu P-M29: phiên qua nửa đêm chỉ được đếm ở ngày bắt đầu.
#[test]
fn splits_words_and_minutes_at_midnight_but_counts_one_session() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let sessions = seed_goal(&vault, "sessions", "day", STORY_SCOPE);
    let words = seed_goal(&vault, "words", "day", STORY_SCOPE);
    let minutes = seed_goal(&vault, "minutes", "day", STORY_SCOPE);
    let mut recorder = SessionRecorder::open(&vault).unwrap();
    record_typing(
        &mut recorder,
        DOC,
        Scope::Story(STORY),
        None,
        &[(0, 10), (599_500, 20), (600_500, 30)],
    );
    recorder.flush().unwrap();
    let while_open = progress(&journey, sessions, DAY);
    finish_session(&mut recorder);

    let (writing_sessions, measured_days) = vault
        .read(DbFile::Journal, |conn| {
            Ok(conn.query_row(
                "SELECT (SELECT COUNT(*) FROM act_sessions WHERE session_kind = 'writing'
                     AND ended_utc_ms IS NOT NULL),
                    (SELECT COUNT(*) FROM act_session_day_totals WHERE active_ms = 500)",
                [],
                |row| Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?)),
            )?)
        })
        .unwrap();
    assert_eq!((writing_sessions, measured_days), (1, 2));
    assert_eq!(while_open.days.first().and_then(|day| day.value), Some(0.0));
    // Cùng một ID có hai hàng tổng. Đọc lại ở UTC+9 vẫn giữ các ngày đã ghi ở UTC+7.
    for (day, expected) in [(DAY, [1.0, 30.0, 500.0]), (NEXT_DAY, [0.0, 30.0, 500.0])] {
        for offset in [420, 540] {
            let value = |goal| journey.read_goal_progress(goal, day, offset).unwrap().days[0].value;
            assert_eq!(value(sessions), Some(expected[0]));
            assert_eq!(value(words), Some(expected[1]));
            assert_eq!(value(minutes), Some(expected[2] / MINUTE_MS as f64));
        }
    }
}

// Nghiệm thu P-G98, ca 9, 9b: mục tiêu theo phút tăng theo cách tính mới và không lùi khi đổi số giữa các buổi.
#[test]
fn minute_progress_follows_the_chosen_pause_and_never_goes_back() {
    use crate::foundation::n6_framework::session_recorder::{
        Edit, EditPlace, Observation, TransactionKind,
    };

    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let goal = seed_goal(&vault, "minutes", "day", STORY_SCOPE);
    let mut recorder = SessionRecorder::open(&vault).unwrap();
    // Mỗi buổi hai lượt gõ: phút của từng lượt, số phút ngừng tay đang đặt, số phút của ngày sau buổi đó.
    for (typed, limit, expected) in [([0, 2], 3, 2.0), ([3, 5], 1, 2.0), ([5, 9], 5, 6.0)] {
        for minute in typed {
            recorder.record_edit(
                Observation {
                    utc_ms: START + minute * MINUTE_MS,
                    tz_offset_min: 420,
                    monotonic_ms: minute * MINUTE_MS,
                    recording_enabled: true,
                    active_gap_ms: limit * MINUTE_MS,
                },
                Edit {
                    doc: DOC,
                    place: EditPlace::Text(Scope::Story(STORY)),
                    version_id: None,
                    kind: TransactionKind::Typing,
                    added: 1,
                    removed: 0,
                },
            );
        }
        let value = || progress(&journey, goal, DAY).days[0].value;
        // Ca 9b: phiên còn mở đã có phút, khép phiên thì số đứng yên.
        recorder.flush().unwrap();
        assert_eq!(value(), Some(expected), "{typed:?}");
        finish_session(&mut recorder);
        assert_eq!(value(), Some(expected), "{typed:?}");
    }
}

fn seed_day_words(vault: &Vault, day: &str, kind: &str, scope: &[u8], words: i64) {
    vault
        .write(DbFile::Journal, |tx| {
            tx.execute(
                "INSERT INTO act_daily_totals (day, scope_kind, scope_id, words_added, words_typed, rule_version)
                 VALUES (?1, ?2, ?3, ?4, ?4, 1)",
                params![day, kind, scope, words],
            )?;
            Ok(())
        })
        .unwrap();
}

// Nghiệm thu P-F51 ca 5b: tắt một phút buổi sáng, ngày viết 200 tiếng vẫn trả 200; tuần cũng có ngày đó.
#[test]
fn keeps_the_words_of_a_day_with_a_short_gap() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let day_goal = seed_goal(&vault, "words", "day", STORY_SCOPE);
    let week_goal = seed_goal(&vault, "words", "week", STORY_SCOPE);
    seed_day_words(&vault, DAY, "story", &STORY.to_bytes(), 200);
    seed_gap(&vault, "library", LIBRARY.0, START, Some(START + MINUTE_MS));

    let day = daily(&journey, day_goal, DAY);
    assert_eq!(day.status, GoalDayStatus::PartiallyUnmeasured);
    assert_eq!(day.value, Some(200.0));
    let week = progress(&journey, week_goal, DAY);
    assert_eq!(
        week.days.iter().filter_map(|day| day.value).sum::<f64>(),
        200.0
    );
}

// Nghiệm thu P-F51 ca 5d: ba ngày tắt ghi không có số nào thì chỉ tiêu tuần tính trên bốn ngày còn lại.
#[test]
fn days_without_recording_leave_the_weekly_target() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let goal = seed_goal(&vault, "words", "week", STORY_SCOPE);
    let before = progress(&journey, goal, DAY);
    let day_ms = 24 * 60 * MINUTE_MS;
    seed_gap(
        &vault,
        "story",
        STORY.0,
        START - 2 * day_ms,
        Some(START + MINUTE_MS),
    );

    let week = progress(&journey, goal, DAY);
    let off = week
        .days
        .iter()
        .filter(|day| day.status == GoalDayStatus::RecordingOff)
        .count();
    assert_eq!(off, 3);
    assert_eq!(before.days.len(), 7);
    assert_eq!(week.target, (before.target * 4.0 / 7.0).ceil());
}

// Nghiệm thu P-F51 ca 5d, đúng số TL nêu: 2.100 tiếng mỗi tuần, tắt hẳn hai ngày thì chỉ tiêu tuần còn 1.500.
#[test]
fn two_days_without_recording_take_two_sevenths_of_the_week() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let goal = seed_goal(&vault, "words", "week", STORY_SCOPE);
    vault
        .write(DbFile::Journal, |tx| {
            tx.execute("UPDATE journey_goal_periods SET target = 2100", [])?;
            Ok(())
        })
        .unwrap();
    assert_eq!(progress(&journey, goal, DAY).target, 2100.0);
    // `START` là 23:50 của DAY: tắt trọn hai ngày, từ nửa đêm tới nửa đêm.
    let midnight_after = START + 10 * MINUTE_MS;
    seed_gap(
        &vault,
        "story",
        STORY.0,
        midnight_after - 2 * 24 * 60 * MINUTE_MS,
        Some(midnight_after),
    );

    assert_eq!(progress(&journey, goal, DAY).target, 1500.0);
}

// Nghiệm thu P-F51 ca 5c, 5d: tắt riêng một Truyện cả ngày. Mục tiêu «Mọi Truyện» giữ 900 của Truyện khác;
// mục tiêu của chính Truyện đó không có số nào thì là tắt ghi, không phải 0.
#[test]
fn a_story_kept_off_all_day_does_not_hide_the_words_of_the_others() {
    let (_dir, vault) = open_vault();
    seed_other_story(&vault);
    let journey = Journey::new(&vault, LIBRARY);
    let all = seed_goal(&vault, "words", "day", GoalScope::All);
    let story = seed_goal(&vault, "words", "day", STORY_SCOPE);
    seed_day_words(&vault, DAY, "all", &[], 900);
    seed_gap(&vault, "story", STORY.0, START - 24 * 60 * MINUTE_MS, None);
    vault
        .write(DbFile::Journal, |tx| {
            tx.execute(
                "UPDATE act_unmeasured SET last_seen_utc_ms = ?1",
                [START + 24 * 60 * MINUTE_MS],
            )?;
            Ok(())
        })
        .unwrap();

    let whole = daily(&journey, all, DAY);
    assert_eq!(whole.status, GoalDayStatus::PartiallyUnmeasured);
    assert_eq!(whole.value, Some(900.0));
    let own = daily(&journey, story, DAY);
    assert_eq!(own.status, GoalDayStatus::RecordingOff);
    assert_eq!(own.value, None);
}

// Nghiệm thu P-M29: tắt ở Quyển gây thiếu đo một phần ở Truyện cha và toàn Thư viện. P-F51 đổi kỳ vọng: ngày có
// số thì trả kèm số, ngày không có số nào thì rỗng.
#[test]
fn marks_volume_gap_as_partial_for_story_and_all() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let story = seed_goal(&vault, "words", "day", STORY_SCOPE);
    let all = seed_goal(&vault, "words", "day", GoalScope::All);
    seed_gap(&vault, "volume", VOLUME.0, START, Some(START + MINUTE_MS));

    for goal in [story, all] {
        let day = daily(&journey, goal, DAY);
        assert_eq!(day.status, GoalDayStatus::PartiallyUnmeasured);
        assert_eq!(day.value, None);
    }
    seed_day_words(&vault, DAY, "story", &STORY.to_bytes(), 120);
    seed_day_words(&vault, DAY, "all", &[], 150);
    for (goal, words) in [(story, 120.0), (all, 150.0)] {
        let day = daily(&journey, goal, DAY);
        assert_eq!(day.status, GoalDayStatus::PartiallyUnmeasured);
        assert_eq!(day.value, Some(words));
    }
}

// Nghiệm thu P-M29: cùng Chương, hai ngôn ngữ gộp thành một Chương.
#[test]
fn counts_one_chapter_across_languages_in_the_same_period() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let goal = seed_goal(&vault, "chapters", "week", GoalScope::Volume(VOLUME));
    seed_confirmation(&vault, "en", START + 30 * MINUTE_MS, None);
    seed_confirmation(&vault, "vi", START, None);

    let week = progress(&journey, goal, DAY);
    let first = week.days.iter().find(|day| day.day == DAY).unwrap();
    let second = week.days.iter().find(|day| day.day == NEXT_DAY).unwrap();
    assert_eq!((first.value, second.value), (Some(1.0), Some(0.0)));
}

// Nghiệm thu P-M29: đọc lại khoảng tắt của Truyện A sau khi bật, Truyện B vẫn đo.
#[test]
fn retains_closed_story_gap_without_pausing_another_story() {
    let (_dir, vault) = open_vault();
    seed_other_story(&vault);
    let journey = Journey::new(&vault, LIBRARY);
    let story = seed_goal(&vault, "words", "day", STORY_SCOPE);
    let other = seed_goal(&vault, "words", "day", GoalScope::Story(OTHER_STORY));
    let all = seed_goal(&vault, "words", "day", GoalScope::All);
    let start = START - 6 * 24 * 60 * MINUTE_MS;
    let end = start + (24 * 60 + 10) * MINUTE_MS;
    seed_gap(&vault, "story", STORY.0, start, Some(end));

    for day in ["2026-12-10", "2026-12-11"] {
        assert_eq!(
            daily(&journey, story, day).status,
            GoalDayStatus::RecordingOff
        );
        assert_eq!(daily(&journey, other, day).status, GoalDayStatus::Measured);
        assert_eq!(
            daily(&journey, all, day).status,
            GoalDayStatus::PartiallyUnmeasured
        );
    }
    assert_eq!(
        daily(&journey, story, "2026-12-12").status,
        GoalDayStatus::Measured
    );
}

// Nghiệm thu P-M29: đổi múi giờ đọc dời ngày UTC của xác nhận Chương.
#[test]
fn read_zone_can_move_a_chapter_to_another_day() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let goal = seed_goal(&vault, "chapters", "day", STORY_SCOPE);
    seed_confirmation(&vault, "vi", START - 20 * MINUTE_MS, None);
    let before = daily(&journey, goal, DAY);
    let after = journey.read_goal_progress(goal, NEXT_DAY, 480).unwrap();
    let previous_day = journey.read_goal_progress(goal, DAY, 480).unwrap();

    assert_eq!(before.value, Some(1.0));
    assert_eq!(after.days[0].value, Some(1.0));
    assert_eq!(previous_day.days[0].value, Some(0.0));
}

// Nghiệm thu P-M29: tổng P-C17 rỗng làm ngày thiếu căn cứ dù có số dọn cũ.
#[test]
fn preserves_unknown_minutes_when_c17_has_a_null_total() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let goal = seed_goal(&vault, "minutes", "day", STORY_SCOPE);
    let session = fixture_session(&vault, "writing", START, Some(END));
    vault
        .write(DbFile::Journal, |tx| {
            tx.execute(
                "INSERT INTO act_session_day_totals VALUES (?1, ?2, NULL)",
                params![session.as_bytes(), DAY],
            )?;
            tx.execute(
                "INSERT INTO act_daily_totals (day, scope_kind, scope_id, active_min, rule_version)
             VALUES (?1, 'story', ?2, 60, 1)",
                params![DAY, STORY.to_bytes()],
            )?;
            Ok(())
        })
        .unwrap();

    let day = daily(&journey, goal, DAY);
    assert_eq!(day.status, GoalDayStatus::Unmeasured);
    assert_eq!(day.value, None);
}

// Nghiệm thu P-M29: hai xác nhận cùng ngôn ngữ trong một kỳ, bỏ xác nhận thu hồi.
#[test]
fn uses_earliest_unrevoked_confirmation_inside_each_period() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let goal = seed_goal(&vault, "chapters", "week", GoalScope::All);
    seed_confirmation(&vault, "vi", START - 9 * 24 * 60 * MINUTE_MS, None);
    seed_confirmation(
        &vault,
        "vi",
        START - 24 * 60 * MINUTE_MS,
        Some(START - MINUTE_MS),
    );
    seed_confirmation(&vault, "vi", START, None);
    seed_confirmation(&vault, "vi", START + 20 * MINUTE_MS, None);

    let week = progress(&journey, goal, DAY);
    assert_eq!(
        week.days
            .iter()
            .filter(|day| day.value == Some(1.0))
            .count(),
        1
    );
    assert_eq!(
        week.days
            .iter()
            .find(|day| day.value == Some(1.0))
            .unwrap()
            .day,
        DAY
    );
}

// Nghiệm thu P-M29: tắt đo không đổi đoạn chỉ tiêu và không chặn Chương.
#[test]
fn recording_off_keeps_segments_and_chapters_still_count() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let words = seed_goal(&vault, "words", "day", STORY_SCOPE);
    let chapters = seed_goal(&vault, "chapters", "day", STORY_SCOPE);
    let gap = seed_gap(&vault, "library", LIBRARY.0, START, None);
    seed_confirmation(&vault, "vi", START, None);

    let while_off = daily(&journey, words, DAY);
    let chapter_while_off = daily(&journey, chapters, DAY);
    vault
        .write(DbFile::Journal, |tx| {
            tx.execute(
                "UPDATE act_unmeasured SET end_utc_ms = ?1 WHERE gap_id = ?2",
                params![START + MINUTE_MS, gap.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();

    assert_eq!(while_off.status, GoalDayStatus::RecordingOff);
    assert_eq!(chapter_while_off.value, Some(1.0));
    assert_eq!(daily(&journey, words, DAY), while_off);
    assert_eq!(
        daily(&journey, words, NEXT_DAY).segment_target,
        while_off.segment_target
    );
    assert_eq!(
        daily(&journey, words, NEXT_DAY).status,
        GoalDayStatus::Measured
    );
}

// Nghiệm thu P-M29: đổi mặc định ở Thứ Hai, tuần tạm dừng ba ngày còn 4/7.
#[test]
fn changes_on_monday_and_prorates_a_paused_week() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let goal = create(&journey, GoalMeasure::Words, GoalPeriod::Week, 3500.0);
    journey.change_goal_target(goal, DAY, None, 7000.0).unwrap();
    let original_week = progress(&journey, goal, DAY);
    let new_week = progress(&journey, goal, "2026-12-21");
    journey.set_goal_paused(goal, "2026-12-24", true).unwrap();
    journey.set_goal_paused(goal, "2026-12-27", false).unwrap();
    let paused_week = progress(&journey, goal, "2026-12-21");

    assert_eq!(original_week.start_day, "2026-12-14");
    assert_eq!(original_week.target, 3500.0);
    assert_eq!(new_week.target, 7000.0);
    assert_eq!(paused_week.target, 4000.0);
}

// Nghiệm thu P-M29: trạng thái và đoạn đang mở đổi cùng nhau.
#[test]
fn updates_state_and_current_pause_together() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let goal = seed_goal(&vault, "words", "day", STORY_SCOPE);
    let mut actual = Vec::new();
    for (day, paused) in [(DAY, true), (NEXT_DAY, false)] {
        journey.set_goal_paused(goal, day, paused).unwrap();
        actual.push(
            vault
                .read(DbFile::Journal, |conn| {
                    Ok(conn.query_row(
                "SELECT state, paused FROM journey_goals JOIN journey_goal_periods USING (goal_id)
                 WHERE goal_id = ?1 AND start_day <= ?2 AND (end_day IS NULL OR end_day >= ?2)",
                params![goal.as_bytes(), day],
                |row| Ok((row.get::<_, String>(0)?, row.get::<_, bool>(1)?)),
            )?)
                })
                .unwrap(),
        );
    }
    assert_eq!(
        actual,
        [("paused".to_owned(), true), ("active".to_owned(), false)]
    );
}

// Nghiệm thu P-M29: cộng phút ghi tay, gồm Quyển của đúng Truyện, khi chưa có phiên.
#[test]
fn includes_manual_minutes_for_the_matching_scope() {
    let (_dir, vault) = open_vault();
    seed_other_story(&vault);
    let journey = Journey::new(&vault, LIBRARY);
    let story = seed_goal(&vault, "minutes", "day", STORY_SCOPE);
    let other = seed_goal(&vault, "minutes", "day", GoalScope::Story(OTHER_STORY));
    let all = seed_goal(&vault, "minutes", "day", GoalScope::All);
    vault
        .write(DbFile::Journal, |tx| {
            for (day, kind, id, minutes) in [
                (DAY, "story", STORY.0, 30),
                (NEXT_DAY, "volume", VOLUME.0, 20),
            ] {
                tx.execute(
                    "INSERT INTO journey_manual_entries
                 (entry_id, day, minutes, work_kind, scope_kind, scope_id, created_utc_ms)
                 VALUES (?1, ?2, ?3, 'outline', ?4, ?5, ?6)",
                    params![
                        Uuid::new_v4().as_bytes(),
                        day,
                        minutes,
                        kind,
                        id.as_bytes(),
                        START
                    ],
                )?;
            }
            Ok(())
        })
        .unwrap();

    assert_eq!(daily(&journey, story, DAY).value, Some(30.0));
    assert_eq!(daily(&journey, other, DAY).value, Some(0.0));
    assert_eq!(daily(&journey, story, NEXT_DAY).value, Some(20.0));
    assert_eq!(daily(&journey, other, NEXT_DAY).value, Some(0.0));
    assert_eq!(daily(&journey, all, NEXT_DAY).value, Some(20.0));
}

// Nghiệm thu P-M29: thay đoạn chờ, giữ lịch khi tạm dừng và từ chối ngày trước đoạn hiện tại.
#[test]
fn replaces_only_the_waiting_change_and_rejects_a_date_before_current_segment() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let goal = seed_goal(&vault, "words", "day", STORY_SCOPE);
    journey
        .change_goal_target(goal, DAY, Some("2026-12-20"), 600.0)
        .unwrap();
    journey
        .change_goal_target(goal, DAY, Some("2026-12-22"), 800.0)
        .unwrap();
    journey.set_goal_paused(goal, NEXT_DAY, true).unwrap();
    let invalid = journey.change_goal_target(goal, NEXT_DAY, Some(DAY), 100.0);
    journey.set_goal_paused(goal, "2026-12-19", false).unwrap();

    assert_eq!(invalid.unwrap_err().code, "input.invalid");
    assert_eq!(daily(&journey, goal, "2026-12-20").segment_target, 500.0);
    assert_eq!(daily(&journey, goal, "2026-12-22").segment_target, 800.0);
}

// Nghiệm thu P-M29: cả phiên và phút có đường đọc số gộp khi không có chi tiết.
#[test]
fn falls_back_to_old_totals_only_without_detail() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let sessions = seed_goal(&vault, "sessions", "day", STORY_SCOPE);
    let minutes = seed_goal(&vault, "minutes", "day", STORY_SCOPE);
    fixture_session(&vault, "writing", START, Some(END));
    vault
        .write(DbFile::Journal, |tx| {
            for day in [DAY, NEXT_DAY] {
                tx.execute(
                    "INSERT INTO act_daily_totals
                 (day, scope_kind, scope_id, active_min, sessions, rule_version)
                 VALUES (?1, 'story', ?2, 25, 2, 1)",
                    params![day, STORY.to_bytes()],
                )?;
            }
            Ok(())
        })
        .unwrap();

    assert_eq!(daily(&journey, sessions, DAY).value, Some(1.0));
    assert_eq!(daily(&journey, sessions, NEXT_DAY).value, Some(2.0));
    assert_eq!(daily(&journey, minutes, DAY).value, Some(25.0));
}

// Nghiệm thu P-M29: miền v0 của Quyển và kỳ tùy chọn.
#[test]
fn rejects_unsupported_goal_scope_and_period() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let request = CreateGoal {
        goal_id: Uuid::new_v4(),
        measure: GoalMeasure::Words,
        scope: GoalScope::Volume(VOLUME),
        period: GoalPeriod::Day,
        start_day: DAY,
        target: 500.0,
        created_utc_ms: START,
        pin: false,
    };
    let volume = journey.create_goal(request);
    let custom = journey.create_goal(CreateGoal {
        scope: GoalScope::All,
        period: GoalPeriod::Custom,
        ..request
    });

    assert_eq!(volume.unwrap_err().code, "input.invalid");
    assert_eq!(custom.unwrap_err().code, "input.invalid");
}

// Nghiệm thu P-M29: M8 tắt tính năng ghi nhưng đọc được lịch sử đã lưu.
#[test]
fn feature_off_blocks_mutation_and_keeps_goal_history_readable() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let goal = seed_goal(&vault, "words", "day", STORY_SCOPE);
    set_journey_feature(&vault, false);
    let pause = journey.set_goal_paused(goal, DAY, true);
    let target = journey.change_goal_target(goal, DAY, None, 700.0);
    let report = progress(&journey, goal, DAY);

    // Nghiệm thu P-M45: từ chối ghi đúng khóa tính năng.
    let error = pause.unwrap_err();
    assert_eq!(error.code, "module.off");
    assert_eq!(error.detail.as_deref(), Some("jour.goal"));
    assert_eq!(target.unwrap_err().code, "module.off");
    assert_eq!(report.target, 500.0);
}

// Đồng hồ lùi qua hai lần đổi đã ghi: không coi cả hai đoạn là đoạn chờ.
#[test]
fn refuses_to_replace_multiple_segments_after_the_clock_moves_back() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let goal = seed_goal(&vault, "words", "day", STORY_SCOPE);
    journey
        .change_goal_target(goal, DAY, Some(DAY), 800.0)
        .unwrap();
    journey
        .change_goal_target(goal, NEXT_DAY, Some(NEXT_DAY), 900.0)
        .unwrap();

    let rewound = journey.change_goal_target(goal, "2026-12-15", None, 100.0);
    assert_eq!(rewound.unwrap_err().code, "conflict.state");
    assert_eq!(daily(&journey, goal, DAY).segment_target, 800.0);
    assert_eq!(daily(&journey, goal, NEXT_DAY).segment_target, 900.0);
}

// Nghiệm thu P-M29 vòng 1 A: mốc đơn điệu của khoảng đang tắt không lùi theo giờ lịch.
#[test]
fn open_tracking_gap_uses_monotonic_end_after_clock_rollback() {
    use crate::foundation::n6_framework::session_recorder::{
        DEFAULT_ACTIVE_GAP_MS, Observation, RecordingScope,
    };

    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let goal = seed_goal(&vault, "words", "day", STORY_SCOPE);
    let mut recorder = SessionRecorder::open(&vault).unwrap();
    let disabled = Observation {
        utc_ms: START,
        monotonic_ms: 0,
        tz_offset_min: 420,
        recording_enabled: false,
        active_gap_ms: DEFAULT_ACTIVE_GAP_MS,
    };
    recorder.observe_recording_setting(disabled, RecordingScope::Library(LIBRARY));
    recorder.flush().unwrap();

    let wall = START - 58 * MINUTE_MS;
    recorder.tick(Observation {
        utc_ms: wall,
        monotonic_ms: 2 * MINUTE_MS,
        ..disabled
    });
    recorder.flush().unwrap();
    let read = |day| journey.read_goal_progress(goal, day, 420).unwrap();
    let first_day = read(DAY);
    let next_before_midnight = read(NEXT_DAY);

    // Vượt nửa đêm theo khoảng đơn điệu trong khi đồng hồ lịch vẫn ở ngày đầu.
    recorder.tick(Observation {
        utc_ms: START - 48 * MINUTE_MS,
        monotonic_ms: 12 * MINUTE_MS,
        ..disabled
    });
    recorder.flush().unwrap();
    let next_after_midnight = read(NEXT_DAY);

    assert_eq!(first_day.days[0].status, GoalDayStatus::RecordingOff);
    assert_eq!(first_day.days[0].value, None);
    assert_eq!(next_before_midnight.days[0].status, GoalDayStatus::Measured);
    assert_eq!(
        next_after_midnight.days[0].status,
        GoalDayStatus::RecordingOff
    );
    assert_eq!(next_after_midnight.days[0].value, None);
}

// Nghiệm thu P-M29 vòng 1 B: đồng hồ lùi qua mốc tạm dừng không xóa đoạn đã ghi.
#[test]
fn rewound_target_change_keeps_the_paused_segment_and_state() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let goal = create(&journey, GoalMeasure::Words, GoalPeriod::Day, 500.0);
    journey.set_goal_paused(goal, "2026-12-05", true).unwrap();

    let change = journey.change_goal_target(goal, "2026-12-04", Some("2026-12-06"), 800.0);
    if let Err(error) = change {
        assert_eq!(error.code, "conflict.state");
    }
    let report = daily(&journey, goal, "2026-12-05");
    assert_eq!(report.status, GoalDayStatus::Paused);
    let (state, paused): (String, bool) = vault
        .read(DbFile::Journal, |conn| {
            Ok(conn.query_row(
                "SELECT state, paused FROM journey_goals JOIN journey_goal_periods USING (goal_id)
             WHERE goal_id = ?1 AND start_day <= ?2 AND (end_day IS NULL OR end_day >= ?2)",
                params![goal.as_bytes(), "2026-12-05"],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )?)
        })
        .unwrap();
    assert_eq!(state, "paused");
    assert!(paused);
}

// Nghiệm thu P-M29 vòng 1: đoạn chờ chỉ áp dụng sau khi tác giả tiếp tục.
#[test]
fn scheduled_target_waits_for_resume_after_its_due_day() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let goal = create(&journey, GoalMeasure::Words, GoalPeriod::Day, 500.0);
    journey
        .change_goal_target(goal, "2026-12-04", Some("2026-12-06"), 800.0)
        .unwrap();
    journey.set_goal_paused(goal, "2026-12-05", true).unwrap();
    assert_eq!(
        daily(&journey, goal, "2026-12-06").status,
        GoalDayStatus::Paused
    );
    journey.set_goal_paused(goal, "2026-12-08", false).unwrap();

    for day in ["2026-12-06", "2026-12-07"] {
        let report = daily(&journey, goal, day);
        assert_eq!(report.status, GoalDayStatus::Paused);
        assert_eq!(report.segment_target, 500.0);
    }
    let resumed = daily(&journey, goal, "2026-12-08");
    assert_eq!(resumed.status, GoalDayStatus::Measured);
    assert_eq!(resumed.segment_target, 800.0);
}

// Nghiệm thu P-M29 vòng 1: khi tiếp tục trước ngày hẹn, giữ ngày hẹn cũ.
#[test]
fn resuming_before_the_due_day_keeps_the_scheduled_date() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let goal = create(&journey, GoalMeasure::Words, GoalPeriod::Day, 500.0);
    journey
        .change_goal_target(goal, "2026-12-04", Some("2026-12-08"), 800.0)
        .unwrap();
    journey.set_goal_paused(goal, "2026-12-05", true).unwrap();
    journey.set_goal_paused(goal, "2026-12-06", false).unwrap();

    let before = daily(&journey, goal, "2026-12-07");
    let due = daily(&journey, goal, "2026-12-08");
    assert_eq!(
        (before.status, before.segment_target),
        (GoalDayStatus::Measured, 500.0)
    );
    assert_eq!(
        (due.status, due.segment_target),
        (GoalDayStatus::Measured, 800.0)
    );
}

// Nghiệm thu P-M29 vòng 1: lùi đồng hồ vẫn nhận hẹn mới sau đoạn đã hiệu lực.
#[test]
fn rewound_clock_can_schedule_after_the_already_effective_target() {
    let (directory, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let goal = create(&journey, GoalMeasure::Words, GoalPeriod::Day, 500.0);
    journey
        .change_goal_target(goal, "2026-12-05", Some("2026-12-05"), 800.0)
        .unwrap();
    assert_eq!(daily(&journey, goal, "2026-12-05").segment_target, 800.0);
    drop(vault);

    let vault = Vault::open(&directory.0).unwrap();
    let journey = Journey::new(&vault, LIBRARY);
    journey
        .change_goal_target(goal, "2026-12-04", Some("2026-12-06"), 600.0)
        .unwrap();
    assert_eq!(daily(&journey, goal, "2026-12-05").segment_target, 800.0);
    assert_eq!(daily(&journey, goal, "2026-12-06").segment_target, 600.0);
}

// Nghiệm thu P-M29 vòng 1: không cho thay ngày đã áp dụng sau khi đồng hồ lùi.
#[test]
fn rejects_replacing_the_already_effective_target_after_clock_rollback() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let goal = create(&journey, GoalMeasure::Words, GoalPeriod::Day, 500.0);
    journey
        .change_goal_target(goal, "2026-12-05", Some("2026-12-05"), 800.0)
        .unwrap();

    let rejected = journey.change_goal_target(goal, "2026-12-04", Some("2026-12-05"), 600.0);
    assert_eq!(rejected.unwrap_err().code, "conflict.state");
    assert_eq!(daily(&journey, goal, "2026-12-05").segment_target, 800.0);
}

// Nghiệm thu P-M29 vòng 1: mặc định từ ngày đầu tháng kế sau 29/02.
#[test]
fn changes_a_monthly_target_after_leap_day() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let goal = journey
        .create_goal(CreateGoal {
            goal_id: Uuid::new_v4(),
            measure: GoalMeasure::Words,
            scope: STORY_SCOPE,
            period: GoalPeriod::Month,
            start_day: "2028-02-01",
            target: 500.0,
            created_utc_ms: START,
            pin: false,
        })
        .unwrap();
    journey
        .change_goal_target(goal, "2028-02-29", None, 800.0)
        .unwrap();

    let feb = progress(&journey, goal, "2028-02-29");
    let mar = progress(&journey, goal, "2028-03-01");
    assert_eq!((feb.end_day.as_str(), feb.target), ("2028-02-29", 500.0));
    assert_eq!((mar.start_day.as_str(), mar.target), ("2028-03-01", 800.0));
}

// Nghiệm thu P-M29 vòng 1: cùng phiên viết ở hai Truyện.
#[test]
fn counts_minutes_in_each_story_when_one_session_touches_two_stories() {
    use crate::common::id::DocId;

    let (_dir, vault) = open_vault();
    seed_other_story(&vault);
    let journey = Journey::new(&vault, LIBRARY);
    let story_a = seed_goal(&vault, "minutes", "day", STORY_SCOPE);
    let story_b = seed_goal(&vault, "minutes", "day", GoalScope::Story(OTHER_STORY));
    let all = seed_goal(&vault, "minutes", "day", GoalScope::All);

    let mut recorder = SessionRecorder::open(&vault).unwrap();
    let marks = |start: i64, minutes: i64| {
        (0..=minutes * 2)
            .map(|step| (start + step * (MINUTE_MS / 2), 1))
            .collect::<Vec<_>>()
    };
    record_typing(
        &mut recorder,
        DOC,
        Scope::Story(STORY),
        None,
        &marks(-40 * MINUTE_MS, 20),
    );
    recorder.observe_doc_change(super::observation(START - 20 * MINUTE_MS + 1));
    record_typing(
        &mut recorder,
        DocId::new(),
        Scope::Story(OTHER_STORY),
        None,
        &marks(-19 * MINUTE_MS, 10),
    );
    finish_session(&mut recorder);

    let one_writing_session: i64 = vault
        .read(DbFile::Journal, |db| {
            Ok(db.query_row(
                "SELECT COUNT(*) FROM act_sessions WHERE session_kind = 'writing'",
                [],
                |row| row.get(0),
            )?)
        })
        .unwrap();
    assert_eq!(one_writing_session, 1);
    assert_eq!(daily(&journey, story_a, DAY).value, Some(20.0));
    assert_eq!(daily(&journey, story_b, DAY).value, Some(10.0));
    assert_eq!(daily(&journey, all, DAY).value, Some(30.0));
}

// Nghiệm thu P-M29 vòng 1: M8 giữ ngày N6 đã ghi khi độ lệch lúc đọc đổi.
#[test]
fn keeps_one_closed_session_with_each_offset_on_its_own_day() {
    use crate::foundation::n6_framework::session_recorder::{Edit, EditPlace, TransactionKind};

    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let sessions = seed_goal(&vault, "sessions", "day", STORY_SCOPE);
    let words = seed_goal(&vault, "words", "day", STORY_SCOPE);
    let minutes = seed_goal(&vault, "minutes", "day", STORY_SCOPE);
    let mut recorder = SessionRecorder::open(&vault).unwrap();

    for (offset_ms, offset_min, added) in [
        (598_000, 420, 10),
        (599_000, 420, 20),
        (601_000, 540, 30),
        (602_000, 540, 40),
    ] {
        let mut at = super::observation(START + offset_ms);
        at.tz_offset_min = offset_min;
        recorder.record_edit(
            at,
            Edit {
                doc: DOC,
                place: EditPlace::Text(Scope::Story(STORY)),
                version_id: None,
                kind: TransactionKind::Typing,
                added,
                removed: 0,
            },
        );
    }
    finish_session(&mut recorder);

    let ids: i64 = vault.read(DbFile::Journal, |db| {
        Ok(db.query_row(
            "SELECT COUNT(*) FROM act_sessions WHERE session_kind = 'writing' AND ended_utc_ms IS NOT NULL",
            [], |row| row.get(0),
        )?)
    }).unwrap();
    assert_eq!(ids, 1);
    for (day, expected_sessions, expected_words) in [(DAY, 1.0, 30.0), (NEXT_DAY, 0.0, 70.0)] {
        let value = |goal| journey.read_goal_progress(goal, day, 540).unwrap().days[0].value;
        assert_eq!(value(sessions), Some(expected_sessions));
        assert_eq!(value(words), Some(expected_words));
        assert_eq!(value(minutes), Some(1_000.0 / MINUTE_MS as f64));
    }
}

// Nghiệm thu P-M29 vòng 1: một ID phiên với hai ngày đã gom theo UTC+7 và UTC+9.
#[test]
fn one_session_id_counts_once_when_totals_cover_two_offset_days() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let sessions = seed_goal(&vault, "sessions", "day", STORY_SCOPE);
    let words = seed_goal(&vault, "words", "day", STORY_SCOPE);
    let minutes = seed_goal(&vault, "minutes", "day", STORY_SCOPE);
    let session = fixture_session(&vault, "writing", START, Some(END));

    // Kiểm điểm nối M8 với đầu ra theo ngày của N6, không đổi quy tắc khép phiên của N6.
    vault.write(DbFile::Journal, |tx| {
        for (observed_at, offset, added) in [(START, 420, 17), (START + MINUTE_MS, 540, 23)] {
            let day: String = tx.query_row(
                "SELECT date((?1 + ?2 * ?3) / 1000.0, 'unixepoch')",
                params![observed_at, offset, MINUTE_MS],
                |row| row.get(0),
            )?;
            tx.execute(
                "INSERT INTO act_daily_totals (day, scope_kind, scope_id, words_added, rule_version)
                 VALUES (?1, 'story', ?2, ?3, 1)",
                params![day, STORY.to_bytes(), added],
            )?;
            tx.execute(
                "INSERT INTO act_session_day_totals (session_id, day, active_ms) VALUES (?1, ?2, ?3)",
                params![session.as_bytes(), day, MINUTE_MS],
            )?;
        }
        Ok(())
    }).unwrap();

    for (day, expected_sessions, expected_words) in [(DAY, 1.0, 17.0), (NEXT_DAY, 0.0, 23.0)] {
        let value = |goal| journey.read_goal_progress(goal, day, 540).unwrap().days[0].value;
        assert_eq!(value(sessions), Some(expected_sessions));
        assert_eq!(value(words), Some(expected_words));
        assert_eq!(value(minutes), Some(1.0));
    }
}

// Nghiệm thu P-M29: migration khôi phục mốc ngày qua lần mở kho cũ.
#[test]
fn migrates_goal_write_day_without_changing_a_waiting_target() {
    let (directory, vault) = open_vault();
    let goal = seed_goal(&vault, "words", "day", STORY_SCOPE);
    vault.write(DbFile::Journal, |tx| {
        let upgraded: bool = tx.query_row(
            "SELECT EXISTS (SELECT 1 FROM pragma_table_info('journey_goals') WHERE name = 'last_written_day')",
            [],
            |row| row.get(0),
        )?;
        if upgraded {
            tx.execute_batch(
                "ALTER TABLE journey_goals DROP COLUMN last_written_day;
                 DELETE FROM schema_migrations WHERE owner = 'm08_journey' AND seq = 3;",
            )?;
        }
        tx.execute(
            "UPDATE journey_goal_periods SET end_day = ?2 WHERE goal_id = ?1",
            params![goal.as_bytes(), DAY],
        )?;
        tx.execute(
            "INSERT INTO journey_goal_periods (goal_id, period_no, start_day, end_day, target)
             VALUES (?1, 2, ?2, ?3, 800)",
            params![goal.as_bytes(), NEXT_DAY, DAY],
        )?;
        Ok(())
    }).unwrap();
    drop(vault);

    let vault = Vault::open(&directory.0).unwrap();
    let journey = Journey::new(&vault, LIBRARY);
    let recorded: String = vault
        .read(DbFile::Journal, |db| {
            Ok(db.query_row(
                "SELECT last_written_day FROM journey_goals WHERE goal_id = ?1",
                [goal.as_bytes()],
                |row| row.get(0),
            )?)
        })
        .unwrap();
    assert_eq!(recorded, DAY);
    assert_eq!(daily(&journey, goal, NEXT_DAY).segment_target, 800.0);
}

const WEEK_MS: i64 = 7 * 24 * 60 * MINUTE_MS;
const SECOND_WEEK: &str = "2026-12-23";

fn confirm_draft(vault: &Vault, now: i64) -> Uuid {
    confirm_draft_in(vault, "vi", now)
}

fn confirm_draft_in(vault: &Vault, language_tag: &str, now: i64) -> Uuid {
    use crate::common::id::{ChapterId, ContextId, DocId};
    use crate::foundation::n2_library::{ConfirmProgress, confirm_progress};

    vault
        .write(DbFile::Workspace, |tx| {
            confirm_progress(
                tx,
                &ConfirmProgress {
                    progress_id: None,
                    context_id: ContextId(Uuid::from_u128(0x11)),
                    chapter_id: ChapterId(Uuid::from_u128(0x13)),
                    language_tag,
                    stage_code: "draft_done",
                    doc_id: Some(DocId(Uuid::from_u128(0x14))),
                    revision_id: Some(Uuid::from_u128(0x16)),
                    now,
                },
            )
        })
        .unwrap()
}

fn revoke_draft(vault: &Vault, id: Uuid, now: i64) {
    vault
        .write(DbFile::Workspace, |tx| {
            crate::foundation::n2_library::revoke_progress(tx, id, now)
        })
        .unwrap()
}

fn chapter_weeks<const N: usize>(vault: &Vault, days: [&str; N]) -> [f64; N] {
    let journey = Journey::new(vault, LIBRARY);
    let goal = seed_goal(vault, "chapters", "week", STORY_SCOPE);
    days.map(|day| {
        progress(&journey, goal, day)
            .days
            .iter()
            .map(|d| d.value.unwrap())
            .sum()
    })
}

// Nghiệm thu P-M50 ca 1: xác nhận lại giữ nguyên tuần đầu.
#[test]
fn m50_reconfirmation_keeps_first_week() {
    let (_dir, vault) = open_vault();
    confirm_draft(&vault, START);
    confirm_draft(&vault, START + WEEK_MS);
    assert_eq!(chapter_weeks(&vault, [DAY, SECOND_WEEK]), [1., 0.]);
}

// Nghiệm thu P-M50 ca 2: lần đầu và ba lượt xác nhận lại qua ba tuần.
#[test]
fn m50_follows_the_entire_chain() {
    let (_dir, vault) = open_vault();
    for offset in [0, MINUTE_MS, WEEK_MS, 2 * WEEK_MS] {
        confirm_draft(&vault, START + offset);
    }
    assert_eq!(
        chapter_weeks(&vault, [DAY, SECOND_WEEK, "2026-12-30"]),
        [1., 0., 0.]
    );
}

// Nghiệm thu P-C33 dòng 22 (P-M50, đồng hồ lùi): lùi về đúng mili giây của lần đầu thì ba lượt
// thành vòng, không lượt nào là gốc, và truy vấn vẫn phải dừng. Lùi về giữa thì còn gốc ở tuần đầu.
#[test]
fn m50_clock_rollback_keeps_the_root_unless_it_closes_a_loop() {
    for (rollback, weeks) in [(0, [0., 0.]), (WEEK_MS / 2, [1., 0.])] {
        let (_dir, vault) = open_vault();
        for offset in [0, WEEK_MS, rollback] {
            confirm_draft(&vault, START + offset);
        }
        assert_eq!(chapter_weeks(&vault, [DAY, SECOND_WEEK]), weeks);
    }
}

// Nghiệm thu P-M50 ca 3: hồi quy, xanh trên mã cũ.
#[test]
fn m50_revocation_breaks_the_chain() {
    let (_dir, vault) = open_vault();
    let id = confirm_draft(&vault, START);
    revoke_draft(&vault, id, START + WEEK_MS - 24 * 60 * MINUTE_MS);
    confirm_draft(&vault, START + WEEK_MS);
    assert_eq!(chapter_weeks(&vault, [DAY, SECOND_WEEK]), [0., 1.]);
}

// Nghiệm thu P-M50 ca 4: hồi quy, xanh trên mã cũ.
#[test]
fn m50_revoking_the_tail_removes_both_weeks() {
    let (_dir, vault) = open_vault();
    confirm_draft(&vault, START);
    let id = confirm_draft(&vault, START + WEEK_MS);
    revoke_draft(&vault, id, START + WEEK_MS + MINUTE_MS);
    assert_eq!(chapter_weeks(&vault, [DAY, SECOND_WEEK]), [0., 0.]);
}

// Nghiệm thu P-M50 ca 5: hồi quy, xanh trên mã cũ.
#[test]
fn m50_languages_can_count_in_separate_weeks() {
    let (_dir, vault) = open_vault();
    confirm_draft(&vault, START);
    seed_confirmation(&vault, "en", START + WEEK_MS, None);
    assert_eq!(chapter_weeks(&vault, [DAY, SECOND_WEEK]), [1., 1.]);
}

// Nghiệm thu P-M50 ca 6: hồi quy, xanh trên mã cũ.
#[test]
fn m50_same_day_counts_once() {
    let (_dir, vault) = open_vault();
    confirm_draft(&vault, START);
    confirm_draft(&vault, START + MINUTE_MS);
    let goal = seed_goal(&vault, "chapters", "day", STORY_SCOPE);
    assert_eq!(
        daily(&Journey::new(&vault, LIBRARY), goal, DAY).value,
        Some(1.)
    );
}

// Nghiệm thu P-C44 phần 1, ca 1: đổi ngôn ngữ của Chương, hoặc chỉ đổi vùng, rồi xác nhận lại thì vẫn là
// một lần xong nháp, ở tuần đầu. Đổi hai lần cũng vậy.
#[test]
fn c44_changing_the_language_keeps_the_first_week() {
    for languages in [&["en"][..], &["vi-VN"], &["en", "vi"]] {
        let (_dir, vault) = open_vault();
        confirm_draft(&vault, START);
        for (step, language) in (1..).zip(languages) {
            set_doc_language(&vault, language);
            let now = START + WEEK_MS + step * MINUTE_MS;
            confirm_draft_in(&vault, language, now);
        }
        assert_eq!(
            chapter_weeks(&vault, [DAY, SECOND_WEEK]),
            [1., 0.],
            "{languages:?}"
        );
    }
}

// Nghiệm thu P-C44 phần 1, ca 3 và Bất biến 1: hồi quy, xanh trên mã cũ. Rút lại rồi mới xác nhận lại thì
// tính tuần sau, kể cả khi ngôn ngữ đổi ở giữa.
#[test]
fn c44_revoking_before_a_language_change_still_moves_the_week() {
    let (_dir, vault) = open_vault();
    let id = confirm_draft(&vault, START);
    revoke_draft(&vault, id, START + MINUTE_MS);
    set_doc_language(&vault, "en");
    confirm_draft_in(&vault, "en", START + WEEK_MS);
    assert_eq!(chapter_weeks(&vault, [DAY, SECOND_WEEK]), [0., 1.]);
}

fn set_doc_language(vault: &Vault, language: &str) {
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE docs SET language_tag = ?1 WHERE doc_id = ?2",
                params![language, Uuid::from_u128(0x14).as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
}
