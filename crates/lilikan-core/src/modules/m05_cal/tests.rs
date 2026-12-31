use super::*;
mod events;
use crate::{
    common::{file_ops::TempDir, id::OpId},
    foundation::{
        n1_vault::{
            object_registry::create_object,
            storage::{DbFile, Vault},
        },
        n2_library::{LibStoryCreateReq, lib_story_create},
        n6_framework::configuration::{CfgModuleSetReq, ModuleChange, ScopeTarget, cfg_module_set},
    },
};
mod label;
mod label_forms;
mod scene_times;
/// Các ca quy đổi dựng nhiều lịch trong một Truyện, điều `create_calendar` không cho.
fn create_calendar(
    t: &Transaction,
    s: Uuid,
    code: &str,
    name: &str,
    anchor: f64,
    now: UtcMs,
) -> Result<Uuid> {
    let id = Uuid::new_v4();
    insert_calendar(t, id, s, code, name, anchor, now)?;
    Ok(id)
}
fn run(enabled: bool, test: impl FnOnce(&Transaction, Uuid)) {
    fixture(enabled, |vault, s| {
        vault
            .write(DbFile::Workspace, |tx| {
                test(tx, s);
                Ok(())
            })
            .unwrap()
    })
}
fn fixture(enabled: bool, test: impl FnOnce(&Vault, Uuid)) {
    let dir = TempDir::new();
    let vault = Vault::open(&dir.0).unwrap();
    let story = lib_story_create(&vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
        .unwrap()
        .story_id;
    cfg_module_set(
        &vault,
        CfgModuleSetReq {
            op_id: OpId::new(),
            target: ScopeTarget::Story(story),
            change: ModuleChange::Feature {
                feature_key: "tl.cal".into(),
                enabled: enabled.into(),
            },
        },
        2,
    )
    .unwrap();
    test(&vault, story.0);
}
fn count(c: &Connection, table: &str) -> i64 {
    c.query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0))
        .unwrap()
}
fn add(t: &Transaction, s: Uuid, code: &str) -> Uuid {
    create_calendar(t, s, code, "A", 0., 3).unwrap()
}
fn model(code: &str) -> Calendar {
    let mut out = None;
    run(true, |t, s| {
        out = Some(load_calendar(t, add(t, s, code)).unwrap())
    });
    out.unwrap()
}
fn pos(y: i128, m: i128, d: i128) -> Position {
    [
        ("nam".into(), y),
        ("thang".into(), m),
        ("ngay".into(), d),
        ("gio".into(), 0),
        ("phut".into(), 0),
        ("giay".into(), 0),
    ]
    .into()
}
fn day(d: i128, h: i128) -> Position {
    [("ngay".into(), d), ("gio".into(), h)].into()
}
fn world(c: &Calendar, y: i128, m: i128) -> f64 {
    let mut p = pos(y, m, 1);
    p.remove("giay");
    to_world_min(c, &p).unwrap()
}
fn check(c: &Calendar, p: Position, w: f64) {
    assert_eq!(to_world_min(c, &p).unwrap(), w);
    assert_eq!(from_world_min(c, w).unwrap(), p)
}
const EVENTS: &str = "core_events WHERE event_kind='cal.calendar_changed'";
// Nghiệm thu P-M46: 1
#[test]
fn creates_gregory() {
    run(true, |t, s| {
        add(t, s, "greg");
        assert_eq!(
            [
                "objects WHERE kind='cal_calendar'",
                "cal_calendars WHERE world_min_per_unit=1.0/60",
                "cal_levels",
                "cal_namings",
                "cal_regions WHERE region_label='*'",
                "cal_world_lines WHERE line_kind='main' AND name IS NULL",
                EVENTS
            ]
            .map(|q| count(t, q)),
            [1, 1, 7, 2, 1, 1, 1]
        );
    })
}
// Nghiệm thu P-M46: 2
#[test]
fn shares_line() {
    run(true, |t, s| {
        add(t, s, "greg");
        add(t, s, "amduong");
        assert_eq!(count(t, "cal_world_lines"), 1);
        assert_eq!(
            count(t, "cal_namings WHERE leap_after=3 AND name='tên tháng'"),
            1
        )
    })
}
fn old() -> Connection {
    let c = Connection::open_in_memory().unwrap();
    c.execute_batch("PRAGMA foreign_keys=OFF").unwrap();
    c.execute_batch(include_str!(
        "../../../../../docs/phat-trien/sqlite/workspace/m05_cal/0001_khoi_tao.sql"
    ))
    .unwrap();
    c
}
fn migrate(c: &Connection) {
    c.execute_batch(include_str!(
        "../../../../../docs/phat-trien/sqlite/workspace/m05_cal/0002_calendar.sql"
    ))
    .unwrap();
}
// Nghiệm thu P-M46: 3
#[test]
fn unique_main() {
    let c = old();
    let sql = "INSERT INTO cal_world_lines(context_id,line_id,line_kind) VALUES(zeroblob(16),randomblob(16),'main')";
    let baseline = old();
    baseline.execute(sql, []).unwrap();
    baseline.execute(sql, []).unwrap();
    migrate(&c);
    c.execute(sql, []).unwrap();
    assert!(c.execute(sql, []).is_err())
}
// Nghiệm thu P-M46: 15
#[test]
fn upgrades() {
    let c = old();
    c.execute_batch("INSERT INTO cal_calendars(calendar_id,scope_id,name,anchor,display,created_utc_ms,world_min_per_unit) VALUES(zeroblob(16),zeroblob(16),'A','{}','{}',0,1); INSERT INTO cal_namings(calendar_id,naming_id,level_id,naming_kind,list1) VALUES(zeroblob(16),'a','b','list','[]')").unwrap();
    let before = rows(&c, "cal_calendars");
    let names = rows(&c, "cal_namings");
    migrate(&c);
    assert_eq!(before, rows(&c, "cal_calendars"));
    assert_eq!(names[0], rows(&c, "cal_namings")[0][..names[0].len()]);
    assert_eq!(
        count(
            &c,
            "cal_namings WHERE naming_id='a' AND list1='[]' AND leap_after IS NULL AND name IS NULL"
        ),
        1
    )
}
// Nghiệm thu P-M46: 4
#[test]
fn gregory() {
    let c = model("greg");
    check(&c, pos(1, 1, 1), 0.);
    check(&c, pos(4, 3, 1), 1663200.)
}
// Nghiệm thu P-M46: 5
#[test]
fn leap() {
    let c = model("greg");
    let w = |y, m| world(&c, y, m) / 1440.;
    for (y, n) in [(4, 29.), (100, 28.), (400, 29.)] {
        assert_eq!(w(y, 3) - w(y, 2), n)
    }
    assert_eq!(w(101, 1), 36524.);
    assert_eq!(w(0, 1), -366.)
}
// Nghiệm thu P-M46: 6
#[test]
fn midnight() {
    let c = model("greg");
    let mut p = pos(4, 2, 29);
    for (k, v) in [("gio", 23), ("phut", 59), ("giay", 59)] {
        p.insert(k.into(), v);
    }
    assert_eq!(from_world_min(&c, 1663200. - 1. / 120.).unwrap(), p);
    assert_eq!(
        from_world_min(&c, 1663200. - 0.00001).unwrap(),
        pos(4, 3, 1)
    )
}
// Nghiệm thu P-M46: 7
#[test]
fn lunar() {
    let c = model("amduong");
    assert_eq!(c.start("thang", -1).unwrap(), -30);
    assert_eq!(world(&c, 1, 2), 41760.);
    assert_eq!(world(&c, 1, 3) - 41760., 30. * 1440.);
    assert_eq!(
        from_world_min(&c, world(&c, 4, 1) - 1.).unwrap()["thang"],
        13
    )
}
// Nghiệm thu P-M46: 8
#[test]
fn hours() {
    check(&model("ngay"), day(3, 6), 3240.)
}
fn sample(seed: &mut u64) -> i128 {
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
    i128::from(*seed >> 1)
}
// Nghiệm thu P-M46: 9
#[test]
fn round_trip() {
    let mut seed = 46;
    for code in ["greg", "amduong", "ngay", "chuky"] {
        let c = model(code);
        for _ in 0..10000 {
            let p = match code {
                "greg" | "amduong" => {
                    let bound = if code == "greg" { 31000 } else { 1800000 };
                    let mut p = pos(
                        sample(&mut seed) % (2 * bound) - bound,
                        sample(&mut seed) % 12 + 1,
                        sample(&mut seed) % 28 + 1,
                    );
                    p.insert("gio".into(), sample(&mut seed) % 24);
                    p.insert("phut".into(), sample(&mut seed) % 60);
                    if code == "greg" {
                        p.insert("giay".into(), sample(&mut seed) % 60);
                    } else {
                        p.remove("giay");
                    }
                    p
                }
                _ => day(sample(&mut seed) % 2000000000001 - 999999999999, 0),
            };
            let w = to_world_min(&c, &p).unwrap();
            assert_eq!(from_world_min(&c, w).unwrap(), p);
        }
        for sign in [-1., 1.] {
            let w = sign
                * 1e12
                * match code {
                    "greg" => 1. / 60.,
                    "amduong" => 1.,
                    _ => 1440.,
                };
            let p = from_world_min(&c, w).unwrap();
            assert_eq!(to_world_min(&c, &p).unwrap(), w);
        }
    }
}
// Nghiệm thu P-M46: 16
#[test]
fn day_edges() {
    let c = model("ngay");
    for (w, d, h) in [
        (4320. - 2. / 60000., 3, 23),
        (4320. - 0.6 / 60000., 4, 0),
        (4319., 3, 23),
        (4320. - 0.00001, 4, 0),
        (4320., 4, 0),
        (-1., 0, 23),
    ] {
        assert_eq!(from_world_min(&c, w).unwrap(), day(d, h))
    }
}
// Nghiệm thu P-M46: 17
#[test]
fn random_hours() {
    let c = model("ngay");
    for h in [-166666666_i128, 166666666] {
        check(
            &c,
            day(h.div_euclid(24) + 1, h.rem_euclid(24)),
            (h * 60) as f64,
        )
    }
    let mut seed = 17;
    for _ in 0..10000 {
        let h = sample(&mut seed) % 333333333 - 166666666;
        check(
            &c,
            day(h.div_euclid(24) + 1, h.rem_euclid(24)),
            (h * 60) as f64,
        )
    }
}
fn scene(t: &Transaction, s: Uuid, id: Uuid) {
    let scene = Uuid::new_v4();
    create_object(t, scene, "tl_scene", Some(s), 4).unwrap();
    t.execute("INSERT INTO cal_scene_times(context_id,scene_id,start_mark,end_mark,start_world_min,updated_utc_ms) SELECT context_id,?1,?2,'[\"unk\"]',1663200,4 FROM contexts WHERE scope_id=?3 AND context_kind='main'",params![scene.as_bytes(),json!(["at",id,{"nam":4,"thang":3,"ngay":1}]).to_string(),s.as_bytes()]).unwrap();
    assert_eq!(count(t, "cal_scene_times"), 1)
}
fn rows(t: &Connection, table: &str) -> Vec<Vec<rusqlite::types::Value>> {
    let mut q = t.prepare(&format!("SELECT * FROM {table}")).unwrap();
    let n = q.column_count();
    q.query_map([], |r| (0..n).map(|i| r.get(i)).collect())
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap()
}
// Nghiệm thu P-M46: 10
#[test]
fn edit_keeps_scene() {
    run(true, |t, s| {
        let id = add(t, s, "greg");
        scene(t, s, id);
        let before = rows(t, "cal_scene_times");
        edit_basic(
            t,
            id,
            BasicEdit::SetTable(
                "thang",
                [31, 30, 31, 30, 31, 30, 31, 31, 30, 31, 30, 29]
                    .map(Value::from)
                    .into(),
                Some(11),
            ),
            5,
        )
        .unwrap();
        assert_eq!(rows(t, "cal_scene_times"), before);
        assert_eq!(count(t, EVENTS), 2);
        assert_eq!(
            count(
                t,
                "cal_levels WHERE level_id='thang' AND json_extract(spec,'$.remainder')=11 AND json_extract(spec,'$.lengths[1]')=30"
            ),
            1
        );
        let c = load_calendar(t, id).unwrap();
        check(&c, pos(4, 2, 30), 1663200.);
        assert_eq!(world(&c, 5, 1) - world(&c, 4, 12), 30. * 1440.)
    })
}
fn reject(edit: BasicEdit, reason: &str) {
    run(true, |t, s| {
        let id = add(t, s, "greg");
        let before = rows(t, "cal_levels");
        let e = edit_basic(t, id, edit, 4).unwrap_err();
        assert_eq!(e.code, "input.invalid");
        let fields = e.fields.unwrap();
        assert_eq!(fields[0].reason_key, reason);
        if reason == "exceeds_parent" {
            assert_eq!(fields[0].field, "levels.thang.lengths")
        }
        assert_eq!(rows(t, "cal_levels"), before);
        check(&load_calendar(t, id).unwrap(), pos(4, 3, 1), 1663200.);
        assert_eq!(count(t, EVENTS), 1)
    })
}
// Nghiệm thu P-M46: 11
#[test]
fn table_limit() {
    reject(
        BasicEdit::SetTable("thang", vec![json!(366)], None),
        "exceeds_parent",
    )
}
// Nghiệm thu P-M46: 18
#[test]
fn parent_limit() {
    reject(BasicEdit::SetEvenN("nam", 300.), "exceeds_parent")
}
// Nghiệm thu P-M46: 12
#[test]
fn precision() {
    reject(BasicEdit::SetEvenN("nam", 29.5305891), "precision");
}
// Nghiệm thu P-M46: 12, miền số
#[test]
fn range() {
    assert_eq!(
        to_world_min(&model("greg"), &pos(10000000000000, 1, 1))
            .unwrap_err()
            .fields
            .unwrap()[0]
            .reason_key,
        "out_of_range"
    )
}
// Nghiệm thu P-M46: 13
#[test]
fn rebuild() {
    run(true, |t, s| {
        let id = create_calendar(t, s, "amduong", "A", 60., 3).unwrap();
        scene(t, s, id);
        let before = ["cal_scene_times", "cal_regions"].map(|q| rows(t, q));
        rebuild_from_template(t, id, "greg", 5).unwrap();
        assert_eq!(count(t, EVENTS), 2);
        rebuild_from_template(t, id, "greg", 6).unwrap();
        assert_eq!(count(t, EVENTS), 2);
        assert_eq!(
            before,
            ["cal_scene_times", "cal_regions"].map(|q| rows(t, q))
        );
        assert_eq!(
            count(t, "cal_calendars WHERE name='A' AND template_code='greg'"),
            1
        );
        assert_eq!(count(t, "cal_namings"), 2);
        assert_eq!(count(t, "cal_levels"), 7);
        check(&load_calendar(t, id).unwrap(), pos(4, 3, 1), 1663260.)
    })
}
// Nghiệm thu P-M46: 14
#[test]
fn scope() {
    run(false, |t, s| {
        let lib = t
            .query_row(
                "SELECT scope_id FROM scopes WHERE scope_kind='library'",
                [],
                |r| r.get::<_, [u8; 16]>(0),
            )
            .unwrap();
        let fail = |id| super::create_calendar(t, OpId::new(), id, "greg", "A", 0., 3).unwrap_err();
        let e = fail(s);
        assert_eq!(e.code, "module.off");
        assert_eq!(e.detail.as_deref(), Some("tl.cal"));
        let e = fail(Uuid::from_bytes(lib));
        assert_eq!(e.code, "input.invalid");
        assert_eq!(e.fields.unwrap()[0].reason_key, "scope_not_story");
        assert_eq!(fail(Uuid::new_v4()).code, "notfound.object");
        for q in [
            "objects WHERE kind='cal_calendar'",
            "cal_calendars",
            "cal_world_lines",
            EVENTS,
        ] {
            assert_eq!(count(t, q), 0)
        }
    })
}
// Nghiệm thu P-M46: 1, lỗi sau khi tạo đối tượng
#[test]
fn rollback() {
    fixture(true, |vault, s| {
        let err=vault.write(DbFile::Workspace,|t|{
t.execute_batch("CREATE TEMP TRIGGER fail_calendar BEFORE INSERT ON cal_calendars WHEN EXISTS(SELECT 1 FROM objects WHERE object_id=NEW.calendar_id) BEGIN SELECT RAISE(ABORT,'after object'); END;")?;
let result=create_calendar(t,s,"greg","A",0.,3);
assert_eq!(count(t,"objects WHERE kind='cal_calendar'"),1);result
}).unwrap_err();
        assert_eq!(err.code, "db.integrity");
        assert_eq!(err.detail.as_deref(), Some("after object"));
        vault
            .write(DbFile::Workspace, |t| {
                for q in [
                    "objects WHERE kind='cal_calendar'",
                    "cal_calendars",
                    "cal_world_lines",
                    EVENTS,
                ] {
                    assert_eq!(count(t, q), 0)
                }
                Ok(())
            })
            .unwrap();
    })
}
// Nghiệm thu P-M46: 5, ranh giới trùng
#[test]
fn repeated() {
    run(true, |t, s| {
        let id = add(t, s, "greg");
        edit_basic(t, id, BasicEdit::SetEvenN("phut", 0.5), 4).unwrap();
        let c = load_calendar(t, id).unwrap();
        assert_eq!(from_world_min(&c, 0.).unwrap()["phut"], 1);
        assert_eq!(
            to_world_min(&c, &pos(1, 1, 1)).unwrap_err().fields.unwrap()[0].reason_key,
            "out_of_range"
        )
    })
}
// Nghiệm thu P-M46: 10, ưu tiên ô dồn
#[test]
fn priority() {
    run(true, |t, s| {
        let id = add(t, s, "greg");
        for (lengths, index, n) in [
            (vec![json!("*"), json!(5)], Some(1), 360.),
            (vec![json!(4), json!(5)], Some(0), 360.),
            (vec![json!(4), json!(5)], None, 4.),
        ] {
            edit_basic(t, id, BasicEdit::SetTable("thang", lengths, index), 4).unwrap();
            assert_eq!(world(&load_calendar(t, id).unwrap(), 1, 2), n * 1440.)
        }
        edit_basic(t, id, BasicEdit::SetEvenN("nam", 8.9), 5).unwrap();
        edit_basic(
            t,
            id,
            BasicEdit::SetTable("thang", vec![json!(1), json!(8)], Some(0)),
            6,
        )
        .unwrap();
        assert_eq!(world(&load_calendar(t, id).unwrap(), 1, 2), 1440.);
    })
}
// Nghiệm thu P-M46: 10, lượt sửa giống hệt
#[test]
fn no_op() {
    run(true, |t, s| {
        let id = add(t, s, "greg");
        edit_basic(t, id, BasicEdit::Rename("A"), 4).unwrap();
        assert_eq!(count(t, EVENTS), 1);
        edit_basic(t, id, BasicEdit::Rename("B"), 5).unwrap();
        assert_eq!(count(t, EVENTS), 2)
    })
}
// Nghiệm thu P-M46: 1, 2, 13. So với lược đồ của từng cột JSON.
#[test]
fn stored_schema() {
    let mut registry = jsonschema::Registry::new();
    for file in ["lich", "moc", "chung"] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
            "../../docs/phat-trien/sqlite/json/{file}.schema.json"
        ));
        let schema: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        registry = registry
            .add(
                format!("https://lilikan.app/schema/{file}.schema.json"),
                schema,
            )
            .unwrap();
    }
    let registry = registry.prepare().unwrap();
    run(true, |t, s| {
        for code in ["greg", "amduong", "chuky", "ngay"] {
            add(t, s, code);
        }
        for (table, column, reference) in [
            ("cal_levels", "spec", "lich.schema.json#/$defs/level_spec"),
            ("cal_calendars", "anchor", "lich.schema.json#/$defs/anchor"),
            (
                "cal_calendars",
                "display",
                "lich.schema.json#/$defs/display",
            ),
            ("cal_namings", "list1", "lich.schema.json#/$defs/names"),
            ("cal_namings", "list2", "lich.schema.json#/$defs/names"),
            ("cal_regions", "start_mark", "moc.schema.json"),
        ] {
            let validator = jsonschema::draft202012::options()
                .with_registry(&registry)
                .offline()
                .build(&json!({"$ref":format!("https://lilikan.app/schema/{reference}")}))
                .unwrap();
            let mut q = t
                .prepare(&format!(
                    "SELECT {column} FROM {table} WHERE {column} IS NOT NULL"
                ))
                .unwrap();
            for text in q.query_map([], |r| r.get::<_, String>(0)).unwrap() {
                validator.validate(&decode(text.unwrap()).unwrap()).unwrap();
            }
        }
    })
}
// Nghiệm thu P-M46: 10, sửa neo và bậc chỉ đổi cách đọc
#[test]
fn change_rules() {
    run(true, |t, s| {
        let id = add(t, s, "greg");
        scene(t, s, id);
        let old = rows(t, "cal_scene_times");
        for (i, edit) in [
            BasicEdit::SetAnchor(-60.),
            BasicEdit::RenameLevel("nam", "year"),
            BasicEdit::SetLeap("nam", Leap::None),
            BasicEdit::SetLeap("nam", Leap::Four),
            BasicEdit::SetLeap("nam", Leap::Gregorian),
        ]
        .into_iter()
        .enumerate()
        {
            edit_basic(t, id, edit, 5).unwrap();
            let c = load_calendar(t, id).unwrap();
            assert_eq!(world(&c, 1, 1), -60.);
            assert_eq!(
                (world(&c, 100, 3) - world(&c, 100, 2)) / 1440.,
                if i == 3 { 29. } else { 28. }
            );
            assert_eq!(count(t, EVENTS), i as i64 + 2);
            assert_eq!(rows(t, "cal_scene_times"), old);
        }
        assert_eq!(count(t, "cal_levels WHERE name='year'"), 1);
    })
}
// Nghiệm thu P-M46: 11, 12, 18. Không lưu ứng viên sai.
#[test]
fn invalid_numbers() {
    for edit in [
        BasicEdit::SetTable("thang", vec![], None),
        BasicEdit::SetTable("thang", vec![json!("*"), json!("*")], None),
        BasicEdit::SetTable("thang", vec![json!(1)], Some(1)),
        BasicEdit::SetTable("thang", vec![json!(0)], None),
        BasicEdit::SetEvenN("nam", f64::NAN),
        BasicEdit::SetAnchor(1e10 + 1.),
    ] {
        reject(edit, "out_of_range")
    }
    let c = model("ngay");
    for sign in [-1., 1.] {
        assert_eq!(
            from_world_min(&c, sign * 1440. * (1e12 + 1.))
                .unwrap_err()
                .code,
            "input.invalid"
        );
    }
}

// P-M46 vòng 1 A: so tại ranh giới phút thế giới, kể cả khi một bước f64 lớn hơn 1 ms.
#[test]
fn review_fractional_anchor() {
    run(true, |t, s| {
        let id = create_calendar(t, s, "amduong", "A", 60.2, 3).unwrap();
        let c = load_calendar(t, id).unwrap();
        for (x, y, m, d, h, minute) in [
            (549_755_813_887_i64, 1_045_265, 12, 21, 18, 7),
            (-549_755_813_887, -1_045_264, 2, 11, 5, 53),
        ] {
            let mut p = pos(y, m, d);
            p.remove("giay");
            p.insert("gio".into(), h);
            let w = 60.2 + x as f64;
            for delta in [0, -1, 1] {
                p.insert("phut".into(), minute + delta);
                // Với x dương, f64 gần nhất sớm 2,9296875 ms. Đọc mốc đó
                // theo giá trị đã lưu, còn chiều xuôi phải giữ khứ hồi.
                let rounded = w + delta as f64;
                let expected = if x > 0 { rounded.next_up() } else { rounded };
                check(&c, p.clone(), expected);
                assert_eq!(
                    from_world_min(&c, rounded).unwrap()["phut"],
                    minute + delta - i128::from(x > 0)
                );
            }
            for (at, expected) in [(w.next_down(), minute - 1), (w.next_up(), minute)] {
                p.insert("phut".into(), expected);
                assert_eq!(from_world_min(&c, at).unwrap(), p);
            }
        }
        for boundary in [60.2, -59.8] {
            for (ms, expected) in [(2., boundary - 1.), (0.6, boundary)] {
                let p = from_world_min(&c, boundary - ms / 60_000.).unwrap();
                assert_eq!(to_world_min(&c, &p).unwrap(), expected);
            }
        }
    })
}

// P-M46 vòng 1 B: mỗi ngày chứa 10^12 đầu năm, chỉ đầu cuối cùng có độ dài dương.
#[test]
fn review_wide_year() {
    run(true, |t, s| {
        let id = add(t, s, "amduong");
        for key in ["thang", "nam"] {
            edit_basic(t, id, BasicEdit::SetEvenN(key, 0.000001), 4).unwrap();
        }
        let c = load_calendar(t, id).unwrap();
        for day in [10_000_000_i128, -10_000_000, 9_223_371, -9_223_373] {
            for delta in [0, -1, 1] {
                let w = day * 1440 + delta;
                let p = from_world_min(&c, w as f64).unwrap();
                let year = (w.div_euclid(1440) + 1) * 1_000_000_000_000;
                assert_eq!(p["nam"], year);
                assert_eq!(to_world_min(&c, &p).unwrap(), w as f64);
            }
        }
    })
}

// P-M46 vòng 2: mốc của lịch khác giữ đúng phía của ngưỡng 1 ms
// ngay cả khi neo Gregory triệt tiêu gần hết số phút đã trôi.
#[test]
fn review_gregorian_threshold() {
    run(true, |t, s| {
        for anchor in [-10_000_000_000., 10_000_000_000.] {
            let greg = create_calendar(t, s, "greg", "G", anchor, 3).unwrap();
            for (w, second) in [
                (0.083315, 4),            // sớm 1,10 ms
                (0.083317, 5),            // sớm 0,98 ms
                (0.08332333333333333, 5), // sớm 0,60 ms
                (5. / 60., 5),
                (5. / 60. + 0.00001, 5),
            ] {
                let lunar = create_calendar(t, s, "amduong", "A", w, 4).unwrap();
                let g = load_calendar(t, greg).unwrap();
                let a = load_calendar(t, lunar).unwrap();
                let saved = to_world_min(&a, &Position::new()).unwrap();
                assert_eq!(saved, w);
                let p = from_world_min(&g, saved).unwrap();
                assert_eq!(p["giay"], second, "anchor={anchor}, w={w}");
            }
            let g = load_calendar(t, greg).unwrap();
            for second in [-6, -5, -4, 4, 5, 6] {
                let w = f64::from(second) / 60.;
                let p = from_world_min(&g, w).unwrap();
                check(&g, p, w);
            }
        }
    })
}

// P-M46 vòng 2: ở phút lớn, làm tròn cả ranh giới rồi trừ cũng làm mất độ chính xác.
#[test]
fn review_gregorian_large_world_minute() {
    let g = model("greg");
    // Hai giá trị f64 cách ranh giới lần lượt 0,9765625 ms và 0,9918212890625 ms.
    for (w, second) in [(10_000_000_000.066_65_f64, 4), (10_000_000_000.083_317, 5)] {
        for (at, expected) in [
            (w.next_down(), second - 1),
            (w, second),
            (w.next_up(), second),
        ] {
            assert_eq!(from_world_min(&g, at).unwrap()["giay"], expected);
        }
    }
}

// P-M46 vòng 3: đọc đúng ba giá trị nhị phân sau khi lưu cả hai lịch.
#[test]
fn exact_threshold_reloaded() {
    run(true, |t, s| {
        let greg = create_calendar(t, s, "greg", "G", -0.125, 3).unwrap();
        for (w, second) in [
            (0.9916499999999999, 6),
            (0.99165, 7),
            (0.9916500000000001, 7),
        ] {
            let lunar = create_calendar(t, s, "amduong", "A", w, 4).unwrap();
            let g = load_calendar(t, greg).unwrap();
            let a = load_calendar(t, lunar).unwrap();
            let saved = to_world_min(&a, &Position::new()).unwrap();
            assert_eq!(saved, w);
            assert_eq!(from_world_min(&g, saved).unwrap()["giay"], second, "w={w}");
        }
    });
}

// Phép đối chiếu độc lập: viết w dưới dạng tử/2^k rồi nhân chéo.
// Các mốc thử nằm giữa 2^-17 và 2^35 về trị tuyệt đối, vừa i128.
fn rational_reached(w: f64, threshold_ms: i128) -> bool {
    let bits = w.abs().to_bits();
    let mantissa = i128::from((bits & ((1_u64 << 52) - 1)) | (1_u64 << 52));
    let shift = 1075 - (bits >> 52);
    let signed = if w < 0. { -mantissa } else { mantissa };
    signed * 60_000 >= threshold_ms * (1_i128 << shift)
}

// P-M46 vòng 3: kiểm cả đầu đơn vị gốc và giờ trong ngày ở hai phía ngưỡng.
#[test]
fn exact_threshold_neighbors() {
    let mut seed = 730;
    run(true, |t, s| {
        for (code, unit_ms) in [
            ("greg", 1000),
            ("amduong", 60_000),
            ("ngay", 86_400_000),
            ("chuky", 86_400_000),
        ] {
            for eighths in [-80_000_000_000_i128, -7, -1, 0, 3, 80_000_000_000] {
                let id = create_calendar(t, s, code, "T", eighths as f64 / 8., 3).unwrap();
                let c = load_calendar(t, id).unwrap();
                for i in 0..128 {
                    let span = if i < 64 { 120 } else { 30000 };
                    let x = sample(&mut seed) % (2 * span + 1) - span;
                    let hour = if unit_ms == 86_400_000 && i % 2 == 1 {
                        sample(&mut seed) % 23 + 1
                    } else {
                        0
                    };
                    let threshold_ms = eighths * 7500 + x * unit_ms + hour * 3_600_000 - 1;
                    let center = threshold_ms as f64 / 60_000.;
                    for w in [center.next_down(), center, center.next_up()] {
                        let before = i128::from(!rational_reached(w, threshold_ms));
                        let actual = from_world_min(&c, w).unwrap();
                        if unit_ms == 86_400_000 {
                            let h = x * 24 + hour - before;
                            assert_eq!(
                                actual,
                                day(h.div_euclid(24) + 1, h.rem_euclid(24)),
                                "{code} anchor={} w={w}",
                                c.anchor
                            );
                        } else {
                            let key = if code == "greg" { "giay" } else { "phut" };
                            assert_eq!(
                                actual[key],
                                (x - before).rem_euclid(60),
                                "{code} anchor={} w={w}",
                                c.anchor
                            );
                        }
                    }
                }
            }
        }
    });
}

// P-M46 vòng 3: neo lẻ tại biên miền, một bước f64 dài hơn 1 ms.
#[test]
fn exact_threshold_limit_round_trip() {
    run(true, |t, s| {
        for (code, unit) in [("amduong", 1.), ("ngay", 1440.), ("chuky", 1440.)] {
            let id = create_calendar(t, s, code, "T", 60.2, 3).unwrap();
            let c = load_calendar(t, id).unwrap();
            for x in [-1_000_000_000_000_i128, 1_000_000_000_000] {
                let rounded = 60.2 + x as f64 * unit;
                let expected = if code == "amduong" {
                    rounded.next_up()
                } else {
                    rounded
                };
                let p = if code == "amduong" {
                    from_world_min(&model("amduong"), x as f64).unwrap()
                } else {
                    day(x + 1, 0)
                };
                check(&c, p, expected);
            }
        }
    });
}
