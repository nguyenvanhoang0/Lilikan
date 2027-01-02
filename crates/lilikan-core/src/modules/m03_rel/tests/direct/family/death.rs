//! P-G83 · Một người qua đời thì họ hàng vẫn gọi như cũ; chấm dứt mới hết.
use super::*;
use crate::{
    common::id::ContextId,
    modules::m03_rel::{
        PathRole,
        commands::{RelFamilyGetReq, RelKinshipGetReq, rel_family_get, rel_kinship_get},
    },
};
use PathRole as P;
use Role as R;

const DEATH: Option<&str> = Some("death");
const HANH: usize = 0;
const HAI: usize = 1;
const LAC: usize = 2;
const TAM: usize = 3;
const LAN: usize = 4;
const TU: usize = 5;

/// Chương đầu và Chương cuối; `None` ở cuối là còn tiếp.
type Chapters = (usize, Option<usize>);
/// `None` ở đầu là «Trước truyện».
type Period = (Option<Chapters>, Option<&'static str>);

/// Trạng thái của một người: vai, đã chấm dứt, đã mất, chắc chắn.
type Status = (Role, bool, bool, bool);
/// Chương và trạng thái thấy ở Chương đó.
type Seen = (usize, Option<Status>);

const fn until(first: usize, last: usize, reason: Option<&'static str>) -> Period {
    (Some((first, Some(last))), reason)
}
const fn since(first: usize) -> Period {
    (Some((first, None)), None)
}
const BEFORE_DEATH: Period = (None, DEATH);

impl Family {
    /// Thay mọi khoảng của quan hệ, ghi theo đúng thứ tự đã cho.
    fn periods(&self, id: Uuid, periods: &[Period]) {
        self.f
            .vault
            .write(DbFile::Workspace, |tx| {
                tx.execute("DELETE FROM rel_spans WHERE relation_id=?", [id.as_bytes()])?;
                for (chapters, reason) in periods {
                    let chapter = |n: usize| self.f.chapters[n - 1].into_bytes();
                    let last = chapters.and_then(|c| c.1);
                    tx.execute(
                        "INSERT INTO rel_spans(span_id,context_id,relation_id,start_mode,
                         start_chapter_id,end_mode,end_chapter_id,before_story,end_reason)
                         VALUES(?,?,?,?,?,?,?,?,?)",
                        params![
                            Uuid::new_v4().as_bytes(),
                            self.f.context.as_bytes(),
                            id.as_bytes(),
                            chapters.map_or("unknown", |_| "chapter"),
                            chapters.map(|c| chapter(c.0)),
                            match (chapters, last) {
                                (None, _) => "unknown",
                                (_, None) => "ongoing",
                                _ => "chapter",
                            },
                            last.map(chapter),
                            chapters.is_none(),
                            reason
                        ],
                    )?;
                }
                Ok(())
            })
            .unwrap();
    }
    /// Khoảng chưa rõ cả hai đầu.
    fn unclear(&self, id: Uuid) {
        self.periods(id, &[]);
        self.sql(
            "INSERT INTO rel_spans(span_id,context_id,relation_id,start_mode,end_mode)
             VALUES(randomblob(16),(SELECT context_id FROM rel_relations WHERE relation_id=?1),?1,
             'unknown','unknown')",
            id,
        );
    }
    fn sql(&self, sql: &str, id: Uuid) {
        let run = |tx: &Transaction| Ok(tx.execute(sql, [id.as_bytes()])?);
        assert_eq!(self.f.vault.write(DbFile::Workspace, run).unwrap(), 1);
    }
    fn state(&self, e: usize, t: usize, at: Option<usize>) -> Option<Status> {
        let k = self.role(e, t, at)?;
        Some((k.role, k.former, k.ended_by_death, k.certain))
    }
    /// Cạnh: đã chấm dứt, đã mất, chắc chắn.
    fn edge_state(&self, e: usize, id: Uuid, at: Option<usize>) -> Option<(bool, bool, bool)> {
        let edges = self.tree_at(e, at).edges;
        let edge = edges.into_iter().find(|x| x.relation_id == id)?;
        Some((edge.former, edge.ended_by_death, edge.certain))
    }
    /// Đường đi: vai, đã chấm dứt, đã mất, người ở cuối chặng.
    fn way(&self, e: usize, t: usize, at: Option<usize>) -> Vec<(PathRole, bool, bool, usize)> {
        let nodes = self.tree_at(e, at).nodes;
        let node = nodes.iter().find(|n| n.profile_id == self.ids[t]).unwrap();
        node.path
            .iter()
            .map(|s| (s.role, s.ended, s.ended_by_death, self.index(s.profile_id)))
            .collect()
    }
    /// Nhà của Hạnh: chú Tám kém cha Hạnh hai tuổi, vợ chú là Lan. Trả ID hôn nhân của chú.
    fn uncle() -> (Self, Uuid) {
        let mut g = Self::example();
        g.age[HAI] = Some(40);
        g.age[TAM] = Some(38);
        let id = g.get(TAM, LAN).via[0][0];
        (g, id)
    }
    /// Hạnh có cha là 1, mẹ là 2; cha mẹ cưới theo `birth`. Người thứ 3 cưới cha theo `step`.
    fn blended(birth: Option<&[Period]>, step: &[Period]) -> Self {
        let mut g = Self::new();
        g.gender[1..4].copy_from_slice(&[Some(Male), Some(Female), Some(Female)]);
        g.parent(1, HANH);
        g.parent(2, HANH);
        if let Some(periods) = birth {
            let id = g.spouse(1, 2);
            g.periods(id, periods);
        }
        let id = g.spouse(1, 3);
        g.periods(id, step);
        g
    }
}

// Nghiệm thu P-G83: 1, 8b. Chú mất ở Chương 20 thì vợ chú vẫn là thím; ly hôn thì hết.
#[test]
fn an_uncles_widow_is_still_an_aunt() {
    let (g, marriage) = Family::uncle();
    g.periods(marriage, &[until(1, 20, DEATH)]);
    let live = Some((R::ParentSiblingSpouse, false, false, true));
    let widow = Some((R::ParentSiblingSpouse, false, true, true));
    assert_eq!(g.state(HANH, LAN, Some(20)), live);
    assert_eq!(
        g.edge_state(HANH, marriage, Some(20)),
        Some((false, false, true))
    );
    for at in [Some(21), Some(42), None] {
        assert_eq!(g.state(HANH, LAN, at), widow, "{at:?}");
        assert_eq!(g.role(HANH, LAN, at).unwrap().terms, [YoungerUnclesWife]);
        assert_eq!(g.edge_state(HANH, marriage, at), Some((false, true, true)));
        // Chính chú vẫn nối bằng máu mủ nên không mang dấu.
        assert_eq!(
            g.state(HANH, TAM, at),
            Some((R::ParentSibling, false, false, true))
        );
    }
    g.periods(marriage, &[until(1, 20, None)]);
    assert_eq!(g.state(HANH, LAN, Some(20)), live);
    for at in [Some(21), None] {
        assert_eq!(g.state(HANH, LAN, at), None, "{at:?}");
        assert_eq!(g.edge_state(HANH, marriage, at), Some((true, false, true)));
    }
}

// Nghiệm thu P-G83: 2
#[test]
fn a_widow_still_has_a_husband() {
    let (g, marriage) = Family::uncle();
    for (reason, former) in [(DEATH, false), (None, true)] {
        g.periods(marriage, &[until(1, 20, reason)]);
        for (at, ended) in [(Some(20), false), (Some(21), true), (None, true)] {
            let kin = g.role(LAN, TAM, at).unwrap();
            assert_eq!(kin.terms, [Husband]);
            assert_eq!(
                g.state(LAN, TAM, at),
                Some((R::Spouse, ended && former, ended && !former, true))
            );
        }
    }
}

// Nghiệm thu P-G83: 3, 4. Chồng Hạnh (1) mất ở Chương 20, Hạnh lấy Minh (5) ở Chương 30.
#[test]
fn in_laws_stay_after_the_husband_dies_and_after_a_new_marriage() {
    let mut g = Family::new();
    g.gender[1..7].copy_from_slice(&[Male, Male, Female, Male, Male, Female].map(Some));
    g.age[1] = Some(30);
    g.age[4] = Some(20);
    let first = g.spouse(HANH, 1);
    for child in [1, 4] {
        g.parent(2, child);
        g.parent(3, child);
    }
    let second = g.spouse(HANH, 5);
    g.parent(6, 5);
    g.periods(second, &[since(30)]);
    for (reason, kept) in [(DEATH, true), (None, false)] {
        g.periods(first, &[until(1, 20, reason)]);
        for (person, role, term) in [
            (2, R::SpouseParent, HusbandsFather),
            (3, R::SpouseParent, HusbandsMother),
            (4, R::SpouseSibling, HusbandsYoungerSibling),
        ] {
            for at in [Some(21), Some(31), None] {
                assert_eq!(
                    g.state(HANH, person, at),
                    kept.then_some((role, false, true, true)),
                    "{person} {at:?}"
                );
                if kept {
                    assert_eq!(g.role(HANH, person, at).unwrap().terms, [term]);
                }
            }
        }
        let live = Some((R::SpouseParent, false, false, true));
        assert_eq!(g.state(HANH, 6, Some(31)), live);
        assert_eq!(g.state(HANH, 6, Some(29)), None);
    }
}

// Nghiệm thu P-G83: 5
#[test]
fn a_first_wife_who_died_before_the_story_is_an_aunt_too() {
    let (mut g, _) = Family::uncle();
    g.gender[6] = Some(Female);
    let first = g.spouse(TAM, 6);
    for at in [Some(1), Some(42), None] {
        g.periods(first, &[BEFORE_DEATH]);
        let aunt = g.role(HANH, 6, at).unwrap();
        assert_eq!(aunt.terms, [YoungerUnclesWife]);
        assert_eq!(
            g.state(HANH, 6, at),
            Some((R::ParentSiblingSpouse, false, true, true))
        );
        assert_eq!(
            g.state(HANH, LAN, at),
            Some((R::ParentSiblingSpouse, false, false, true))
        );
        assert_eq!(g.state(TAM, 6, at), Some((R::Spouse, false, true, true)));
        // Không ghi lý do: như P-G06.
        g.periods(first, &[(None, None)]);
        assert_eq!(g.state(HANH, 6, at), None);
        assert_eq!(g.state(TAM, 6, at), Some((R::Spouse, true, false, true)));
    }
}

// Nghiệm thu P-G83: 6
#[test]
fn a_stepmother_stays_after_she_or_the_father_dies() {
    let birth = [until(1, 10, None)];
    for (reason, kept) in [(DEATH, true), (None, false)] {
        let g = Family::blended(Some(&birth), &[until(30, 40, reason)]);
        let live = Some((R::StepParent, false, false, true));
        assert_eq!(g.state(HANH, 3, Some(40)), live);
        for at in [Some(41), None] {
            let expected = kept.then_some((R::StepParent, false, true, true));
            assert_eq!(g.state(HANH, 3, at), expected, "{at:?}");
            let way = if kept {
                vec![]
            } else {
                vec![(P::Father, false, false, 1), (P::Spouse, true, false, 3)]
            };
            assert_eq!(g.way(HANH, 3, at), way);
        }
    }
    // Cha dượng, với hôn nhân của cha mẹ ruột cũng kết thúc vì qua đời.
    let mut g = Family::blended(Some(&[until(1, 10, DEATH)]), &[]);
    g.gender[4] = Some(Male);
    let id = g.spouse(4, 2);
    g.periods(id, &[until(11, 20, DEATH)]);
    for at in [Some(21), None] {
        let kin = g.role(HANH, 4, at).unwrap();
        assert_eq!(
            (kin.role, kin.ended_by_death, kin.terms),
            (R::StepParent, true, vec![StepFather])
        );
    }
}

// Nghiệm thu P-G83: 6b. Người vợ đã mất chỉ là mẹ kế khi biết chắc cưới sau mẹ ruột.
#[test]
fn a_wife_who_died_first_is_not_a_stepmother() {
    let birth = [until(20, 42, None)];
    let cases: [(Option<&[Period]>, &[Period]); 7] = [
        // Cưới trước, cưới cùng Chương, cưới trước truyện.
        (Some(&birth), &[until(1, 10, DEATH)]),
        (Some(&birth), &[until(20, 22, DEATH)]),
        (Some(&birth), &[BEFORE_DEATH]),
        // Hôn nhân của cha mẹ ruột không ghi khoảng, trước truyện, không ghi.
        (Some(&[]), &[until(21, 22, DEATH)]),
        (Some(&[(None, None)]), &[until(21, 22, DEATH)]),
        (None, &[until(21, 22, DEATH)]),
        // Tái hôn: lần cưới đầu ở trước truyện.
        (Some(&birth), &[(None, None), until(21, 22, DEATH)]),
    ];
    let late_wife = [(P::Father, false, false, 1), (P::Spouse, false, true, 3)];
    for (i, (birth, step)) in cases.into_iter().enumerate() {
        let g = Family::blended(birth, step);
        for at in [Some(30), None] {
            assert_eq!(g.state(HANH, 3, at), None, "{i} {at:?}");
            assert_eq!(g.way(HANH, 3, at), late_wife, "{i} {at:?}");
        }
    }
    // Chồng đầu đã mất của mẹ không phải cha dượng; cưới sau cha ruột thì phải.
    let mut g = Family::blended(Some(&birth), &[]);
    g.gender[4] = Some(Male);
    let first = g.spouse(4, 2);
    for (period, known) in [(until(1, 10, DEATH), false), (until(21, 22, DEATH), true)] {
        g.periods(first, &[period]);
        for at in [Some(30), None] {
            let kin = known.then_some((R::StepParent, false, true, true));
            assert_eq!(g.state(HANH, 4, at), kin, "{at:?}");
            let way = [(P::Mother, false, false, 2), (P::Spouse, false, true, 4)];
            assert_eq!(g.way(HANH, 4, at), if known { &[][..] } else { &way });
        }
    }
    // Đầu chưa rõ ở một trong hai hôn nhân.
    for open in [0, 1] {
        let g = Family::blended(Some(&birth), &[until(21, 22, DEATH)]);
        assert_eq!(
            g.state(HANH, 3, Some(30)),
            Some((R::StepParent, false, true, true))
        );
        let partner = [2, 3][open];
        let id = g.role(1, partner, Some(20 + open)).unwrap().via[0][0];
        g.sql(
            "UPDATE rel_spans SET start_mode='unknown',start_chapter_id=NULL WHERE relation_id=?",
            id,
        );
        assert_eq!(g.state(HANH, 3, Some(30)), None, "{open}");
        assert_eq!(g.way(HANH, 3, Some(30)), late_wife, "{open}");
    }
    // Còn sống thì luật của P-G78 giữ nguyên: không cần biết ai cưới trước.
    let g = Family::blended(None, &[]);
    let live = Some((R::StepParent, false, false, true));
    assert_eq!(g.state(HANH, 3, Some(30)), live);
}

// Nghiệm thu P-G83: 7. Cha nuôi mất, trong truyện và trước truyện.
#[test]
fn an_adoptive_father_stays_a_father_after_he_dies() {
    let g = Family::example();
    let id = g.edge("cha/mẹ của", 6, TU, Some("nuôi"));
    g.parent(7, 6);
    g.parent(6, 8);
    let father = Some((R::Parent, false, true, true));
    for (period, moments) in [
        (until(1, 20, DEATH), [Some(21), Some(42), None]),
        (BEFORE_DEATH, [Some(1), Some(42), None]),
    ] {
        g.periods(id, &[period]);
        for at in moments {
            assert_eq!(g.state(TU, 6, at), father, "{at:?}");
            assert!(g.role(TU, 6, at).unwrap().adopted);
            assert_eq!(g.edge_state(TU, id, at), Some((false, true, true)));
            // Đi tiếp qua người đã mất: ông bà và anh chị em nuôi.
            for (person, role) in [(7, R::Grandparent), (8, R::Sibling)] {
                assert_eq!(
                    g.state(TU, person, at),
                    Some((role, false, true, true)),
                    "{person} {at:?}"
                );
            }
        }
    }
    // Thôi nhận nuôi: như P-G05, P-G06. Không chọn Chương thì vẫn chưa xét mốc.
    g.periods(id, &[until(1, 20, None)]);
    let ended = Some((R::Parent, true, false, true));
    assert_eq!(g.state(TU, 6, Some(21)), ended);
    assert_eq!(g.state(TU, 7, Some(21)), None);
    assert_eq!(g.state(TU, 6, None), Some((R::Parent, false, false, true)));
    g.periods(id, &[(None, None)]);
    assert_eq!(g.state(TU, 6, Some(21)), ended);
    assert_eq!(g.edge_state(TU, id, Some(21)), None);
}

// Nghiệm thu P-G83: 8, 8b. Xét khoảng muộn nhất đã qua, không kể thứ tự ghi.
#[test]
fn the_latest_past_span_decides() {
    let live = Some((R::ParentSiblingSpouse, false, false, true));
    let widow = Some((R::ParentSiblingSpouse, false, true, true));
    let divorce = until(1, 20, None);
    let death = until(25, 30, DEATH);
    let cases: [(&[Period], &[Seen]); 5] = [
        // Ly hôn ở Chương 20, người kia mất sau đó: hôn nhân đã chấm dứt từ trước.
        (&[divorce], &[(20, live), (31, None)]),
        (
            &[divorce, death],
            &[(20, live), (22, None), (27, live), (31, widow)],
        ),
        // Lý do «qua đời» ở khoảng trước, chấm dứt ở khoảng sau.
        (
            &[until(1, 20, DEATH), until(25, 30, None)],
            &[(22, widow), (31, None)],
        ),
        (&[(None, None), death], &[(1, None), (31, widow)]),
        (&[BEFORE_DEATH, divorce], &[(1, live), (31, None)]),
    ];
    let (g, marriage) = Family::uncle();
    for (i, (periods, expected)) in cases.into_iter().enumerate() {
        let mut periods = periods.to_vec();
        for _ in 0..2 {
            g.periods(marriage, &periods);
            for &(at, status) in expected {
                assert_eq!(g.state(HANH, LAN, Some(at)), status, "{i} {at}");
            }
            // «Mọi lúc» cùng kết quả với Chương cuối Truyện.
            let last = g.state(HANH, LAN, Some(42));
            assert_eq!(last, expected[expected.len() - 1].1);
            assert_eq!(g.state(HANH, LAN, None), last, "{i}");
            periods.reverse();
        }
    }
}

// Nghiệm thu P-G83: Hợp đồng, vai tính được qua đường còn hiệu lực thắng.
#[test]
fn a_living_role_wins_over_one_kept_by_death() {
    // Vợ góa của chú lấy cha Hạnh: từ đó là mẹ kế.
    let (mut g, marriage) = Family::uncle();
    g.gender[6] = Some(Female);
    g.parent(6, HANH);
    g.periods(marriage, &[until(1, 20, DEATH)]);
    let again = g.spouse(HAI, LAN);
    g.periods(again, &[since(30)]);
    assert_eq!(
        g.state(HANH, LAN, Some(25)),
        Some((R::ParentSiblingSpouse, false, true, true))
    );
    let kin = g.role(HANH, LAN, Some(31)).unwrap();
    assert_eq!((kin.role, kin.ended_by_death), (R::StepParent, false));
    assert_eq!(kin.terms, [StepMother]);
    assert_eq!(kin.via, [vec![kin.via[0][0], again]]);

    // Ông nội từng nhận nuôi cháu rồi mất vẫn là ông nội (P-G06 ca 9).
    let g = Family::example();
    let id = g.edge("cha/mẹ của", LAC, HANH, Some("nuôi"));
    g.periods(id, &[until(18, 25, DEATH)]);
    assert_eq!(
        g.state(HANH, LAC, Some(30)),
        Some((R::Grandparent, false, false, true))
    );

    // Hạnh lấy anh em của người chồng đã mất: người đó vẫn là chồng, như P-G78 với chồng cũ.
    let mut g = Family::new();
    g.gender[1..3].fill(Some(Male));
    g.parent(3, 1);
    g.parent(3, 2);
    let first = g.spouse(HANH, 1);
    g.periods(first, &[until(1, 10, DEATH)]);
    let second = g.spouse(HANH, 2);
    g.periods(second, &[since(20)]);
    for at in [Some(30), None] {
        assert_eq!(g.state(HANH, 1, at), Some((R::Spouse, false, true, true)));
    }
}

// Nghiệm thu P-G83: Hợp đồng, qua đời rồi chấm dứt. Chú mất thì người vợ từng nhận nuôi người
// xem vẫn là thím, không thành «mẹ nuôi» cũ.
#[test]
fn a_role_kept_by_death_wins_over_an_ended_one() {
    let (g, marriage) = Family::uncle();
    let adoption = g.edge("cha/mẹ của", LAN, HANH, Some("nuôi"));
    let aunt = Some((R::ParentSiblingSpouse, false, false, true));
    let widow = Some((R::ParentSiblingSpouse, false, true, true));
    let mother = Some((R::Parent, false, false, true));
    let former = Some((R::Parent, true, false, true));
    for (adopted, ended, expected) in [
        // Thôi nhận nuôi trước khi chú mất, rồi sau khi chú mất.
        (
            5,
            DEATH,
            [
                (5, mother),
                (10, aunt),
                (20, aunt),
                (21, widow),
                (42, widow),
            ],
        ),
        (
            25,
            DEATH,
            [
                (5, mother),
                (20, mother),
                (25, mother),
                (26, widow),
                (42, widow),
            ],
        ),
        // Chú ly hôn: chỉ còn vai đã chấm dứt.
        (
            5,
            None,
            [
                (5, mother),
                (10, aunt),
                (20, aunt),
                (21, former),
                (42, former),
            ],
        ),
    ] {
        g.periods(adoption, &[until(1, adopted, None)]);
        g.periods(marriage, &[until(1, 20, ended)]);
        for (at, status) in expected {
            assert_eq!(g.state(HANH, LAN, Some(at)), status, "{adopted} {at}");
        }
        // Không chọn Chương thì việc thôi nhận nuôi chưa được xét (P-G05).
        assert_eq!(g.state(HANH, LAN, None), mother);
    }

    // Chồng cũ của Hạnh (6) lấy cô của Hạnh (7), rồi cô mất: vẫn là dượng.
    let g = Family::new();
    g.parent(HAI, HANH);
    g.parent(LAC, HAI);
    g.parent(LAC, 7);
    let first = g.spouse(HANH, 6);
    g.periods(first, &[until(1, 5, None)]);
    let second = g.spouse(6, 7);
    g.periods(second, &[until(10, 20, DEATH)]);
    let ex = Some((R::Spouse, true, false, true));
    for (at, status) in [
        (Some(7), ex),
        (Some(20), aunt),
        (Some(21), widow),
        (Some(42), widow),
        (None, widow),
    ] {
        assert_eq!(g.state(HANH, 6, at), status, "{at:?}");
    }
    // Hạnh lấy em trai (5) của người đó: luật «chồng cũ» của P-G78, và em trai mất cũng không đổi.
    g.parent(8, 6);
    g.parent(8, 5);
    let third = g.spouse(HANH, 5);
    g.periods(third, &[until(30, 35, DEATH)]);
    for (at, status) in [
        (Some(29), widow),
        (Some(30), ex),
        (Some(36), ex),
        (None, ex),
    ] {
        assert_eq!(g.state(HANH, 6, at), status, "{at:?}");
    }
    // Không có người cô thì cũng thế.
    g.periods(second, &[until(10, 20, None)]);
    for at in [Some(30), Some(36), None] {
        assert_eq!(g.state(HANH, 6, at), ex, "{at:?}");
    }
}

// Nghiệm thu P-G83: Bất biến 2. Nhiều vai cùng chỉ còn nhờ người đã mất: giữ vai ngay trước lúc
// người sau cùng mất, không theo thứ tự ghi.
#[test]
fn the_last_role_before_a_death_stays() {
    // Vợ góa của chú lấy cha Hạnh, rồi cha mất: vẫn là mẹ kế, không trở lại thím.
    let (mut g, marriage) = Family::uncle();
    g.gender[6] = Some(Female);
    g.parent(6, HANH);
    let birth = g.spouse(HAI, 6);
    g.periods(birth, &[until(1, 10, None)]);
    let again = g.spouse(HAI, LAN);
    let step = |dead| Some((R::StepParent, false, dead, true));
    let aunt = |dead| Some((R::ParentSiblingSpouse, false, dead, true));
    g.periods(marriage, &[until(1, 20, DEATH)]);
    g.periods(again, &[until(30, 35, DEATH)]);
    for (at, status) in [
        (Some(21), aunt(true)),
        (Some(35), step(false)),
        (Some(36), step(true)),
        (None, step(true)),
    ] {
        assert_eq!(g.state(HANH, LAN, at), status, "{at:?}");
    }
    // Hai lần cưới cha: đường cũ hơn không thành đường đi phụ của chính vai đó.
    let earlier = g.spouse(HAI, LAN);
    g.periods(earlier, &[until(12, 15, DEATH)]);
    let kin = g.role(HANH, LAN, Some(36)).unwrap();
    assert_eq!((kin.role, kin.via.len()), (R::StepParent, 1));
    assert!(kin.extra_path.is_empty());
    g.periods(earlier, &[(None, None)]);
    // Không biết chắc cưới sau mẹ ruột thì không phải mẹ kế, nên không che vai thím.
    g.periods(birth, &[]);
    assert_eq!(g.state(HANH, LAN, Some(36)), aunt(true));
    g.periods(birth, &[until(1, 10, None)]);
    // Lúc chú mất ghi theo Lịch, không xếp được: nhường lúc đã biết.
    g.sql(
        "UPDATE rel_spans SET end_mode='world',end_chapter_id=NULL,end_world_min=1
         WHERE relation_id=?",
        marriage,
    );
    assert_eq!(g.state(HANH, LAN, None), step(true));
    // Ngược lại: cha mất trước, sau đó lấy chú, rồi chú mất.
    g.periods(again, &[until(12, 20, DEATH)]);
    g.periods(marriage, &[until(30, 35, DEATH)]);
    for (at, status) in [
        (Some(21), step(true)),
        (Some(35), aunt(false)),
        (Some(36), aunt(true)),
        (None, aunt(true)),
    ] {
        assert_eq!(g.state(HANH, LAN, at), status, "{at:?}");
    }
    // Vai bị che vẫn có đường đi phụ.
    let extra = g.role(HANH, LAN, Some(36)).unwrap().extra_path;
    let extra: Vec<_> = extra.iter().map(|s| (s.role, s.ended_by_death)).collect();
    assert_eq!(extra, [(P::Father, false), (P::Spouse, true)]);
    // Hai người mất cùng Chương thì theo thứ tự của bảng vai.
    g.periods(marriage, &[until(1, 20, DEATH)]);
    assert_eq!(g.state(HANH, LAN, Some(21)), aunt(true));

    // Vợ góa của chú lấy anh ruột của Hạnh, rồi anh mất: chị dâu, không phải thím.
    let (mut g, marriage) = Family::uncle();
    g.gender[6] = Some(Male);
    g.parent(HAI, 6);
    g.periods(marriage, &[until(1, 20, DEATH)]);
    let again = g.spouse(6, LAN);
    // Khoảng chưa tới không được tính là lúc mất.
    g.periods(again, &[until(25, 30, DEATH), until(40, 41, DEATH)]);
    for (at, role, dead) in [
        (21, R::ParentSiblingSpouse, true),
        (30, R::SiblingSpouse, false),
        (31, R::SiblingSpouse, true),
        (42, R::SiblingSpouse, true),
    ] {
        let status = Some((role, false, dead, true));
        assert_eq!(g.state(HANH, LAN, Some(at)), status, "{at}");
    }
    // Chú mất sau khoảng đầu, trước khoảng chưa tới.
    g.periods(marriage, &[until(1, 33, DEATH)]);
    assert_eq!(g.state(HANH, LAN, Some(35)), aunt(true));
}

// Nghiệm thu P-G83: Hợp đồng. Cùng một vai: từ gọi chỉ lấy theo đường còn hiệu lực.
#[test]
fn terms_come_from_the_living_path() {
    // Vợ góa của chú lấy cậu của Hạnh: «mợ», không còn «thím».
    let (mut g, marriage) = Family::uncle();
    g.gender[6] = Some(Female);
    g.gender[8] = Some(Male);
    g.parent(6, HANH);
    g.parent(7, 6);
    g.parent(7, 8);
    g.periods(marriage, &[until(1, 20, DEATH)]);
    let again = g.spouse(8, LAN);
    g.periods(again, &[until(30, 35, DEATH)]);
    let terms = |at| g.role(HANH, LAN, Some(at)).unwrap().terms;
    assert_eq!(terms(25), [YoungerUnclesWife]);
    assert_eq!(terms(31), [MaternalUnclesWife]);
    assert!(!g.role(HANH, LAN, Some(31)).unwrap().ended_by_death);
    // Cậu cũng mất: vẫn «mợ», không thêm lại «thím».
    assert_eq!(terms(36), [MaternalUnclesWife]);
    assert!(g.role(HANH, LAN, Some(36)).unwrap().ended_by_death);
}

// Nghiệm thu P-G83: Hợp đồng, chắc chắn rồi chưa rõ rồi qua đời rồi chấm dứt.
#[test]
fn unclear_paths_come_before_death() {
    let (g, marriage) = Family::uncle();
    g.periods(marriage, &[until(1, 20, DEATH)]);
    let other = g.spouse(TAM, LAN);
    g.unclear(other);
    assert_eq!(
        g.state(HANH, LAN, Some(30)),
        Some((R::ParentSiblingSpouse, false, false, false))
    );
    g.periods(other, &[until(1, 5, None)]);
    assert_eq!(
        g.state(HANH, LAN, Some(30)),
        Some((R::ParentSiblingSpouse, false, true, true))
    );
    assert_eq!(
        g.state(TAM, LAN, Some(30)),
        Some((R::Spouse, false, true, true))
    );

    // Đường qua người đã mất mà có cạnh chưa rõ thì vẫn chưa chắc chắn.
    let g = Family::new();
    g.parent(1, HANH);
    let adoption = g.edge("cha/mẹ của", 2, 1, Some("nuôi"));
    g.unclear(adoption);
    g.parent(2, 3);
    let marriage = g.spouse(3, 4);
    g.periods(marriage, &[until(1, 20, DEATH)]);
    assert_eq!(
        g.state(HANH, 4, Some(30)),
        Some((R::ParentSiblingSpouse, false, true, false))
    );
}

// Nghiệm thu P-G83: Hợp đồng, đường đi chọn theo cùng thứ tự và mang dấu ở đúng chặng.
#[test]
fn paths_carry_the_mark_and_keep_the_order() {
    // Hai đường tới cụ thứ 5: qua vợ chồng thứ 1 (2 chặng), qua vợ chồng thứ 2 (3 chặng).
    let g = Family::new();
    let near = g.spouse(HANH, 1);
    g.spouse(1, 5);
    let far = g.spouse(HANH, 2);
    g.parent(3, 2);
    g.spouse(3, 5);
    let first = |near_reason, far_reason| {
        g.periods(near, &[until(1, 10, near_reason)]);
        g.periods(far, &[until(1, 10, far_reason)]);
        g.way(HANH, 5, Some(20))
    };
    let through_near =
        |ended, dead| vec![(P::Spouse, ended, dead, 1), (P::Spouse, false, false, 5)];
    assert_eq!(first(DEATH, DEATH), through_near(false, true));
    assert_eq!(first(None, None), through_near(true, false));
    let longer = first(None, DEATH);
    assert_eq!(longer.len(), 3, "qua đời thắng chấm dứt dù dài hơn");
    assert_eq!(longer[0], (P::Spouse, false, true, 2));
    g.periods(near, &[until(1, 10, DEATH)]);
    g.unclear(far);
    assert_eq!(g.way(HANH, 5, Some(20)).len(), 3, "chưa rõ thắng qua đời");

    // Anh chị em nuôi qua người cha nuôi đã mất vẫn gộp một chặng, mang dấu.
    for reverse in [false, true] {
        let g = Family::new();
        let links = [(1, HANH), (1, 2)];
        for (i, (a, b)) in links.into_iter().enumerate() {
            if (i == 0) != reverse {
                let id = g.edge("cha/mẹ của", a, b, Some("nuôi"));
                g.periods(id, &[until(1, 10, DEATH)]);
            } else {
                g.parent(a, b);
            }
        }
        g.spouse(2, 3);
        g.parent(4, 3);
        assert_eq!(
            g.way(HANH, 4, Some(20)),
            [
                (P::Sibling, false, true, 2),
                (P::Spouse, false, false, 3),
                (P::Parent, false, false, 4)
            ]
        );
    }
}

// Nghiệm thu P-G83: hình dạng màn nhận được. Cờ của chặng vắng khi không dùng tới.
#[test]
fn commands_carry_the_mark() {
    let (g, marriage) = Family::uncle();
    g.parent(7, LAN);
    g.periods(marriage, &[until(1, 20, DEATH)]);
    let (context_id, profile_id) = (ContextId(g.f.context), g.ids[HANH]);
    let chapter_id = Some(ChapterId(g.f.chapters[20]));
    let req = RelKinshipGetReq {
        context_id,
        profile_id,
        chapter_id,
    };
    let kin = rel_kinship_get(&g.f.vault, &g, &g.line, req).unwrap();
    let kin = serde_json::to_value(kin).unwrap();
    let find = |list: &serde_json::Value, person: usize| {
        let id = serde_json::json!(g.ids[person]);
        let mut list = list.as_array().unwrap().iter();
        list.find(|x| x["profile"]["profile_id"] == id)
            .unwrap()
            .clone()
    };
    let aunt = find(&kin["kin"], LAN);
    assert_eq!(aunt["ended_by_death"], true);
    assert_eq!(aunt["former"], false);
    let req = RelFamilyGetReq {
        context_id,
        profile_id,
        chapter_id,
    };
    let tree = rel_family_get(&g.f.vault, &g, &g.line, req).unwrap();
    let tree = serde_json::to_value(tree).unwrap();
    let edges = tree["edges"].as_array().unwrap();
    let edge = edges
        .iter()
        .find(|e| e["relation_id"] == serde_json::json!(marriage))
        .unwrap();
    assert_eq!(edge["ended_by_death"], true);
    assert_eq!(edge["former"], false);
    assert_eq!(edge["spans"][0]["end_reason"], "death");
    // Mẹ của thím: «cha, em, vợ (đã mất), mẹ» sau khi gộp anh em.
    let path = find(&tree["members"], 7)["path"].clone();
    let marks: Vec<_> = path
        .as_array()
        .unwrap()
        .iter()
        .map(|s| {
            (
                s["role"].as_str().unwrap(),
                s.get("ended_by_death").cloned(),
            )
        })
        .collect();
    assert_eq!(
        marks,
        [
            ("father", None),
            ("sibling", None),
            ("spouse", Some(serde_json::json!(true))),
            ("parent", None)
        ]
    );
}
