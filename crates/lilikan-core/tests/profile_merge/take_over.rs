//! Nghiệm thu P-G82 ca 9b: bản riêng đang giữ hàng của M3, M6, M7 thì không hoàn tác được.
//! Nghiệm thu P-K41: kỹ năng đi theo bản riêng và trở về, thuật ngữ chặn Hoàn tác.
use super::*;
use lilikan_core::{
    foundation::n1_vault::archive::{ArchiveOperation, archive},
    modules::{
        m02_wiki::copy::{MovedUses, copy_and_take_over, preview_take_over, undo_take_over},
        m03_rel::Bound::{Chapter, Unknown},
        m06_prop::{
            CreateProposition, NarrativePlace, PropositionMerge, add_profile_answer,
            create_proposition,
        },
        m10_tr::{TermInput, TermTakeOver, TrTermStatus, remove_term, save_term, set_term_status},
    },
};

const OWN: usize = 0;
const TAKE_OVER: &[&dyn ProfileTakeOverHook] = &[&SkillTakeOver, &TermTakeOver];

/// Chủ ghi hỏng giữa lượt, sau khi chủ đứng trước đã ghi.
struct Broken;
impl ProfileTakeOverHook for Broken {
    fn move_uses(
        &self,
        _: &Transaction<'_>,
        _: Uuid,
        _: &[Uuid],
        _: Uuid,
        counts: &mut TakeOverCounts,
    ) -> Result<(), AppError> {
        assert!(counts.skill_nodes > 0, "the skills must move first");
        Err(AppError::new("db.busy"))
    }
}
const INTERRUPTED: &[&dyn ProfileTakeOverHook] = &[&SkillTakeOver, &Broken];

impl Case {
    /// Kho có `p[0]` là bản riêng vừa nhận chỗ nối của một hồ sơ Dùng chung.
    fn with_own_copy() -> Self {
        let (mut f, shared) = Self::with_shared();
        f.p[OWN] = f.take(shared, TAKE_OVER).unwrap();
        f
    }

    /// Kho kèm một hồ sơ Dùng chung mà Truyện chưa dùng.
    fn with_shared() -> (Self, Uuid) {
        let f = Case::new();
        for key in ["wiki.stat", "wiki.prop"] {
            f.feature(key, true);
        }
        let library =
            f.v.read(DbFile::Workspace, |c| {
                Ok(c.query_row(
                    "SELECT scope_id FROM scopes WHERE scope_kind='library'",
                    [],
                    |row| row.get(0).map(Uuid::from_bytes),
                )?)
            })
            .unwrap();
        cfg_module_set(
            &f.v,
            CfgModuleSetReq {
                op_id: OpId::new(),
                target: ScopeTarget::Library(LibraryId(library)),
                change: ModuleChange::Feature {
                    feature_key: "wiki.prof".into(),
                    enabled: true.into(),
                },
            },
            2,
        )
        .unwrap();
        let shared = f.shared(library, "Ông Sáu");
        (f, shared)
    }

    fn shared(&self, library: Uuid, title: &str) -> Uuid {
        let shared = NewProfile {
            op_id: OpId::new(),
            scope_id: library,
            title,
            type_codes: &["character"],
        };
        create_profile(&self.v, &shared, 2).unwrap()
    }

    fn take(&self, shared: Uuid, hooks: &[&dyn ProfileTakeOverHook]) -> Result<Uuid, AppError> {
        copy_and_take_over(&self.v, OpId::new(), shared, self.s.0, 3, hooks).map(|copy| copy.id)
    }

    fn give_back(&self) -> Result<(), AppError> {
        self.give_back_with(TAKE_OVER)
    }

    fn give_back_with(&self, take_over: &[&dyn ProfileTakeOverHook]) -> Result<(), AppError> {
        let hooks: [&dyn ProfileMergeHook; 3] = [
            &RelationMerge(&WikiReadProvider),
            &PropositionMerge,
            &facts::FactsMerge(&self.timeline, &WikiReadProvider),
        ];
        undo_take_over(
            &self.v,
            OpId::new(),
            OpId(self.p[OWN]),
            6,
            &hooks,
            take_over,
        )
    }

    /// Loại nêu trong lỗi, sau khi kiểm không có gì được ghi.
    fn held(&self) -> Vec<String> {
        let state = || {
            self.v
                .read(DbFile::Workspace, |c| {
                    Ok(c.query_row(
                        "SELECT (SELECT count(*) FROM archive_ops),
                                (SELECT count(*) FROM core_events),
                                (SELECT count(*) FROM scope_shared_refs),
                                (SELECT lifecycle FROM objects WHERE object_id = ?1)",
                        [self.p[OWN].as_bytes()],
                        |row| {
                            Ok((
                                row.get::<_, i64>(0)?,
                                row.get::<_, i64>(1)?,
                                row.get::<_, i64>(2)?,
                                row.get::<_, String>(3)?,
                            ))
                        },
                    )?)
                })
                .unwrap()
        };
        let before = state();
        let error = self.give_back().unwrap_err();
        assert_eq!(error.code, "conflict.state");
        assert_eq!(state(), before);
        let fields = error.fields.unwrap();
        assert!(fields.iter().all(|field| field.reason_key == "in_use"));
        fields.into_iter().map(|field| field.field).collect()
    }

    fn cut(&self, id: Uuid) {
        self.v
            .write(DbFile::Workspace, |tx| {
                let request = ArchiveOperation {
                    op_id: OpId::new(),
                    root_object_id: id,
                    reason: None,
                    now: 5,
                };
                archive(tx, &request, &[])
            })
            .unwrap();
    }
}

#[test]
fn an_empty_copy_goes_back() {
    let f = Case::with_own_copy();
    f.give_back().unwrap();
}

// Quan hệ ở cả hai đầu, kể cả quan hệ đã cất: lượt gộp cũng chuyển chúng.
#[test]
fn a_relation_keeps_the_copy() {
    for (source, target) in [(OWN, 2), (2, OWN)] {
        let f = Case::with_own_copy();
        let id = f.edge("kính trọng", source, target, None);
        assert_eq!(f.held(), ["relations"]);
        f.cut(id);
        assert_eq!(f.held(), ["relations"]);
    }
    let f = Case::with_own_copy();
    f.edge("kính trọng", 1, 2, None);
    f.give_back().unwrap();
}

#[test]
fn a_rank_or_a_skill_keeps_the_copy() {
    for skill in [false, true] {
        let f = Case::with_own_copy();
        f.v.write(DbFile::Workspace, |tx| {
            if skill {
                let skills = Skills::new(tx, &WikiReadProvider, &f.timeline);
                let tree = skills.create_skill_tree(OpId::new(), f.s.0, "Võ", 3)?;
                let node = Uuid::new_v4().to_string();
                skills.upsert_skill(tree, &node, "Khinh công", None, 1)?;
                skills.record_skill(
                    OpId::new(),
                    f.c.0,
                    tree,
                    &node,
                    f.p[OWN],
                    Unknown,
                    false,
                    false,
                )?;
                return Ok(());
            }
            let ranks = Ranks::new(tx, &WikiReadProvider, &f.timeline);
            let system = ranks.create_rank_system(OpId::new(), f.s.0, "Bang", "character", 3)?;
            let captain = Uuid::new_v4().to_string();
            ranks.set_ranks(
                system,
                &[RankInput {
                    rank_id: captain.clone(),
                    name: "Đà chủ".into(),
                }],
            )?;
            let from = Chapter(f.ch[2].0);
            ranks.hold_rank(
                OpId::new(),
                f.c.0,
                system,
                f.p[OWN],
                Some(&captain),
                from,
                false,
            )?;
            Ok(())
        })
        .unwrap();
        let kind = if skill {
            "learned_skills"
        } else {
            "rank_holdings"
        };
        assert_eq!(f.held(), [kind]);
    }
}

// Người liên quan, đáp án; lượt và ghim cùng đọc ở một câu hỏi.
#[test]
fn a_proposition_keeps_the_copy() {
    for asked in [false, true] {
        let f = Case::with_own_copy();
        let id = create_proposition(
            &f.v,
            &WikiReadProvider,
            &TimelineReadProvider,
            &CreateProposition {
                op_id: OpId::new(),
                context_id: f.c,
                question: "Ai lấy ấn?".into(),
                note: String::new(),
                answers: vec!["Không ai cả".into()],
                participants: if asked {
                    vec![(f.p[OWN], "asker".into())]
                } else {
                    vec![]
                },
                start: NarrativePlace::Chapter(f.ch[0]),
            },
            3,
        )
        .unwrap();
        if !asked {
            let op = OpId::new();
            add_profile_answer(&f.v, &WikiReadProvider, f.c, id, op, f.p[OWN], 4).unwrap();
        }
        assert_eq!(f.held(), ["propositions"]);
    }
}

// Lượt và ghim chưa có lối tạo ngắn ở bộ thử nên đặt thẳng hàng vào hai bảng.
#[test]
fn a_turn_or_a_pin_keeps_the_copy() {
    for pinned in [false, true] {
        let f = Case::with_own_copy();
        let id = create_proposition(
            &f.v,
            &WikiReadProvider,
            &TimelineReadProvider,
            &CreateProposition {
                op_id: OpId::new(),
                context_id: f.c,
                question: "Ai lấy ấn?".into(),
                note: String::new(),
                answers: vec!["Không ai cả".into()],
                participants: vec![],
                start: NarrativePlace::Chapter(f.ch[0]),
            },
            3,
        )
        .unwrap();
        f.v.write(DbFile::Workspace, |tx| {
            let added = if pinned {
                tx.execute(
                    "INSERT INTO prop_pins(context_id,proposition_id,profile_id,profile_kind,sort)
                     VALUES(?1,?2,?3,'wiki_profile',0)",
                    params![f.c.to_bytes(), id.as_bytes(), f.p[OWN].as_bytes()],
                )?
            } else {
                let turn = Uuid::new_v4();
                tx.execute(
                    "INSERT INTO prop_turns(turn_id,context_id,proposition_id,chapter_id,sort)
                     VALUES(?1,?2,?3,?4,0)",
                    params![
                        turn.as_bytes(),
                        f.c.to_bytes(),
                        id.as_bytes(),
                        f.ch[1].to_bytes()
                    ],
                )?;
                tx.execute(
                    "INSERT INTO prop_turn_people(turn_id,subject_id,subject_kind,role_code)
                     VALUES(?1,?2,'wiki_profile','told')",
                    params![turn.as_bytes(), f.p[OWN].as_bytes()],
                )?
            };
            assert_eq!(added, 1);
            Ok(())
        })
        .unwrap();
        assert_eq!(f.held(), ["propositions"]);
    }
}

// Dữ kiện đã gỡ không tính; nhiều loại thì nêu đủ.
#[test]
fn a_fact_keeps_the_copy_until_it_is_removed() {
    let f = Case::with_own_copy();
    let fact = f.fact(OWN, 3, A);
    assert_eq!(f.held(), ["facts"]);
    let relation = f.edge("kính trọng", OWN, 2, None);
    assert_eq!(f.held(), ["relations", "facts"]);
    f.v.write(DbFile::Workspace, |tx| {
        tx.execute(
            "DELETE FROM rel_relations WHERE relation_id=?1",
            [relation.as_bytes()],
        )?;
        tx.execute(
            "UPDATE moc_fact_states SET removed_utc_ms=5 WHERE fact_id=?1",
            [fact.as_bytes()],
        )?;
        Ok(())
    })
    .unwrap();
    f.give_back().unwrap();
}

impl Case {
    /// Cây có đúng một kỹ năng gắn `profile`.
    fn skill_tree(&self, story: StoryId, profile: Uuid) -> Uuid {
        self.v
            .write(DbFile::Workspace, |tx| {
                let skills = Skills::new(tx, &WikiReadProvider, &self.timeline);
                let tree = skills.create_skill_tree(OpId::new(), story.0, "Võ", 3)?;
                let node = Uuid::new_v4().to_string();
                skills.upsert_skill(tree, &node, "Kiếm pháp Bến Gió", Some(profile), 1)?;
                Ok(tree)
            })
            .unwrap()
    }

    /// Hồ sơ ghi ở kỹ năng của từng cây, đúng như đang lưu.
    fn skill_profiles(&self, trees: &[Uuid]) -> Vec<Uuid> {
        self.v
            .read(DbFile::Workspace, |c| {
                trees
                    .iter()
                    .map(|tree| {
                        Ok(c.query_row(
                            "SELECT profile_id FROM rel_skill_nodes WHERE tree_id=?1",
                            [tree.as_bytes()],
                            |row| row.get(0).map(Uuid::from_bytes),
                        )?)
                    })
                    .collect()
            })
            .unwrap()
    }

    fn other_story(&self) -> StoryId {
        let story = lib_story_create(&self.v, LibStoryCreateReq { op_id: OpId::new() }, 1)
            .unwrap()
            .story_id;
        for key in ["wiki.prof", "wiki.stat"] {
            cfg_module_set(
                &self.v,
                CfgModuleSetReq {
                    op_id: OpId::new(),
                    target: ScopeTarget::Story(story),
                    change: ModuleChange::Feature {
                        feature_key: key.into(),
                        enabled: true.into(),
                    },
                },
                2,
            )
            .unwrap();
        }
        story
    }

    fn uses_of(&self, shared: Uuid) -> MovedUses {
        preview_take_over(&self.v, shared, self.s.0, TAKE_OVER).unwrap()
    }

    /// Những bảng mà một lượt bị hủy phải để nguyên.
    fn saved(&self) -> Vec<String> {
        [
            "objects",
            "wiki_profiles",
            "scope_shared_refs",
            "archive_ops",
            "core_events",
            "rel_skill_nodes",
            "tr_terms",
        ]
        .iter()
        .flat_map(|table| {
            self.v
                .read(DbFile::Workspace, |c| {
                    let mut query = c.prepare(&format!("SELECT * FROM {table} ORDER BY 1, 2"))?;
                    let width = query.column_count();
                    let rows = query
                        .query_map([], |row| {
                            (0..width)
                                .map(|n| row.get_ref(n).map(|cell| format!("{table} {cell:?}")))
                                .collect::<rusqlite::Result<String>>()
                        })?
                        .collect::<rusqlite::Result<Vec<_>>>()?;
                    Ok(rows)
                })
                .unwrap()
        })
        .collect()
    }

    fn term(&self, profile: Uuid) -> Uuid {
        let input = TermInput {
            profile_id: Some(profile),
            source_lang: "vi".into(),
            source_text: "Ông Sáu".into(),
            target_lang: "en".into(),
            target_text: "Old Six".into(),
            note: None,
        };
        self.v
            .write(DbFile::Workspace, |tx| save_term(tx, self.s, None, &input))
            .unwrap()
    }
}

// Nghiệm thu P-K41 ca 1, 2, 5, 6, 7: cây đang dùng, cây ở Lưu trữ, kỹ năng ghi dưới ID đã gộp đều
// đi theo và trở về, dù Truyện chỉ dùng bản chung ở đó và công tắc cấp bậc đã tắt.
#[test]
fn skills_follow_the_copy_and_return() {
    let (mut f, shared) = Case::with_shared();
    f.feature("wiki.stat", true);
    let library =
        f.v.read(DbFile::Workspace, |c| {
            Ok(c.query_row(
                "SELECT owner_scope_id FROM objects WHERE object_id=?1",
                [shared.as_bytes()],
                |row| row.get(0).map(Uuid::from_bytes),
            )?)
        })
        .unwrap();
    let merged = f.shared(library, "Sáu đò");
    let other = f.skill_tree(f.other_story(), shared);
    let trees = [
        f.skill_tree(f.s, shared),
        f.skill_tree(f.s, shared),
        f.skill_tree(f.s, merged),
    ];
    f.cut(trees[1]);
    merge_profiles(&f.v, OpId::new(), merged, shared, 3).unwrap();
    // Hồ sơ khác của Truyện không liên quan.
    let beside = f.skill_tree(f.s, f.p[2]);
    for key in ["wiki.stat", "wiki.rel"] {
        f.feature(key, false);
    }

    let before = f.saved();
    let uses = f.uses_of(shared);
    assert_eq!(
        uses,
        MovedUses {
            text_links: 0,
            attribute_refs: 0,
            skill_nodes: 3
        }
    );
    assert_eq!(f.saved(), before);

    let copy = copy_and_take_over(&f.v, OpId::new(), shared, f.s.0, 3, TAKE_OVER).unwrap();
    assert_eq!(copy.moved, Some(uses));
    f.p[OWN] = copy.id;
    assert_eq!(f.skill_profiles(&trees), [copy.id; 3]);
    assert_eq!(f.skill_profiles(&[other, beside]), [shared, f.p[2]]);
    assert_eq!(f.uses_of(shared), MovedUses::default());

    f.give_back().unwrap();
    assert_eq!(f.skill_profiles(&trees), [shared; 3]);
    assert_eq!(f.skill_profiles(&[other, beside]), [shared, f.p[2]]);
}

// Nghiệm thu P-K41 ca 1, Bất biến 1: hỏng sau khi kỹ năng đã ghi thì cả hai chiều không đổi gì.
#[test]
fn a_failure_after_the_skills_moved_changes_nothing() {
    let (mut f, shared) = Case::with_shared();
    f.feature("wiki.stat", true);
    let tree = f.skill_tree(f.s, shared);
    let before = f.saved();
    assert_eq!(f.take(shared, INTERRUPTED).unwrap_err().code, "db.busy");
    assert_eq!(f.saved(), before);

    f.p[OWN] = f.take(shared, TAKE_OVER).unwrap();
    let before = f.saved();
    assert_eq!(f.give_back_with(INTERRUPTED).unwrap_err().code, "db.busy");
    assert_eq!(f.saved(), before);
    f.give_back().unwrap();
    assert_eq!(f.skill_profiles(&[tree]), [shared]);
}

// Nghiệm thu P-K41 ca 3: kỹ năng gắn sau lượt sao chép cũng về bản chung nếu Truyện từng dùng nó,
// còn không thì từ chối như chỗ nối trong bài.
#[test]
fn a_skill_added_to_the_copy_returns_only_to_a_profile_the_story_used() {
    for used in [true, false] {
        let (mut f, shared) = Case::with_shared();
        f.feature("wiki.stat", true);
        let mut trees = vec![];
        if used {
            trees.push(f.skill_tree(f.s, shared));
        }
        f.p[OWN] = f.take(shared, TAKE_OVER).unwrap();
        trees.push(f.skill_tree(f.s, f.p[OWN]));
        let before = f.saved();
        let undone = f.give_back();
        if used {
            undone.unwrap();
            assert_eq!(f.skill_profiles(&trees), [shared; 2]);
        } else {
            assert_eq!(undone.unwrap_err().code, "conflict.state");
            assert_eq!(f.saved(), before);
        }
    }
}

// Nghiệm thu P-K41 ca 4, 7: thuật ngữ ở trạng thái nào cũng chặn, kể cả khi đã tắt; gỡ thì hết chặn.
#[test]
fn a_term_keeps_the_copy() {
    let f = Case::with_own_copy();
    f.feature("lang.term", true);
    let term = f.term(f.p[OWN]);
    assert_eq!(f.held(), ["terms"]);
    f.v.write(DbFile::Workspace, |tx| {
        set_term_status(tx, f.s, term, TrTermStatus::Rejected)
    })
    .unwrap();
    f.feature("lang.term", false);
    assert_eq!(f.held(), ["terms"]);
    f.fact(OWN, 3, A);
    assert_eq!(f.held(), ["facts", "terms"]);

    let f = Case::with_own_copy();
    f.feature("lang.term", true);
    let term = f.term(f.p[OWN]);
    f.term(f.p[2]);
    f.v.write(DbFile::Workspace, |tx| remove_term(tx, f.s, term))
        .unwrap();
    f.give_back().unwrap();
}
