//! Nghiệm thu P-M53 trên kho thật. Cổng thử trả theo thứ tự Wiki.
use super::*;
use crate::common::id::ChapterId;
use std::cell::Cell;

struct Profiles {
    ids: Vec<Uuid>,
    calls: Cell<usize>,
    off: Cell<bool>,
    merged: Cell<Option<(Uuid, Uuid)>>,
}
impl WikiProvider<Transaction<'_>> for Profiles {
    fn resolve(&self, _: &Transaction, q: ResolveRequest) -> Result<Uuid, AppError> {
        Ok(match self.merged.get() {
            Some((old, current)) if old == q.id => current,
            _ => q.id,
        })
    }
    fn profiles_list(
        &self,
        tx: &Transaction,
        q: ProfilesListRequest,
    ) -> Result<ProfilePage, AppError> {
        if self.off.get() {
            return Err(AppError::new("contract.provider_off"));
        }
        self.calls.set(self.calls.get() + 1);
        assert_eq!(q.limit, Some(500));
        let offset = q.after.map_or(0, |s| s.parse().unwrap());
        let mut items = vec![];
        for (i, &id) in self.ids.iter().enumerate() {
            if !tx.query_row(
                "SELECT lifecycle='active' FROM objects WHERE object_id=?",
                [id.as_bytes()],
                |r| r.get::<_, bool>(0),
            )? {
                continue;
            }
            let kind = match i {
                0 => "character",
                1 => "organization",
                _ => "place",
            };
            if q.types
                .as_ref()
                .is_some_and(|t| !t.iter().any(|s| s == kind))
            {
                continue;
            }
            let title = match i {
                2 => "Á".into(),
                3 => "B".into(),
                _ => format!("Z{i:04}"),
            };
            items.push(ProfileListItem {
                id,
                title,
                types: vec![kind.into()],
            });
        }
        let next = (items.len() > offset + 500).then(|| (offset + 500).to_string());
        Ok(ProfilePage {
            items: items.into_iter().skip(offset).take(500).collect(),
            next,
        })
    }
    fn profile_get(
        &self,
        _: &Transaction,
        _: ProfileGetRequest,
    ) -> Result<ProfileGetResult, AppError> {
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
}
struct Case<'a, 'b> {
    tx: &'a Transaction<'b>,
    f: &'a Fixture,
    w: Profiles,
}
fn run(n: usize, test: impl Fn(&Case)) {
    let f = Fixture::new();
    f.seed();
    f.vault
        .write(DbFile::Workspace, |tx| {
            let ids: Vec<_> = (0..n + 2).map(|_| Uuid::new_v4()).collect();
            for &id in &ids {
                create_object(tx, id, "wiki_profile", Some(f.scope), 1)?;
            }
            test(&Case {
                tx,
                f: &f,
                w: Profiles {
                    ids,
                    calls: Cell::new(0),
                    off: Cell::new(false),
                    merged: Cell::new(None),
                },
            });
            Ok(())
        })
        .unwrap();
}
impl Case<'_, '_> {
    fn id(&self, i: usize) -> Uuid {
        self.w.ids[i]
    }
    fn at(&self, i: usize) -> Option<ChapterId> {
        (i > 0).then(|| ChapterId(self.f.chapters[i - 1]))
    }
    fn tree(&self, i: usize) -> Vec<PlaceNode> {
        place_tree(self.tx, &self.w, self.f.context, self.at(i)).unwrap()
    }
    fn path(&self, a: usize, i: usize) -> Vec<Uuid> {
        place_path(self.tx, &self.w, self.f.context, self.id(a), self.at(i))
            .unwrap()
            .iter()
            .map(|l| l.profile_id)
            .collect()
    }
    fn people(&self, a: usize, i: usize) -> Vec<Occupant> {
        occupants(self.tx, &self.w, self.f.context, self.id(a), self.at(i)).unwrap()
    }
    fn node(&self, i: usize) -> PlaceNode {
        self.tree(i)
            .into_iter()
            .find(|n| n.profile_id == self.id(2))
            .unwrap()
    }
    fn archive(&self, id: Uuid, on: bool) {
        let op = Uuid::new_v4();
        if on {
            self.tx
                .execute(
                    "INSERT INTO archive_ops (op_id,op_kind,root_object_id,requested_utc_ms)
                VALUES (?1,'archive',?2,1)",
                    params![op.as_bytes(), id.as_bytes()],
                )
                .unwrap();
        }
        self.tx
            .execute(
                "UPDATE objects SET lifecycle=?1, archive_op_id=?2 WHERE object_id=?3",
                params![
                    if on { "archived" } else { "active" },
                    on.then_some(op.into_bytes()),
                    id.as_bytes()
                ],
            )
            .unwrap();
    }
    // -1 đánh dấu biên chưa biết, 0 ở cuối là còn tiếp diễn.
    fn link(&self, code: &str, a: usize, b: usize, start: i32, end: usize) {
        let id = Uuid::new_v4();
        let time: i64 = self
            .tx
            .query_row("SELECT count(*)+1 FROM rel_relations", [], |r| r.get(0))
            .unwrap();
        create_object(self.tx, id, "rel_relation", Some(self.f.scope), time).unwrap();
        let count = self
            .tx
            .execute(
                "INSERT INTO rel_relations(context_id,relation_id,type_id,source_id,source_kind,
             target_id,target_kind,created_utc_ms)
             SELECT ?1,?2,type_id,?3,'wiki_profile',?4,'wiki_profile',?5
             FROM rel_types WHERE builtin_code=?6",
                params![
                    self.f.context.as_bytes(),
                    id.as_bytes(),
                    self.id(a).as_bytes(),
                    self.id(b).as_bytes(),
                    time,
                    code
                ],
            )
            .unwrap();
        assert_eq!(count, 1);
        if start != 0 {
            self.span(id, start, end);
        }
    }
    fn span(&self, id: Uuid, start: i32, end: usize) {
        self.tx
            .execute(
                "INSERT INTO rel_spans(span_id,context_id,relation_id,start_mode,start_chapter_id,
             end_mode,end_chapter_id) VALUES(?,?,?,?,?,?,?)",
                params![
                    Uuid::new_v4().as_bytes(),
                    self.f.context.as_bytes(),
                    id.as_bytes(),
                    if start < 0 { "unknown" } else { "chapter" },
                    self.at(start.max(0) as usize).map(|c| c.0.into_bytes()),
                    if end == 0 { "ongoing" } else { "chapter" },
                    self.at(end).map(|c| c.0.into_bytes())
                ],
            )
            .unwrap();
    }
    fn story(&self) {
        self.link("inside", 2, 3, 0, 0);
        self.link("inside", 3, 4, 0, 0);
        self.link("stay", 0, 2, 1, 9);
        self.link("stay", 0, 5, 10, 0);
    }
    fn move_place(&self) {
        self.link("inside", 2, 3, 1, 5);
        self.link("inside", 2, 4, 6, 0);
    }
}
// Nghiệm thu P-M53: 1
#[test]
fn story() {
    run(4, |c| {
        c.story();
        assert_eq!(c.node(5).depth, 2);
        assert_eq!(c.people(3, 5)[0].at_place_id, c.id(2));
        assert_eq!(c.path(0, 12), [c.id(5)]);
    })
}
// Nghiệm thu P-M53: 2
#[test]
fn inclusive() {
    run(3, |c| {
        c.move_place();
        assert_eq!(c.path(2, 5), [c.id(3)]);
        assert_eq!(c.path(2, 6), [c.id(4)])
    })
}
// Nghiệm thu P-C33 dòng 15 (P-M53 ca 2): nơi chứa có biên đã loại trừ Chương đang xem không
// được lộ ra ở `other_parents`, điều mà đường đi không cho thấy.
#[test]
fn excluded_container_is_not_another_parent() {
    run(3, |c| {
        c.move_place();
        for chapter in [5, 6] {
            assert_eq!(c.node(chapter).other_parents, []);
        }
    })
}
// Nghiệm thu P-C33 dòng 15 (P-M53): cạnh còn ghi ID cũ sau khi gộp hồ sơ, bên gọi thì mở được
// hồ sơ theo ID hiện hành.
#[test]
fn path_uses_current_ids_after_a_merge() {
    run(4, |c| {
        c.link("inside", 2, 3, 0, 0);
        c.link("inside", 3, 4, 0, 0);
        c.archive(c.id(3), true);
        c.w.merged.set(Some((c.id(3), c.id(5))));
        assert_eq!(c.path(2, 0), [c.id(5), c.id(4)]);
        assert_eq!(c.path(3, 0), [c.id(4)]);
    })
}
// Nghiệm thu P-M53: 3
#[test]
fn unknown() {
    run(1, |c| {
        c.link("stay", 0, 2, -1, 0);
        assert!(!c.people(2, 5)[0].certain)
    })
}
// Nghiệm thu P-M53: 4
#[test]
fn restore() {
    run(2, |c| {
        c.link("inside", 2, 3, 0, 0);
        c.archive(c.id(3), true);
        let t = c.tree(0);
        c.archive(c.id(3), false);
        assert_eq!(t.len(), 1);
        assert_eq!(t[0].parent_id, None);
        assert_eq!(c.node(0).parent_id, Some(c.id(3)))
    })
}
// Nghiệm thu P-M53: 5
#[test]
fn roots() {
    run(40, |c| {
        let t = c.tree(0);
        assert_eq!(t.len(), 40);
        assert!(t.iter().all(|n| n.depth == 0));
        assert_eq!(
            t.iter().map(|n| n.profile_id).collect::<Vec<_>>(),
            c.w.ids[2..]
        )
    })
}
// Nghiệm thu P-M53: 6
#[test]
fn cycle() {
    run(2, |c| {
        c.link("inside", 2, 3, -1, 0);
        c.link("inside", 3, 2, -1, 0);
        let t = c.tree(5);
        assert_eq!(t.len(), 2);
        assert_ne!(t[0].profile_id, t[1].profile_id);
        assert_eq!(t[0].other_parents.len(), 1)
    })
}
// Nghiệm thu P-M53: 7
#[test]
fn path() {
    run(4, |c| {
        c.story();
        assert_eq!(c.path(0, 5), c.w.ids[2..5])
    })
}
// Nghiệm thu P-M53: 8
#[test]
fn rename() {
    run(2, |c| {
        c.link("inside", 2, 3, 0, 0);
        c.tx.execute(
            "UPDATE rel_types SET name='New' WHERE builtin_code='inside'",
            [],
        )
        .unwrap();
        assert_eq!(c.path(2, 0), [c.id(3)])
    })
}
// Nghiệm thu P-M53: 9
#[test]
fn hidden_bound() {
    run(2, |c| {
        c.link("inside", 2, 3, 3, 0);
        c.archive(c.f.chapters[2], true);
        let n = c.node(5);
        assert_eq!(n.parent_id, Some(c.id(3)));
        assert!(!n.certain)
    })
}
// Nghiệm thu P-M53: 10
#[test]
fn pages() {
    run(600, |c| {
        for i in 2..602 {
            if (i - 2) % 8 != 0 {
                c.link("inside", i, i - 1, 0, 0)
            }
        }
        let t = c.tree(0);
        assert_eq!(t.len(), 600);
        assert_eq!(t.iter().filter(|n| n.depth == 7).count(), 75);
        assert_eq!(c.w.calls.get(), 2)
    })
}
// Nghiệm thu P-M53: 11
#[test]
fn latest() {
    run(3, |c| {
        c.move_place();
        let n = c.node(0);
        assert_eq!(n.parent_id, Some(c.id(4)));
        assert_eq!(n.other_parents[0].profile_id, c.id(3))
    })
}
// Nghiệm thu P-M53: 12
#[test]
fn historical_cycle() {
    run(2, |c| {
        c.link("inside", 2, 3, 1, 5);
        c.link("inside", 3, 2, 6, 9);
        let t = c.tree(0);
        assert_eq!(t.len(), 2);
        assert_eq!(t[0].profile_id, c.id(2));
        assert_eq!(t[1].parent_id, Some(c.id(2)));
        assert_eq!(t[0].other_parents[0].profile_id, c.id(3))
    })
}
// Nghiệm thu P-M53: 13
#[test]
fn exclusion() {
    run(1, |c| {
        c.link("stay", 0, 2, -1, 3);
        assert!(c.people(2, 5).is_empty());
        assert!(!c.people(2, 2)[0].certain)
    })
}
// Nghiệm thu P-M53: 14
#[test]
fn earliest() {
    run(3, |c| {
        c.link("inside", 2, 4, -1, 0);
        c.link("inside", 2, 3, -1, 0);
        let n = c.node(5);
        assert_eq!(n, c.node(5));
        assert_eq!(n.parent_id, Some(c.id(4)));
        assert_eq!(n.other_parents[0].profile_id, c.id(3))
    })
}
// Nghiệm thu P-M53: 15
#[test]
fn invalid_chapter() {
    run(1, |c| {
        c.archive(c.f.chapters[0], true);
        for id in [c.f.chapters[0], Fixture::new().chapters[1]] {
            let e = place_tree(c.tx, &c.w, c.f.context, Some(ChapterId(id))).unwrap_err();
            assert_eq!(e.code, "input.invalid");
            assert_eq!(e.fields.unwrap()[0].field, "chapter_id")
        }
    })
}
// Nghiệm thu P-M53: 16
#[test]
fn disabled() {
    run(2, |c| {
        c.link("located", 1, 2, 0, 0);
        c.link("adjacent", 2, 3, 0, 0);
        c.tx.execute(
            "UPDATE feature_overrides SET enabled=0 WHERE feature_key='wiki.rel'",
            [],
        )
        .unwrap();
        let t = c.tree(0);
        let p = c.path(1, 0);
        let o = c.people(2, 0);
        assert_eq!(p, [c.id(2)]);
        assert_eq!(o[0].profile_id, c.id(1));
        assert_eq!(t[1].adjacent[0].profile_id, c.id(2));
        c.w.off.set(true);
        assert_eq!(
            place_tree(c.tx, &c.w, c.f.context, None).unwrap_err().code,
            "contract.provider_off"
        )
    })
}

// Nghiệm thu P-M53: 11, nhiều khoảng của cùng một quan hệ.
#[test]
fn latest_span() {
    run(3, |c| {
        c.link("inside", 2, 3, 1, 3);
        let id =
            c.tx.query_row("SELECT relation_id FROM rel_relations", [], |r| {
                r.get(0).map(Uuid::from_bytes)
            })
            .unwrap();
        c.span(id, 9, 0);
        c.link("inside", 2, 4, 4, 8);
        let n = c.node(0);
        assert_eq!(n.relation_id, Some(id));
        assert_eq!(n.other_parents.len(), 1);
        assert_eq!(c.path(2, 7), [c.id(4)]);
    })
}

// Nghiệm thu P-M53: 6, 14, ưu tiên cạnh chắc và cắt đúng cạnh không chắc.
#[test]
fn mixed_cycle() {
    run(3, |c| {
        c.link("inside", 2, 4, -1, 0);
        c.link("inside", 2, 3, 1, 0);
        c.link("inside", 3, 2, -1, 0);
        c.link("stay", 0, 2, -1, 0);
        c.link("stay", 0, 4, -1, 0);
        assert_eq!(c.path(0, 2), [c.id(2), c.id(3)]);
        let n = c.node(2);
        assert!(n.certain);
        assert_eq!(n.other_parents[0].profile_id, c.id(4));
    })
}

// Nghiệm thu P-G06: 6c
#[test]
fn a_place_before_the_story_is_in_no_tree() {
    run(3, |c| {
        c.link("stay", 0, 2, 0, 0);
        c.link("inside", 3, 2, 0, 0);
        c.link("adjacent", 3, 4, 0, 0);
        assert_eq!(c.path(0, 0), [c.id(2)]);
        c.tx.execute(
            "INSERT INTO rel_spans(span_id,context_id,relation_id,start_mode,end_mode,before_story)
             SELECT randomblob(16),context_id,relation_id,'unknown','unknown',1 FROM rel_relations",
            [],
        )
        .unwrap();
        for at in [0, 1, 5] {
            assert!(c.path(0, at).is_empty());
            assert!(c.people(2, at).is_empty());
            for node in c.tree(at) {
                assert_eq!((node.parent_id, node.depth), (None, 0));
                assert!(node.other_parents.is_empty() && node.adjacent.is_empty());
            }
        }
    });
}

// Nghiệm thu P-G83: 9. Lý do kết thúc chỉ để hiện: nơi chốn vẫn hết ở Chương sau.
#[test]
fn a_death_reason_does_not_keep_a_place() {
    run(3, |c| {
        c.link("stay", 0, 2, 1, 1);
        let written = c.tx.execute("UPDATE rel_spans SET end_reason='death'", []);
        assert_eq!(written.unwrap(), 1);
        assert_eq!([1, 2].map(|at| c.people(2, at).len()), [1, 0]);
    });
}
