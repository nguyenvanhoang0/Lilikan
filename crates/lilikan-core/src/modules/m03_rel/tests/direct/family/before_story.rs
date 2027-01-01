//! P-G06 · Gia đình và xưng hô khi quan hệ đã kết thúc trước truyện.
use super::*;

const HANH: usize = 0;
const LAC: usize = 2;
const SON: usize = 3;
const LAN: usize = 4;
const TU: usize = 5;
const FIRST_WIFE: usize = 6;
const MOMENTS: [Option<usize>; 4] = [None, Some(1), Some(30), Some(42)];

impl Family {
    pub(super) fn put_before(&self, id: Uuid) {
        self.f
            .vault
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "INSERT INTO rel_spans(span_id,context_id,relation_id,start_mode,end_mode,
                     before_story) VALUES(?1,?2,?3,'unknown','unknown',1)",
                    params![
                        Uuid::new_v4().as_bytes(),
                        self.f.context.as_bytes(),
                        id.as_bytes()
                    ],
                )?;
                Ok(())
            })
            .unwrap();
    }
    pub(super) fn put_chapters(&self, id: Uuid, first: usize, last: Option<usize>) {
        let chapter = |n: usize| self.f.chapters[n - 1].into_bytes();
        let end_mode = if last.is_some() { "chapter" } else { "ongoing" };
        self.f
            .vault
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "INSERT INTO rel_spans(span_id,context_id,relation_id,start_mode,
                     start_chapter_id,end_mode,end_chapter_id) VALUES(?,?,?,'chapter',?,?,?)",
                    params![
                        Uuid::new_v4().as_bytes(),
                        self.f.context.as_bytes(),
                        id.as_bytes(),
                        chapter(first),
                        end_mode,
                        last.map(chapter)
                    ],
                )?;
                Ok(())
            })
            .unwrap();
    }
    pub(super) fn role(&self, e: usize, t: usize, at: Option<usize>) -> Option<Kin> {
        let found = self.read_at(e, at).unwrap();
        found.into_iter().find(|k| k.profile_id == self.ids[t])
    }
    fn tree_edge(&self, e: usize, id: Uuid, at: Option<usize>) -> Option<FamilyEdge> {
        let tree = self.tree_at(e, at);
        tree.edges.into_iter().find(|x| x.relation_id == id)
    }
}

// Nghiệm thu P-G06: 1, 2. Lan là vợ sau, người thứ 6 là vợ trước đã mất trước truyện.
#[test]
fn a_wife_before_the_story_is_former_and_not_an_aunt() {
    let mut g = Family::example();
    g.gender[FIRST_WIFE] = Some(Female);
    let id = g.spouse(SON, FIRST_WIFE);
    g.put_before(id);
    for at in MOMENTS {
        for (a, b) in [(SON, FIRST_WIFE), (FIRST_WIFE, SON)] {
            let kin = g.role(a, b, at).unwrap();
            assert_eq!(
                (kin.role, kin.former, kin.certain),
                (Role::Spouse, true, true)
            );
        }
        assert!(!g.role(SON, LAN, at).unwrap().former);
        // Không suy tiếp qua cạnh đó: chỉ Lan là thím của Hạnh.
        assert!(g.role(HANH, FIRST_WIFE, at).is_none(), "{at:?}");
        assert!(g.role(FIRST_WIFE, LAC, at).is_none(), "{at:?}");
        let aunt = g.role(HANH, LAN, at).unwrap();
        assert_eq!(aunt.role, Role::ParentSiblingSpouse);
        assert!(g.tree_edge(HANH, id, at).unwrap().former);
    }
}

// Nghiệm thu P-G06: 4, vế hai khoảng.
#[test]
fn a_marriage_resumed_in_the_story_holds_from_that_chapter() {
    let g = Family::example();
    let id = g.spouse(SON, FIRST_WIFE);
    g.put_before(id);
    g.put_chapters(id, 40, None);
    for (at, former) in [(1, true), (39, true), (40, false), (42, false)] {
        assert_eq!(g.role(SON, FIRST_WIFE, Some(at)).unwrap().former, former);
    }
    assert!(!g.role(SON, FIRST_WIFE, None).unwrap().former);
}

// Nghiệm thu P-G06: 3
#[test]
fn an_adoption_before_the_story_stays_out_of_the_tree() {
    let g = Family::example();
    let id = g.edge("cha/mẹ của", FIRST_WIFE, TU, Some("nuôi"));
    g.put_before(id);
    g.parent(7, FIRST_WIFE);
    for at in MOMENTS {
        assert_eq!(g.tree_edge(TU, id, at), None);
        let nodes = g.tree_at(TU, at).nodes;
        assert!(!nodes.iter().any(|n| n.profile_id == g.ids[FIRST_WIFE]));
        // Chỉ còn vai đã kết thúc, và không suy ra ông bà nuôi.
        let kin = g.role(TU, FIRST_WIFE, at).unwrap();
        assert_eq!((kin.role, kin.former), (Role::Parent, true));
        assert!(g.role(TU, 7, at).is_none());
    }
    let listed = list_relations(&g.f.vault, g.f.context, g.ids[TU]).unwrap();
    assert!(listed.iter().any(|(_, r)| r.id == id));
    // Người chỉ có việc nhận nuôi đó thì đứng riêng, cây rỗng.
    let alone = g.edge("cha/mẹ của", 8, 9, Some("nuôi"));
    g.put_before(alone);
    assert!(g.tree_at(9, Some(5)).nodes.is_empty());
}

// Nghiệm thu P-G06: 3, ca kề: cha mẹ ruột là ruột ở mọi mốc (P-G05).
#[test]
fn birth_parents_before_the_story_are_still_parents() {
    let g = Family::example();
    let id = g.role(TU, SON, None).unwrap().via[0][0];
    g.put_before(id);
    for at in MOMENTS {
        assert!(!g.role(TU, SON, at).unwrap().former);
        assert!(g.tree_edge(TU, id, at).is_some());
    }
}

// Nghiệm thu P-G06: 9
#[test]
fn an_ended_role_gives_way_to_a_current_one() {
    let g = Family::example();
    let id = g.edge("cha/mẹ của", LAC, HANH, Some("nuôi"));
    g.put_chapters(id, 18, Some(25));
    for (at, role) in [
        (5, Role::Grandparent),
        (20, Role::Parent),
        (30, Role::Grandparent),
    ] {
        let kin = g.role(HANH, LAC, Some(at)).unwrap();
        assert_eq!((kin.role, kin.former), (role, false), "{at}");
    }
    let kin = g.role(HANH, LAC, Some(30)).unwrap();
    assert_eq!(kin.terms, [PaternalGrandfather]);
    assert!(!kin.adopted);
}
