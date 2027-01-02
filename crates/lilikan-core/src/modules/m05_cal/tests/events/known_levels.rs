//! Nghiệm thu P-G84: bậc chưa nhập ở giờ sự kiện và ở hai mốc gốc là chưa biết. Số trong tên ca là
//! ô của Bảng ca. Gửi và đọc qua lệnh, hợp đồng ở dạng JSON, đúng như màn thấy.
use super::*;
use crate::contracts::calendar::v1::{
    CalendarProvider, EventsGetRequest, EventsInRangeRequest, FormatRequest,
};
use crate::modules::m05_cal::commands::{
    CalOriginGetReq, cal_event_list, cal_event_time_set, cal_origin_get, cal_origin_set,
};

/// Ngày `day` của năm theo lịch Gregory, chỉ dùng trong tháng 1 và 2.
fn day(calendar: Uuid, year: i64, day: i64) -> Value {
    let (month, day) = if day > 31 { (2, day - 31) } else { (1, day) };
    json!(["at", calendar, {"nam": year, "thang": month, "ngay": day}])
}
fn year(calendar: Uuid, year: i64) -> Value {
    json!(["at", calendar, {"nam": year}])
}
/// 0 giờ đúng ngày 1 tháng 1.
fn new_year(calendar: Uuid, year: i64) -> Value {
    json!(["at", calendar, {"nam": year, "thang": 1, "ngay": 1, "gio": 0, "phut": 0}])
}

impl Case {
    fn with_calendar() -> (Self, Uuid) {
        let c = Self::new();
        let calendar = c.calendar();
        (c, calendar)
    }
    fn try_set(&self, event: Uuid, time: Value) -> Result<Value> {
        let request = json!({"op_id": OpId::new(), "context_id": self.context,
            "event_id": event, "time": time});
        let request = serde_json::from_value(request).unwrap();
        cal_event_time_set(self.vault(), request, 6).map(|res| serde_json::to_value(res).unwrap())
    }
    fn set(&self, event: Uuid, start: Value) -> Value {
        self.try_set(event, json!({"start": start})).unwrap()
    }
    fn timed_event(&self, title: &str, start: Value) -> Uuid {
        let event = self.event(title);
        self.set(event, start);
        event
    }
    fn main_line(&self) -> Uuid {
        self.write(|t| Ok(t.query_row("SELECT line_id FROM cal_world_lines", [], |r| uuid(r, 0))?))
            .unwrap()
    }
    fn try_origins(&self, mut origins: Value) -> Result<()> {
        origins["op_id"] = json!(OpId::new());
        origins["story_id"] = json!(self.story);
        let request = serde_json::from_value(origins).unwrap();
        cal_origin_set(self.vault(), &self.line, request, 10).map(drop)
    }
    fn narrator(&self, mark: Value) {
        self.try_origins(json!({"narrator": mark})).unwrap()
    }
    fn saved_origins(&self) -> Value {
        let request = CalOriginGetReq {
            story_id: self.story,
        };
        serde_json::to_value(cal_origin_get(self.vault(), request).unwrap()).unwrap()
    }
    fn listed(&self) -> Value {
        let request = json!({"context_id": self.context, "archived": false});
        let request = serde_json::from_value(request).unwrap();
        serde_json::to_value(cal_event_list(self.vault(), request).unwrap()).unwrap()
    }
    fn seen(&self, event: Uuid) -> Value {
        let list = self.listed();
        ["timed", "untimed"]
            .iter()
            .flat_map(|part| list[part].as_array().unwrap())
            .find(|item| item["event_id"] == json!(event))
            .unwrap()
            .clone()
    }
    fn before_story(&self, event: Uuid) -> Option<bool> {
        self.seen(event)["before_story"].as_bool()
    }
    fn conflicts(&self) -> usize {
        self.listed()["total_conflicts"].as_u64().unwrap() as usize
    }
    /// Hai phút và hai độ dài của sự kiện, làm tròn vì lịch Gregory tính phút từ giây.
    fn stored_time(&self, event: Uuid) -> [Option<f64>; 4] {
        rounded(&self.seen(event), &TIME_FIELDS)
    }
    fn read<T>(
        &self,
        ask: impl FnOnce(&CalendarReader<'_, Line>, &Transaction) -> Result<T>,
    ) -> Result<T> {
        let reader = CalendarReader {
            timeline: &self.line,
        };
        self.write(|t| ask(&reader, t))
    }
    fn label(&self, calendar_id: Uuid, from: &Value, mark: &str, length: &str) -> String {
        let request = FormatRequest {
            calendar_id,
            world_min: from[mark].as_f64().unwrap(),
            min_level: None,
            length_min: from[length].as_f64(),
            style: None,
        };
        self.read(|r, t| r.format(t, request)).unwrap().text
    }
    /// Cách nhập đang nhớ của giờ đầu, giờ cuối.
    fn kinds(&self, event: Uuid) -> [Option<String>; 2] {
        self.write(|t| {
            Ok(t.query_row(
                "SELECT s.coordinate_kind,f.coordinate_kind FROM cal_event_placements p
                 JOIN cal_world_points s ON s.context_id=p.context_id AND s.point_id=p.start_point_id
                 LEFT JOIN cal_world_points f ON f.context_id=p.context_id
                   AND f.point_id=p.end_point_id
                 WHERE p.event_id=?",
                [event.as_bytes()],
                |r| Ok([r.get(0)?, r.get(1)?]),
            )?)
        })
        .unwrap()
    }
}

const TIME_FIELDS: [&str; 4] = [
    "start_world_min",
    "end_world_min",
    "start_length_min",
    "end_length_min",
];
fn rounded<const N: usize>(from: &Value, fields: &[&str; N]) -> [Option<f64>; N] {
    fields.map(|field| from[field].as_f64().map(f64::round))
}
const DAY: f64 = 1440.;
/// Năm 812 nhuận.
const YEAR_812: f64 = 366. * DAY;

#[test]
fn case_1_and_12_only_the_year_is_known() {
    let (c, calendar) = Case::with_calendar();
    let dyke = c.timed_event("Vỡ đê", year(calendar, 812));
    c.narrator(day(calendar, 812, 40));
    let seen = c.seen(dyke);
    let label = c.label(calendar, &seen, "start_world_min", "start_length_min");
    assert_eq!(label, "năm 812");
    assert_eq!(c.before_story(dyke), None);

    let flood = c.timed_event("Trận lụt", day(calendar, 812, 10));
    c.order(flood, Before, dyke).unwrap();
    assert_eq!(c.conflicts(), 0);
}

#[test]
fn case_2_before_the_story_needs_two_ranges_apart() {
    let (c, calendar) = Case::with_calendar();
    let dyke = c.timed_event("Vỡ đê", year(calendar, 812));
    for (narrator, expected) in [
        (year(calendar, 813), Some(true)),
        (new_year(calendar, 813), Some(true)),
        (year(calendar, 812), None),
        // Cả năm 812 không sớm hơn phút đầu của nó, nhưng cũng chưa chắc muộn hơn.
        (new_year(calendar, 812), None),
        (year(calendar, 811), Some(false)),
    ] {
        c.narrator(narrator.clone());
        assert_eq!(c.before_story(dyke), expected, "{narrator}");
    }
    // Hai mốc đủ phút như trước: bằng nhau thì không phải là trước truyện.
    c.set(dyke, new_year(calendar, 812));
    c.narrator(new_year(calendar, 812));
    assert_eq!(c.before_story(dyke), Some(false));
}

#[test]
fn case_3_an_order_is_broken_only_when_the_ranges_say_so() {
    let (c, calendar) = Case::with_calendar();
    let dyke = c.timed_event("Vỡ đê", year(calendar, 812));
    let flood = c.timed_event("Trận lụt", day(calendar, 812, 10));
    c.order(flood, Before, dyke).unwrap();
    assert_eq!(c.conflicts(), 0);
    let found = || {
        c.write(|t| event_conflict(t, c.context, flood, dyke))
            .unwrap()
    };
    assert!(found().is_none());

    for start in [year(calendar, 813), new_year(calendar, 813)] {
        c.set(flood, start);
        assert_eq!(c.conflicts(), 1);
        let found = found().unwrap();
        assert_eq!((found.order, found.path()), (Before, vec![flood, dyke]));
    }
}

#[test]
fn case_4_at_the_same_time_means_ranges_that_touch() {
    let (c, calendar) = Case::with_calendar();
    let [dyke, flood] = c.events(["Vỡ đê", "Trận lụt"]);
    c.order(dyke, Same, flood).unwrap();
    c.set(dyke, year(calendar, 812));
    let last_minute = json!(["at", calendar,
        {"nam": 812, "thang": 12, "ngay": 31, "gio": 23, "phut": 59}]);
    for (time, clash) in [
        (json!({"start": day(calendar, 812, 40)}), 0),
        (json!({"start": new_year(calendar, 812)}), 0),
        (json!({"start": last_minute}), 0),
        (json!({"start": year(calendar, 813)}), 1),
        // Cuối năm 812 là đầu năm 813, và khoảng có độ dài không tính điểm cuối.
        (json!({"start": new_year(calendar, 813)}), 1),
        (json!({"start": year(calendar, 811)}), 1),
        // Giờ cuối chưa đủ bậc thì khoảng kéo tới hết bậc đó.
        (
            json!({"start": year(calendar, 810), "end": year(calendar, 811)}),
            1,
        ),
        (
            json!({"start": year(calendar, 810), "end": year(calendar, 812)}),
            0,
        ),
        // Giờ cuối đủ phút thì độ dài của giờ đầu không kéo khoảng thêm.
        (
            json!({"start": year(calendar, 811), "end": new_year(calendar, 811)}),
            1,
        ),
    ] {
        c.try_set(flood, time.clone()).unwrap();
        assert_eq!(c.conflicts(), clash, "{time}");
    }
}

#[test]
fn case_5_only_certain_events_tell_the_others() {
    let (c, calendar) = Case::with_calendar();
    c.narrator(day(calendar, 812, 40));
    let dyke = c.timed_event("Vỡ đê", year(calendar, 812));
    let [hint, twin] = c.events(["Nứt đê", "Cùng lúc vỡ đê"]);
    c.order(hint, Before, dyke).unwrap();
    c.order(twin, Same, dyke).unwrap();
    // Vỡ đê còn chưa rõ nên không nói gì cho sự kiện khác.
    for event in [hint, dyke, twin] {
        assert_eq!(c.before_story(event), None);
    }
    // Sự kiện có giờ mà chưa rõ cũng được suy.
    let relief = c.timed_event("Cứu đói", day(calendar, 812, 50));
    c.order(dyke, After, relief).unwrap();
    assert_eq!(c.before_story(relief), Some(false));
    assert_eq!(c.before_story(dyke), Some(false));
    assert_eq!(c.before_story(twin), Some(false));
    assert_eq!(c.before_story(hint), None);
    // Hai chiều trái nhau.
    let omen = c.timed_event("Điềm báo", day(calendar, 812, 10));
    c.order(dyke, Before, omen).unwrap();
    assert_eq!(c.before_story(omen), Some(true));
    assert_eq!(c.before_story(dyke), None);
    c.order(dyke, None, relief).unwrap();
    assert_eq!(c.before_story(dyke), Some(true));
    assert_eq!(c.before_story(hint), Some(true));
}

#[test]
fn case_6_an_exact_time_comes_first_at_the_same_start() {
    let (c, calendar) = Case::with_calendar();
    // Mốc đủ giờ mang ID lớn nhất: bỏ khóa xếp theo độ rộng thì nó luôn rơi xuống cuối (P-C50, hàng 9).
    let event = |id: u128, title: &str, start| {
        let id = OpId(Uuid::from_u128(id));
        let event = c
            .write(|t| create_event(t, id, c.context, title, None, 5))
            .unwrap();
        c.set(event, start);
        event
    };
    // Hai mốc cùng đầu, cùng lúc tạo thì theo ID.
    let second = event(2, "Mất mùa", year(calendar, 812));
    let first = event(1, "Vỡ đê", year(calendar, 812));
    let exact = event(u128::MAX, "Lễ đầu năm", new_year(calendar, 812));
    let early = event(3, "Đắp đê", year(calendar, 811));
    let order = vec![early, exact, first, second];
    let (line_id, end) = (c.main_line(), c.one(exact).start_world_min);
    let until_exact = || EventsInRangeRequest {
        context_id: c.context,
        line_id,
        from_world_min: None,
        to_world_min: end,
    };
    for _ in 0..2 {
        let listed: Vec<_> = c.list().timed.iter().map(|e| e.event_id).collect();
        let in_range = c.read(|r, t| r.events_in_range(t, until_exact())).unwrap();
        let in_range: Vec<_> = in_range.iter().map(|e| e.event_id).collect();
        assert_eq!((listed, in_range), (order.clone(), order.clone()));
    }
}

#[test]
fn case_7_an_end_is_refused_only_when_clearly_earlier() {
    let (c, calendar) = Case::with_calendar();
    let dyke = c.event("Vỡ đê");
    let time = |start, end| json!({"start": start, "end": end});
    for (start, end) in [
        (year(calendar, 812), year(calendar, 812)),
        (day(calendar, 812, 40), year(calendar, 812)),
        (year(calendar, 812), new_year(calendar, 812)),
    ] {
        c.try_set(dyke, time(start, end)).unwrap();
    }
    let kept = c.seen(dyke);
    for (start, end) in [
        (year(calendar, 812), year(calendar, 811)),
        (day(calendar, 812, 40), day(calendar, 812, 39)),
        (new_year(calendar, 812), year(calendar, 811)),
    ] {
        let refused = c.try_set(dyke, time(start, end));
        assert_eq!(reason(refused), field("end", "out_of_range"));
    }
    assert_eq!(c.seen(dyke), kept);
}

#[test]
fn case_8_a_year_and_its_first_minute_are_two_values() {
    let (c, calendar) = Case::with_calendar();
    let dyke = c.event("Vỡ đê");
    let start = c.set(dyke, year(calendar, 812));
    let changes = || c.count(TIME_EVENTS);
    assert_eq!(rounded(&start, &["start_length_min"]), [Some(YEAR_812)]);
    assert_eq!(changes(), 1);
    c.set(dyke, year(calendar, 812));
    assert_eq!(changes(), 1);
    c.set(dyke, new_year(calendar, 812));
    assert_eq!(c.stored_time(dyke)[2], None);
    assert_eq!(changes(), 2);
    c.set(dyke, new_year(calendar, 812));
    assert_eq!(changes(), 2);

    // Mốc gốc cũng vậy.
    for (mark, events) in [
        (year(calendar, 812), 3),
        (year(calendar, 812), 3),
        (new_year(calendar, 812), 4),
        (new_year(calendar, 812), 4),
    ] {
        c.narrator(mark);
        assert_eq!(changes(), events);
    }
}

#[test]
fn case_9_and_9b_the_contract_answers_with_ranges() {
    let (c, calendar) = Case::with_calendar();
    let dyke = c.timed_event("Vỡ đê", year(calendar, 812));
    let repair = c.event("Đắp lại đê");
    let time = json!({"start": day(calendar, 813, 40), "end": year(calendar, 814)});
    c.try_set(repair, time).unwrap();
    let feast = c.event("Hội làng");
    let time = json!({"start": year(calendar, 815), "end": day(calendar, 815, 1)});
    c.try_set(feast, time).unwrap();
    let line_id = c.main_line();
    let marks = [812, 813, 815, 816].map(|n| c.timed_event("Mốc đo", new_year(calendar, n)));
    let [first, second, fourth, fifth] = marks.map(|id| c.one(id).start_world_min.unwrap());
    for id in marks {
        c.archive(id);
    }
    let range = |from: Option<f64>, to: Option<f64>| {
        let request = EventsInRangeRequest {
            context_id: c.context,
            line_id,
            from_world_min: from,
            to_world_min: to,
        };
        let events = c.read(|r, t| r.events_in_range(t, request)).unwrap();
        serde_json::to_value(events).unwrap()
    };
    let ids = |from, to| -> Vec<Value> {
        let found = range(from, to);
        let found = found.as_array().unwrap().iter();
        found.map(|event| event["event_id"].clone()).collect()
    };
    let summer = first + 200. * DAY;
    assert_eq!(ids(Some(summer), Some(summer + 1.)), [json!(dyke)]);
    assert_eq!(ids(None, Some(first)), [json!(dyke)]);
    // Hết năm 812 là chưa chạm năm 813.
    assert_eq!(ids(Some(second), Some(second + DAY)), [] as [Value; 0]);
    assert_eq!(ids(Some(fourth - 1.), Some(fourth - 1.)), [json!(repair)]);
    // Giờ cuối đã biết tới ngày thì độ dài một năm của giờ đầu không kéo khoảng thêm.
    assert_eq!(ids(Some(fourth), Some(fourth)), [json!(feast)]);
    assert_eq!(ids(Some(fourth + DAY), Some(fifth)), [] as [Value; 0]);
    let all = range(None, None);
    assert_eq!(rounded(&all[0], &TIME_FIELDS)[2], Some(YEAR_812));
    assert_eq!(rounded(&all[1], &TIME_FIELDS)[2], Some(DAY));
    assert_eq!(rounded(&all[1], &TIME_FIELDS)[3], Some(365. * DAY));

    c.archive(repair);
    let request = EventsGetRequest {
        context_id: c.context,
        event_ids: vec![dyke, repair],
    };
    let got = c.read(|r, t| r.events_get(t, request)).unwrap();
    let got = serde_json::to_value(got).unwrap();
    for (got, listed) in got["events"].as_array().unwrap().iter().zip([0, 1]) {
        let (got, listed) = (rounded(got, &TIME_FIELDS), &all[listed]);
        assert_eq!(got, rounded(listed, &TIME_FIELDS));
    }
}

#[test]
fn case_10_levels_must_follow_each_other() {
    let (c, calendar) = Case::with_calendar();
    let dyke = c.event("Vỡ đê");
    let good = || year(calendar, 812);
    for levels in [
        json!({"nam": 812, "ngay": 9}),
        json!({"ngay": 9}),
        json!({"thang": 3}),
    ] {
        let bad = || json!(["at", calendar, levels]);
        for (name, time) in [
            ("start", json!({"start": bad()})),
            ("end", json!({"start": good(), "end": bad()})),
        ] {
            assert_eq!(reason(c.try_set(dyke, time)), field(name, "invalid"));
        }
        for name in ["world_start", "narrator"] {
            let refused = c.try_origins(json!({name: bad()}));
            assert_eq!(reason(refused), field(name, "invalid"));
        }
    }
    assert_eq!(c.count(TIME_EVENTS), 0);
}

#[test]
fn case_11_undo_brings_the_length_back() {
    let (c, calendar) = Case::with_calendar();
    let dyke = c.event("Vỡ đê");
    let time = json!({"start": year(calendar, 812), "end": day(calendar, 813, 40)});
    c.try_set(dyke, time).unwrap();
    let origins = json!({"world_start": year(calendar, 1), "narrator": day(calendar, 812, 40),
        "gap_threshold_min": 60});
    c.try_origins(origins).unwrap();
    let (before, origins) = (c.seen(dyke), c.saved_origins());
    assert_eq!(c.stored_time(dyke)[2..], [Some(YEAR_812), Some(DAY)]);
    let lengths = rounded(&origins, &["world_start_length_min", "narrator_length_min"]);
    assert_eq!(lengths, [Some(365. * DAY), Some(DAY)]);

    c.set(dyke, json!(["w", 5]));
    c.try_origins(json!({"narrator": ["w", 5]})).unwrap();
    assert_eq!(c.stored_time(dyke), [Some(5.), None, None, None]);
    let time = json!({
        "start": ["w", before["start_world_min"]], "start_length_min": before["start_length_min"],
        "end": ["w", before["end_world_min"]], "end_length_min": before["end_length_min"],
    });
    c.try_set(dyke, time).unwrap();
    c.try_origins(origins.clone()).unwrap();
    assert_eq!((c.seen(dyke), c.saved_origins()), (before, origins));
}

#[test]
fn case_15_the_vault_remembers_how_each_mark_was_entered() {
    let (c, calendar) = Case::with_calendar();
    let dyke = c.event("Vỡ đê");
    let kinds = |start: &str, end: &str| [Some(start.to_owned()), Some(end.to_owned())];
    let time = json!({"start": year(calendar, 1), "end": ["w", 900_000]});
    c.try_set(dyke, time).unwrap();
    assert_eq!(c.kinds(dyke), kinds("calendar", "world_min"));
    // Lệnh đọc chỉ trả phút: màn đổi giờ cuối thì gửi lại giờ đầu bằng phút, cách nhập còn nguyên.
    let seen = c.seen(dyke);
    let time = json!({
        "start": ["w", seen["start_world_min"]], "start_length_min": seen["start_length_min"],
        "end": day(calendar, 2, 40),
    });
    c.try_set(dyke, time).unwrap();
    assert_eq!(c.kinds(dyke), kinds("calendar", "calendar"));
    // Giờ khác nhập bằng phút thì là theo phút.
    c.try_set(dyke, json!({"start": ["w", 5], "end": ["w", 7]}))
        .unwrap();
    assert_eq!(c.kinds(dyke), kinds("world_min", "world_min"));
}

/// Ca 4 của P-G07 cho sự kiện: «Thời gian thế giới» chỉ có ngày thì màn gửi độ dài.
#[test]
fn world_time_takes_the_sent_length() {
    let (c, calendar) = Case::with_calendar();
    let dyke = c.event("Vỡ đê");
    let sent = json!({"start": ["w", 0], "start_length_min": 1440,
        "end": ["w", 2880], "end_length_min": 1});
    c.try_set(dyke, sent).unwrap();
    // Từ một phút trở xuống là chính xác.
    let day = [Some(0.), Some(2880.), Some(DAY), None];
    assert_eq!(c.stored_time(dyke), day);
    for (name, time) in [
        // Mốc theo lịch thì lõi tự tính.
        (
            "start_length_min",
            json!({"start": year(calendar, 812), "start_length_min": 1440}),
        ),
        (
            "end_length_min",
            json!({"start": ["w", 0], "end_length_min": 1440}),
        ),
    ] {
        assert_eq!(reason(c.try_set(dyke, time)), field(name, "invalid"));
    }
    for bad in [0., -5., 1e17] {
        let time = json!({"start": ["w", 0], "start_length_min": bad});
        let refused = reason(c.try_set(dyke, time));
        assert_eq!(refused, field("start_length_min", "out_of_range"));
        let refused = reason(c.try_origins(json!({"narrator": ["w", 0],
            "narrator_length_min": bad})));
        assert_eq!(refused, field("narrator_length_min", "out_of_range"));
    }
    let origins = json!({"world_start": year(calendar, 1), "world_start_length_min": 5});
    let refused = reason(c.try_origins(origins));
    assert_eq!(refused, field("world_start_length_min", "invalid"));
    let refused = reason(c.try_origins(json!({"narrator_length_min": 5})));
    assert_eq!(refused, field("narrator_length_min", "invalid"));
    assert_eq!(c.stored_time(dyke), day);
    c.try_origins(json!({"narrator": ["w", 1000], "narrator_length_min": 1440}))
        .unwrap();
    assert_eq!(c.saved_origins()["narrator_length_min"], json!(1440.));
    assert_eq!(c.before_story(dyke), None);
}

/// Bất biến 4: so không đọc lịch, nên tắt `tl.cal` vẫn so được mốc đã ghi theo lịch.
#[test]
fn comparing_does_not_read_the_calendar() {
    let (c, calendar) = Case::with_calendar();
    let dyke = c.timed_event("Vỡ đê", year(calendar, 812));
    let flood = c.timed_event("Trận lụt", year(calendar, 813));
    c.order(flood, Before, dyke).unwrap();
    c.narrator(day(calendar, 812, 40));
    let before = c.listed();
    // Năm 813 đã sau mốc truyện, nên Vỡ đê «sau Trận lụt» cũng vậy.
    assert_eq!((c.before_story(dyke), c.conflicts()), (Some(false), 1));
    c.feature("tl.cal", false);
    assert_eq!(c.listed(), before);
    let broken = "UPDATE cal_levels SET spec='{}'";
    c.write(|t| Ok(t.execute(broken, [])?)).unwrap();
    assert_eq!(c.listed(), before);
}

/// Bậc lớn nhất nhập được của cả bốn mẫu lịch: hai đơn vị liền nhau rời nhau, cùng đơn vị thì chưa rõ.
#[test]
fn every_template_keeps_neighbours_apart() {
    for (template, level) in [
        ("greg", "nam"),
        ("amduong", "nam"),
        ("ngay", "ngay"),
        ("chuky", "ngay"),
    ] {
        let c = Case::new();
        let calendar = c.write(|t| Ok(add(t, c.story.0, template))).unwrap();
        let unit = |n: i64| json!(["at", calendar, {level: n}]);
        let event = c.event("Vỡ đê");
        for n in [-7, 1, 812, 5000] {
            c.set(event, unit(n));
            for (narrator, expected) in [(n - 1, Some(false)), (n, None), (n + 1, Some(true))] {
                c.narrator(unit(narrator));
                assert_eq!(c.before_story(event), expected, "{template} {n} {narrator}");
            }
        }
    }
}
