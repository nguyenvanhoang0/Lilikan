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
            SiblingChild => add(NieceOrNephew),
            role => {
                for male in self.male(k.profile_id) {
                    match role {
                        Parent => add(pair(male, Father, Mother)),
                        Child => add(pair(male, Son, Daughter)),
                        Spouse => add(pair(male, Husband, Wife)),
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
    let order = match k.role {
        Role::ParentSibling if !paternal => [MaternalUncle, SeniorAuntOrUncle, MaternalAuntYounger],
        Role::ParentSiblingSpouse if !paternal => {
            [MaternalUnclesWife, SeniorAuntOrUncle, AuntsHusband]
        }
        _ => return k.terms.sort(),
    };
    k.terms.sort_by_key(|t| order.iter().position(|v| v == t));
}
