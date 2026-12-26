use uuid::Uuid;
/// Vai theo thứ tự ưu tiên của P-M71.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Role {
    /// Cha mẹ.
    Parent,
    /// Con.
    Child,
    /// Vợ chồng.
    Spouse,
    /// Anh chị em.
    Sibling,
    /// Ông bà.
    Grandparent,
    /// Cháu của ông bà.
    Grandchild,
    /// Anh chị em của cha mẹ.
    ParentSibling,
    /// Vợ chồng của anh chị em cha mẹ.
    ParentSiblingSpouse,
    /// Anh chị em họ.
    Cousin,
    /// Con của anh chị em.
    SiblingChild,
    /// Vợ chồng của anh chị em.
    SiblingSpouse,
    /// Cha mẹ của vợ chồng.
    SpouseParent,
    /// Vợ chồng của con.
    ChildSpouse,
}
/// Từ xưng hô, mỗi chữ chỉ có một giá trị.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Term {
    /// Cha.
    Father,
    /// Mẹ.
    Mother,
    /// Con trai.
    Son,
    /// Con gái.
    Daughter,
    /// Chồng.
    Husband,
    /// Vợ.
    Wife,
    /// Anh trai.
    OlderBrother,
    /// Chị gái.
    OlderSister,
    /// Em trai.
    YoungerBrother,
    /// Em gái.
    YoungerSister,
    /// Ông nội.
    PaternalGrandfather,
    /// Bà nội.
    PaternalGrandmother,
    /// Ông ngoại.
    MaternalGrandfather,
    /// Bà ngoại.
    MaternalGrandmother,
    /// Cháu nội.
    SonsChild,
    /// Cháu ngoại.
    DaughtersChild,
    /// Bác.
    SeniorAuntOrUncle,
    /// Chú.
    PaternalUncleYounger,
    /// Cô.
    PaternalAuntYounger,
    /// Cậu.
    MaternalUncle,
    /// Dì.
    MaternalAuntYounger,
    /// Thím.
    YoungerUnclesWife,
    /// Dượng.
    AuntsHusband,
    /// Mợ.
    MaternalUnclesWife,
    /// Anh họ.
    OlderMaleCousin,
    /// Chị họ.
    OlderFemaleCousin,
    /// Em họ.
    YoungerCousin,
    /// Cháu.
    NieceOrNephew,
    /// Chị dâu.
    OlderBrothersWife,
    /// Anh rể.
    OlderSistersHusband,
    /// Em dâu.
    YoungerBrothersWife,
    /// Em rể.
    YoungerSistersHusband,
    /// Bố chồng.
    HusbandsFather,
    /// Mẹ chồng.
    HusbandsMother,
    /// Bố vợ.
    WifesFather,
    /// Mẹ vợ.
    WifesMother,
    /// Con dâu.
    DaughterInLaw,
    /// Con rể.
    SonInLaw,
}
/// Vai gần nhất và mọi đường cùng vai.
#[derive(Debug, PartialEq, Eq)]
pub struct Kin {
    /// Hồ sơ hiện hành.
    pub profile_id: Uuid,
    /// Vai ưu tiên.
    pub role: Role,
    /// Các từ còn có thể theo thứ tự bảng.
    pub terms: Vec<Term>,
    /// Mọi đường đều có cạnh nuôi.
    pub adopted: bool,
    /// Đủ hai cha mẹ mỗi bên và chung một người.
    pub half: bool,
    /// Hôn nhân đã kết thúc.
    pub former: bool,
    /// Các đường ID quan hệ từ người xem.
    pub via: Vec<Vec<Uuid>>,
}
/// Thành phần gia đình liên thông với người xem.
#[derive(Debug, PartialEq, Eq)]
pub struct FamilyTree {
    /// Hồ sơ và đời theo đường ngắn nhất.
    pub nodes: Vec<(Uuid, i32)>,
    /// ID quan hệ trong cây.
    pub edges: Vec<Uuid>,
}
