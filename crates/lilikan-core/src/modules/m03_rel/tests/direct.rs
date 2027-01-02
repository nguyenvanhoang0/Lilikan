//! P-M42 · Dùng kho thật, thay cổng Wiki bằng thẻ kiểm soát được.

use super::super::*;
use super::*;
use crate::{common::id::OpId, contracts::wiki::v1::*, foundation::n2_library::*};
struct Wiki([Uuid; 6]);
impl WikiProvider<Transaction<'_>> for Wiki {
    fn resolve(&self, _: &Transaction, req: ResolveRequest) -> Result<Uuid, AppError> {
        Ok(if req.id == self.0[5] {
            self.0[1]
        } else {
            req.id
        })
    }
    fn profile_get(
        &self,
        tx: &Transaction,
        req: ProfileGetRequest,
    ) -> Result<ProfileGetResult, AppError> {
        let profiles = req
            .ids
            .into_iter()
            .map(|id| {
                let current = self.resolve(tx, ResolveRequest { id }).unwrap();
                ProfileCard {
                    id: current,
                    title: "Test".into(),
                    summary: None,
                    types: if current == self.0[4] {
                        vec!["place".into()]
                    } else {
                        vec!["character".into(), "place".into(), "item".into()]
                    },
                    names: vec![],
                    lifecycle: Lifecycle::Active,
                    gender: None,
                    redirected_from: (current != id).then_some(id),
                }
            })
            .collect();
        Ok(ProfileGetResult {
            profiles,
            missing: vec![],
        })
    }
    fn profiles_list(
        &self,
        _: &Transaction,
        _: ProfilesListRequest,
    ) -> Result<ProfilePage, AppError> {
        unreachable!()
    }
    fn find_by_name(
        &self,
        _: &Transaction,
        _: FindByNameRequest,
    ) -> Result<Vec<NameMatch>, AppError> {
        unreachable!()
    }
    fn linked_profiles(
        &self,
        _: &Transaction,
        _: LinkedProfilesRequest,
    ) -> Result<Vec<LinkedProfile>, AppError> {
        unreachable!()
    }
    fn idea_adoptions(
        &self,
        _: &Transaction,
        _: IdeaAdoptionsRequest,
    ) -> Result<Vec<IdeaAdoption>, AppError> {
        unreachable!()
    }
    fn attribute_definitions(
        &self,
        _: &Transaction,
        _: AttributeDefinitionsRequest,
    ) -> Result<AttributeDefinitionsResult, AppError> {
        unreachable!()
    }
    fn many_value_codes(
        &self,
        _: &Transaction,
        _: ManyValueCodesRequest,
    ) -> Result<Vec<String>, AppError> {
        unreachable!()
    }
    fn base_values(
        &self,
        _: &Transaction,
        _: BaseValuesRequest,
    ) -> Result<Vec<BaseValue>, AppError> {
        unreachable!()
    }
}
struct Fixture {
    vault: Vault,
    _dir: TestWorkspace,
    wiki: Wiki,
    scope: Uuid,
    context: Uuid,
    chapters: [Uuid; 42],
}
impl Fixture {
    fn new() -> Self {
        let dir = TestWorkspace::new();
        let vault = dir.open();
        let story = lib_story_create(&vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
            .unwrap()
            .story_id;
        let context = lib_story_get(&vault, LibStoryGetReq { story_id: story })
            .unwrap()
            .context_id
            .0;
        let scope = story.0;
        let wiki = Wiki(std::array::from_fn(|_| Uuid::new_v4()));
        let chapters = std::array::from_fn(|_| Uuid::new_v4());
        vault.write(DbFile::Workspace,|tx|{
 for id in wiki.0{ create_object(tx,id,"wiki_profile",Some(scope),1)?; }
 for (i,id) in chapters.iter().enumerate(){
 create_object(tx,*id,"chapter",Some(scope),1)?;
 tx.execute("INSERT INTO chapters(chapter_id, story_id, title, created_utc_ms) VALUES(?1,
            ?2, 'Test', 1)",params![id.as_bytes(),scope.as_bytes()])?;
 tx.execute("INSERT INTO chapter_placements(context_id, chapter_id, story_id, sort_key)
            VALUES(?1, ?2, ?3, ?4)",params![context.as_bytes(),id.as_bytes(),scope.as_bytes(),format!("z{i:03}")])?;
 }
 for key in ["wiki.prof","wiki.rel","tl.world"]{
 tx.execute("INSERT OR REPLACE INTO feature_overrides(target_id, target_kind,
            feature_key, enabled, updated_utc_ms) VALUES(?1, 'story', ?2, ?3, 1)",params![scope.as_bytes(),key,key!="tl.world"])?;
 }
 Ok(())}).unwrap();
        Self {
            vault,
            _dir: dir,
            wiki,
            scope,
            context,
            chapters,
        }
    }
    fn seed(&self) {
        seed_types(&self.vault, self.scope, 2).unwrap();
    }
    fn ty(&self, name: &str) -> Uuid {
        self.vault
            .read(DbFile::Workspace, |c| {
                Ok(Uuid::from_bytes(c.query_row(
                    "SELECT type_id FROM rel_types WHERE name=?1",
                    [name],
                    |r| r.get(0),
                )?))
            })
            .unwrap()
    }
    fn span(&self, a: usize, b: usize) -> Span {
        Span {
            id: Uuid::new_v4(),
            period: Period::Between {
                start: Bound::Chapter(self.chapters[a]),
                end: Bound::Chapter(self.chapters[b]),
            },
            note: None,
        }
    }
    fn edge(&self, name: &str, a: usize, b: usize, spans: Vec<Span>) -> Relation {
        Relation {
            id: Uuid::new_v4(),
            context: self.context,
            type_id: self.ty(name),
            source: self.wiki.0[a],
            target: self.wiki.0[b],
            spans,
            note: None,
            variant: None,
            important: None,
        }
    }
    fn add(&self, r: &Relation) -> Result<Uuid, AppError> {
        create_relation(&self.vault, &self.wiki, r, 3)
    }
    fn snapshot(&self) -> Vec<Vec<Vec<Value>>> {
        self.vault
            .read(DbFile::Workspace, |c| {
                Ok(rows(
                    c,
                    "SELECT name FROM sqlite_schema WHERE type='table' AND name NOT LIKE
            'sqlite_%' ORDER BY name",
                )
                .iter()
                .map(|row| {
                    let Value::Text(name) = &row[0] else {
                        unreachable!()
                    };
                    rows(c, &format!("SELECT * FROM [{name}]"))
                })
                .collect())
            })
            .unwrap()
    }
    fn reject<T: std::fmt::Debug>(
        &self,
        code: &str,
        action: impl FnOnce() -> Result<T, AppError>,
    ) -> AppError {
        let before = self.snapshot();
        let result = action();
        assert_eq!(before, self.snapshot(), "workspace changed on rejection");
        let e = result.unwrap_err();
        assert_eq!(e.code, code);
        e
    }
    fn invalid(&self, r: &Relation) -> AppError {
        self.reject("input.invalid", || self.add(r))
    }
}
fn assert_issue(error: AppError, field: &str, reason: &str) {
    assert_eq!(error.code, "input.invalid");
    assert_eq!(
        error.fields,
        Some(vec![FieldError {
            field: field.into(),
            reason_key: reason.into()
        }])
    );
}

const MASTER: &str = "sư phụ của";
/// Loại có số tối đa ở đầu đích và vẫn chặn sau P-G06.
const BOSS: &str = "chỉ huy trực tiếp";
const PARENT: &str = "cha/mẹ của";

fn ready() -> Fixture {
    let f = Fixture::new();
    f.seed();
    f
}

// Nghiệm thu P-M42 ca 1.
#[test]
fn reads_both_directions() {
    let f = ready();
    let r = f.edge(MASTER, 0, 1, vec![f.span(3, 40)]);
    for edge in [
        &r,
        &f.edge(MASTER, 0, 2, vec![]),
        &f.edge("kính trọng", 1, 0, vec![]),
        &f.edge("nghi ngờ", 0, 1, vec![]),
    ] {
        f.add(edge).unwrap();
    }
    let list = list_relations(&f.vault, f.context, f.wiki.0[1]).unwrap();
    assert_eq!(list.len(), 3);
    assert!(list.contains(&("đệ tử của".into(), r)));
    assert_issue(
        f.invalid(&f.edge(MASTER, 1, 0, vec![])),
        "target_id",
        "cycle",
    );
}

// Nghiệm thu P-M42 ca 2.
#[test]
fn rejects_self() {
    let f = ready();
    assert_issue(
        f.invalid(&f.edge(MASTER, 1, 1, vec![])),
        "target_id",
        "self_reference",
    );
}

// Nghiệm thu P-M42 ca 3.
#[test]
fn rejects_source_type() {
    let f = ready();
    assert_issue(
        f.invalid(&f.edge(MASTER, 4, 1, vec![])),
        "source_id",
        "profile_type_mismatch",
    );
    assert_issue(
        f.invalid(&f.edge("bảo hộ", 0, 4, vec![])),
        "target_id",
        "profile_type_mismatch",
    );
}

// Nghiệm thu P-M42 ca 4.
#[test]
fn reuses_reverse() {
    let f = ready();
    let id = f.add(&f.edge("giáp", 0, 1, vec![])).unwrap();
    let before = f.snapshot();
    assert_eq!(f.add(&f.edge("giáp", 1, 0, vec![])).unwrap(), id);
    assert_eq!(before, f.snapshot());
}

// Nghiệm thu P-M42 ca 5.
#[test]
fn limits_source() {
    let f = ready();
    f.add(&f.edge("nằm trong", 0, 1, vec![])).unwrap();
    assert_issue(
        f.invalid(&f.edge("nằm trong", 0, 2, vec![])),
        "type_id",
        "max_count_exceeded",
    );
}

// Nghiệm thu P-M42 ca 6.
#[test]
fn limits_target() {
    let f = ready();
    for i in [1, 2] {
        f.add(&f.edge(BOSS, 0, i, vec![])).unwrap();
    }
    assert_issue(
        f.invalid(&f.edge(BOSS, 3, 1, vec![])),
        "type_id",
        "max_count_exceeded",
    );
}

// Nghiệm thu P-M42 ca 7.
#[test]
fn limits_both_ends_during_overlap() {
    let f = ready();
    // Loại mẫu không hướng có số tối đa duy nhất là vợ chồng, nay chỉ nhắc (P-G06).
    let mut custom = request(f.scope, Some(5));
    custom.directed = false;
    custom.max_count = Some(1);
    custom.name = "đính ước".into();
    create_relation_type(&f.vault, custom, 2).unwrap();
    let name = "đính ước";
    f.add(&f.edge(name, 0, 1, vec![f.span(1, 10)])).unwrap();
    f.add(&f.edge(name, 2, 0, vec![f.span(20, 41)])).unwrap();
    assert_issue(
        f.invalid(&f.edge(name, 0, 3, vec![f.span(5, 15)])),
        "type_id",
        "max_count_exceeded",
    );
}

// Nghiệm thu P-M42 ca 8.
#[test]
fn includes_last_chapter() {
    let f = ready();
    f.add(&f.edge(BOSS, 0, 1, vec![f.span(3, 40)])).unwrap();
    assert_issue(
        f.invalid(&f.edge(BOSS, 2, 1, vec![f.span(40, 41)])),
        "type_id",
        "max_count_exceeded",
    );
    f.add(&f.edge(BOSS, 2, 1, vec![f.span(41, 41)])).unwrap();
}

// Nghiệm thu P-M42 ca 9.
#[test]
fn accepts_uncertain_overlap() {
    let f = ready();
    let mut span = f.span(1, 3);
    span.period = Period::Between {
        start: Bound::Chapter(f.chapters[1]),
        end: Bound::Unknown,
    };
    f.add(&f.edge(MASTER, 0, 1, vec![span])).unwrap();
    let r = f.edge(MASTER, 2, 1, vec![f.span(2, 4)]);
    f.add(&r).unwrap();
    assert_eq!(get_relation(&f.vault, f.context, r.id).unwrap(), r);
}

// Nghiệm thu P-M42 ca 10.
#[test]
fn needs_simultaneous_cycle() {
    let f = ready();
    f.add(&f.edge(MASTER, 0, 1, vec![f.span(1, 3)])).unwrap();
    let b = f.edge(MASTER, 1, 2, vec![f.span(5, 7)]);
    f.add(&b).unwrap();
    let c = f.edge(MASTER, 2, 0, vec![f.span(1, 7)]);
    f.add(&c).unwrap();
    for spans in [vec![f.span(3, 7)], vec![], vec![f.span(5, 7), f.span(3, 3)]] {
        assert_issue(
            f.reject("input.invalid", || {
                replace_spans(&f.vault, f.context, b.id, &spans)
            }),
            "target_id",
            "cycle",
        );
    }
}

#[test]
fn rejects_three_active_edges() {
    let f = ready();
    for (a, b, s, e) in [(0, 1, 1, 3), (1, 2, 3, 7)] {
        f.add(&f.edge(MASTER, a, b, vec![f.span(s, e)])).unwrap();
    }
    assert_issue(
        f.invalid(&f.edge(MASTER, 2, 0, vec![f.span(1, 7)])),
        "target_id",
        "cycle",
    );
}

// Nghiệm thu P-M42 ca 11.
#[test]
fn edits_one_attitude() {
    let f = ready();
    let mut a = f.edge("thích", 0, 1, vec![]);
    let b = f.edge("hận", 0, 1, vec![]);
    let c = f.edge("thích", 1, 0, vec![]);
    for r in [&a, &b, &c] {
        f.add(r).unwrap();
    }
    a.note = Some("note".into());
    edit_relation(&f.vault, &a).unwrap();
    for r in [a, b, c] {
        assert_eq!(get_relation(&f.vault, f.context, r.id).unwrap(), r);
    }
}

// Nghiệm thu P-M42 ca 12.
#[test]
fn rejects_disabled_world() {
    let f = ready();
    let mut s = f.span(1, 2);
    s.period = Period::Between {
        start: Bound::World(1.0),
        end: Bound::World(2.0),
    };
    assert_issue(
        f.invalid(&f.edge(MASTER, 0, 1, vec![s])),
        "spans",
        "world_disabled",
    );
}

// Nghiệm thu P-M42 ca 13.
#[test]
fn rejects_foreign_chapter() {
    let f = ready();
    f.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute("UPDATE stories SET title='First'", [])?;
            Ok(())
        })
        .unwrap();
    let story = lib_story_create(&f.vault, LibStoryCreateReq { op_id: OpId::new() }, 2)
        .unwrap()
        .story_id;
    let id = lib_chapter_create(
        &f.vault,
        LibChapterCreateReq {
            op_id: OpId::new(),
            story_id: story,
            context_id: None,
            volume_id: None,
        },
        2,
    )
    .unwrap()
    .chapter_id;
    let mut s = f.span(1, 2);
    s.period = Period::Between {
        start: Bound::Chapter(id.0),
        end: Bound::Chapter(f.chapters[2]),
    };
    f.invalid(&f.edge(MASTER, 0, 1, vec![s]));
}

// Nghiệm thu P-M42 ca 14.
#[test]
fn follows_merge() {
    let f = ready();
    let id = f.add(&f.edge(MASTER, 0, 5, vec![])).unwrap();
    assert_eq!(
        get_relation(&f.vault, f.context, id).unwrap().target,
        f.wiki.0[1]
    );
}

mod types;

#[test]
fn restores_only_without_overlap() {
    for start in [40, 41] {
        let f = ready();
        let r = f.edge(BOSS, 0, 1, vec![f.span(3, 40)]);
        f.add(&r).unwrap();
        let change = |archive| set_archived(&f.vault, f.context, r.id, OpId::new(), archive, 5);
        change(true).unwrap();
        f.add(&f.edge(BOSS, 2, 1, vec![f.span(start, 41)])).unwrap();
        if start == 40 {
            assert_issue(
                f.reject("input.invalid", || change(false)),
                "type_id",
                "max_count_exceeded",
            );
        } else {
            change(false).unwrap();
            assert_eq!(get_relation(&f.vault, f.context, r.id).unwrap(), r);
        }
    }
}

#[test]
fn rejects_restore_cycle() {
    let f = ready();
    let r = f.edge(MASTER, 2, 0, vec![f.span(3, 3)]);
    f.add(&r).unwrap();
    set_archived(&f.vault, f.context, r.id, OpId::new(), true, 4).unwrap();
    for i in 0..2 {
        f.add(&f.edge(MASTER, i, i + 1, vec![f.span(1, 3)]))
            .unwrap();
    }
    assert_issue(
        f.reject("input.invalid", || {
            set_archived(&f.vault, f.context, r.id, OpId::new(), false, 5)
        }),
        "target_id",
        "cycle",
    );
}

// Nghiệm thu P-M42 ca 6–10, nhiều khoảng cùng ID không làm tăng số cha mẹ.
#[test]
fn counts_distinct_edges_in_common_window() {
    let f = ready();
    f.add(&f.edge(PARENT, 0, 1, vec![f.span(1, 3), f.span(2, 3)]))
        .unwrap();
    f.add(&f.edge(PARENT, 2, 1, vec![f.span(5, 7)])).unwrap();
    let r = f.edge(PARENT, 3, 1, vec![f.span(1, 7)]);
    f.add(&r).unwrap();
    assert_issue(
        f.invalid(&f.edge(PARENT, 0, 1, vec![f.span(3, 5)])),
        "type_id",
        "max_count_exceeded",
    );
}

// Nghiệm thu P-M42 ca 11, mỗi loại chỉ có một nửa cạnh trên mỗi chiều.
#[test]
fn rejects_duplicate_half_edge() {
    let f = ready();
    f.add(&f.edge("thích", 0, 1, vec![])).unwrap();
    f.invalid(&f.edge("thích", 0, 1, vec![]));
    let mut ty = request(f.scope, Some(7));
    ty.half_edge = true;
    ty.directed = false;
    f.reject("input.invalid", || create_relation_type(&f.vault, ty, 1));
}
mod adoption;
mod before_story;
mod boundaries;
mod commands;
mod family;
mod only_here;
mod places;
mod ranks;
mod reader;
mod removal;
mod shift;
mod skills;
mod transfer;
