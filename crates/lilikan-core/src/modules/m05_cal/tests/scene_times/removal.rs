//! Nghiệm thu P-M97 trên kho thật: bỏ lịch đang dùng, ẩn liên kết, khôi phục.
use super::*;
use crate::foundation::n1_vault::archive::{self, ArchiveOperation};

/// Ngày trong tháng Giêng năm 1 theo lịch `calendar`.
fn day(calendar: Uuid, d: i64) -> Value {
    json!(["at", calendar, {"nam": 1, "thang": 1, "ngay": d}])
}
fn shown_as(start: Value, calendar: Uuid) -> Option<SceneTimeInput> {
    input(start, None).map(|time| SceneTimeInput {
        shown_calendar_id: Some(calendar),
        ..time
    })
}
fn archived() -> (String, String, String) {
    text(("notfound.archived", "", ""))
}

impl Case {
    fn calendar(&self, code: &str) -> Uuid {
        self.run(|t| add(t, self.story, code))
    }
    fn write<T>(&self, f: impl FnOnce(&Transaction) -> Result<T>) -> Result<T> {
        self.vault().write(DbFile::Workspace, f)
    }
    fn preview(&self, calendar: Uuid) -> Result<CalendarRemovalPreview> {
        self.write(|t| preview_calendar_removal(t, calendar))
    }
    fn try_remove(&self, op: OpId, calendar: Uuid, seen: &str) -> Result<()> {
        self.write(|t| remove_calendar(t, op, calendar, seen, 70))
    }
    fn remove(&self, calendar: Uuid) {
        let seen = self.preview(calendar).unwrap().seen;
        self.try_remove(OpId::new(), calendar, &seen).unwrap()
    }
    fn try_restore(&self, calendar: Uuid) -> Result<()> {
        self.write(|t| restore_calendar(t, OpId::new(), calendar, 80))
    }
    fn restore(&self, calendar: Uuid) {
        self.try_restore(calendar).unwrap()
    }
    fn shown(&self, scenes: &[Uuid]) -> Vec<Option<Uuid>> {
        scenes.iter().map(|&s| self.view(s).calendar_id).collect()
    }
    /// Phút và mốc của cảnh, tức mọi thứ không được đổi khi bỏ hay khôi phục lịch.
    fn moments(&self, scenes: &[Uuid]) -> Vec<SceneTimeView> {
        let mut views: Vec<_> = scenes.iter().map(|&s| self.view(s)).collect();
        views.iter_mut().for_each(|view| {
            view.calendar_id = None;
            view.calendar_link_hidden = false;
        });
        views
    }
    /// Mọi bảng mà một lượt bị từ chối không được đụng tới.
    fn all(&self) -> Vec<Vec<Vec<rusqlite::types::Value>>> {
        let tables = [
            "cal_scene_times",
            "cal_calendars",
            "cal_levels",
            "cal_events",
            "cal_event_placements",
            "cal_story_origins",
            "objects",
            "archive_ops",
            "review_queue",
            "core_events",
        ];
        self.run(|t| tables.map(|table| rows(t, table))).into()
    }
    /// Chạy một lượt phải bị từ chối và kiểm kho giữ nguyên.
    fn refused<T: std::fmt::Debug>(&self, f: impl FnOnce(&Transaction) -> Result<T>) -> AppError {
        let before = self.all();
        let error = self.write(f).unwrap_err();
        assert_eq!(self.all(), before, "a refused write must change nothing");
        error
    }
    fn lifecycle(&self, id: Uuid, archive: bool) {
        let request = ArchiveOperation {
            op_id: OpId::new(),
            root_object_id: id,
            reason: None,
            now: 60,
        };
        self.write(|t| {
            if archive {
                archive::archive(t, &request, &[])
            } else {
                archive::restore(t, &request, |_, _| Ok(()))
            }
        })
        .unwrap()
    }
}

// Nghiệm thu P-M97: 1
#[test]
fn ten_scenes_from_the_goal() {
    let mut c = Case::new(false, true);
    let s = c.scenes(10);
    let calendar = c.calendar("amduong");
    for (&scene, d) in s.iter().zip(1..) {
        c.set(scene, day(calendar, d), None);
    }
    let times = c.moments(&s);
    let raw = |c: &Case| {
        c.run(|t| {
            rows(
                t,
                "(SELECT scene_id,start_mark,end_mark,start_world_min,end_world_min,
                         shown_calendar_id,updated_utc_ms FROM cal_scene_times)",
            )
        })
    };
    let before = raw(&c);
    let changed = c.run(|t| count(t, EVENTS));
    assert_eq!(c.preview(calendar).unwrap().scene_count, 10);

    c.remove(calendar);
    c.reopen();
    assert_eq!(c.shown(&s), [None; 10]);
    assert_eq!(c.moments(&s), times);
    assert_eq!(raw(&c), before, "only the hidden flag may change");
    assert_eq!(c.run(|t| count(t, EVENTS)), changed + 1);
    // Lịch ở Lưu trữ vẫn đọc và quy đổi được.
    assert!(c.write(|t| load_calendar(t, calendar)).is_ok());

    c.restore(calendar);
    c.reopen();
    assert_eq!(c.shown(&s), [Some(calendar); 10]);
    assert_eq!(c.moments(&s), times);
    assert_eq!(raw(&c), before);
    assert_eq!(c.run(|t| count(t, EVENTS)), changed + 2);
    let lifecycle =
        |kind: &str| c.run(|t| count(t, &format!("core_events WHERE event_kind='object.{kind}'")));
    assert_eq!((lifecycle("archived"), lifecycle("restored")), (1, 1));
}

// Nghiệm thu P-M97: 2
#[test]
fn a_changed_story_needs_a_new_preview() {
    let c = Case::new(false, true);
    let s = c.scenes(3);
    let calendar = c.calendar("greg");
    c.set(s[0], day(calendar, 1), None);
    c.set(s[1], day(calendar, 2), None);
    let stale = |seen: &str| {
        c.refused(|t| remove_calendar(t, OpId::new(), calendar, seen, 70))
            .code
    };

    let first = c.preview(calendar).unwrap();
    c.set(s[2], day(calendar, 3), None);
    assert_eq!(stale(&first.seen), "conflict.stale");

    // Một cảnh thêm, một cảnh bớt: số đếm như cũ.
    let second = c.preview(calendar).unwrap();
    c.clear(s[2]);
    c.start(s[0], 5);
    c.set(s[2], day(calendar, 3), None);
    c.set(s[0], day(calendar, 1), None);
    c.clear(s[1]);
    c.set(s[1], day(calendar, 2), None);
    assert_eq!(c.preview(calendar).unwrap().scene_count, second.scene_count);
    assert_eq!(stale(&second.seen), "conflict.stale");

    let third = c.preview(calendar).unwrap();
    c.clear(s[2]);
    let swapped = c.preview(calendar).unwrap();
    assert_eq!((third.scene_count, swapped.scene_count), (3, 2));
    c.set(s[2], day(calendar, 9), None);
    c.clear(s[1]);
    assert_eq!(c.preview(calendar).unwrap().scene_count, 2);
    assert_eq!(stale(&swapped.seen), "conflict.stale");

    // Đổi tên lịch không làm cũ lượt xem trước.
    let last = c.preview(calendar).unwrap();
    c.write(|t| edit_basic(t, calendar, BasicEdit::Rename("B"), 60))
        .unwrap();
    assert_eq!(c.preview(calendar).unwrap(), last);
    c.try_remove(OpId::new(), calendar, &last.seen).unwrap();
}

// Nghiệm thu P-M97: 3
#[test]
fn a_scene_moved_to_minutes_does_not_come_back() {
    let c = Case::new(false, true);
    let s = c.scenes(10);
    let calendar = c.calendar("amduong");
    for (&scene, d) in s.iter().zip(1..) {
        c.set(scene, day(calendar, d), None);
    }
    c.remove(calendar);
    c.start(s[4], 777);
    assert_eq!(c.shown(&s), [None; 10]);

    c.restore(calendar);
    let mut expected = [Some(calendar); 10];
    expected[4] = None;
    assert_eq!(c.shown(&s), expected);
    let view = c.view(s[4]);
    assert_eq!(view.start_world_min, Some(777.));
    assert_eq!(view.start_mark, Some(MarkJson(json!(["w", 777]))));
}

// Nghiệm thu P-M97: 4
#[test]
fn an_archived_calendar_takes_no_new_marks() {
    let c = Case::new(true, true);
    let s = c.scenes(2);
    let calendar = c.calendar("greg");
    c.set(s[0], day(calendar, 1), None);
    let event = c
        .write(|t| create_event(t, OpId::new(), c.context, "Trận", None, 5))
        .unwrap();
    c.remove(calendar);

    let mark = || Mark::At {
        calendar_id: calendar,
        position: [("nam".into(), 1)].into(),
    };
    assert_eq!(c.fails(s[1], input(day(calendar, 2), None)), archived());
    assert_eq!(c.fails(s[0], input(day(calendar, 2), None)), archived());
    assert_eq!(
        c.fails(s[0], input(day(calendar, 1), Some(day(calendar, 2)))),
        archived()
    );
    let time = EventTime {
        start: mark(),
        end: None,
        start_length_min: None,
        end_length_min: None,
    };
    let refused = c.refused(|t| set_event_time(t, c.context, event, Some(time), 90));
    assert_eq!(refused.code, "notfound.archived");
    for origins in [
        StoryOrigins {
            world_start: Some(mark()),
            ..Default::default()
        },
        StoryOrigins {
            narrator: Some(mark()),
            ..Default::default()
        },
    ] {
        let refused =
            c.refused(|t| set_story_origins(t, &c.timeline, StoryId(c.story), origins, 90));
        assert_eq!(refused.code, "notfound.archived");
    }

    c.restore(calendar);
    c.set(s[1], day(calendar, 2), None);
    assert_eq!(c.shown(&s), [Some(calendar); 2]);
}

// Nghiệm thu P-M97: 5
#[test]
fn an_unused_calendar_hides_nothing() {
    let c = Case::new(false, true);
    let s = c.scenes(2);
    let (unused, other) = (c.calendar("greg"), c.calendar("amduong"));
    c.set(s[0], day(other, 1), None);
    c.start(s[1], 5);
    let before = c.run(|t| rows(t, "cal_scene_times"));
    let events = c.run(|t| count(t, EVENTS));
    assert_eq!(c.preview(unused).unwrap().scene_count, 0);
    c.remove(unused);
    assert_eq!(c.run(|t| rows(t, "cal_scene_times")), before);
    assert_eq!(c.run(|t| count(t, EVENTS)), events + 1);
    assert_eq!(c.preview(unused).unwrap_err().code, "notfound.archived");
    assert_eq!(
        c.preview(Uuid::new_v4()).unwrap_err().code,
        "notfound.object"
    );
}

// Nghiệm thu P-M97: 6
#[test]
fn sending_again_does_nothing() {
    let c = Case::new(false, true);
    let s = c.scenes(2);
    let calendar = c.calendar("greg");
    for &scene in &s {
        c.set(scene, day(calendar, 1), None);
    }
    let seen = c.preview(calendar).unwrap().seen;
    let removal = OpId::new();
    c.try_remove(removal, calendar, &seen).unwrap();
    let after = c.all();
    // Lượt gửi lại nhận ra trước khi so `seen`, nên `seen` nào cũng được.
    c.try_remove(removal, calendar, &seen).unwrap();
    c.try_remove(removal, calendar, "").unwrap();
    assert_eq!(c.all(), after);
    assert_eq!(
        c.refused(|t| remove_calendar(t, OpId::new(), calendar, &seen, 71))
            .code,
        "notfound.archived"
    );

    let restoring = OpId::new();
    let restore = || c.write(|t| restore_calendar(t, restoring, calendar, 80));
    restore().unwrap();
    let restored = c.all();
    restore().unwrap();
    // Lượt bỏ cũ đến muộn: lịch đang dùng và các cảnh vẫn hiện theo lịch.
    c.try_remove(removal, calendar, &seen).unwrap();
    assert_eq!(c.all(), restored);
    assert_eq!(c.shown(&s), [Some(calendar); 2]);

    // Lượt khôi phục cũ đến muộn sau một lượt bỏ mới.
    c.remove(calendar);
    let removed = c.all();
    restore().unwrap();
    assert_eq!(c.all(), removed);
    assert_eq!(c.shown(&s), [None; 2]);
}

// Nghiệm thu P-M97: 7
#[test]
fn many_scenes_take_one_write() {
    let statements = |n: usize| {
        let c = Case::new(false, true);
        let s = c.scenes(n);
        let calendar = c.calendar("greg");
        c.run(|t| {
            let mut q = t
                .prepare(
                    "INSERT INTO cal_scene_times(context_id,scene_id,start_mark,start_world_min,
                                                 shown_calendar_id,updated_utc_ms)
                     VALUES(?1,?2,json_array('w',?3),?3,?4,1)",
                )
                .unwrap();
            for (i, id) in s.iter().enumerate() {
                q.execute(params![
                    c.context.to_bytes(),
                    id.as_bytes(),
                    i as i64,
                    calendar.as_bytes()
                ])
                .unwrap();
            }
        });
        let hidden = || c.run(|t| count(t, "cal_scene_times WHERE calendar_link_hidden=1"));
        let measure = |action: &dyn Fn(&Transaction)| {
            c.run(|t| {
                STATEMENTS.set(0);
                t.trace_v2(
                    TraceEventCodes::SQLITE_TRACE_STMT,
                    Some(|_| STATEMENTS.set(STATEMENTS.get() + 1)),
                );
                action(t);
                t.trace_v2(TraceEventCodes::empty(), None);
                STATEMENTS.get()
            })
        };
        let preview = c.preview(calendar).unwrap();
        assert_eq!(preview.scene_count as usize, n);
        let read = measure(&|t| {
            preview_calendar_removal(t, calendar).unwrap();
        });
        let removed =
            measure(&|t| remove_calendar(t, OpId::new(), calendar, &preview.seen, 70).unwrap());
        assert_eq!(hidden() as usize, n);
        let restored = measure(&|t| restore_calendar(t, OpId::new(), calendar, 80).unwrap());
        assert_eq!(hidden(), 0);
        [read, removed, restored]
    };
    assert_eq!(statements(3000), statements(3));
}

// Nghiệm thu P-M97: 8
#[test]
fn a_new_calendar_blocks_the_old_one() {
    let c = Case::new(false, true);
    let s = c.scenes(1);
    let old = c.calendar("greg");
    c.set(s[0], day(old, 1), None);
    c.remove(old);
    let new = c.calendar("amduong");
    let error = c.refused(|t| restore_calendar(t, OpId::new(), old, 80));
    assert_eq!(
        (error.code.as_str(), error.detail),
        ("conflict.state", Some(new.to_string()))
    );
    assert_eq!(c.shown(&s), [None]);

    c.remove(new);
    c.restore(old);
    assert_eq!(c.shown(&s), [Some(old)]);
    // Khôi phục một lịch không ở Lưu trữ cũng bị từ chối.
    let error = c.refused(|t| restore_calendar(t, OpId::new(), old, 81));
    assert_eq!(error.code, "conflict.state");
}

// Nghiệm thu P-M97: 9
#[test]
fn an_archived_calendar_is_read_only() {
    let c = Case::new(false, true);
    let calendar = c.calendar("greg");
    c.remove(calendar);
    let edits = [
        BasicEdit::Rename("B"),
        // Tên đang có: vẫn bị từ chối, không coi là không đổi.
        BasicEdit::Rename("A"),
        BasicEdit::RenameLevel("thang", "Moon"),
        BasicEdit::SetEvenN("ngay", 20.),
        BasicEdit::SetAnchor(9.),
    ];
    for edit in edits {
        let error = c.refused(|t| edit_basic(t, calendar, edit, 90));
        assert_eq!(error.code, "notfound.archived");
    }
    for code in ["greg", "amduong"] {
        let error = c.refused(|t| rebuild_from_template(t, calendar, code, 90));
        assert_eq!(error.code, "notfound.archived");
    }
    c.restore(calendar);
    c.write(|t| edit_basic(t, calendar, BasicEdit::Rename("B"), 91))
        .unwrap();
}

// Nghiệm thu P-M97: 10
#[test]
fn editing_only_the_end_keeps_the_hidden_link() {
    let c = Case::new(false, true);
    let s = c.scenes(2);
    let calendar = c.calendar("greg");
    c.set(s[0], day(calendar, 1), None);
    c.try_set(s[1], shown_as(json!(["w", 7]), calendar))
        .unwrap();
    assert_eq!(c.shown(&s), [Some(calendar); 2]);
    c.remove(calendar);

    let starts = [day(calendar, 1), json!(["w", 7])];
    for end in [Some(json!(["w", 9000])), Some(json!(["w", 9500])), None] {
        for (&scene, start) in s.iter().zip(&starts) {
            c.set(scene, start.clone(), end.clone());
        }
        assert_eq!(c.shown(&s), [None; 2]);
    }
    for (&scene, start) in s.iter().zip(&starts) {
        c.set(scene, start.clone(), Some(json!(["w", 9000])));
    }
    c.restore(calendar);
    assert_eq!(c.shown(&s), [Some(calendar); 2]);
    assert_eq!(c.view(s[1]).end_world_min, Some(9000.));
}

// Nghiệm thu P-M97: 11
#[test]
fn a_new_end_in_another_calendar_takes_over() {
    let c = Case::new(false, true);
    let s = c.scenes(1);
    let x = c.calendar("greg");
    c.set(s[0], day(x, 1), None);
    c.remove(x);
    let y = c.calendar("amduong");
    c.set(s[0], day(x, 1), Some(day(y, 5)));
    assert_eq!(c.shown(&s), [Some(y)]);
    // Gửi lại đúng hai mốc đó vẫn hiện theo Y.
    c.set(s[0], day(x, 1), Some(day(y, 5)));
    assert_eq!(c.shown(&s), [Some(y)]);

    c.remove(y);
    c.restore(x);
    assert_eq!(c.shown(&s), [None], "the scene was hidden by removing Y");
    c.remove(x);
    c.restore(y);
    assert_eq!(c.shown(&s), [Some(y)]);
}

// Nghiệm thu P-M97: 11, ca kề: hai mốc cũ theo hai lịch, gửi lại không làm mất liên kết ẩn.
#[test]
fn unchanged_marks_keep_the_hidden_link() {
    let c = Case::new(false, true);
    let s = c.scenes(1);
    let (x, y) = (c.calendar("greg"), c.calendar("amduong"));
    c.set(s[0], day(x, 1), Some(day(y, 5)));
    assert_eq!(c.shown(&s), [Some(x)]);
    c.remove(x);
    let before = c.snapshot();
    c.set(s[0], day(x, 1), Some(day(y, 5)));
    assert_eq!(c.snapshot(), before);
}

// Nghiệm thu P-M97: 12
#[test]
fn an_archived_calendar_cannot_be_chosen() {
    let c = Case::new(false, true);
    let s = c.scenes(2);
    let calendar = c.calendar("greg");
    c.set(s[0], day(calendar, 1), None);
    c.remove(calendar);
    assert_eq!(
        c.fails(s[1], shown_as(json!(["w", 7]), calendar)),
        archived()
    );
    assert_eq!(
        c.fails(s[0], shown_as(day(calendar, 1), calendar)),
        archived()
    );
}

// Nghiệm thu P-M97: 13
#[test]
fn the_switch_only_stops_writes() {
    let c = Case::new(false, true);
    let s = c.scenes(1);
    let calendar = c.calendar("greg");
    c.set(s[0], day(calendar, 1), None);
    let on = c.preview(calendar).unwrap();
    c.switch("tl.cal", false);
    assert_eq!(c.preview(calendar).unwrap(), on);
    assert_eq!(on.scene_count, 1);
    let error = c.refused(|t| remove_calendar(t, OpId::new(), calendar, &on.seen, 70));
    assert_eq!(error, AppError::new("module.off").with_detail("tl.cal"));

    c.switch("tl.cal", true);
    c.remove(calendar);
    c.switch("tl.cal", false);
    let error = c.refused(|t| restore_calendar(t, OpId::new(), calendar, 80));
    assert_eq!(error, AppError::new("module.off").with_detail("tl.cal"));
}

// Nghiệm thu P-M97: 14
#[test]
fn an_archived_scene_is_hidden_but_not_counted() {
    let c = Case::new(false, true);
    let s = c.scenes(2);
    let calendar = c.calendar("greg");
    for &scene in &s {
        c.set(scene, day(calendar, 1), None);
    }
    c.lifecycle(s[1], true);
    assert_eq!(c.preview(calendar).unwrap().scene_count, 1);
    c.remove(calendar);
    c.lifecycle(s[1], false);
    assert_eq!(c.shown(&s), [None; 2]);
    c.restore(calendar);
    assert_eq!(c.shown(&s), [Some(calendar); 2]);
}
