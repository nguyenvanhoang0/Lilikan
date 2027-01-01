//! Nghiệm thu P-M98: `lich.v1` trên kho thật với Timeline giả. Ca ở Mục tiêu dùng Timeline thật
//! ở `tests/scene_times.rs` của crate.
use super::*;
use crate::contracts::calendar::v1::{
    CalendarProvider, EventsGetRequest, EventsGetResult, EventsInRangeRequest, FormatRequest,
    Label, Lifecycle, LinesRequest, SceneTime, SceneTimesRequest, WorldEvent, WorldLine,
};
use crate::foundation::n1_vault::archive::{self, ArchiveOperation};
use serde::de::DeserializeOwned;

const SAMPLE: &str =
    include_str!("../../../../../../../docs/phat-trien/sqlite/du_lieu_mau/workspace.sql");
const CASES: &str = include_str!("../../../../../../../docs/phat-trien/hop-dong/gia/lich.v1.json");
const SCHEMA: &str =
    include_str!("../../../../../../../docs/phat-trien/hop-dong/json/lich.v1.schema.json");

impl Case {
    fn read<T>(
        &self,
        ask: impl FnOnce(&CalendarReader<'_, FakeTimeline>, &Transaction) -> Result<T>,
    ) -> Result<T> {
        let reader = CalendarReader {
            timeline: &self.timeline,
        };
        self.run(|t| ask(&reader, t))
    }
    fn lines(&self) -> Vec<WorldLine> {
        let context_id = self.context;
        self.read(|r, t| r.lines(t, LinesRequest { context_id }))
            .unwrap()
    }
    fn times(&self, scenes: &[Uuid]) -> Vec<SceneTime> {
        let request = SceneTimesRequest {
            context_id: self.context,
            scene_ids: scenes.to_vec(),
        };
        self.read(|r, t| r.scene_times(t, request)).unwrap()
    }
    fn range(&self, line_id: Uuid, from: Option<f64>, to: Option<f64>) -> Result<Vec<WorldEvent>> {
        let request = EventsInRangeRequest {
            context_id: self.context,
            line_id,
            from_world_min: from,
            to_world_min: to,
        };
        self.read(|r, t| r.events_in_range(t, request))
    }
    fn get(&self, event_ids: Vec<Uuid>) -> Result<EventsGetResult> {
        let context_id = self.context;
        let request = EventsGetRequest {
            context_id,
            event_ids,
        };
        self.read(|r, t| r.events_get(t, request))
    }
    fn format(&self, calendar_id: Uuid, world_min: f64) -> Result<Label> {
        self.format_as(FormatRequest {
            calendar_id,
            world_min,
            min_level: None,
            length_min: None,
            style: None,
        })
    }
    fn format_as(&self, request: FormatRequest) -> Result<Label> {
        self.read(|r, t| r.format(t, request))
    }
    fn event(&self, title: &str, time: Option<(f64, Option<f64>)>) -> Uuid {
        self.run(|t| {
            let id = create_event(t, OpId::new(), self.context, title, None, 5).unwrap();
            let time = time.map(|(start, end)| EventTime {
                start: Mark::World(start),
                start_length_min: None,
                end: end.map(Mark::World),
                end_length_min: None,
            });
            set_event_time(t, self.context, id, time, 6).unwrap();
            id
        })
    }
    fn sql(&self, sql: &str, id: Uuid) {
        self.run(|t| assert_eq!(t.execute(sql, [id.as_bytes()]).unwrap(), 1));
    }
    fn archive(&self, root_object_id: Uuid) {
        let operation = ArchiveOperation {
            op_id: OpId::new(),
            root_object_id,
            reason: None,
            now: 9,
        };
        self.run(|t| archive::archive(t, &operation, &[]).unwrap());
    }
    /// Đếm câu SQL của một lượt đọc.
    fn statements(
        &self,
        action: impl FnOnce(&CalendarReader<'_, FakeTimeline>, &Transaction),
    ) -> usize {
        self.read(|r, t| {
            STATEMENTS.set(0);
            t.trace_v2(
                TraceEventCodes::SQLITE_TRACE_STMT,
                Some(|_| STATEMENTS.set(STATEMENTS.get() + 1)),
            );
            action(r, t);
            t.trace_v2(TraceEventCodes::empty(), None);
            Ok(STATEMENTS.get())
        })
        .unwrap()
    }
}

fn code<T: std::fmt::Debug>(result: Result<T>) -> String {
    result.unwrap_err().code.to_string()
}

// Nghiệm thu P-M98: Truyện chỉ bật `tl.world` có dòng chính ngay khi gắn giờ, xóa giờ thì không tạo.
#[test]
fn the_first_scene_time_creates_the_main_line() {
    let c = Case::new(true, false);
    let s = c.scenes(2);
    c.clear(s[0]);
    assert_eq!(c.lines(), []);
    c.start(s[0], 7);
    let lines = c.lines();
    assert_eq!(lines.len(), 1);
    let times = c.times(&s);
    assert_eq!(times[0].line_id, Some(lines[0].id));
    // Cảnh chưa có giờ: không dòng, không liên kết lịch.
    assert_eq!(
        (
            times[1].line_id,
            times[1].start_world_min,
            times[1].calendar_link_hidden
        ),
        (None, None, false)
    );
    c.start(s[1], 9);
    assert_eq!(c.lines(), lines);
}

// Nghiệm thu P-M98: dữ liệu nhập chưa có dòng chính thì trả trống và không tự ghi.
#[test]
fn imported_scenes_without_a_main_line_stay_unresolved() {
    let c = Case::new(true, false);
    let s = c.scenes(3);
    for (id, minute) in s.iter().zip([10, 20, 30]) {
        c.start(*id, minute);
    }
    c.run(|t| t.execute("DELETE FROM cal_world_lines", []).unwrap());
    let before = c.snapshot();
    assert_eq!(c.lines(), []);
    let times = c.times(&s);
    assert!(times.iter().all(|time| time.line_id.is_none()));
    assert_eq!(times[0].end_world_min, Some(20.));
    assert!(times[0].end_inferred);
    assert_eq!(c.lines(), []);
    assert_eq!(c.snapshot(), before);
}

// Nghiệm thu P-M98: dòng đã lưu trong kho được trả nguyên, không thay bằng dòng chính.
#[test]
fn a_stored_line_wins_over_the_main_line() {
    let c = Case::new(true, false);
    let s = c.scenes(1);
    c.start(s[0], 7);
    let other = Uuid::from_u128(1);
    c.run(|t| {
        t.execute(
            "INSERT INTO cal_world_lines(context_id,line_id,line_kind,name) VALUES(?1,?2,'new','Rẽ')",
            params![c.context.to_bytes(), other.as_bytes()],
        )
        .unwrap();
        t.execute("UPDATE cal_scene_times SET line_id=?", [other.as_bytes()])
            .unwrap();
    });
    assert_eq!(c.times(&s)[0].line_id, Some(other));
    let kinds: Vec<_> = c.lines().into_iter().map(|line| line.id).collect();
    assert_eq!((kinds.len(), kinds[1]), (2, other), "main line comes first");
}

// Nghiệm thu P-M98: hồi tưởng và quá ngưỡng thì cuối trống; phân biệt lịch đã bỏ với chỉ gắn phút.
#[test]
fn ends_and_hidden_calendar_links() {
    let c = Case::new(true, true);
    let calendar = c.run(|t| add(t, c.story, "greg"));
    let s = c.scenes(4);
    let ninth = json!({"nam": 1, "thang": 1, "ngay": 9});
    c.set(s[0], json!(["at", calendar, ninth]), None);
    c.start(s[1], 5);
    c.start(s[2], 5 + DAY);
    c.start(s[3], 5 + DAY * 3);
    c.threshold(DAY as f64);
    let ends =
        |times: Vec<SceneTime>| -> Vec<_> { times.iter().map(|time| time.end_world_min).collect() };
    assert_eq!(ends(c.times(&s)), [None, Some(5. + DAY as f64), None, None]);
    let link = |time: &SceneTime| (time.calendar_id, time.calendar_link_hidden);
    let times = c.times(&s);
    assert_eq!(link(&times[0]), (Some(calendar), false));
    assert_eq!(link(&times[1]), (None, false));
    c.sql(
        "UPDATE cal_scene_times SET calendar_link_hidden=1 WHERE scene_id=?",
        s[0],
    );
    let times = c.times(&s);
    assert_eq!(link(&times[0]), (None, true));
    assert_eq!(times[0].start_world_min, Some(8. * DAY as f64));
    assert_eq!(link(&times[1]), (None, false));
}

// Nghiệm thu P-M98: tắt cả hai công tắc thì mọi phương thức trả contract.provider_off, dù hàm của
// M5 vẫn đọc được; `format` cần riêng `tl.cal`.
#[test]
fn switches_turn_the_contract_off() {
    let c = Case::new(true, true);
    let calendar = c.run(|t| add(t, c.story, "ngay"));
    let s = c.scenes(1);
    c.start(s[0], 7);
    let event = c.event("Lũ về", Some((1., None)));
    let line = c.lines()[0].id;
    c.switch("tl.cal", false);
    assert_eq!(c.times(&s)[0].line_id, Some(line));
    assert_eq!(c.range(line, None, None).unwrap().len(), 1);
    assert_eq!(code(c.format(calendar, 0.)), "contract.provider_off");
    c.switch("tl.world", false);
    assert_eq!(c.view(s[0]).start_world_min, Some(7.));
    let context_id = c.context;
    let request = SceneTimesRequest {
        context_id,
        scene_ids: s.clone(),
    };
    for refused in [
        code(c.read(|r, t| r.lines(t, LinesRequest { context_id }))),
        code(c.read(|r, t| r.scene_times(t, request))),
        code(c.range(line, None, None)),
        code(c.get(vec![event])),
        code(c.format(calendar, 0.)),
    ] {
        assert_eq!(refused, "contract.provider_off");
    }
    c.switch("tl.cal", true);
    assert_eq!(c.times(&s)[0].line_id, Some(line));
    assert_eq!(c.format(calendar, 0.).unwrap().text, "ngày 1 · 0 giờ");
}

// Nghiệm thu P-M98: khoảng chạm nhau tính cả hai đầu; bỏ sự kiện ở Lưu trữ, chưa có giờ, đặt thử.
#[test]
fn range_keeps_every_touching_event() {
    let c = Case::new(true, false);
    let s = c.scenes(2);
    let long = c.event("Dài", Some((10., Some(100.))));
    let point = c.event("Điểm", Some((200., None)));
    let untimed = c.event("Chưa giờ", None);
    let trial = c.event("Thử", Some((50., None)));
    let archived = c.event("Cũ", Some((50., None)));
    c.sql(
        "UPDATE cal_event_placements SET placement_code='trial' WHERE event_id=?",
        trial,
    );
    let line = c.lines()[0].id;
    c.run(|t| {
        archive_event(t, c.context, archived, OpId::new(), 9).unwrap();
        for scene in [s[1], s[0]] {
            link_event_scene(t, &c.timeline, c.context, long, scene).unwrap();
        }
    });
    let ids = |from: Option<f64>, to: Option<f64>| -> Vec<Uuid> {
        let events = c.range(line, from, to).unwrap();
        events.iter().map(|event| event.event_id).collect()
    };
    assert_eq!(ids(None, None), [long, point]);
    assert_eq!(ids(Some(60.), Some(70.)), [long], "starts before the range");
    assert_eq!(
        ids(Some(100.), Some(200.)),
        [long, point],
        "both bounds count"
    );
    assert_eq!(ids(None, Some(10.)), [long]);
    assert_eq!(ids(Some(100.5), Some(199.5)), [] as [Uuid; 0]);
    assert_eq!(ids(Some(200.5), None), [] as [Uuid; 0]);

    // Cảnh kể giữ thứ tự gắn, cảnh ở Lưu trữ không tính.
    assert_eq!(c.range(line, None, None).unwrap()[0].told_in, [s[1], s[0]]);
    c.archive(s[1]);
    assert_eq!(c.range(line, None, None).unwrap()[0].told_in, [s[0]]);

    assert_eq!(code(c.range(Uuid::new_v4(), None, None)), "notfound.object");
    for (from, to) in [
        (Some(2.), Some(1.)),
        (Some(f64::NAN), None),
        (None, Some(f64::INFINITY)),
    ] {
        assert_eq!(code(c.range(line, from, to)), "input.invalid");
    }
    assert_eq!(ids(Some(10.), Some(10.)), [long]);

    // Tra theo ID thấy cả sự kiện chưa có giờ, đặt thử, Lưu trữ.
    let unknown = Uuid::new_v4();
    let found = c
        .get(vec![
            untimed, unknown, long, archived, long, s[0], trial, unknown,
        ])
        .unwrap();
    let events: Vec<_> = found
        .events
        .iter()
        .map(|e| (e.event_id, e.lifecycle, e.start_world_min, e.end_world_min))
        .collect();
    assert_eq!(
        events,
        [
            (untimed, Lifecycle::Active, None, None),
            (long, Lifecycle::Active, Some(10.), Some(100.)),
            (archived, Lifecycle::Archived, Some(50.), None),
            (trial, Lifecycle::Active, None, None),
        ]
    );
    assert_eq!(found.missing, [unknown, s[0]]);
}

// Nghiệm thu P-M98: sự kiện chỉ có thứ tự thì không có phút, và không lọt vào khoảng.
#[test]
fn an_ordered_event_has_no_minutes() {
    let c = Case::new(true, false);
    let (a, b) = (c.event("A", Some((5., None))), c.event("B", None));
    c.run(|t| set_event_order(t, c.context, a, b, Some(EventOrder::Before), 8).unwrap());
    let found = c.get(vec![b]).unwrap();
    assert_eq!(
        (found.events[0].start_world_min, found.missing.len()),
        (None, 0)
    );
    assert_eq!(c.range(c.lines()[0].id, None, None).unwrap().len(), 1);
}

// Nghiệm thu P-M98: cận lô 1 đến 500, kiểm trước khi tra.
#[test]
fn batches_are_checked_first() {
    let c = Case::new(false, false);
    for (count, expected) in [
        (0, "input.invalid"),
        (1, "contract.provider_off"),
        (500, "contract.provider_off"),
        (501, "input.invalid"),
    ] {
        let ids = vec![Uuid::nil(); count];
        assert_eq!(code(c.get(ids.clone())), expected);
        let request = SceneTimesRequest {
            context_id: c.context,
            scene_ids: ids,
        };
        assert_eq!(code(c.read(|r, t| r.scene_times(t, request))), expected);
    }
}

// Nghiệm thu P-M98: lịch ở Lưu trữ, lịch lạ, phút ngoài miền.
#[test]
fn format_refuses_unusable_calendars_and_minutes() {
    let c = Case::new(false, true);
    let calendar = c.run(|t| add(t, c.story, "chuky"));
    let label = c.format(calendar, 1_775_610.).unwrap();
    assert_eq!(label.text, "ngày 1.234 · Mùa Gió · tuần 177");
    assert_eq!(
        label.parts.unwrap(),
        BTreeMap::from([("ngay".to_string(), 1234), ("gio".to_string(), 1)])
    );
    for minute in [f64::NAN, f64::INFINITY, 1e16] {
        let error = c.format(calendar, minute).unwrap_err();
        assert_eq!(error.code, "input.invalid");
        assert_eq!(error.fields.unwrap()[0].field, "world_min");
    }
    assert_eq!(code(c.format(Uuid::new_v4(), 0.)), "notfound.object");
    c.archive(calendar);
    assert_eq!(code(c.format(calendar, 0.)), "notfound.archived");
}

// Nghiệm thu P-M98: 500 cảnh không tốn thêm câu SQL so với 5 cảnh; sự kiện cũng vậy.
#[test]
fn statements_do_not_grow_with_the_batch() {
    let measure = |n: usize| {
        let c = Case::new(true, false);
        let s = c.scenes(n);
        c.start(s[0], 0);
        c.run(|t| {
            for (i, id) in s.iter().enumerate().skip(1) {
                t.execute(
                    "INSERT INTO cal_scene_times(context_id,scene_id,start_mark,start_world_min,updated_utc_ms)
                     VALUES(?1,?2,json_array('w',?3),?3,1)",
                    params![c.context.to_bytes(), id.as_bytes(), i as i64],
                )
                .unwrap();
            }
        });
        let events: Vec<_> = (0..n)
            .map(|i| c.event("E", Some((i as f64, None))))
            .collect();
        let line_id = c.lines()[0].id;
        let context_id = c.context;
        [
            c.statements(|r, t| {
                let request = SceneTimesRequest {
                    context_id,
                    scene_ids: s.clone(),
                };
                let times = r.scene_times(t, request).unwrap();
                assert_eq!(times.iter().filter(|time| time.end_inferred).count(), n - 1);
            }),
            c.statements(|r, t| {
                let request = EventsGetRequest {
                    context_id,
                    event_ids: events.clone(),
                };
                assert_eq!(r.events_get(t, request).unwrap().events.len(), n);
            }),
            c.statements(|r, t| {
                let request = EventsInRangeRequest {
                    context_id,
                    line_id,
                    from_world_min: None,
                    to_world_min: None,
                };
                assert_eq!(r.events_in_range(t, request).unwrap().len(), n);
            }),
        ]
    };
    assert_eq!(measure(500), measure(5));
}

fn check<Q: DeserializeOwned, R: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug>(
    case: &Value,
    shape: &str,
    ask: impl FnOnce(Q) -> Result<R>,
) {
    let actual = ask(serde_json::from_value(case["tham_so"].clone()).unwrap()).unwrap();
    let expected: R = serde_json::from_value(case["ket_qua"].clone()).unwrap();
    assert_eq!(actual, expected, "{case}");
    let mut root: Value = serde_json::from_str(SCHEMA).unwrap();
    let item = json!({"$ref": format!("#/$defs/{}", shape.trim_end_matches("[]"))});
    let shape = match shape.ends_with("[]") {
        true => json!({"type": "array", "items": item}),
        false => item,
    };
    root.as_object_mut()
        .unwrap()
        .extend(shape.as_object().unwrap().clone());
    jsonschema::validator_for(&root)
        .unwrap()
        .validate(&serde_json::to_value(&actual).unwrap())
        .unwrap_or_else(|e| panic!("{case}: {e}"));
}

// Nghiệm thu P-M98: bản giả khớp bên thật trên kho mẫu, và kết quả đạt schema.
#[test]
fn sample_vault_matches_every_published_case() {
    // Kho mới chưa có Thư viện: tệp kho mẫu tự tạo, và tự mở giao dịch nên nạp bằng kết nối riêng.
    let dir = TempDir::new();
    let vault = Vault::open(&dir.0).unwrap();
    let sample = Connection::open(dir.0.join("workspace.sqlite3")).unwrap();
    sample.pragma_update(None, "foreign_keys", true).unwrap();
    sample.execute_batch(SAMPLE).unwrap();
    drop(sample);
    let c = Case {
        dir,
        vault: Some(vault),
        story: Uuid::from_u128(0x10),
        context: ContextId(Uuid::from_u128(0x11)),
        timeline: FakeTimeline::default(),
        now: Cell::new(10),
    };
    // Bỏ khả năng N4 trong kho mẫu để kho ghi được (cùng cách với bộ thử Wiki).
    c.run(|t| {
        t.execute(
            "DELETE FROM vault_capabilities WHERE capability_key='n4.route_merge'",
            [],
        )
        .unwrap()
    });
    c.switch("tl.world", true);
    c.switch("tl.cal", true);
    c.timeline.place(&[Uuid::from_u128(0x26)]);
    let cases: Value = serde_json::from_str(CASES).unwrap();
    let cases = cases["ca"].as_array().unwrap();
    assert_eq!(cases.len(), 6);
    c.read(|r, t| {
        for case in cases {
            match case["phuong_thuc"].as_str().unwrap() {
                "lines" => check(case, "WorldLine[]", |q| r.lines(t, q)),
                "scene_times" => check(case, "SceneTime[]", |q| r.scene_times(t, q)),
                "events_in_range" => check(case, "WorldEvent[]", |q| r.events_in_range(t, q)),
                "events_get" => check(case, "EventsGetResult", |q| r.events_get(t, q)),
                "format" => check(case, "Label", |q| r.format(t, q)),
                method => panic!("unknown method: {method}"),
            }
        }
        // Lịch của kho mẫu đổi ngược được đúng phút (trước đây khuôn sai trả internal.bug).
        let calendar = load_calendar(t, Uuid::from_u128(0x28))?;
        let position = from_world_min(&calendar, 4320.)?;
        assert_eq!(to_world_min(&calendar, &position)?, 4320.);
        Ok(())
    })
    .unwrap();
}
