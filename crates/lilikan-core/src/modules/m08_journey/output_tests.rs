//! Ca nghiệm thu P-M95 trên kho thật: số đo từ bộ ghi N6, ngày và giờ đọc điều khiển được.

use super::super::{
    GoalScope, OutputAmounts, OutputDay, OutputDayStatus as Status, OutputQuery, OutputReport,
    OutputScope,
};
use super::goal_tests::{OTHER_STORY, STORY_SCOPE, VOLUME, seed_gap, seed_goal, seed_other_story};
use super::{
    DAY, DOC, DbFile, DocId, END, Journey, LIBRARY, MINUTE_MS, NEXT_DAY, START, STORY, Scope,
    SessionRecorder, Uuid, Vault, create_standalone, finish_session, fixture_session, observation,
    open_vault, params, record_typing, set_journey_feature,
};
use crate::{
    common::id::VolumeId,
    foundation::n6_framework::session_recorder::{Edit, EditPlace, TransactionKind},
};

const HOUR_MS: i64 = 60 * MINUTE_MS;
const DAY_MS: i64 = 24 * HOUR_MS;
/// 0 giờ ngày `DAY` ở UTC+07:00.
const DAY_START: i64 = START - 23 * HOUR_MS - 50 * MINUTE_MS;
const LATER: i64 = DAY_START + 10 * DAY_MS;
pub(super) const VOLUME_DOC: DocId = DocId(Uuid::from_u128(0x14));
pub(super) const OTHER_VOLUME: VolumeId = VolumeId(Uuid::from_u128(0x112));
const STORY_OUTPUT: OutputScope = OutputScope::Story(STORY);

fn query<'a>(
    scope: OutputScope,
    from: &'a str,
    to: &'a str,
    tz_offset_min: i32,
) -> OutputQuery<'a> {
    OutputQuery {
        scope,
        include_wiki: false,
        from,
        to,
        tz_offset_min,
    }
}

pub(super) fn read(
    journey: &Journey<'_>,
    scope: OutputScope,
    from: &str,
    to: &str,
) -> OutputReport {
    journey
        .output_by_day(query(scope, from, to, 420), LATER)
        .unwrap()
}

pub(super) fn day(journey: &Journey<'_>, scope: OutputScope, day: &str) -> OutputDay {
    let mut report = read(journey, scope, day, day);
    assert_eq!(report.days.len(), 1);
    assert_eq!(report.total, report.days[0].amounts);
    report.days.remove(0)
}

pub(super) fn amounts(words: i64, minutes: impl Into<Option<f64>>, sessions: i64) -> OutputAmounts {
    OutputAmounts {
        words: Some(words),
        minutes: minutes.into(),
        sessions: Some(sessions),
        ..OutputAmounts::default()
    }
}

fn type_words(vault: &Vault, edits: &[(DocId, Scope, i64, u32)]) {
    let mut recorder = SessionRecorder::open(vault).unwrap();
    for &(doc, scope, utc_ms, added) in edits {
        record_typing(&mut recorder, doc, scope, None, &[(utc_ms - START, added)]);
    }
    finish_session(&mut recorder);
}

pub(super) fn journal(vault: &Vault, sql: &str) {
    vault
        .write(DbFile::Journal, |tx| Ok(tx.execute_batch(sql)?))
        .unwrap();
}

// Nghiệm thu P-M95: viết 23:30 đến 00:30 chia chữ và phút ở nửa đêm, một phiên cho ngày đầu.
// Ngày tắt ghi trọn là chưa đo, không phải 0; tổng chỉ gồm ngày có đo.
#[test]
fn splits_output_at_midnight_and_leaves_an_unrecorded_day_empty() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let edits: Vec<_> = (0..=60)
        .map(|minute| {
            let added = match minute {
                0..30 => 3,
                30..60 => 2,
                _ => 0,
            };
            let at = START + (minute - 20) * MINUTE_MS;
            (DOC, Scope::Story(STORY), at, added)
        })
        .collect();
    type_words(&vault, &edits);
    let off = DAY_START + 2 * DAY_MS;
    seed_gap(&vault, "story", STORY.0, off, Some(off + DAY_MS));

    let report = read(&journey, STORY_OUTPUT, DAY, "2026-12-19");
    let expected = [
        (DAY, amounts(90, 30.0, 1), Status::Measured),
        (NEXT_DAY, amounts(60, 30.0, 0), Status::Measured),
        ("2026-12-18", OutputAmounts::default(), Status::Unmeasured),
        ("2026-12-19", amounts(0, 0.0, 0), Status::Measured),
    ];
    assert_eq!(
        report.days,
        expected.map(|(day, amounts, status)| OutputDay {
            day: day.into(),
            amounts,
            status
        })
    );
    assert_eq!(report.total, amounts(150, 60.0, 1));
    // Đọc riêng ngày sau vẫn thấy phần chữ của phiên bắt đầu hôm trước.
    assert_eq!(
        day(&journey, STORY_OUTPUT, NEXT_DAY).amounts,
        amounts(60, 30.0, 0)
    );
}

// Nghiệm thu P-M95: phiên bị ngắt thiếu căn cứ thời lượng chỉ làm rỗng phút, ở ngày đó và ở tổng.
#[test]
fn interrupted_session_loses_minutes_but_keeps_words() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let mut recorder = SessionRecorder::open(&vault).unwrap();
    record_typing(
        &mut recorder,
        DOC,
        Scope::Story(STORY),
        None,
        &[(0, 7), (30_000, 5)],
    );
    recorder.flush().unwrap();
    // Đổi theo P-G20: phiên đang mở có đủ chữ, phút và được tính là phiên.
    assert_eq!(
        day(&journey, STORY_OUTPUT, DAY).amounts,
        amounts(12, 0.5, 1)
    );
    drop(recorder);
    type_words(
        &vault,
        &[(DOC, Scope::Story(STORY), START + 12 * HOUR_MS, 8)],
    );

    for scope in [STORY_OUTPUT, OutputScope::All] {
        let report = read(&journey, scope, DAY, NEXT_DAY);
        assert_eq!(report.days[0].amounts, amounts(12, None, 1));
        assert_eq!(report.days[0].status, Status::Measured);
        assert_eq!(report.days[1].amounts, amounts(8, 0.0, 1));
        assert_eq!(report.total, amounts(20, None, 2));
    }
}

// Nghiệm thu P-M95: gõ 4, dán 10; nhập, xóa và hoàn tác cũng không phải chữ viết.
// Phiên chỉ dán không phải một phiên viết của phạm vi.
#[test]
fn counts_only_typed_words() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let mut recorder = SessionRecorder::open(&vault).unwrap();
    let mut edit = |at, scope, kind, added| {
        recorder.record_edit(
            observation(at),
            Edit {
                doc: DOC,
                place: EditPlace::Text(scope),
                version_id: None,
                kind,
                added,
                removed: 1,
            },
        );
    };
    edit(START, Scope::Story(STORY), TransactionKind::Typing, 4);
    for kind in [
        TransactionKind::Paste,
        TransactionKind::Import,
        TransactionKind::Undo,
        TransactionKind::Delete,
    ] {
        edit(START + 1, Scope::Story(STORY), kind, 10);
    }
    edit(
        START + 2,
        Scope::Story(OTHER_STORY),
        TransactionKind::Paste,
        10,
    );
    finish_session(&mut recorder);

    let typed = |scope| {
        let amounts = day(&journey, scope, DAY).amounts;
        (amounts.words, amounts.sessions)
    };
    assert_eq!(typed(STORY_OUTPUT), (Some(4), Some(1)));
    assert_eq!(typed(OutputScope::All), (Some(4), Some(1)));
    assert_eq!(typed(OutputScope::Story(OTHER_STORY)), (Some(0), Some(0)));
}

// Nghiệm thu P-M95: tắt một phút lúc 9 giờ không xóa 1.200 tiếng viết lúc 20 giờ.
// Khoảng tắt ở Quyển, dù trọn ngày, chỉ làm Truyện và Thư viện thiếu một phần.
#[test]
fn partial_gap_keeps_the_measured_words() {
    for (kind, id, length) in [
        ("story", STORY.0, MINUTE_MS),
        ("library", LIBRARY.0, MINUTE_MS),
        ("volume", VOLUME.0, DAY_MS),
    ] {
        let (_dir, vault) = open_vault();
        let journey = Journey::new(&vault, LIBRARY);
        let start = if length == DAY_MS {
            DAY_START
        } else {
            DAY_START + 9 * HOUR_MS
        };
        seed_gap(&vault, kind, id, start, Some(start + length));
        let at = DAY_START + 20 * HOUR_MS;
        type_words(
            &vault,
            &[
                (DOC, Scope::Story(STORY), at, 700),
                (DOC, Scope::Story(STORY), at + MINUTE_MS, 500),
            ],
        );
        for scope in [STORY_OUTPUT, OutputScope::All] {
            let day = day(&journey, scope, DAY);
            assert_eq!(day.status, Status::PartiallyMeasured, "{kind} {scope:?}");
            assert_eq!(day.amounts, amounts(1_200, 1.0, 1));
        }
    }
}

// Nghiệm thu P-M95: đang tắt từ 0 giờ, hỏi lúc 15 giờ là chưa đo, kể cả khi mốc N6 ghi bền
// còn chậm sau giờ hỏi; ngày mai là chưa tới. Hỏi đúng 0 giờ thì chưa thiếu gì.
#[test]
fn today_is_unmeasured_when_recording_has_been_off_since_midnight() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let gap = seed_gap(&vault, "library", LIBRARY.0, DAY_START, None);
    vault
        .write(DbFile::Journal, |tx| {
            tx.execute(
                "UPDATE act_unmeasured SET last_seen_utc_ms = ?1 WHERE gap_id = ?2",
                params![DAY_START + 15 * HOUR_MS - 4_000, gap.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let statuses =
        |now| {
            let report = journey
                .output_by_day(query(OutputScope::Standalone, DAY, NEXT_DAY, 420), now)
                .unwrap();
            assert!(report.days.iter().all(
                |day| day.status == Status::Measured || day.amounts == OutputAmounts::default()
            ));
            report.days.iter().map(|day| day.status).collect::<Vec<_>>()
        };

    assert_eq!(
        statuses(DAY_START + 15 * HOUR_MS),
        [Status::Unmeasured, Status::Upcoming]
    );
    assert_eq!(statuses(DAY_START), [Status::Measured, Status::Upcoming]);
    assert_eq!(
        statuses(DAY_START + DAY_MS + HOUR_MS),
        [Status::Unmeasured, Status::Unmeasured]
    );
}

// Nghiệm thu P-E34 phần 2 (đổi ca của P-M95): không có số nào thì hai khoảng nối nhau hay hở một phút
// đều là chưa đo.
#[test]
fn adjoining_gaps_without_amounts_leave_the_day_unmeasured() {
    for hole in [0, MINUTE_MS] {
        let (_dir, vault) = open_vault();
        let journey = Journey::new(&vault, LIBRARY);
        let noon = DAY_START + 12 * HOUR_MS;
        seed_gap(&vault, "story", STORY.0, noon + hole, Some(LATER));
        seed_gap(
            &vault,
            "library",
            LIBRARY.0,
            DAY_START - HOUR_MS,
            Some(noon),
        );
        for scope in [STORY_OUTPUT, OutputScope::All] {
            let day = day(&journey, scope, DAY);
            assert_eq!(day.status, Status::Unmeasured, "{hole} {scope:?}");
            assert_eq!(day.amounts, OutputAmounts::default());
        }
    }
}

fn seed_manual(vault: &Vault, day: &str, minutes: i64) {
    let story = STORY.0.simple();
    journal(
        vault,
        &format!(
            "INSERT INTO journey_manual_entries
                 (entry_id, day, minutes, work_kind, scope_kind, scope_id, created_utc_ms)
             VALUES (randomblob(16), '{day}', {minutes}, 'outline', 'story', X'{story}', 1);"
        ),
    );
}

// Nghiệm thu P-E34 phần 2, ca 1, 7: tắt ghi, chỉ mở app từ 21 đến 22 giờ. Ngày đó chưa đo và không
// làm trống tổng của kỳ.
#[test]
fn a_day_with_recording_off_and_nothing_written_is_unmeasured() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    type_words(&vault, &[(DOC, Scope::Story(STORY), START, 300)]);
    let evening = DAY_START + DAY_MS + 21 * HOUR_MS;
    seed_gap(&vault, "story", STORY.0, evening, Some(evening + HOUR_MS));

    let report = read(&journey, STORY_OUTPUT, DAY, "2026-12-22");
    assert_eq!(report.days.len(), 7);
    assert_eq!(report.days[0].amounts, amounts(300, 0.0, 1));
    assert_eq!(report.days[1].status, Status::Unmeasured);
    assert_eq!(report.days[1].amounts, OutputAmounts::default());
    assert_eq!(report.total, amounts(300, 0.0, 1));
}

// Nghiệm thu P-E34 phần 2, ca 2, 3, 4, 5, 8: có số thì đo một phần, kể cả ngày tắt trọn mà có bản
// ghi tay; khoảng tắt ở phạm vi con không làm ngày thành chưa đo.
#[test]
fn any_amount_keeps_a_day_with_a_gap_partially_measured() {
    let nine = DAY_START + 9 * HOUR_MS;
    let whole_day = (DAY_START, DAY_START + DAY_MS);
    let one_hour = (nine, nine + HOUR_MS);
    let partial = Status::PartiallyMeasured;
    for (case, gap, typed, manual, status, expected) in [
        (
            2,
            Some(("story", STORY.0, one_hour)),
            300,
            0,
            partial,
            amounts(300, 0.0, 1),
        ),
        (
            3,
            Some(("story", STORY.0, one_hour)),
            0,
            20,
            partial,
            amounts(0, 20.0, 0),
        ),
        (4, None, 0, 0, Status::Measured, amounts(0, 0.0, 0)),
        (
            5,
            Some(("volume", VOLUME.0, one_hour)),
            0,
            0,
            partial,
            amounts(0, 0.0, 0),
        ),
        (
            8,
            Some(("story", STORY.0, whole_day)),
            0,
            60,
            partial,
            amounts(0, 60.0, 0),
        ),
    ] {
        let (_dir, vault) = open_vault();
        let journey = Journey::new(&vault, LIBRARY);
        if let Some((kind, id, (start, end))) = gap {
            seed_gap(&vault, kind, id, start, Some(end));
        }
        if typed > 0 {
            let at = DAY_START + 8 * HOUR_MS;
            type_words(&vault, &[(DOC, Scope::Story(STORY), at, typed)]);
        }
        if manual > 0 {
            seed_manual(&vault, DAY, manual);
        }
        // `day` cũng kiểm tổng của kỳ một ngày bằng số của ngày đó.
        let day = day(&journey, STORY_OUTPUT, DAY);
        assert_eq!((day.status, day.amounts), (status, expected), "case {case}");
    }
}

// Nghiệm thu P-E34 phần 2, ca 6: hôm nay tắt ghi từ 9 giờ, tới 15 giờ chưa có số.
#[test]
fn today_without_amounts_is_unmeasured_once_recording_is_off() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let nine = DAY_START + 9 * HOUR_MS;
    seed_gap(&vault, "story", STORY.0, nine, None);
    let at = |now| {
        let report = journey
            .output_by_day(query(STORY_OUTPUT, DAY, DAY, 420), now)
            .unwrap();
        (report.days[0].status, report.total)
    };
    assert_eq!(
        at(DAY_START + 15 * HOUR_MS),
        (Status::Unmeasured, OutputAmounts::default())
    );
    assert_eq!(at(nine - HOUR_MS), (Status::Measured, amounts(0, 0.0, 0)));
}

// Nghiệm thu P-E34 phần 2, ca 9: phiên chỉ dán có dòng phút bằng 0, không phải có số. Phiên dừng
// ngang thiếu căn cứ phút thì vẫn là có số, dù cũng chỉ dán.
#[test]
fn a_pasted_session_is_not_an_amount_but_missing_minutes_are() {
    for (interrupted, status) in [
        (false, Status::Unmeasured),
        (true, Status::PartiallyMeasured),
    ] {
        let (_dir, vault) = open_vault();
        let journey = Journey::new(&vault, LIBRARY);
        seed_gap(
            &vault,
            "story",
            STORY.0,
            DAY_START + 9 * HOUR_MS,
            Some(DAY_START + 10 * HOUR_MS),
        );
        let mut recorder = SessionRecorder::open(&vault).unwrap();
        recorder.record_edit(
            observation(START),
            Edit {
                doc: DOC,
                place: EditPlace::Text(Scope::Story(STORY)),
                version_id: None,
                kind: TransactionKind::Paste,
                added: 10,
                removed: 0,
            },
        );
        if interrupted {
            recorder.flush().unwrap();
            drop(recorder);
            // Mở lại thì phiên dừng ngang được khép mà không có phút.
            drop(SessionRecorder::open(&vault).unwrap());
        } else {
            finish_session(&mut recorder);
        }
        let day = day(&journey, STORY_OUTPUT, DAY);
        assert_eq!(day.status, status, "interrupted {interrupted}");
        if interrupted {
            assert_eq!(day.amounts, amounts(0, None, 0));
        } else {
            assert_eq!(day.amounts, OutputAmounts::default());
        }
    }
}

// Nghiệm thu P-E34 phần 2, ca 10: phút của Quyển luôn trống nên không tính là có số; bản ghi tay cũng
// không tính. Có gõ thì đo một phần.
#[test]
fn empty_volume_minutes_are_not_an_amount() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    seed_volume_docs(&vault);
    for start in [DAY_START, DAY_START + DAY_MS] {
        let nine = start + 9 * HOUR_MS;
        seed_gap(&vault, "story", STORY.0, nine, Some(nine + HOUR_MS));
    }
    seed_manual(&vault, DAY, 20);
    let at = DAY_START + DAY_MS + 8 * HOUR_MS;
    type_words(&vault, &[(VOLUME_DOC, Scope::Story(STORY), at, 40)]);

    let report = read(&journey, OutputScope::Volume(VOLUME), DAY, NEXT_DAY);
    assert_eq!(report.days[0].status, Status::Unmeasured);
    assert_eq!(report.days[0].amounts, OutputAmounts::default());
    assert_eq!(report.days[1].status, Status::PartiallyMeasured);
    assert_eq!(report.days[1].amounts, amounts(40, None, 1));
    assert_eq!(report.total, amounts(40, None, 1));
}

pub(super) fn seed_volume_docs(vault: &Vault) -> (DocId, DocId) {
    let (chapter_doc, draft) = (
        create_standalone(vault, "Bản thảo của Quyển 1"),
        create_standalone(vault, "Bản thảo của Quyển 2"),
    );
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO objects
                 (object_id, kind, owner_part, owner_scope_id, created_utc_ms, updated_utc_ms)
                 VALUES (?1, 'volume', 'n2_library', ?2, 1, 1)",
                params![OTHER_VOLUME.to_bytes(), STORY.to_bytes()],
            )?;
            tx.execute(
                "INSERT INTO volumes (volume_id, story_id, title, sort_key, created_utc_ms)
                 VALUES (?1, ?2, 'Quyển 3', 'c', 1)",
                params![OTHER_VOLUME.to_bytes(), STORY.to_bytes()],
            )?;
            for (doc, volume) in [(chapter_doc, VOLUME), (draft, OTHER_VOLUME)] {
                tx.execute(
                    "DELETE FROM doc_placements WHERE doc_id = ?1",
                    [doc.to_bytes()],
                )?;
                tx.execute(
                    "INSERT INTO doc_placements (context_id, doc_id, scope_id, volume_id, sort_key)
                     VALUES (?1, ?2, ?3, ?4, 'a')",
                    params![
                        Uuid::from_u128(0x11).as_bytes(),
                        doc.to_bytes(),
                        STORY.to_bytes(),
                        volume.to_bytes()
                    ],
                )?;
            }
            Ok(())
        })
        .unwrap();
    (chapter_doc, draft)
}

// Nghiệm thu P-M95: một phiên gõ 100 ở Quyển này (Chương 80, bản thảo 20), 50 ở Quyển kia.
// Chương dời đi thì số đi theo. Phút theo Quyển luôn rỗng.
#[test]
fn volumes_count_the_docs_they_hold_now() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let (own_draft, other_draft) = seed_volume_docs(&vault);
    let story = Scope::Story(STORY);
    type_words(
        &vault,
        &[
            (VOLUME_DOC, story, START, 80),
            (own_draft, story, START + 1_000, 20),
            (other_draft, story, START + 2_000, 50),
            (DOC, story, START + 3_000, 5),
        ],
    );
    let volume = |id| day(&journey, OutputScope::Volume(id), DAY).amounts;

    assert_eq!(volume(VOLUME), amounts(100, None, 1));
    assert_eq!(volume(OTHER_VOLUME), amounts(50, None, 1));
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE chapter_placements SET volume_id = ?1 WHERE volume_id = ?2",
                params![OTHER_VOLUME.to_bytes(), VOLUME.to_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    assert_eq!(volume(VOLUME), amounts(20, None, 1));
    assert_eq!(volume(OTHER_VOLUME), amounts(130, None, 1));
    let missing = VolumeId(Uuid::from_u128(0x999));
    let error = journey
        .output_by_day(query(OutputScope::Volume(missing), DAY, DAY, 420), LATER)
        .unwrap_err();
    assert_eq!(error.code, "notfound.object");
}

// Nghiệm thu P-M95: Quyển nhận khoảng tắt của chính nó, của Truyện chứa nó và của Thư viện;
// bản thảo độc lập chỉ nhận của Thư viện.
#[test]
fn scopes_inherit_gaps_only_from_their_parents() {
    for (kind, id, volume, standalone) in [
        ("volume", VOLUME.0, true, false),
        ("story", STORY.0, true, false),
        ("library", LIBRARY.0, true, true),
        ("story", OTHER_STORY.0, false, false),
        ("volume", OTHER_VOLUME.0, false, false),
    ] {
        let (_dir, vault) = open_vault();
        let journey = Journey::new(&vault, LIBRARY);
        seed_gap(&vault, kind, id, DAY_START, Some(DAY_START + DAY_MS));
        for (scope, off) in [
            (OutputScope::Volume(VOLUME), volume),
            (OutputScope::Standalone, standalone),
        ] {
            let expected = if off {
                Status::Unmeasured
            } else {
                Status::Measured
            };
            assert_eq!(
                day(&journey, scope, DAY).status,
                expected,
                "{kind} {scope:?}"
            );
        }
    }
}

// Nghiệm thu P-M95: bắt đầu ở Truyện A rồi sang gõ ở Truyện B và hai bản thảo độc lập.
#[test]
fn one_session_counts_in_every_scope_it_was_typed_in() {
    let (_dir, vault) = open_vault();
    seed_other_story(&vault);
    let journey = Journey::new(&vault, LIBRARY);
    let goal = seed_goal(&vault, "sessions", "day", GoalScope::Story(OTHER_STORY));
    let drafts = [
        create_standalone(&vault, "1"),
        create_standalone(&vault, "2"),
    ];
    let other = DocId::new();
    let minute = |n: i64| START - HOUR_MS + n * MINUTE_MS;
    type_words(
        &vault,
        &[
            (DOC, Scope::Story(STORY), minute(0), 1),
            (DOC, Scope::Story(STORY), minute(1), 1),
            (other, Scope::Story(OTHER_STORY), minute(3), 10),
            (other, Scope::Story(OTHER_STORY), minute(4), 10),
            (drafts[0], Scope::Standalone(drafts[0]), minute(6), 100),
            (drafts[0], Scope::Standalone(drafts[0]), minute(7), 100),
            (drafts[1], Scope::Standalone(drafts[1]), minute(9), 100),
            (drafts[1], Scope::Standalone(drafts[1]), minute(10), 100),
        ],
    );

    for (scope, expected) in [
        (STORY_OUTPUT, amounts(2, 1.0, 1)),
        (OutputScope::Story(OTHER_STORY), amounts(20, 1.0, 1)),
        (OutputScope::Standalone, amounts(400, 2.0, 1)),
        (OutputScope::All, amounts(422, 4.0, 1)),
    ] {
        assert_eq!(day(&journey, scope, DAY).amounts, expected, "{scope:?}");
    }
    // Mục tiêu viết đếm theo nơi phiên bắt đầu nên Truyện B không có phiên nào.
    let started = journey.read_goal_progress(goal, DAY, 420).unwrap().days[0].value;
    assert_eq!(started, Some(0.0));
}

// Nghiệm thu P-M95: phút của ngày không có khoảng tắt khớp Mục tiêu viết, gồm phiên đã tách
// phạm vi, phiên cũ chưa tách, số đã gộp khi không còn phiên, bản ghi tay và ngày thiếu căn cứ.
#[test]
fn minutes_match_goal_progress_on_days_without_gaps() {
    let (_dir, vault) = open_vault();
    seed_other_story(&vault);
    let journey = Journey::new(&vault, LIBRARY);
    let other = DocId::new();
    let edits: Vec<_> = (0..40)
        .map(|n| {
            let (doc, scope) = if n < 15 {
                (DOC, STORY)
            } else {
                (other, OTHER_STORY)
            };
            (doc, Scope::Story(scope), START + n * MINUTE_MS / 2, 1)
        })
        .collect();
    type_words(&vault, &edits);
    let old = fixture_session(&vault, "writing", START, Some(END));
    let unknown = fixture_session(&vault, "writing", START, Some(END));
    let hex = |id: Uuid| format!("X'{}'", id.simple());
    let (old, unknown) = (hex(old), hex(unknown));
    let (story, other_story, volume) = (hex(STORY.0), hex(OTHER_STORY.0), hex(VOLUME.0));
    journal(
        &vault,
        &format!(
            "INSERT INTO act_session_day_totals VALUES
                 ({old}, '2026-12-16', 90000), ({old}, '2026-12-18', 45000),
                 ({old}, '2026-12-14', 60000), ({unknown}, '2026-12-14', NULL),
                 ({unknown}, '2026-12-18', 1000);
             INSERT INTO act_daily_totals (day, scope_kind, scope_id, active_min, rule_version)
             VALUES ('2026-12-15', 'story', {story}, 25, 1), ('2026-12-15', 'all', x'', 40, 1);
             UPDATE act_daily_totals SET active_min = 999 WHERE day = '2026-12-16';
             INSERT INTO journey_manual_entries
                 (entry_id, day, minutes, work_kind, scope_kind, scope_id, created_utc_ms)
             VALUES (randomblob(16), '2026-12-16', 30, 'outline', 'story', {story}, 1),
                    (randomblob(16), '2026-12-16', 7, 'outline', 'story', {other_story}, 1),
                    (randomblob(16), '2026-12-19', 20, 'outline', 'volume', {volume}, 1),
                    (randomblob(16), '2026-12-19', 5, 'outline', 'all', NULL, 1),
                    (randomblob(16), '2026-12-14', 9, 'outline', 'story', {story}, 1);"
        ),
    );

    for (goal_scope, scope) in [
        (STORY_SCOPE, STORY_OUTPUT),
        (GoalScope::All, OutputScope::All),
        (
            GoalScope::Story(OTHER_STORY),
            OutputScope::Story(OTHER_STORY),
        ),
    ] {
        let goal = seed_goal(&vault, "minutes", "week", goal_scope);
        let week = journey.read_goal_progress(goal, DAY, 420).unwrap();
        let report = read(&journey, scope, &week.start_day, &week.end_day);
        let expected: Vec<_> = week.days.iter().map(|day| (&day.day, day.value)).collect();
        let actual: Vec<_> = report
            .days
            .iter()
            .map(|day| (&day.day, day.amounts.minutes))
            .collect();
        assert_eq!(actual, expected, "{scope:?}");
    }
    let minutes = |scope, on| day(&journey, scope, on).amounts.minutes;
    assert_eq!(minutes(STORY_OUTPUT, DAY), Some(7.0 + 1.5 + 30.0));
    assert_eq!(minutes(STORY_OUTPUT, "2026-12-15"), Some(25.0));
    assert_eq!(minutes(STORY_OUTPUT, "2026-12-14"), None);
    assert_eq!(minutes(STORY_OUTPUT, "2026-12-19"), Some(20.0));
    assert_eq!(minutes(OutputScope::Standalone, DAY), Some(0.0));
}

// Nghiệm thu P-M95: dòng đếm cũ không có phạm vi lấy phạm vi của phiên.
#[test]
fn legacy_counts_use_the_scope_of_their_session() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let draft = create_standalone(&vault, "Bản thảo");
    type_words(&vault, &[(DOC, Scope::Story(STORY), START, 11)]);
    type_words(&vault, &[(draft, Scope::Standalone(draft), START, 13)]);
    journal(
        &vault,
        "UPDATE act_counts SET scope_kind = NULL, scope_id = NULL",
    );
    let typed = |scope| {
        let amounts = day(&journey, scope, DAY).amounts;
        (amounts.words, amounts.sessions)
    };

    assert_eq!(typed(STORY_OUTPUT), (Some(11), Some(1)));
    assert_eq!(typed(OutputScope::Standalone), (Some(13), Some(1)));
    assert_eq!(typed(OutputScope::All), (Some(24), Some(2)));
    assert_eq!(typed(OutputScope::Story(OTHER_STORY)), (Some(0), Some(0)));
}

// Nghiệm thu P-M95: đổi múi giờ giữa phiên. Ngày của số đo giữ như lúc ghi, `tz_offset_min` và
// `now` chỉ dời hôm nay.
#[test]
fn reading_zone_moves_today_but_not_recorded_days() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let mut recorder = SessionRecorder::open(&vault).unwrap();
    // 00:10 ngày 17 ở UTC+7, rồi 13:11 ngày 16 ở UTC-4.
    for (at, tz_offset_min, added) in [(20, 420, 3), (21, -240, 5)] {
        let mut at = observation(START + at * MINUTE_MS);
        at.tz_offset_min = tz_offset_min;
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

    assert_eq!(
        day(&journey, STORY_OUTPUT, DAY).amounts,
        amounts(5, 0.0, 0),
        "a session that starts on the next local day still owns these words"
    );
    let read = |offset| {
        journey
            .output_by_day(query(STORY_OUTPUT, DAY, NEXT_DAY, offset), START + HOUR_MS)
            .unwrap()
            .days
            .iter()
            .map(|day| (day.amounts.words, day.status))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        read(420),
        [(Some(5), Status::Measured), (Some(3), Status::Measured)]
    );
    assert_eq!(
        read(0),
        [(Some(5), Status::Measured), (None, Status::Upcoming)]
    );
}

// Nghiệm thu P-M95: biên của khoảng ngày; tắt Hành trình viết vẫn đọc được phần đã ghi.
#[test]
fn checks_the_range_and_reads_while_the_module_is_off() {
    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    type_words(&vault, &[(DOC, Scope::Story(STORY), START, 11)]);
    set_journey_feature(&vault, false);

    for (from, to, field) in [
        (NEXT_DAY, DAY, "to"),
        ("2026-01-01", "2027-01-02", "to"),
        ("2026-02-30", DAY, "from"),
        (DAY, "16/12/2026", "to"),
    ] {
        let error = journey
            .output_by_day(query(STORY_OUTPUT, from, to, 420), LATER)
            .unwrap_err();
        assert_eq!(error.code, "input.invalid", "{from} {to}");
        assert_eq!(error.fields.unwrap()[0].field, field);
    }
    let year = read(&journey, STORY_OUTPUT, "2026-01-01", "2027-01-01");
    assert_eq!(year.days.len(), 366);
    assert_eq!(year.total, amounts(11, 0.0, 1));
}

// Nghiệm thu P-M95: 10.000 phiên, số câu SQL không theo số ngày. Ngưỡng 300 ms cho kỳ 7 ngày
// chỉ xét ở bản phát hành; số đo của 366 ngày ghi ở Bàn giao của phiếu.
#[test]
fn ten_thousand_sessions_use_a_fixed_number_of_queries() {
    use rusqlite::trace::TraceEventCodes;
    use std::{cell::Cell, time::Instant};
    thread_local! {static COUNT: Cell<usize> = const { Cell::new(0) };}

    let (_dir, vault) = open_vault();
    let journey = Journey::new(&vault, LIBRARY);
    let (story, doc) = (STORY.0.simple(), VOLUME_DOC.0.simple());
    journal(
        &vault,
        &format!(
            "CREATE TEMP TABLE seeds AS
             WITH RECURSIVE n(i) AS (SELECT 0 UNION ALL SELECT i + 1 FROM n WHERE i < 9999)
             SELECT i, randomblob(16) AS id, date('2026-01-01', (i % 366) || ' days') AS day FROM n;
             INSERT INTO act_sessions (session_id, session_kind, source_code, started_utc_ms,
                 ended_utc_ms, local_day, tz_offset_min, rule_version, scope_id, doc_id)
             SELECT id, 'writing', 'auto', 1, 2, day, 420, 1, X'{story}', X'{doc}' FROM seeds;
             INSERT INTO act_session_day_totals SELECT id, day, 60000 FROM seeds;
             INSERT INTO act_session_day_scope_totals
             SELECT id, day, 'story', X'{story}', 60000 FROM seeds;
             WITH RECURSIVE batch(n) AS (SELECT 0 UNION ALL SELECT n + 1 FROM batch WHERE n < 29)
             INSERT INTO act_counts (session_id, batch_seq, item_no, day, txn_kind, added,
                 rule_version, doc_id, scope_kind, scope_id)
             SELECT id, n, 0, day, 'typing', 2, 1, X'{doc}', 'story', X'{story}'
             FROM seeds CROSS JOIN batch;
             DROP TABLE seeds;"
        ),
    );
    let now = DAY_START + 60 * DAY_MS;
    let measure = |scope, from: &str, to: &str| {
        vault
            .read(DbFile::Journal, |conn| {
                COUNT.set(0);
                conn.trace_v2(
                    TraceEventCodes::SQLITE_TRACE_STMT,
                    Some(|_| COUNT.set(COUNT.get() + 1)),
                );
                let clock = Instant::now();
                let report = journey.read_output(conn, query(scope, from, to, 420), now)?;
                let elapsed = clock.elapsed();
                conn.trace_v2(TraceEventCodes::empty(), None);
                Ok((COUNT.get(), elapsed, report))
            })
            .unwrap()
    };
    for scope in [
        STORY_OUTPUT,
        OutputScope::All,
        OutputScope::Volume(VOLUME),
        OutputScope::Standalone,
    ] {
        let (week_queries, week_time, week) = measure(scope, "2026-06-01", "2026-06-07");
        let (year_queries, _, year) = measure(scope, "2026-01-01", "2027-01-01");
        assert!(week_queries > 0);
        assert_eq!(week_queries, year_queries, "{scope:?}");
        if scope != OutputScope::Standalone {
            assert_eq!(year.total.words, Some(600_000));
            assert_eq!(year.total.sessions, Some(10_000));
            let in_week = week.total.sessions.unwrap();
            assert_eq!(week.total.words, Some(in_week * 60));
        }
        if !cfg!(debug_assertions) {
            assert!(week_time.as_millis() < 300, "{scope:?} took {week_time:?}");
        }
    }
}
