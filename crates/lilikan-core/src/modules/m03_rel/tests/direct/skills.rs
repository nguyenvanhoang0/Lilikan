//! P-M55 · Cây kỹ năng trên kho thật, dùng lại Timeline kiểm soát được của P-M54.
use super::ranks::{Line, flag, merge_request, review_items};
use super::*;
use crate::{
    contracts::profile_merge::{ProfileMergeHook, ReviewKind},
    foundation::n1_vault::archive,
};

const SWORD: &str = "00000000-0000-4000-8000-00000000000a";
const QI: &str = "00000000-0000-4000-8000-00000000000b";
const LIGHT: &str = "00000000-0000-4000-8000-00000000000c";
const FLY: &str = "00000000-0000-4000-8000-00000000000d";
const EXTRA: &str = "00000000-0000-4000-8000-00000000000e";

// Hồ sơ số 3 chỉ là Sinh vật, còn lại theo thẻ của Wiki giả.
struct Beasts<'a>(&'a Wiki);
impl WikiProvider<Transaction<'_>> for Beasts<'_> {
    fn resolve(&self, tx: &Transaction, req: ResolveRequest) -> Result<Uuid, AppError> {
        self.0.resolve(tx, req)
    }
    fn profile_get(
        &self,
        tx: &Transaction,
        req: ProfileGetRequest,
    ) -> Result<ProfileGetResult, AppError> {
        let mut result = self.0.profile_get(tx, req)?;
        for card in &mut result.profiles {
            if card.id == self.0.0[3] {
                card.types = vec!["creature".into()];
            }
        }
        Ok(result)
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
}

struct Case<'a, 'db> {
    f: &'a Fixture,
    tx: &'a Transaction<'db>,
    skills: Skills<'a, 'db>,
    tree: Uuid,
    scenes: [Uuid; 2],
}
type Outcome = (SkillState, Option<Vec<String>>);
impl Case<'_, '_> {
    fn chapter(&self, number: usize) -> Bound {
        Bound::Chapter(self.f.chapters[number - 1])
    }
    fn hanh(&self) -> Uuid {
        self.f.wiki.0[0]
    }
    fn write(
        &self,
        learner: Uuid,
        node: &str,
        from: Bound,
        lost: bool,
    ) -> Result<SkillRecord, AppError> {
        let op = OpId::new();
        self.skills.record_skill(
            op,
            self.f.context,
            self.tree,
            node,
            learner,
            from,
            lost,
            false,
        )
    }
    fn learn(&self, node: &str, from: Bound) -> Result<SkillRecord, AppError> {
        self.write(self.hanh(), node, from, false)
    }
    fn lose(&self, node: &str, from: Bound) -> Result<SkillRecord, AppError> {
        self.write(self.hanh(), node, from, true)
    }
    fn all(&self, learner: Uuid, unit: Bound) -> Result<SkillsAt, AppError> {
        self.skills
            .skills_at(self.f.context, self.tree, learner, unit)
    }
    fn at(&self, node: &str, unit: Bound) -> Outcome {
        self.of(self.hanh(), node, unit)
    }
    fn of(&self, learner: Uuid, node: &str, unit: Bound) -> Outcome {
        let all = self.all(learner, unit).unwrap();
        let skill = all.skills.into_iter().find(|s| s.node_id == node).unwrap();
        (skill.state, skill.missing.map(|m| m.node_ids))
    }
    fn stored(&self) -> Vec<Vec<Vec<Value>>> {
        [
            "objects",
            "rel_skill_trees",
            "rel_skill_nodes",
            "rel_skill_prereqs",
            "rel_skill_learned",
        ]
        .map(|table| rows(self.tx, &format!("SELECT * FROM {table} ORDER BY 1,2,3")))
        .to_vec()
    }
    /// Bị từ chối đúng mã và không ghi gì, kể cả khi bên gọi không hoàn tác.
    fn rejects<T: std::fmt::Debug>(
        &self,
        code: &str,
        action: impl FnOnce() -> Result<T, AppError>,
    ) -> AppError {
        let before = self.stored();
        let error = action().unwrap_err();
        assert_eq!(error.code, code, "{error:?}");
        assert_eq!(before, self.stored(), "rows changed on rejection");
        error
    }
    fn archive(&self, object: Uuid) -> Result<(), AppError> {
        let request = archive::ArchiveOperation {
            root_object_id: object,
            op_id: OpId::new(),
            reason: None,
            now: 2,
        };
        archive::archive(self.tx, &request, &[])
    }
}
fn ids_of(ids: &[&str]) -> Option<Vec<String>> {
    Some(ids.iter().map(|id| id.to_string()).collect())
}
use SkillState::{Learned, Lost, NotLearned};

// Cây «Kiếm thuật»: Kiếm khí cần Cầm kiếm, Ngự kiếm cần cả Kiếm khí lẫn Khinh công.
fn run(f: &Fixture, body: impl FnOnce(Case) -> Result<(), AppError>) -> Uuid {
    let line = Line(f.chapters[2], [Uuid::new_v4(), Uuid::new_v4()]);
    let wiki = Beasts(&f.wiki);
    f.vault
        .write(DbFile::Workspace, |tx| {
            flag(tx, f, "wiki.stat", true);
            flag(tx, f, "tl.lin", true);
            for id in line.1 {
                create_object(tx, id, "tl_scene", Some(f.scope), 1)?;
            }
            let skills = Skills::new(tx, &wiki, &line);
            let tree = skills.create_skill_tree(OpId::new(), f.scope, "Kiếm thuật", 1)?;
            for (sort, id, name) in [
                (1, SWORD, "Cầm kiếm"),
                (2, QI, "Kiếm khí"),
                (3, LIGHT, "Khinh công"),
                (4, FLY, "Ngự kiếm"),
            ] {
                skills.upsert_skill(tree, id, name, None, sort)?;
            }
            skills.set_prerequisites(tree, QI, PrereqMode::All, &[SWORD])?;
            // Đảo thứ tự nhập, đọc ra vẫn theo thứ tự cây.
            skills.set_prerequisites(tree, FLY, PrereqMode::All, &[LIGHT, QI])?;
            body(Case {
                f,
                tx,
                skills,
                tree,
                scenes: line.1,
            })?;
            Ok(tree)
        })
        .unwrap()
}

// Nghiệm thu P-M55 ca 1.
#[test]
fn follows_learning_and_loss_after_reopen() {
    let f = Fixture::new();
    let tree = run(&f, |c| {
        assert_eq!(c.learn(SWORD, c.chapter(2))?.missing, None);
        assert_eq!(c.learn(QI, c.chapter(4))?.missing, None);
        assert_eq!(c.lose(QI, c.chapter(9))?.missing, None);
        let fly = c.learn(FLY, c.chapter(6))?.missing;
        let expected = SkillCondition {
            mode: PrereqMode::All,
            node_ids: vec![LIGHT.into()],
        };
        assert_eq!(fly, Some(expected));
        Ok(())
    });
    let Fixture {
        vault,
        _dir: dir,
        wiki,
        context,
        chapters,
        ..
    } = f;
    drop(vault);
    let line = Line(Uuid::nil(), [Uuid::nil(); 2]);
    dir.open()
        .write(DbFile::Workspace, |tx| {
            let skills = Skills::new(tx, &wiki, &line);
            let had = |chapter: usize| -> Vec<String> {
                let unit = Bound::Chapter(chapters[chapter - 1]);
                let all = skills.skills_at(context, tree, wiki.0[0], unit).unwrap();
                assert!(!all.uncertain);
                let learned = all.skills.into_iter().filter(|s| s.state == Learned);
                learned.map(|s| s.node_id).collect()
            };
            assert_eq!(had(1), Vec::<String>::new());
            assert_eq!(had(5), [SWORD, QI]);
            // Ngự kiếm ghi thêm ở Chương 6 vẫn còn, Kiếm khí đã mất.
            assert_eq!(had(10), [SWORD, FLY]);
            Ok(())
        })
        .unwrap();
}

// Nghiệm thu P-M55 ca 2 và bất biến 2: xóa hàng học thì hàng mất còn lại vẫn đọc ra đã mất.
#[test]
fn learns_again_after_loss() {
    run(&Fixture::new(), |c| {
        let first = c.learn(SWORD, c.chapter(4))?.learn_id;
        c.lose(SWORD, c.chapter(9))?;
        c.learn(SWORD, c.chapter(12))?;
        assert_eq!(c.at(SWORD, c.chapter(10)).0, Lost);
        assert_eq!(c.at(SWORD, c.chapter(12)).0, Learned);
        c.skills.delete_skill_record(first)?;
        assert_eq!(c.at(SWORD, c.chapter(5)).0, NotLearned);
        assert_eq!(c.at(SWORD, c.chapter(10)).0, Lost);
        c.rejects("notfound.object", || c.skills.delete_skill_record(first));
        Ok(())
    });
}

// Nghiệm thu P-M55 ca 3 và phần `ids` của Hợp đồng.
#[test]
fn rejects_prerequisite_cycles() {
    run(&Fixture::new(), |c| {
        let set = |node, mode, ids: &[&str]| c.skills.set_prerequisites(c.tree, node, mode, ids);
        for (node, mode, ids) in [
            (SWORD, PrereqMode::All, [FLY]),
            (SWORD, PrereqMode::Any, [QI]),
            (SWORD, PrereqMode::All, [SWORD]),
        ] {
            let error = c.rejects("input.invalid", || set(node, mode, &ids));
            assert_issue(error, "ids", "cycle");
        }
        for ids in [[SWORD, SWORD], [SWORD, EXTRA]] {
            let error = c.rejects("input.invalid", || set(LIGHT, PrereqMode::All, &ids));
            assert_issue(error, "ids", "invalid");
        }
        // Bỏ hết điều kiện của Ngự kiếm thì chiều ngược lại hợp lệ.
        set(FLY, PrereqMode::All, &[])?;
        set(SWORD, PrereqMode::All, &[FLY])?;
        let level = |id: &str| {
            let tree = c.skills.skill_tree(c.tree).unwrap();
            tree.skills.iter().find(|s| s.node_id == id).unwrap().level
        };
        assert_eq!([FLY, SWORD, QI].map(level), [0, 1, 2]);
        Ok(())
    });
}

// Nghiệm thu P-M55 ca 4.
#[test]
fn any_mode_needs_one_skill() {
    run(&Fixture::new(), |c| {
        c.skills
            .set_prerequisites(c.tree, FLY, PrereqMode::Any, &[LIGHT, QI])?;
        assert_eq!(c.at(FLY, c.chapter(1)), (NotLearned, ids_of(&[QI, LIGHT])));
        c.learn(LIGHT, c.chapter(2))?;
        assert_eq!(c.learn(FLY, c.chapter(3))?.missing, None);
        assert_eq!(c.at(FLY, c.chapter(3)), (Learned, None));
        // Học trước khi có kỹ năng nào thì nêu cả nhóm.
        let early = c.write(c.f.wiki.0[2], FLY, c.chapter(3), false)?;
        let missing = early.missing.unwrap();
        assert_eq!(missing.mode, PrereqMode::Any);
        assert_eq!(missing.node_ids, [QI, LIGHT]);
        Ok(())
    });
}

// Nghiệm thu P-M55 ca 5 và bất biến 5: đang có thì tính tại mốc học, còn lại tại mốc tra.
#[test]
fn reports_prerequisite_lost_before_learning() {
    run(&Fixture::new(), |c| {
        c.learn(SWORD, c.chapter(2))?;
        c.lose(SWORD, c.chapter(4))?;
        assert_eq!(c.at(QI, c.chapter(3)), (NotLearned, None));
        assert_eq!(c.at(QI, c.chapter(5)), (NotLearned, ids_of(&[SWORD])));
        let qi = c.learn(QI, c.chapter(5))?;
        assert_eq!(qi.missing.unwrap().node_ids, [SWORD]);
        c.learn(SWORD, c.chapter(7))?;
        assert_eq!(c.at(QI, c.chapter(8)), (Learned, ids_of(&[SWORD])));
        c.lose(QI, c.chapter(9))?;
        assert_eq!(c.at(QI, c.chapter(10)), (Lost, None));
        Ok(())
    });
}

// Nghiệm thu P-M55 ca 6 và bất biến 1, 3: hai hàng cùng vị trí thì hàng gắn cảnh thắng.
#[test]
fn one_row_per_moment_and_scene_wins() {
    run(&Fixture::new(), |c| {
        c.learn(SWORD, c.chapter(3))?;
        for lost in [false, true] {
            c.rejects("conflict.state", || {
                c.write(c.hanh(), SWORD, c.chapter(3), lost)
            });
        }
        c.learn(LIGHT, Bound::Unknown)?;
        c.rejects("conflict.state", || c.learn(LIGHT, Bound::Unknown));
        // Mất ở cảnh đầu của chính Chương 3.
        c.lose(SWORD, Bound::Scene(c.scenes[0]))?;
        assert_eq!(c.at(SWORD, c.chapter(3)).0, Lost);
        // Chương đứng trước cảnh ở cùng vị trí, nên chưa có gì để mất.
        let other = c.f.wiki.0[2];
        c.write(other, SWORD, Bound::Scene(c.scenes[0]), false)?;
        let error = c.rejects("input.invalid", || {
            c.write(other, SWORD, c.chapter(3), true)
        });
        assert_issue(error, "lost", "not_learned");
        Ok(())
    });
}

// Nghiệm thu P-C33 dòng 31 (P-M55): cây dùng chung cho mọi nhánh của Truyện, nhưng việc học là
// của từng nhánh.
#[test]
fn ignores_records_of_another_context() {
    run(&Fixture::new(), |c| {
        let branch = Uuid::new_v4();
        create_object(c.tx, branch, "context", Some(c.f.scope), 1)?;
        c.tx.execute(
            "INSERT INTO contexts VALUES(?,?,?,'branch','Tuyến khác',1)",
            params![
                branch.as_bytes(),
                c.f.scope.as_bytes(),
                c.f.context.as_bytes()
            ],
        )?;
        c.skills.record_skill(
            OpId::new(),
            branch,
            c.tree,
            SWORD,
            c.hanh(),
            Bound::Unknown,
            false,
            false,
        )?;
        assert_eq!(c.at(SWORD, c.chapter(5)), (NotLearned, None));
        // Điều kiện học ở nhánh khác cũng không tính là đã có.
        let qi = c.learn(QI, c.chapter(4))?;
        assert_eq!(qi.missing.unwrap().node_ids, [SWORD]);
        Ok(())
    });
}

// Nghiệm thu P-M55 ca 7, 21.
#[test]
fn removes_only_unused_skills() {
    run(&Fixture::new(), |c| {
        let remove = |node| c.skills.remove_skill(c.tree, node);
        c.rejects("conflict.state", || remove(QI));
        // Ngự kiếm chưa ai học và không ai cần: điều kiện của nó đi theo.
        remove(FLY)?;
        let left = rows(c.tx, "SELECT node_id FROM rel_skill_prereqs");
        assert_eq!(left, [[Value::Text(QI.into())]]);
        let record = c.learn(QI, c.chapter(4))?;
        c.rejects("conflict.state", || remove(QI));
        c.skills.delete_skill_record(record.learn_id)?;
        remove(QI)?;
        c.rejects("notfound.object", || remove(QI));
        Ok(())
    });
}

// Nghiệm thu P-M55 ca 8.
#[test]
fn only_characters_and_creatures_learn() {
    run(&Fixture::new(), |c| {
        let place = c.f.wiki.0[4];
        let error = c.rejects("input.invalid", || {
            c.write(place, SWORD, c.chapter(2), false)
        });
        assert_issue(error, "learner_id", "profile_type_mismatch");
        for learner in [c.hanh(), c.f.wiki.0[3]] {
            c.write(learner, SWORD, c.chapter(2), false)?;
            assert_eq!(c.of(learner, SWORD, c.chapter(2)).0, Learned);
        }
        Ok(())
    });
}

// Nghiệm thu P-M55 ca 9 và bất biến 8: hồ sơ của kỹ năng và người học đều theo ID hiện hành.
#[test]
fn follows_merged_profiles() {
    run(&Fixture::new(), |c| {
        let [.., current, _, _, _, merged] = c.f.wiki.0;
        let put = |id| c.skills.upsert_skill(c.tree, SWORD, "Cầm kiếm", id, 1);
        put(Some(merged))?;
        let saved = rows(c.tx, "SELECT profile_id FROM rel_skill_nodes WHERE sort=1");
        assert_eq!(saved, [[Value::Blob(current.as_bytes().to_vec())]]);
        // Gộp sau khi ghi: hàng còn ID cũ, đọc vẫn ra ID hiện hành.
        c.tx.execute(
            "UPDATE rel_skill_nodes SET profile_id=? WHERE sort=1",
            [merged.as_bytes()],
        )?;
        let tree = c.skills.skill_tree(c.tree)?;
        assert_eq!(tree.skills[0].profile_id, Some(current));
        c.write(merged, SWORD, c.chapter(2), false)?;
        for learner in [merged, current] {
            assert_eq!(c.of(learner, SWORD, c.chapter(2)).0, Learned);
        }
        c.rejects("notfound.object", || put(Some(Uuid::new_v4())));
        c.archive(c.f.wiki.0[2])?;
        let error = c.rejects("notfound.archived", || put(Some(c.f.wiki.0[2])));
        assert_eq!(error.detail.as_deref(), Some("profile_id"));
        // Hồ sơ của Thư viện dùng được, của Truyện khác thì không.
        let library: Uuid = c.tx.query_row(
            "SELECT scope_id FROM scopes WHERE scope_kind='library'",
            [],
            |r| r.get(0).map(Uuid::from_bytes),
        )?;
        let story = Uuid::new_v4();
        create_object(c.tx, story, "story", None, 1)?;
        c.tx.execute(
            "INSERT INTO scopes(scope_id,scope_kind,created_utc_ms) VALUES(?,'story',1)",
            [story.as_bytes()],
        )?;
        let [shared, foreign] = [library, story].map(|owner| {
            let id = Uuid::new_v4();
            create_object(c.tx, id, "wiki_profile", Some(owner), 1).unwrap();
            id
        });
        put(Some(shared))?;
        c.rejects("notfound.object", || put(Some(foreign)));
        Ok(())
    });
}

// Nghiệm thu P-M55 ca 11 và bất biến 6. Mỗi kỹ năng cần một ở tầng liền trước và một gốc,
// nên tầng ngắn nhất luôn là 1, chỉ đường dài nhất mới cho đủ 12 tầng.
#[test]
fn reads_three_hundred_skills() {
    run(&Fixture::new(), |c| {
        let tree = c
            .skills
            .create_skill_tree(OpId::new(), c.f.scope, "Lớn", 1)?;
        let ids: Vec<_> = (0..300)
            .map(|i| Uuid::from_u128(0x7000_0000 + i).to_string())
            .collect();
        for (i, id) in ids.iter().enumerate() {
            c.skills
                .upsert_skill(tree, id, "Skill", None, 300 - i as i64)?;
            if i >= 25 {
                let mut requires = vec![ids[i - 25].as_str()];
                if i >= 50 {
                    requires.push(&ids[i % 25]);
                }
                c.skills
                    .set_prerequisites(tree, id, PrereqMode::All, &requires)?;
            }
        }
        for id in ids.iter().step_by(2) {
            let op = OpId::new();
            c.skills.record_skill(
                op,
                c.f.context,
                tree,
                id,
                c.hanh(),
                c.chapter(2),
                false,
                false,
            )?;
        }
        let read = c.skills.skill_tree(tree)?;
        assert_eq!(read.skills.len(), 300);
        assert_eq!(read.skills[0].node_id, ids[299]);
        assert_eq!(read.skills[0].level, 11);
        for (i, id) in ids.iter().enumerate() {
            assert_eq!(read.skills[299 - i].node_id, *id);
            assert_eq!(read.skills[299 - i].level, i / 25);
        }
        let all = c
            .skills
            .skills_at(c.f.context, tree, c.hanh(), c.chapter(3))?;
        for (i, skill) in all.skills.iter().rev().enumerate() {
            assert_eq!(skill.node_id, ids[i]);
            assert_eq!(skill.state == Learned, i % 2 == 0);
        }
        Ok(())
    });
}

// Nghiệm thu P-M55 ca 12.
#[test]
fn follows_feature_switches() {
    run(&Fixture::new(), |c| {
        c.learn(SWORD, c.chapter(2))?;
        let id = c.learn(LIGHT, c.chapter(2))?.learn_id;
        for off in ["wiki.stat", "wiki.prof"] {
            flag(c.tx, c.f, off, false);
            let set = |ids: &[&str]| {
                c.skills
                    .set_prerequisites(c.tree, LIGHT, PrereqMode::All, ids)
            };
            for error in [
                c.rejects("module.off", || c.learn(QI, c.chapter(4))),
                c.rejects("module.off", || c.skills.delete_skill_record(id)),
                c.rejects("module.off", || c.skills.rename_skill_tree(c.tree, "X")),
                c.rejects("module.off", || c.skills.remove_skill(c.tree, FLY)),
                c.rejects("module.off", || set(&[SWORD])),
                c.rejects("module.off", || {
                    c.skills.upsert_skill(c.tree, EXTRA, "X", None, 9)
                }),
                c.rejects("module.off", || {
                    c.skills
                        .create_skill_tree(OpId::new(), c.f.scope, "Cây khác", 1)
                }),
                c.rejects("module.off", || {
                    c.skills
                        .set_skill_tree_archived(c.tree, true, OpId::new(), 2)
                }),
            ] {
                assert_eq!(error.detail.as_deref(), Some(off));
            }
            let tree = c.skills.skill_tree(c.tree).map(|t| t.skills.len());
            let all = c.all(c.hanh(), c.chapter(3)).map(|a| a.skills.len());
            if off == "wiki.stat" {
                assert_eq!((tree.unwrap(), all.unwrap()), (4, 4));
            } else {
                for error in [tree.unwrap_err(), all.unwrap_err()] {
                    assert_eq!(error.code, "contract.provider_off");
                    assert_eq!(error.detail.as_deref(), Some("wiki.prof"));
                }
            }
            flag(c.tx, c.f, off, true);
        }
        // Quan hệ tắt không ảnh hưởng cây kỹ năng.
        flag(c.tx, c.f, "wiki.rel", false);
        c.learn(QI, c.chapter(4))?;
        assert_eq!(c.at(QI, c.chapter(4)), (Learned, None));
        Ok(())
    });
}

// Nghiệm thu P-M55 ca 13.
#[test]
fn archived_tree_is_read_only() {
    run(&Fixture::new(), |c| {
        let id = c.learn(SWORD, c.chapter(2))?.learn_id;
        let archived = |on| c.skills.set_skill_tree_archived(c.tree, on, OpId::new(), 2);
        archived(true)?;
        c.rejects("notfound.archived", || c.learn(QI, c.chapter(4)));
        c.rejects("notfound.archived", || c.skills.delete_skill_record(id));
        c.rejects("notfound.archived", || {
            c.skills.rename_skill_tree(c.tree, "X")
        });
        c.rejects("notfound.archived", || {
            c.skills
                .set_prerequisites(c.tree, LIGHT, PrereqMode::All, &[SWORD])
        });
        c.rejects("notfound.archived", || {
            c.skills.upsert_skill(c.tree, EXTRA, "X", None, 9)
        });
        c.rejects("notfound.archived", || c.skills.remove_skill(c.tree, FLY));
        assert!(c.skills.skill_tree(c.tree)?.archived);
        assert_eq!(c.at(SWORD, c.chapter(3)).0, Learned);
        archived(false)?;
        c.skills.rename_skill_tree(c.tree, "Kiếm đạo")?;
        assert_eq!(c.skills.skill_tree(c.tree)?.name, "Kiếm đạo");
        Ok(())
    });
}

// Nghiệm thu P-M55 ca 14 và MHT-06, kèm gửi lại lượt tạo cây.
#[test]
fn retries_return_the_first_record() {
    run(&Fixture::new(), |c| {
        let first = c.learn(QI, c.chapter(4))?;
        assert_eq!(first.missing.unwrap().node_ids, [SWORD]);
        let op = OpId(first.learn_id);
        let send = |node, learner, from, lost| {
            c.skills
                .record_skill(op, c.f.context, c.tree, node, learner, from, lost, false)
        };
        // Điều kiện học bù ở Chương 2: gửi lại tính `missing` theo dữ liệu hiện nay.
        c.learn(SWORD, c.chapter(2))?;
        let again = send(QI, c.hanh(), c.chapter(4), false)?;
        assert_eq!((again.learn_id, again.missing), (op.0, None));
        c.rejects("conflict.state", || {
            send(FLY, c.hanh(), c.chapter(4), false)
        });
        c.rejects("conflict.state", || send(QI, c.hanh(), c.chapter(5), false));
        c.rejects("conflict.state", || send(QI, c.hanh(), c.chapter(4), true));
        // Nơi chốn không học được, nhưng khác ý định đã lưu nên là conflict.state.
        c.rejects("conflict.state", || {
            send(QI, c.f.wiki.0[4], c.chapter(4), false)
        });
        // Người học đã gộp: ID cũ vẫn là cùng ý định.
        let [_, current, _, _, _, merged] = c.f.wiki.0;
        let old = c.write(merged, SWORD, c.chapter(2), false)?.learn_id;
        for learner in [merged, current] {
            let retry = c.skills.record_skill(
                OpId(old),
                c.f.context,
                c.tree,
                SWORD,
                learner,
                c.chapter(2),
                false,
                false,
            )?;
            assert_eq!(retry.learn_id, old);
        }
        let op = OpId::new();
        let create = |name| c.skills.create_skill_tree(op, c.f.scope, name, 3);
        assert_eq!(create("Cây khác")?, create("Cây khác")?);
        c.rejects("conflict.state", || create("Tên khác"));
        let error = c.rejects("input.invalid", || {
            c.skills.create_skill_tree(OpId::new(), c.f.scope, " ", 3)
        });
        assert_issue(error, "name", "required");
        Ok(())
    });
}

// Nghiệm thu P-M55 ca 15. Tắt Timeline cho cùng kết quả với hàng gắn Chương.
#[test]
fn archived_chapter_makes_state_uncertain() {
    run(&Fixture::new(), |c| {
        c.learn(SWORD, c.chapter(2))?;
        c.learn(QI, c.chapter(4))?;
        c.archive(c.f.chapters[3])?;
        for on in [true, false] {
            flag(c.tx, c.f, "tl.lin", on);
            let all = c.all(c.hanh(), c.chapter(5))?;
            assert!(all.uncertain);
            assert_eq!(c.at(QI, c.chapter(5)), (NotLearned, None));
            assert_eq!(c.at(SWORD, c.chapter(5)).0, Learned);
            assert!(!c.all(c.f.wiki.0[2], c.chapter(5))?.uncertain);
            c.rejects("notfound.object", || c.all(c.hanh(), c.chapter(4)));
            c.rejects("input.invalid", || c.all(c.hanh(), Bound::Unknown));
        }
        c.rejects("module.off", || c.all(c.hanh(), Bound::Scene(c.scenes[0])));
        let error = c.rejects("notfound.archived", || c.learn(LIGHT, c.chapter(4)));
        assert_eq!(error.detail.as_deref(), Some("from"));
        let error = c.rejects("input.invalid", || c.learn(LIGHT, Bound::World(1.)));
        assert_issue(error, "from", "mode_not_supported");
        Ok(())
    });
}

// Nghiệm thu P-M55 ca 16. Ghi đè cả nhóm thì đọc lại được. Vòng chép từ gói cũng bị báo.
#[test]
fn refuses_corrupt_prerequisites() {
    run(&Fixture::new(), |c| {
        let insert = |node: &str, requires: &str, mode: &str| {
            c.tx.execute(
                "INSERT INTO rel_skill_prereqs(tree_id,node_id,requires_node_id,mode)
                 VALUES(?,?,?,?)",
                params![c.tree.as_bytes(), node, requires, mode],
            )
        };
        insert(FLY, SWORD, "any")?;
        c.rejects("db.integrity", || c.skills.skill_tree(c.tree));
        c.rejects("db.integrity", || c.all(c.hanh(), c.chapter(2)));
        c.skills
            .set_prerequisites(c.tree, FLY, PrereqMode::Any, &[SWORD, LIGHT])?;
        let tree = c.skills.skill_tree(c.tree)?;
        let expected = SkillCondition {
            mode: PrereqMode::Any,
            node_ids: vec![SWORD.into(), LIGHT.into()],
        };
        assert_eq!(tree.skills[3].prerequisites, Some(expected));
        insert(SWORD, QI, "all")?;
        c.rejects("db.integrity", || c.skills.skill_tree(c.tree));
        Ok(())
    });
}

// Nghiệm thu P-M55 ca 17 và bất biến 5.
#[test]
fn unknown_start_needs_unknown_prerequisites() {
    run(&Fixture::new(), |c| {
        c.learn(SWORD, c.chapter(2))?;
        let qi = c.learn(QI, Bound::Unknown)?;
        assert_eq!(qi.missing.unwrap().node_ids, [SWORD]);
        assert_eq!(c.at(QI, c.chapter(5)), (Learned, ids_of(&[SWORD])));
        c.learn(SWORD, Bound::Unknown)?;
        assert_eq!(c.at(QI, c.chapter(5)), (Learned, None));
        // Cảnh chưa có vị trí không chứng minh được gì ngoài các hàng unknown.
        let planned = Uuid::new_v4();
        create_object(c.tx, planned, "tl_scene", Some(c.f.scope), 1)?;
        let fly = c.learn(FLY, Bound::Scene(planned))?;
        assert_eq!(fly.missing.unwrap().node_ids, [LIGHT]);
        assert!(c.all(c.hanh(), c.chapter(5))?.uncertain);
        let error = c.rejects("input.invalid", || c.lose(QI, Bound::Scene(planned)));
        assert_issue(error, "lost", "not_learned");
        Ok(())
    });
}

// Nghiệm thu P-M55 ca 18. Lão Lục là hồ sơ nguồn, Hạnh là đích.
#[test]
fn merge_moves_learned_rows() {
    run(&Fixture::new(), |c| {
        let op = merge_request(c.f);
        let (luc, hanh) = (op.source, op.destination);
        let kept = c.write(hanh, QI, Bound::Unknown, false)?.learn_id;
        let review = c.write(luc, QI, Bound::Unknown, false)?.learn_id;
        let moved = c.write(luc, LIGHT, c.chapter(3), false)?.learn_id;
        let lost = c.write(luc, LIGHT, c.chapter(6), true)?.learn_id;
        let before = c.stored();
        let wiki = Beasts(&c.f.wiki);
        let hook = RelationMerge(&wiki);
        let part = hook.merge(c.tx, &op)?;
        assert_eq!(
            part.needs_review,
            review_items(ReviewKind::SkillLearned, &[review])
        );
        let owner = |id: Uuid| {
            c.tx.query_row(
                "SELECT learner_id FROM rel_skill_learned WHERE learn_id=?",
                [id.as_bytes()],
                |r| r.get(0).map(Uuid::from_bytes),
            )
            .unwrap()
        };
        let owners = [kept, review, moved, lost].map(owner);
        assert_eq!(owners, [hanh, luc, hanh, hanh]);
        assert_eq!(c.of(hanh, LIGHT, c.chapter(4)).0, Learned);
        assert_eq!(c.of(hanh, LIGHT, c.chapter(6)).0, Lost);
        let log = serde_json::from_str(&part.log.to_string()).unwrap();
        // Hàng bị xóa sau khi gộp thì không hoàn tác một nửa.
        c.tx.execute("SAVEPOINT changed", [])?;
        c.skills.delete_skill_record(lost)?;
        c.rejects("conflict.state", || hook.undo(c.tx, &op, &log));
        c.tx.execute_batch("ROLLBACK TO changed; RELEASE changed")?;
        hook.undo(c.tx, &op, &log)?;
        assert_eq!(c.stored(), before);
        Ok(())
    });
}

// Nghiệm thu P-C33 dòng 32 (P-M55 ca 18): hàng còn đó nhưng đã khác ảnh sau gộp. Ca trên xóa
// hẳn hàng, nên chưa chạm phép so ảnh.
#[test]
fn undo_merge_refuses_a_learned_row_changed_later() {
    run(&Fixture::new(), |c| {
        let op = merge_request(c.f);
        let id = c.write(op.source, LIGHT, c.chapter(3), false)?.learn_id;
        let wiki = Beasts(&c.f.wiki);
        let hook = RelationMerge(&wiki);
        let log = hook.merge(c.tx, &op)?.log;
        c.tx.execute(
            "UPDATE rel_skill_learned SET from_chapter_id=? WHERE learn_id=?",
            params![c.f.chapters[4].as_bytes(), id.as_bytes()],
        )?;
        c.rejects("conflict.state", || hook.undo(c.tx, &op, &log));
        Ok(())
    });
}

// Nghiệm thu P-M55 ca 19.
#[test]
fn merge_into_place_keeps_learned_rows() {
    run(&Fixture::new(), |c| {
        let mut op = merge_request(c.f);
        op.destination = c.f.wiki.0[4];
        let mut ids = [
            c.write(op.source, SWORD, c.chapter(2), false)?.learn_id,
            c.write(op.source, SWORD, c.chapter(5), true)?.learn_id,
        ];
        ids.sort();
        let before = c.stored();
        let wiki = Beasts(&c.f.wiki);
        let hook = RelationMerge(&wiki);
        let part = hook.merge(c.tx, &op)?;
        assert_eq!(
            part.needs_review,
            review_items(ReviewKind::SkillLearned, &ids)
        );
        assert_eq!(c.stored(), before);
        assert!(part.log.is_null());
        // Đích là Sinh vật thì chuyển.
        op.destination = c.f.wiki.0[3];
        let part = hook.merge(c.tx, &op)?;
        assert!(part.needs_review.is_empty());
        assert_eq!(c.of(op.destination, SWORD, c.chapter(5)).0, Lost);
        hook.undo(c.tx, &op, &part.log)?;
        assert_eq!(c.stored(), before);
        Ok(())
    });
}

// Nghiệm thu P-M55 ca 22 và bất biến 7.
#[test]
fn keeps_old_text_ids() {
    run(&Fixture::new(), |c| {
        let old = "cam_kiem";
        c.tx.execute(
            "INSERT INTO rel_skill_nodes(tree_id,node_id,name,is_branch_root,color,sort)
             VALUES(?,?,'Cũ',1,'red',9)",
            params![c.tree.as_bytes(), old],
        )?;
        let put = |id: &str, name: &str| c.skills.upsert_skill(c.tree, id, name, None, 8);
        put(old, "Mới")?;
        c.skills
            .set_prerequisites(c.tree, LIGHT, PrereqMode::All, &[old])?;
        assert_eq!(
            c.learn(LIGHT, c.chapter(2))?.missing.unwrap().node_ids,
            [old]
        );
        c.learn(old, c.chapter(2))?;
        assert_eq!(c.at(old, c.chapter(2)).0, Learned);
        let tree = c.skills.skill_tree(c.tree)?;
        let skill = tree.skills.iter().find(|s| s.node_id == old).unwrap();
        assert_eq!(
            (skill.name.as_str(), skill.sort, skill.level),
            ("Mới", 8, 0)
        );
        let kept = rows(
            c.tx,
            "SELECT is_branch_root,color FROM rel_skill_nodes WHERE node_id='cam_kiem'",
        );
        assert_eq!(kept, [[Value::Integer(1), Value::Text("red".into())]]);
        for id in ["khinh_cong", "", &EXTRA.to_uppercase()] {
            let error = c.rejects("input.invalid", || put(id, "X"));
            assert_issue(error, "node_id", "invalid");
        }
        let error = c.rejects("input.invalid", || put(EXTRA, " "));
        assert_issue(error, "name", "required");
        Ok(())
    });
}

// Nghiệm thu P-M55 ca 23.
#[test]
fn loses_only_what_is_known() {
    run(&Fixture::new(), |c| {
        c.learn(SWORD, c.chapter(2))?;
        c.learn(QI, c.chapter(4))?;
        c.lose(QI, c.chapter(9))?;
        c.learn(FLY, Bound::Unknown)?;
        for (node, from) in [
            (LIGHT, c.chapter(5)),
            (QI, c.chapter(10)),
            (FLY, Bound::Unknown),
            (LIGHT, Bound::Unknown),
            (QI, c.chapter(3)),
        ] {
            let error = c.rejects("input.invalid", || c.lose(node, from));
            assert_issue(error, "lost", "not_learned");
        }
        // Học ở unknown thì mất được từ Chương đầu.
        c.lose(FLY, c.chapter(1))?;
        assert_eq!(c.at(FLY, c.chapter(1)).0, Lost);
        Ok(())
    });
}

// Nghiệm thu P-G89 ca 8: đổi tên kỹ năng không đòi hồ sơ đang gắn còn dùng.
#[test]
fn renames_a_skill_whose_profile_is_archived() {
    run(&Fixture::new(), |c| {
        let [hanh, kept, other] = [0, 2, 3].map(|i| c.f.wiki.0[i]);
        let save = |name: &str, profile: Option<Uuid>, seen: Option<(&str, Option<Uuid>)>| {
            let fields = |(name, profile_id): (&str, _)| SkillFields {
                name: name.into(),
                profile_id,
                sort: 1,
            };
            let seen = seen.map(fields);
            c.skills
                .save_skill(c.tree, SWORD, &fields((name, profile)), seen.as_ref())
        };
        let stored = || {
            let tree = c.skills.skill_tree(c.tree).unwrap();
            let skill = tree.skills.into_iter().find(|s| s.node_id == SWORD);
            skill.map(|s| (s.name, s.profile_id)).unwrap()
        };
        save("Cầm kiếm", Some(kept), Some(("Cầm kiếm", None)))?;
        c.archive(kept)?;
        c.archive(other)?;
        save("Rút kiếm", Some(kept), Some(("Cầm kiếm", Some(kept))))?;
        assert_eq!(stored(), ("Rút kiếm".into(), Some(kept)));
        // Đổi sang hồ sơ khác ở Lưu trữ vẫn bị từ chối; đổi sang hồ sơ đang dùng hay gỡ ra thì được.
        let seen = Some(("Rút kiếm", Some(kept)));
        let error = c.rejects("notfound.archived", || save("Rút kiếm", Some(other), seen));
        assert_eq!(error.detail.as_deref(), Some("profile_id"));
        save("Rút kiếm", Some(hanh), seen)?;
        save("Rút kiếm", None, Some(("Rút kiếm", Some(hanh))))?;
        c.rejects("notfound.archived", || {
            save("Rút kiếm", Some(kept), Some(("Rút kiếm", None)))
        });

        // Hồ sơ cũ đã gộp vào hồ sơ nay ở Lưu trữ: so theo ID hiện hành.
        let (merged, current) = (c.f.wiki.0[5], c.f.wiki.0[1]);
        c.tx.execute(
            "UPDATE rel_skill_nodes SET profile_id=?,profile_kind='wiki_profile' WHERE node_id=?",
            params![merged.as_bytes(), SWORD],
        )?;
        c.archive(current)?;
        save("Múa kiếm", Some(current), Some(("Rút kiếm", Some(merged))))?;
        assert_eq!(stored(), ("Múa kiếm".into(), Some(current)));
        Ok(())
    });
}

// Nghiệm thu P-G89 ca 10: cùng luật với `skills_at` ở mọi mốc, kể cả hàng «chỉ trong Chương này».
#[test]
fn learners_of_every_skill_match_each_person() {
    run(&Fixture::new(), |c| {
        let people = [0, 1, 2].map(|i| c.f.wiki.0[i]);
        let [hanh, hai, lac] = people;
        for (who, node, from, lost) in [
            (hanh, SWORD, c.chapter(2), false),
            (hanh, SWORD, c.chapter(9), true),
            (hai, SWORD, Bound::Unknown, false),
            (hai, QI, Bound::Scene(c.scenes[1]), false),
            (lac, LIGHT, c.chapter(5), false),
        ] {
            c.write(who, node, from, lost)?;
        }
        for (who, lost) in [(lac, false), (hai, true)] {
            let (op, context) = (OpId::new(), c.f.context);
            let from = c.chapter(7);
            c.skills
                .record_skill(op, context, c.tree, SWORD, who, from, lost, true)?;
        }
        let units = [1, 2, 3, 5, 7, 8, 9, 10].map(|n| c.chapter(n));
        for unit in units.into_iter().chain(c.scenes.map(Bound::Scene)) {
            let all = c.skills.learners_at(c.f.context, c.tree, unit.clone())?;
            assert!(!all.uncertain);
            let nodes: Vec<_> = all.skills.iter().map(|s| s.node_id.as_str()).collect();
            assert_eq!(nodes, [SWORD, QI, LIGHT, FLY]);
            for skill in all.skills {
                let found: Vec<_> = skill.learners.iter().map(|l| l.profile_id).collect();
                // Cổng giả đặt mọi tên như nhau nên thứ tự còn lại theo ID.
                let mut expected: Vec<_> = people
                    .into_iter()
                    .filter(|who| c.of(*who, &skill.node_id, unit.clone()).0 == Learned)
                    .collect();
                expected.sort();
                assert_eq!(found, expected, "{} {unit:?}", skill.node_id);
            }
        }
        let refused = |unit| c.skills.learners_at(c.f.context, c.tree, unit);
        c.rejects("input.invalid", || refused(Bound::Unknown));
        c.rejects("notfound.object", || {
            refused(Bound::Chapter(Uuid::new_v4()))
        });

        // Mốc mất chỗ thì chưa chắc.
        c.archive(c.f.chapters[4])?;
        assert!(refused(c.chapter(8))?.uncertain);
        Ok(())
    });
}

// Nghiệm thu P-G89 ca 10: số câu SQL không theo số người. Cổng Wiki của bộ thử không chạy SQL.
#[test]
fn learners_take_the_same_statements_for_one_or_many() {
    use rusqlite::trace::TraceEventCodes;
    use std::cell::Cell;
    thread_local! {
        static STATEMENTS: Cell<usize> = const { Cell::new(0) };
    }
    run(&Fixture::new(), |c| {
        let count = || {
            STATEMENTS.set(0);
            let hook: fn(rusqlite::trace::TraceEvent<'_>) =
                |_| STATEMENTS.set(STATEMENTS.get() + 1);
            c.tx.trace_v2(TraceEventCodes::SQLITE_TRACE_STMT, Some(hook));
            let all = c
                .skills
                .learners_at(c.f.context, c.tree, c.chapter(4))
                .unwrap();
            c.tx.trace_v2(TraceEventCodes::empty(), None);
            (all.skills[0].learners.len(), STATEMENTS.get())
        };
        c.learn(SWORD, c.chapter(2))?;
        let (one, base) = count();
        for _ in 0..30 {
            let who = Uuid::new_v4();
            create_object(c.tx, who, "wiki_profile", Some(c.f.scope), 1)?;
            c.write(who, SWORD, c.chapter(3), false)?;
        }
        let (many, full) = count();
        assert_eq!((one, many), (1, 31));
        assert!(base > 0);
        assert_eq!(base, full);
        Ok(())
    });
}
