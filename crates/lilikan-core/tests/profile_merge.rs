//! Nghiệm thu P-M57 và các ca gộp hồ sơ, kho thật của P-M63 qua API công khai của ba mô-đun.
#![cfg(test)]

use lilikan_core::{
    common::{error::AppError, id::*},
    contracts::{profile_merge::*, timeline::v1::*},
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n2_library::*,
        n6_framework::configuration::*,
    },
    modules::{
        m02_wiki::{WikiReadProvider, lifecycle::*, profile::*},
        m03_rel::*,
        m04_tl::TimelineReadProvider,
        m07_facts::{self as facts, Facts, Phase, Status},
    },
};
use rusqlite::{Transaction, params};
use serde_json::{Value, json};
use uuid::Uuid;
const A: &str = r#""chèo đò""#;
const B: &str = r#""buôn ghe""#;
struct Dir(std::path::PathBuf);
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
struct Case {
    timeline: Order,
    v: Vault,
    dir: Dir,
    s: StoryId,
    c: ContextId,
    p: [Uuid; 5],
    ch: [ChapterId; 14],
}
impl Case {
    fn new() -> Self {
        let dir = Dir(std::env::temp_dir().join(Uuid::new_v4().to_string()));
        let v = Vault::open(&dir.0).unwrap();
        let s = lib_story_create(&v, LibStoryCreateReq { op_id: OpId::new() }, 1)
            .unwrap()
            .story_id;
        let c = lib_story_get(&v, LibStoryGetReq { story_id: s })
            .unwrap()
            .context_id;
        let ch = std::array::from_fn(|n| {
            // N2 mở lại Chương cuối nếu còn trống.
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
            v.write(DbFile::Workspace, |tx| {
                tx.execute(
                    "UPDATE chapters SET title=? WHERE chapter_id=?",
                    params![format!("Chương {n}"), id.to_bytes()],
                )?;
                Ok(())
            })
            .unwrap();
            id
        });
        assert_eq!(
            ch.iter().collect::<std::collections::BTreeSet<_>>().len(),
            14
        );
        let mut f = Self {
            timeline: Order(ch[3], Uuid::new_v4(), Default::default()),
            v,
            dir,
            s,
            c,
            p: [Uuid::nil(); 5],
            ch,
        };
        f.v.write(DbFile::Workspace, |tx| {
            lilikan_core::foundation::n1_vault::object_registry::create_object(
                tx,
                f.timeline.1,
                "tl_scene",
                Some(s.0),
                1,
            )
        })
        .unwrap();
        for key in ["wiki.prof", "wiki.rel", "tl.lin", "wiki.time"] {
            f.feature(key, true);
        }
        f.p = ["Ông lái đò", "Lão Lục", "Hạnh", "X", "Y"].map(|title| {
            create_profile(
                &f.v,
                &NewProfile {
                    op_id: OpId::new(),
                    scope_id: s.0,
                    title,
                    type_codes: &["character"],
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
    fn edge(&self, name: &str, a: usize, b: usize, range: Option<(usize, usize)>) -> Uuid {
        self.edge_as(Uuid::new_v4(), name, a, b, range)
    }
    fn edge_as(
        &self,
        id: Uuid,
        name: &str,
        a: usize,
        b: usize,
        range: Option<(usize, usize)>,
    ) -> Uuid {
        let type_id = self
            .v
            .read(DbFile::Workspace, |c| {
                Ok(Uuid::from_bytes(c.query_row(
                    "SELECT type_id FROM rel_types WHERE name=?",
                    [name],
                    |r| r.get(0),
                )?))
            })
            .unwrap();
        create_relation(
            &self.v,
            &WikiReadProvider,
            &Relation {
                id,
                context: self.c.0,
                type_id,
                source: self.p[a],
                target: self.p[b],
                note: None,
                variant: None,
                important: None,
                spans: range.map(|(a, b)| self.span(a, b)).into_iter().collect(),
            },
            3,
        )
        .unwrap()
    }
    fn span(&self, a: usize, b: usize) -> Span {
        Span {
            id: Uuid::new_v4(),
            period: Period::Between {
                start: Bound::Chapter(self.ch[a].0),
                end: Bound::Chapter(self.ch[b].0),
            },
            note: None,
            end_reason: None,
        }
    }
    fn check(&self, id: Uuid, a: usize, b: usize, state: &str) {
        let found = self
            .v
            .read(DbFile::Workspace, |c| {
                let mut q = c.prepare(
                    "SELECT 1 FROM rel_relations JOIN objects ON relation_id=object_id
                WHERE relation_id=? AND source_id=? AND target_id=? AND lifecycle=?",
                )?;
                Ok(q.exists(params![
                    id.as_bytes(),
                    self.p[a].as_bytes(),
                    self.p[b].as_bytes(),
                    state
                ])?)
            })
            .unwrap();
        assert!(found, "{a} {b} {state}")
    }
    fn facts<T>(&self, p: usize, run: impl FnOnce(Facts) -> T) -> T {
        self.v
            .write(DbFile::Workspace, |tx| {
                Ok(run(Facts {
                    tx,
                    timeline: &self.timeline,
                    wiki: &WikiReadProvider,
                    context_id: self.c,
                    profile_id: self.p[p],
                    attribute_code: "job",
                }))
            })
            .unwrap()
    }
    fn fact(&self, p: usize, n: usize, value: &str) -> Uuid {
        self.facts(p, |f| {
            f.record_from(OpId::new(), value, facts::Bound::Chapter(self.ch[n]), 4)
                .unwrap()
                .fact_id
        })
    }
    fn at(&self, p: usize, n: usize) -> Status {
        self.facts(p, |f| {
            f.state_at(facts::Bound::Chapter(self.ch[n]), Phase::During)
                .unwrap()
                .status
        })
    }
    fn row(&self, id: Uuid, p: usize, end: Option<usize>) {
        let found = self
            .v
            .read(DbFile::Workspace, |c| {
                let mut q = c.prepare(
                    "SELECT 1 FROM moc_fact_states WHERE fact_id=? AND profile_id=?
                AND end_chapter_id IS ? AND end_mode=?",
                )?;
                let mode = if end.is_some() { "chapter" } else { "ongoing" };
                Ok(q.exists(params![
                    id.as_bytes(),
                    self.p[p].as_bytes(),
                    end.map(|i| self.ch[i].to_bytes()),
                    mode
                ])?)
            })
            .unwrap();
        assert!(found, "fact {p} {end:?}")
    }
    fn merge(&self, a: usize, b: usize, op: OpId) -> Uuid {
        self.outcome(a, b, op).merge_id
    }
    fn go(&self) -> Uuid {
        self.merge(0, 1, OpId::new())
    }
    fn undo(&self, id: Uuid) -> Result<(), AppError> {
        undo_merge_with_hooks(
            &self.v,
            id,
            6,
            &[
                &RelationMerge(&WikiReadProvider),
                &facts::FactsMerge(&self.timeline),
            ],
        )
    }
    fn log(&self, id: Uuid) -> Value {
        let raw: String = self
            .v
            .read(DbFile::Workspace, |c| {
                Ok(c.query_row(
                    "SELECT moved_links FROM wiki_merges WHERE merge_id=?",
                    [id.as_bytes()],
                    |r| r.get(0),
                )?)
            })
            .unwrap();
        serde_json::from_str(&raw).unwrap()
    }
}
/// Danh sách cần xem chỉ gồm quan hệ, đúng dạng ghi trong nhật ký.
fn relations(ids: &[Uuid]) -> Value {
    ids.iter()
        .map(|id| json!({"kind": "relation", "id": id}))
        .collect()
}
// Nghiệm thu P-M57: 1
#[test]
fn reopen_and_restore() {
    let f = Case::new();
    let r = f.edge("sư phụ của", 0, 2, None);
    let x = f.edge("kính trọng", 0, 2, None);
    let y = f.edge("kính trọng", 1, 2, None);
    let a = f.fact(0, 3, A);
    f.fact(1, 8, B);
    let id = f.go();
    let f = f.reopen();
    f.check(r, 1, 2, "active");
    f.check(x, 1, 2, "archived");
    f.check(y, 1, 2, "active");
    f.row(a, 1, Some(8));
    assert_eq!(f.at(1, 5), Status::Value(json!("chèo đò")));
    assert_eq!(f.at(1, 9), Status::Value(json!("buôn ghe")));
    f.undo(id).unwrap();
    let f = f.reopen();
    f.check(r, 0, 2, "active");
    f.check(x, 0, 2, "active");
    f.row(a, 0, None);
}
// Nghiệm thu P-M57: 2
#[test]
fn identity() {
    let f = Case::new();
    let r = f.edge("là một với", 0, 1, None);
    let id = f.go();
    f.check(r, 1, 1, "archived");
    f.undo(id).unwrap();
    f.check(r, 0, 1, "active");
}
// Nghiệm thu P-M57: 3, 14
fn mentor(cycle: bool) {
    let f = Case::new();
    // Quá số sư phụ chỉ nhắc (P-G06), nên vế quá số dùng loại vẫn chặn.
    let (name, a, b) = if cycle {
        ("sư phụ của", 1, 3)
    } else {
        ("chỉ huy trực tiếp", 4, 1)
    };
    let r = f.edge(name, 3, 0, None);
    let t = f.edge(name, a, b, None);
    let id = f.go();
    f.check(r, 3, 1, "active");
    f.check(t, a, b, "active");
    assert_eq!(f.log(id)["needs_review"], relations(&[r]));
}
#[test]
fn limit() {
    mentor(false)
}
#[test]
fn cycle() {
    mentor(true)
}
// Nghiệm thu P-M57: 4,18
fn periods(name: &str, half: bool) {
    let f = Case::new();
    let r = f.edge(name, 0, 2, Some((1, 3)));
    let t = f.edge(name, 1, 2, Some((5, 7)));
    let id = f.go();
    f.check(r, 1, 2, "active");
    f.check(t, 1, 2, "active");
    assert_eq!(
        f.log(id)["needs_review"],
        if half { relations(&[r]) } else { json!([]) }
    );
}
#[test]
fn directed() {
    periods("trung thành với", false)
}
#[test]
fn half_edge() {
    periods("kính trọng", true)
}
// Nghiệm thu P-M57: 5
#[test]
fn conflict() {
    let f = Case::new();
    f.scene();
    f.fact(1, 3, B);
    f.go();
    assert_eq!(f.at(1, 3), Status::Conflict);
    f.facts(1, |x| {
        assert_eq!(
            x.record_from(OpId::new(), A, facts::Bound::Chapter(f.ch[3]), 8)
                .unwrap_err()
                .code,
            "input.invalid"
        )
    })
}
// Nghiệm thu P-M57: 6
#[test]
fn chain() {
    let f = Case::new();
    let x = f.fact(0, 3, A);
    let i = f.go();
    f.row(x, 1, None);
    let j = f.merge(1, 2, OpId::new());
    f.row(x, 2, None);
    f.undo(j).unwrap();
    f.row(x, 1, None);
    f.undo(i).unwrap();
    f.row(x, 0, None);
}
// Nghiệm thu P-M57: 7
#[test]
fn changed() {
    let f = Case::new();
    let r = f.edge("kính trọng", 0, 2, None);
    let a = f.fact(0, 3, A);
    let i = f.go();
    replace_spans(&f.v, f.c.0, r, &[f.span(1, 3)]).unwrap();
    assert_eq!(f.undo_observed(i, a).unwrap_err().code, "conflict.state");
    f.row(a, 1, None);
    f.check(r, 1, 2, "active");
    assert_eq!(resolve_profile(&f.v, f.p[0]).unwrap(), f.p[1]);
}
// Nghiệm thu P-M57: 8
#[test]
fn added() {
    let f = Case::new();
    let r = f.edge("kính trọng", 0, 2, None);
    let a = f.fact(0, 3, A);
    let i = f.go();
    f.check(r, 1, 2, "active");
    let t = f.edge("kính trọng", 1, 3, None);
    let b = f.facts(1, |mut x| {
        x.attribute_code = "other";
        x.record_from(OpId::new(), B, facts::Bound::Chapter(f.ch[8]), 8)
            .unwrap()
            .fact_id
    });
    f.undo_observed(i, a).unwrap();
    f.row(a, 0, None);
    f.row(b, 1, None);
    f.check(r, 0, 2, "active");
    f.check(t, 1, 3, "active");
}
// Nghiệm thu P-M57: 12
#[test]
fn no_order() {
    let f = Case::new();
    let a = f.fact(0, 3, A);
    f.fact(1, 8, B);
    f.feature("tl.lin", false);
    f.go();
    f.row(a, 1, None);
}
// Nghiệm thu P-M57: 13
#[test]
fn features_off() {
    let f = Case::new();
    let r = f.edge("kính trọng", 0, 2, None);
    let a = f.fact(0, 3, A);
    f.fact(1, 8, B);
    f.feature("wiki.rel", false);
    f.feature("wiki.time", false);
    f.go();
    f.check(r, 1, 2, "active");
    f.row(a, 1, Some(8));
}
// Nghiệm thu P-M57: 15
#[test]
fn retry() {
    let f = Case::new();
    f.edge("là một với", 0, 1, None);
    let r = f.edge("chỉ huy trực tiếp", 3, 0, None);
    f.edge("chỉ huy trực tiếp", 4, 1, None);
    let first = f.outcome(0, 1, OpId::new());
    let i = first.merge_id;
    let counts = f.counts();
    assert_eq!(first, f.outcome(0, 1, OpId(i)));
    assert_eq!(json!(first.needs_review), relations(&[r]));
    assert_eq!(counts, f.counts());
    assert_eq!(f.log(i)["needs_review"], relations(&[r]));
    assert_eq!(
        f.v.read(DbFile::Workspace, |c| Ok(c.query_row(
            "SELECT count(*) FROM archive_ops",
            [],
            |r| r.get::<_, i64>(0)
        )?))
        .unwrap(),
        1
    );
}
// Nghiệm thu P-M57: 16
#[test]
fn nearest() {
    let f = Case::new();
    let a = f.fact(1, 3, A);
    f.fact(0, 5, B);
    f.fact(0, 8, A);
    let i = f.go();
    f.row(a, 1, Some(5));
    f.undo(i).unwrap();
    f.row(a, 1, None);
}
// Nghiệm thu P-M57: 17, hàng trùng là hồi quy, xanh trên mã cũ. Hàng khác phải chuyển.
#[test]
fn identical() {
    let f = Case::new();
    let a = f.scene();
    let b = f.fact(1, 3, A);
    let x = f.facts(0, |mut t| {
        t.attribute_code = "other";
        t.record_from(OpId::new(), B, facts::Bound::Chapter(f.ch[8]), 4)
            .unwrap()
            .fact_id
    });
    let i = f.go();
    f.row(a, 0, None);
    f.row(b, 1, None);
    f.row(x, 1, None);
    f.undo(i).unwrap();
    f.row(a, 0, None);
    f.row(b, 1, None);
    f.row(x, 0, None);
}

// Giữ thứ tự thật của M4, đặt cảnh đầu vào đúng đơn vị kể của Chương 3.
struct Order(ChapterId, Uuid, std::cell::Cell<usize>);
impl TimelineProvider<Transaction<'_>> for Order {
    fn scenes_of_chapters(
        &self,
        _: &Transaction,
        _: ContextId,
        ids: &[ChapterId],
    ) -> Result<Vec<Uuid>, AppError> {
        Ok(ids
            .contains(&self.0)
            .then_some(self.1)
            .into_iter()
            .collect())
    }
    fn narrative_units(
        &self,
        tx: &Transaction,
        q: NarrativeUnitsRequest,
    ) -> Result<Vec<NarrativeUnit>, AppError> {
        self.2.set(self.2.get() + 1);
        let mut units = TimelineReadProvider.narrative_units(tx, q)?;
        for u in &mut units {
            if u.chapter_id == Some(self.0) {
                u.kind = NarrativeUnitKind::Scene;
                u.scene_id = Some(self.1);
            }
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
impl Case {
    fn scene(&self) -> Uuid {
        self.facts(0, |x| {
            x.record_from(OpId::new(), A, facts::Bound::Scene(self.timeline.1), 4)
                .unwrap()
                .fact_id
        })
    }
    fn counts(&self) -> [i64; 4] {
        self.v
            .read(DbFile::Workspace, |c| {
                Ok(c.query_row(
                    "SELECT (SELECT count(*) FROM archive_ops),(SELECT count(*) FROM core_events),
                     (SELECT count(*) FROM wiki_merges),(SELECT count(*) FROM wiki_redirects)",
                    [],
                    |r| Ok([r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?]),
                )?)
            })
            .unwrap()
    }
}
// Nghiệm thu P-M57: 2–4,18. Nhánh phụ, hai khoảng đảo thứ tự, khác ID và ghi chú.
#[test]
fn branch_archive() {
    let mut f = Case::new();
    let branch = ContextId::new();
    f.v.write(DbFile::Workspace, |tx| {
        tx.execute("INSERT INTO objects(object_id,kind,owner_part,owner_scope_id,
                                 created_utc_ms,updated_utc_ms)
             SELECT ?1,kind,owner_part,owner_scope_id,0,0 FROM objects WHERE object_id=?2",
             params![branch.to_bytes(),f.c.to_bytes()])?;
        tx.execute("INSERT INTO contexts(context_id,scope_id,parent_context_id,context_kind,created_utc_ms)
             VALUES(?,?,?,'branch',0)",
             params![branch.to_bytes(),f.s.to_bytes(),f.c.to_bytes()])?;
        Ok(())
    }).unwrap();
    let old = f.edge("kính trọng", 0, 4, None);
    let original = OpId::new();
    set_archived(&f.v, f.c.0, old, original, true, 3).unwrap();
    let direct = f.edge("là một với", 0, 1, None);
    f.c = branch;
    let a = f.edge("kính trọng", 0, 2, None);
    let b = f.edge("kính trọng", 1, 2, None);
    let mut span = f.span(1, 3);
    span.note = Some("ghi chú".into());
    replace_spans(&f.v, branch.0, a, &[span, f.span(5, 7)]).unwrap();
    replace_spans(&f.v, branch.0, b, &[f.span(5, 7), f.span(1, 3)]).unwrap();
    let u = f.edge("là một với", 0, 3, Some((1, 3)));
    let v = f.edge("là một với", 3, 1, Some((5, 7)));
    let id = f.go();
    f.check(old, 1, 4, "archived");
    f.check(a, 1, 2, "archived");
    f.check(b, 1, 2, "active");
    f.check(direct, 1, 1, "archived");
    f.check(u, 1, 3, "active");
    f.check(v, 3, 1, "active");
    assert_eq!(f.log(id)["needs_review"], relations(&[u]));
    assert_eq!(f.counts()[0], 3);
    f.undo(id).unwrap();
    f.check(old, 0, 4, "archived");
    f.check(a, 0, 2, "active");
    f.check(direct, 0, 1, "active");
    f.check(u, 0, 3, "active");
    assert_eq!(f.counts()[0], 5);
    assert!(
        f.v.read(DbFile::Workspace, |c| {
            Ok(
                c.prepare("SELECT 1 FROM archive_ops WHERE op_id=? AND root_object_id=?")?
                    .exists(params![original.to_bytes(), old.as_bytes()])?,
            )
        })
        .unwrap()
    );
}

// Nghiệm thu P-M57: 9. Đánh dấu ngoài giao dịch để phân biệt lỗi sớm với quay lui.
struct Fail<'a>(&'a std::cell::Cell<bool>, Uuid, Uuid);
impl ProfileMergeHook for Fail<'_> {
    fn part(&self) -> &'static str {
        "m07_moc"
    }
    fn survey(
        &self,
        _: &Transaction,
        _: Uuid,
        _: Uuid,
        _: &mut MergeSurvey,
    ) -> Result<(), AppError> {
        Ok(())
    }
    fn holdings(&self, _: &Transaction, _: Uuid) -> Result<Vec<&'static str>, AppError> {
        Ok(Vec::new())
    }
    fn merge(&self, tx: &Transaction, op: &ProfileMerge) -> Result<MergePart, AppError> {
        let changed: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM objects WHERE object_id=? AND lifecycle='archived')
             AND EXISTS(SELECT 1 FROM wiki_attribute_refs WHERE target_id=?)",
            params![self.1.as_bytes(), op.destination.as_bytes()],
            |r| r.get(0),
        )?;
        assert!(changed);
        assert_eq!(
            tx.execute(
                "UPDATE moc_fact_states SET profile_id=? WHERE fact_id=?",
                params![op.destination.as_bytes(), self.2.as_bytes()]
            )?,
            1
        );
        self.0.set(true);
        Err(AppError::new("conflict.state"))
    }
    fn undo(&self, _: &Transaction, _: &ProfileMerge, _: &Value) -> Result<(), AppError> {
        unreachable!()
    }
}
#[test]
fn rollback() {
    let f = Case::new();
    let a = f.edge("là một với", 0, 1, None);
    let b = f.fact(0, 3, A);
    f.v.write(DbFile::Workspace, |tx| {
        tx.execute(
            "INSERT OR IGNORE INTO wiki_sections(profile_id,section_code)
             VALUES (?,'appearance')",
            [f.p[2].as_bytes()],
        )?;
        tx.execute(
            "INSERT INTO wiki_attribute_defs(scope_id,attribute_code,name,value_kind,
                                             ref_kind,created_utc_ms)
             VALUES (?,'contact','Liên hệ','ref','wiki_profile',1)",
            [f.s.to_bytes()],
        )?;
        let id = Uuid::new_v4();
        tx.execute(
            "INSERT INTO wiki_attributes VALUES (?,?,'appearance','contact','[]',0,7)",
            params![id.as_bytes(), f.p[2].as_bytes()],
        )?;
        tx.execute(
            "INSERT INTO wiki_attribute_refs VALUES (?,0,?,'wiki_profile')",
            params![id.as_bytes(), f.p[0].as_bytes()],
        )?;
        Ok(())
    })
    .unwrap();
    let counts = f.counts();
    let hit = std::cell::Cell::new(false);
    let fail = Fail(&hit, a, b);
    let result = merge_profiles_with_hooks(
        &f.v,
        OpId::new(),
        f.p[0],
        f.p[1],
        5,
        &[&RelationMerge(&WikiReadProvider), &fail],
    );
    assert!(hit.get());
    assert_eq!(result.unwrap_err().code, "conflict.state");
    assert_eq!(counts, f.counts());
    assert_eq!(count_ref_uses(&f.v, f.p[0]).unwrap(), 1);
    f.check(a, 0, 1, "active");
    f.row(b, 0, None);
}
impl Case {
    fn outcome(&self, a: usize, b: usize, op: OpId) -> MergeOutcome {
        merge_profiles_with_hooks(
            &self.v,
            op,
            self.p[a],
            self.p[b],
            5,
            &[
                &RelationMerge(&WikiReadProvider),
                &facts::FactsMerge(&self.timeline),
            ],
        )
        .unwrap()
    }
}
// Nghiệm thu P-M57: 11. Thiếu điểm nối hoặc hàng sau phục hồi.
#[test]
fn unavailable() {
    let f = Case::new();
    let x = f.fact(0, 3, A);
    let id = f.go();
    f.row(x, 1, None);
    assert_eq!(undo_merge(&f.v, id, 7).unwrap_err().code, "conflict.state");
    f.v.write(DbFile::Workspace, |tx| {
        tx.execute(
            "DELETE FROM moc_fact_states WHERE fact_id=?",
            [x.as_bytes()],
        )?;
        Ok(())
    })
    .unwrap();
    assert_eq!(f.undo(id).unwrap_err().code, "conflict.state");
    assert_eq!(resolve_profile(&f.v, f.p[0]).unwrap(), f.p[1]);
}

// Quan sát sau M7, trước M3 trong giao dịch, kể cả khi M3 sẽ từ chối.
struct Observe(Uuid, std::cell::Cell<bool>);
impl ProfileMergeHook for Observe {
    fn part(&self) -> &'static str {
        "m03_rel"
    }
    fn survey(
        &self,
        _: &Transaction,
        _: Uuid,
        _: Uuid,
        _: &mut MergeSurvey,
    ) -> Result<(), AppError> {
        Ok(())
    }
    fn holdings(&self, _: &Transaction, _: Uuid) -> Result<Vec<&'static str>, AppError> {
        Ok(Vec::new())
    }
    fn merge(&self, _: &Transaction, _: &ProfileMerge) -> Result<MergePart, AppError> {
        unreachable!()
    }
    fn undo(&self, tx: &Transaction, op: &ProfileMerge, log: &Value) -> Result<(), AppError> {
        let owner: [u8; 16] = tx.query_row(
            "SELECT profile_id FROM moc_fact_states WHERE fact_id=?",
            [self.0.as_bytes()],
            |r| r.get(0),
        )?;
        assert_eq!(owner, op.source.into_bytes());
        self.1.set(true);
        RelationMerge(&WikiReadProvider).undo(tx, op, log)
    }
}
impl Case {
    fn undo_observed(&self, id: Uuid, fact: Uuid) -> Result<(), AppError> {
        let check = Observe(fact, std::cell::Cell::new(false));
        let result = undo_merge_with_hooks(
            &self.v,
            id,
            8,
            &[&facts::FactsMerge(&self.timeline), &check],
        );
        assert!(check.1.get());
        result
    }
}
// Nghiệm thu P-M57: kề ca 3, nhãn không còn hợp lệ chỉ yêu cầu đối chiếu.
#[test]
fn wrong_label() {
    let f = Case::new();
    let r = f.edge("sư phụ của", 0, 2, None);
    // Chung một loại để gộp được (P-G32), nhưng loại đó không đứng đầu quan hệ này được.
    set_profile_types(&f.v, OpId::new(), f.p[0], &["character", "place"], 4).unwrap();
    set_profile_types(&f.v, OpId::new(), f.p[1], &["place"], 4).unwrap();
    let id = f.go();
    f.check(r, 1, 2, "active");
    assert_eq!(f.log(id)["needs_review"], relations(&[r]));
}
// Nghiệm thu P-M57: kề ca 7, đổi giá trị rồi trả lại đúng ảnh.
#[test]
fn edit_fact() {
    let f = Case::new();
    let a = f.fact(0, 3, A);
    let i = f.go();
    f.row(a, 1, None);
    assert_eq!(f.fact(1, 3, B), a);
    assert_eq!(f.undo(i).unwrap_err().code, "conflict.state");
    assert_eq!(f.fact(1, 3, A), a);
    f.undo(i).unwrap();
    f.row(a, 0, None);
}

// Nghiệm thu P-M57: 17. Sau khi nối mới trùng, nguồn phải giữ cả biên ongoing.
#[test]
fn identical_after_clipping() {
    let f = Case::new();
    let a = f.scene();
    let b = f.fact(1, 3, A);
    f.fact(1, 5, B);
    let id = f.go();
    f.row(a, 0, None);
    f.row(b, 1, Some(5));
    assert_eq!(f.log(id)["parts"], json!({}));
    f.undo(id).unwrap();
    f.row(a, 0, None);
}

// Nghiệm thu P-M57: 12. Không có thứ tự kể thì chỉ gộp biên giống nhau theo cột.
#[test]
fn exact_boundaries_without_timeline() {
    let f = Case::new();
    let a = f.scene();
    let b = f.fact(1, 3, A);
    f.feature("tl.lin", false);
    let id = f.go();
    f.row(a, 1, None);
    f.row(b, 1, None);
    f.undo(id).unwrap();
    f.row(a, 0, None);
}

impl Case {
    fn remove(&self, p: usize, id: Uuid) {
        self.facts(p, |f| f.remove_fact(id, 7).unwrap())
    }
    fn restore(&self, p: usize, id: Uuid) {
        self.facts(p, |f| f.restore_fact(id, 8).unwrap())
    }
    fn removed(&self, id: Uuid, at: Option<i64>) {
        let found = self
            .v
            .read(DbFile::Workspace, |c| {
                Ok(c.query_row(
                    "SELECT removed_utc_ms FROM moc_fact_states WHERE fact_id=?",
                    [id.as_bytes()],
                    |r| r.get::<_, Option<i64>>(0),
                )?)
            })
            .unwrap();
        assert_eq!(found, at);
    }
}

// Nghiệm thu P-M63: 11. Bản ghi đã gỡ của nguồn đi theo, không cắt và không nhận mốc cắt.
#[test]
fn removed_source_fact_follows_the_merge() {
    let f = Case::new();
    let gone = f.fact(0, 5, A);
    f.remove(0, gone);
    let kept = f.fact(1, 3, B);
    f.fact(1, 8, A);
    let id = f.go();
    let f = f.reopen();
    f.row(gone, 1, None);
    f.removed(gone, Some(7));
    f.row(kept, 1, Some(8));
    assert_eq!(f.at(1, 6), Status::Value(json!("buôn ghe")));
    f.undo(id).unwrap();
    f.row(gone, 0, None);
    f.removed(gone, Some(7));
    f.merge(0, 1, OpId::new());
    f.restore(1, gone);
    assert_eq!(f.at(1, 6), Status::Conflict);
}

// Nghiệm thu P-M63: 11. Bản ghi đã gỡ của đích không cắt hàng của nguồn và không làm bỏ qua hàng trùng.
#[test]
fn removed_destination_fact_never_hides_a_live_one() {
    let f = Case::new();
    let same = f.fact(1, 3, A);
    f.remove(1, same);
    let later = f.fact(1, 8, B);
    f.remove(1, later);
    let live = f.fact(0, 3, A);
    let id = f.go();
    f.row(live, 1, None);
    f.removed(live, None);
    f.row(same, 1, None);
    f.removed(same, Some(7));
    assert_eq!(f.at(1, 9), Status::Value(json!("chèo đò")));
    f.undo(id).unwrap();
    f.row(live, 0, None);
    f.row(same, 1, None);
}

// Nghiệm thu P-M63: 11. Hai bên cùng bản ghi đã gỡ giống hệt: cả hai còn ở đích.
#[test]
fn identical_removed_facts_both_stay() {
    let f = Case::new();
    let [a, b] = [0, 1].map(|p| {
        let id = f.fact(p, 3, A);
        f.remove(p, id);
        id
    });
    f.go();
    for id in [a, b] {
        f.row(id, 1, None);
        f.removed(id, Some(7));
    }
}

// Nghiệm thu P-M63: 11. Nguồn chỉ còn bản ghi đã gỡ thì lượt gộp không hỏi thứ tự kể.
#[test]
fn removed_only_source_skips_the_narrative() {
    struct Unread;
    impl TimelineProvider<Transaction<'_>> for Unread {
        fn narrative_units(
            &self,
            _: &Transaction,
            _: NarrativeUnitsRequest,
        ) -> Result<Vec<NarrativeUnit>, AppError> {
            unreachable!()
        }
        fn scene_get(
            &self,
            _: &Transaction,
            _: SceneGetRequest,
        ) -> Result<SceneGetResult, AppError> {
            unreachable!()
        }
        fn presence(&self, _: &Transaction, _: PresenceRequest) -> Result<Vec<Presence>, AppError> {
            unreachable!()
        }
    }
    let f = Case::new();
    let gone = f.fact(0, 3, A);
    f.remove(0, gone);
    f.fact(1, 5, B);
    merge_profiles_with_hooks(
        &f.v,
        OpId::new(),
        f.p[0],
        f.p[1],
        5,
        &[&facts::FactsMerge(&Unread)],
    )
    .unwrap();
    f.row(gone, 1, None);
}

// Nghiệm thu P-M63: 12. Gỡ hay lấy lại sau gộp là hàng đã đổi; trả lại đúng ảnh thì hoàn tác được.
#[test]
fn removal_after_merge_blocks_undo() {
    let f = Case::new();
    let gone = f.fact(0, 3, A);
    f.remove(0, gone);
    let live = f.fact(0, 5, B);
    let id = f.go();
    f.restore(1, gone);
    assert_eq!(f.undo(id).unwrap_err().code, "conflict.state");
    f.row(gone, 1, None);
    f.remove(1, gone);
    f.remove(1, live);
    assert_eq!(f.undo(id).unwrap_err().code, "conflict.state");
    f.restore(1, live);
    f.undo(id).unwrap();
    f.row(gone, 0, None);
    f.removed(gone, Some(7));
    f.row(live, 0, None);
}

// Nghiệm thu P-M63: 12. Nhật ký ghi trước phiếu này chưa có trường giờ gỡ.
#[test]
fn older_merge_log_still_undoes() {
    let f = Case::new();
    let a = f.fact(0, 3, A);
    f.fact(1, 8, B);
    let id = f.go();
    let mut log = f.log(id);
    for change in log["parts"]["m07_moc"].as_array_mut().unwrap() {
        change["after"].as_object_mut().unwrap().remove("removed");
    }
    f.v.write(DbFile::Workspace, |tx| {
        tx.execute(
            "UPDATE wiki_merges SET moved_links=? WHERE merge_id=?",
            params![log.to_string(), id.as_bytes()],
        )?;
        Ok(())
    })
    .unwrap();
    f.row(a, 1, Some(8));
    f.undo(id).unwrap();
    f.row(a, 0, None);
}

// Nghiệm thu P-M63: 9. Chương của biên ở Lưu trữ không cản lấy lại; tra ra Chưa xác định.
#[test]
fn restores_while_the_boundary_chapter_is_archived() {
    let f = Case::new();
    let a = f.fact(0, 5, A);
    f.remove(0, a);
    archive_chapter(
        &f.v,
        LifecycleReq {
            op_id: OpId::new(),
            story_id: f.s,
            context_id: Some(f.c),
            id: f.ch[5],
        },
        7,
        &[],
    )
    .unwrap();
    f.restore(0, a);
    f.row(a, 0, None);
    assert_eq!(f.at(0, 8), Status::Undetermined("boundary_missing"));
}

#[path = "profile_merge/preview.rs"]
mod preview;
#[path = "profile_merge/review_kinds.rs"]
mod review_kinds;
#[path = "profile_merge/shift.rs"]
mod shift;

// Nghiệm thu P-M82. Ghi trực tiếp để giữ nguyên cả hai khoảng trước khi gộp.
impl Case {
    fn state(&self, r: Uuid, a: usize, b: usize, value: &str) -> Uuid {
        let id = Uuid::new_v4();
        self.v
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "INSERT INTO moc_relation_states(state_id,context_id,relation_id,value,
                 start_mode,start_chapter_id,end_mode,end_chapter_id)
                 VALUES(?,?,?,?,'chapter',?,'chapter',?)",
                    params![
                        id.as_bytes(),
                        self.c.to_bytes(),
                        r.as_bytes(),
                        value,
                        self.ch[a].to_bytes(),
                        self.ch[b].to_bytes()
                    ],
                )?;
                Ok(())
            })
            .unwrap();
        id
    }
    fn owner(&self, id: Uuid) -> Uuid {
        self.v
            .read(DbFile::Workspace, |db| {
                Ok(Uuid::from_bytes(db.query_row(
                    "SELECT relation_id FROM moc_relation_states WHERE state_id=?",
                    [id.as_bytes()],
                    |r| r.get(0),
                )?))
            })
            .unwrap()
    }
    fn duplicate_edges(&self) -> (Uuid, Uuid) {
        (
            self.edge("trung thành với", 0, 4, Some((9, 13))),
            self.edge("trung thành với", 1, 4, Some((9, 13))),
        )
    }
    fn lookup(&self, r: Uuid) -> Status {
        self.v
            .write(DbFile::Workspace, |tx| {
                Ok(facts::relations_at(
                    tx,
                    &self.timeline,
                    &RelationReader(&WikiReadProvider),
                    self.c,
                    self.p[1],
                    facts::Bound::Chapter(self.ch[10]),
                    Phase::During,
                    None,
                )?
                .into_iter()
                .find(|row| row.relation_id == r)
                .unwrap()
                .value)
            })
            .unwrap()
    }
}
// Nghiệm thu P-M82: 1, 7.
fn transfer(reverse: bool) {
    let f = Case::new();
    let (x, y) = if reverse {
        (
            f.edge("là một với", 0, 4, None),
            f.edge("là một với", 4, 1, None),
        )
    } else {
        f.duplicate_edges()
    };
    let a = f.state(x, 9, 13, r#""cất trong áo""#);
    let f = f.reopen();
    let id = f.go();
    let f = f.reopen();
    assert_eq!(f.lookup(y), Status::Value(json!("cất trong áo")));
    assert_eq!(f.owner(a), y);
    f.undo(id).unwrap();
    assert_eq!(f.reopen().owner(a), x);
}
#[test]
fn m82_reopen() {
    transfer(false)
}
#[test]
fn m82_reverse() {
    transfer(true)
}
// Nghiệm thu P-M82: 2.
#[test]
fn m82_disjoint() {
    for end in [10, 11] {
        let f = Case::new();
        let (x, y) = f.duplicate_edges();
        let a = f.state(x, 9, end, A);
        let b = f.state(y, 11, 13, B);
        let result = f.outcome(0, 1, OpId::new());
        assert_eq!([f.owner(a), f.owner(b)], [y, y]);
        assert!(result.needs_review.is_empty());
    }
}
// Nghiệm thu P-M82: 3.
fn overlap(off: bool) {
    let f = Case::new();
    let (x, y) = f.duplicate_edges();
    let a = f.state(x, 9, 11, A);
    let b = f.state(y, 10, 13, B);
    if off {
        f.feature("tl.lin", false);
    }
    let result = f.outcome(0, 1, OpId::new());
    assert_eq!([f.owner(a), f.owner(b)], [y, y]);
    assert_eq!(json!(result.needs_review), relations(&[y]));
    assert_eq!(f.log(result.merge_id)["needs_review"], relations(&[y]));
    if off {
        f.feature("tl.lin", true);
    }
    assert_eq!(f.lookup(y), Status::Conflict);
}
#[test]
fn m82_overlap() {
    overlap(false)
}
#[test]
fn m82_off() {
    overlap(true)
}
// Nghiệm thu P-M82: 4–6, hồi quy, xanh trên mã cũ. Ca 12 dùng older_merge_log_still_undoes.
#[test]
fn m82_unchanged() {
    let f = Case::new();
    let (x, y) = f.duplicate_edges();
    let a = f.state(x, 9, 13, A);
    let b = f.state(y, 9, 13, A);
    let z = f.edge("kính trọng", 0, 3, None);
    let c = f.state(z, 9, 13, B);
    let r = f.edge("là một với", 0, 1, None);
    let d = f.state(r, 9, 13, B);
    f.v.write(DbFile::Workspace, |tx| {
        tx.execute_batch(
            "CREATE TEMP TRIGGER forbid_move BEFORE UPDATE ON moc_relation_states
             BEGIN SELECT RAISE(ABORT,'unexpected write'); END",
        )?;
        Ok(())
    })
    .unwrap();
    let id = f.go();
    f.check(z, 1, 3, "active");
    f.check(r, 1, 1, "archived");
    let owners = || [a, b, c, d].map(|i| f.owner(i));
    assert_eq!(owners(), [x, y, z, r]);
    f.undo(id).unwrap();
    f.check(r, 0, 1, "active");
    assert_eq!(owners(), [x, y, z, r]);
}
// Nghiệm thu P-M82: 8.
#[test]
fn m82_contexts() {
    let mut f = Case::new();
    let x = f.edge("kính trọng", 0, 4, None);
    let y = f.edge("kính trọng", 1, 4, None);
    let a = f.state(x, 9, 13, A);
    let branch = ContextId::new();
    f.v.write(DbFile::Workspace, |tx| {
        tx.execute("INSERT INTO objects(object_id,kind,owner_part,owner_scope_id,
                                 created_utc_ms,updated_utc_ms)
             SELECT ?1,kind,owner_part,owner_scope_id,0,0 FROM objects WHERE object_id=?2",
             params![branch.to_bytes(),f.c.to_bytes()])?;
        tx.execute("INSERT INTO contexts(context_id,scope_id,parent_context_id,context_kind,created_utc_ms)
             VALUES(?,?,?,'branch',0)",
             params![branch.to_bytes(),f.s.to_bytes(),f.c.to_bytes()])?;
        Ok(())
    }).unwrap();
    f.c = branch;
    let u = f.edge("kính trọng", 0, 4, None);
    let v = f.edge("kính trọng", 1, 4, None);
    let b = f.state(u, 9, 13, B);
    let id = f.go();
    assert_eq!([f.owner(a), f.owner(b)], [y, v]);
    f.undo(id).unwrap();
    assert_eq!([f.owner(a), f.owner(b)], [x, u]);
}
// Nghiệm thu P-M82: 9.
#[test]
fn m82_order() {
    let f = Case::new();
    let (x, y) = f.duplicate_edges();
    let a = f.state(x, 9, 13, A);
    let fact = f.fact(0, 3, B);
    let id = merge_profiles_with_hooks(
        &f.v,
        OpId::new(),
        f.p[0],
        f.p[1],
        5,
        &[
            &facts::FactsMerge(&f.timeline),
            &RelationMerge(&WikiReadProvider),
        ],
    )
    .unwrap()
    .merge_id;
    assert_eq!(f.owner(a), y);
    f.row(fact, 1, None);
    f.undo(id).unwrap();
    assert_eq!(f.owner(a), x);
    f.row(fact, 0, None);
}
// Nghiệm thu P-M82: 10.
#[test]
fn m82_edit() {
    let f = Case::new();
    let (x, y) = f.duplicate_edges();
    let a = f.state(x, 9, 13, A);
    let id = f.go();
    let counts = f.counts();
    f.v.write(DbFile::Workspace, |tx| {
        tx.execute(
            "UPDATE moc_relation_states SET value=? WHERE state_id=?",
            params![B, a.as_bytes()],
        )?;
        Ok(())
    })
    .unwrap();
    assert_eq!(f.undo(id).unwrap_err().code, "conflict.state");
    assert_eq!(f.counts(), counts);
    assert_eq!(f.owner(a), y);
    f.check(x, 1, 4, "archived");
}
// Nghiệm thu P-M82: 11.
#[test]
fn m82_chain() {
    let f = Case::new();
    let (x, y) = f.duplicate_edges();
    let z = f.edge("trung thành với", 2, 4, Some((9, 13)));
    let a = f.state(x, 9, 13, A);
    let first = f.go();
    assert_eq!(f.owner(a), y);
    let second = f.merge(1, 2, OpId::new());
    assert_eq!(f.owner(a), z);
    f.undo(second).unwrap();
    assert_eq!(f.owner(a), y);
    f.undo(first).unwrap();
    assert_eq!(f.owner(a), x);
}

// Nghiệm thu P-M83: 2. Hồi quy, xanh trên mã cũ.
#[test]
fn independent_merge_destinations_allow_either_order() {
    for reverse in [false, true] {
        let f = Case::new();
        let mut ids = [f.go(), f.merge(2, 3, OpId::new())];
        if reverse {
            ids.reverse();
        }
        for id in ids {
            f.undo(id).unwrap();
        }
    }
}
#[path = "profile_merge/take_over.rs"]
mod take_over;

// Nghiệm thu P-G83: 11. Gộp rồi bỏ gộp: lý do kết thúc đi theo quan hệ, về đúng giá trị cũ.
#[test]
fn the_end_reason_survives_a_merge_and_its_undo() {
    let f = Case::new();
    let moved = f.edge("vợ chồng", 0, 2, Some((1, 3)));
    let (plain, dead) = (
        f.edge("kính trọng", 0, 2, Some((1, 3))),
        f.edge("kính trọng", 1, 2, Some((1, 3))),
    );
    let spans = |id| get_relation(&f.v, f.c.0, id).unwrap().spans;
    for id in [moved, dead] {
        let mut died = spans(id);
        died[0].end_reason = Some("death".into());
        replace_spans(&f.v, f.c.0, id, &died).unwrap();
    }
    let before = [moved, plain, dead].map(spans);
    let merge = f.go();
    assert_eq!([moved, plain, dead].map(spans), before);
    f.check(moved, 1, 2, "active");
    // Khác lý do nên không phải quan hệ trùng.
    f.check(plain, 1, 2, "active");
    f.check(dead, 1, 2, "active");
    f.undo(merge).unwrap();
    assert_eq!([moved, plain, dead].map(spans), before);
    f.check(moved, 0, 2, "active");
}
