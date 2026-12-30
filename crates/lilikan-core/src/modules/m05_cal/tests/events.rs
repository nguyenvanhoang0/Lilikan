//! Nghiệm thu P-M90 trên kho thật, cổng đọc Timeline giả.
use super::*;
use crate::{
    contracts::timeline::v1::*,
    foundation::n1_vault::archive::{self, ArchiveOperation},
};
use EventOrder::{After, Before, Same};
mod commands;
mod graph;
mod order;
mod package;
mod time;

/// Cổng giả: cảnh của ngữ cảnh là `scenes`, mọi ID khác nằm ở `missing`.
#[derive(Default)]
struct Line {
    scenes: Vec<Uuid>,
    cut: Option<Uuid>,
    off: bool,
}
impl TimelineProvider<Transaction<'_>> for Line {
    fn narrative_units(
        &self,
        _: &Transaction,
        _: NarrativeUnitsRequest,
    ) -> Result<Vec<NarrativeUnit>> {
        Ok(vec![])
    }
    fn presence(&self, _: &Transaction, _: PresenceRequest) -> Result<Vec<Presence>> {
        unreachable!()
    }
    fn scene_get(&self, _: &Transaction, r: SceneGetRequest) -> Result<SceneGetResult> {
        if self.off {
            return Err(AppError::new("contract.provider_off"));
        }
        let (found, missing) = r.ids.into_iter().partition(|id| self.scenes.contains(id));
        let found: Vec<Uuid> = found;
        Ok(SceneGetResult {
            scenes: found
                .into_iter()
                .map(|id| Scene {
                    id,
                    title: "4.1".into(),
                    summary: None,
                    planning: if self.cut == Some(id) {
                        ScenePlanning::Cut
                    } else {
                        ScenePlanning::Written
                    },
                    type_code: None,
                    lane_id: None,
                })
                .collect(),
            missing,
        })
    }
}

struct Case {
    vault: Option<Vault>,
    dir: TempDir,
    story: StoryId,
    context: ContextId,
    line: Line,
}
impl Case {
    fn new() -> Self {
        let dir = TempDir::new();
        let vault = Vault::open(&dir.0).unwrap();
        let mut case = Self {
            vault: Some(vault),
            dir,
            story: StoryId(Uuid::nil()),
            context: ContextId::from_bytes([0; 16]),
            line: Line::default(),
        };
        case.story = case.other_story();
        case.context = case.main(case.story);
        case.feature("tl.world", true);
        case.feature("tl.cal", true);
        case
    }
    fn vault(&self) -> &Vault {
        self.vault.as_ref().unwrap()
    }
    fn reopen(&mut self) {
        drop(self.vault.take());
        self.vault = Some(Vault::open(&self.dir.0).unwrap());
    }
    fn other_story(&self) -> StoryId {
        lib_story_create(self.vault(), LibStoryCreateReq { op_id: OpId::new() }, 1)
            .unwrap()
            .story_id
    }
    fn main(&self, story: StoryId) -> ContextId {
        self.write(|t| {
            Ok(t.query_row(
                "SELECT context_id FROM contexts WHERE scope_id=? AND context_kind='main'",
                [story.to_bytes()],
                |r| r.get(0).map(ContextId::from_bytes),
            )?)
        })
        .unwrap()
    }
    fn feature(&self, key: &str, on: bool) {
        cfg_module_set(
            self.vault(),
            CfgModuleSetReq {
                op_id: OpId::new(),
                target: ScopeTarget::Story(self.story),
                change: ModuleChange::Feature {
                    feature_key: key.into(),
                    enabled: on.into(),
                },
            },
            2,
        )
        .unwrap();
    }
    fn write<T>(&self, f: impl FnOnce(&Transaction) -> Result<T>) -> Result<T> {
        self.vault().write(DbFile::Workspace, f)
    }
    fn event(&self, title: &str) -> Uuid {
        self.write(|t| create_event(t, OpId::new(), self.context, title, None, 5))
            .unwrap()
    }
    fn events<const N: usize>(&self, titles: [&str; N]) -> [Uuid; N] {
        titles.map(|title| self.event(title))
    }
    fn time(&self, id: Uuid, time: Option<EventTime>) -> Result<Option<EventTime>> {
        self.write(|t| set_event_time(t, self.context, id, time, 6))
    }
    fn at(&self, id: Uuid, start: f64, end: Option<f64>) {
        self.time(id, Some(span(start, end))).unwrap();
    }
    fn order(&self, a: Uuid, order: impl Into<Option<EventOrder>>, b: Uuid) -> Result<()> {
        self.write(|t| set_event_order(t, self.context, a, b, order.into(), 7))
    }
    fn archive(&self, id: Uuid) {
        self.write(|t| archive_event(t, self.context, id, OpId::new(), 8))
            .unwrap()
    }
    fn restore(&self, id: Uuid) -> Result<()> {
        self.write(|t| restore_event(t, self.context, id, OpId::new(), 9))
    }
    fn link(&self, id: Uuid, scene: Uuid) -> Result<()> {
        self.write(|t| link_event_scene(t, &self.line, self.context, id, scene))
    }
    fn scene(&mut self) -> Uuid {
        let id = Uuid::new_v4();
        self.write(|t| create_object(t, id, "tl_scene", Some(self.story.0), 4))
            .unwrap();
        self.line.scenes.push(id);
        id
    }
    fn archive_scene(&self, scene: Uuid) {
        let request = ArchiveOperation {
            op_id: OpId::new(),
            root_object_id: scene,
            reason: None,
            now: 8,
        };
        self.write(|t| archive::archive(t, &request, &[])).unwrap()
    }
    fn origins(&self, origins: StoryOrigins) -> Result<()> {
        self.write(|t| set_story_origins(t, &self.line, self.story, origins, 10))
    }
    fn starts_at(&self, minute: f64) {
        self.origins(StoryOrigins {
            narrator: Some(Mark::World(minute)),
            ..Default::default()
        })
        .unwrap()
    }
    fn list(&self) -> EventList {
        self.write(|t| list_events(t, self.context)).unwrap()
    }
    fn one(&self, id: Uuid) -> ListedEvent {
        let list = self.list();
        let mut all = list.timed.into_iter().chain(list.untimed);
        all.find(|e| e.event_id == id).unwrap()
    }
    fn count(&self, table: &str) -> i64 {
        self.write(|t| Ok(count(t, table))).unwrap()
    }
    fn calendar(&self) -> Uuid {
        self.write(|t| Ok(add(t, self.story.0, "greg"))).unwrap()
    }
}
fn span(start: f64, end: Option<f64>) -> EventTime {
    EventTime {
        start: Mark::World(start),
        end: end.map(Mark::World),
    }
}
/// Năm, tháng của lịch Gregory, bậc thiếu lấy giá trị đầu.
fn month(calendar_id: Uuid, year: i128, month: i128) -> Mark {
    Mark::At {
        calendar_id,
        position: [("nam".into(), year), ("thang".into(), month)].into(),
    }
}
fn code<T: std::fmt::Debug>(result: Result<T>) -> String {
    result.unwrap_err().code.to_string()
}
fn reason<T: std::fmt::Debug>(result: Result<T>) -> (String, String) {
    let e = result.unwrap_err();
    assert_eq!(e.code, "input.invalid");
    let f = e.fields.unwrap().remove(0);
    (f.field, f.reason_key)
}
fn field(name: &str, key: &str) -> (String, String) {
    (name.into(), key.into())
}
/// Các sự kiện của vòng, không kể thứ tự.
fn cycle(result: Result<()>) -> Vec<Uuid> {
    let e = result.unwrap_err();
    assert_eq!(e.code, "input.invalid");
    assert_eq!(e.fields.unwrap()[0].reason_key, "cycle");
    let mut ids: Vec<Uuid> = e
        .detail
        .unwrap()
        .split(", ")
        .map(|id| id.parse().unwrap())
        .collect();
    ids.sort();
    ids
}
fn sorted<const N: usize>(mut ids: [Uuid; N]) -> Vec<Uuid> {
    ids.sort();
    ids.into()
}
const TIME_EVENTS: &str = "core_events WHERE event_kind='cal.time_changed'";

// Nghiệm thu P-M90: 1
#[test]
fn flood_story() {
    let mut c = Case::new();
    let (four, twelve) = (c.scene(), c.scene());
    let calendar = c.calendar();
    let [dyke, father, flood] = c.events(["Vỡ đê", "Cha rời bến", "Lũ về"]);
    c.time(
        dyke,
        Some(EventTime {
            start: month(calendar, 1, 1),
            end: None,
        }),
    )
    .unwrap();
    c.order(father, After, dyke).unwrap();
    c.time(
        flood,
        Some(EventTime {
            start: month(calendar, 12, 9),
            end: None,
        }),
    )
    .unwrap();
    c.reopen();
    c.link(father, four).unwrap();
    c.link(father, twelve).unwrap();
    c.origins(StoryOrigins {
        narrator: Some(month(calendar, 12, 1)),
        ..Default::default()
    })
    .unwrap();
    c.reopen();
    let list = c.list();
    let brief = |events: &[ListedEvent]| -> Vec<_> {
        events
            .iter()
            .map(|e| (e.title.clone(), e.before_story))
            .collect()
    };
    assert_eq!(
        brief(&list.timed),
        [("Vỡ đê".into(), Some(true)), ("Lũ về".into(), Some(false))]
    );
    assert_eq!(brief(&list.untimed), [("Cha rời bến".into(), None)]);
    assert_eq!(list.untimed[0].told_in.len(), 2);
    assert!(list.conflicts.is_empty());
    assert_eq!(c.count("cal_events"), 3);

    c.order(flood, Before, dyke).unwrap();
    c.reopen();
    let list = c.list();
    assert_eq!(list.conflicts.len(), 1);
    assert_eq!(list.conflicts[0].path(), [flood, dyke]);
    assert_eq!(
        cycle(c.order(father, Before, flood)),
        sorted([dyke, father, flood])
    );
    c.reopen();
    assert_eq!(c.count("cal_event_constraints"), 2);
}

// Nghiệm thu P-M90: 2
#[test]
fn create_again() {
    let c = Case::new();
    let op = OpId::new();
    let create = |title: &str, summary: Option<&str>| {
        c.write(|t| create_event(t, op, c.context, title, summary, 5))
    };
    assert_eq!(create("Vỡ đê", Some("Đêm rằm")).unwrap(), op.0);
    assert_eq!(create("Vỡ đê", Some("Đêm rằm")).unwrap(), op.0);
    assert_eq!(code(create("Lũ về", Some("Đêm rằm"))), "conflict.state");
    assert_eq!(code(create("Vỡ đê", None)), "conflict.state");
    assert_eq!(c.count("cal_events"), 1);
    assert_eq!(c.count("objects WHERE kind='cal_event'"), 1);
    // ID đã thuộc đối tượng khác hoặc Truyện khác.
    let other = c.other_story();
    let context = c.main(other);
    c.write(|t| {
        t.execute(
            "INSERT INTO feature_overrides(target_kind,target_id,feature_key,enabled,updated_utc_ms)
             SELECT target_kind,?1,feature_key,enabled,updated_utc_ms FROM feature_overrides
             WHERE target_id=?2 AND feature_key='tl.world'",
            params![other.to_bytes(), c.story.to_bytes()],
        )?;
        Ok(())
    })
    .unwrap();
    assert_eq!(
        code(c.write(|t| create_event(t, op, context, "Vỡ đê", Some("Đêm rằm"), 5))),
        "conflict.state"
    );
    assert_eq!(
        code(c.write(|t| create_event(t, OpId(c.story.0), c.context, "Vỡ đê", None, 5))),
        "conflict.state"
    );
}

// Nghiệm thu P-M90: 3
#[test]
fn titles() {
    let c = Case::new();
    let create = |title: &str, summary| {
        c.write(|t| create_event(t, OpId::new(), c.context, title, summary, 5))
    };
    let id = c.event("Vỡ đê");
    for title in ["", "  ", "a\nb", &"ệ".repeat(201)] {
        assert_eq!(reason(create(title, None)), field("title", "invalid"));
        assert_eq!(
            reason(c.write(|t| update_event(t, c.context, id, title, None))),
            field("title", "invalid")
        );
    }
    assert_eq!(c.count("objects WHERE kind='cal_event'"), 1);
    create(&"ệ".repeat(200), Some("")).unwrap();
    c.write(|t| update_event(t, c.context, id, "Đê vỡ", Some("Đêm rằm")))
        .unwrap();
    let e = c.one(id);
    assert_eq!(
        (e.title.as_str(), e.summary.as_deref()),
        ("Đê vỡ", Some("Đêm rằm"))
    );
    assert_eq!(c.count(TIME_EVENTS), 0);
    let p: toml::Table = toml::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/sqlite/tham_so_mac_dinh.toml"
    )))
    .unwrap();
    assert_eq!(
        p["thu_vien"]["ten_toi_da"]["gia_tri"].as_integer(),
        Some(super::super::events::TITLE_LIMIT as i64)
    );
}

// Nghiệm thu P-M90: 15
#[test]
fn told_twice() {
    let mut c = Case::new();
    let (four, twelve) = (c.scene(), c.scene());
    let id = c.event("Cha rời bến");
    c.at(id, 10., None);
    for scene in [four, twelve, four] {
        c.link(id, scene).unwrap()
    }
    let mut told = c.one(id).told_in;
    told.sort();
    assert_eq!(told, sorted([four, twelve]));
    assert_eq!(c.count("cal_tellings"), 2);
    c.write(|t| unlink_event_scene(t, c.context, id, four))
        .unwrap();
    assert_eq!(c.one(id).told_in, [twelve]);
    // Kể và gỡ không đổi giờ, không phát sự kiện giờ.
    assert_eq!(c.one(id).start_world_min, Some(10.));
    assert_eq!(c.count(TIME_EVENTS), 1);
    // Cảnh vào Lưu trữ thì không hiện, liên kết vẫn còn và vẫn gỡ được.
    c.archive_scene(twelve);
    assert!(c.one(id).told_in.is_empty());
    assert_eq!(c.count("cal_tellings"), 1);
    c.write(|t| unlink_event_scene(t, c.context, id, twelve))
        .unwrap();
    assert_eq!(c.count("cal_tellings"), 0);
}

// Nghiệm thu P-M90: 16
#[test]
fn wrong_scenes() {
    let mut c = Case::new();
    let id = c.event("Cha rời bến");
    let [elsewhere, deleted, archived, cut] = [(); 4].map(|()| c.scene());
    c.line.scenes.retain(|s| *s != elsewhere);
    c.line.cut = Some(cut);
    c.archive_scene(archived);
    c.write(|t| {
        t.execute(
            "UPDATE objects SET lifecycle='purged_stub' WHERE object_id=?",
            [deleted.as_bytes()],
        )?;
        Ok(())
    })
    .unwrap();
    let foreign = Uuid::new_v4();
    let other = c.other_story();
    c.write(|t| create_object(t, foreign, "tl_scene", Some(other.0), 4))
        .unwrap();
    for scene in [elsewhere, deleted, foreign, Uuid::new_v4(), id] {
        assert_eq!(code(c.link(id, scene)), "notfound.object");
    }
    assert_eq!(code(c.link(id, archived)), "notfound.archived");
    assert_eq!(reason(c.link(id, cut)), field("scene_id", "invalid"));
    assert_eq!(code(c.link(Uuid::new_v4(), cut)), "notfound.object");
    let good = c.scene();
    c.line.off = true;
    assert_eq!(code(c.link(id, good)), "contract.provider_off");
    assert_eq!(c.count("cal_tellings"), 0);
}

// Nghiệm thu P-M90: 17
#[test]
fn archive_and_restore() {
    let mut c = Case::new();
    let scene = c.scene();
    let [a, b, x] = c.events(["A", "B", "X"]);
    c.at(x, 5., Some(9.));
    c.link(x, scene).unwrap();
    c.order(a, Before, x).unwrap();
    c.order(x, Before, b).unwrap();
    let before = c.one(x);
    let op = OpId::new();
    for _ in 0..2 {
        c.write(|t| archive_event(t, c.context, x, op, 8)).unwrap();
    }
    c.reopen();
    let list = c.list();
    assert!(list.timed.is_empty());
    assert_eq!(list.untimed.len(), 2);
    assert!(list.untimed.iter().all(|e| e.relations.is_empty()));
    // Sự kiện ở Lưu trữ không nhận lượt sửa nào.
    assert_eq!(code(c.time(x, None)), "notfound.archived");
    assert_eq!(code(c.order(a, Same, x)), "notfound.archived");
    assert_eq!(code(c.link(x, scene)), "notfound.archived");
    assert_eq!(
        code(c.write(|t| update_event(t, c.context, x, "X", None))),
        "notfound.archived"
    );
    c.restore(x).unwrap();
    assert_eq!(c.one(x), before);

    // Quan hệ thêm trong lúc X ở Lưu trữ làm khôi phục khép vòng.
    c.archive(x);
    c.order(b, Before, a).unwrap();
    assert_eq!(cycle(c.restore(x)), sorted([a, b, x]));
    assert_eq!(code(c.time(x, None)), "notfound.archived");
    c.order(b, None, a).unwrap();
    c.restore(x).unwrap();
    assert_eq!(c.one(x), before);
}

// Nghiệm thu P-M90: 20
#[test]
fn feature_off() {
    let mut c = Case::new();
    let scene = c.scene();
    let calendar = c.calendar();
    let [a, b] = c.events(["A", "B"]);
    c.at(a, 5., None);
    c.order(a, Before, b).unwrap();
    c.link(a, scene).unwrap();
    c.starts_at(9.);
    let before = format!("{:?}", c.list());
    c.feature("tl.world", false);
    let ctx = c.context;
    let writes = [
        c.write(|t| create_event(t, OpId::new(), ctx, "C", None, 5))
            .map(|_| ()),
        c.write(|t| update_event(t, ctx, a, "C", None)),
        c.write(|t| archive_event(t, ctx, a, OpId::new(), 5)),
        c.restore(a),
        c.time(a, None).map(|_| ()),
        c.order(a, None, b),
        c.link(b, scene),
        c.write(|t| unlink_event_scene(t, ctx, a, scene)),
        c.origins(StoryOrigins::default()),
    ];
    for result in writes {
        let e = result.unwrap_err();
        assert_eq!(e.code, "module.off");
        assert_eq!(e.detail.as_deref(), Some("tl.world"));
    }
    assert_eq!(format!("{:?}", c.list()), before);
    // Mốc theo lịch cần thêm `tl.cal`, mốc phút thì không.
    c.feature("tl.world", true);
    c.feature("tl.cal", false);
    let by_calendar = || month(calendar, 1, 1);
    let e = c
        .time(
            b,
            Some(EventTime {
                start: Mark::World(0.),
                end: Some(by_calendar()),
            }),
        )
        .unwrap_err();
    assert_eq!(
        (e.code.as_ref(), e.detail.as_deref()),
        ("module.off", Some("tl.cal"))
    );
    assert_eq!(
        code(c.origins(StoryOrigins {
            world_start: Some(by_calendar()),
            ..Default::default()
        })),
        "module.off"
    );
    c.at(b, 0., None);
}

// Nghiệm thu P-M90: miền hỗ trợ của ngữ cảnh
#[test]
fn contexts() {
    let c = Case::new();
    let id = c.event("A");
    let other = c.main(c.other_story());
    let (library, branch) = c
        .write(|t| {
            let library = t.query_row(
                "SELECT context_id FROM contexts WHERE context_kind='library'",
                [],
                |r| r.get(0).map(ContextId::from_bytes),
            )?;
            let branch = Uuid::new_v4();
            create_object(t, branch, "context", Some(c.story.0), 4)?;
            t.execute(
                "INSERT INTO contexts(context_id,scope_id,parent_context_id,context_kind,created_utc_ms)
                 VALUES(?,?,?,'branch',4)",
                params![branch.as_bytes(), c.story.to_bytes(), c.context.to_bytes()],
            )?;
            Ok((library, ContextId::from_bytes(*branch.as_bytes())))
        })
        .unwrap();
    let create = |ctx| c.write(|t| create_event(t, OpId::new(), ctx, "B", None, 5));
    assert_eq!(
        reason(create(library)),
        field("scope_id", "scope_not_story")
    );
    assert_eq!(reason(create(branch)), field("context_id", "invalid"));
    assert_eq!(
        code(create(ContextId::from_bytes([7; 16]))),
        "notfound.object"
    );
    assert_eq!(
        code(c.write(|t| list_events(t, ContextId::from_bytes([7; 16])))),
        "notfound.object"
    );
    // Sự kiện của Truyện này không thấy được từ Truyện khác.
    assert!(
        c.write(|t| list_events(t, other))
            .unwrap()
            .untimed
            .is_empty()
    );
    assert_eq!(c.one(id).title, "A");
}
