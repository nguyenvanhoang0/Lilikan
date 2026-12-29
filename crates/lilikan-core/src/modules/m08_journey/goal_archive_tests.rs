//! Ca nghiệm thu P-M75: Lưu trữ, ghim, danh sách và gửi lại lượt tạo mục tiêu.

use super::super::{
    CreateGoal, GoalDayStatus, GoalItem, GoalMeasure, GoalPeriod, GoalScope, GoalState,
    WaitingTarget,
};
use super::goal_tests::{
    OTHER_STORY, STORY_SCOPE, VOLUME, create, daily, progress, seed_goal, seed_other_story,
};
use super::{
    ArchiveOperation, DbFile, END, Journey, LIBRARY, MilestoneScope, OpId, START, STORY, StoryId,
    Uuid, Vault, archive, open_vault, set_journey_feature,
};

const ARCHIVED: &str = "2026-12-20";
const RESTORED: &str = "2026-12-24";
const REWOUND: &str = "2026-12-18";

/// Số đoạn, ngày đầu, ngày cuối, chỉ tiêu, tạm dừng.
type SegmentRow = (i64, String, Option<String>, f64, bool);

fn segments(vault: &Vault, goal: Uuid) -> Vec<SegmentRow> {
    vault
        .read(DbFile::Journal, |conn| {
            let mut stmt = conn.prepare(
                "SELECT period_no, start_day, end_day, target, paused
                 FROM journey_goal_periods WHERE goal_id = ?1 ORDER BY period_no",
            )?;
            let rows = stmt.query_map([goal.as_bytes()], |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                ))
            })?;
            Ok(rows.collect::<Result<_, _>>()?)
        })
        .unwrap()
}

/// Toàn bộ hàng mục tiêu, để chứng minh hoàn tác không để lại dấu vết nào.
fn goal_row(vault: &Vault, goal: Uuid) -> (String, Option<String>, Option<String>) {
    vault
        .read(DbFile::Journal, |conn| {
            Ok(conn.query_row(
                "SELECT state, last_written_day, archived_day FROM journey_goals WHERE goal_id = ?1",
                [goal.as_bytes()],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )?)
        })
        .unwrap()
}

fn daily_goal(journey: &Journey<'_>, target: f64) -> Uuid {
    create(journey, GoalMeasure::Words, GoalPeriod::Day, target)
}

fn item(journey: &Journey<'_>, goal: Uuid, today: &str) -> GoalItem {
    journey
        .list_goals(None, today, true)
        .unwrap()
        .into_iter()
        .find(|item| item.goal_id == goal)
        .unwrap()
}

fn pinned(journey: &Journey<'_>) -> Vec<Uuid> {
    journey
        .list_pinned_goals(ARCHIVED)
        .unwrap()
        .into_iter()
        .map(|pin| pin.goal.goal_id)
        .collect()
}

fn assert_paused(journey: &Journey<'_>, goal: Uuid, days: &[&str]) {
    for day in days {
        let report = daily(journey, goal, day);
        assert_eq!(report.status, GoalDayStatus::Paused, "{day}");
        assert_eq!(progress(journey, goal, day).target, 0.0, "{day}");
    }
}

fn code<T: std::fmt::Debug>(result: Result<T, crate::common::error::AppError>) -> String {
    result.unwrap_err().code.to_string()
}

const GAP: [&str; 4] = ["2026-12-20", "2026-12-21", "2026-12-22", "2026-12-23"];

// Ca 1: cả ví dụ ở Mục tiêu, mở lại kho giữa các bước.
#[test]
fn archived_goal_comes_back_without_missed_days() {
    let (directory, vault) = open_vault();
    let goal = daily_goal(&Journey::new(&vault, LIBRARY), 800.0);
    Journey::new(&vault, LIBRARY).pin_goal(goal).unwrap();
    let before = daily(&Journey::new(&vault, LIBRARY), goal, "2026-12-19");
    drop(vault);

    let vault = Vault::open(&directory.0).unwrap();
    let journey = Journey::new(&vault, LIBRARY);
    journey.archive_goal(goal, ARCHIVED).unwrap();
    assert_eq!(journey.list_goals(None, ARCHIVED, false).unwrap(), []);
    assert!(pinned(&journey).is_empty());
    assert_eq!(daily(&journey, goal, "2026-12-19"), before);
    for day in [ARCHIVED, RESTORED] {
        assert_eq!(progress(&journey, goal, day).days, []);
        assert_eq!(progress(&journey, goal, day).target, 0.0);
    }
    drop(vault);

    let vault = Vault::open(&directory.0).unwrap();
    let journey = Journey::new(&vault, LIBRARY);
    journey.restore_goal(goal, RESTORED).unwrap();
    assert_eq!(daily(&journey, goal, "2026-12-19"), before);
    assert_paused(&journey, goal, &GAP);
    for day in [RESTORED, "2026-12-31"] {
        assert_eq!(progress(&journey, goal, day).target, 800.0);
    }
    assert_eq!(item(&journey, goal, RESTORED).state, GoalState::Active);
    assert_eq!(pinned(&journey), [goal]);
}

// Ca 2: bốn thế của đoạn, cộng đoạn chờ đã tới hạn mà chưa có lượt ghi nào chạm tới.
#[test]
fn same_day_undo_restores_every_segment_row() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let schedule = |due: &str| {
        let goal = daily_goal(&journey, 800.0);
        journey
            .change_goal_target(goal, REWOUND, Some(due), 1_000.0)
            .unwrap();
        goal
    };
    let first_day = daily_goal(&journey, 500.0);
    journey
        .change_goal_target(first_day, ARCHIVED, Some(ARCHIVED), 800.0)
        .unwrap();
    let first_day_waiting = daily_goal(&journey, 500.0);
    journey
        .change_goal_target(first_day_waiting, ARCHIVED, Some(ARCHIVED), 800.0)
        .unwrap();
    journey
        .change_goal_target(first_day_waiting, ARCHIVED, Some("2026-12-22"), 900.0)
        .unwrap();
    let paused = schedule("2026-12-22");
    journey.set_goal_paused(paused, "2026-12-19", true).unwrap();

    for (name, goal) in [
        ("no schedule", daily_goal(&journey, 800.0)),
        ("waiting", schedule("2026-12-22")),
        ("due today", schedule(ARCHIVED)),
        ("due yesterday", schedule("2026-12-19")),
        ("first day of the segment", first_day),
        ("first day with waiting", first_day_waiting),
        ("paused with waiting", paused),
    ] {
        let rows = segments(&vault, goal);
        let row = goal_row(&vault, goal);
        let listed = item(&journey, goal, ARCHIVED);
        journey.archive_goal(goal, ARCHIVED).unwrap();
        assert_eq!(segments(&vault, goal), rows, "{name}: archive");
        assert_eq!(item(&journey, goal, ARCHIVED).state, GoalState::Archived);
        journey.restore_goal(goal, ARCHIVED).unwrap();
        assert_eq!(segments(&vault, goal), rows, "{name}: restore");
        assert_eq!(goal_row(&vault, goal), row, "{name}: goal row");
        assert_eq!(item(&journey, goal, ARCHIVED), listed, "{name}: item");
    }
}

// Ca 3 và Bất biến 3: đang tạm dừng thì lấy lại vẫn tạm dừng, lần hẹn đã qua ngày vẫn chờ.
#[test]
fn paused_goal_returns_paused_with_its_waiting_target() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let goal = daily_goal(&journey, 800.0);
    journey
        .change_goal_target(goal, REWOUND, Some("2026-12-21"), 1_000.0)
        .unwrap();
    journey.set_goal_paused(goal, "2026-12-19", true).unwrap();
    journey.archive_goal(goal, ARCHIVED).unwrap();
    journey.restore_goal(goal, "2026-12-22").unwrap();

    let listed = item(&journey, goal, "2026-12-22");
    assert_eq!((listed.state, listed.target), (GoalState::Paused, 800.0));
    assert_eq!(listed.waiting.unwrap().target, 1_000.0);
    assert_paused(
        &journey,
        goal,
        &["2026-12-19", "2026-12-20", "2026-12-21", "2026-12-25"],
    );
    journey.set_goal_paused(goal, RESTORED, false).unwrap();
    assert_paused(&journey, goal, &["2026-12-23"]);
    assert_eq!(progress(&journey, goal, RESTORED).target, 1_000.0);
}

// Ca 4, 5 và hai biên kề: lần hẹn đúng ngày Lưu trữ, đúng ngày lấy lại.
#[test]
fn waiting_target_due_while_archived_starts_on_return() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    for (due, on_return, later) in [
        ("2026-12-20", 1_000.0, 1_000.0),
        ("2026-12-22", 1_000.0, 1_000.0),
        ("2026-12-24", 1_000.0, 1_000.0),
        ("2026-12-28", 800.0, 1_000.0),
    ] {
        let goal = daily_goal(&journey, 800.0);
        journey
            .change_goal_target(goal, REWOUND, Some(due), 1_000.0)
            .unwrap();
        journey.archive_goal(goal, ARCHIVED).unwrap();
        journey.restore_goal(goal, RESTORED).unwrap();

        assert_eq!(progress(&journey, goal, "2026-12-19").target, 800.0);
        assert_paused(&journey, goal, &GAP);
        for (day, expected) in [
            ("2026-12-24", on_return),
            ("2026-12-27", on_return),
            ("2026-12-28", later),
        ] {
            assert_eq!(
                progress(&journey, goal, day).target,
                expected,
                "due {due}, read {day}"
            );
        }
    }
}

// Bất biến 1: lần hẹn đã chạy trước ngày Lưu trữ vẫn là lịch sử, dù chưa lượt ghi nào chốt nó.
#[test]
fn target_applied_before_archive_stays_in_history() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let goal = daily_goal(&journey, 800.0);
    journey
        .change_goal_target(goal, "2026-12-10", Some("2026-12-18"), 1_000.0)
        .unwrap();
    let days = ["2026-12-17", "2026-12-18", "2026-12-19"];
    let read = || days.map(|day| progress(&journey, goal, day));
    let before = read();
    assert_eq!(before[1].target, 1_000.0);

    journey.archive_goal(goal, ARCHIVED).unwrap();
    assert_eq!(read(), before);
    let listed = item(&journey, goal, RESTORED);
    assert_eq!((listed.target, listed.waiting), (1_000.0, None));
    journey.restore_goal(goal, RESTORED).unwrap();
    assert_eq!(read(), before);
    assert_paused(&journey, goal, &GAP);
    assert_eq!(progress(&journey, goal, RESTORED).target, 1_000.0);
}

// Bất biến 1, 3: Lưu trữ nhiều lượt, mỗi khoảng ở Lưu trữ thành một khoảng tạm dừng.
#[test]
fn repeated_archives_keep_each_gap() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let goal = daily_goal(&journey, 800.0);
    for (archived, restored) in [
        ("2026-12-10", "2026-12-12"),
        ("2026-12-12", "2026-12-14"),
        ("2026-12-20", "2026-12-21"),
    ] {
        journey.archive_goal(goal, archived).unwrap();
        journey.restore_goal(goal, restored).unwrap();
    }
    assert_paused(
        &journey,
        goal,
        &[
            "2026-12-10",
            "2026-12-11",
            "2026-12-12",
            "2026-12-13",
            "2026-12-20",
        ],
    );
    for day in ["2026-12-09", "2026-12-14", "2026-12-19", "2026-12-21"] {
        assert_eq!(progress(&journey, goal, day).target, 800.0, "{day}");
    }
}

// Ca 6, 7: tuần 14–20/12, Lưu trữ thứ Tư 16/12, lấy lại thứ Sáu 18/12.
#[test]
fn week_is_prorated_around_the_archived_days() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let goal = create(&journey, GoalMeasure::Words, GoalPeriod::Week, 700.0);
    let last_week = progress(&journey, goal, "2026-12-13");
    assert_eq!(last_week.target, 700.0);

    journey.archive_goal(goal, "2026-12-16").unwrap();
    assert_eq!(progress(&journey, goal, "2026-12-13"), last_week);
    let week = progress(&journey, goal, "2026-12-16");
    let days: Vec<_> = week.days.iter().map(|day| day.day.as_str()).collect();
    assert_eq!(days, ["2026-12-14", "2026-12-15"]);
    assert_eq!(week.target, 200.0);
    let next = progress(&journey, goal, "2026-12-21");
    assert_eq!((next.days.len(), next.target), (0, 0.0));

    journey.restore_goal(goal, "2026-12-18").unwrap();
    let week = progress(&journey, goal, "2026-12-16");
    assert_eq!((week.days.len(), week.target), (7, 500.0));
    assert_eq!(progress(&journey, goal, "2026-12-13"), last_week);
}

// Ca 8 và Bất biến 5.
#[test]
fn archived_goal_refuses_changes() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let goal = daily_goal(&journey, 800.0);
    journey.pin_goal(goal).unwrap();
    journey.archive_goal(goal, ARCHIVED).unwrap();
    let rows = segments(&vault, goal);

    for result in [
        journey.change_goal_target(goal, ARCHIVED, None, 900.0),
        journey.set_goal_paused(goal, ARCHIVED, true),
        journey.set_goal_paused(goal, ARCHIVED, false),
        journey.pin_goal(goal),
    ] {
        assert_eq!(code(result), "conflict.state");
    }
    assert_eq!(segments(&vault, goal), rows);
    let missing = Uuid::new_v4();
    for result in [
        journey.archive_goal(missing, ARCHIVED),
        journey.restore_goal(missing, ARCHIVED),
        journey.pin_goal(missing),
        journey.set_goal_pin_sort(missing, 1),
    ] {
        assert_eq!(code(result), "notfound.object");
    }
}

// Ca 9, 10: lượt thừa được xét trước đồng hồ lùi.
#[test]
fn repeated_calls_are_silent_and_rewound_clock_is_refused() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let goal = daily_goal(&journey, 500.0);
    journey
        .change_goal_target(goal, "2026-12-19", Some("2026-12-19"), 800.0)
        .unwrap();
    let snapshot = || (goal_row(&vault, goal), segments(&vault, goal));

    let active = snapshot();
    assert_eq!(code(journey.archive_goal(goal, REWOUND)), "conflict.state");
    for day in [REWOUND, RESTORED] {
        journey.restore_goal(goal, day).unwrap();
    }
    assert_eq!(snapshot(), active);

    journey.archive_goal(goal, ARCHIVED).unwrap();
    let archived = snapshot();
    for day in [REWOUND, RESTORED] {
        journey.archive_goal(goal, day).unwrap();
    }
    // 19/12 đã qua lượt ghi cuối nhưng vẫn trước ngày Lưu trữ.
    for day in [REWOUND, "2026-12-19"] {
        assert_eq!(code(journey.restore_goal(goal, day)), "conflict.state");
    }
    assert_eq!(snapshot(), archived);
    assert_eq!(
        code(journey.archive_goal(goal, "2026-12-32")),
        "input.invalid"
    );
}

// Ca 11, 12 và Bất biến 6.
#[test]
fn goal_pins_keep_their_own_order() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    for name in ["one", "two"] {
        let id = journey
            .create_milestone(MilestoneScope::Personal, name, START)
            .unwrap();
        journey.pin_milestone(id).unwrap();
    }
    let milestones = journey.list_pinned_milestones().unwrap();
    let [a, b, c] = [100.0, 200.0, 300.0].map(|target| daily_goal(&journey, target));
    for goal in [a, b, c, a] {
        journey.pin_goal(goal).unwrap();
    }
    let sorts: Vec<_> = journey
        .list_pinned_goals(ARCHIVED)
        .unwrap()
        .into_iter()
        .map(|pin| (pin.goal.goal_id, pin.sort, pin.goal.pinned))
        .collect();
    assert_eq!(sorts, [(a, 0, true), (b, 1, true), (c, 2, true)]);

    journey.set_goal_pin_sort(c, -1).unwrap();
    assert_eq!(pinned(&journey), [c, a, b]);
    journey.archive_goal(a, ARCHIVED).unwrap();
    assert_eq!(pinned(&journey), [c, b]);
    assert!(item(&journey, a, ARCHIVED).pinned);
    journey.restore_goal(a, RESTORED).unwrap();
    assert_eq!(pinned(&journey), [c, a, b]);
    journey.unpin_goal(a).unwrap();
    journey.unpin_goal(a).unwrap();
    assert_eq!(pinned(&journey), [c, b]);
    assert!(!item(&journey, a, ARCHIVED).pinned);
    assert_eq!(code(journey.set_goal_pin_sort(a, 1)), "notfound.object");
    assert_eq!(journey.list_pinned_milestones().unwrap(), milestones);
}

fn request(goal_id: Uuid) -> CreateGoal<'static> {
    CreateGoal {
        goal_id,
        measure: GoalMeasure::Words,
        scope: STORY_SCOPE,
        period: GoalPeriod::Day,
        start_day: "2026-12-16",
        target: 800.0,
        created_utc_ms: START,
        pin: true,
    }
}

// Ca 13: lỗi khi ghim bỏ cả mục tiêu và đoạn đầu.
#[test]
fn creates_goal_and_pin_together_or_not_at_all() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let trigger = |sql: &str| {
        vault
            .write(DbFile::Journal, |tx| Ok(tx.execute_batch(sql)?))
            .unwrap();
    };
    let goal = Uuid::new_v4();
    trigger(
        "CREATE TRIGGER refuse_pin BEFORE INSERT ON journey_pins
         BEGIN SELECT RAISE(ABORT, 'Interrupted pin'); END;",
    );
    assert!(journey.create_goal(request(goal)).is_err());
    assert_eq!(journey.list_goals(None, ARCHIVED, true).unwrap(), []);
    assert_eq!(segments(&vault, goal), []);

    trigger("DROP TRIGGER refuse_pin;");
    assert_eq!(journey.create_goal(request(goal)).unwrap(), goal);
    assert_eq!(pinned(&journey), [goal]);
}

// Ca 14 và Bất biến 8.
#[test]
fn repeated_creation_returns_the_same_goal() {
    let (_dir, vault) = open_vault();
    seed_other_story(&vault);
    let journey = Journey::new(&vault, LIBRARY);
    let goal = Uuid::new_v4();
    journey.create_goal(request(goal)).unwrap();
    journey.unpin_goal(goal).unwrap();
    // Gửi lại không ghim lại mục tiêu tác giả vừa gỡ ghim, và không so giờ tạo.
    let again = journey.create_goal(CreateGoal {
        created_utc_ms: END,
        ..request(goal)
    });
    assert_eq!(again.unwrap(), goal);
    let unpinned = CreateGoal {
        pin: false,
        ..request(goal)
    };
    assert_eq!(journey.create_goal(unpinned).unwrap(), goal);
    assert!(pinned(&journey).is_empty());

    let base = request(goal);
    for changed in [
        CreateGoal {
            target: 900.0,
            ..base
        },
        CreateGoal {
            measure: GoalMeasure::Minutes,
            ..base
        },
        CreateGoal {
            scope: GoalScope::All,
            ..base
        },
        CreateGoal {
            scope: GoalScope::Story(OTHER_STORY),
            ..base
        },
        CreateGoal {
            period: GoalPeriod::Week,
            ..base
        },
        CreateGoal {
            start_day: "2026-12-17",
            ..base
        },
    ] {
        assert_eq!(code(journey.create_goal(changed)), "conflict.state");
    }
    assert_eq!(journey.list_goals(None, ARCHIVED, true).unwrap().len(), 1);

    // Lần hẹn không sửa đoạn đầu. Đổi ngay từ hôm nay thì có.
    journey
        .change_goal_target(goal, "2026-12-17", Some("2026-12-22"), 900.0)
        .unwrap();
    assert_eq!(journey.create_goal(base).unwrap(), goal);
    journey
        .change_goal_target(goal, "2026-12-18", Some("2026-12-18"), 900.0)
        .unwrap();
    assert_eq!(code(journey.create_goal(base)), "conflict.state");
}

// Ca 15.
#[test]
fn lists_goals_with_their_current_target() {
    let (_dir, vault) = open_vault();
    seed_other_story(&vault);
    let journey = Journey::new(&vault, LIBRARY);
    let make = |scope, measure, created_utc_ms| {
        journey
            .create_goal(CreateGoal {
                scope,
                measure,
                created_utc_ms,
                pin: false,
                ..request(Uuid::new_v4())
            })
            .unwrap()
    };
    let archived = make(STORY_SCOPE, GoalMeasure::Words, START + 5);
    let volume = make(GoalScope::Volume(VOLUME), GoalMeasure::Chapters, START + 4);
    let other = make(GoalScope::Story(OTHER_STORY), GoalMeasure::Words, START + 3);
    let all = make(GoalScope::All, GoalMeasure::Sessions, START + 2);
    let waiting = make(STORY_SCOPE, GoalMeasure::Words, START + 1);
    let paused = make(STORY_SCOPE, GoalMeasure::Minutes, START);
    let mut same_time = [
        make(STORY_SCOPE, GoalMeasure::Words, START + 6),
        make(STORY_SCOPE, GoalMeasure::Words, START + 6),
    ];
    same_time.sort();
    for goal in [archived, waiting] {
        journey
            .change_goal_target(goal, REWOUND, Some("2026-12-22"), 1_000.0)
            .unwrap();
    }
    journey.set_goal_paused(paused, REWOUND, true).unwrap();
    journey.archive_goal(archived, ARCHIVED).unwrap();
    journey.pin_goal(waiting).unwrap();

    let ids = |scope, include| {
        journey
            .list_goals(scope, ARCHIVED, include)
            .unwrap()
            .into_iter()
            .map(|item| item.goal_id)
            .collect::<Vec<_>>()
    };
    let [first, second] = same_time;
    assert_eq!(ids(Some(STORY), false), [paused, waiting, first, second]);
    assert_eq!(
        ids(Some(STORY), true),
        [paused, waiting, archived, first, second]
    );
    assert_eq!(ids(Some(OTHER_STORY), true), [other]);
    assert_eq!(
        ids(None, false),
        [paused, waiting, all, other, volume, first, second]
    );

    let schedule = Some(WaitingTarget {
        start_day: "2026-12-22".into(),
        target: 1_000.0,
    });
    let expected = GoalItem {
        goal_id: waiting,
        measure: GoalMeasure::Words,
        scope: STORY_SCOPE,
        period: GoalPeriod::Day,
        state: GoalState::Active,
        target: 800.0,
        waiting: schedule.clone(),
        pinned: true,
        created_utc_ms: START + 1,
    };
    assert_eq!(item(&journey, waiting, "2026-12-21"), expected);
    // Tới ngày hẹn thì chỉ tiêu mới đang áp, dù chưa lượt ghi nào chốt đoạn.
    assert_eq!(
        item(&journey, waiting, "2026-12-22"),
        GoalItem {
            target: 1_000.0,
            waiting: None,
            ..expected
        }
    );
    let paused = item(&journey, paused, RESTORED);
    assert_eq!((paused.state, paused.target), (GoalState::Paused, 800.0));
    let volume = item(&journey, volume, RESTORED);
    assert_eq!(volume.scope, GoalScope::Volume(VOLUME));
    let archived = item(&journey, archived, RESTORED);
    assert_eq!(
        (archived.state, archived.target, archived.waiting),
        (GoalState::Archived, 800.0, schedule)
    );
    assert_eq!(
        code(journey.list_goals(None, "20/12/2026", true)),
        "input.invalid"
    );
}

// Ca 16.
#[test]
fn feature_off_keeps_reads_and_blocks_every_goal_write() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let [active, archived] = [800.0, 900.0].map(|target| daily_goal(&journey, target));
    journey.pin_goal(active).unwrap();
    journey.archive_goal(archived, ARCHIVED).unwrap();
    set_journey_feature(&vault, false);

    for result in [
        journey.create_goal(request(Uuid::new_v4())).map(|_| ()),
        journey.change_goal_target(active, ARCHIVED, None, 900.0),
        journey.set_goal_paused(active, ARCHIVED, true),
        journey.archive_goal(active, ARCHIVED),
        journey.archive_goal(archived, ARCHIVED),
        journey.restore_goal(archived, ARCHIVED),
        journey.pin_goal(active),
        journey.unpin_goal(active),
        journey.set_goal_pin_sort(active, 1),
    ] {
        assert_eq!(code(result), "module.off");
    }
    assert_eq!(journey.list_goals(None, ARCHIVED, true).unwrap().len(), 2);
    assert_eq!(pinned(&journey), [active]);
    assert_eq!(progress(&journey, active, ARCHIVED).target, 800.0);
}

// Ca 17: Truyện ở Lưu trữ hoặc không còn trong kho.
#[test]
fn goal_outlives_its_story() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let purged = seed_goal(
        &vault,
        "words",
        "day",
        GoalScope::Story(StoryId(Uuid::from_u128(0xDEAD))),
    );
    let archived_story = daily_goal(&journey, 500.0);
    vault
        .write(DbFile::Workspace, |tx| {
            archive(
                tx,
                &ArchiveOperation {
                    op_id: OpId::new(),
                    root_object_id: STORY.0,
                    reason: None,
                    now: END,
                },
                &[],
            )
        })
        .unwrap();

    for goal in [purged, archived_story] {
        assert_eq!(item(&journey, goal, ARCHIVED).target, 500.0);
        journey.archive_goal(goal, ARCHIVED).unwrap();
        assert_eq!(item(&journey, goal, ARCHIVED).state, GoalState::Archived);
        assert_eq!(progress(&journey, goal, "2026-12-19").target, 500.0);
        assert_eq!(progress(&journey, goal, ARCHIVED).target, 0.0);
        journey.restore_goal(goal, RESTORED).unwrap();
        assert_eq!(progress(&journey, goal, RESTORED).target, 500.0);
    }
}
