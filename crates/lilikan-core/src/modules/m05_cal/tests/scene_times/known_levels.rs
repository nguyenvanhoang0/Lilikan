//! Nghiệm thu P-G07: bậc chưa nhập là chưa biết. Số trong tên ca là ô của Bảng ca.
use super::*;
use crate::foundation::n1_vault::package::PackageCodec;
use crate::modules::m05_cal::commands::{
    CalSceneTimePreviewReq, CalSceneTimeSetReq, cal_scene_time_list, cal_scene_time_preview,
    cal_scene_time_restore, cal_scene_time_set,
};
use EndReason::*;

const DAY_278: i64 = 277 * DAY;
/// 4:40 ngày 278.
const EARLY: i64 = DAY_278 + 280;

fn day(calendar: Uuid, day: i64) -> Value {
    json!(["at", calendar, {"ngay": day}])
}
/// Mốc «Thời gian thế giới» kèm độ dài màn gửi.
fn world(minute: i64, length: f64) -> Option<SceneTimeInput> {
    input(json!(["w", minute]), None).map(|time| SceneTimeInput {
        start_length_min: Some(length),
        ..time
    })
}

impl Case {
    fn with(template: &str) -> (Self, Uuid) {
        let c = Self::new(true, true);
        let calendar = c.run(|t| add(t, c.story, template));
        (c, calendar)
    }
    fn views(&self, scenes: &[Uuid]) -> Vec<SceneTimeView> {
        self.run(|t| scene_times(t, &self.timeline, self.context, scenes))
            .unwrap()
    }
    /// Cảnh theo trục: điểm xếp rồi thứ tự kể, như màn làm.
    fn axis(&self, scenes: &[Uuid]) -> Vec<Uuid> {
        let mut views = self.views(scenes);
        views.sort_by(|a, b| {
            let point = |v: &SceneTimeView| v.axis_world_min.unwrap();
            point(a).total_cmp(&point(b))
        });
        views.into_iter().map(|v| v.scene_id).collect()
    }
    fn lengths(&self, scene: Uuid) -> (Option<f64>, Option<f64>) {
        let view = self.view(scene);
        (view.start_length_min, view.end_length_min)
    }
    fn row(&self, scene: Uuid) -> SceneTimeRow {
        self.run(|t| super::super::super::scene_times::load_rows(t, self.context, &[scene]))
            .unwrap()
            .remove(&scene)
            .unwrap()
    }
    fn edit(&self, calendar: Uuid, edit: BasicEdit) {
        self.run(|t| edit_basic(t, calendar, edit, 5)).unwrap()
    }
}

// Ca 1 và 5: một cảnh ghi theo Thời gian thế giới, một theo lịch.
#[test]
fn case_1_and_5_same_day_without_an_hour_follows_the_told_order() {
    let (c, calendar) = Case::with("ngay");
    let s = c.scenes(2);
    c.start(s[0], EARLY);
    c.set(s[1], day(calendar, 278), None);
    assert_eq!(c.end(s[0]), (None, Some(NextUnclear)));
    assert_eq!(c.open(), todo(&[]));
    assert_eq!(c.axis(&s), s);
    assert_eq!(c.lengths(s[0]), (None, None));
    assert_eq!(c.lengths(s[1]), (Some(DAY as f64), None));
    // Phút lưu vẫn là đầu ngày, mốc vẫn đúng bậc đã nhập.
    let saved = c.row(s[1]);
    assert_eq!(saved.start_world_min, Some(DAY_278 as f64));
    assert_eq!(saved.start_mark.0, day(calendar, 278));
}

#[test]
fn case_2_only_neighbours_are_compared() {
    let (c, calendar) = Case::with("ngay");
    let s = c.scenes(3);
    c.start(s[0], EARLY);
    c.set(s[1], day(calendar, 278), None);
    c.start(s[2], DAY_278 + 180);
    assert_eq!(c.end(s[0]), (None, Some(NextUnclear)));
    assert_eq!(c.end(s[1]), (None, Some(NextUnclear)));
    assert_eq!(c.open(), todo(&[]));
    assert_eq!(c.axis(&s), [s[2], s[0], s[1]]);
}

#[test]
fn case_2b_a_flashback_does_not_pull_the_day_forward() {
    let (c, calendar) = Case::with("ngay");
    let s = c.scenes(3);
    c.start(s[0], EARLY);
    c.start(s[1], 9 * DAY);
    c.set(s[2], day(calendar, 278), None);
    assert_eq!(c.axis(&s), [s[1], s[0], s[2]]);
    // Cảnh dự kiến chưa có chỗ trong mạch kể thì đứng ở đầu khoảng.
    c.timeline
        .units
        .replace(vec![Placed(s[0]), Placed(s[1]), Planned(s[2])]);
    assert_eq!(c.view(s[2]).axis_world_min, Some(DAY_278 as f64));
    c.timeline.off.set(true);
    assert_eq!(c.view(s[2]).axis_world_min, Some(DAY_278 as f64));
}

#[test]
fn case_3_end_comes_from_the_next_day_with_its_precision() {
    let (c, calendar) = Case::with("ngay");
    let s = c.scenes(3);
    for first in [json!(["w", EARLY]), day(calendar, 278)] {
        c.set(s[0], first, None);
        c.set(s[1], day(calendar, 278), None);
        assert_eq!(c.end(s[0]), (None, Some(NextUnclear)));
        c.set(s[1], day(calendar, 279), None);
        let next_day = (DAY_278 + DAY) as f64;
        assert_eq!(c.end(s[0]), (Some(next_day), Some(Inferred)));
        assert_eq!(c.lengths(s[0]).1, Some(DAY as f64));
        // Hôm trước thì vẫn là việc thiếu giờ như nay.
        c.set(s[1], day(calendar, 277), None);
        assert_eq!(c.end(s[0]), (None, Some(NextEarlier)));
        assert!(c.open().contains_key(&s[0]));
        c.set(s[1], day(calendar, 278), None);
        assert!(!c.open().contains_key(&s[0]));
    }
}

// Ca 4 đi qua lệnh, vì màn gửi độ dài ở đó.
#[test]
fn case_4_world_minutes_remember_a_missing_hour() {
    let c = Case::new(true, false);
    let s = c.scenes(2);
    c.start(s[1], EARLY);
    let send = |extra: Value| {
        let mut req = json!({"op_id": OpId::new(), "context_id": c.context, "scene_id": s[0],
                             "start": ["w", DAY_278]});
        req.as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        let req: CalSceneTimeSetReq = serde_json::from_value(req).unwrap();
        cal_scene_time_set(c.vault(), &c.timeline, req, 20).map(|res| res.saved.unwrap())
    };
    let preview = |length: Option<f64>| {
        let req = json!({"context_id": c.context, "scene_id": s[0], "start_world_min": DAY_278,
                         "start_length_min": length});
        let req: CalSceneTimePreviewReq = serde_json::from_value(req).unwrap();
        cal_scene_time_preview(c.vault(), &c.timeline, req).map(|res| json!(res))
    };
    let saved = send(json!({"start_length_min": 1440})).unwrap();
    assert_eq!(saved.start_length_min, Some(1440.));
    assert_eq!(c.end(s[0]), (None, Some(NextUnclear)));
    assert_eq!(preview(Some(1440.)).unwrap()["end_reason"], "next_unclear");
    let saved = send(json!({})).unwrap();
    assert_eq!(saved.start_length_min, None);
    assert_eq!(c.end(s[0]), (Some(EARLY as f64), Some(Inferred)));
    assert_eq!(
        preview(None).unwrap(),
        json!({"end_world_min": EARLY as f64, "end_length_min": null, "next_scene_id": s[1],
               "end_reason": "inferred"})
    );

    let field = |e: AppError| {
        assert_eq!(e.code, "input.invalid");
        e.fields.unwrap().remove(0).field
    };
    for length in [0., -1., 1e300] {
        let e = send(json!({"start_length_min": length})).unwrap_err();
        assert_eq!(field(e), "start_length_min");
        let e = send(json!({"end": ["w", DAY_278], "end_length_min": length})).unwrap_err();
        assert_eq!(field(e), "end_length_min");
        assert_eq!(
            field(preview(Some(length)).unwrap_err()),
            "start_length_min"
        );
    }
    // Độ dài cuối mà không có mốc cuối.
    let e = send(json!({"end_length_min": 60})).unwrap_err();
    assert_eq!(field(e), "end_length_min");
    // Một phút là đã đủ chính xác.
    let saved = send(json!({"start_length_min": 1})).unwrap();
    assert_eq!(saved.start_length_min, None);
}

#[test]
fn calendar_marks_refuse_a_sent_length() {
    let (c, calendar) = Case::with("ngay");
    let s = c.scenes(1);
    let refused = |field: &str| text(("input.invalid", field, "invalid"));
    for _ in 0..2 {
        let sent = input(day(calendar, 278), Some(day(calendar, 279))).unwrap();
        let start = SceneTimeInput {
            start_length_min: Some(1440.),
            ..sent.clone()
        };
        let end = SceneTimeInput {
            end_length_min: Some(1440.),
            ..sent.clone()
        };
        assert_eq!(c.fails(s[0], Some(start)), refused("start_length_min"));
        assert_eq!(c.fails(s[0], Some(end)), refused("end_length_min"));
        // Lượt sau gửi đúng mốc đang lưu, đường đó không quy đổi lại.
        c.try_set(s[0], Some(sent)).unwrap();
    }
}

#[test]
fn case_6_reads_calendar_scenes_without_the_calendar() {
    let (c, calendar) = Case::with("ngay");
    let s = c.scenes(3);
    c.start(s[0], EARLY);
    c.set(s[1], day(calendar, 278), None);
    let before = (c.views(&s), c.open());
    c.switch("tl.cal", false);
    assert_eq!((c.views(&s), c.open()), before);
    c.refresh();
    assert_eq!(c.open(), before.1);
    c.start(s[2], DAY_278 + 180);
    assert_eq!(c.axis(&s), [s[2], s[0], s[1]]);
    // Gửi lại đúng mốc cũ lúc tắt lịch: giữ nguyên, không `module.off`.
    let row = c.row(s[1]);
    c.set(s[1], day(calendar, 278), None);
    assert_eq!(c.row(s[1]), row);
}

#[test]
fn case_7_editing_the_day_keeps_minute_and_length() {
    let (c, calendar) = Case::with("amduong");
    let s = c.scenes(1);
    let mark = json!(["at", calendar, {"nam": 1, "thang": 2, "ngay": 3}]);
    c.set(s[0], mark.clone(), Some(mark.clone()));
    let before = c.row(s[0]);
    assert_eq!(before.start_length_min, Some(1440.));
    assert_eq!(before.end_length_min, Some(1440.));
    c.edit(calendar, BasicEdit::SetEvenN("ngay", 20.));
    assert_eq!(c.row(s[0]), before);
    c.set(s[0], mark.clone(), Some(mark));
    assert_eq!(c.row(s[0]), before);
    // Mốc khác thì theo lịch mới.
    let next = json!(["at", calendar, {"nam": 1, "thang": 2, "ngay": 4}]);
    c.set(s[0], next, None);
    assert_eq!(c.row(s[0]).start_length_min, Some(1200.));
}

#[test]
fn case_8_levels_must_run_from_the_largest() {
    let (c, calendar) = Case::with("greg");
    let s = c.scenes(1);
    let at = |position: Value| json!(["at", calendar, position]);
    for position in [
        json!({"nam": 812, "ngay": 15}),
        json!({"ngay": 15}),
        json!({"thang": 3}),
        json!({"nam": 812, "thang": 3, "gio": 4}),
        json!({"nam": 812, "thang": 3, "ngay": 4, "phut": 5}),
    ] {
        let wrong = |field| text(("input.invalid", field, "invalid"));
        let start = input(at(position.clone()), None);
        assert_eq!(c.fails(s[0], start), wrong("start"), "{position}");
        let end = input(json!(["w", 0]), Some(at(position)));
        assert_eq!(c.fails(s[0], end), wrong("end"));
    }
    let c2 = Case::with("ngay");
    let s = c2.0.scenes(1);
    let hour_only = input(json!(["at", c2.1, {"gio": 3}]), None);
    assert_eq!(c2.0.fails(s[0], hour_only).0, "input.invalid");
}

/// Vị trí nhập và độ dài phải có.
type Lengths = Vec<(Value, Option<f64>)>;

/// Độ dài của từng mức nhập ở bốn mẫu, kể cả năm nhuận và tháng dài ngắn khác nhau.
#[test]
fn lengths_follow_the_smallest_entered_level() {
    let day = DAY as f64;
    let cases: [(&str, Lengths); 4] = [
        (
            "greg",
            vec![
                (json!({"nam": 811}), Some(365. * day)),
                (json!({"nam": 812}), Some(366. * day)),
                (json!({"nam": 812, "thang": 2}), Some(29. * day)),
                (json!({"nam": 811, "thang": 2}), Some(28. * day)),
                (json!({"nam": 812, "thang": 12}), Some(31. * day)),
                (json!({"nam": 812, "thang": 2, "ngay": 29}), Some(day)),
                (
                    json!({"nam": -3, "thang": 1, "ngay": 1, "gio": 4}),
                    Some(60.),
                ),
                (
                    json!({"nam": 1, "thang": 1, "ngay": 1, "gio": 4, "phut": 40}),
                    None,
                ),
                (
                    json!({"nam": 1, "thang": 1, "ngay": 1, "gio": 4, "phut": 40, "giay": 1}),
                    None,
                ),
            ],
        ),
        (
            "amduong",
            vec![
                (json!({"nam": 1, "thang": 1, "ngay": 3}), Some(day)),
                (
                    json!({"nam": 1, "thang": 1, "ngay": 3, "gio": 0}),
                    Some(60.),
                ),
                (
                    json!({"nam": 1, "thang": 1, "ngay": 3, "gio": 0, "phut": 0}),
                    None,
                ),
            ],
        ),
        (
            "ngay",
            vec![
                (json!({"ngay": -4}), Some(day)),
                (json!({"ngay": 4, "gio": 0}), None),
            ],
        ),
        (
            "chuky",
            vec![
                (json!({"ngay": 4}), Some(day)),
                (json!({"ngay": 4, "gio": 23}), None),
            ],
        ),
    ];
    for (template, marks) in cases {
        let (c, calendar) = Case::with(template);
        let s = c.scenes(1);
        for (position, length) in marks {
            c.set(s[0], json!(["at", calendar, position]), None);
            assert_eq!(c.lengths(s[0]).0, length, "{template} {position}");
        }
    }
    // Một phút dài 100 giây: đã nhập tới phút vẫn là chính xác.
    let (c, calendar) = Case::with("greg");
    c.edit(calendar, BasicEdit::SetEvenN("phut", 100.));
    let s = c.scenes(1);
    let minute = json!({"nam": 1, "thang": 1, "ngay": 1, "gio": 4, "phut": 40});
    c.set(s[0], json!(["at", calendar, minute]), None);
    assert_eq!(c.lengths(s[0]).0, None);
}

/// Hai đơn vị liền nhau luôn rõ trước sau, kể cả khi neo lẻ làm phút bị làm tròn.
#[test]
fn neighbouring_units_never_overlap() {
    for (template, top) in [("greg", "nam"), ("amduong", "nam"), ("ngay", "ngay")] {
        for anchor in [0., 0.1, 1000.25, -7.3, 1e9 + 0.7] {
            let (c, calendar) = Case::with(template);
            c.edit(calendar, BasicEdit::SetAnchor(anchor));
            let s = c.scenes(2);
            let check = |first: Value, second: Value| {
                c.set(s[0], json!(["at", calendar, first]), None);
                c.set(s[1], json!(["at", calendar, second]), None);
                let reason = c.view(s[0]).end_reason;
                assert_eq!(reason, Some(Inferred), "{template} {anchor} {first}");
            };
            for i in [-300, 1, 2, 7, 99, 812] {
                check(json!({top: i}), json!({top: i + 1}));
                if top == "nam" {
                    for month in 1..12 {
                        let at = |thang: i64| json!({"nam": i, "thang": thang});
                        check(at(month), at(month + 1));
                    }
                    let at = |ngay: i64| json!({"nam": i, "thang": 1, "ngay": ngay});
                    check(at(28), at(29));
                }
            }
        }
    }
}

#[test]
fn case_8b_an_end_on_the_same_day_is_not_early() {
    let (c, calendar) = Case::with("ngay");
    let s = c.scenes(1);
    c.set(s[0], json!(["w", EARLY]), Some(day(calendar, 278)));
    let view = c.view(s[0]);
    assert!(!view.end_before_start);
    assert_eq!(view.end_reason, Some(Set));
    assert_eq!(c.lengths(s[0]), (None, Some(DAY as f64)));
    c.set(s[0], json!(["w", EARLY]), Some(day(calendar, 277)));
    assert!(c.view(s[0]).end_before_start);
}

#[test]
fn case_8c_the_gap_starts_where_the_day_ends() {
    let (c, calendar) = Case::with("ngay");
    let s = c.scenes(2);
    c.threshold(100.);
    c.set(s[0], day(calendar, 278), None);
    let midnight = DAY_278 + DAY;
    c.start(s[1], midnight + 100);
    assert_eq!(c.end(s[0]), (Some((midnight + 100) as f64), Some(Inferred)));
    c.start(s[1], midnight + 101);
    assert_eq!(c.end(s[0]), (None, Some(NextTooFar)));
    assert_eq!(c.open(), todo(&[(s[0], "end")]));
    // Hai mốc đủ phút đo như nay.
    c.start(s[0], midnight);
    assert_eq!(c.end(s[0]).1, Some(NextTooFar));
    c.start(s[0], midnight + 1);
    assert_eq!(c.end(s[0]).1, Some(Inferred));
}

#[test]
fn case_8d_equal_marks_are_unclear_only_without_minutes() {
    let (c, calendar) = Case::with("ngay");
    let s = c.scenes(2);
    let (whole, exact) = (day(calendar, 278), json!(["w", EARLY]));
    for (first, second, reason) in [
        (&whole, &whole, NextUnclear),
        (&whole, &exact, NextUnclear),
        (&exact, &exact, Inferred),
    ] {
        c.set(s[0], first.clone(), None);
        c.set(s[1], second.clone(), None);
        assert_eq!(c.end(s[0]).1, Some(reason));
        assert_eq!(c.open(), todo(&[]));
    }
    assert_eq!(c.end(s[0]).0, Some(EARLY as f64));
}

/// Hàng ghi trước phiếu này: cột độ dài trống.
#[test]
fn case_8e_an_old_row_gets_its_length_when_sent_again() {
    let (c, calendar) = Case::with("greg");
    let s = c.scenes(2);
    let year = json!(["at", calendar, {"nam": 812}]);
    let gapped = json!(["at", calendar, {"thang": 3}]);
    c.start(s[0], 0);
    c.start(s[1], 0);
    c.run(|t| {
        for (scene, mark) in [(s[0], &year), (s[1], &gapped)] {
            t.execute(
                "UPDATE cal_scene_times SET start_mark=?2,start_world_min=777 WHERE scene_id=?1",
                params![scene.as_bytes(), mark.to_string()],
            )
            .unwrap();
        }
    });
    let old = c.row(s[0]);
    assert_eq!(c.end(s[0]), (Some(777.), Some(Inferred)), "reads as before");
    assert_eq!(c.row(s[0]), old, "reading must not rewrite the row");
    c.switch("tl.cal", false);
    c.set(s[0], year.clone(), None);
    assert_eq!(c.row(s[0]).start_length_min, None);
    c.switch("tl.cal", true);
    c.set(s[0], year, None);
    let filled = c.row(s[0]);
    assert_eq!(filled.start_world_min, Some(777.));
    assert_eq!(filled.start_length_min, Some(366. * DAY as f64));
    // Mốc cũ thiếu bậc giữa vẫn gửi lại được, ví dụ khi tác giả chỉ thêm giờ cuối.
    c.set(s[1], gapped, Some(json!(["w", 800])));
    let kept = c.row(s[1]);
    assert_eq!(
        (kept.start_world_min, kept.start_length_min),
        (Some(777.), None)
    );
}

#[test]
fn case_8f_midnight_after_a_whole_day_is_a_change() {
    let c = Case::new(true, false);
    let s = c.scenes(1);
    c.try_set(s[0], world(DAY_278, 1440.)).unwrap();
    c.try_set(s[0], world(DAY_278, 1440.)).unwrap();
    assert_eq!(c.events(), 1, "sending the same day again writes nothing");
    c.start(s[0], DAY_278);
    assert_eq!(c.row(s[0]).start_length_min, None);
    assert_eq!(c.events(), 2);
}

// Ca 9, phần Hoàn tác qua lệnh; phần gói ở `tests/calendar_package.rs`.
#[test]
fn case_9_undo_restores_the_lengths() {
    let (c, calendar) = Case::with("ngay");
    let s = c.scenes(1);
    let list = || {
        let req = json!({"context_id": c.context, "scene_ids": s});
        let req = serde_json::from_value(req).unwrap();
        let times = cal_scene_time_list(c.vault(), &c.timeline, req).unwrap();
        json!(times)["times"][0].clone()
    };
    let restore = |previous: &Value, seen: &Value| {
        let req = json!({"op_id": OpId::new(), "context_id": c.context, "scene_id": s[0],
                         "previous": previous, "seen": seen});
        let req = serde_json::from_value(req).unwrap();
        cal_scene_time_restore(c.vault(), &c.timeline, req, 30)
    };
    c.set(s[0], day(calendar, 278), Some(day(calendar, 279)));
    let first = list();
    assert_eq!(first["saved"]["start_length_min"], 1440.);
    assert_eq!(first["saved"]["end_length_min"], 1440.);
    assert_eq!(first["end_length_min"], 1440.);
    assert_eq!(first["axis_world_min"], DAY_278 as f64);
    let old = &first["saved"];
    // Chỉ khác độ dài cũng là đã đổi: `seen` cũ bị từ chối, `previous` được ghi lại.
    let end = json!(["w", DAY_278 + DAY]);
    c.set(s[0], json!(["w", DAY_278]), Some(end));
    let exact = list()["saved"].clone();
    let mut wrong_seen = exact.clone();
    wrong_seen["start_length_min"] = json!(1440.);
    assert_eq!(
        restore(old, &wrong_seen).err().unwrap().code,
        "conflict.stale"
    );
    restore(old, &exact).unwrap();
    assert_eq!(&list()["saved"], old);

    for (field, value) in [("start_length_min", 0.), ("end_length_min", -5.)] {
        let mut wrong = exact.clone();
        wrong[field] = json!(value);
        let e = restore(&wrong, old).err().unwrap();
        assert_eq!(e.fields.unwrap()[0].field, field);
    }
    let mut loose = exact;
    loose["end_mark"] = Value::Null;
    loose["end_world_min"] = Value::Null;
    loose["end_length_min"] = json!(60.);
    let e = restore(&loose, old).err().unwrap();
    assert_eq!(e.fields.unwrap()[0].field, "end_length_min");
}

// Ca 9, bản ghi trong gói: thiếu hai trường là gói cũ, độ dài sai là gói hỏng.
#[test]
fn case_9_package_records_check_the_lengths() {
    let record = |extra: Value| {
        let mut record = json!({
            "kind": "cal_scene_time", "codec_version": 1, "id": Uuid::new_v4(),
            "context_id": Uuid::new_v4(), "scene_id": Uuid::new_v4(), "start_mark": ["w", 1],
            "end_mark": null, "start_world_min": 1., "end_world_min": null,
            "shown_calendar_id": null, "calendar_link_hidden": false, "updated_utc_ms": 1,
        });
        let fields = record.as_object_mut().unwrap();
        fields.extend(extra.as_object().unwrap().clone());
        record
    };
    let check = |extra| PackageCodec::validate(&CalendarPackageCodec, &record(extra));
    check(json!({})).unwrap();
    check(json!({"start_length_min": 1440.})).unwrap();
    check(json!({"end_mark": ["w", 2], "end_length_min": 60.})).unwrap();
    for wrong in [
        json!({"start_length_min": 0.}),
        json!({"start_length_min": -1.}),
        json!({"end_length_min": 60.}),
    ] {
        assert_eq!(check(wrong).unwrap_err().code, "io.unreadable");
    }
}

/// Quy tắc xếp viết thẳng theo phiếu: dò ngược từng cảnh.
fn slow_points(times: &[Option<(f64, Option<f64>)>]) -> Vec<Option<f64>> {
    let mut points: Vec<Option<f64>> = vec![];
    for time in times {
        points.push(time.map(|(start, length)| {
            let within = |point: &f64| *point >= start && *point < start + length.unwrap_or(0.);
            points
                .iter()
                .rev()
                .flatten()
                .copied()
                .find(within)
                .unwrap_or(start)
        }));
    }
    points
}

#[test]
fn case_10_ten_thousand_mixed_scenes_have_one_stable_order() {
    let c = Case::new(true, false);
    let s = c.scenes(10_000);
    // Trộn có định trước: phút, giờ, ngày, năm, chưa có giờ; ngày lặp lại để có nhiều cảnh trùng.
    let mut seed = 7_u64;
    let mut random = |n: u64| {
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (seed >> 33) % n
    };
    let times: Vec<Option<(f64, Option<f64>)>> = (0..s.len())
        .map(|_| {
            let minute = random(3 * 365 * DAY as u64) as f64;
            let length = [None, Some(60.), Some(1440.), Some(525_600.)];
            match random(5) {
                4 => None,
                i => {
                    let length = length[i as usize];
                    let unit: f64 = length.unwrap_or(1.);
                    Some(((minute / unit).floor() * unit, length))
                }
            }
        })
        .collect();
    let fill = |order: &mut dyn Iterator<Item = usize>| {
        c.run(|t| {
            t.execute("DELETE FROM cal_scene_times", []).unwrap();
            let mut q = t
                .prepare(
                    "INSERT INTO cal_scene_times(context_id,scene_id,start_mark,start_world_min,
                                                 start_length_min,updated_utc_ms)
                     VALUES(?1,?2,json_array('w',?3),?3,?4,1)",
                )
                .unwrap();
            for i in order {
                if let Some((start, length)) = times[i] {
                    let id = s[i].as_bytes();
                    q.execute(params![c.context.to_bytes(), id, start, length])
                        .unwrap();
                }
            }
        })
    };
    let read = |batches: &mut dyn Iterator<Item = &[Uuid]>| -> HashMap<Uuid, Option<f64>> {
        batches
            .flat_map(|ids| c.views(ids))
            .map(|view| (view.scene_id, view.axis_world_min))
            .collect()
    };
    fill(&mut (0..s.len()));
    let forward = read(&mut s.chunks(500));
    fill(&mut (0..s.len()).rev());
    assert_eq!(read(&mut s.chunks(500).rev()), forward);
    let expected: HashMap<_, _> = s.iter().copied().zip(slow_points(&times)).collect();
    assert_eq!(forward, expected);
}
