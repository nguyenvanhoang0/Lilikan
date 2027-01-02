//! P-G78 · Vai mẹ kế, anh chị em của vợ chồng, và đường đi tới người không có từ.
use super::*;
use crate::{
    common::id::ContextId,
    modules::m03_rel::{
        PathRole, PathStep,
        commands::{RelFamilyGetReq, RelKinshipGetReq, rel_family_get, rel_kinship_get},
    },
};
use PathRole as P;

const HANH: usize = 0;
const HAI: usize = 1;
const MAI: usize = 2;
const LAN: usize = 3;

/// Một chặng rút gọn: vai, đã kết thúc, người ở cuối chặng.
type Hop = (PathRole, bool, usize);

impl Family {
    /// Hạnh có cha Hải, mẹ Mai; Hải và Lan là vợ chồng. Trả ID hôn nhân của Hải và Lan.
    fn remarried() -> (Self, Uuid) {
        let mut g = Self::new();
        g.gender[HAI] = Some(Male);
        g.gender[MAI] = Some(Female);
        g.gender[LAN] = Some(Female);
        g.parent(HAI, HANH);
        g.parent(MAI, HANH);
        let marriage = g.spouse(HAI, LAN);
        (g, marriage)
    }
    fn married_from(&self, id: Uuid, first: usize, last: Option<usize>) {
        self.f
            .vault
            .write(DbFile::Workspace, |tx| {
                tx.execute("DELETE FROM rel_spans WHERE relation_id=?", [id.as_bytes()])?;
                Ok(())
            })
            .unwrap();
        self.put_chapters(id, first, last);
    }
    fn hops(&self, path: &[PathStep]) -> Vec<Hop> {
        path.iter()
            .map(|s| {
                let person = self.index(s.profile_id);
                assert_eq!(s.gender, self.gender[person], "giới tính đi theo hồ sơ");
                (s.role, s.ended, person)
            })
            .collect()
    }
    /// Đường đi trong cây. `None` khi người đó không có trong cây.
    fn path(&self, e: usize, t: usize, at: Option<usize>) -> Option<Vec<Hop>> {
        let nodes = self.tree_at(e, at).nodes;
        let node = nodes.iter().find(|n| n.profile_id == self.ids[t])?;
        Some(self.hops(&node.path))
    }
    fn no_role(&self, e: usize, t: usize, at: Option<usize>) {
        assert!(self.role(e, t, at).is_none());
    }
}

// Nghiệm thu P-G78: 1, 5
#[test]
fn a_stepmother_from_the_wedding_to_the_divorce() {
    let (mut g, marriage) = Family::remarried();
    g.married_from(marriage, 30, None);
    g.no_role(HANH, LAN, Some(29));
    assert_eq!(g.path(HANH, LAN, Some(29)), None);
    for at in [Some(30), Some(31), None] {
        let kin = g.role(HANH, LAN, at).unwrap();
        assert_eq!((kin.role, kin.former), (Role::StepParent, false));
        assert_eq!(kin.terms, [StepMother]);
        assert!(kin.certain && !kin.adopted);
        assert_eq!(kin.extra_path, []);
        assert_eq!(g.path(HANH, LAN, at), Some(vec![]));
    }
    // Thiếu giới tính thì hai từ.
    for unknown in [None, Some(Other)] {
        g.gender[LAN] = unknown;
        let kin = g.role(HANH, LAN, Some(31)).unwrap();
        assert_eq!(kin.terms, [StepFather, StepMother]);
    }
    g.gender[LAN] = Some(Female);

    // Ly hôn ở Chương 40.
    g.married_from(marriage, 30, Some(40));
    assert_eq!(g.role(HANH, LAN, Some(40)).unwrap().terms, [StepMother]);
    for at in [Some(41), None] {
        g.no_role(HANH, LAN, at);
        let path = vec![(P::Father, false, HAI), (P::Spouse, true, LAN)];
        assert_eq!(g.path(HANH, LAN, at), Some(path));
    }
}

// Nghiệm thu P-G78: 1, vế cha dượng.
#[test]
fn a_stepfather_through_the_mother() {
    let (mut g, _) = Family::remarried();
    g.gender[4] = Some(Male);
    g.spouse(4, MAI);
    assert_eq!(g.role(HANH, 4, None).unwrap().terms, [StepFather]);
    // Nhìn ngược lại thì không có từ: con riêng của vợ.
    g.no_role(4, HANH, None);
    let path = vec![(P::Spouse, false, MAI), (P::Child, false, HANH)];
    assert_eq!(g.path(4, HANH, None), Some(path));
}

// Nghiệm thu P-G78: 1b, kèm các cách «chưa ghi mẹ ruột» kề bên.
#[test]
fn no_stepmother_while_the_birth_mother_is_missing() {
    let wife = vec![(P::Father, false, HAI), (P::Spouse, false, LAN)];
    let base = || {
        let mut g = Family::new();
        g.gender[HAI] = Some(Male);
        g.gender[LAN] = Some(Female);
        g.parent(HAI, HANH);
        g.spouse(HAI, LAN);
        g
    };
    let g = base();
    g.no_role(HANH, LAN, None);
    assert_eq!(g.path(HANH, LAN, None), Some(wife.clone()));
    // Mẹ nuôi không phải mẹ ruột.
    g.edge("cha/mẹ của", MAI, HANH, Some("nuôi"));
    g.no_role(HANH, LAN, None);
    // Ghi mẹ ruột rồi thì là mẹ kế.
    g.parent(4, HANH);
    assert_eq!(g.role(HANH, LAN, None).unwrap().terms, [StepMother]);

    // Người kia cũng ghi là nam thì vẫn chưa biết ai là mẹ.
    let mut g = base();
    g.parent(MAI, HANH);
    g.gender[MAI] = Some(Male);
    g.no_role(HANH, LAN, None);
    assert_eq!(g.path(HANH, LAN, None), Some(wife.clone()));

    // Vợ của cha nuôi: rất có thể là mẹ nuôi ghi thiếu.
    let mut g = base();
    g.gender[5] = Some(Male);
    g.parent(4, HANH);
    g.edge("cha/mẹ của", 5, HANH, Some("nuôi"));
    g.spouse(5, 6);
    g.no_role(HANH, 6, None);

    // Chính mẹ ruột không thành mẹ kế, cũng không có đường đi phụ.
    let g = base();
    g.parent(LAN, HANH);
    let kin = g.role(HANH, LAN, None).unwrap();
    assert_eq!((kin.role, kin.extra_path), (Role::Parent, vec![]));
}

// Nghiệm thu P-G78: 2
#[test]
fn an_aunt_who_marries_the_father_stays_an_aunt() {
    let (mut g, marriage) = Family::remarried();
    g.parent(4, MAI);
    g.parent(4, LAN);
    g.age[MAI] = Some(40);
    g.age[LAN] = Some(35);
    g.married_from(marriage, 30, Some(40));
    for (at, extra) in [(29, false), (31, true), (41, false)] {
        let kin = g.role(HANH, LAN, Some(at)).unwrap();
        assert_eq!(kin.role, Role::ParentSibling);
        assert_eq!(kin.terms, [MaternalAuntYounger]);
        assert_eq!(kin.via.len(), 1, "đường phụ không lẫn vào đường của vai");
        let wife = vec![(P::Father, false, HAI), (P::Spouse, false, LAN)];
        let expected = if extra { wife } else { vec![] };
        assert_eq!(g.hops(&kin.extra_path), expected, "{at}");
        assert_eq!(g.path(HANH, LAN, Some(at)), Some(vec![]));
    }
    // Mẹ kế nhận nuôi Hạnh: vai cha mẹ che vai mẹ kế.
    let (g, _) = Family::remarried();
    g.edge("cha/mẹ của", LAN, HANH, Some("nuôi"));
    let kin = g.role(HANH, LAN, None).unwrap();
    assert_eq!((kin.role, kin.adopted), (Role::Parent, true));
    assert_eq!(kin.extra_path.len(), 2);
}

// Nghiệm thu P-G78: bất biến 1. Vai cũ thắng cả khi vai cũ đã kết thúc.
#[test]
fn an_ended_old_role_still_beats_a_new_one() {
    // Hạnh ly hôn Hải rồi lấy em trai của Hải: Hải vẫn là chồng cũ, không thành anh chồng.
    let mut g = Family::new();
    g.gender[1..3].fill(Some(Male));
    g.parent(3, 1);
    g.parent(3, 2);
    let first = g.spouse(HANH, 1);
    g.married_from(first, 1, Some(10));
    let second = g.spouse(HANH, 2);
    g.married_from(second, 20, None);
    for at in [Some(30), None] {
        let kin = g.role(HANH, 1, at).unwrap();
        assert_eq!((kin.role, kin.former), (Role::Spouse, true));
        assert_eq!(kin.terms, [Husband]);
    }
}

// Nghiệm thu P-G78: 3
#[test]
fn siblings_of_the_spouse() {
    for (spouse, older_male, older_female, younger) in [
        (
            Male,
            HusbandsOlderBrother,
            HusbandsOlderSister,
            HusbandsYoungerSibling,
        ),
        (
            Female,
            WifesOlderBrother,
            WifesOlderSister,
            WifesYoungerSibling,
        ),
    ] {
        let mut g = Family::new();
        g.gender[1] = Some(spouse);
        g.spouse(HANH, 1);
        g.parent(2, 1);
        g.parent(2, 3);
        // So với người vợ, người chồng ở giữa, không so với Hạnh.
        g.age[HANH] = Some(50);
        g.age[1] = Some(30);
        for (gender, older) in [(Male, older_male), (Female, older_female)] {
            g.gender[3] = Some(gender);
            g.age[3] = Some(40);
            g.terms(3, &[older]);
            g.age[3] = Some(20);
            g.terms(3, &[younger]);
            // Chưa biết ai lớn hơn thì hai từ.
            g.age[3] = None;
            g.terms(3, &[older, younger]);
        }
        g.gender[3] = None;
        g.terms(3, &[older_male, older_female, younger]);
        let kin = g.get(HANH, 3);
        assert_eq!(kin.role, Role::SpouseSibling);
        assert_eq!(g.path(HANH, 3, None), Some(vec![]));
    }
    // Chưa biết người ở giữa là vợ hay chồng.
    let mut g = Family::new();
    g.spouse(HANH, 1);
    g.parent(2, 1);
    g.parent(2, 3);
    g.age[1] = Some(30);
    g.age[3] = Some(20);
    g.terms(3, &[HusbandsYoungerSibling, WifesYoungerSibling]);
}

// Nghiệm thu P-G78: 3, kề bên: hết hôn nhân thì hết vai, còn đường đi.
#[test]
fn siblings_of_a_former_spouse() {
    let g = Family::new();
    let marriage = g.spouse(HANH, 1);
    g.parent(2, 1);
    g.parent(2, 3);
    g.married_from(marriage, 1, Some(10));
    assert_eq!(g.role(HANH, 3, Some(10)).unwrap().role, Role::SpouseSibling);
    g.no_role(HANH, 3, Some(11));
    let path = vec![(P::Spouse, true, 1), (P::Sibling, false, 3)];
    assert_eq!(g.path(HANH, 3, Some(11)), Some(path));
}

// Nghiệm thu P-G78: 4
#[test]
fn people_without_a_word_get_a_path() {
    // Vợ của em chồng.
    let mut g = Family::new();
    g.gender[1] = Some(Male);
    g.gender[4] = Some(Female);
    g.spouse(HANH, 1);
    g.parent(2, 1);
    g.parent(2, 3);
    g.spouse(3, 4);
    g.no_role(HANH, 4, None);
    let path = vec![
        (P::Spouse, false, 1),
        (P::Sibling, false, 3),
        (P::Spouse, false, 4),
    ];
    assert_eq!(g.path(HANH, 4, None), Some(path));
    assert_eq!(g.path(HANH, HANH, None), Some(vec![]), "chính người xem");

    // Cụ: nội, ngoại và người chưa ghi giới tính.
    let mut g = Family::new();
    g.gender[1] = Some(Male);
    g.gender[2] = Some(Female);
    g.parent(1, 0);
    g.parent(2, 1);
    g.parent(3, 2);
    let path = vec![
        (P::Father, false, 1),
        (P::Mother, false, 2),
        (P::Parent, false, 3),
    ];
    assert_eq!(g.path(HANH, 3, None), Some(path));

    // Con riêng của mẹ kế, trước và sau khi ly hôn.
    let (g, marriage) = Family::remarried();
    g.parent(LAN, 4);
    for (at, ended) in [(35, false), (41, true)] {
        g.married_from(marriage, 30, Some(40));
        let path = vec![
            (P::Father, false, HAI),
            (P::Spouse, ended, LAN),
            (P::Child, false, 4),
        ];
        assert_eq!(g.path(HANH, 4, Some(at)), Some(path), "{at}");
    }
}

// Nghiệm thu P-G78: 4, trần bốn chặng tính sau khi gộp anh chị em.
#[test]
fn four_hops_count_after_merging_siblings() {
    // Mỗi chặng anh chị em là hai quan hệ: bốn chặng ở đây là sáu quan hệ.
    let g = Family::new();
    g.spouse(0, 1);
    g.parent(2, 1);
    g.parent(2, 3);
    g.spouse(3, 4);
    g.parent(5, 4);
    g.parent(5, 6);
    g.spouse(6, 7);
    let path = vec![
        (P::Spouse, false, 1),
        (P::Sibling, false, 3),
        (P::Spouse, false, 4),
        (P::Sibling, false, 6),
    ];
    assert_eq!(g.path(HANH, 6, None), Some(path));
    // Năm chặng thì trống, người vẫn ở trong cây.
    assert_eq!(g.path(HANH, 7, None), Some(vec![]));
}

// Nghiệm thu P-G78: Hợp đồng, chỉ gộp anh chị em khi hai chặng cùng đã hay cùng chưa kết thúc.
#[test]
fn siblings_merge_only_when_both_steps_agree() {
    // Người thứ 1 từng nhận nuôi Hạnh; người thứ 2 là con ruột, người thứ 3 cũng từng được nuôi.
    let g = Family::new();
    for child in [HANH, 3] {
        let id = g.edge("cha/mẹ của", 1, child, Some("nuôi"));
        g.put_chapters(id, 1, Some(10));
    }
    g.parent(1, 2);
    let at = Some(20);
    let path = vec![(P::Parent, true, 1), (P::Child, false, 2)];
    assert_eq!(g.path(HANH, 2, at), Some(path));
    assert_eq!(g.path(HANH, 3, at), Some(vec![(P::Sibling, true, 3)]));
    let path = vec![(P::Parent, false, 1), (P::Child, true, 3)];
    assert_eq!(g.path(2, 3, at), Some(path));
}

// Nghiệm thu P-G78: 6, hai đường cùng độ dài thì theo mã quan hệ, không theo thứ tự ghi.
#[test]
fn equal_paths_pick_the_lowest_relation_ids() {
    for (left, right, through) in [(1, 9, 1), (9, 1, 2)] {
        for reverse in [false, true] {
            // Cụ thứ 5 tới được qua cha (1, 3) và qua mẹ (2, 4).
            let g = Family::new();
            let mut edges = [
                (left, 1, 0),
                (right, 2, 0),
                (20, 3, 1),
                (21, 4, 2),
                (30, 5, 3),
                (31, 5, 4),
            ];
            if reverse {
                edges.reverse();
            }
            for (id, a, b) in edges {
                g.insert_edge(Uuid::from_u128(id), "cha/mẹ của", a, b, None);
            }
            let path = g.path(HANH, 5, None).unwrap();
            assert_eq!(path.len(), 3);
            assert_eq!(path[0].2, through);
            assert_eq!(g.path(HANH, 5, None).unwrap(), path);
        }
    }
}

// Nghiệm thu P-G78: 6, chắc chắn trước, chưa rõ sau, đã kết thúc sau cùng; rồi mới tới số chặng.
#[test]
fn stronger_paths_win_over_shorter_ones() {
    // Ba đường từ Hạnh tới người thứ 8: qua chồng (2 chặng), qua cha (3), qua mẹ (4).
    let g = Family::new();
    let marriage = g.spouse(HANH, 1);
    let second = g.spouse(1, 8);
    g.parent(2, 0);
    g.parent(3, 2);
    let middle = g.spouse(3, 8);
    g.parent(4, 0);
    g.parent(5, 4);
    g.parent(6, 5);
    let long = g.spouse(6, 8);
    let first = |at| g.path(HANH, 8, Some(at)).unwrap();
    assert_eq!(first(20).len(), 2);
    // Chồng cũ: đường qua cha còn hiệu lực thì thắng dù dài hơn.
    g.married_from(marriage, 1, Some(10));
    assert_eq!(first(20)[0].2, 2);
    // Đường qua cha chưa rõ: đường qua mẹ chắc chắn thắng.
    g.f.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO rel_spans(span_id,context_id,relation_id,start_mode,end_mode)
                 VALUES(?1,?2,?3,'unknown','unknown')",
                params![
                    Uuid::new_v4().as_bytes(),
                    g.f.context.as_bytes(),
                    middle.as_bytes()
                ],
            )?;
            Ok(())
        })
        .unwrap();
    assert_eq!(first(20)[0].2, 4);
    // Mất đường qua mẹ: chưa rõ vẫn thắng đã kết thúc. Chặng chưa rõ không mang dấu kết thúc.
    g.archive_edges(&[long]);
    assert_eq!(
        first(20),
        [
            (P::Parent, false, 2),
            (P::Parent, false, 3),
            (P::Spouse, false, 8)
        ]
    );
    g.archive_edges(&[middle]);
    assert_eq!(first(20), [(P::Spouse, true, 1), (P::Spouse, false, 8)]);
    g.archive_edges(&[second]);
    assert_eq!(g.path(HANH, 8, Some(20)), None);
}

// Nghiệm thu P-G78: 7
#[test]
fn archived_people_break_the_path() {
    let (mut g, _) = Family::remarried();
    g.parent(LAN, 4);
    assert_eq!(g.path(HANH, 4, None).unwrap().len(), 3);
    g.archived = Some(g.ids[LAN]);
    assert_eq!(g.path(HANH, 4, None), None);
    // Mẹ ruột ở Lưu trữ thì như chưa ghi.
    g.archived = Some(g.ids[MAI]);
    g.no_role(HANH, LAN, None);
    assert_eq!(g.path(HANH, LAN, None).unwrap().len(), 2);
}

// Nghiệm thu P-G78: Hợp đồng, việc nhận nuôi trước truyện không có trong cây nên không làm đường đi.
#[test]
fn an_adoption_before_the_story_is_never_a_path() {
    let g = Family::new();
    let adoption = g.edge("cha/mẹ của", 1, HANH, Some("nuôi"));
    g.put_before(adoption);
    g.spouse(1, 2);
    g.parent(3, HANH);
    g.parent(3, 4);
    g.spouse(4, 5);
    g.spouse(5, 2);
    let path = g.path(HANH, 2, Some(5)).unwrap();
    assert_eq!(path.len(), 3);
    assert_eq!(path[0], (P::Sibling, false, 4));

    // Đường thật dài quá bốn chặng nên trống: việc nhận nuôi cũ không được thế chỗ, dù chỉ hai chặng.
    let g = Family::new();
    let adoption = g.edge("cha/mẹ của", 1, HANH, Some("nuôi"));
    g.put_before(adoption);
    g.spouse(1, 2);
    for (a, b) in [(HANH, 3), (3, 4), (4, 5), (5, 6), (6, 2)] {
        g.spouse(a, b);
    }
    for at in [Some(5), None] {
        assert_eq!(g.path(HANH, 2, at), Some(vec![]));
    }
}

// Nghiệm thu P-G83: ca còn hở của P-G78. Hai đường mẹ kế cùng bị che thì giữ đường chắc chắn.
#[test]
fn the_certain_hidden_stepmother_path_is_kept() {
    // Đường bằng nhau thì theo mã quan hệ từ chặng đầu, nên thử cả hai thứ tự mã.
    for (father, mother) in [(1, 2), (2, 1)] {
        // Lan nhận nuôi Hạnh nên vai mẹ kế bị che; Lan nối với cả Hải (chưa rõ) và Mai.
        let mut g = Family::new();
        g.gender[HAI] = Some(Male);
        g.gender[MAI] = Some(Female);
        g.gender[LAN] = Some(Female);
        g.edge("cha/mẹ của", LAN, HANH, Some("nuôi"));
        g.insert_edge(Uuid::from_u128(father), "cha/mẹ của", HAI, HANH, None);
        g.insert_edge(Uuid::from_u128(mother), "cha/mẹ của", MAI, HANH, None);
        let unclear = g.spouse(HAI, LAN);
        g.spouse(MAI, LAN);
        g.f.vault
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "INSERT INTO rel_spans(span_id,context_id,relation_id,start_mode,end_mode)
                     VALUES(?1,?2,?3,'unknown','unknown')",
                    params![
                        Uuid::new_v4().as_bytes(),
                        g.f.context.as_bytes(),
                        unclear.as_bytes()
                    ],
                )?;
                Ok(())
            })
            .unwrap();
        let kin = g.role(HANH, LAN, Some(5)).unwrap();
        assert_eq!(kin.role, Role::Parent);
        assert_eq!(
            g.hops(&kin.extra_path),
            [(P::Mother, false, MAI), (P::Spouse, false, LAN)]
        );
    }
}

// Nghiệm thu P-G78: 3, 1 với danh sách điều còn thiếu của P-E36.
#[test]
fn gaps_cover_the_new_roles() {
    let (mut g, _) = Family::remarried();
    g.gender[LAN] = None;
    g.spouse(HANH, 4);
    g.parent(5, 4);
    g.parent(5, 6);
    g.gender[5] = Some(Male);
    let gaps =
        g.f.vault
            .read_transaction(DbFile::Workspace, |tx| {
                kinship_gaps(tx, &g, &g.line, g.f.context, g.ids[HANH], None)
            })
            .unwrap();
    let sorted = |people: &[usize]| {
        let mut ids: Vec<_> = people.iter().map(|&i| g.ids[i]).collect();
        ids.sort();
        ids
    };
    assert_eq!(gaps.gender, sorted(&[LAN, 4, 6]));
    assert_eq!(gaps.seniority, sorted(&[6]));
}

// Nghiệm thu P-G78: 2, 4, 5 qua hai lệnh: hình dạng màn nhận được.
#[test]
fn commands_carry_both_paths() {
    let (g, marriage) = Family::remarried();
    g.parent(4, MAI);
    g.parent(4, LAN);
    g.parent(LAN, 5);
    g.married_from(marriage, 30, Some(40));
    let (context_id, profile_id) = (ContextId(g.f.context), g.ids[HANH]);
    let chapter_id = |n: usize| Some(ChapterId(g.f.chapters[n - 1]));
    let kin = rel_kinship_get(
        &g.f.vault,
        &g,
        &g.line,
        RelKinshipGetReq {
            context_id,
            profile_id,
            chapter_id: chapter_id(31),
        },
    )
    .unwrap();
    let kin = serde_json::to_value(kin).unwrap();
    let find = |list: &serde_json::Value, person: usize| {
        let id = serde_json::json!(g.ids[person]);
        let mut list = list.as_array().unwrap().iter();
        list.find(|x| x["profile"]["profile_id"] == id)
            .unwrap()
            .clone()
    };
    let step = |role: &str, ended: bool, gender: Option<&str>, person: usize| serde_json::json!({"role":role,"ended":ended,"gender":gender,"profile_id":g.ids[person]});
    let father = || step("father", false, Some("male"), HAI);
    let aunt = find(&kin["kin"], LAN);
    assert_eq!(aunt["role"], "parent_sibling");
    assert_eq!(
        aunt["extra_path"],
        serde_json::json!([father(), step("spouse", false, Some("female"), LAN)])
    );
    assert_eq!(find(&kin["kin"], HAI)["extra_path"], serde_json::json!([]));

    // Con của dì là em họ nên không có đường đi; cháu của dì thì có.
    g.parent(5, 6);
    g.parent(6, 7);
    let tree = rel_family_get(
        &g.f.vault,
        &g,
        &g.line,
        RelFamilyGetReq {
            context_id,
            profile_id,
            chapter_id: chapter_id(41),
        },
    )
    .unwrap();
    let tree = serde_json::to_value(tree).unwrap();
    assert_eq!(find(&tree["members"], 5)["path"], serde_json::json!([]));
    assert_eq!(
        find(&tree["members"], 6)["path"],
        serde_json::json!([
            step("mother", false, Some("female"), MAI),
            step("sibling", false, Some("female"), LAN),
            step("child", false, None, 5),
            step("child", false, None, 6)
        ])
    );
    assert_eq!(find(&tree["members"], 7)["path"], serde_json::json!([]));
}
