use super::{
    ranks::{Line, flag},
    *,
};
use crate::common::id::ChapterId;
use Gender::*;
use Term::*;
struct Family {
    f: Fixture,
    ids: [Uuid; 12],
    gender: [Option<Gender>; 12],
    age: [Option<i32>; 12],
    archived: Option<Uuid>,
    off: bool,
    line: Line,
}
/// Hồ sơ kèm đời, và ID quan hệ: phần của cây mà P-M71 kiểm.
#[derive(Debug, PartialEq)]
struct Shape {
    nodes: Vec<(Uuid, i32)>,
    edges: Vec<Uuid>,
}
impl Family {
    fn new() -> Self {
        let f = Fixture::new();
        f.seed();
        let ids = std::array::from_fn(|_| Uuid::new_v4());
        f.vault
            .write(DbFile::Workspace, |tx| {
                for id in ids {
                    create_object(tx, id, "wiki_profile", Some(f.scope), 1)?;
                }
                Ok(())
            })
            .unwrap();
        Self {
            f,
            ids,
            gender: [None; 12],
            age: [None; 12],
            archived: None,
            off: false,
            line: Line(Uuid::nil(), [Uuid::nil(); 2]),
        }
    }
    fn edge(&self, name: &str, a: usize, b: usize, variant: Option<&str>) -> Uuid {
        let id = Uuid::new_v4();
        self.insert_edge(id, name, a, b, variant);
        id
    }
    fn insert_edge(&self, id: Uuid, name: &str, a: usize, b: usize, variant: Option<&str>) {
        let ty = self.f.ty(name);
        self.f.vault.write(DbFile::Workspace,|tx|{
 create_object(tx,id,"rel_relation",Some(self.f.scope),1)?;
 tx.execute("INSERT INTO rel_relations(context_id,relation_id,type_id,source_id,source_kind,target_id,target_kind,variant,created_utc_ms) VALUES(?,?,?,?,'wiki_profile',?,'wiki_profile',?,1)",params![self.f.context.as_bytes(),id.as_bytes(),ty.as_bytes(),self.ids[a].as_bytes(),self.ids[b].as_bytes(),variant])?;
 Ok(())}).unwrap();
    }
    fn archive_edges(&self, ids: &[Uuid]) {
        self.f
            .vault
            .write(DbFile::Workspace, |tx| {
                for id in ids {
                    tx.execute(
                        "INSERT INTO archive_ops(op_id,op_kind,root_object_id,requested_utc_ms)
                    VALUES(?1,'archive',?1,1)",
                        [id.as_bytes()],
                    )?;
                    tx.execute(
                        "UPDATE objects SET lifecycle='archived',archive_op_id=object_id
                    WHERE object_id=?",
                        [id.as_bytes()],
                    )?;
                }
                Ok(())
            })
            .unwrap();
    }
    fn parent(&self, a: usize, b: usize) -> Uuid {
        self.edge("cha/mẹ của", a, b, None)
    }
    fn spouse(&self, a: usize, b: usize) -> Uuid {
        self.edge("vợ chồng", a, b, None)
    }
    fn example() -> Self {
        // Hạnh, Hải, Lạc, Sơn, Lan, Tú.
        let mut g = Self::new();
        g.gender[1..4].fill(Some(Male));
        g.gender[4] = Some(Female);
        g.parent(1, 0);
        g.parent(2, 1);
        g.parent(2, 3);
        g.spouse(3, 4);
        g.parent(3, 5);
        g
    }
    fn index(&self, id: Uuid) -> usize {
        self.ids.iter().position(|&p| p == id).unwrap()
    }
    fn read(&self, e: usize) -> Result<Vec<Kin>, AppError> {
        self.read_at(e, None)
    }
    /// `at` là số Chương, đếm từ 1.
    fn read_at(&self, e: usize, at: Option<usize>) -> Result<Vec<Kin>, AppError> {
        let at = at.map(|n| ChapterId(self.f.chapters[n - 1]));
        self.f.vault.write(DbFile::Workspace, |tx| {
            let older = |a, b| Some(self.age[self.index(a)]?.cmp(&self.age[self.index(b)]?));
            kinship(tx, self, &self.line, self.f.context, self.ids[e], at, older)
        })
    }
    fn tree(&self, e: usize) -> Shape {
        let tree = self.tree_at(e, None);
        Shape {
            nodes: tree
                .nodes
                .iter()
                .map(|n| (n.profile_id, n.generation))
                .collect(),
            edges: tree.edges.iter().map(|e| e.relation_id).collect(),
        }
    }
    fn tree_at(&self, e: usize, at: Option<usize>) -> FamilyTree {
        let at = at.map(|n| ChapterId(self.f.chapters[n - 1]));
        self.f
            .vault
            .write(DbFile::Workspace, |tx| {
                family_tree(tx, self, &self.line, self.f.context, self.ids[e], at)
            })
            .unwrap()
    }
    fn get(&self, e: usize, t: usize) -> Kin {
        self.read(e)
            .unwrap()
            .into_iter()
            .find(|k| k.profile_id == self.ids[t])
            .unwrap()
    }
    fn terms(&self, t: usize, terms: &[Term]) {
        assert_eq!(self.get(0, t).terms, terms)
    }
}
#[test]
fn unknown_rank() {
    // Nghiệm thu P-M71 ca 1.
    let g = Family::example();
    g.terms(2, &[PaternalGrandfather]);
    g.terms(3, &[SeniorAuntOrUncle, PaternalUncleYounger]);
    g.terms(4, &[SeniorAuntOrUncle, YoungerUnclesWife]);
    g.terms(5, &[OlderMaleCousin, OlderFemaleCousin, YoungerCousin]);
    assert_eq!(g.get(0, 5).via[0].len(), 4);
}
#[test]
fn younger_parent() {
    // Nghiệm thu P-M71 ca 2.
    let mut g = Family::example();
    g.age[1] = Some(40);
    g.age[3] = Some(38);
    g.terms(3, &[PaternalUncleYounger]);
    g.terms(4, &[YoungerUnclesWife]);
    g.terms(5, &[YoungerCousin]);
}
fn table(unknown: bool) {
    use Role::*;
    // Mỗi dòng là đường đi từ người xem, giới tính người ở giữa và thứ bậc.
    let mut g = Family::new();
    for (path, middle, older, role, male, female) in [
        ("u", Male, true, Parent, Father, Mother),
        ("d", Male, true, Child, Son, Daughter),
        ("s", Male, true, Spouse, Husband, Wife),
        ("ud", Male, true, Sibling, OlderBrother, OlderSister),
        ("ud", Male, false, Sibling, YoungerBrother, YoungerSister),
        (
            "uu",
            Male,
            true,
            Grandparent,
            PaternalGrandfather,
            PaternalGrandmother,
        ),
        (
            "uu",
            Female,
            true,
            Grandparent,
            MaternalGrandfather,
            MaternalGrandmother,
        ),
        ("dd", Male, true, Grandchild, SonsChild, SonsChild),
        (
            "dd",
            Female,
            true,
            Grandchild,
            DaughtersChild,
            DaughtersChild,
        ),
        (
            "uud",
            Male,
            true,
            ParentSibling,
            SeniorAuntOrUncle,
            SeniorAuntOrUncle,
        ),
        (
            "uud",
            Male,
            false,
            ParentSibling,
            PaternalUncleYounger,
            PaternalAuntYounger,
        ),
        (
            "uud",
            Female,
            true,
            ParentSibling,
            MaternalUncle,
            SeniorAuntOrUncle,
        ),
        (
            "uud",
            Female,
            false,
            ParentSibling,
            MaternalUncle,
            MaternalAuntYounger,
        ),
        (
            "uudd",
            Male,
            true,
            Cousin,
            OlderMaleCousin,
            OlderFemaleCousin,
        ),
        ("uudd", Male, false, Cousin, YoungerCousin, YoungerCousin),
        (
            "udd",
            Male,
            true,
            SiblingChild,
            NieceOrNephew,
            NieceOrNephew,
        ),
        (
            "su",
            Male,
            true,
            SpouseParent,
            HusbandsFather,
            HusbandsMother,
        ),
        ("su", Female, true, SpouseParent, WifesFather, WifesMother),
        ("ds", Male, true, ChildSpouse, SonInLaw, DaughterInLaw),
        (
            "uds",
            Male,
            true,
            SiblingSpouse,
            OlderBrothersWife,
            OlderBrothersWife,
        ),
        (
            "uds",
            Female,
            true,
            SiblingSpouse,
            OlderSistersHusband,
            OlderSistersHusband,
        ),
        (
            "uds",
            Male,
            false,
            SiblingSpouse,
            YoungerBrothersWife,
            YoungerBrothersWife,
        ),
        (
            "uds",
            Female,
            false,
            SiblingSpouse,
            YoungerSistersHusband,
            YoungerSistersHusband,
        ),
        (
            "uuds",
            Male,
            true,
            ParentSiblingSpouse,
            SeniorAuntOrUncle,
            SeniorAuntOrUncle,
        ),
        (
            "uuds",
            Male,
            false,
            ParentSiblingSpouse,
            YoungerUnclesWife,
            YoungerUnclesWife,
        ),
        (
            "uuds",
            Female,
            false,
            ParentSiblingSpouse,
            MaternalUnclesWife,
            MaternalUnclesWife,
        ),
    ] {
        let n = path.len();
        let via: Vec<_> = path
            .chars()
            .enumerate()
            .map(|(i, c)| match c {
                'u' => g.parent(i + 1, i),
                'd' => g.parent(i, i + 1),
                _ => g.spouse(i, i + 1),
            })
            .collect();
        g.gender.fill(Some(Male));
        g.gender[if path == "uds" { 2 } else { 1 }] = Some(middle);
        g.age = std::array::from_fn(|i| Some(if older { i as i32 } else { -(i as i32) }));
        for (gender, want) in if unknown {
            let mut w = if role == ChildSpouse {
                vec![female, male]
            } else {
                vec![male, female]
            };
            w.dedup();
            [(None, w.clone()), (Some(Other), w)]
        } else {
            [(Some(Male), vec![male]), (Some(Female), vec![female])]
        } {
            g.gender[n] = gender;
            let k = g.get(0, n);
            assert_eq!(k.role, role);
            assert_eq!(k.terms, want, "{path}");
            assert_eq!(k.via.as_slice(), std::slice::from_ref(&via));
        }
        if path == "uuds" && !older {
            g.gender[3] = Some(Female);
            g.terms(n, &[AuntsHusband]);
        }
        g.archive_edges(&via);
    }
}
#[test]
fn known_terms() {
    // Nghiệm thu P-M71 ca 3.
    table(false);
}
#[test]
fn missing_and_other() {
    // Nghiệm thu P-M71 ca 4.
    table(true);
}
#[test]
fn both_sides() {
    // Nghiệm thu P-M71 ca 5.
    let mut g = Family::example();
    g.gender[1] = None;
    g.terms(2, &[PaternalGrandfather, MaternalGrandfather]);
    g.terms(3, &[SeniorAuntOrUncle, PaternalUncleYounger, MaternalUncle]);
    assert_eq!(g.get(0, 3).role, Role::ParentSibling);
}
#[test]
fn both_sides_missing_gender() {
    maternal_order(None);
}

#[test]
fn both_sides_other_gender() {
    maternal_order(Some(Other));
}

fn maternal_order(gender: Option<Gender>) {
    // Nghiệm thu P-M71 B1: hai hàng có thứ tự riêng dù cùng một đường bên ngoại.
    let mut g = Family::example();
    g.gender[1] = Some(Female);
    g.gender[3] = gender;
    g.age[1] = Some(40);
    g.age[3] = Some(45);
    g.terms(3, &[MaternalUncle, SeniorAuntOrUncle]);
    g.terms(4, &[SeniorAuntOrUncle, MaternalUnclesWife]);
    g.age[3] = Some(35);
    g.terms(3, &[MaternalUncle, MaternalAuntYounger]);
    g.terms(4, &[AuntsHusband, MaternalUnclesWife]);
    g.age[3] = None;
    g.terms(3, &[MaternalUncle, SeniorAuntOrUncle, MaternalAuntYounger]);
    g.terms(4, &[SeniorAuntOrUncle, AuntsHusband, MaternalUnclesWife]);
}

#[test]
fn parents_rank() {
    // Nghiệm thu P-M71 ca 6.
    let mut g = Family::example();
    g.age[0] = Some(25);
    g.age[5] = Some(20);
    g.age[1] = Some(45);
    g.age[3] = Some(50);
    g.terms(5, &[OlderMaleCousin, OlderFemaleCousin]);
}
#[test]
fn adopted() {
    // Nghiệm thu P-M71 ca 7.
    let mut g = Family::example();
    g.age[3] = Some(40);
    g.age[1] = Some(45);
    g.edge("cha/mẹ của", 3, 6, Some("nuôi"));
    assert!(g.get(3, 6).adopted);
    assert!(g.get(0, 6).adopted);
    g.terms(6, &[YoungerCousin]);
}
#[test]
fn half() {
    // Nghiệm thu P-M71 ca 8.
    let g = Family::example();
    assert!(!g.get(1, 3).half);
    g.parent(6, 1);
    assert!(!g.get(1, 3).half);
    g.parent(7, 3);
    assert!(g.get(1, 3).half);
}
#[test]
fn former() {
    // Nghiệm thu P-M71 ca 9.
    let g = Family::example();
    let id = g.get(3, 4).via[0][0];
    assert!(!g.get(3, 4).former);
    let add_span = |end: &str, chapter: Option<Uuid>| {
        g.f.vault.write(DbFile::Workspace,|tx|{
            tx.execute(
                "INSERT INTO rel_spans(span_id,context_id,relation_id,start_mode,end_mode,end_chapter_id)
                 VALUES(?,?,?,'unknown',?,?)",
                params![Uuid::new_v4().as_bytes(),g.f.context.as_bytes(),id.as_bytes(),end,chapter.map(Uuid::into_bytes)])?;
            Ok(())
        }).unwrap();
    };
    add_span("chapter", Some(g.f.chapters[9]));
    assert!(g.get(3, 4).former);
    assert!(g.read(0).unwrap().iter().all(|k| k.profile_id != g.ids[4]));
    let tree = g.tree(0);
    assert!(tree.edges.contains(&id));
    assert!(tree.nodes.contains(&(g.ids[4], -1)));
    add_span("ongoing", None);
    assert!(!g.get(3, 4).former);
    g.terms(4, &[SeniorAuntOrUncle, YoungerUnclesWife]);
}
// Nghiệm thu P-C33 dòng 16 (P-M71 ca 9): cờ `former` tính theo từng hôn nhân. Vợ mới không bị
// lây, và cưới lại người cũ thì hôn nhân còn thắng dù ID xếp trước hay sau.
#[test]
fn ended_marriage_does_not_affect_a_current_one() {
    for ended in [1, 9].map(Uuid::from_u128) {
        let g = Family::example();
        let first = g.get(3, 4).via[0][0];
        g.archive_edges(&[first]);
        g.insert_edge(ended, "vợ chồng", 3, 4, None);
        g.f.vault
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "INSERT INTO rel_spans(span_id,context_id,relation_id,start_mode,end_mode,end_chapter_id)
                     VALUES(?1,?2,?1,'unknown','chapter',?3)",
                    params![ended.as_bytes(), g.f.context.as_bytes(), g.f.chapters[9].as_bytes()],
                )?;
                Ok(())
            })
            .unwrap();
        g.spouse(3, 6);
        assert!(g.get(3, 4).former);
        assert!(!g.get(3, 6).former);
        let seen = g.read(0).unwrap();
        assert!(seen.iter().any(|k| k.profile_id == g.ids[6]));
        assert!(seen.iter().all(|k| k.profile_id != g.ids[4]));

        g.insert_edge(Uuid::from_u128(5), "vợ chồng", 3, 4, None);
        assert!(!g.get(3, 4).former);
        assert_eq!(g.get(0, 4).role, Role::ParentSiblingSpouse);
    }
}
#[test]
fn priority() {
    // Nghiệm thu P-M71 ca 10.
    let mut g = Family::example();
    g.parent(6, 0);
    g.parent(7, 6);
    g.parent(7, 4);
    g.gender[6] = Some(Female);
    g.age[6] = Some(45);
    g.age[4] = Some(40);
    g.terms(4, &[MaternalAuntYounger]);
    assert_eq!(
        g.read(0)
            .unwrap()
            .iter()
            .filter(|k| k.profile_id == g.ids[4])
            .count(),
        1
    );
}
#[test]
fn archive() {
    // Nghiệm thu P-M71 ca 11.
    let mut g = Family::example();
    let id = g.get(0, 1).via[0][0];
    g.archive_edges(&[id]);
    assert!(g.read(0).unwrap().is_empty());
    g.parent(1, 0);
    g.archived = Some(g.ids[1]);
    assert!(g.read(0).unwrap().is_empty());
}
#[test]
fn builtin() {
    // Nghiệm thu P-M71 ca 12.
    let g = Family::example();
    g.f.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE rel_types SET name='Renamed' WHERE builtin_code='parent'",
                [],
            )?;
            Ok(())
        })
        .unwrap();
    create_relation_type(
        &g.f.vault,
        CreateRelationType {
            scope_id: g.f.scope,
            family_no: Some(5),
            name: "cha nuôi của".into(),
            from_types: vec![],
            to_types: vec![],
            half_edge: false,
            directed: true,
            inverse_name: None,
            max_count: None,
            max_side: None,
            variants: None,
            important: false,
            must_coexist: false,
            acyclic: false,
            transitive: false,
            min_age_gap: None,
        },
        4,
    )
    .unwrap();
    g.edge("cha nuôi của", 6, 0, None);
    assert!(g.read(0).unwrap().iter().all(|k| k.profile_id != g.ids[6]));
    g.terms(2, &[PaternalGrandfather]);
}
#[test]
fn cycle() {
    // Nghiệm thu P-M71 ca 13.
    let mut g = Family::example();
    g.parent(2, 6);
    g.edge("cha/mẹ của", 6, 5, Some("nuôi"));
    g.spouse(6, 3);
    g.parent(2, 7);
    g.parent(7, 2);
    g.age[1] = Some(40);
    g.age[3] = Some(45);
    g.age[6] = Some(35);
    g.gender[5] = Some(Male);
    let k = g.get(0, 5);
    assert_eq!(k.terms, [OlderMaleCousin, YoungerCousin]);
    assert_eq!(k.via.len(), 2);
    assert!(k.via[0] < k.via[1]);
    assert!(!k.adopted);
    let mut seen = std::collections::HashSet::from([g.ids[0]]);
    assert!(g.read(0).unwrap().iter().all(|k| seen.insert(k.profile_id)));
    assert_eq!(g.tree(0).nodes.len(), 8);
}
#[test]
fn generations() {
    // Nghiệm thu P-M71 ca 14.
    let g = Family::example();
    let t = g.tree(0);
    assert_eq!(t.nodes.len(), 6);
    assert_eq!(t.edges.len(), 5);
    for (i, d) in [0, -1, -2, -1, -1, 0].into_iter().enumerate() {
        assert!(t.nodes.contains(&(g.ids[i], d)));
    }
    g.spouse(0, 2);
    assert!(g.tree(0).nodes.contains(&(g.ids[2], 0)));
}
#[test]
fn equal_paths_follow_edge_ids() {
    // Nghiệm thu P-M71 ca 14: cùng hai bước, một đường tới ông bà, một tới anh em.
    for reverse in [false, true] {
        for (first, second, expected) in [(1, 2, -2), (2, 1, 0)] {
            let g = Family::new();
            let mut edges = [(first, 1, 0), (second, 2, 0), (3, 3, 1), (4, 2, 3)];
            if reverse {
                edges.reverse();
            }
            for (id, a, b) in edges {
                g.insert_edge(Uuid::from_u128(id), "cha/mẹ của", a, b, None);
            }
            let tree = g.tree(0);
            assert_eq!(tree.nodes.len(), 4);
            assert!(tree.nodes.contains(&(g.ids[3], expected)));
        }
    }
}

#[test]
fn unavailable() {
    // Nghiệm thu P-M71 ca 15.
    let mut g = Family::example();
    assert!(g.read(8).unwrap().is_empty());
    g.parent(1, 9);
    let place = g.read(9);
    g.archived = Some(g.ids[0]);
    let archived = g.read(0);
    let missing = g.read(10);
    g.off = true;
    let off = g.read(0);
    assert!(place.unwrap().is_empty());
    assert!(archived.unwrap().is_empty());
    assert_eq!(missing.unwrap_err().code, "notfound.object");
    assert_eq!(off.unwrap_err().code, "contract.provider_off");
}
#[test]
fn redirect() {
    // Nghiệm thu P-M71 ca 16.
    let g = Family::example();
    g.parent(11, 8);
    assert_eq!(g.get(0, 8).role, Role::Child);
    assert_eq!(g.read(11).unwrap(), g.read(0).unwrap());
    assert_eq!(g.tree(11), g.tree(0));
}
impl WikiProvider<Transaction<'_>> for Family {
    fn profile_get(
        &self,
        _: &Transaction,
        r: ProfileGetRequest,
    ) -> Result<ProfileGetResult, AppError> {
        if self.off {
            return Err(AppError::new("contract.provider_off"));
        }
        assert!((1..=500).contains(&r.ids.len()));
        let mut result = ProfileGetResult {
            profiles: vec![],
            missing: vec![],
        };
        for original in r.ids {
            if original == self.ids[10] {
                result.missing.push(original);
                continue;
            }
            let id = if original == self.ids[11] {
                self.ids[0]
            } else {
                original
            };
            result.profiles.push(ProfileCard {
                id,
                redirected_from: (id != original).then_some(original),
                title: "Test".into(),
                summary: None,
                names: vec![],
                gender: self
                    .ids
                    .iter()
                    .position(|&p| p == id)
                    .and_then(|i| self.gender[i]),
                types: vec![
                    if id == self.ids[9] {
                        "place"
                    } else {
                        "character"
                    }
                    .into(),
                ],
                lifecycle: if self.archived == Some(id) {
                    Lifecycle::Archived
                } else {
                    Lifecycle::Active
                },
            });
        }
        Ok(result)
    }
    fn resolve(&self, _: &Transaction, _: ResolveRequest) -> Result<Uuid, AppError> {
        unreachable!()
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
mod before_story;
mod gaps;
mod moments;
mod paths;
mod timing;
