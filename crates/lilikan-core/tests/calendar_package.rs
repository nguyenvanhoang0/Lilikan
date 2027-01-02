//! Nghiệm thu P-M99: gói mang lịch, giờ của cảnh, sự kiện và mốc gốc, với Timeline và N1 thật.
#![cfg(test)]

#[path = "common/template.rs"]
mod template;

use lilikan_core::{
    common::{error::AppError, id::*},
    contracts::calendar::v1::{CalendarProvider, FormatRequest, SceneTimesRequest},
    foundation::{
        n1_vault::{
            import::*,
            package::*,
            rebuild::*,
            storage::{DbFile, Vault},
        },
        n2_library::*,
        n6_framework::configuration::*,
    },
    modules::{
        m04_tl::{
            SceneFields, ScenePosition, TimelineCodec, TimelineKey, TimelineReadProvider,
            create_scene, create_timeline,
        },
        m05_cal::{commands::*, *},
    },
};
use rusqlite::{Transaction, params, types::Value as Cell};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};
use uuid::Uuid;

#[path = "calendar_package/large.rs"]
mod large;
#[path = "calendar_package/orders.rs"]
mod orders;

const LICH: CalendarReader<TimelineReadProvider> = CalendarReader {
    timeline: &TimelineReadProvider,
};
type Rows = BTreeMap<String, Vec<Vec<Cell>>>;
use ImportDecision::{Copy, KeepLocal as Keep, TakeIncoming as Take};

struct Dir(PathBuf);
impl Dir {
    fn new() -> Self {
        let path = std::env::temp_dir().join(Uuid::new_v4().to_string());
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

struct Place(PathBuf, Uuid);
impl RestoreRegistry for Place {
    fn lookup(&self, _: &RestoreIdentity) -> Result<Option<RestoreRegistration>, AppError> {
        Ok(None)
    }
    fn reserve(&self, _: &RestoreIdentity) -> Result<RestoreRegistration, AppError> {
        Ok(RestoreRegistration::Reserved(self.1))
    }
    fn publish(&self, w: VerifiedWorkspace<'_>) -> Result<(), AppError> {
        Ok(fs::rename(w.directory(), &self.0)?)
    }
}

fn readers() -> RestoreCodecRegistry<'static> {
    let mut codecs = RestoreCodecRegistry::default();
    codecs.register(&TimelineCodec).unwrap();
    codecs.register(&CalendarPackageCodec).unwrap();
    codecs
}

fn writers() -> CodecRegistry<'static> {
    let mut codecs = CodecRegistry::default();
    codecs.register(&TimelineCodec).unwrap();
    codecs.register(&CalendarPackageCodec).unwrap();
    codecs
}

/// Một máy: kho, thư mục riêng và Truyện đang xét.
struct Machine {
    v: Vault,
    dir: Dir,
    story: StoryId,
    ctx: ContextId,
}

impl Machine {
    fn empty() -> Self {
        let dir = Dir::new();
        template::seed(&dir.0.join("vault"));
        let v = Vault::open(dir.0.join("vault")).unwrap();
        v.write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT OR IGNORE INTO vault_info(singleton,vault_id,format_version,created_utc_ms,
                 created_app_version) SELECT 1,?1,user_version,1,?2 FROM pragma_user_version",
                params![Uuid::new_v4().as_bytes(), env!("CARGO_PKG_VERSION")],
            )?;
            Ok(())
        })
        .unwrap();
        Self {
            v,
            dir,
            story: StoryId(Uuid::nil()),
            ctx: ContextId::from_bytes([0; 16]),
        }
    }
    fn new() -> (Self, TimelineKey) {
        let mut m = Self::empty();
        m.story = lib_story_create(&m.v, LibStoryCreateReq { op_id: OpId::new() }, 1)
            .unwrap()
            .story_id;
        m.ctx = lib_story_get(&m.v, LibStoryGetReq { story_id: m.story })
            .unwrap()
            .context_id;
        m.switches(true);
        let key = create_timeline(&m.v, m.ctx, OpId::new(), "Mạch")
            .unwrap()
            .key;
        (m, key)
    }
    fn switches(&self, on: bool) {
        for key in ["tl.world", "tl.cal"] {
            let change = ModuleChange::Feature {
                feature_key: key.into(),
                enabled: on.into(),
            };
            let target = ScopeTarget::Story(self.story);
            let op_id = OpId::new();
            let req = CfgModuleSetReq {
                op_id,
                target,
                change,
            };
            cfg_module_set(&self.v, req, 1).unwrap();
        }
    }
    fn try_run<T>(
        &self,
        f: impl FnOnce(&Transaction) -> Result<T, AppError>,
    ) -> Result<T, AppError> {
        self.v.write(DbFile::Workspace, f)
    }
    fn run<T>(&self, f: impl FnOnce(&Transaction) -> Result<T, AppError>) -> T {
        self.try_run(f).unwrap()
    }
    fn exec(&self, sql: &str) {
        self.run(|tx| {
            tx.pragma_update(None, "defer_foreign_keys", true)?;
            Ok(tx.execute_batch(sql)?)
        })
    }
    fn count(&self, sql: &str) -> i64 {
        self.run(|tx| Ok(tx.query_row(sql, [], |r| r.get(0))?))
    }
    fn scene(&self, key: TimelineKey, title: &str) -> Uuid {
        let fields = SceneFields {
            title,
            summary: None,
            type_code: None,
        };
        let last = ScenePosition {
            volume_id: None,
            before_scene_id: None,
        };
        create_scene(&self.v, key, OpId::new(), fields, last, 1).unwrap()
    }
    fn at(&self, scene: Uuid, mark: Value) {
        self.time(scene, mark, None)
    }
    fn time(&self, scene: Uuid, start: Value, end: Option<Value>) {
        self.run(|tx| {
            let input = SceneTimeInput {
                start: Some(MarkJson(start)),
                end: end.map(MarkJson),
                ..Default::default()
            };
            set_scene_time(tx, &TimelineReadProvider, self.ctx, scene, Some(input), 5)
        });
    }
    fn calendar(&self, code: &str, anchor: f64) -> Uuid {
        self.run(|tx| create_calendar(tx, OpId::new(), self.story.0, code, "Lịch", anchor, 3))
    }
    fn event(&self, title: &str) -> Uuid {
        self.run(|tx| create_event(tx, OpId::new(), self.ctx, title, Some("tóm tắt"), 4))
    }
    fn event_at(&self, event: Uuid, start: f64, end: Option<f64>) {
        let time = EventTime {
            start: Mark::World(start),
            start_length_min: None,
            end: end.map(Mark::World),
            end_length_min: None,
        };
        self.run(|tx| set_event_time(tx, self.ctx, event, Some(time), 6));
    }
    fn remove(&self, calendar: Uuid) {
        self.run(|tx| {
            let seen = preview_calendar_removal(tx, calendar)?.seen;
            remove_calendar(tx, OpId::new(), calendar, &seen, 8)
        })
    }
    fn restore_calendar(&self, calendar: Uuid) {
        self.run(|tx| restore_calendar(tx, OpId::new(), calendar, 9))
    }

    fn try_pack(&self) -> Result<PathBuf, AppError> {
        capture_package(
            &self.v,
            &CaptureRequest {
                destination: &self.dir.0,
                job_id: Uuid::new_v4(),
                scope: PackageScope::Story(self.story.0),
                history: HistoryPolicy::Full,
                policy_version: 1,
                config_version: 1,
            },
            &writers(),
            || false,
        )
        .map(|p| p.directory)
    }
    fn pack(&self) -> PathBuf {
        self.try_pack().unwrap()
    }
    fn try_import(&self, p: &Path, d: &[(Uuid, ImportDecision)]) -> Result<Uuid, AppError> {
        let codecs = readers();
        let job = Uuid::new_v4();
        let staged = stage_import_package(&self.v, p, job, &codecs)?;
        let request = ImportRequest {
            decisions: d.iter().copied().collect(),
            allow_partial: false,
        };
        vault_import(&self.v, staged, &codecs, &request).map(|_| job)
    }
    fn import(&self, p: &Path, d: &[(Uuid, ImportDecision)]) -> Uuid {
        self.try_import(p, d).unwrap()
    }
    /// Máy thứ hai nhận nguyên Truyện của máy này.
    fn twin(&self) -> Self {
        let other = Self::empty();
        other.import(&self.pack(), &[]);
        Self {
            story: self.story,
            ctx: self.ctx,
            ..other
        }
    }
    /// Phục hồi gói vào một kho trống.
    fn restored(&self, p: &Path) -> Self {
        let dir = Dir::new();
        let folder = dir.0.join("target");
        fs::create_dir(&folder).unwrap();
        let place = Place(folder.join("workspace"), Uuid::new_v4());
        vault_backup_restore(
            &RestoreVaultRequest {
                job_id: Uuid::new_v4(),
                package_directory: p,
                vault_folder: &folder,
                staging_root: &dir.0.join("staging"),
            },
            &readers(),
            &place,
        )
        .unwrap();
        Self {
            v: Vault::open(&place.0).unwrap(),
            dir,
            story: self.story,
            ctx: self.ctx,
        }
    }
    /// Mọi cột của mọi bảng `cal_*`.
    fn rows(&self) -> Rows {
        self.run(|tx| {
            let mut names = tx.prepare(
                "SELECT name FROM sqlite_schema WHERE type='table' AND name GLOB 'cal_*'",
            )?;
            let names: Vec<String> = names
                .query_map([], |r| r.get(0))?
                .collect::<Result<_, _>>()?;
            let mut out = Rows::new();
            for name in names {
                let mut q = tx.prepare(&format!("SELECT * FROM {name}"))?;
                let n = q.column_count();
                let mut rows: Vec<Vec<Cell>> = q
                    .query_map([], |r| (0..n).map(|i| r.get(i)).collect())?
                    .collect::<Result<_, _>>()?;
                rows.sort_by_key(|r| format!("{r:?}"));
                out.insert(name, rows);
            }
            Ok(out)
        })
    }
    fn main_line(&self) -> Vec<Uuid> {
        self.run(|tx| {
            Ok(tx
                .prepare("SELECT line_id FROM cal_world_lines WHERE context_id=?")?
                .query_map([self.ctx.to_bytes()], |r| r.get(0).map(Uuid::from_bytes))?
                .collect::<Result<_, _>>()?)
        })
    }
    fn minutes(&self, scene: Uuid) -> Option<f64> {
        self.run(|tx| {
            Ok(tx.query_row(
                "SELECT max(start_world_min) FROM cal_scene_times WHERE scene_id=?",
                [scene.as_bytes()],
                |r| r.get(0),
            )?)
        })
    }
    fn hidden(&self, scene: Uuid) -> bool {
        self.run(|tx| {
            Ok(tx.query_row(
                "SELECT calendar_link_hidden FROM cal_scene_times WHERE scene_id=?",
                [scene.as_bytes()],
                |r| r.get(0),
            )?)
        })
    }
    /// Kết quả biên nhận theo loại bản ghi và kết quả.
    fn receipts(&self, job: Uuid, kind: &str) -> Vec<String> {
        self.run(|tx| {
            Ok(tx
                .prepare("SELECT result FROM op_item_results WHERE job_id=? AND target_kind=?")?
                .query_map(params![job.as_bytes(), kind], |r| r.get(0))?
                .collect::<Result<_, _>>()?)
        })
    }
}

fn payload(p: &Path) -> BTreeMap<String, Vec<u8>> {
    fs::read_dir(p.join("records/modules/m05_cal"))
        .unwrap()
        .map(|f| {
            let f = f.unwrap();
            let name = f.file_name().into_string().unwrap();
            (name, fs::read(f.path()).unwrap())
        })
        .collect()
}

/// Truyện ở Mục tiêu: lịch Âm dương đã chỉnh, bảy cảnh có giờ, ba sự kiện, mốc gốc.
struct Sample {
    m: Machine,
    key: TimelineKey,
    calendar: Uuid,
    scenes: Vec<Uuid>,
    events: Vec<Uuid>,
}

fn sample() -> Sample {
    let (m, key) = Machine::new();
    let calendar = m.calendar("amduong", 1000.25);
    m.run(|tx| edit_basic(tx, calendar, BasicEdit::Rename("Lịch triều Lý"), 4));
    let scenes: Vec<_> = (0..7).map(|i| m.scene(key, &format!("C{i}"))).collect();
    for (i, scene) in scenes.iter().enumerate() {
        let at = json!(["at", calendar, {"nam": 3 + i, "thang": 2, "ngay": 5}]);
        let end = (i == 0).then(|| json!(["w", 9_999_999.1]));
        m.time(*scene, at, end);
    }
    let events: Vec<_> = ["Trận Đông", "Lễ đăng cơ", "Ra biển"]
        .map(|t| m.event(t))
        .into();
    m.event_at(events[0], 0.1 + 0.2, Some(77.));
    m.event_at(events[1], 500., None);
    m.run(|tx| {
        for (left, right, order) in [(0, 1, EventOrder::Before), (1, 2, EventOrder::Same)] {
            set_event_order(tx, m.ctx, events[left], events[right], Some(order), 6)?;
        }
        link_event_scene(tx, &TimelineReadProvider, m.ctx, events[0], scenes[0])?;
        link_event_scene(tx, &TimelineReadProvider, m.ctx, events[0], scenes[1])?;
        let origins = StoryOrigins {
            world_start: Some(Mark::World(-12.7)),
            narrator: Some(Mark::World(400.)),
            gap_threshold_min: Some(1440.5),
            ..Default::default()
        };
        set_story_origins(tx, &TimelineReadProvider, m.story, origins, 7)
    });
    Sample {
        m,
        key,
        calendar,
        scenes,
        events,
    }
}

// Ca 1, 2, 7, 10: phục hồi vào kho trống rồi chụp lại, so từng byte và từng cột.
#[test]
fn restores_every_column() {
    let s = sample();
    // Lịch đổi sau khi nhập giờ: mốc `at` nay quy ra phút khác, cả hai vẫn giữ như đã lưu.
    let written = s.m.minutes(s.scenes[2]);
    s.m.run(|tx| edit_basic(tx, s.calendar, BasicEdit::SetAnchor(5000.5), 6));
    assert_eq!(s.m.minutes(s.scenes[2]), written);
    // Sự kiện ở Lưu trữ đi theo cùng quan hệ thứ tự của nó.
    s.m.run(|tx| archive_event(tx, s.m.ctx, s.events[2], OpId::new(), 9));
    s.m.switches(false);
    let source = s.m.rows();
    for (table, n) in [
        ("cal_scene_times", 7),
        ("cal_events", 3),
        ("cal_event_constraints", 2),
        ("cal_tellings", 2),
        ("cal_world_points", 3),
        ("cal_story_origins", 1),
        ("cal_world_lines", 1),
    ] {
        assert_eq!(source[table].len(), n, "{table}");
    }
    let package = s.m.pack();
    let other = s.m.restored(&package);
    assert_eq!(other.rows(), source);
    assert_eq!(payload(&other.pack()), payload(&package));
    // Nhập vào kho trống cho cùng kết quả như phục hồi.
    assert_eq!(s.m.twin().rows(), source);

    // Đi qua hơn ba năm Âm dương nên có tháng nhuận; nhãn lấy từ `lich.v1`.
    s.m.switches(true);
    other.switches(true);
    let label = |m: &Machine| {
        m.run(|tx| {
            (0..40)
                .map(|i| {
                    let request = FormatRequest {
                        calendar_id: s.calendar,
                        world_min: 5000.5 + f64::from(i) * 43_200.,
                        min_level: None,
                        length_min: None,
                        style: None,
                    };
                    LICH.format(tx, request).map(|label| label.text)
                })
                .collect::<Result<Vec<_>, _>>()
        })
    };
    assert!(label(&other).iter().any(|text| text.contains("huận")));
    assert_eq!(label(&other), label(&s.m));
}

// P-G07, ca 9: độ dài của bậc nhỏ nhất đi theo gói; gói cũ không có hai trường thì để trống.
#[test]
fn carries_the_precision_of_scene_times() {
    let s = sample();
    let whole_day = |mark: Value| SceneTimeInput {
        end: Some(MarkJson(mark)),
        start: Some(MarkJson(json!(["at", s.calendar, {"nam": 5}]))),
        end_length_min: Some(1440.),
        ..Default::default()
    };
    s.m.run(|tx| {
        let input = Some(whole_day(json!(["w", 9_000_000])));
        set_scene_time(tx, &TimelineReadProvider, s.m.ctx, s.scenes[1], input, 6)
    });
    let count = |m: &Machine, what: &str| {
        m.count(&format!(
            "SELECT count(*) FROM cal_scene_times WHERE {what}"
        ))
    };
    assert_eq!(count(&s.m, "start_length_min=1440"), 6);
    assert_eq!(count(&s.m, "start_length_min>500000"), 1);
    assert_eq!(count(&s.m, "end_length_min=1440"), 1);
    let package = s.m.pack();
    for other in [s.m.restored(&package), s.m.twin()] {
        assert_eq!(other.rows(), s.m.rows());
        assert_eq!(payload(&other.pack()), payload(&package));
    }

    // Chỉ khác độ dài vẫn là khác giờ, nên phải hỏi tác giả.
    let b = s.m.twin();
    let exact = "UPDATE cal_scene_times SET start_length_min=NULL,end_length_min=NULL";
    b.exec(exact);
    let error = b.try_import(&package, &[]).unwrap_err();
    assert_eq!(error.code, "conflict.state");

    // Hàng không có độ dài được ghi đúng như gói cũ, không có hai trường.
    s.m.exec(exact);
    let old = s.m.pack();
    let text = |bytes: &Vec<u8>| String::from_utf8_lossy(bytes).contains("_length_min");
    assert!(payload(&package).values().any(text));
    assert!(!payload(&old).values().any(text));
    let other = s.m.restored(&old);
    assert_eq!(count(&other, "start_length_min IS NULL"), 7);
    assert_eq!(other.rows(), s.m.rows());
}

// Nghiệm thu P-G84: ca 13. Độ dài và cách nhập của giờ sự kiện, của hai mốc gốc đi đủ bốn đường:
// phục hồi, nhập, lấy bản gói, Sao chép Truyện. Ghi và đọc qua lệnh như màn.
#[test]
fn carries_the_precision_of_events_and_origins() {
    let s = sample();
    let year = |n: i64| json!(["at", s.calendar, {"nam": n}]);
    let request = json!({"op_id": OpId::new(), "context_id": s.m.ctx, "event_id": s.events[1],
        "time": {"start": year(812), "end": ["w", 900_000_000], "end_length_min": 1440}});
    cal_event_time_set(&s.m.v, serde_json::from_value(request).unwrap(), 6).unwrap();
    let request = json!({"op_id": OpId::new(), "story_id": s.m.story, "world_start": year(1),
        "narrator": ["w", 0], "narrator_length_min": 1440, "gap_threshold_min": 60});
    let request = serde_json::from_value(request).unwrap();
    cal_origin_set(&s.m.v, &TimelineReadProvider, request, 7).unwrap();

    let seen = |m: &Machine, event: Uuid| {
        let request = json!({"context_id": m.ctx, "archived": false});
        let list = cal_event_list(&m.v, serde_json::from_value(request).unwrap()).unwrap();
        let list = serde_json::to_value(list).unwrap();
        let mut timed = list["timed"].as_array().unwrap().iter();
        let event = timed.find(|e| e["event_id"] == json!(event)).unwrap();
        [&event["start_length_min"], &event["end_length_min"]].map(Value::as_f64)
    };
    let origins = |m: &Machine| {
        let request = CalOriginGetReq { story_id: m.story };
        serde_json::to_value(cal_origin_get(&m.v, request).unwrap()).unwrap()
    };
    let [start, end] = seen(&s.m, s.events[1]);
    assert!(start.unwrap() > 500_000.);
    assert_eq!(end, Some(1440.));
    assert!(origins(&s.m)["world_start_length_min"].as_f64() > Some(500_000.));
    assert_eq!(origins(&s.m)["narrator_length_min"], json!(1440.));

    let package = s.m.pack();
    for other in [s.m.restored(&package), s.m.twin()] {
        assert_eq!(other.rows(), s.m.rows());
        assert_eq!(payload(&other.pack()), payload(&package));
    }

    // Chỉ khác độ dài vẫn là khác giờ, nên phải hỏi tác giả; lấy bản gói thì đủ lại.
    let exact = "UPDATE cal_world_points SET length_min=NULL,coordinate_kind='world_min';
         UPDATE cal_story_origins SET world_start_length_min=NULL,narrator_length_min=NULL,
           world_start_coordinate_kind=NULL,narrator_coordinate_kind=NULL";
    let b = s.m.twin();
    b.exec(exact);
    let error = b.try_import(&package, &[]).unwrap_err();
    assert_eq!(error.code, "conflict.state");
    b.import(&package, &[(s.m.story.0, Take), (s.events[1], Take)]);
    assert_eq!(seen(&b, s.events[1]), [start, end]);
    assert_eq!(origins(&b), origins(&s.m));

    // Sao chép Truyện: bản mới có cùng độ dài và cách nhập.
    let b = s.m.twin();
    b.import(&package, &[(s.m.story.0, Copy)]);
    for (table, filled, rows) in [
        (
            "cal_world_points",
            "length_min>500000 AND coordinate_kind='calendar'",
            2,
        ),
        (
            "cal_world_points",
            "length_min=1440 AND coordinate_kind='world_min'",
            2,
        ),
        (
            "cal_story_origins",
            "world_start_length_min>500000 AND world_start_coordinate_kind='calendar'
             AND narrator_length_min=1440 AND narrator_coordinate_kind IS NULL",
            2,
        ),
    ] {
        let sql = format!("SELECT count(*) FROM {table} WHERE {filled}");
        assert_eq!(b.count(&sql), rows, "{filled}");
    }

    // Hàng chính xác tới phút được ghi đúng như gói cũ, không có trường nào của phiếu này.
    s.m.exec(exact);
    let old = s.m.pack();
    let has = |package: &Path, name: &str| {
        let files = payload(package);
        let mut files = files.values();
        files.any(|bytes| String::from_utf8_lossy(bytes).contains(name))
    };
    for name in [
        "\"length_min\"",
        "world_start_length_min",
        "coordinate_kind",
    ] {
        assert!(has(&package, name) && !has(&old, name), "{name}");
    }
    let other = s.m.restored(&old);
    assert_eq!(seen(&other, s.events[1]), [None, None]);
    assert_eq!(other.rows(), s.m.rows());
}

// Ca 13: Truyện chưa dùng giờ không có dòng nào, và không được tạo thêm.
#[test]
fn story_without_time_gets_no_line() {
    let (m, key) = Machine::new();
    let scene = m.scene(key, "C1");
    m.event("Chưa có giờ");
    for other in [m.restored(&m.pack()), m.twin()] {
        assert!(other.main_line().is_empty());
        assert_eq!(other.rows(), m.rows());
    }
    // Giờ của cảnh nhập bằng phút không cần lịch, và mã ghi nay không tạo dòng cho nó.
    m.at(scene, json!(["w", 10]));
    assert_eq!(m.restored(&m.pack()).rows(), m.rows());
    assert_eq!(m.twin().main_line().len(), 1);
}

// Ca 3, 12: hai máy tự sinh dòng chính khác nhau và mỗi máy một lịch.
#[test]
fn keeps_one_main_line_and_both_calendars() {
    let (a, key) = Machine::new();
    let scenes = [a.scene(key, "C1"), a.scene(key, "C2")];
    let b = a.twin();
    let theirs = a.calendar("amduong", 0.);
    let ours = b.calendar("greg", 0.);
    b.at(scenes[0], json!(["at", ours, {"nam": 4}]));
    a.at(scenes[1], json!(["at", theirs, {"nam": 6}]));
    let event = a.event("Có giờ");
    a.event_at(event, 20., Some(30.));
    let line = b.main_line();
    assert_ne!(line, a.main_line());

    let decisions = [(scenes[0], Keep), (scenes[1], Take)];
    b.import(&a.pack(), &decisions);
    assert_eq!(b.main_line(), line);
    assert_eq!(b.count("SELECT count(*) FROM cal_calendars"), 2);
    assert_eq!(b.minutes(scenes[1]), a.minutes(scenes[1]));
    let placed = "SELECT count(*) FROM cal_event_placements p JOIN cal_world_points w
                  ON w.line_id=p.line_id AND w.point_id IN (p.start_point_id,p.end_point_id)";
    assert_eq!(b.count(placed), 2);
    assert_eq!(
        b.count("SELECT count(*) FROM cal_scene_times WHERE line_id IS NOT NULL"),
        0
    );
    for (scene, calendar) in [(scenes[0], ours), (scenes[1], theirs)] {
        let shown = b.run(|tx| {
            Ok(tx.query_row(
                "SELECT shown_calendar_id FROM cal_scene_times WHERE scene_id=?",
                [scene.as_bytes()],
                |r| r.get(0).map(Uuid::from_bytes),
            )?)
        });
        assert_eq!(shown, calendar);
    }
    // Sự kiện không ghi dòng vào gói nên nhập lại không bị coi là khác.
    let before = b.rows();
    b.import(&a.pack(), &decisions);
    assert_eq!(b.rows(), before);
}

// Ca 4: thay lịch tại chỗ, giờ của cảnh đang trỏ tới nó giữ nguyên phút.
#[test]
fn takes_calendar_without_moving_scenes() {
    let s = sample();
    let b = s.m.twin();
    s.m.run(|tx| {
        edit_basic(tx, s.calendar, BasicEdit::SetAnchor(9000.), 7)?;
        edit_basic(tx, s.calendar, BasicEdit::Rename("Đã đổi"), 7)
    });
    let package = s.m.pack();
    assert!(b.try_import(&package, &[]).is_err(), "must ask first");
    let mut kept = b.rows();
    b.import(&package, &[(s.calendar, Keep)]);
    assert_eq!(b.rows(), kept);
    b.import(&package, &[(s.calendar, Take)]);
    let taken = b.rows();
    for table in ["cal_calendars", "cal_levels", "cal_namings", "cal_regions"] {
        assert_eq!(taken[table], s.m.rows()[table], "{table}");
        kept.insert(table.into(), taken[table].clone());
    }
    assert_eq!(taken, kept);
}

// Ca 5: bản sao có lịch, dòng, sự kiện và khóa con riêng; mốc `at` trỏ lịch của bản sao.
#[test]
fn copies_whole_story() {
    let s = sample();
    let before = s.m.rows();
    s.m.import(&s.m.pack(), &[(s.m.story.0, Copy)]);
    let after = s.m.rows();
    for (table, rows) in &before {
        assert!(rows.iter().all(|r| after[table].contains(r)), "{table}");
        assert_eq!(after[table].len(), rows.len() * 2, "{table}");
    }
    let id = |sql: &str| {
        s.m.run(|tx| {
            Ok(tx.query_row(sql, [s.calendar.as_bytes()], |r| {
                r.get(0).map(Uuid::from_bytes)
            })?)
        })
    };
    let copy = id("SELECT calendar_id FROM cal_calendars WHERE calendar_id<>?");
    let owners = format!(
        "SELECT count(*) FROM cal_scene_times WHERE shown_calendar_id=x'{}' AND
         json_extract(start_mark,'$[1]')='{copy}'",
        copy.simple()
    );
    assert_eq!(s.m.count(&owners), 7);
    // Mỗi khóa ngoại của bản sao nằm trọn trong ngữ cảnh của bản sao.
    for table in [
        "cal_event_constraints",
        "cal_tellings",
        "cal_event_placements",
    ] {
        let sql = format!("SELECT count(DISTINCT context_id) FROM {table}");
        assert_eq!(s.m.count(&sql), 2, "{table}");
    }
    let split = "SELECT count(*) FROM cal_tellings t JOIN tl_scenes c USING(scene_id)
                 WHERE t.context_id<>c.context_id";
    assert_eq!(s.m.count(split), 0);
    s.m.run(|tx| edit_basic(tx, copy, BasicEdit::Rename("Riêng"), 9));
    let original = format!(
        "SELECT count(*) FROM cal_calendars WHERE name='Lịch triều Lý' AND calendar_id=x'{}'",
        s.calendar.simple()
    );
    assert_eq!(s.m.count(&original), 1);
}

// Chép riêng một sự kiện: hai bản chung ngữ cảnh nên cả điểm cũng phải có ID mới.
#[test]
fn copies_one_event_beside_original() {
    let s = sample();
    let b = s.m.twin();
    s.m.run(|tx| update_event(tx, s.m.ctx, s.events[0], "Đổi tên", None));
    b.import(&s.m.pack(), &[(s.events[0], Copy)]);
    assert_eq!(b.count("SELECT count(*) FROM cal_events"), 4);
    assert_eq!(b.count("SELECT count(*) FROM cal_world_points"), 5);
    assert_eq!(b.count("SELECT count(*) FROM cal_tellings"), 4);
}

// Nghiệm thu P-A89: Phần 2 hàng 1 với lịch. Chép riêng lịch thì cảnh ghi giờ theo lịch đó phải chọn;
// cảnh được chép tiếp lại kéo sự kiện kể ở cảnh. Theo đúng danh sách xem trước thì nhập được.
#[test]
fn preview_names_scenes_and_events_pulled_in_by_a_copied_calendar() {
    let s = sample();
    let b = s.m.twin();
    s.m.run(|tx| edit_basic(tx, s.calendar, BasicEdit::Rename("Đã đổi"), 7));
    let package = s.m.pack();
    let preview = vault_import_preview(&b.v, &package, &writers(), &readers()).unwrap();
    let pulled_by = |id: Uuid| -> Vec<Uuid> {
        let item = preview.pulled_items.iter().find(|item| item.id == id);
        item.unwrap().pulled_by.clone()
    };
    assert_eq!(preview.items.len(), 1);
    assert_eq!(preview.items[0].id, s.calendar);
    assert!(preview.items[0].pulled_by.is_empty());
    for &scene in &s.scenes {
        assert!(pulled_by(scene).contains(&s.calendar));
    }
    let mut tellers = s.scenes[..2].to_vec();
    tellers.sort();
    assert_eq!(pulled_by(s.events[0]), tellers);
    assert!(
        preview
            .pulled_items
            .iter()
            .all(|item| item.id != s.events[1])
    );

    let error = b.try_import(&package, &[(s.calendar, Copy)]).unwrap_err();
    assert_eq!(error.code, "conflict.state");
    let before = b.count("SELECT count(*) FROM tl_scenes");
    let mut choices = vec![(s.calendar, Copy)];
    choices.extend(preview.pulled_items.iter().map(|item| (item.id, Keep)));
    b.import(&package, &choices);
    assert_eq!(b.count("SELECT count(*) FROM cal_calendars"), 2);
    assert_eq!(b.count("SELECT count(*) FROM tl_scenes"), before);
}

// Ca 6: dữ liệu codec chưa mang được thì từ chối và nêu đúng chỗ.
#[test]
fn refuses_unsupported_data() {
    let s = sample();
    let hex = |id: Uuid| format!("x'{}'", id.simple());
    let (story, context) = (hex(s.m.story.0), hex(Uuid::from_bytes(s.m.ctx.to_bytes())));
    let line = hex(s.m.main_line()[0]);
    let event = hex(s.events[0]);
    let cases = [
        (
            "cal_recurring",
            format!(
                "INSERT INTO cal_recurring(recurring_id,story_id,name,recurring_kind)
                 VALUES(randomblob(16),{story},'Giỗ','custom')"
            ),
        ),
        (
            "cal_special_zones",
            format!(
                "INSERT INTO cal_special_zones(zone_id,story_id,zone_label,speed)
                 VALUES(randomblob(16),{story},'Động',2.0)"
            ),
        ),
        (
            "cal_probe",
            "CREATE TABLE cal_probe(x); INSERT INTO cal_probe VALUES(1)".into(),
        ),
        (
            "cal_calendars.borrowed_from_id",
            "UPDATE cal_calendars SET borrowed_from_id=calendar_id".into(),
        ),
        (
            "cal_regions.place_id",
            format!("UPDATE cal_regions SET place_id={event},place_kind='cal_event'"),
        ),
        (
            "cal_world_lines.line_kind",
            format!(
                "INSERT INTO cal_world_lines(context_id,line_id,line_kind)
                 VALUES({context},randomblob(16),'new')"
            ),
        ),
        (
            "cal_scene_times.line_id",
            format!("UPDATE cal_scene_times SET line_id={line}"),
        ),
        (
            "cal_event_placements.placement_code",
            "UPDATE cal_event_placements SET placement_code='trial'".into(),
        ),
        (
            "cal_event_constraints.constraint_code",
            "UPDATE cal_event_constraints SET constraint_code='causes'".into(),
        ),
        (
            "cal_world_points.point_id",
            "DELETE FROM cal_event_placements".into(),
        ),
    ];
    let good = s.m.pack();
    for (field, sql) in cases {
        let m = s.m.restored(&good);
        m.exec(&sql);
        let error = m.try_pack().unwrap_err();
        assert_eq!(error.code, "io.unreadable", "{field}");
        let fields = error.fields.unwrap();
        assert_eq!(
            (fields[0].field.as_str(), fields[0].reason_key.as_str()),
            (field, "unsupported_table")
        );
    }
}

// Ca 11: cờ ẩn theo trạng thái của lịch ở kho đích, không theo gói.
#[test]
fn hides_links_by_local_calendar_state() {
    for archived_here in [false, true] {
        for choice in [Keep, Take] {
            let s = sample();
            let b = s.m.twin();
            // Cảnh mới theo lịch này chỉ có trong gói; cảnh 0 đổi giờ.
            let fresh = s.m.scene(s.key, "Mới");
            s.m.at(fresh, json!(["at", s.calendar, {"nam": 40}]));
            s.m.at(s.scenes[0], json!(["at", s.calendar, {"nam": 41}]));
            // Lịch khác thân thì lựa chọn cho lịch mới có tác dụng; giống nhau thì N1 dùng lại.
            s.m.run(|tx| edit_basic(tx, s.calendar, BasicEdit::Rename("Đổi tên"), 7));
            if archived_here {
                b.remove(s.calendar);
            } else {
                s.m.remove(s.calendar);
            }
            if choice == Take {
                // Cờ lệch sẵn ở máy: lấy bản gói cho lịch phải đặt lại cho mọi cảnh theo nó.
                b.exec("UPDATE cal_scene_times SET calendar_link_hidden=1-calendar_link_hidden");
            }
            let decisions = [(s.calendar, choice), (s.scenes[0], Take)];
            let job = b.import(&s.m.pack(), &decisions);
            let state = b.count(
                "SELECT count(*) FROM objects WHERE kind='cal_calendar' AND
                                 lifecycle='archived'",
            );
            assert_eq!(state == 1, archived_here, "N1 must keep the local state");
            for scene in [fresh, s.scenes[0], s.scenes[3]] {
                assert_eq!(b.hidden(scene), archived_here, "{archived_here} {choice:?}");
            }
            if choice == Take {
                let open = b.run(|tx| {
                    Ok(tx.query_row(
                        "SELECT json_array_length(result,'$.unresolved_items') FROM import_receipts
                         WHERE job_id=?",
                        [job.as_bytes()],
                        |r| r.get::<_, i64>(0),
                    )?)
                });
                assert!(
                    open > 0,
                    "{archived_here}: the lifecycle difference stays unresolved"
                );
            }
        }
    }
}

// Lịch vào kho ngay ở Lưu trữ thì cờ ẩn đi theo, và khôi phục được ở kho đích.
#[test]
fn imports_archived_calendar() {
    let s = sample();
    s.m.remove(s.calendar);
    let b = s.m.twin();
    assert_eq!(b.rows(), s.m.rows());
    assert!(b.hidden(s.scenes[0]));
    b.restore_calendar(s.calendar);
    assert!(!b.hidden(s.scenes[0]));
}

// Ca 14: cảnh giống nhau, chỉ khác giờ, thì theo quyết định của cảnh.
#[test]
fn scene_time_follows_scene_decision() {
    let s = sample();
    let b = s.m.twin();
    let scene = s.scenes[4];
    let old = b.minutes(scene);
    s.m.at(scene, json!(["w", 123]));
    let package = s.m.pack();
    assert_eq!(
        b.try_import(&package, &[]).unwrap_err().code,
        "conflict.state"
    );
    b.import(&package, &[(scene, Keep)]);
    assert_eq!(b.minutes(scene), old);
    b.import(&package, &[(scene, Take)]);
    assert_eq!(b.minutes(scene), Some(123.));
}

// Ca 17: Truyện giữ bản máy nên dòng của gói không được nạp, nhưng cảnh mới có giờ thì cần nó.
#[test]
fn new_scene_brings_the_main_line() {
    let (a, key) = Machine::new();
    let b = a.twin();
    let calendar = a.calendar("amduong", 0.);
    let scene = a.scene(key, "Mới");
    a.at(scene, json!(["at", calendar, {"nam": 2}]));
    let line = a.main_line();
    b.import(&a.pack(), &[(a.story.0, Keep)]);
    assert_eq!(b.main_line(), line);
    assert_eq!(b.minutes(scene), a.minutes(scene));
    b.switches(true);
    let request = SceneTimesRequest {
        context_id: b.ctx,
        scene_ids: vec![scene],
    };
    let read = b.run(|tx| LICH.scene_times(tx, request));
    assert_eq!(read[0].line_id, Some(line[0]));
}

// Mốc gốc theo quyết định của Truyện, kể cả khi gói đã bỏ mốc.
#[test]
fn origins_follow_story_decision() {
    let s = sample();
    let b = s.m.twin();
    let clear = |m: &Machine| {
        let none = StoryOrigins::default();
        m.run(|tx| set_story_origins(tx, &TimelineReadProvider, m.story, none, 9))
    };
    let origins = |m: &Machine| m.rows()["cal_story_origins"].clone();
    clear(&b);
    let package = s.m.pack();
    b.import(&package, &[(s.m.story.0, Keep)]);
    assert!(origins(&b).is_empty());
    b.import(&package, &[(s.m.story.0, Take)]);
    assert_eq!(origins(&b), origins(&s.m));
    // Nghiệm thu P-K17: ca 4, gói đã bỏ mốc gốc mà máy còn.
    clear(&s.m);
    let package = s.m.pack();
    let ours = origins(&b);
    assert_eq!(ours.len(), 1);
    b.import(&package, &[(s.m.story.0, Keep)]);
    assert_eq!(origins(&b), ours);
    b.import(&package, &[(s.m.story.0, Take)]);
    assert!(origins(&b).is_empty());
}

fn choices(m: &Machine, package: &Path) -> Vec<(String, Uuid)> {
    let preview = vault_import_preview(&m.v, package, &writers(), &readers()).unwrap();
    let mut items: Vec<_> = preview.items.into_iter().map(|i| (i.kind, i.id)).collect();
    items.sort();
    items
}

/// Mục của Lịch mà biên nhận nói là đã lấy. Loại cảnh của Timeline luôn được nạp lại nên không xét.
fn taken(m: &Machine, job: Uuid) -> Vec<String> {
    m.run(|tx| {
        Ok(tx
            .prepare(
                "SELECT item_key FROM op_item_results WHERE job_id=?
                 AND result IN ('copy','take_incoming') AND item_key GLOB 'm05_cal:*' ORDER BY 1",
            )?
            .query_map([job.as_bytes()], |r| r.get(0))?
            .collect::<Result<_, _>>()?)
    })
}

// Nghiệm thu P-G46: ca 4, gói đã gỡ giờ của cảnh mà máy còn giờ.
#[test]
fn a_scene_time_removed_in_the_package_goes_with_the_scene() {
    let s = sample();
    let b = s.m.twin();
    let (scene, neighbour) = (s.scenes[4], s.scenes[5]);
    s.m.run(|tx| set_scene_time(tx, &TimelineReadProvider, s.m.ctx, scene, None, 9));
    let package = s.m.pack();
    assert_eq!(
        choices(&b, &package),
        [("tl_scene".to_owned(), scene)],
        "only the scene without a time differs"
    );
    let old = b.minutes(scene);
    assert!(old.is_some());
    // Chưa chọn, ví dụ giờ đặt sau khi xem trước: giữ giờ ở máy, kể đúng cảnh đó.
    let job = b.import(&package, &[]);
    assert_eq!(b.minutes(scene), old);
    assert_eq!(taken(&b, job), [""; 0]);
    let receipt = b.v.job_status(job).unwrap().receipt.unwrap();
    let left = receipt["leftover_items"].as_array().unwrap();
    assert_eq!(left.len(), 1);
    assert_eq!(left[0]["id"], json!(scene));
    assert_eq!(left[0]["kind"], "tl_scene");
    let job = b.import(&package, &[(scene, Keep)]);
    assert_eq!(b.minutes(scene), old);
    let receipt = b.v.job_status(job).unwrap().receipt.unwrap();
    assert_eq!(receipt["leftover_items"], json!([]));
    assert_eq!(taken(&b, job), [""; 0]);
    let kept = b.minutes(neighbour);
    let job = b.import(&package, &[(scene, Take)]);
    assert_eq!(b.minutes(scene), None);
    assert_eq!(b.minutes(neighbour), kept);
    assert_eq!(taken(&b, job).len(), 1);
    assert_eq!(choices(&b, &package), []);
    let job = b.import(&package, &[(scene, Take)]);
    assert_eq!(taken(&b, job), [""; 0]);
}

// Nghiệm thu P-G46: ca 4, kể cả khi gói không có bản ghi nào của Lịch.
#[test]
fn a_package_without_calendar_records_still_clears_a_taken_scene() {
    let (a, key) = Machine::new();
    let [first, second] = ["Một", "Hai"].map(|title| a.scene(key, title));
    let b = a.twin();
    let package = a.pack();
    assert!(!package.join("records/modules/m05_cal").exists());
    for scene in [first, second] {
        b.at(scene, json!(["w", 50]));
    }
    b.import(&package, &[(first, Take), (second, Keep)]);
    assert_eq!(b.minutes(first), None);
    assert_eq!(b.minutes(second), Some(50.));
}

// Nghiệm thu P-G46: ca 4b, gói xuất trước khi Truyện dùng Lịch.
#[test]
fn taking_a_story_never_removes_the_world_line() {
    let (a, _) = Machine::new();
    let b = a.twin();
    let package = a.pack();
    let events = ["Trận Đông", "Lễ đăng cơ", "Ra biển"].map(|title| b.event(title));
    for (event, minute) in events.into_iter().zip([10., 20., 30.]) {
        b.event_at(event, minute, None);
    }
    let placed = |m: &Machine| {
        let mut rows = m.rows();
        rows.remove("cal_story_origins");
        rows
    };
    let before = placed(&b);
    assert_eq!(before["cal_event_placements"].len(), 3);
    assert_eq!(choices(&b, &package), []);
    let job = b.import(&package, &[(a.story.0, Take)]);
    assert_eq!(placed(&b), before);
    assert_eq!(taken(&b, job), [""; 0]);

    // Thêm mốc gốc ở máy: đó mới là phần gói không có, và Lấy Truyện thì bỏ.
    let origins = StoryOrigins {
        narrator: Some(Mark::World(400.)),
        ..Default::default()
    };
    b.run(|tx| set_story_origins(tx, &TimelineReadProvider, b.story, origins, 7));
    assert_eq!(
        choices(&b, &package),
        [("story".to_owned(), a.story.0)],
        "a local origin is missing from the package"
    );
    b.import(&package, &[(a.story.0, Keep)]);
    assert_eq!(b.rows()["cal_story_origins"].len(), 1);
    b.import(&package, &[(a.story.0, Take)]);
    assert!(b.rows()["cal_story_origins"].is_empty());
    assert_eq!(placed(&b), before);
}
