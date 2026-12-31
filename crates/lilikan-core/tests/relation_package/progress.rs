//! Nghiệm thu P-M96: hệ cấp bậc, cây kỹ năng và danh sách của từng người đi cùng gói.
use super::{
    imports::{import, story_copy},
    *,
};
use lilikan_core::{foundation::n1_vault::archive, modules::m04_tl::TimelineReadProvider};

const TABLES: [&str; 7] = [
    "SELECT s.*,lifecycle,archive_op_id FROM rel_rank_systems s JOIN objects ON object_id=system_id ORDER BY system_id",
    "SELECT * FROM rel_ranks ORDER BY system_id,sort,rank_id",
    "SELECT holding_id,context_id,system_id,rank_id,sub_no,holder_id,from_mode,from_chapter_id,from_scene_id,from_world_min,only_here FROM rel_rank_holdings ORDER BY holding_id",
    "SELECT t.*,lifecycle,archive_op_id FROM rel_skill_trees t JOIN objects ON object_id=tree_id ORDER BY tree_id",
    "SELECT * FROM rel_skill_nodes ORDER BY tree_id,sort,node_id",
    "SELECT * FROM rel_skill_prereqs ORDER BY tree_id,node_id,requires_node_id",
    "SELECT * FROM rel_skill_learned ORDER BY learn_id",
];
const TAKE: ImportDecision = ImportDecision::TakeIncoming;
const KEEP: ImportDecision = ImportDecision::KeepLocal;

fn state(v: &Vault) -> Vec<Vec<Vec<Sql>>> {
    TABLES.map(|sql| dump(v, sql)).into()
}

fn with_ranks<T>(v: &Vault, f: impl FnOnce(&Ranks) -> Result<T, AppError>) -> T {
    v.write(DbFile::Workspace, |tx| {
        f(&Ranks::new(tx, &WikiReadProvider, &TimelineReadProvider))
    })
    .unwrap()
}

fn with_skills<T>(v: &Vault, f: impl FnOnce(&Skills) -> Result<T, AppError>) -> T {
    v.write(DbFile::Workspace, |tx| {
        f(&Skills::new(tx, &WikiReadProvider, &TimelineReadProvider))
    })
    .unwrap()
}

/// Ba bậc theo thứ tự tăng, ba kỹ năng: Kiếm khí cần Căn bản, Kiếm vực chưa ai học.
struct World {
    f: Case,
    system: Uuid,
    ranks: [String; 3],
    tree: Uuid,
    nodes: [String; 3],
}

const RANK_NAMES: [&str; 3] = ["Luyện Khí", "Trúc Cơ", "Kim Đan"];

impl World {
    fn new() -> Self {
        let f = Case::new();
        f.feature("wiki.stat", true);
        let ranks: [String; 3] = std::array::from_fn(|_| Uuid::new_v4().to_string());
        let nodes: [String; 3] = std::array::from_fn(|_| Uuid::new_v4().to_string());
        let system = with_ranks(&f.v, |r| {
            r.create_rank_system(OpId::new(), f.story.0, "Cảnh giới tu luyện", "character", 4)
        });
        let tree = with_skills(&f.v, |s| {
            s.create_skill_tree(OpId::new(), f.story.0, "Kiếm thuật", 4)
        });
        let world = Self {
            f,
            system,
            ranks,
            tree,
            nodes,
        };
        world.set_ranks(&world.f.v, &[0, 1, 2]);
        with_skills(&world.f.v, |s| {
            for (sort, name) in (0..).zip(["Căn bản", "Kiếm khí", "Kiếm vực"]) {
                s.upsert_skill(tree, &world.nodes[sort as usize], name, None, sort)?;
            }
            s.set_prerequisites(tree, &world.nodes[1], PrereqMode::All, &[&world.nodes[0]])
        });
        world
    }

    /// Ca ở Mục tiêu: Hạnh giữ Trúc Cơ, học Căn bản và Kiếm khí.
    fn filled() -> Self {
        let world = Self::new();
        world.hold(1, Some(1), Bound::Chapter(world.f.ch[1]));
        world.learn(0, Bound::Unknown, false);
        world.learn(1, Bound::Chapter(world.f.ch[0]), false);
        world
    }

    fn set_ranks(&self, v: &Vault, order: &[usize]) {
        let input: Vec<_> = order
            .iter()
            .map(|&n| RankInput {
                rank_id: self.ranks[n].clone(),
                name: RANK_NAMES[n].into(),
            })
            .collect();
        with_ranks(v, |r| r.set_ranks(self.system, &input));
    }

    fn hold(&self, person: usize, rank: Option<usize>, from: Bound) -> Uuid {
        self.hold_in(&self.f.v, person, rank, from)
    }

    fn hold_in(&self, v: &Vault, person: usize, rank: Option<usize>, from: Bound) -> Uuid {
        let rank = rank.map(|n| self.ranks[n].as_str());
        with_ranks(v, |r| {
            r.hold_rank(
                OpId::new(),
                self.f.context.0,
                self.system,
                self.f.p[person],
                rank,
                from,
                false,
            )
        })
    }

    fn learn(&self, node: usize, from: Bound, lost: bool) -> Uuid {
        with_skills(&self.f.v, |s| {
            s.record_skill(
                OpId::new(),
                self.f.context.0,
                self.tree,
                &self.nodes[node],
                self.f.p[1],
                from,
                lost,
                false,
            )
        })
        .learn_id
    }

    fn imported(&self) -> (Vault, Dir) {
        let dir = new_dir();
        let v = empty_vault(&dir);
        import(&v, &self.f.package(), &[]).unwrap();
        (v, dir)
    }
}

/// Tên bậc của mọi lần giữ của một người, theo thứ tự kể.
fn held(v: &Vault, context: ContextId, holder: Uuid) -> Vec<Option<String>> {
    with_ranks(v, |r| r.rank_history(context.0, holder))
        .into_iter()
        .map(|h| h.rank_id)
        .collect()
}

fn person(v: &Vault, story: StoryId, title: &str) -> Uuid {
    v.read(DbFile::Workspace, |db| {
        Ok(db.query_row(
            "SELECT profile_id FROM wiki_profiles JOIN objects ON object_id=profile_id
             WHERE owner_scope_id=?1 AND title=?2",
            params![story.0.as_bytes(), title],
            |row| row.get(0).map(Uuid::from_bytes),
        )?)
    })
    .unwrap()
}

fn ids(v: &Vault, sql: &str) -> Vec<Vec<Sql>> {
    dump(v, sql)
}

fn m3_records(path: &Path) -> Vec<u8> {
    let mut files: Vec<_> = fs::read_dir(path.join("records/modules/m03_rel"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    files.sort();
    files
        .into_iter()
        .flat_map(|f| fs::read(f).unwrap())
        .collect()
}

fn package_from(w: &World, v: &Vault) -> PathBuf {
    let scope = PackageScope::Story(w.f.story.0);
    capture(v, &w.f.dir, scope, &RelationPackageCodec).unwrap()
}

fn merge(v: &Vault, from: Uuid, to: Uuid, now: i64) -> Uuid {
    let hook = RelationMerge(&WikiReadProvider);
    merge_profiles_with_hooks(v, OpId::new(), from, to, now, &[&hook])
        .unwrap()
        .merge_id
}

fn undo(v: &Vault, merge: Uuid) -> Result<(), AppError> {
    undo_merge_with_hooks(v, merge, 99, &[&RelationMerge(&WikiReadProvider)])
}

// Nghiệm thu P-M96: ca 1, 2, 7 và Bất biến 1.
#[test]
fn restores_ranks_and_skills_even_when_the_feature_is_off() {
    let w = World::filled();
    w.f.feature("wiki.stat", false);
    let before = state(&w.f.v);
    let path = w.f.package();
    for scope in [PackageScope::Story(w.f.story.0), PackageScope::Library] {
        let package = w.f.capture_with(scope, &RelationPackageCodec).unwrap();
        let (v, _dir) = restore(&package).unwrap();
        assert_eq!(state(&v), before);
        let chapter = Bound::Chapter(w.f.ch[2]);
        let skills = with_skills(&v, |s| {
            s.skills_at(w.f.context.0, w.tree, w.f.p[1], chapter)
        })
        .skills;
        let learned = |n: usize| {
            skills
                .iter()
                .any(|s| s.node_id == w.nodes[n] && s.state == SkillState::Learned)
        };
        assert_eq!([learned(0), learned(1), learned(2)], [true, true, false]);
        assert_eq!(held(&v, w.f.context, w.f.p[1]), [Some(w.ranks[1].clone())]);
        assert_eq!(m3_records(&package_from(&w, &v)), m3_records(&path));
    }
    let (v, _dir) = w.imported();
    assert_eq!(state(&v), before);
    import(&v, &path, &[]).unwrap();
    assert_eq!(state(&v), before);
}

// Nghiệm thu P-M96: ca 3, Bất biến 2.
#[test]
fn taking_a_system_keeps_ranks_and_skills_still_in_use() {
    let w = World::filled();
    let (v, _dir) = w.imported();
    // Máy: Ông lái đò giữ Kim Đan. Gói: đã bỏ Kim Đan, đổi chỗ hai bậc kia và bỏ Kiếm vực.
    let kept = w.hold_in(&v, 2, Some(2), Bound::Unknown);
    exec(
        &v,
        "INSERT INTO rel_skill_learned(learn_id,context_id,tree_id,node_id,learner_id,learner_kind,from_mode)
         SELECT randomblob(16),context_id,tree_id,?1,?2,'wiki_profile','unknown' FROM rel_skill_learned LIMIT 1",
        params![w.nodes[2], w.f.p[2].as_bytes()],
    );
    w.set_ranks(&w.f.v, &[1, 0]);
    let spare = Uuid::new_v4().to_string();
    with_skills(&w.f.v, |s| s.remove_skill(w.tree, &w.nodes[2]));
    // Một kỹ năng ở máy không ai dùng thì gỡ theo gói.
    with_skills(&v, |s| s.upsert_skill(w.tree, &spare, "Bỏ dở", None, 9));
    let choices = [(w.system, TAKE), (w.tree, TAKE), (w.f.p[2], KEEP)];
    import(&v, &w.f.package(), &choices).unwrap();
    let order = dump(&v, "SELECT rank_id FROM rel_ranks ORDER BY sort");
    let expected = [1, 0, 2].map(|n| vec![Sql::Text(w.ranks[n].clone())]);
    assert_eq!(order, expected);
    let nodes = dump(&v, "SELECT node_id FROM rel_skill_nodes ORDER BY sort");
    assert_eq!(
        nodes,
        [0, 1, 2].map(|n| vec![Sql::Text(w.nodes[n].clone())])
    );
    assert_eq!(held(&v, w.f.context, w.f.p[2]), [Some(w.ranks[2].clone())]);
    assert!(
        ids(&v, "SELECT holding_id FROM rel_rank_holdings")
            .contains(&vec![Sql::Blob(kept.as_bytes().to_vec())])
    );
}

// Ca kề ca 3: bậc ở lại trùng số thứ tự với bậc của gói thì hai bậc vẫn phân được cao thấp.
#[test]
fn a_rank_that_stays_never_shares_a_position_with_one_from_the_package() {
    let w = World::filled();
    let (v, _dir) = w.imported();
    w.hold_in(&v, 2, Some(0), Bound::Unknown);
    w.set_ranks(&w.f.v, &[1, 2]);
    import(&v, &w.f.package(), &[(w.system, TAKE), (w.f.p[2], KEEP)]).unwrap();
    let order = dump(&v, "SELECT rank_id FROM rel_ranks ORDER BY sort");
    assert_eq!(
        order,
        [1, 2, 0].map(|n| vec![Sql::Text(w.ranks[n].clone())])
    );
    assert_eq!(dump(&v, "SELECT DISTINCT sort FROM rel_ranks").len(), 3);
}

// Nghiệm thu P-M96: ca 4, Bất biến 3. Kho chưa có Truyện gốc thì ID cũ bị chiếm mà không ai báo.
#[test]
fn copies_a_story_with_independent_ranks_and_skills() {
    for fresh in [false, true] {
        let w = World::filled();
        let scene = w.f.scene();
        w.hold(2, Some(0), Bound::Scene(scene));
        let (path, before) = (w.f.package(), state(&w.f.v));
        let dir = new_dir();
        let empty;
        let v = if fresh {
            empty = empty_vault(&dir);
            &empty
        } else {
            &w.f.v
        };
        import(v, &path, &[(w.f.story.0, ImportDecision::Copy)]).unwrap();
        let (story, context) = story_copy(v, w.f.story);
        let copied = state(v);
        if fresh {
            for (new, old) in copied.iter().zip(&before) {
                assert_eq!(new.len(), old.len());
            }
            for n in [0, 2, 3, 6] {
                assert!(
                    copied[n]
                        .iter()
                        .all(|r| before[n].iter().all(|o| o[0] != r[0]))
                );
            }
            import(v, &path, &[]).unwrap();
        }
        let both = state(v);
        for (rows, old) in both.iter().zip(&before) {
            assert_eq!(rows.len(), old.len() * 2);
            assert!(old.iter().all(|row| rows.contains(row)));
        }
        let twin = person(v, story, "Hạnh");
        assert_eq!(held(v, context, twin), [Some(w.ranks[1].clone())]);
        let system = with_ranks(v, |r| r.list_rank_systems(story.0)).remove(0);
        with_ranks(v, |r| {
            let ranks: Vec<_> = system
                .ranks
                .iter()
                .map(|rank| RankInput {
                    rank_id: rank.rank_id.clone(),
                    name: format!("{} mới", rank.name),
                })
                .collect();
            r.set_ranks(system.system_id, &ranks)
        });
        let after = state(v);
        assert!(
            before
                .iter()
                .zip(&after)
                .all(|(old, new)| old.iter().all(|r| new.contains(r)))
        );
    }
}

// Nghiệm thu P-M96: ca 14. Hệ không đổi ID, chỉ người giữ đổi.
#[test]
fn copies_one_person_with_their_ranks_and_skills() {
    let w = World::filled();
    let (path, before) = (w.f.package(), state(&w.f.v));
    import(&w.f.v, &path, &[(w.f.p[1], ImportDecision::Copy)]).unwrap();
    let after = state(&w.f.v);
    for n in [0, 1, 3, 4, 5] {
        assert_eq!(after[n], before[n]);
    }
    assert_eq!((after[2].len(), after[6].len()), (2, 4));
    assert!(
        [2, 6]
            .iter()
            .all(|&n| before[n].iter().all(|r| after[n].contains(r)))
    );
    let twin = dump(
        &w.f.v,
        &format!(
            "SELECT holder_id FROM rel_rank_holdings WHERE holder_id<>x'{}'",
            w.f.p[1].simple()
        ),
    );
    let Sql::Blob(twin) = &twin[0][0] else {
        unreachable!()
    };
    let twin = Uuid::from_slice(twin).unwrap();
    assert_eq!(held(&w.f.v, w.f.context, twin), [Some(w.ranks[1].clone())]);
    assert_eq!(
        dump(&w.f.v, "SELECT DISTINCT learner_id FROM rel_skill_learned").len(),
        2
    );
}

// Nghiệm thu P-M96: ca 5, 6.
#[test]
fn restores_archived_systems_and_merged_holders() {
    let w = World::filled();
    w.hold(0, Some(0), Bound::Unknown);
    merge(&w.f.v, w.f.p[0], w.f.p[1], 5);
    with_ranks(&w.f.v, |r| {
        r.set_rank_system_archived(w.system, true, OpId::new(), 6)
    });
    with_skills(&w.f.v, |s| {
        s.set_skill_tree_archived(w.tree, true, OpId::new(), 6)
    });
    let path = w.f.package();
    let (v, _dir) = restore(&path).unwrap();
    assert_eq!(state(&v), state(&w.f.v));
    assert_eq!(resolve_profile(&v, w.f.p[0]).unwrap(), w.f.p[1]);
    assert!(with_ranks(&v, |r| r.list_rank_systems(w.f.story.0))[0].archived);
    with_ranks(&v, |r| {
        r.set_rank_system_archived(w.system, false, OpId::new(), 7)
    });
    let expected = [Some(w.ranks[0].clone()), Some(w.ranks[1].clone())];
    assert_eq!(held(&v, w.f.context, w.f.p[0]), expected);
}

// Nghiệm thu P-M96: ca 8, 9. Lỗi nêu hệ hoặc cây; không hàng nào của M3 đổi.
#[test]
fn refuses_a_person_whose_rank_or_skill_the_kept_side_lacks() {
    for (skills, scene) in [(false, false), (true, false), (false, true)] {
        let w = World::filled();
        let place = w.f.scene();
        let (v, _dir) = w.imported();
        let owner = if skills {
            // Căn bản là điều kiện của Kiếm khí trong gói. Máy đã bỏ cả hai.
            exec(&v, "DELETE FROM rel_skill_learned", []);
            with_skills(&v, |s| {
                s.set_prerequisites(w.tree, &w.nodes[1], PrereqMode::All, &[])?;
                s.remove_skill(w.tree, &w.nodes[0])
            });
            w.tree
        } else {
            let from = if scene {
                Bound::Scene(place)
            } else {
                Bound::Unknown
            };
            w.hold(1, Some(2), from);
            w.set_ranks(&v, &[0, 1]);
            w.system
        };
        let before = state(&v);
        let choices = [(w.f.p[1], TAKE), (owner, KEEP)];
        let error = import(&v, &w.f.package(), &choices).unwrap_err();
        let kind = if skills {
            "rel_skill_tree"
        } else {
            "rel_rank_system"
        };
        assert_eq!(error.code, "conflict.state");
        assert_eq!(
            error.fields.as_ref().unwrap()[0].field,
            format!("{kind}:{owner}"),
            "{skills} {scene} {error:?}"
        );
        assert_eq!(state(&v), before);
    }
}

// Nghiệm thu P-A89: ca ở Mục tiêu và cây kỹ năng. Gói còn mang một Chương mới; lượt bị từ chối
// không để lại Chương đó.
#[test]
fn refuses_before_the_chapters_of_the_package_enter_the_vault() {
    for skills in [false, true] {
        let w = World::filled();
        let (v, _dir) = w.imported();
        let owner = if skills {
            exec(&v, "DELETE FROM rel_skill_learned", []);
            with_skills(&v, |s| {
                s.set_prerequisites(w.tree, &w.nodes[1], PrereqMode::All, &[])?;
                s.remove_skill(w.tree, &w.nodes[0])
            });
            w.tree
        } else {
            w.hold(1, Some(2), Bound::Unknown);
            w.set_ranks(&v, &[0, 1]);
            w.system
        };
        let chapter = LibChapterCreateReq {
            op_id: OpId::new(),
            story_id: w.f.story,
            context_id: Some(w.f.context),
            volume_id: None,
        };
        lib_chapter_create(&w.f.v, chapter, 1).unwrap();
        let count = || dump(&v, "SELECT chapter_id FROM chapters").len();
        let (chapters, before) = (count(), state(&v));
        let choices = [(w.f.p[1], TAKE), (owner, KEEP)];
        let error = import(&v, &w.f.package(), &choices).unwrap_err();
        assert_eq!((count(), state(&v)), (chapters, before));
        assert_eq!(error.code, "conflict.state");
        assert_eq!(error.detail.as_deref(), Some(owner.to_string().as_str()));
        // Lấy cả hai thì nhập được, và Chương vào kho.
        import(&v, &w.f.package(), &[(w.f.p[1], TAKE), (owner, TAKE)]).unwrap();
        assert_eq!(count(), chapters + 1);
    }
}

// Nghiệm thu P-M96: ca 10. Ca kề: lần giữ và lần học ở cảnh, ở mốc thế giới, rời hệ.
#[test]
fn carries_repeated_records_and_every_kind_of_start() {
    let w = World::new();
    let scene = w.f.scene();
    for (n, lost) in [(0, false), (1, true), (2, false)] {
        w.learn(1, Bound::Chapter(w.f.ch[n]), lost);
    }
    w.learn(0, Bound::Scene(scene), false);
    w.hold(1, Some(0), Bound::Scene(scene));
    w.hold(1, None, Bound::Chapter(w.f.ch[2]));
    let world = w.hold(1, Some(1), Bound::Unknown);
    exec(
        &w.f.v,
        "UPDATE rel_rank_holdings SET from_mode='world',from_world_min=1440.5,sub_no=3
         WHERE holding_id=?1",
        [world.as_bytes()],
    );
    let path = w.f.package();
    let (restored, _a) = restore(&path).unwrap();
    let (imported, _b) = w.imported();
    for v in [&restored, &imported] {
        assert_eq!(state(v), state(&w.f.v));
        let at = |n: usize| {
            with_skills(v, |s| {
                s.skills_at(w.f.context.0, w.tree, w.f.p[1], Bound::Chapter(w.f.ch[n]))
            })
            .skills
            .into_iter()
            .find(|s| s.node_id == w.nodes[1])
            .unwrap()
            .state
        };
        assert_eq!(
            [at(0), at(1), at(2)],
            [SkillState::Learned, SkillState::Lost, SkillState::Learned]
        );
    }
    import(&imported, &path, &[]).unwrap();
    assert_eq!(state(&imported), state(&w.f.v));
    // Lấy bản gói khi máy đã gỡ hàng ở cảnh: hàng đó trở lại ở bước nạp liên kết.
    exec(
        &imported,
        "DELETE FROM rel_rank_holdings WHERE from_mode='scene'",
        [],
    );
    import(&imported, &path, &[(w.f.p[1], TAKE)]).unwrap();
    assert_eq!(state(&imported), state(&w.f.v));
}

// Nghiệm thu P-M96: ca 11, Bất biến 4.
#[test]
fn taking_a_person_takes_the_whole_list_even_when_empty() {
    let w = World::filled();
    let (v, _dir) = w.imported();
    let full = w.f.package();
    exec(&w.f.v, "DELETE FROM rel_rank_holdings", []);
    exec(&w.f.v, "DELETE FROM rel_skill_learned", []);
    let empty = w.f.package();
    let count = |v: &Vault| (state(v)[2].len(), state(v)[6].len());

    assert_eq!(import(&v, &empty, &[]).unwrap_err().code, "conflict.state");
    import(&v, &empty, &[(w.f.p[1], KEEP)]).unwrap();
    assert_eq!(count(&v), (1, 2));
    import(&v, &empty, &[(w.f.p[1], TAKE)]).unwrap();
    assert_eq!(count(&v), (0, 0));

    assert_eq!(import(&v, &full, &[]).unwrap_err().code, "conflict.state");
    assert_eq!(count(&v), (0, 0));
    import(&v, &full, &[(w.f.p[1], TAKE)]).unwrap();
    assert_eq!(count(&v), (1, 2));
}

// Nghiệm thu P-M96: ca 12. Lần giữ đi qua hai người nhưng hệ không đổi, nên ID ở nhật ký đầu
// vẫn là ID của hàng thật.
#[test]
fn undoes_merges_after_restore_and_twice_after_copy() {
    let w = World::filled();
    let first = merge(&w.f.v, w.f.p[1], w.f.p[0], 5);
    let once = w.f.package();
    let (v, _dir) = restore(&once).unwrap();
    undo(&v, first).unwrap();
    assert_eq!(held(&v, w.f.context, w.f.p[1]), [Some(w.ranks[1].clone())]);
    assert_eq!(
        dump(&v, "SELECT DISTINCT learner_id FROM rel_skill_learned").len(),
        1
    );

    let second = merge(&w.f.v, w.f.p[0], w.f.p[2], 6);
    let path = w.f.package();
    import(&w.f.v, &path, &[(w.f.story.0, ImportDecision::Copy)]).unwrap();
    let (story, context) = story_copy(&w.f.v, w.f.story);
    let merges = dump(
        &w.f.v,
        "SELECT merge_id FROM wiki_merges ORDER BY merged_utc_ms DESC",
    );
    let copied: Vec<_> = merges
        .iter()
        .map(|row| match &row[0] {
            Sql::Blob(id) => Uuid::from_slice(id).unwrap(),
            _ => unreachable!(),
        })
        .filter(|id| ![first, second].contains(id))
        .collect();
    assert_eq!(copied.len(), 2);
    for id in copied {
        undo(&w.f.v, id).unwrap();
    }
    let twin = person(&w.f.v, story, "Hạnh");
    assert_eq!(held(&w.f.v, context, twin), [Some(w.ranks[1].clone())]);
    let learners = dump(
        &w.f.v,
        &format!(
            "SELECT DISTINCT learner_id FROM rel_skill_learned WHERE context_id=x'{}'",
            context.0.simple()
        ),
    );
    assert_eq!(learners, [vec![Sql::Blob(twin.as_bytes().to_vec())]]);
}

// Nghiệm thu P-M96: ca 13.
#[test]
fn backs_up_purged_holders_outside_profiles_and_nested_ranks() {
    let w = World::filled();
    w.hold(2, Some(0), Bound::Unknown);
    exec(
        &w.f.v,
        "UPDATE rel_ranks SET parent_rank_id=?1,name=NULL,name_pattern='Tầng {n}',sub_spec='{\"so\":9}' WHERE rank_id=?2",
        params![w.ranks[2], w.ranks[0]],
    );
    exec(
        &w.f.v,
        "UPDATE rel_rank_systems SET context_names='{\"a\":\"b\"}'",
        [],
    );
    let purge = |id: Uuid| {
        let operation = |now| archive::ArchiveOperation {
            op_id: OpId::new(),
            root_object_id: id,
            reason: None,
            now,
        };
        w.f.v
            .write(DbFile::Workspace, |tx| {
                archive::archive(tx, &operation(7), &[])
            })
            .unwrap();
        purge_profile(&w.f.v, &operation(8)).unwrap();
    };
    with_skills(&w.f.v, |s| {
        s.upsert_skill(w.tree, &w.nodes[2], "Kiếm vực", Some(w.f.p[0]), 2)
    });
    purge(w.f.p[2]);
    purge(w.f.p[0]);
    let (v, _dir) = restore(&w.f.package()).unwrap();
    let (new, old) = (state(&v), state(&w.f.v));
    for n in [0, 1, 3, 4, 5, 6] {
        assert_eq!(new[n], old[n]);
    }
    assert_eq!((new[2].len(), old[2].len()), (1, 2));
    assert_eq!(held(&v, w.f.context, w.f.p[1]), [Some(w.ranks[1].clone())]);
    assert_eq!(state(&w.imported().0)[4], old[4]);
}

// Ca kề ca 13: kỹ năng gắn thẳng hồ sơ Thư viện, không qua tham chiếu Dùng chung.
#[test]
fn backs_up_a_skill_linked_to_a_library_profile() {
    let w = World::filled();
    let library = dump(
        &w.f.v,
        "SELECT scope_id FROM scopes WHERE scope_kind='library'",
    );
    let Sql::Blob(library) = &library[0][0] else {
        unreachable!()
    };
    let profile = create_profile(
        &w.f.v,
        &NewProfile {
            op_id: OpId::new(),
            scope_id: Uuid::from_slice(library).unwrap(),
            title: "Kiếm phổ",
            type_codes: &["character"],
        },
        1,
    )
    .unwrap();
    with_skills(&w.f.v, |s| {
        s.upsert_skill(w.tree, &w.nodes[2], "Kiếm vực", Some(profile), 2)
    });
    let path = w.f.package();
    let (v, _dir) = restore(&path).unwrap();
    assert_eq!(state(&v), state(&w.f.v));
    let row = v.read_object(profile).unwrap().unwrap();
    assert_eq!(row.presence, "outside_package");
    import(&w.f.v, &path, &[]).unwrap();
    assert_eq!(state(&v), state(&w.f.v));
}

// Ca kề ca 11: từ lúc sao lưu, máy đã gộp Hạnh sang Lão Lục nên lần giữ mang ID đó đang ở người khác.
#[test]
fn refuses_to_take_a_list_whose_rows_moved_to_someone_else() {
    let w = World::filled();
    let path = w.f.package();
    merge(&w.f.v, w.f.p[1], w.f.p[0], 5);
    let before = state(&w.f.v);
    let choices = [(w.f.p[1], TAKE), (w.f.p[0], KEEP)];
    let error = import(&w.f.v, &path, &choices).unwrap_err();
    assert_eq!(error.code, "conflict.state");
    assert!(error.detail.unwrap().contains("belongs to another profile"));
    assert_eq!(state(&w.f.v), before);
}

// Ca kề ca 10: lượt nhập dừng sau lô M3, tác giả ghi đúng mốc đó ở máy rồi nhập tiếp.
#[test]
fn keeps_a_rank_written_at_the_same_scene_while_the_import_was_stopped() {
    let w = World::new();
    let scene = w.f.scene();
    w.hold(1, Some(0), Bound::Scene(scene));
    w.learn(0, Bound::Scene(scene), false);
    let dir = new_dir();
    let v = empty_vault(&dir);
    let codecs = restore_codecs();
    let (job, path) = (Uuid::new_v4(), w.f.package());
    let run = || {
        let staged = stage_import_package(&v, &path, job, &codecs)?;
        let request = ImportRequest {
            decisions: BTreeMap::new(),
            allow_partial: false,
        };
        vault_import(&v, staged, &codecs, &request)
    };
    // Dừng ở bước liên kết: cảnh đã có, lần giữ ở cảnh chưa vào.
    exec(
        &v,
        "CREATE TRIGGER stop_ranks BEFORE INSERT ON rel_rank_holdings
         BEGIN SELECT RAISE(ABORT,'stop'); END",
        [],
    );
    assert!(run().unwrap_err().detail.unwrap().contains("stop"));
    exec(&v, "DROP TRIGGER stop_ranks", []);
    let mine = w.hold_in(&v, 1, Some(2), Bound::Scene(scene));
    run().unwrap();
    assert_eq!(held(&v, w.f.context, w.f.p[1]), [Some(w.ranks[2].clone())]);
    let left = dump(&v, "SELECT holding_id FROM rel_rank_holdings");
    assert_eq!(left, [vec![Sql::Blob(mine.as_bytes().to_vec())]]);
    assert_eq!(dump(&v, "SELECT 1 FROM rel_skill_learned").len(), 1);
}

// Hợp đồng P-M96: bản ghi hỏng bị chặn trước khi ghi.
#[test]
fn refuses_malformed_progress_records() {
    let w = World::filled();
    let records: Vec<Value> = String::from_utf8(m3_records(&w.f.package()))
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    let of = |kind: &str| {
        records
            .iter()
            .find(|r| r["kind"] == kind && r["holdings"] != json!([]))
            .unwrap()
            .clone()
    };
    let check = |kind: &str, change: &dyn Fn(&mut Value)| {
        let mut record = of(kind);
        PackageCodec::validate(&RelationPackageCodec, &record).unwrap();
        change(&mut record);
        let error = PackageCodec::validate(&RelationPackageCodec, &record).unwrap_err();
        assert_eq!(error.code, "io.unreadable");
    };
    check("rel_rank_system", &|r| {
        r["ranks"][0]["rank_id"] = r["ranks"][1]["rank_id"].clone()
    });
    check("rel_rank_system", &|r| {
        r["ranks"][0]["parent_rank_id"] = json!("lạ")
    });
    check("rel_rank_system", &|r| {
        r["ranks"][0]["parent_rank_id"] = r["ranks"][0]["rank_id"].clone();
    });
    check("rel_rank_system", &|r| {
        r["ranks"][0]["name"] = Value::Null;
    });
    check("rel_skill_tree", &|r| {
        r["prereqs"][0]["requires_node_id"] = json!("lạ")
    });
    check("rel_skill_tree", &|r| {
        r["prereqs"][0]["mode"] = json!("some")
    });
    check("rel_skill_tree", &|r| {
        r["nodes"][0]["profile_kind"] = json!("wiki_profile")
    });
    check("rel_holder", &|r| {
        r["holdings"][0]["from_mode"] = json!("scene")
    });
    check("rel_holder", &|r| r["learned"][0]["lost"] = json!(2));
    check("rel_holder", &|r| r["learned"] = Value::Null);
    // P-G48: cờ «chỉ trong Chương này» sai kiểu, hoặc ở mốc không phải Chương.
    check("rel_holder", &|r| {
        r["holdings"][0]["only_here"] = json!(true)
    });
    check("rel_holder", &|r| r["holdings"][0]["only_here"] = json!(2));
    check("rel_holder", &|r| {
        let start = r["learned"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|row| row["from_mode"] == "unknown");
        start.unwrap()["only_here"] = json!(1);
    });
}

/// Một hàng thường và một hàng có cờ ở cùng Chương thứ hai, cho cả bậc lẫn kỹ năng.
fn with_rows_only_here() -> World {
    let w = World::filled();
    let (context, from) = (w.f.context.0, Bound::Chapter(w.f.ch[1]));
    with_ranks(&w.f.v, |r| {
        let rank = Some(w.ranks[0].as_str());
        r.hold_rank(
            OpId::new(),
            context,
            w.system,
            w.f.p[1],
            rank,
            from.clone(),
            true,
        )
    });
    with_skills(&w.f.v, |s| {
        let node = &w.nodes[1];
        s.record_skill(
            OpId::new(),
            context,
            w.tree,
            node,
            w.f.p[1],
            from,
            true,
            true,
        )
    });
    w
}

/// Bậc và trạng thái Kiếm khí ở ba Chương.
fn seen(w: &World, v: &Vault, context: ContextId, who: Uuid) -> Vec<(Option<usize>, SkillState)> {
    w.f.ch[..3]
        .iter()
        .map(|&chapter| {
            let unit = Bound::Chapter(chapter);
            let rank = with_ranks(v, |r| r.rank_at(context.0, w.system, who, unit.clone()));
            let skills = with_skills(v, |s| s.skills_at(context.0, w.tree, who, unit));
            let rank = rank
                .rank_id
                .and_then(|id| w.ranks.iter().position(|r| *r == id));
            (rank, skills.skills[1].state)
        })
        .collect()
}

// Nghiệm thu P-G48 ca 12: sao lưu, phục hồi, nhập gói, nhập lại và lấy bản gói đều giữ cờ.
#[test]
fn carries_rows_only_here() {
    let w = with_rows_only_here();
    let expected = [
        (None, SkillState::Learned),
        (Some(0), SkillState::NotLearned),
        (Some(1), SkillState::Learned),
    ];
    let path = w.f.package();
    let (restored, _a) = restore(&path).unwrap();
    let (imported, _b) = w.imported();
    import(&imported, &path, &[]).unwrap();
    for v in [&w.f.v, &restored, &imported] {
        assert_eq!(state(v), state(&w.f.v));
        assert_eq!(seen(&w, v, w.f.context, w.f.p[1]), expected);
    }
    exec(
        &imported,
        "UPDATE rel_rank_holdings SET rank_id=NULL WHERE only_here=1",
        [],
    );
    import(&imported, &path, &[(w.f.p[1], TAKE)]).unwrap();
    assert_eq!(state(&imported), state(&w.f.v));
    // Bản sao của Truyện giữ cờ ở hàng mới.
    import(&w.f.v, &path, &[(w.f.story.0, ImportDecision::Copy)]).unwrap();
    for table in ["rel_rank_holdings", "rel_skill_learned"] {
        let sql = format!("SELECT count(DISTINCT context_id) FROM {table} WHERE only_here=1");
        assert_eq!(dump(&w.f.v, &sql), [[Sql::Integer(2)]]);
    }
}

// Nghiệm thu P-G48 ca 12, vế gói cũ: thiếu cờ thì đọc là 0 và nhập lại không coi là khác.
#[test]
fn reads_progress_written_before_the_flag() {
    let w = World::filled();
    let scene = w.f.scene();
    w.hold(1, Some(0), Bound::Scene(scene));
    let codec = Altered(|record: &mut Value| {
        for list in ["holdings", "learned"] {
            let rows = record.get_mut(list).and_then(Value::as_array_mut);
            for row in rows.into_iter().flatten() {
                row.as_object_mut().unwrap().remove("only_here");
            }
        }
    });
    let scope = PackageScope::Story(w.f.story.0);
    let path = w.f.capture_with(scope, &codec).unwrap();
    assert!(
        !String::from_utf8(m3_records(&path))
            .unwrap()
            .contains("only_here")
    );
    let (v, _dir) = restore(&path).unwrap();
    assert_eq!(state(&v), state(&w.f.v));
    let dir = new_dir();
    let target = empty_vault(&dir);
    for _ in 0..2 {
        import(&target, &path, &[]).unwrap();
        assert_eq!(state(&target), state(&w.f.v));
    }
}
