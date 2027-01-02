//! Chọn từ theo giới tính và thứ bậc của đúng người trên đường quan hệ.
use super::{Gender, Graph, Kin, Ordering, Role, Term, Uuid};
use Term::*;

fn choices(known: Option<bool>) -> impl Iterator<Item = bool> {
    [true, false]
        .into_iter()
        .filter(move |&value| known.is_none_or(|v| v == value))
}

impl Graph {
    fn male(&self, id: Uuid) -> impl Iterator<Item = bool> {
        choices(match self.gender.get(&id) {
            Some(Some(Gender::Male)) => Some(true),
            Some(Some(Gender::Female)) => Some(false),
            _ => None,
        })
    }
    /// Các từ của riêng một đường.
    pub(super) fn terms_of(
        &self,
        profile_id: Uuid,
        role: Role,
        people: &[Uuid],
        seniority: Option<Ordering>,
    ) -> std::collections::BTreeSet<Term> {
        let mut kin = Kin {
            profile_id,
            role,
            terms: vec![],
            via: vec![],
            adopted: false,
            half: false,
            former: false,
            ended_by_death: false,
            certain: true,
            extra_path: vec![],
        };
        self.add_terms(&mut kin, people, &|_, _| seniority);
        kin.terms.into_iter().collect()
    }
    pub(super) fn add_terms(
        &self,
        k: &mut Kin,
        p: &[Uuid],
        seniority: &impl Fn(Uuid, Uuid) -> Option<Ordering>,
    ) {
        use Role::*;
        let older = |a, b| {
            choices(match seniority(a, b) {
                Some(Ordering::Greater) => Some(true),
                Some(Ordering::Less) => Some(false),
                _ => None,
            })
        };
        let mut add = |t| {
            if !k.terms.contains(&t) {
                k.terms.push(t)
            }
        };
        let pair = |male, masculine, feminine| if male { masculine } else { feminine };
        match k.role {
            ParentSibling | ParentSiblingSpouse => {
                for paternal in self.male(p[1]) {
                    for male in self.male(p[3]) {
                        for senior in older(p[3], p[1]) {
                            let (relative, spouse) = match (paternal, male, senior) {
                                (false, true, _) => (MaternalUncle, MaternalUnclesWife),
                                (_, _, true) => (SeniorAuntOrUncle, SeniorAuntOrUncle),
                                (true, true, false) => (PaternalUncleYounger, YoungerUnclesWife),
                                (true, false, false) => (PaternalAuntYounger, AuntsHusband),
                                (false, false, false) => (MaternalAuntYounger, AuntsHusband),
                            };
                            add(if k.role == ParentSibling {
                                relative
                            } else {
                                spouse
                            });
                        }
                    }
                }
            }
            SiblingSpouse => {
                for senior in older(p[2], p[0]) {
                    for male in self.male(p[2]) {
                        add(if senior {
                            pair(male, OlderBrothersWife, OlderSistersHusband)
                        } else {
                            pair(male, YoungerBrothersWife, YoungerSistersHusband)
                        });
                    }
                }
            }
            Grandchild => {
                for male in self.male(p[1]) {
                    add(pair(male, SonsChild, DaughtersChild))
                }
            }
            SpouseSibling => {
                // So tuổi với người vợ, người chồng ở giữa.
                for husband in self.male(p[1]) {
                    for senior in older(p[3], p[1]) {
                        for male in self.male(p[3]) {
                            add(match (husband, senior) {
                                (true, true) => {
                                    pair(male, HusbandsOlderBrother, HusbandsOlderSister)
                                }
                                (true, false) => HusbandsYoungerSibling,
                                (false, true) => pair(male, WifesOlderBrother, WifesOlderSister),
                                (false, false) => WifesYoungerSibling,
                            });
                        }
                    }
                }
            }
            SiblingChild => add(NieceOrNephew),
            role => {
                for male in self.male(k.profile_id) {
                    match role {
                        Parent => add(pair(male, Father, Mother)),
                        Child => add(pair(male, Son, Daughter)),
                        Spouse => add(pair(male, Husband, Wife)),
                        StepParent => add(pair(male, StepFather, StepMother)),
                        ChildSpouse => add(pair(male, SonInLaw, DaughterInLaw)),
                        Grandparent => {
                            for paternal in self.male(p[1]) {
                                add(if paternal {
                                    pair(male, PaternalGrandfather, PaternalGrandmother)
                                } else {
                                    pair(male, MaternalGrandfather, MaternalGrandmother)
                                })
                            }
                        }
                        SpouseParent => {
                            for husband in self.male(p[1]) {
                                add(if husband {
                                    pair(male, HusbandsFather, HusbandsMother)
                                } else {
                                    pair(male, WifesFather, WifesMother)
                                })
                            }
                        }
                        Sibling => {
                            for senior in older(p[2], p[0]) {
                                add(if senior {
                                    pair(male, OlderBrother, OlderSister)
                                } else {
                                    pair(male, YoungerBrother, YoungerSister)
                                })
                            }
                        }
                        Cousin => {
                            for senior in older(p[3], p[1]) {
                                add(if senior {
                                    pair(male, OlderMaleCousin, OlderFemaleCousin)
                                } else {
                                    YoungerCousin
                                })
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
    }
}

// Khi chỉ có bên ngoại, cậu đứng trước bác. Khi gộp hai bên,
// bác đã xuất hiện ở hàng bên nội nên giữ vị trí đầu.
pub(super) fn order(k: &mut Kin, paternal: bool) {
    if k.role == Role::ParentSibling && !paternal {
        let order = [MaternalUncle, SeniorAuntOrUncle, MaternalAuntYounger];
        k.terms.sort_by_key(|t| order.iter().position(|v| v == t));
    } else {
        // Hàng phối ngẫu luôn theo thứ tự riêng: bác, thím, dượng, mợ.
        k.terms.sort();
    }
}
