//! Giờ của sự kiện và mốc gốc của Truyện.
use super::*;

const POINTS: &str = "cal_world_points";
const PLACED: &str = "cal_event_placements WHERE placement_code='confirmed'";

// Nghiệm thu P-M90: 4
#[test]
fn time_without_calendar() {
    let c = Case::new();
    let [a, b] = c.events(["A", "B"]);
    // Xóa giờ chưa có không tạo dòng chính.
    assert_eq!(c.time(a, None).unwrap(), None);
    assert_eq!(c.count("cal_world_lines"), 0);
    c.at(a, 0., None);
    c.at(b, 3., None);
    assert_eq!(c.count("cal_world_lines WHERE line_kind='main'"), 1);
    c.calendar();
    assert_eq!(c.count("cal_world_lines"), 1);
    assert_eq!(c.one(a).start_world_min, Some(0.));
}

// Nghiệm thu P-M90: 5
#[test]
fn calendar_edit_keeps_minutes() {
    let c = Case::new();
    let calendar = c.calendar();
    let id = c.event("Lũ về");
    c.time(
        id,
        Some(EventTime {
            start: month(calendar, 1, 2),
            end: Some(month(calendar, 1, 3)),
        }),
    )
    .unwrap();
    c.origins(StoryOrigins {
        world_start: Some(month(calendar, 1, 2)),
        narrator: Some(month(calendar, 1, 3)),
        gap_threshold_min: None,
    })
    .unwrap();
    let minutes = || {
        let e = c.one(id);
        (e.start_world_min, e.end_world_min, e.before_story)
    };
    let expected = (Some(31. * 1440.), Some(59. * 1440.), Some(true));
    assert_eq!(minutes(), expected);
    let origins = c.write(|t| Ok(rows(t, "cal_story_origins"))).unwrap();
    c.write(|t| {
        edit_basic(t, calendar, BasicEdit::SetAnchor(500.), 11)?;
        rebuild_from_template(t, calendar, "chuky", 12)
    })
    .unwrap();
    assert_eq!(minutes(), expected);
    assert_eq!(
        c.write(|t| Ok(rows(t, "cal_story_origins"))).unwrap(),
        origins
    );
}

// Nghiệm thu P-M90: 6
#[test]
fn one_confirmed_time() {
    let c = Case::new();
    let id = c.event("Lũ về");
    let steps = [
        (Some(span(1., None)), 1),
        (Some(span(2., Some(4.))), 2),
        (Some(span(3., None)), 1),
        (None, 0),
    ];
    let mut old = None;
    for (index, (time, points)) in steps.into_iter().enumerate() {
        assert_eq!(c.time(id, time.clone()).unwrap(), old);
        // Ghi lại đúng giờ đang có: trả giờ cũ, không phát thêm sự kiện.
        assert_eq!(c.time(id, time.clone()).unwrap(), time);
        assert_eq!(c.count(TIME_EVENTS), index as i64 + 1);
        assert_eq!(c.count(POINTS), points);
        assert_eq!(c.count("cal_event_placements"), i64::from(time.is_some()));
        assert_eq!(c.count(PLACED), i64::from(time.is_some()));
        assert_eq!(
            c.count("cal_world_points WHERE coordinate_kind<>'world_min' OR label IS NOT NULL"),
            0
        );
        old = time;
    }
    let object = c
        .write(|t| {
            Ok(t.query_row(
                "SELECT DISTINCT object_id,object_kind FROM core_events
                 WHERE event_kind='cal.time_changed'",
                [],
                |r| Ok((uuid(r, 0)?, r.get::<_, String>(1)?)),
            )?)
        })
        .unwrap();
    assert_eq!(object, (id, "cal_event".into()));
}

// Nghiệm thu P-M90: 7. Có cuối mà không có đầu: kiểu `EventTime` không dựng được.
#[test]
fn start_and_end() {
    let c = Case::new();
    let calendar = c.calendar();
    let id = c.event("Lũ về");
    c.at(id, 5., Some(5.));
    c.at(id, 5., Some(9.));
    assert_eq!(c.one(id).end_world_min, Some(9.));
    assert_eq!(
        reason(c.time(id, Some(span(5., Some(4.))))),
        field("end", "out_of_range")
    );
    let limit = ((1_i64 << 53) - 1) as f64;
    c.at(id, -limit, Some(limit));
    for bad in [f64::NAN, f64::INFINITY, limit + 1., -limit - 1.] {
        assert_eq!(
            reason(c.time(id, Some(span(bad, None)))),
            field("start", "out_of_range")
        );
        assert_eq!(
            reason(c.time(id, Some(span(0., Some(bad))))),
            field("end", "out_of_range")
        );
    }
    let at = |calendar_id, position: Position| {
        c.time(
            id,
            Some(EventTime {
                start: Mark::At {
                    calendar_id,
                    position,
                },
                end: None,
            }),
        )
    };
    // Lịch lạ, lịch của Truyện khác, mốc rỗng, bậc lạ, tháng 13.
    let foreign = c.other_story();
    c.write(|t| {
        t.execute(
            "UPDATE cal_calendars SET scope_id=? WHERE calendar_id=?",
            params![foreign.to_bytes(), calendar.as_bytes()],
        )?;
        Ok(())
    })
    .unwrap();
    let own = c.calendar();
    let year = || Position::from([("nam".into(), 2)]);
    assert_eq!(code(at(Uuid::new_v4(), year())), "notfound.object");
    assert_eq!(code(at(calendar, year())), "notfound.object");
    for position in [
        Position::new(),
        [("tuan-la".into(), 1)].into(),
        [("thang".into(), 13)].into(),
    ] {
        assert_eq!(code(at(own, position)), "input.invalid");
    }
    assert_eq!(c.one(id).start_world_min, Some(-limit));
    assert_eq!(c.count(TIME_EVENTS), 3);
    at(own, year()).unwrap();
    assert_eq!(c.one(id).start_world_min, Some(365. * 1440.));
}

// Nghiệm thu P-M90: 18
#[test]
fn story_origins() {
    let c = Case::new();
    let stored = || {
        c.write(|t| {
            Ok(t.query_row(
                "SELECT world_start_mark,narrator_mark,gap_threshold_min FROM cal_story_origins",
                [],
                |r| {
                    Ok((
                        r.get::<_, Option<String>>(0)?,
                        r.get::<_, Option<String>>(1)?,
                        r.get::<_, Option<f64>>(2)?,
                    ))
                },
            )
            .optional()?)
        })
        .unwrap()
    };
    let make = |a: Option<f64>, b: Option<f64>, gap| StoryOrigins {
        world_start: a.map(Mark::World),
        narrator: b.map(Mark::World),
        gap_threshold_min: gap,
    };
    let text = |x: f64| Some(json!(["w", x]).to_string());
    // Xóa khi chưa có hàng: không ghi, không phát.
    c.origins(StoryOrigins::default()).unwrap();
    assert_eq!((stored(), c.count(TIME_EVENTS)), (None, 0));
    for (step, (origins, expected)) in [
        (
            make(Some(1.5), Some(2.), Some(1440.)),
            Some((text(1.5), text(2.), Some(1440.))),
        ),
        (
            make(None, Some(3.), Some(1440.)),
            Some((None, text(3.), Some(1440.))),
        ),
        (make(None, None, Some(0.5)), Some((None, None, Some(0.5)))),
        (make(None, None, None), None),
    ]
    .into_iter()
    .enumerate()
    {
        for _ in 0..2 {
            c.origins(origins.clone()).unwrap();
            assert_eq!(stored(), expected);
            assert_eq!(c.count(TIME_EVENTS), step as i64 + 1);
        }
    }
    assert_eq!(
        c.count("core_events WHERE event_kind='cal.time_changed' AND object_id IS NULL"),
        4
    );
    c.origins(make(None, None, Some(7.))).unwrap();
    for bad in [0., -1., f64::INFINITY, f64::NAN] {
        assert_eq!(
            reason(c.origins(make(None, None, Some(bad)))),
            field("gap_threshold_min", "out_of_range")
        );
    }
    assert_eq!(
        reason(c.origins(make(Some(f64::NAN), None, None))),
        field("world_start", "out_of_range")
    );
    assert_eq!(
        reason(c.origins(make(None, Some(f64::INFINITY), None))),
        field("narrator", "out_of_range")
    );
    assert_eq!(stored(), Some((None, None, Some(7.))));
    assert_eq!(
        code(c.write(|t| set_story_origins(
            t,
            &c.line,
            StoryId(Uuid::new_v4()),
            StoryOrigins::default(),
            1
        ))),
        "notfound.object"
    );
}

/// Vị trí sai trong mốc theo lịch báo đúng ô đã nhập (Quyết định TL trên #1031, mục 4).
#[test]
fn impossible_dates_name_the_wrong_input() {
    let c = Case::new();
    let calendar = c.calendar();
    let event = c.event("Vỡ đê");
    let bad = || month(calendar, 1, 13);
    let time = |start, end| Some(EventTime { start, end });
    assert_eq!(
        reason(c.time(event, time(bad(), None))),
        field("start", "out_of_range")
    );
    assert_eq!(
        reason(c.time(event, time(month(calendar, 1, 12), Some(bad())))),
        field("end", "out_of_range")
    );
    let origins = |world_start, narrator| StoryOrigins {
        world_start,
        narrator,
        gap_threshold_min: None,
    };
    assert_eq!(
        reason(c.origins(origins(Some(bad()), None))),
        field("world_start", "out_of_range")
    );
    assert_eq!(
        reason(c.origins(origins(None, Some(bad())))),
        field("narrator", "out_of_range")
    );
}
