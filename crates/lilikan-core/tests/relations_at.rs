//! Nghiệm thu P-M68 với Wiki, Quan hệ và thứ tự kể thật.
#![cfg(test)]

#[path = "common/template.rs"]
mod template;

use lilikan_core::{
    common::{error::AppError, id::*},
    contracts::{
        rel::v1::{
            Direction, RelationGetRequest, RelationGetResult, RelationItem, RelationProvider,
            RelationType, RelationsOfRequest, TypesListRequest,
        },
        timeline::v1::*,
    },
    foundation::{
        n1_vault::{
            object_registry::create_object,
            storage::{DbFile, Vault},
        },
        n2_library::*,
        n6_framework::configuration::*,
    },
    modules::{
        m02_wiki::{WikiReadProvider, lifecycle::*, profile::*},
        m03_rel::{self as rel, Bound as Edge, *},
        m04_tl::TimelineReadProvider,
        m07_facts::{Bound as Point, Bound::*, Phase::*, *},
    },
};
use rusqlite::{Transaction, params, types::Value as Cell};
use uuid::Uuid;

const COAT: &str = r#""cất trong áo""#;
const BOAT: &str = r#""giấu dưới ván đò""#;

// Thứ tự hồ sơ trong `Case::p`.
const CHA: usize = 0;
const SAU: usize = 1;
const HANH: usize = 2;
const BA: usize = 3;
const THU: usize = 4;

struct Dir(std::path::PathBuf);
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Thứ tự thật của M4, riêng Chương 8 và 12 có hai cảnh.
struct Order {
    split: [(ChapterId, [Uuid; 2]); 2],
}
impl TimelineProvider<Transaction<'_>> for Order {
    fn narrative_units(
        &self,
        tx: &Transaction,
        q: NarrativeUnitsRequest,
    ) -> Result<Vec<NarrativeUnit>, AppError> {
        let mut units: Vec<NarrativeUnit> = vec![];
        for unit in TimelineReadProvider.narrative_units(tx, q)? {
            let scenes = self.split.iter().find(|(c, _)| unit.chapter_id == Some(*c));
            let Some((_, scenes)) = scenes else {
                units.push(unit);
                continue;
            };
            for scene in scenes {
                units.push(NarrativeUnit {
                    kind: NarrativeUnitKind::Scene,
                    scene_id: Some(*scene),
                    ..unit.clone()
                })
            }
        }
        for (n, unit) in units.iter_mut().enumerate() {
            unit.index = (n as u64 + 1).try_into().unwrap();
        }
        Ok(units)
    }
    fn scene_get(&self, tx: &Transaction, q: SceneGetRequest) -> Result<SceneGetResult, AppError> {
        TimelineReadProvider.scene_get(tx, q)
    }
    fn presence(&self, tx: &Transaction, q: PresenceRequest) -> Result<Vec<Presence>, AppError> {
        TimelineReadProvider.presence(tx, q)
    }
}

struct Case {
    order: Order,
    v: Vault,
    dir: Dir,
    s: StoryId,
    c: ContextId,
    p: [Uuid; 6],
    ch: [ChapterId; 14],
    /// Giờ tạo tăng dần để thứ tự quan hệ không rơi về ID ngẫu nhiên.
    clock: std::cell::Cell<i64>,
}

impl Case {
    fn new() -> Self {
        let dir = Dir(std::env::temp_dir().join(Uuid::new_v4().to_string()));
        template::seed(&dir.0);
        let v = Vault::open(&dir.0).unwrap();
        let s = lib_story_create(&v, LibStoryCreateReq { op_id: OpId::new() }, 1)
            .unwrap()
            .story_id;
        let c = lib_story_get(&v, LibStoryGetReq { story_id: s })
            .unwrap()
            .context_id;
        let ch: [ChapterId; 14] = std::array::from_fn(|n| {
            let id = lib_chapter_create(
                &v,
                LibChapterCreateReq {
                    op_id: OpId::new(),
                    story_id: s,
                    context_id: Some(c),
                    volume_id: None,
                },
                1,
            )
            .unwrap()
            .chapter_id;
            // N2 mở lại Chương cuối nếu còn trống.
            v.write(DbFile::Workspace, |tx| {
                tx.execute(
                    "UPDATE chapters SET title=? WHERE chapter_id=?",
                    params![format!("Chương {}", n + 1), id.to_bytes()],
                )?;
                Ok(())
            })
            .unwrap();
            id
        });
        let split = [ch[7], ch[11]].map(|c| (c, [Uuid::new_v4(), Uuid::new_v4()]));
        v.write(DbFile::Workspace, |tx| {
            for scene in split.iter().flat_map(|(_, scenes)| scenes) {
                create_object(tx, *scene, "tl_scene", Some(s.0), 1)?;
            }
            Ok(())
        })
        .unwrap();
        let mut f = Self {
            order: Order { split },
            v,
            dir,
            s,
            c,
            p: [Uuid::nil(); 6],
            ch,
            clock: 3.into(),
        };
        for key in ["wiki.prof", "wiki.rel", "tl.lin", "wiki.time", "tl.world"] {
            f.feature(key, true);
        }
        f.p = [
            ("Cha Hạnh", "character"),
            ("Ông Sáu", "character"),
            ("Hạnh", "character"),
            ("Bà ngoại", "character"),
            ("Lá thư gấp tư", "item"),
            ("Sơn", "character"),
        ]
        .map(|(title, kind)| {
            create_profile(
                &f.v,
                &NewProfile {
                    op_id: OpId::new(),
                    scope_id: s.0,
                    title,
                    type_codes: &[kind],
                },
                1,
            )
            .unwrap()
        });
        seed_types(&f.v, s.0, 2).unwrap();
        f
    }

    fn feature(&self, key: &str, on: bool) {
        cfg_module_set(
            &self.v,
            CfgModuleSetReq {
                op_id: OpId::new(),
                target: ScopeTarget::Story(self.s),
                change: ModuleChange::Feature {
                    feature_key: key.into(),
                    enabled: on.into(),
                },
            },
            2,
        )
        .unwrap();
    }

    fn reopen(self) -> Self {
        drop(self.v);
        Self {
            v: Vault::open(&self.dir.0).unwrap(),
            ..self
        }
    }

    fn type_id(&self, name: &str) -> Uuid {
        self.v
            .read(DbFile::Workspace, |c| {
                Ok(Uuid::from_bytes(c.query_row(
                    "SELECT type_id FROM rel_types WHERE name=?",
                    [name],
                    |r| r.get(0),
                )?))
            })
            .unwrap()
    }

    fn edge(&self, name: &str, a: usize, b: usize, spans: &[(Edge, Edge)]) -> Uuid {
        self.clock.set(self.clock.get() + 1);
        create_relation(
            &self.v,
            &WikiReadProvider,
            &Relation {
                id: Uuid::new_v4(),
                context: self.c.0,
                type_id: self.type_id(name),
                source: self.p[a],
                target: self.p[b],
                note: None,
                variant: None,
                important: None,
                spans: spans.iter().map(span).collect(),
            },
            self.clock.get(),
        )
        .unwrap()
    }

    fn spans(&self, id: Uuid, spans: &[(Edge, Edge)]) {
        let spans: Vec<_> = spans.iter().map(span).collect();
        replace_spans(&self.v, self.c.0, id, &spans).unwrap()
    }

    /// Biên theo Chương của M3, đếm từ 1.
    fn e(&self, n: usize) -> Edge {
        Edge::Chapter(self.ch[n - 1].0)
    }
    /// Biên theo cảnh của M3: Chương 8 hoặc 12, cảnh 1 hoặc 2.
    fn es(&self, ch: usize, n: usize) -> Edge {
        Edge::Scene(self.scene(ch, n))
    }
    fn u(&self, n: usize) -> Point {
        Chapter(self.ch[n - 1])
    }
    fn us(&self, ch: usize, n: usize) -> Point {
        Scene(self.scene(ch, n))
    }
    fn scene(&self, ch: usize, n: usize) -> Uuid {
        let split = self.order.split;
        split.iter().find(|(c, _)| *c == self.ch[ch - 1]).unwrap().1[n - 1]
    }

    fn at(
        &self,
        p: Uuid,
        unit: Point,
        phase: Phase,
        type_id: Option<Uuid>,
    ) -> Result<Vec<RelationAt>, AppError> {
        self.v.write(DbFile::Workspace, |tx| {
            relations_at(
                tx,
                &self.order,
                &RelationReader(&WikiReadProvider),
                self.c,
                p,
                unit,
                phase,
                type_id,
            )
        })
    }
    fn all(&self, p: usize, unit: Point) -> Vec<RelationAt> {
        self.at(self.p[p], unit, During, None).unwrap()
    }
    fn holders_in(&self, unit: Point, phase: Phase) -> Vec<RelationAt> {
        self.at(self.p[THU], unit, phase, Some(self.type_id("đang giữ")))
            .unwrap()
    }
    fn holders(&self, unit: Point) -> Vec<RelationAt> {
        self.holders_in(unit, During)
    }
    /// Đúng một người giữ, có hiệu lực, kèm giá trị theo mốc.
    fn held(&self, unit: Point, p: usize, value: Option<&str>) {
        let found = self.holders(unit);
        assert_eq!(others(&found), [self.p[p]], "{unit:?}");
        assert_eq!(found[0].status, RelationStatus::InEffect);
        assert!(!found[0].conflicting);
        assert_eq!(found[0].value, value.map_or(Status::Empty, val), "{unit:?}");
        assert_eq!(found[0].state_ids.is_empty(), value.is_none());
    }

    fn from(&self, id: Uuid, unit: Point, value: &str) -> Result<Uuid, AppError> {
        self.v.write(DbFile::Workspace, |tx| {
            let rel = RelationReader(&WikiReadProvider);
            record_relation_from(tx, &self.order, &rel, self.c, id, unit, value, 4)
        })
    }
    fn between(&self, id: Uuid, start: Point, end: Point, value: &str) -> Result<Uuid, AppError> {
        self.v.write(DbFile::Workspace, |tx| {
            let rel = RelationReader(&WikiReadProvider);
            record_relation_span(tx, &self.order, &rel, self.c, id, start, end, value, 4)
        })
    }

    fn rows(&self) -> Vec<Vec<Cell>> {
        self.v
            .read(DbFile::Workspace, |c| {
                let mut q = c.prepare("SELECT * FROM moc_relation_states ORDER BY state_id")?;
                let n = q.column_count();
                Ok(q.query_map([], |r| (0..n).map(|i| r.get(i)).collect())?
                    .collect::<Result<_, _>>()?)
            })
            .unwrap()
    }

    fn move_before(&self, n: usize, before: usize) {
        lib_chapter_move(
            &self.v,
            LibChapterMoveReq {
                op_id: OpId::new(),
                story_id: self.s,
                context_id: Some(self.c),
                chapter_id: self.ch[n - 1],
                volume_id: None,
                before_chapter_id: Some(self.ch[before - 1]),
            },
            5,
        )
        .unwrap();
    }

    fn archive_chapter(&self, n: usize) {
        let request = LifecycleReq {
            op_id: OpId::new(),
            story_id: self.s,
            context_id: Some(self.c),
            id: self.ch[n - 1],
        };
        archive_chapter(&self.v, request, 5, &[]).unwrap();
    }
    fn archive_object(&self, id: Uuid) {
        use lilikan_core::foundation::n1_vault::archive::*;
        let request = ArchiveOperation {
            op_id: OpId::new(),
            root_object_id: id,
            reason: None,
            now: 5,
        };
        self.v
            .write(DbFile::Workspace, |tx| archive(tx, &request, &[]))
            .unwrap();
    }

    /// Ca ở Mục tiêu. Trả ID quan hệ «đang giữ» của Ông Sáu.
    fn letter(&self) -> Uuid {
        self.edge("sở hữu", CHA, THU, &[]);
        self.edge("đang giữ", CHA, THU, &[(self.e(1), self.e(8))]);
        let sau = self.edge("đang giữ", SAU, THU, &[(self.e(9), self.e(13))]);
        self.edge("đang giữ", HANH, THU, &[(self.e(14), Edge::Ongoing)]);
        self.from(sau, self.u(9), COAT).unwrap();
        self.from(sau, self.u(12), BOAT).unwrap();
        sau
    }
    fn goal(&self) {
        self.held(self.u(8), CHA, None);
        self.held(self.u(9), SAU, Some(COAT));
        self.held(self.u(12), SAU, Some(BOAT));
        self.held(self.u(13), SAU, Some(BOAT));
        self.held(self.u(14), HANH, None);
        let owner = self
            .at(
                self.p[THU],
                self.u(12),
                During,
                Some(self.type_id("sở hữu")),
            )
            .unwrap();
        assert_eq!(others(&owner), [self.p[CHA]]);
        assert_eq!(owner[0].type_code.as_deref(), Some("own"));
        assert_eq!(owner[0].direction, Direction::In);
    }
}

fn span((start, end): &(Edge, Edge)) -> rel::Span {
    rel::Span {
        id: Uuid::new_v4(),
        period: Period::Between {
            start: start.clone(),
            end: end.clone(),
        },
        note: None,
    }
}
fn val(raw: &str) -> Status {
    Status::Value(serde_json::from_str(raw).unwrap())
}
fn others(found: &[RelationAt]) -> Vec<Uuid> {
    found.iter().map(|r| r.other_id).collect()
}
#[track_caller]
fn fails<T: std::fmt::Debug>(result: Result<T, AppError>, code: &str, detail: &str) {
    let e = result.unwrap_err();
    let field = e.fields.as_ref().map(|f| f[0].field.as_str());
    assert_eq!(
        (&*e.code, e.detail.as_deref().or(field)),
        (code, Some(detail))
    )
}

// Nghiệm thu P-M68: 1
#[test]
fn goal_survives_reopen() {
    let f = Case::new();
    f.letter();
    f.goal();
    let f = f.reopen();
    f.goal();
    // Không lọc loại thì xếp như relations_of: chủ sở hữu tạo trước.
    let all = f.all(THU, f.u(12));
    assert_eq!(others(&all), [f.p[CHA], f.p[SAU]]);
}

// Nghiệm thu P-M68: 2. Kề bên: trước đơn vị đầu và sau đơn vị cuối.
#[test]
fn phases_shift_one_unit() {
    let f = Case::new();
    f.letter();
    assert_eq!(others(&f.holders_in(f.u(9), Before)), [f.p[CHA]]);
    assert_eq!(others(&f.holders_in(f.u(13), After)), [f.p[HANH]]);
    assert_eq!(f.holders_in(f.u(1), Before), []);
    assert_eq!(others(&f.holders_in(f.u(14), After)), [f.p[HANH]]);
}

// Nghiệm thu P-G79: 12, 12b với quan hệ. Chương 12 có hai cảnh: tại Chương là tới hết Chương, trước là hết
// Chương 11, sau là đầu Chương 13.
#[test]
fn a_chapter_is_read_to_its_last_scene() {
    let f = Case::new();
    let first = f.edge("đang giữ", CHA, THU, &[(f.e(1), f.es(12, 1))]);
    let second = f.edge("đang giữ", SAU, THU, &[(f.es(12, 2), Edge::Ongoing)]);
    f.from(first, f.u(1), COAT).unwrap();
    f.from(second, f.us(12, 2), COAT).unwrap();
    f.from(second, f.u(13), BOAT).unwrap();
    f.held(f.us(12, 1), CHA, Some(COAT));
    f.held(f.u(12), SAU, Some(COAT));
    f.held(f.u(11), CHA, Some(COAT));
    for (unit, phase, holder, value) in [
        (f.u(12), Before, CHA, COAT),
        (f.u(13), Before, SAU, COAT),
        (f.u(12), After, SAU, BOAT),
        (f.u(11), After, CHA, COAT),
    ] {
        let found = f.holders_in(unit, phase);
        assert_eq!(others(&found), [f.p[holder]], "{phase:?} {unit:?}");
        assert_eq!(found[0].value, val(value), "{phase:?} {unit:?}");
    }
}

// Nghiệm thu P-G79: 12c với quan hệ, cả khoảng tồn tại lẫn giá trị. Biên đầu theo Chương thì chắc ở mọi cảnh
// của Chương đó, theo cảnh thì chỉ ở cảnh đó.
#[test]
fn an_open_end_lasts_through_the_chapter_it_starts_in() {
    let f = Case::new();
    let unsure = "uncertain_boundary";
    let id = f.edge("đang giữ", CHA, THU, &[(f.e(12), Edge::Unknown)]);
    let existence = |unit| f.holders(unit).first().map(|r| r.status);
    for unit in [f.u(12), f.us(12, 1), f.us(12, 2)] {
        assert_eq!(existence(unit), Some(RelationStatus::InEffect), "{unit:?}");
    }
    assert_eq!(existence(f.u(11)), None);
    let undetermined = Some(RelationStatus::Undetermined(unsure));
    assert_eq!(existence(f.u(13)), undetermined);
    f.spans(id, &[(f.es(12, 1), Edge::Unknown)]);
    assert_eq!(existence(f.us(12, 1)), Some(RelationStatus::InEffect));
    assert_eq!(existence(f.u(12)), undetermined);

    f.spans(id, &[]);
    f.between(id, f.u(12), Unknown, COAT).unwrap();
    f.held(f.u(12), CHA, Some(COAT));
    f.held(f.us(12, 2), CHA, Some(COAT));
    assert_eq!(f.holders(f.u(13))[0].value, Status::Undetermined(unsure));
}

// Nghiệm thu P-M68: 3
#[test]
fn chapter_end_covers_every_scene() {
    let f = Case::new();
    f.letter();
    f.held(f.us(8, 2), CHA, None);
}

// Nghiệm thu P-M68: 4
#[test]
fn scene_end_stops_after_that_scene() {
    let f = Case::new();
    f.edge("đang giữ", CHA, THU, &[(f.e(1), f.es(8, 1))]);
    f.held(f.us(8, 1), CHA, None);
    assert_eq!(f.holders(f.us(8, 2)), []);
}

// Nghiệm thu P-M68: 5
#[test]
fn moving_a_chapter_rewrites_nothing() {
    let f = Case::new();
    f.letter();
    let before = f.rows();
    assert_eq!(before.len(), 2);
    f.move_before(12, 9);
    f.held(f.u(8), CHA, None);
    assert_eq!(f.holders(f.u(12)), []);
    for n in [9, 10, 11, 13] {
        f.held(f.u(n), SAU, Some(BOAT));
    }
    f.held(f.u(14), HANH, None);
    assert_eq!(f.rows(), before);
}

// Nghiệm thu P-M68: 6
#[test]
fn two_holders_are_flagged_from_both_profiles() {
    let f = Case::new();
    f.letter();
    f.edge("đang giữ", BA, THU, &[(f.es(12, 1), f.es(12, 2))]);
    let found = f.holders(f.us(12, 1));
    assert_eq!(others(&found), [f.p[SAU], f.p[BA]]);
    assert!(found.iter().all(|r| r.conflicting));
    // Cờ quá số lượng không lẫn vào kết quả của giá trị.
    assert_eq!(found[0].value, val(BOAT));
    for p in [BA, SAU] {
        let found = f.all(p, f.us(12, 1));
        assert_eq!(others(&found), [f.p[THU]]);
        assert!(found[0].conflicting);
    }
    assert!(!f.all(SAU, f.u(11))[0].conflicting);
    // Chủ sở hữu là loại khác nên không bị kéo theo.
    assert!(!f.all(CHA, f.us(12, 1))[0].conflicting);
}

// Nghiệm thu P-M68: 7
#[test]
fn spans_are_united_not_merged() {
    let f = Case::new();
    let spans = [(f.e(7), f.e(9)), (f.e(1), f.e(3))];
    f.edge("đang giữ", CHA, THU, &spans);
    f.held(f.u(2), CHA, None);
    f.held(f.u(8), CHA, None);
    assert_eq!(f.holders(f.u(5)), []);
}

// Nghiệm thu P-M68: 8. Kề bên: một khoảng chắc chắn thắng khoảng chưa rõ.
#[test]
fn unplaced_bounds_have_three_reasons() {
    let f = Case::new();
    let id = f.edge("đang giữ", CHA, THU, &[(f.e(1), Edge::Unknown)]);
    let status = |n| {
        let found = f.holders(f.u(n));
        found.first().map(|r| r.status)
    };
    use RelationStatus::*;
    assert_eq!(status(5), Some(Undetermined("uncertain_boundary")));
    f.spans(id, &[(f.e(1), f.e(10))]);
    f.archive_chapter(10);
    assert_eq!(status(5), Some(Undetermined("boundary_missing")));
    f.spans(id, &[(Edge::World(1.0), Edge::World(9.0))]);
    assert_eq!(status(5), Some(Undetermined("world_time")));
    f.spans(id, &[(Edge::World(1.0), Edge::Ongoing)]);
    assert_eq!(status(5), Some(Undetermined("world_time")));
    f.spans(id, &[(f.e(1), Edge::Unknown), (f.e(4), f.e(6))]);
    assert_eq!(status(5), Some(InEffect));
}

// Nghiệm thu P-M68: 9
#[test]
fn undirected_without_span_covers_the_story() {
    let f = Case::new();
    f.edge("kết nghĩa", CHA, SAU, &[]);
    for (p, other) in [(CHA, SAU), (SAU, CHA)] {
        for unit in [f.u(1), f.us(8, 2), f.u(14)] {
            let found = f.all(p, unit);
            assert_eq!(others(&found), [f.p[other]]);
            assert_eq!(found[0].status, RelationStatus::InEffect);
            assert_eq!(found[0].direction, Direction::Both);
        }
    }
}

// Nghiệm thu P-M68: 10. Cả hai cách ghi.
#[test]
fn value_must_start_inside_existence() {
    let f = Case::new();
    let sau = f.letter();
    let before = f.rows();
    fails(f.from(sau, f.u(5), BOAT), "input.invalid", "start");
    let result = f.between(sau, f.u(5), f.u(10), BOAT);
    fails(result, "input.invalid", "start");
    fails(f.from(sau, f.u(14), BOAT), "input.invalid", "start");
    assert_eq!(f.rows(), before);
}

// Nghiệm thu P-M68: 11
#[test]
fn value_is_kept_when_existence_is_uncertain() {
    let f = Case::new();
    let id = f.edge("đang giữ", CHA, THU, &[(f.e(1), Edge::Unknown)]);
    let state = f.from(id, f.u(5), BOAT).unwrap();
    let found = f.holders(f.u(6));
    let reason = RelationStatus::Undetermined("uncertain_boundary");
    assert_eq!(found[0].status, reason);
    assert_eq!(found[0].value, val(BOAT));
    assert_eq!(found[0].state_ids, [state]);
}

// Nghiệm thu P-M68: 12. Kề bên: `null` là tác giả chưa quyết.
#[test]
fn overlapping_values_conflict_on_the_value_only() {
    let f = Case::new();
    let id = f.edge("đang giữ", CHA, THU, &[]);
    let a = f.between(id, f.u(2), f.u(6), COAT).unwrap();
    let b = f.between(id, f.u(4), Ongoing, BOAT).unwrap();
    let found = f.holders(f.u(5));
    assert_eq!(found[0].value, Status::Conflict);
    assert_eq!(found[0].status, RelationStatus::InEffect);
    assert!(!found[0].conflicting);
    let mut ids = [a, b];
    ids.sort_unstable();
    assert_eq!(found[0].state_ids, ids);
    f.held(f.u(6), CHA, Some(BOAT));
    f.from(id, f.u(9), "null").unwrap();
    let undecided = Status::Undetermined("author_undecided");
    assert_eq!(f.holders(f.u(9))[0].value, undecided);
}

// Nghiệm thu P-M68: 13
#[test]
fn shrinking_existence_hides_but_keeps_values() {
    let f = Case::new();
    let sau = f.letter();
    let before = f.rows();
    f.spans(sau, &[(f.e(9), f.e(11))]);
    assert_eq!(f.holders(f.u(12)), []);
    f.held(f.u(11), SAU, Some(COAT));
    assert_eq!(f.rows(), before);
    f.spans(sau, &[(f.e(9), f.e(13))]);
    f.goal();
}

// Nghiệm thu P-M68: 14. Kề bên: một đầu Lưu trữ, ID không có trong ngữ cảnh.
#[test]
fn archived_relations_are_neither_read_nor_written() {
    let f = Case::new();
    let sau = f.letter();
    let before = f.rows();
    let gone = |id| {
        for result in [
            f.from(id, f.u(10), BOAT),
            f.between(id, f.u(10), Ongoing, BOAT),
        ] {
            assert_eq!(result.unwrap_err().code, "notfound.object");
        }
    };
    set_archived(&f.v, f.c.0, sau, OpId::new(), true, 5).unwrap();
    assert_eq!(f.holders(f.u(10)), []);
    gone(sau);
    set_archived(&f.v, f.c.0, sau, OpId::new(), false, 6).unwrap();
    f.goal();
    f.archive_object(f.p[SAU]);
    assert_eq!(f.holders(f.u(10)), []);
    gone(sau);
    gone(Uuid::new_v4());
    assert_eq!(f.rows(), before);
}

// Nghiệm thu P-M68: 15
#[test]
fn merged_profile_id_reads_the_current_profile() {
    let f = Case::new();
    f.letter();
    f.edge("đang giữ", BA, THU, &[(f.es(12, 1), f.es(12, 2))]);
    merge_profiles_with_hooks(
        &f.v,
        OpId::new(),
        f.p[SAU],
        f.p[HANH],
        5,
        &[
            &RelationMerge(&WikiReadProvider),
            &FactsMerge(&f.order, &WikiReadProvider),
        ],
    )
    .unwrap();
    for unit in [f.u(11), f.us(12, 1), f.u(14)] {
        let old = f.all(SAU, unit);
        assert_eq!(others(&old), [f.p[THU]]);
        assert_eq!(old, f.all(HANH, unit));
    }
    assert!(f.all(SAU, f.us(12, 1))[0].conflicting);
}

// Nghiệm thu P-M68: 16. Cả đọc và hai cách ghi.
#[test]
fn switched_off_features_are_named() {
    let f = Case::new();
    let sau = f.letter();
    for key in ["wiki.time", "wiki.rel", "tl.lin"] {
        f.feature(key, false);
        fails(f.at(f.p[THU], f.u(9), During, None), "module.off", key);
        fails(f.from(sau, f.u(9), BOAT), "module.off", key);
        let result = f.between(sau, f.u(9), Ongoing, BOAT);
        fails(result, "module.off", key);
        f.feature(key, true);
    }
    f.goal();
}

// Nghiệm thu P-M68: 17
#[test]
fn undirected_limit_counts_both_ends() {
    let f = Case::new();
    const SON: usize = 5;
    f.edge("vợ chồng", SON, HANH, &[(f.e(2), f.e(4))]);
    f.edge("vợ chồng", BA, SON, &[(f.e(5), f.e(7))]);
    assert!(!f.all(SON, f.u(4))[0].conflicting);
    // Thứ tự mới 1, 2, 3, 5, 4, 6, 7: hai khoảng chồng nhau ở Chương 5 và 4.
    f.move_before(5, 4);
    for unit in [f.u(5), f.u(4)] {
        let found = f.all(SON, unit);
        assert_eq!(others(&found), [f.p[HANH], f.p[BA]]);
        assert!(found.iter().all(|r| r.conflicting));
        for p in [HANH, BA] {
            let found = f.all(p, unit);
            assert_eq!(others(&found), [f.p[SON]]);
            assert!(found[0].conflicting);
        }
    }
    assert!(!f.all(HANH, f.u(3))[0].conflicting);
    assert!(!f.all(BA, f.u(6))[0].conflicting);
}

// Nghiệm thu P-M68: 18
#[test]
fn recording_from_cuts_or_replaces() {
    let f = Case::new();
    let id = f.edge("đang giữ", CHA, THU, &[]);
    let other = f.edge("sở hữu", CHA, THU, &[]);
    let kept = f.from(other, f.u(10), COAT).unwrap();
    let a = f.from(id, f.u(9), COAT).unwrap();
    let b = f.from(id, f.u(11), BOAT).unwrap();
    f.held(f.u(10), CHA, Some(COAT));
    f.held(f.u(11), CHA, Some(BOAT));
    assert_eq!(f.from(id, f.u(9), r#""gửi Hạnh""#).unwrap(), a);
    assert_eq!(f.rows().len(), 3);
    f.held(f.u(10), CHA, Some(r#""gửi Hạnh""#));
    f.held(f.u(11), CHA, Some(BOAT));
    // Ghi xen vào trước thì dừng ở đầu kế tiếp, không đụng quan hệ khác.
    let c = f.from(id, f.u(7), BOAT).unwrap();
    assert_eq!(f.holders(f.u(8))[0].state_ids, [c]);
    assert_eq!(f.holders(f.u(9))[0].state_ids, [a]);
    assert_eq!(f.holders(f.u(14))[0].state_ids, [b]);
    let owner = f.at(f.p[CHA], f.u(14), During, Some(f.type_id("sở hữu")));
    assert_eq!(owner.unwrap()[0].state_ids, [kept]);
}

// Nghiệm thu P-M68: 19
#[test]
fn profile_outside_the_story_has_no_relations() {
    let f = Case::new();
    f.letter();
    let found = f.at(Uuid::new_v4(), f.u(9), During, None);
    assert_eq!(found.unwrap(), []);
    // Mốc tra không có vẫn là lỗi, không lẫn với danh sách trống.
    let missing = f.at(f.p[THU], Chapter(ChapterId(Uuid::new_v4())), During, None);
    assert_eq!(missing.unwrap_err().code, "notfound.object");
    assert_eq!(f.all(THU, f.u(9)).len(), 2);
}

// Kề bên Bất biến 6: giá trị sai dạng và cuối không sau đầu, như dữ kiện.
#[test]
fn bad_values_and_bounds_write_nothing() {
    let f = Case::new();
    let id = f.edge("đang giữ", CHA, THU, &[]);
    fails(f.from(id, f.u(2), "{"), "input.invalid", "value");
    fails(f.between(id, f.u(3), f.u(3), COAT), "input.invalid", "end");
    fails(f.from(id, Unknown, COAT), "input.invalid", "start");
    fails(f.from(id, World, COAT), "input.invalid", "start");
    assert_eq!(f.rows(), Vec::<Vec<Cell>>::new());
    f.between(id, Unknown, f.u(3), COAT).unwrap();
    let uncertain = Status::Undetermined("uncertain_boundary");
    assert_eq!(f.holders(f.u(2))[0].value, uncertain);
    assert_eq!(f.rows().len(), 1);
}

// Kề bên Bất biến 5: đếm ở đầu nguồn, và đúng bằng giới hạn thì chưa quá.
#[test]
fn source_limit_is_counted_at_the_source() {
    let f = Case::new();
    let kind = CreateRelationType {
        scope_id: f.s.0,
        family_no: Some(8),
        name: "đi theo".into(),
        from_types: vec![],
        to_types: vec![],
        half_edge: false,
        directed: true,
        inverse_name: None,
        max_count: Some(2),
        max_side: Some("source".into()),
        variants: None,
        important: false,
        must_coexist: false,
        acyclic: false,
        transitive: false,
        min_age_gap: None,
    };
    create_relation_type(&f.v, kind, 3).unwrap();
    // Khoảng theo cảnh không bị M3 chặn lúc ghi.
    let scenes = |a, b| [(f.es(12, a), f.es(12, b))];
    f.edge("đi theo", CHA, HANH, &scenes(1, 2));
    f.edge("đi theo", CHA, SAU, &scenes(1, 2));
    f.edge("đi theo", CHA, BA, &scenes(2, 2));
    f.edge("đi theo", SAU, HANH, &scenes(1, 2));
    f.edge("đi theo", BA, HANH, &scenes(1, 2));
    let flags = |p, scene| -> Vec<bool> {
        let found = f.all(p, f.us(12, scene));
        found.iter().map(|r| r.conflicting).collect()
    };
    assert_eq!(flags(CHA, 1), [false, false]);
    assert_eq!(flags(CHA, 2), [true, true, true]);
    // Hạnh là đích của ba quan hệ, nhưng chỉ Cha Hạnh vượt giới hạn ở đầu nguồn.
    assert_eq!(flags(HANH, 1), [false, false, false]);
    assert_eq!(flags(HANH, 2), [true, false, false]);
}

/// Đếm số lượt hỏi `relations_of` theo hồ sơ.
struct Counted(std::cell::RefCell<Vec<Uuid>>);
impl RelationProvider<Transaction<'_>> for Counted {
    fn relations_of(
        &self,
        tx: &Transaction,
        q: RelationsOfRequest,
    ) -> Result<Vec<RelationItem>, AppError> {
        self.0.borrow_mut().push(q.profile_id);
        RelationReader(&WikiReadProvider).relations_of(tx, q)
    }
    fn relation_get(
        &self,
        tx: &Transaction,
        q: RelationGetRequest,
    ) -> Result<RelationGetResult, AppError> {
        RelationReader(&WikiReadProvider).relation_get(tx, q)
    }
    fn types_list(
        &self,
        tx: &Transaction,
        q: TypesListRequest,
    ) -> Result<Vec<RelationType>, AppError> {
        RelationReader(&WikiReadProvider).types_list(tx, q)
    }
}

// Nghiệm thu P-M68, Hợp đồng: mỗi hồ sơ ở đầu bị giới hạn chỉ hỏi một lần.
#[test]
fn each_limited_profile_is_read_once() {
    let f = Case::new();
    f.letter();
    let rel = Counted(Default::default());
    let read = |p: usize| {
        rel.0.borrow_mut().clear();
        f.v.write(DbFile::Workspace, |tx| {
            let (order, profile) = (&f.order, f.p[p]);
            relations_at(tx, order, &rel, f.c, profile, f.u(3), During, None)
        })
        .unwrap();
        rel.0.borrow().clone()
    };
    // Cha Hạnh vừa sở hữu vừa giữ lá thư.
    assert_eq!(read(CHA), [f.p[CHA], f.p[THU]]);
    assert_eq!(read(THU), [f.p[THU]]);
}

// Nghiệm thu P-G05: Hợp đồng. Hai cách xét khoảng của M3 và M7 ứng nhau ở Chương một đơn vị.
#[test]
fn family_and_facts_agree_on_every_single_unit_chapter() {
    let f = Case::new();
    const SON: usize = 5;
    let id = f.edge("vợ chồng", SON, HANH, &[]);
    let world = || Edge::World(1.0);
    let cases = [
        vec![],
        vec![(f.e(5), f.e(7))],
        vec![(f.e(5), Edge::Ongoing)],
        vec![(f.e(5), Edge::Unknown)],
        vec![(Edge::Unknown, f.e(7))],
        vec![(Edge::Unknown, Edge::Ongoing)],
        vec![(world(), Edge::Ongoing)],
        vec![(f.e(5), Edge::World(9.0))],
        vec![(f.es(8, 2), f.es(12, 1))],
        vec![(f.e(2), f.e(3)), (f.e(10), f.e(11))],
        vec![(f.e(2), f.e(3)), (Edge::Unknown, Edge::Unknown)],
        vec![(f.e(2), f.e(3)), (f.e(10), Edge::Unknown)],
    ];
    for spans in cases {
        f.spans(id, &spans);
        // Chương 8 và 12 có hai cảnh: M3 tính «ở bất kỳ cảnh nào», khác M7 có chủ ý.
        for n in (1..=14).filter(|n| ![8, 12].contains(n)) {
            let kin =
                f.v.write(DbFile::Workspace, |tx| {
                    let (wiki, ego) = (WikiReadProvider, f.p[SON]);
                    kinship(
                        tx,
                        &wiki,
                        &f.order,
                        f.c.0,
                        ego,
                        Some(f.ch[n - 1]),
                        |_, _| None,
                    )
                })
                .unwrap();
            let family = match &kin[..] {
                [] => None,
                [k] if k.former => None,
                [k] => Some(k.certain),
                _ => panic!("one marriage, {} people", kin.len()),
            };
            let facts = f.all(SON, f.u(n));
            let facts = facts.first().map(|r| r.status == RelationStatus::InEffect);
            assert_eq!(family, facts, "{spans:?} at {n}");
        }
    }
}

// Nghiệm thu P-G05: 5. Cờ quá số lượng chỉ đếm cha mẹ ruột, nhìn từ cả hai đầu.
#[test]
fn adoptive_parents_are_not_counted_as_too_many() {
    let f = Case::new();
    const SON: usize = 5;
    // Khoảng theo cảnh không bị M3 chặn lúc ghi, nên dựng được người con có ba cha mẹ ruột.
    let parent = |p: usize, scenes: (usize, usize), variant: Option<&str>| {
        f.clock.set(f.clock.get() + 1);
        let r = Relation {
            id: Uuid::new_v4(),
            context: f.c.0,
            type_id: f.type_id("cha/mẹ của"),
            source: f.p[p],
            target: f.p[HANH],
            note: None,
            variant: variant.map(Into::into),
            important: None,
            spans: vec![span(&(f.es(12, scenes.0), f.es(12, scenes.1)))],
        };
        create_relation(&f.v, &WikiReadProvider, &r, f.clock.get()).unwrap();
    };
    parent(CHA, (1, 2), None);
    parent(BA, (1, 2), Some("ruột"));
    parent(SAU, (1, 2), Some("nuôi"));
    parent(SON, (2, 2), None);
    let flags = |p, scene| -> Vec<bool> {
        let found = f.all(p, f.us(12, scene));
        found.iter().map(|r| r.conflicting).collect()
    };
    assert_eq!(flags(HANH, 1), [false, false, false]);
    assert_eq!(flags(CHA, 1), [false]);
    assert_eq!(flags(SAU, 1), [false]);
    assert_eq!(flags(HANH, 2), [true, true, false, true]);
    assert_eq!(flags(CHA, 2), [true]);
    assert_eq!(flags(SAU, 2), [false]);
}

fn before() -> rel::Span {
    rel::Span {
        id: Uuid::new_v4(),
        period: Period::BeforeStory,
        note: None,
    }
}

// Nghiệm thu P-G06: 7, và 4 ở vế M7.
#[test]
fn a_relation_before_the_story_is_never_in_effect() {
    let f = Case::new();
    const SON: usize = 5;
    let first = f.edge("vợ chồng", SON, HANH, &[]);
    let second = f.edge("vợ chồng", SON, SAU, &[]);
    replace_spans(&f.v, f.c.0, first, &[before()]).unwrap();
    for n in [1, 8, 14] {
        let found = f.all(SON, f.u(n));
        let seen: Vec<_> = found.iter().map(|r| r.relation_id).collect();
        assert_eq!(seen, [second]);
        assert!(!found[0].conflicting);
        assert!(f.all(HANH, f.u(n)).is_empty());
    }
    fails(f.from(first, f.u(1), COAT), "input.invalid", "start");
    let later = span(&(f.e(10), Edge::Ongoing));
    replace_spans(&f.v, f.c.0, first, &[before(), later]).unwrap();
    assert_eq!(f.all(SON, f.u(9)).len(), 1);
    // Nối lại ở Chương 10 thì thành hai vợ: ghi được, M7 vẫn đánh dấu để xem lại (ca 8d).
    let both = f.all(SON, f.u(10));
    assert_eq!(both.len(), 2);
    assert!(both.iter().all(|r| r.conflicting));
}
