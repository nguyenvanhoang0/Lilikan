//! Nghiệm thu P-M89 với Timeline giả: luật suy cuối, việc thiếu giờ, mốc và công tắc.
//! Phần nối với Timeline và N2 thật ở `tests/scene_times.rs` của crate.
use super::*;
use crate::{
    common::id::{ChapterId, ContextId},
    contracts::timeline::v1::*,
    foundation::n2_library::{
        LibStoryGetReq, NarrativeChange, NarrativeChangeHook, NarrativeKind, lib_story_get,
    },
};
use rusqlite::trace::TraceEventCodes;
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
};
mod removal;

mod contract;
mod known_levels;

/// Mỗi phần tử là một đơn vị kể: cảnh có bản văn, cảnh dự kiến, hoặc Chương chưa chia cảnh.
#[derive(Clone, Copy)]
enum Unit {
    Placed(Uuid),
    Planned(Uuid),
    Chapter,
}
use Unit::*;

#[derive(Default)]
struct FakeTimeline {
    units: RefCell<Vec<Unit>>,
    off: Cell<bool>,
    broken: Cell<bool>,
    cut: Cell<Option<Uuid>>,
    reads: Cell<usize>,
}
impl FakeTimeline {
    fn place(&self, scenes: &[Uuid]) {
        self.units
            .replace(scenes.iter().copied().map(Placed).collect());
    }
    fn gate(&self) -> Result<()> {
        if self.off.get() {
            return Err(AppError::new("contract.provider_off"));
        }
        if self.broken.get() {
            return Err(AppError::new("db.busy"));
        }
        Ok(())
    }
}
impl TimelineProvider<Transaction<'_>> for FakeTimeline {
    fn narrative_units(
        &self,
        _: &Transaction,
        r: NarrativeUnitsRequest,
    ) -> Result<Vec<NarrativeUnit>> {
        self.gate()?;
        assert!(r.from_chapter_id.is_none() && r.to_chapter_id.is_none());
        self.reads.set(self.reads.get() + 1);
        let units = self.units.borrow();
        let unit = |(i, unit): (usize, &Unit)| {
            let chapter = Some(ChapterId(Uuid::from_u128(i as u128 + 1)));
            let (kind, chapter_id, scene_id) = match *unit {
                Placed(id) => (NarrativeUnitKind::Scene, chapter, Some(id)),
                Planned(id) => (NarrativeUnitKind::Scene, None, Some(id)),
                Chapter => (NarrativeUnitKind::Chapter, chapter, None),
            };
            NarrativeUnit {
                index: (i as u64 + 1).try_into().unwrap(),
                kind,
                chapter_id,
                scene_id,
                continued_scene_id: None,
            }
        };
        Ok(units.iter().enumerate().map(unit).collect())
    }
    fn scene_get(&self, t: &Transaction, r: SceneGetRequest) -> Result<SceneGetResult> {
        self.gate()?;
        // Như bản thật: cảnh thuộc ngữ cảnh khác nằm trong `missing`.
        let (found, missing) = r.ids.into_iter().partition::<Vec<_>, _>(|id| {
            t.query_row(
                "SELECT EXISTS(SELECT 1 FROM tl_scenes WHERE context_id=?1 AND scene_id=?2)",
                params![r.context_id.to_bytes(), id.as_bytes()],
                |r| r.get(0),
            )
            .unwrap()
        });
        let scene = |id| Scene {
            id,
            title: String::new(),
            summary: None,
            planning: if self.cut.get() == Some(id) {
                ScenePlanning::Cut
            } else {
                ScenePlanning::Written
            },
            type_code: None,
            lane_id: None,
        };
        Ok(SceneGetResult {
            scenes: found.into_iter().map(scene).collect(),
            missing,
        })
    }
    fn presence(&self, _: &Transaction, _: PresenceRequest) -> Result<Vec<Presence>> {
        unreachable!()
    }
}

struct Case {
    dir: TempDir,
    vault: Option<Vault>,
    story: Uuid,
    context: ContextId,
    timeline: FakeTimeline,
    now: Cell<i64>,
}
impl Case {
    fn new(world: bool, calendar: bool) -> Self {
        let dir = TempDir::new();
        let vault = Vault::open(&dir.0).unwrap();
        let story = lib_story_create(&vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
            .unwrap()
            .story_id;
        let context = lib_story_get(&vault, LibStoryGetReq { story_id: story })
            .unwrap()
            .context_id;
        let case = Self {
            dir,
            vault: Some(vault),
            story: story.0,
            context,
            timeline: FakeTimeline::default(),
            now: Cell::new(10),
        };
        case.switch("tl.world", world);
        case.switch("tl.cal", calendar);
        case
    }
    fn vault(&self) -> &Vault {
        self.vault.as_ref().unwrap()
    }
    fn reopen(&mut self) {
        drop(self.vault.take());
        self.vault = Some(Vault::open(&self.dir.0).unwrap());
    }
    fn switch(&self, key: &str, on: bool) {
        let req = CfgModuleSetReq {
            op_id: OpId::new(),
            target: ScopeTarget::Story(StoryId(self.story)),
            change: ModuleChange::Feature {
                feature_key: key.into(),
                enabled: on.into(),
            },
        };
        cfg_module_set(self.vault(), req, 2).unwrap();
    }
    fn run<T>(&self, test: impl FnOnce(&Transaction) -> T) -> T {
        self.vault()
            .write(DbFile::Workspace, |t| Ok(test(t)))
            .unwrap()
    }
    /// Tạo `n` cảnh đã có bản văn, theo đúng thứ tự kể.
    fn scenes(&self, n: usize) -> Vec<Uuid> {
        let ids: Vec<_> = (0..n).map(|_| Uuid::new_v4()).collect();
        self.run(|t| {
            for id in &ids {
                new_scene(t, self.story, self.context, *id);
            }
        });
        self.timeline.place(&ids);
        ids
    }
    fn try_set(&self, scene: Uuid, input: Option<SceneTimeInput>) -> Result<Option<SceneTimeRow>> {
        self.now.set(self.now.get() + 1);
        self.vault().write(DbFile::Workspace, |t| {
            set_scene_time(
                t,
                &self.timeline,
                self.context,
                scene,
                input,
                self.now.get(),
            )
        })
    }
    fn set(&self, scene: Uuid, start: Value, end: Option<Value>) {
        self.try_set(scene, input(start, end)).unwrap();
    }
    fn start(&self, scene: Uuid, minute: i64) {
        self.set(scene, json!(["w", minute]), None)
    }
    fn clear(&self, scene: Uuid) {
        self.try_set(scene, None).unwrap();
    }
    fn fails(&self, scene: Uuid, input: Option<SceneTimeInput>) -> (String, String, String) {
        let before = self.snapshot();
        let e = self.try_set(scene, input).unwrap_err();
        assert_eq!(
            self.snapshot(),
            before,
            "a refused write must change nothing"
        );
        let field = e.fields.unwrap_or_default().pop();
        let (field, reason) = field.map_or(Default::default(), |f| (f.field, f.reason_key));
        (e.code.to_string(), field, reason)
    }
    fn view(&self, scene: Uuid) -> SceneTimeView {
        self.run(|t| scene_times(t, &self.timeline, self.context, &[scene]))
            .unwrap()
            .remove(0)
    }
    fn end(&self, scene: Uuid) -> (Option<f64>, Option<EndReason>) {
        let view = self.view(scene);
        assert_eq!(
            view.end_inferred,
            view.end_reason == Some(EndReason::Inferred)
        );
        (view.end_world_min, view.end_reason)
    }
    /// Việc đang mở: cảnh và phần thiếu.
    fn open(&self) -> BTreeMap<Uuid, String> {
        self.tasks("open")
    }
    fn tasks(&self, state: &str) -> BTreeMap<Uuid, String> {
        self.run(|t| {
            t.prepare(
                "SELECT target_id,json_extract(payload,'$.missing') FROM review_queue
                 WHERE item_kind='scene_missing_time' AND state=?1
                   AND dedupe_key='scene:'||lower(substr(hex(target_id),1,8)||'-'||substr(hex(target_id),9,4)
                       ||'-'||substr(hex(target_id),13,4)||'-'||substr(hex(target_id),17,4)||'-'||substr(hex(target_id),21))",
            )
            .unwrap()
            .query_map([state], |r| Ok((Uuid::from_bytes(r.get(0)?), r.get(1)?)))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap()
        })
    }
    fn snapshot(&self) -> Vec<Vec<Vec<rusqlite::types::Value>>> {
        self.run(|t| ["cal_scene_times", "review_queue", "core_events"].map(|q| rows(t, q)))
            .into()
    }
    fn events(&self) -> i64 {
        self.run(|t| count(t, TIME_EVENTS))
    }
    fn hook(&self) -> Result<()> {
        self.vault().write(DbFile::Workspace, |t| {
            SceneTimeReviews(&self.timeline).apply(
                t,
                &NarrativeChange {
                    op_id: OpId::new(),
                    story_id: StoryId(self.story),
                    context_id: self.context,
                    now: 99,
                    kind: NarrativeKind::Moved(vec![]),
                },
            )
        })
    }
    fn refresh(&self) {
        self.run(|t| refresh_scene_time_reviews(t, &self.timeline, self.context, 99))
            .unwrap()
    }
    fn dismiss(&self, scene: Uuid) {
        self.run(|t| {
            assert_eq!(
                t.execute(
                    "UPDATE review_queue SET state='dismissed',resolved_utc_ms=9
                     WHERE target_id=?1 AND state='open'",
                    [scene.as_bytes()],
                )
                .unwrap(),
                1
            )
        })
    }
    fn threshold(&self, minutes: f64) {
        self.run(|t| {
            t.execute(
                "INSERT INTO cal_story_origins(story_id,gap_threshold_min) VALUES(?1,?2)
                 ON CONFLICT(story_id) DO UPDATE SET gap_threshold_min=excluded.gap_threshold_min",
                params![self.story.as_bytes(), minutes],
            )
            .unwrap()
        });
    }
}

const TIME_EVENTS: &str = "core_events WHERE event_kind='cal.time_changed'";
const DAY: i64 = 1440;

fn new_scene(t: &Transaction, story: Uuid, context: ContextId, id: Uuid) {
    create_object(t, id, "tl_scene", Some(story), 4).unwrap();
    t.execute(
        "INSERT INTO tl_scenes(context_id,scene_id,title,planning_code,plan_sort_key,created_utc_ms)
         VALUES(?1,?2,'','written','V',4)",
        params![context.to_bytes(), id.as_bytes()],
    )
    .unwrap();
}
fn input(start: Value, end: Option<Value>) -> Option<SceneTimeInput> {
    Some(SceneTimeInput {
        start: Some(MarkJson(start)),
        end: end.map(MarkJson),
        ..Default::default()
    })
}
fn todo(items: &[(Uuid, &str)]) -> BTreeMap<Uuid, String> {
    items
        .iter()
        .map(|(id, part)| (*id, part.to_string()))
        .collect()
}
fn text(parts: (&str, &str, &str)) -> (String, String, String) {
    (parts.0.into(), parts.1.into(), parts.2.into())
}

// Nghiệm thu P-M89: 1
#[test]
fn five_scenes_from_the_goal() {
    let mut c = Case::new(false, true);
    let s = c.scenes(5);
    let calendar = c.run(|t| add(t, c.story, "amduong"));
    let day = |d: i64| json!(["at", calendar, {"nam": 1, "thang": 1, "ngay": d}]);
    let minute = |c: &Case, d: i128| {
        let date = [("nam", 1), ("thang", 1), ("ngay", d)].map(|(k, v)| (k.into(), v));
        c.run(|t| to_world_min(&load_calendar(t, calendar).unwrap(), &date.into()).unwrap())
    };
    for (scene, d) in [(1, 3), (2, 5), (4, 2)] {
        c.set(s[scene], day(d), None);
        c.reopen();
    }
    assert_eq!(
        c.end(s[1]),
        (Some(minute(&c, 5)), Some(EndReason::Inferred))
    );
    assert_eq!(c.end(s[2]), (None, Some(EndReason::NextMissing)));
    assert_eq!(c.end(s[4]), (None, Some(EndReason::NoNext)));
    assert_eq!(c.open(), todo(&[(s[2], "end"), (s[3], "start")]));

    c.set(s[3], day(6), None);
    c.reopen();
    assert_eq!(
        c.end(s[2]),
        (Some(minute(&c, 6)), Some(EndReason::Inferred))
    );
    assert_eq!(c.end(s[3]), (None, Some(EndReason::NextEarlier)));
    assert_eq!(c.open(), todo(&[(s[3], "end")]));

    c.set(s[3], day(6), Some(day(7)));
    c.reopen();
    assert_eq!(c.end(s[3]), (Some(minute(&c, 7)), Some(EndReason::Set)));
    assert_eq!(c.open(), todo(&[]));
    // Cuối suy ra không ghi vào kho.
    assert_eq!(
        c.run(|t| count(t, "cal_scene_times WHERE end_world_min IS NOT NULL")),
        1
    );
    assert_eq!(
        c.run(|t| count(t, "cal_scene_times WHERE line_id IS NOT NULL")),
        0
    );
}

// Nghiệm thu P-M89: 2
#[test]
fn editing_the_calendar_keeps_minutes_and_marks() {
    let c = Case::new(false, true);
    let s = c.scenes(1);
    let calendar = c.run(|t| add(t, c.story, "greg"));
    let mark = json!(["at", calendar, {"nam": 1, "thang": 2, "ngay": 3}]);
    c.set(s[0], mark.clone(), None);
    let before = c.run(|t| rows(t, "cal_scene_times"));
    let old = c.view(s[0]);
    assert_eq!(old.start_mark, Some(MarkJson(mark.clone())));
    assert_eq!(old.calendar_id, Some(calendar));
    c.run(|t| {
        let months = [28, 31, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
        let edit = BasicEdit::SetTable("thang", months.map(Value::from).into(), Some(11));
        edit_basic(t, calendar, edit, 5).unwrap();
        let moved = to_world_min(&load_calendar(t, calendar).unwrap(), &pos(1, 2, 3)).unwrap();
        assert_ne!(
            Some(moved),
            old.start_world_min,
            "the edit must move this date"
        );
    });
    assert_eq!(c.run(|t| rows(t, "cal_scene_times")), before);
    // Gửi lại đúng mốc cũ sau khi sửa lịch vẫn là không đổi.
    c.set(s[0], mark, None);
    assert_eq!(c.run(|t| rows(t, "cal_scene_times")), before);
    assert_eq!(c.events(), 1);
}

// Nghiệm thu P-M89: 3
#[test]
fn inferred_end_follows_the_order() {
    let c = Case::new(true, false);
    let s = c.scenes(3);
    for (scene, minute) in [(0, 0), (1, 100), (2, 200)] {
        c.start(s[scene], minute);
    }
    assert_eq!(c.view(s[0]).next_scene_id, Some(s[1]));
    assert_eq!(c.end(s[0]).0, Some(100.));
    c.timeline.place(&[s[0], s[2], s[1]]);
    assert_eq!(c.view(s[0]).next_scene_id, Some(s[2]));
    assert_eq!(c.end(s[0]).0, Some(200.));
}

// Nghiệm thu P-M89: 4
#[test]
fn next_at_the_same_minute_or_one_earlier() {
    let c = Case::new(true, false);
    let s = c.scenes(2);
    c.start(s[0], 50);
    c.start(s[1], 50);
    assert_eq!(c.end(s[0]), (Some(50.), Some(EndReason::Inferred)));
    assert_eq!(c.open(), todo(&[]));
    c.start(s[1], 49);
    assert_eq!(c.end(s[0]), (None, Some(EndReason::NextEarlier)));
    assert_eq!(c.open(), todo(&[(s[0], "end")]));
}

// Nghiệm thu P-M89: 5
#[test]
fn skips_units_without_a_place_for_time() {
    let c = Case::new(true, false);
    let s = c.scenes(3);
    for between in [Planned(s[1]), Chapter] {
        c.timeline
            .units
            .replace(vec![Placed(s[0]), between, Placed(s[2])]);
        c.start(s[0], 0);
        c.start(s[2], 90);
        assert_eq!(c.end(s[0]), (Some(90.), Some(EndReason::Inferred)));
        assert_eq!(c.open(), todo(&[]));
    }
    // Cảnh dự kiến đã có giờ cũng không chen vào giữa hai cảnh có bản văn.
    c.timeline
        .units
        .replace(vec![Placed(s[0]), Planned(s[1]), Placed(s[2])]);
    c.start(s[1], 40);
    assert_eq!(c.end(s[0]).0, Some(90.));
    assert_eq!(c.end(s[1]), (None, Some(EndReason::NotWritten)));
    assert_eq!(c.open(), todo(&[]));
}

// Nghiệm thu P-M89: 6
#[test]
fn threshold_is_inclusive() {
    let c = Case::new(true, false);
    let s = c.scenes(2);
    c.threshold(DAY as f64);
    c.start(s[0], 0);
    c.start(s[1], DAY);
    assert_eq!(c.end(s[0]), (Some(1440.), Some(EndReason::Inferred)));
    assert_eq!(c.open(), todo(&[]));
    c.start(s[1], DAY + 1);
    assert_eq!(c.end(s[0]), (None, Some(EndReason::NextTooFar)));
    assert_eq!(c.open(), todo(&[(s[0], "end")]));
    // Đổi ngưỡng rồi gọi hàm xét lại thì việc theo ngưỡng mới.
    c.threshold((DAY + 1) as f64);
    c.refresh();
    assert_eq!(c.open(), todo(&[]));
}

// Nghiệm thu P-M90: 24. Đổi ngưỡng qua `set_story_origins` xét lại việc trong cùng giao dịch.
#[test]
fn changing_the_gap_threshold_reviews_scenes() {
    let c = Case::new(true, false);
    let s = c.scenes(2);
    let set = |narrator: Option<f64>, gap_threshold_min| {
        let origins = StoryOrigins {
            narrator: narrator.map(Mark::World),
            gap_threshold_min,
            ..Default::default()
        };
        c.vault().write(DbFile::Workspace, |t| {
            set_story_origins(t, &c.timeline, StoryId(c.story), origins, 50)
        })
    };
    let missing_end = todo(&[(s[0], "end")]);
    set(None, Some(1440.)).unwrap();
    c.start(s[0], 0);
    c.start(s[1], DAY + 1);
    assert_eq!(c.open(), missing_end);
    set(None, Some(1441.)).unwrap();
    assert_eq!(c.open(), todo(&[]));
    assert_eq!(c.end(s[0]), (Some(1441.), Some(EndReason::Inferred)));
    // Siết lại thì việc mở lại; bỏ ngưỡng thì đóng.
    set(None, Some(1440.)).unwrap();
    assert_eq!(c.open(), missing_end);
    set(None, None).unwrap();
    assert_eq!(c.open(), todo(&[]));
    set(None, Some(1440.)).unwrap();

    // Chỉ đổi mốc, hoặc ghi lại đúng ngưỡng cũ, thì không đọc mạch kể.
    let reads = c.timeline.reads.get();
    set(Some(5.), Some(1440.)).unwrap();
    set(Some(5.), Some(1440.)).unwrap();
    assert_eq!(c.timeline.reads.get(), reads);

    // Lỗi đọc mạch kể: ngưỡng, sự kiện và việc cùng quay lui.
    let state = || (c.run(|t| rows(t, "cal_story_origins")), c.snapshot());
    let before = state();
    c.timeline.broken.set(true);
    assert_eq!(set(None, Some(1441.)).unwrap_err().code, "db.busy");
    assert_eq!(state(), before);
    c.timeline.broken.set(false);

    // Timeline tắt: ngưỡng vẫn đổi, việc cũ đứng yên.
    c.timeline.off.set(true);
    set(None, Some(1441.)).unwrap();
    assert_eq!(c.open(), missing_end);
    c.timeline.off.set(false);
    c.refresh();
    assert_eq!(c.open(), todo(&[]));
}

// Nghiệm thu P-M89: 7
#[test]
fn long_story_only_asks_after_the_first_timed_scene() {
    let c = Case::new(true, false);
    let s = c.scenes(300);
    c.hook().unwrap();
    c.refresh();
    assert_eq!(c.open(), todo(&[]));
    c.start(s[199], 0);
    let mut expected: Vec<_> = s[200..].iter().map(|id| (*id, "start")).collect();
    expected.push((s[199], "end"));
    assert_eq!(c.open(), todo(&expected));
}

// Nghiệm thu P-M89: 8
#[test]
fn clearing_the_first_timed_scene_moves_the_boundary() {
    let c = Case::new(true, false);
    let s = c.scenes(5);
    c.start(s[1], 0);
    c.start(s[3], 60);
    assert_eq!(
        c.open(),
        todo(&[
            (s[1], "end"),
            (s[2], "start"),
            (s[3], "end"),
            (s[4], "start")
        ])
    );
    c.clear(s[1]);
    assert_eq!(c.open(), todo(&[(s[3], "end"), (s[4], "start")]));
    assert_eq!(c.tasks("done").len(), 2);
    // Xóa giờ cuối cùng còn lại thì không còn việc nào.
    c.clear(s[3]);
    assert_eq!(c.open(), todo(&[]));
    assert_eq!(c.run(|t| count(t, "cal_scene_times")), 0);
}

// Nghiệm thu P-M89: 9
#[test]
fn dismissal_lasts_until_the_missing_part_changes() {
    let c = Case::new(true, false);
    let s = c.scenes(3);
    c.start(s[0], 0);
    c.dismiss(s[1]);
    c.refresh();
    c.start(s[0], 1);
    assert_eq!(c.tasks("dismissed"), todo(&[(s[1], "start")]));
    c.start(s[1], 5);
    assert_eq!(c.open(), todo(&[(s[1], "end"), (s[2], "start")]));
    // Bỏ qua lần nữa, làm đủ giờ, rồi thiếu lại đúng phần đó: là việc mới.
    c.dismiss(s[1]);
    c.set(s[1], json!(["w", 5]), Some(json!(["w", 6])));
    assert_eq!(c.tasks("dismissed"), todo(&[]));
    c.start(s[1], 5);
    assert_eq!(c.open(), todo(&[(s[1], "end"), (s[2], "start")]));
}

// Nghiệm thu P-M89: 13
#[test]
fn end_needs_a_start() {
    let c = Case::new(true, false);
    let s = c.scenes(1);
    for end in [Some(MarkJson(json!(["w", 1]))), None] {
        let input = SceneTimeInput {
            end,
            ..Default::default()
        };
        assert_eq!(
            c.fails(s[0], Some(input)),
            text(("input.invalid", "start", "required"))
        );
    }
}

// Nghiệm thu P-M89: 14
#[test]
fn end_before_start_is_kept_and_flagged() {
    let c = Case::new(true, false);
    let s = c.scenes(2);
    c.set(s[0], json!(["w", 10]), Some(json!(["w", 9])));
    let view = c.view(s[0]);
    assert!(view.end_before_start && !view.end_inferred);
    assert_eq!(
        (view.end_world_min, view.end_reason),
        (Some(9.), Some(EndReason::Set))
    );
    c.set(s[0], json!(["w", 10]), Some(json!(["w", 10])));
    assert!(!c.view(s[0]).end_before_start);
}

// Nghiệm thu P-M89: 15
#[test]
fn refuses_foreign_calendars_and_impossible_dates() {
    let c = Case::new(true, true);
    let s = c.scenes(1);
    let calendar = c.run(|t| add(t, c.story, "greg"));
    let other = lib_story_create(c.vault(), LibStoryCreateReq { op_id: OpId::new() }, 1)
        .unwrap()
        .story_id
        .0;
    // Truyện kia tắt Lịch: vẫn phải là «không có», không lộ công tắc của Truyện khác.
    let foreign = Uuid::new_v4();
    c.run(|t| {
        create_object(t, foreign, "cal_calendar", Some(other), 1).unwrap();
        t.execute(
            "INSERT INTO cal_calendars(calendar_id,scope_id,name,template_code,world_min_per_unit,anchor,display,created_utc_ms)
             SELECT ?1,?2,name,template_code,world_min_per_unit,anchor,display,1 FROM cal_calendars WHERE calendar_id=?3",
            params![foreign.as_bytes(), other.as_bytes(), calendar.as_bytes()],
        )
        .unwrap();
    });
    let day = |id: Uuid| json!(["at", id, {"ngay": 1}]);
    for id in [foreign, Uuid::new_v4()] {
        assert_eq!(c.fails(s[0], input(day(id), None)).0, "notfound.object");
        assert_eq!(
            c.fails(s[0], input(json!(["w", 1]), Some(day(id)))).0,
            "notfound.object"
        );
        let shown = SceneTimeInput {
            start: Some(MarkJson(json!(["w", 1]))),
            end: None,
            shown_calendar_id: Some(id),
            ..Default::default()
        };
        assert_eq!(c.fails(s[0], Some(shown)).0, "notfound.object");
    }
    let at = |position: Value| input(json!(["at", calendar, position]), None);
    for position in [
        json!({}),
        json!({"ngay": 1.5}),
        json!({"ngay": "1"}),
        json!([1]),
    ] {
        assert_eq!(
            c.fails(s[0], at(position)),
            text(("input.invalid", "start", "invalid"))
        );
    }
}

// Nghiệm thu P-M89: 15, vị trí sai báo đúng ô đầu hay ô cuối (Quyết định TL trên #1031, mục 4).
#[test]
fn impossible_dates_name_the_wrong_input() {
    let c = Case::new(true, true);
    let s = c.scenes(1);
    let calendar = c.run(|t| add(t, c.story, "greg"));
    let at = |position: &Value| json!(["at", calendar, position]);
    let good = json!({"nam": 1, "thang": 4, "ngay": 30});
    let refused = |field| text(("input.invalid", field, "out_of_range"));
    for bad in [
        json!({"nam": 1, "thang": 4, "ngay": 31}),
        json!({"nam": 1, "thang": 4, "ngay": 0}),
        json!({"nam": 1, "thang": 13, "ngay": 1}),
        json!({"nam": 1, "thang": 4, "ngay": 30, "tuan_trang": 1}),
        json!({"nam": 9_007_199_254_740_991_i64}),
    ] {
        let wrong_start = [None, Some(at(&good)), Some(json!(["w", 1])), Some(at(&bad))];
        for end in wrong_start {
            assert_eq!(c.fails(s[0], input(at(&bad), end)), refused("start"));
        }
        for start in [at(&good), json!(["w", 1])] {
            assert_eq!(c.fails(s[0], input(start, Some(at(&bad)))), refused("end"));
        }
    }
    c.set(s[0], at(&good), Some(at(&good)));
    // Phép quy đổi của P-M46 không biết ô nào gọi nó nên vẫn báo `position`.
    let e = c.run(|t| to_world_min(&load_calendar(t, calendar).unwrap(), &pos(1, 4, 31)));
    let field = e.unwrap_err().fields.unwrap().remove(0);
    assert_eq!(
        (field.field, field.reason_key),
        ("position".into(), "out_of_range".into())
    );
}

// Nghiệm thu P-M89: 16
#[test]
fn refuses_other_mark_modes() {
    let c = Case::new(true, true);
    let s = c.scenes(1);
    for mode in ["rel", "est", "span", "order", "free", "unk"] {
        let mark = json!([mode, 1]);
        assert_eq!(
            c.fails(s[0], input(mark.clone(), None)),
            text(("input.invalid", "start", "mode_not_supported"))
        );
        assert_eq!(
            c.fails(s[0], input(json!(["w", 1]), Some(mark))),
            text(("input.invalid", "end", "mode_not_supported"))
        );
    }
    for mark in [
        json!(["w"]),
        json!(["w", "1"]),
        json!(["w", 1, 2]),
        json!(["x", 1]),
        json!(5),
    ] {
        assert_eq!(
            c.fails(s[0], input(mark, None)),
            text(("input.invalid", "start", "invalid"))
        );
    }
}

/// Trần phút của cả hai dạng mốc (Hợp đồng, MHT-01).
#[test]
fn minutes_stay_in_the_safe_range() {
    let c = Case::new(true, true);
    let s = c.scenes(1);
    let max = 9_007_199_254_740_991_i64;
    for minute in [max, -max] {
        c.start(s[0], minute);
        assert_eq!(c.view(s[0]).start_world_min, Some(minute as f64));
    }
    for minute in [json!(max + 1), json!(-max - 1), json!(1e300)] {
        assert_eq!(
            c.fails(s[0], input(json!(["w", minute]), None)),
            text(("input.invalid", "start", "out_of_range"))
        );
    }
}

// Nghiệm thu P-M89: 17, 24. Cảnh ở Lưu trữ thử với Timeline thật.
#[test]
fn refuses_unusable_scenes_and_contexts() {
    let c = Case::new(true, false);
    let s = c.scenes(3);
    let branch = ContextId(Uuid::new_v4());
    c.run(|t| {
        create_object(t, branch.0, "context", Some(c.story), 1).unwrap();
        t.execute(
            "INSERT INTO contexts(context_id,scope_id,parent_context_id,context_kind,name,created_utc_ms)
             VALUES(?1,?2,?3,'branch','B',1)",
            params![branch.to_bytes(), c.story.as_bytes(), c.context.to_bytes()],
        )
        .unwrap();
        t.execute(
            "UPDATE tl_scenes SET context_id=?1 WHERE scene_id=?2",
            params![branch.to_bytes(), s[0].as_bytes()],
        )
        .unwrap();
        let sql = "UPDATE objects SET lifecycle='purged_stub' WHERE object_id=?1";
        t.execute(sql, [s[1].as_bytes()]).unwrap();
    });
    c.timeline.cut.set(Some(s[2]));
    let time = || input(json!(["w", 1]), None);
    assert_eq!(c.fails(s[0], time()).0, "notfound.object");
    assert_eq!(c.fails(s[1], time()).0, "notfound.object");
    assert_eq!(c.fails(Uuid::new_v4(), time()).0, "notfound.object");
    assert_eq!(
        c.fails(s[2], time()),
        text(("input.invalid", "scene_id", "invalid"))
    );
    c.run(|t| {
        let field = |e: AppError| (e.code.to_string(), e.fields.unwrap()[0].field.clone());
        let refused = ("input.invalid".to_string(), "context_id".to_string());
        let set = set_scene_time(t, &c.timeline, branch, s[0], time(), 1).unwrap_err();
        let read = scene_times(t, &c.timeline, branch, &s[..1]).unwrap_err();
        assert_eq!([field(set), field(read)], [refused.clone(), refused]);
        let library: [u8; 16] = t
            .query_row(
                "SELECT context_id FROM contexts JOIN scopes USING(scope_id) WHERE scope_kind='library'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        let library = ContextId(Uuid::from_bytes(library));
        let e = set_scene_time(t, &c.timeline, library, s[0], time(), 1).unwrap_err();
        assert_eq!(e.fields.unwrap()[0].reason_key, "scope_not_story");
    });
}

// Nghiệm thu P-M89: 18
#[test]
fn same_time_writes_nothing() {
    let c = Case::new(true, true);
    let s = c.scenes(2);
    let calendar = c.run(|t| add(t, c.story, "greg"));
    let raw = |text: String| serde_json::from_str::<Value>(&text).unwrap();
    let start = raw(format!(
        r#"["at","{calendar}",{{"nam":2,"thang":3,"ngay":4}}]"#
    ));
    let shuffled = raw(format!(
        r#"["at","{calendar}",{{"ngay":4,"nam":2,"thang":3}}]"#
    ));
    c.set(s[0], start, Some(json!(["w", 9e6])));
    let before = c.snapshot();
    // Hàng cũ lưu khóa theo thứ tự khác cũng phải nhận ra.
    c.run(|t| {
        t.execute(
            "UPDATE cal_scene_times SET start_mark=?1",
            [format!(
                r#"["at","{calendar}",{{"thang":3,"ngay":4,"nam":2}}]"#
            )],
        )
        .unwrap()
    });
    let stored = c.snapshot();
    c.set(s[0], shuffled, Some(json!(["w", 9_000_000])));
    assert_eq!(c.snapshot(), stored);
    assert_eq!(before[2], stored[2]);
    assert_eq!(c.events(), 1);
    // Xóa cảnh chưa có giờ cũng không ghi gì.
    c.clear(s[1]);
    assert_eq!(c.snapshot(), stored);
}

/// Sự kiện, hàng cũ trả về, nơi của cảnh và dấu ẩn lịch khi thay cả hàng (Hợp đồng).
#[test]
fn replaces_the_row_and_returns_the_old_one() {
    let c = Case::new(true, false);
    let s = c.scenes(1);
    assert_eq!(c.try_set(s[0], input(json!(["w", 1]), None)).unwrap(), None);
    let place = Uuid::new_v4();
    c.run(|t| {
        create_object(t, place, "wiki_profile", Some(c.story), 1).unwrap();
        t.execute(
            "UPDATE cal_scene_times SET place_id=?1,place_kind='wiki_profile',calendar_link_hidden=1",
            [place.as_bytes()],
        )
        .unwrap();
    });
    let old = c
        .try_set(s[0], input(json!(["w", 1]), Some(json!(["w", 2.5]))))
        .unwrap()
        .unwrap();
    assert_eq!(
        (old.start_world_min, old.end_mark.clone()),
        (Some(1.), None)
    );
    assert!(old.calendar_link_hidden);
    let old = c.try_set(s[0], None).unwrap().unwrap();
    assert_eq!(old.end_mark, Some(MarkJson(json!(["w", 2.5]))));
    assert_eq!(
        (old.place_id, old.calendar_link_hidden),
        (Some(place), false)
    );
    c.run(|t| {
        assert_eq!(count(t, TIME_EVENTS), 3);
        let sql = "core_events WHERE event_kind='cal.time_changed' AND object_kind='tl_scene' AND object_id=";
        assert_eq!(count(t, &format!("{sql}X'{}'", s[0].simple())), 3);
    });
}

// Nghiệm thu P-M89: 19
#[test]
fn both_switches_off_freeze_everything() {
    let c = Case::new(true, false);
    let s = c.scenes(3);
    c.start(s[0], 0);
    c.start(s[1], 5);
    assert_eq!(c.open(), todo(&[(s[1], "end"), (s[2], "start")]));
    let view = c.view(s[0]);
    c.switch("tl.world", false);
    let frozen = c.snapshot()[..2].to_vec();
    let e = c.try_set(s[2], input(json!(["w", 9]), None)).unwrap_err();
    assert_eq!(e.code, "module.off");
    assert_eq!(c.try_set(s[0], None).unwrap_err().code, "module.off");
    assert_eq!(c.view(s[0]), view);
    c.timeline.place(&[s[1], s[2], s[0]]);
    let reads = c.timeline.reads.get();
    c.hook().unwrap();
    c.refresh();
    assert_eq!(c.timeline.reads.get(), reads);
    assert_eq!(c.snapshot()[..2], frozen);
    // Bật lại công tắc còn lại rồi xét lại: mạch nay là 1, 2, 0.
    c.switch("tl.cal", true);
    c.refresh();
    assert_eq!(c.open(), todo(&[(s[1], "end"), (s[2], "start")]));
    c.timeline.place(&[s[2], s[1], s[0]]);
    c.refresh();
    assert_eq!(c.open(), todo(&[(s[1], "end")]));
}

// Nghiệm thu P-M89: 20
#[test]
fn timeline_off_reads_set_times_only() {
    let c = Case::new(true, false);
    let s = c.scenes(3);
    c.set(s[0], json!(["w", 0]), Some(json!(["w", 3])));
    c.start(s[1], 5);
    c.start(s[2], 9);
    assert_eq!(c.end(s[1]).0, Some(9.));
    c.timeline.place(&[s[0], s[2], s[1]]);
    c.timeline.off.set(true);
    let before = c.snapshot();
    assert_eq!(c.end(s[0]), (Some(3.), Some(EndReason::Set)));
    let view = c.view(s[1]);
    assert_eq!((view.start_world_min, view.end_world_min), (Some(5.), None));
    assert_eq!((view.end_reason, view.next_scene_id), (None, None));
    assert_eq!(
        c.fails(s[1], input(json!(["w", 6]), None)).0,
        "contract.provider_off"
    );
    c.hook().unwrap();
    c.refresh();
    assert_eq!(c.snapshot(), before);
}

thread_local! {
    static STATEMENTS: Cell<usize> = const { Cell::new(0) };
}

// Nghiệm thu P-M89: 21
#[test]
fn large_story_reads_the_order_once() {
    let statements = |timed: usize| {
        let c = Case::new(true, false);
        let s = c.scenes(timed + 100);
        c.run(|t| {
            let mut q = t
                .prepare(
                    "INSERT INTO cal_scene_times(context_id,scene_id,start_mark,start_world_min,updated_utc_ms)
                     VALUES(?1,?2,json_array('w',?3),?3,1)",
                )
                .unwrap();
            for (i, id) in s[..timed].iter().enumerate() {
                q.execute(params![c.context.to_bytes(), id.as_bytes(), i as i64]).unwrap();
            }
        });
        c.refresh();
        assert_eq!(c.open().len(), 101);
        let measure = |action: &dyn Fn(&Transaction)| {
            c.timeline.reads.set(0);
            let n = c.run(|t| {
                STATEMENTS.set(0);
                t.trace_v2(
                    TraceEventCodes::SQLITE_TRACE_STMT,
                    Some(|_| STATEMENTS.set(STATEMENTS.get() + 1)),
                );
                action(t);
                t.trace_v2(TraceEventCodes::empty(), None);
                STATEMENTS.get()
            });
            assert_eq!(c.timeline.reads.get(), 1);
            n
        };
        [
            // Dời giờ của một cảnh ở giữa mà không đổi việc nào.
            measure(&|t| {
                let time = input(json!(["w", 10.5]), None);
                set_scene_time(t, &c.timeline, c.context, s[10], time, 50).unwrap();
            }),
            measure(&|t| {
                let views = scene_times(t, &c.timeline, c.context, &s[..timed.min(500)]).unwrap();
                assert_eq!(views[0].end_world_min, Some(1.));
            }),
            measure(&|t| refresh_scene_time_reviews(t, &c.timeline, c.context, 51).unwrap()),
        ]
    };
    assert_eq!(statements(2900), statements(29));
}

// Nghiệm thu P-M89: 22
#[test]
fn either_switch_allows_world_minutes() {
    for (world, calendar) in [(true, false), (false, true), (true, true)] {
        let c = Case::new(world, true);
        let id = c.run(|t| add(t, c.story, "greg"));
        c.switch("tl.cal", calendar);
        let s = c.scenes(3);
        c.start(s[0], 7);
        assert_eq!(
            c.open(),
            todo(&[(s[0], "end"), (s[1], "start"), (s[2], "start")])
        );
        let second = json!({"nam": 1, "thang": 1, "ngay": 2});
        let at = input(json!(["at", id, second]), None);
        if calendar {
            c.try_set(s[1], at).unwrap();
            assert_eq!(c.view(s[1]).calendar_id, Some(id));
        } else {
            assert_eq!(c.fails(s[1], at).0, "module.off");
        }
    }
}

// Nghiệm thu P-M89: 23
#[test]
fn setting_the_end_keeps_the_saved_start() {
    let c = Case::new(true, true);
    let s = c.scenes(1);
    let calendar = c.run(|t| add(t, c.story, "greg"));
    let mark = json!(["at", calendar, {"nam": 1, "thang": 2, "ngay": 3}]);
    c.set(s[0], mark.clone(), None);
    let old = c.view(s[0]);
    c.run(|t| edit_basic(t, calendar, BasicEdit::SetAnchor(500.), 5).unwrap());
    c.switch("tl.cal", false);
    c.set(s[0], mark, Some(json!(["w", 99_999])));
    let new = c.view(s[0]);
    assert_eq!(
        (&new.start_mark, new.start_world_min, new.calendar_id),
        (&old.start_mark, old.start_world_min, Some(calendar))
    );
    assert_eq!(new.end_world_min, Some(99_999.));
}

// Nghiệm thu P-M89: 23, chiều ngược lại (Bất biến 11 áp cho cả giờ cuối)
#[test]
fn setting_the_start_keeps_the_saved_end() {
    let c = Case::new(true, true);
    let s = c.scenes(1);
    let calendar = c.run(|t| add(t, c.story, "greg"));
    let mark = json!(["at", calendar, {"nam": 1, "thang": 2, "ngay": 3}]);
    c.set(s[0], json!(["w", 1]), Some(mark.clone()));
    let old = c.view(s[0]);
    c.run(|t| {
        edit_basic(t, calendar, BasicEdit::SetAnchor(500.), 5).unwrap();
        let moved = to_world_min(&load_calendar(t, calendar).unwrap(), &pos(1, 2, 3)).unwrap();
        assert_ne!(
            Some(moved),
            old.end_world_min,
            "the edit must move this date"
        );
    });
    c.switch("tl.cal", false);
    c.set(s[0], json!(["w", 2]), Some(mark));
    let new = c.view(s[0]);
    assert_eq!(new.start_world_min, Some(2.));
    assert_eq!(
        (&new.end_mark, new.end_world_min, new.end_reason),
        (&old.end_mark, old.end_world_min, Some(EndReason::Set))
    );
}

/// Xem trước giờ cuối bằng chính đầu đang lưu trùng kết quả đọc (Quyết định TL trên #1031).
#[test]
fn preview_matches_the_saved_view() {
    let c = Case::new(true, false);
    let s = c.scenes(7);
    let units = [
        Placed(s[0]),
        Placed(s[1]),
        Placed(s[2]),
        Placed(s[3]),
        Chapter,
        Placed(s[4]),
    ];
    c.timeline.units.replace(units.into());
    c.timeline
        .units
        .borrow_mut()
        .extend([Placed(s[5]), Planned(s[6])]);
    c.threshold(100.);
    // Suy được, sớm hơn, quá xa, cảnh kế chưa có giờ, không có cảnh kế, chưa có bản văn.
    for (i, minute) in [(0, 5), (1, 9), (2, 3), (3, 500), (5, 510), (6, 1)] {
        c.start(s[i], minute);
    }
    let preview = |scene, start| {
        c.vault().write(DbFile::Workspace, |t| {
            preview_scene_end(t, &c.timeline, c.context, scene, start, None)
        })
    };
    let mut reasons = vec![];
    let before = c.snapshot();
    for i in [0, 1, 2, 3, 5, 6] {
        let view = c.view(s[i]);
        let ahead = preview(s[i], view.start_world_min.unwrap()).unwrap();
        assert_eq!(
            (
                ahead.end_world_min,
                ahead.next_scene_id,
                Some(ahead.end_reason)
            ),
            (view.end_world_min, view.next_scene_id, view.end_reason)
        );
        reasons.push(ahead.end_reason);
    }
    use EndReason::*;
    assert_eq!(
        reasons,
        [
            Inferred,
            NextEarlier,
            NextTooFar,
            NextMissing,
            NoNext,
            NotWritten
        ]
    );
    // Giờ đang lưu của chính cảnh không tham gia; cảnh kế vẫn đọc giờ đã lưu.
    c.set(s[0], json!(["w", 5]), Some(json!(["w", 6])));
    let ahead = preview(s[0], 9.).unwrap();
    assert_eq!(
        (ahead.end_world_min, ahead.end_reason),
        (Some(9.), Inferred)
    );
    assert_eq!(preview(s[0], 9.5).unwrap().end_reason, NextEarlier);
    let planned = preview(s[6], 0.).unwrap();
    assert_eq!((planned.end_world_min, planned.next_scene_id), (None, None));
    assert_eq!(c.snapshot()[1], before[1]);

    for minute in [f64::NAN, f64::INFINITY, 1e300] {
        let e = preview(s[0], minute).unwrap_err();
        assert_eq!(e.fields.unwrap()[0].field, "start_world_min");
    }
    c.timeline.off.set(true);
    assert_eq!(preview(s[0], 1.).unwrap_err().code, "contract.provider_off");
    c.timeline.off.set(false);
    c.switch("tl.world", false);
    assert_eq!(preview(s[0], 1.).unwrap_err().code, "module.off");
}

/// Lô đọc: 1 đến 500 ID, giữ thứ tự hỏi, cảnh chưa có giờ vẫn có hàng.
#[test]
fn reads_in_the_asked_order() {
    let c = Case::new(true, false);
    let s = c.scenes(3);
    c.start(s[2], 3);
    c.run(|t| {
        let read = |ids: &[Uuid]| scene_times(t, &c.timeline, c.context, ids);
        for ids in [vec![], vec![s[0]; 501]] {
            let e = read(&ids).unwrap_err();
            assert_eq!(e.fields.unwrap()[0].field, "scene_ids");
        }
        let views = read(&[s[2], s[0], s[2]]).unwrap();
        let ids: Vec<_> = views.iter().map(|v| v.scene_id).collect();
        assert_eq!(ids, [s[2], s[0], s[2]]);
        let empty = &views[1];
        assert_eq!((empty.start_world_min, &empty.start_mark), (None, &None));
        assert_eq!((empty.end_reason, empty.next_scene_id), (None, Some(s[1])));
    });
}

/// Bất biến 8: chưa có giờ nào thì điểm nối không đọc mạch kể.
#[test]
fn hook_is_free_without_times() {
    let c = Case::new(true, true);
    c.scenes(2);
    c.hook().unwrap();
    assert_eq!(c.timeline.reads.get(), 0);
}

// Nghiệm thu P-A84: ca 7. Đọc giờ bằng giao dịch chỉ đọc, không mượn đường ghi.
#[test]
fn scene_times_are_read_in_a_read_transaction() {
    let c = Case::new(true, false);
    let scenes = c.scenes(2);
    let before = c.snapshot();
    c.vault()
        .read_transaction(DbFile::Workspace, |t| {
            let times = scene_times(t, &c.timeline, c.context, &scenes)?;
            assert_eq!(times.len(), 2);
            assert!(t.execute("DELETE FROM cal_scene_times", []).is_err());
            Ok(())
        })
        .unwrap();
    assert_eq!(c.snapshot(), before);
}
