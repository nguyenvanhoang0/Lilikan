//! Nghiệm thu P-G82 ca 9b: bản riêng đang giữ hàng của M3, M6, M7 thì không hoàn tác được.
use super::*;
use lilikan_core::{
    foundation::n1_vault::archive::{ArchiveOperation, archive},
    modules::{
        m02_wiki::copy::{copy_and_take_over, undo_take_over},
        m03_rel::Bound::{Chapter, Unknown},
        m06_prop::{
            CreateProposition, NarrativePlace, PropositionMerge, add_profile_answer,
            create_proposition,
        },
    },
};

const OWN: usize = 0;

impl Case {
    /// Kho có `p[0]` là bản riêng vừa nhận chỗ nối của một hồ sơ Dùng chung.
    fn with_own_copy() -> Self {
        let mut f = Case::new();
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
        let shared = NewProfile {
            op_id: OpId::new(),
            scope_id: library,
            title: "Ông Sáu",
            type_codes: &["character"],
        };
        let shared = create_profile(&f.v, &shared, 2).unwrap();
        f.p[OWN] = copy_and_take_over(&f.v, OpId::new(), shared, f.s.0, 3)
            .unwrap()
            .id;
        f
    }

    fn give_back(&self) -> Result<(), AppError> {
        let hooks: [&dyn ProfileMergeHook; 3] = [
            &RelationMerge(&WikiReadProvider),
            &PropositionMerge,
            &facts::FactsMerge(&self.timeline, &WikiReadProvider),
        ];
        undo_take_over(&self.v, OpId::new(), OpId(self.p[OWN]), 6, &hooks)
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
