//! P-G48 · Bậc và kỹ năng «Chỉ trong Chương này». Chương 9 có hai cảnh, là Chương hồi tưởng.
use super::ranks::{Line, flag, merge_request, review_items};
use super::*;
use crate::{
    contracts::profile_merge::{MergeSurvey, ProfileMergeHook, ReviewKind},
    foundation::n1_vault::archive,
};
use SkillState::{Learned, Lost, NotLearned};

const LOW: &str = "00000000-0000-4000-8000-000000000001";
const MID: &str = "00000000-0000-4000-8000-000000000002";
const HIGH: &str = "00000000-0000-4000-8000-000000000003";
const SWORD: &str = "00000000-0000-4000-8000-00000000000a";
const QI: &str = "00000000-0000-4000-8000-00000000000b";
const FLY: &str = "00000000-0000-4000-8000-00000000000c";

struct Case<'a, 'db> {
    f: &'a Fixture,
    tx: &'a Transaction<'db>,
    ranks: Ranks<'a, 'db>,
    skills: Skills<'a, 'db>,
    system: Uuid,
    tree: Uuid,
    scenes: [Uuid; 2],
}

// Kiếm khí cần Cầm kiếm, Ngự kiếm cần Kiếm khí. Ba bậc tăng dần.
fn run(body: impl FnOnce(Case) -> Result<(), AppError>) {
    let f = Fixture::new();
    let line = Line(f.chapters[8], [Uuid::new_v4(), Uuid::new_v4()]);
    f.vault
        .write(DbFile::Workspace, |tx| {
            flag(tx, &f, "wiki.stat", true);
            flag(tx, &f, "tl.lin", true);
            for id in line.1 {
                create_object(tx, id, "tl_scene", Some(f.scope), 1)?;
            }
            let ranks = Ranks::new(tx, &f.wiki, &line);
            let system =
                ranks.create_rank_system(OpId::new(), f.scope, "Cảnh giới", "character", 1)?;
            let levels = [LOW, MID, HIGH].map(|id| RankInput {
                rank_id: id.into(),
                name: format!("Bậc {id}"),
            });
            ranks.set_ranks(system, &levels)?;
            let skills = Skills::new(tx, &f.wiki, &line);
            let tree = skills.create_skill_tree(OpId::new(), f.scope, "Kiếm thuật", 1)?;
            for (sort, id) in [(1, SWORD), (2, QI), (3, FLY)] {
                skills.upsert_skill(tree, id, "Kỹ năng", None, sort)?;
            }
            skills.set_prerequisites(tree, QI, PrereqMode::All, &[SWORD])?;
            skills.set_prerequisites(tree, FLY, PrereqMode::All, &[QI])?;
            body(Case {
                f: &f,
                tx,
                ranks,
                skills,
                system,
                tree,
                scenes: line.1,
            })
        })
        .unwrap();
}

impl Case<'_, '_> {
    fn chapter(&self, number: usize) -> Bound {
        Bound::Chapter(self.f.chapters[number - 1])
    }
    fn hanh(&self) -> Uuid {
        self.f.wiki.0[0]
    }
    fn hold_as(
        &self,
        op: OpId,
        holder: Uuid,
        rank: Option<&str>,
        from: Bound,
        only_here: bool,
    ) -> Result<Uuid, AppError> {
        self.ranks.hold_rank(
            op,
            self.f.context,
            self.system,
            holder,
            rank,
            from,
            only_here,
        )
    }
    fn hold(&self, rank: &str, from: Bound, only_here: bool) -> Result<Uuid, AppError> {
        self.hold_as(OpId::new(), self.hanh(), Some(rank), from, only_here)
    }
    fn rank(&self, unit: Bound) -> Option<String> {
        let at = self
            .ranks
            .rank_at(self.f.context, self.system, self.hanh(), unit)
            .unwrap();
        assert!(!at.uncertain);
        at.rank_id
    }
    fn record(
        &self,
        op: OpId,
        node: &str,
        from: Bound,
        lost: bool,
        only_here: bool,
    ) -> Result<SkillRecord, AppError> {
        self.skills.record_skill(
            op,
            self.f.context,
            self.tree,
            node,
            self.hanh(),
            from,
            lost,
            only_here,
        )
    }
    fn learn(&self, node: &str, from: Bound) -> Result<SkillRecord, AppError> {
        self.record(OpId::new(), node, from, false, false)
    }
    /// Ghi «chưa biết» hay «đang biết» chỉ trong một Chương.
    fn only(&self, node: &str, chapter: usize, known: bool) -> Result<SkillRecord, AppError> {
        self.record(OpId::new(), node, self.chapter(chapter), !known, true)
    }
    /// Trạng thái và điều kiện còn thiếu.
    fn skill(&self, node: &str, unit: Bound) -> (SkillState, Vec<String>) {
        let all = self
            .skills
            .skills_at(self.f.context, self.tree, self.hanh(), unit)
            .unwrap();
        assert!(!all.uncertain);
        let skill = all.skills.into_iter().find(|s| s.node_id == node).unwrap();
        let missing = skill.missing.map(|m| m.node_ids).unwrap_or_default();
        (skill.state, missing)
    }
    fn stored(&self) -> [Vec<Vec<Value>>; 2] {
        [
            "SELECT * FROM rel_rank_holdings ORDER BY holding_id",
            "SELECT * FROM rel_skill_learned ORDER BY learn_id",
        ]
        .map(|sql| rows(self.tx, sql))
    }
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
    fn move_chapter(&self, number: usize, sort_key: &str) {
        self.tx
            .execute(
                "UPDATE chapter_placements SET sort_key=? WHERE chapter_id=?",
                params![sort_key, self.f.chapters[number - 1].as_bytes()],
            )
            .unwrap();
    }
}

// Nghiệm thu P-G48 ca 1, 2 và 3, phần bậc.
#[test]
fn a_rank_only_here_leaves_other_chapters_alone() {
    for start in [5, 9] {
        run(|c| {
            c.hold(HIGH, c.chapter(start), false)?;
            c.hold(LOW, c.chapter(9), true)?;
            let [first, second] = c.scenes.map(Bound::Scene);
            for unit in [c.chapter(9), first, second] {
                assert_eq!(c.rank(unit).as_deref(), Some(LOW), "from {start}");
            }
            let before = (start < 9).then_some(HIGH);
            assert_eq!(c.rank(c.chapter(8)).as_deref(), before);
            for number in [10, 42] {
                assert_eq!(c.rank(c.chapter(number)).as_deref(), Some(HIGH));
            }
            // Lịch sử trả đủ hai hàng, hàng thường đứng trước ở cùng Chương.
            let history = c.ranks.rank_history(c.f.context, c.hanh())?;
            let flags: Vec<_> = history.iter().map(|h| h.only_here).collect();
            assert_eq!(flags, [false, true]);
            Ok(())
        });
    }
}

// Ca kề ca 2, theo Thứ tự thắng: hàng thường ở một cảnh của Chương 9 vẫn thua trong cả Chương,
// rồi có hiệu lực từ Chương 10.
#[test]
fn only_here_beats_a_later_scene_of_the_same_chapter() {
    run(|c| {
        c.hold(MID, c.chapter(5), false)?;
        c.hold(HIGH, Bound::Scene(c.scenes[1]), false)?;
        c.learn(SWORD, Bound::Scene(c.scenes[1]))?;
        c.hold(LOW, c.chapter(9), true)?;
        c.only(SWORD, 9, false)?;
        for scene in c.scenes.map(Bound::Scene) {
            assert_eq!(c.rank(scene.clone()).as_deref(), Some(LOW));
            assert_eq!(c.skill(SWORD, scene).0, NotLearned);
        }
        assert_eq!(c.rank(c.chapter(10)).as_deref(), Some(HIGH));
        assert_eq!(c.skill(SWORD, c.chapter(10)).0, Learned);
        Ok(())
    });
}

// Ca kề ca 1: «không thuộc hệ» chỉ trong Chương 9.
#[test]
fn can_be_outside_the_system_only_here() {
    run(|c| {
        c.hold(HIGH, c.chapter(5), false)?;
        let left = c.hold_as(OpId::new(), c.hanh(), None, c.chapter(9), true)?;
        let at = c
            .ranks
            .rank_at(c.f.context, c.system, c.hanh(), c.chapter(9))?;
        assert_eq!((at.holding_id, at.rank_id), (Some(left), None));
        assert_eq!(c.rank(c.chapter(10)).as_deref(), Some(HIGH));
        Ok(())
    });
}

// Nghiệm thu P-G48 ca 1, 2, 4 và 4c, phần kỹ năng, cùng bất biến 4.
#[test]
fn a_skill_only_here_leaves_the_chain_alone() {
    run(|c| {
        c.learn(SWORD, c.chapter(2))?;
        c.learn(QI, c.chapter(5))?;
        let unknown = c.only(QI, 9, false)?;
        assert_eq!(unknown.missing, None);
        // Đang biết ở Chương 3 khi chưa học, thiếu điều kiện chỉ để báo.
        let known = c.only(FLY, 3, true)?;
        assert_eq!(known.missing.unwrap().node_ids, [QI]);
        let [first, second] = c.scenes.map(Bound::Scene);
        for unit in [c.chapter(9), first, second] {
            assert_eq!(c.skill(QI, unit), (NotLearned, vec![]));
        }
        for number in [5, 8, 10, 42] {
            assert_eq!(c.skill(QI, c.chapter(number)), (Learned, vec![]));
        }
        assert_eq!(c.skill(FLY, c.chapter(3)), (Learned, vec![QI.into()]));
        for number in [2, 4, 9] {
            assert_eq!(c.skill(FLY, c.chapter(number)).0, NotLearned);
        }
        let all = c
            .skills
            .skills_at(c.f.context, c.tree, c.hanh(), c.chapter(9))?;
        assert_eq!(all.skills[1].learn_id, Some(unknown.learn_id));
        Ok(())
    });
}

// Nghiệm thu P-G48 bất biến 4: phép kiểm học, mất của chuỗi thường không thấy hàng có cờ.
#[test]
fn the_ordinary_chain_ignores_rows_only_here() {
    run(|c| {
        c.learn(SWORD, c.chapter(4))?;
        c.only(SWORD, 9, false)?;
        // «Chưa biết» ở Chương 9 không làm lượt ghi mất ở Chương 12 bị từ chối.
        c.record(OpId::new(), SWORD, c.chapter(12), true, false)?;
        assert_eq!(c.skill(SWORD, c.chapter(11)).0, Learned);
        assert_eq!(c.skill(SWORD, c.chapter(12)).0, Lost);
        // «Đang biết» ở Chương 9 không đủ để ghi mất ở Chương 12.
        c.only(QI, 9, true)?;
        let error = c.rejects("input.invalid", || {
            c.record(OpId::new(), QI, c.chapter(12), true, false)
        });
        assert_issue(error, "lost", "not_learned");
        // Mất thường ngay ở Chương có hàng có cờ.
        c.learn(QI, c.chapter(5))?;
        c.record(OpId::new(), QI, c.chapter(9), true, false)?;
        assert_eq!(c.skill(QI, c.chapter(9)).0, Learned);
        assert_eq!(c.skill(QI, c.chapter(10)).0, Lost);
        Ok(())
    });
}

// Nghiệm thu P-G48 ca 4b: mốc học chỉ xét chuỗi thường, Chương đang tra mới xét hàng có cờ.
#[test]
fn prerequisites_at_the_learning_moment_ignore_rows_only_here() {
    run(|c| {
        c.learn(SWORD, c.chapter(2))?;
        c.only(SWORD, 9, false)?;
        assert_eq!(c.learn(QI, c.chapter(9))?.missing, None);
        assert_eq!(c.skill(QI, c.chapter(10)), (Learned, vec![]));
        assert_eq!(c.skill(QI, c.chapter(9)), (Learned, vec![]));
        c.only(QI, 9, false)?;
        assert_eq!(c.skill(QI, c.chapter(9)), (NotLearned, vec![SWORD.into()]));
        assert_eq!(c.skill(FLY, c.chapter(9)), (NotLearned, vec![QI.into()]));
        assert_eq!(c.skill(FLY, c.chapter(10)), (NotLearned, vec![]));
        // Cả điều kiện lẫn kỹ năng cùng «đang biết» trong Chương 3.
        c.only(QI, 3, true)?;
        assert_eq!(c.only(FLY, 3, true)?.missing, None);
        assert_eq!(c.skill(FLY, c.chapter(3)), (Learned, vec![]));
        Ok(())
    });
}

// Nghiệm thu P-G48 ca 5.
#[test]
fn one_row_only_here_per_chapter() {
    run(|c| {
        c.learn(QI, c.chapter(4))?;
        c.hold(LOW, c.chapter(9), true)?;
        c.only(QI, 9, false)?;
        for rank in [LOW, MID] {
            c.rejects("conflict.state", || c.hold(rank, c.chapter(9), true));
        }
        for known in [true, false] {
            c.rejects("conflict.state", || c.only(QI, 9, known));
        }
        // Khác Chương, khác kỹ năng, khác người thì nhận.
        c.hold(LOW, c.chapter(10), true)?;
        c.only(SWORD, 9, true)?;
        c.hold_as(OpId::new(), c.f.wiki.0[2], Some(MID), c.chapter(9), true)?;
        Ok(())
    });
}

// Nghiệm thu P-G48 ca 6.
#[test]
fn only_a_chapter_can_be_only_here() {
    run(|c| {
        c.learn(QI, c.chapter(4))?;
        let id = c.hold(LOW, c.chapter(5), false)?;
        for from in [Bound::Scene(c.scenes[0]), Bound::World(1.), Bound::Unknown] {
            for error in [
                c.rejects("input.invalid", || c.hold(LOW, from.clone(), true)),
                c.rejects("input.invalid", || {
                    c.ranks.edit_holding(id, Some(LOW), from.clone(), true)
                }),
                c.rejects("input.invalid", || {
                    c.record(OpId::new(), QI, from.clone(), true, true)
                }),
                c.rejects("input.invalid", || {
                    c.record(OpId::new(), SWORD, from.clone(), false, true)
                }),
            ] {
                assert_issue(error, "from", "mode_not_supported");
            }
        }
        Ok(())
    });
}

// Nghiệm thu P-G48 ca 7 và bất biến 1.
#[test]
fn follows_its_chapter_and_never_reaches_a_new_one() {
    run(|c| {
        c.hold(HIGH, c.chapter(5), false)?;
        c.hold(LOW, c.chapter(9), true)?;
        c.learn(QI, c.chapter(5))?;
        c.only(QI, 9, false)?;
        let added = Uuid::new_v4();
        create_object(c.tx, added, "chapter", Some(c.f.scope), 1)?;
        c.tx.execute(
            "INSERT INTO chapters(chapter_id,story_id,title,created_utc_ms) VALUES(?,?,'Mới',1)",
            params![added.as_bytes(), c.f.scope.as_bytes()],
        )?;
        c.tx.execute(
            "INSERT INTO chapter_placements(context_id,chapter_id,story_id,sort_key)
             VALUES(?,?,?,'z008a')",
            params![
                c.f.context.as_bytes(),
                added.as_bytes(),
                c.f.scope.as_bytes()
            ],
        )?;
        let check = |others: &[Bound]| {
            assert_eq!(c.rank(c.chapter(9)).as_deref(), Some(LOW));
            assert_eq!(c.skill(QI, c.chapter(9)).0, NotLearned);
            for unit in others {
                assert_eq!(c.rank(unit.clone()).as_deref(), Some(HIGH));
                assert_eq!(c.skill(QI, unit.clone()).0, Learned);
            }
        };
        check(&[c.chapter(8), Bound::Chapter(added), c.chapter(10)]);
        // Dời ra sau Chương 21, rồi lên trước cả mốc lên bậc.
        c.move_chapter(9, "z020x");
        check(&[c.chapter(10), c.chapter(21), c.chapter(22)]);
        c.move_chapter(9, "z001x");
        check(&[c.chapter(5), c.chapter(10)]);
        assert_eq!(c.rank(c.chapter(3)), None);
        Ok(())
    });
}

// Nghiệm thu P-G48 ca 8: hàng có cờ của Chương trong Lưu trữ bị bỏ qua, không gây «chưa chắc».
#[test]
fn an_archived_chapter_never_makes_reads_uncertain() {
    run(|c| {
        c.hold(HIGH, c.chapter(5), false)?;
        c.hold(LOW, c.chapter(9), true)?;
        c.learn(QI, c.chapter(5))?;
        c.only(QI, 9, false)?;
        for on in [true, false] {
            flag(c.tx, c.f, "tl.lin", on);
            let mut request = archive::ArchiveOperation {
                root_object_id: c.f.chapters[8],
                op_id: OpId::new(),
                reason: None,
                now: 2,
            };
            archive::archive(c.tx, &request, &[])?;
            // `rank` và `skill` tự kiểm `uncertain`.
            for number in [8, 10, 42] {
                assert_eq!(c.rank(c.chapter(number)).as_deref(), Some(HIGH));
                assert_eq!(c.skill(QI, c.chapter(number)).0, Learned);
                let all = c.ranks.ranks_at(c.f.context, c.system, c.chapter(number))?;
                assert!(!all.uncertain);
            }
            request.op_id = OpId::new();
            archive::restore(c.tx, &request, |_, _| Ok(()))?;
            assert_eq!(c.rank(c.chapter(9)).as_deref(), Some(LOW));
            assert_eq!(c.skill(QI, c.chapter(9)).0, NotLearned);
        }
        Ok(())
    });
}

// Nghiệm thu P-G48 ca 9.
#[test]
fn groups_holders_by_the_rank_only_here() {
    run(|c| {
        let other = c.f.wiki.0[2];
        c.hold(HIGH, c.chapter(5), false)?;
        c.hold_as(OpId::new(), other, Some(HIGH), c.chapter(5), false)?;
        c.hold(LOW, c.chapter(9), true)?;
        let groups = |unit| -> Vec<Vec<Uuid>> {
            let all = c.ranks.ranks_at(c.f.context, c.system, unit).unwrap();
            all.groups.into_iter().map(|g| g.holders).collect()
        };
        let mut both = vec![c.hanh(), other];
        both.sort();
        for unit in [c.chapter(9), Bound::Scene(c.scenes[1])] {
            assert_eq!(groups(unit), [vec![c.hanh()], vec![], vec![other]]);
        }
        assert_eq!(groups(c.chapter(10)), [vec![], vec![], both]);
        Ok(())
    });
}

// Nghiệm thu P-G48 ca 10 và bất biến 3.
#[test]
fn editing_one_row_keeps_the_other() {
    run(|c| {
        let usual = c.hold(HIGH, c.chapter(9), false)?;
        let here = c.hold(LOW, c.chapter(9), true)?;
        let row = |id: Uuid| {
            c.stored()[0]
                .iter()
                .find(|row| row[0] == Value::Blob(id.as_bytes().to_vec()))
                .cloned()
        };
        let before = row(here);
        c.ranks
            .edit_holding(usual, Some(MID), c.chapter(9), false)?;
        assert_eq!(row(here), before);
        let before = row(usual);
        c.ranks.edit_holding(here, None, c.chapter(9), true)?;
        assert_eq!(row(usual), before);
        assert_eq!(c.rank(c.chapter(9)), None);
        assert_eq!(c.rank(c.chapter(10)).as_deref(), Some(MID));
        // Bỏ cờ thì trùng với hàng thường cùng Chương; sang Chương khác thì thành hàng thường.
        c.rejects("conflict.state", || {
            c.ranks.edit_holding(here, None, c.chapter(9), false)
        });
        c.ranks
            .edit_holding(here, Some(LOW), c.chapter(12), false)?;
        assert_eq!(c.rank(c.chapter(13)).as_deref(), Some(LOW));
        c.ranks.delete_holding(usual)?;
        assert_eq!(c.rank(c.chapter(10)), None);
        Ok(())
    });
}

// Nghiệm thu P-G48 ca 11: trùng mốc cùng loại thì ở lại nguồn chờ xem, khác loại thì chuyển.
#[test]
fn merging_profiles_compares_rows_of_the_same_kind() {
    run(|c| {
        let op = merge_request(c.f);
        let other = op.destination;
        let hold =
            |who, rank, only_here| c.hold_as(OpId::new(), who, Some(rank), c.chapter(9), only_here);
        let record = |who, known: bool, only_here| {
            let op = OpId::new();
            let (context, at) = (c.f.context, c.chapter(9));
            c.skills
                .record_skill(op, context, c.tree, SWORD, who, at, !known, only_here)
                .map(|record| record.learn_id)
        };
        // Đích có hàng thường và hàng có cờ; nguồn chỉ trùng ở hàng có cờ.
        hold(other, HIGH, true)?;
        record(other, true, true)?;
        let mut stays = [hold(op.source, LOW, true)?, record(op.source, false, true)?];
        let moved = [
            hold(op.source, MID, false)?,
            record(op.source, true, false)?,
        ];
        let before = c.stored();
        let hook = RelationMerge(&c.f.wiki);
        let mut survey = MergeSurvey::default();
        hook.survey(c.tx, op.source, other, &mut survey)?;
        let counts = &survey.counts;
        assert_eq!((counts.rank_holdings, counts.learned_skills), (1, 1));
        let part = hook.merge(c.tx, &op)?;
        let mut expected = review_items(ReviewKind::RankHolding, &stays[..1]);
        expected.extend(review_items(ReviewKind::SkillLearned, &stays[1..]));
        expected.sort_by_key(|item| item.id);
        stays.sort();
        assert_eq!(part.needs_review, expected);
        let history = c.ranks.rank_history(c.f.context, other)?;
        let found: Vec<_> = history.iter().map(|h| (h.only_here, &h.rank_id)).collect();
        assert_eq!(
            found,
            [(false, &Some(MID.into())), (true, &Some(HIGH.into()))]
        );
        assert_eq!(history[0].holding_id, moved[0]);
        let log = serde_json::from_str(&part.log.to_string()).unwrap();
        hook.undo(c.tx, &op, &log)?;
        assert_eq!(c.stored(), before);
        Ok(())
    });
}

// Nghiệm thu P-G48 ca 11: đổi cờ sau khi gộp là đã sửa, và nhật ký gộp cũ không có cờ vẫn hoàn tác.
#[test]
fn undoing_a_merge_checks_the_flag() {
    run(|c| {
        let op = merge_request(c.f);
        let here = c.hold(LOW, c.chapter(9), true)?;
        let hook = RelationMerge(&c.f.wiki);
        let log = hook.merge(c.tx, &op)?.log;
        c.ranks.edit_holding(here, Some(LOW), c.chapter(9), false)?;
        c.rejects("conflict.state", || hook.undo(c.tx, &op, &log));
        c.ranks.edit_holding(here, Some(LOW), c.chapter(9), true)?;
        hook.undo(c.tx, &op, &log)?;
        c.ranks.delete_holding(here)?;

        c.hold(MID, c.chapter(4), false)?;
        c.learn(SWORD, c.chapter(4))?;
        let before = c.stored();
        let mut log = hook.merge(c.tx, &op)?.log;
        for list in ["holdings", "learned"] {
            for image in log[list].as_array_mut().unwrap() {
                image.as_object_mut().unwrap().remove("only_here");
            }
        }
        hook.undo(c.tx, &op, &log)?;
        assert_eq!(c.stored(), before);
        Ok(())
    });
}

// Nghiệm thu P-G48 ca 12: Hoàn tác gỡ đúng một hàng, gửi lại cùng op_id ra một kết quả.
#[test]
fn retries_and_removals_touch_one_row() {
    run(|c| {
        c.hold(HIGH, c.chapter(5), false)?;
        c.learn(QI, c.chapter(5))?;
        let before = c.stored();
        let (rank_op, skill_op) = (OpId::new(), OpId::new());
        let hold = |only_here| c.hold_as(rank_op, c.hanh(), Some(LOW), c.chapter(9), only_here);
        let lose = |only_here| c.record(skill_op, QI, c.chapter(9), true, only_here);
        hold(true)?;
        lose(true)?;
        let once = c.stored();
        assert_eq!(hold(true)?, rank_op.0);
        assert_eq!(lose(true)?.learn_id, skill_op.0);
        assert_eq!(c.stored(), once);
        // Cùng mã mà khác cờ là ý định khác.
        c.rejects("conflict.state", || hold(false));
        c.rejects("conflict.state", || lose(false));
        c.ranks.delete_holding(rank_op.0)?;
        c.skills.delete_skill_record(skill_op.0)?;
        assert_eq!(c.stored(), before);
        assert_eq!(c.rank(c.chapter(9)).as_deref(), Some(HIGH));
        assert_eq!(c.skill(QI, c.chapter(9)).0, Learned);
        Ok(())
    });
}
