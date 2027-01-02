use crate::contracts::wiki::v1::Gender;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;
/// Vai theo thứ tự ưu tiên của P-M71.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[ts(export, rename = "RelKinRole")]
#[serde(rename_all = "snake_case")]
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
    /// Mẹ kế, cha dượng.
    StepParent,
    /// Anh chị em của vợ chồng.
    SpouseSibling,
}
/// Từ xưng hô, mỗi chữ chỉ có một giá trị.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[ts(export, rename = "RelKinTerm")]
#[serde(rename_all = "snake_case")]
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
    /// Cha dượng.
    StepFather,
    /// Mẹ kế.
    StepMother,
    /// Anh chồng.
    HusbandsOlderBrother,
    /// Chị chồng.
    HusbandsOlderSister,
    /// Em chồng.
    HusbandsYoungerSibling,
    /// Anh vợ.
    WifesOlderBrother,
    /// Chị vợ.
    WifesOlderSister,
    /// Em vợ.
    WifesYoungerSibling,
}
/// Người ở cuối một chặng là gì của người ở đầu chặng.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "RelPathRole")]
#[serde(rename_all = "snake_case")]
pub enum PathRole {
    /// Cha.
    Father,
    /// Mẹ.
    Mother,
    /// Cha hoặc mẹ, chưa rõ giới tính.
    Parent,
    /// Con.
    Child,
    /// Vợ hoặc chồng.
    Spouse,
    /// Anh chị em: lên rồi xuống qua cùng một người cha hay mẹ.
    Sibling,
}
/// Một chặng của đường đi.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "RelPathStep")]
pub struct PathStep {
    /// Vai so với người ở cuối chặng trước; chặng đầu thì so với người xem.
    pub role: PathRole,
    /// Hôn nhân hoặc việc nhận nuôi của chặng đã chấm dứt tại mốc.
    pub ended: bool,
    /// Hôn nhân hoặc việc nhận nuôi của chặng đã kết thúc vì một người qua đời; khi đó `ended` là
    /// sai. Vắng là không.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub ended_by_death: bool,
    /// Giới tính đã ghi của người ở cuối chặng.
    #[ts(type = "\"male\" | \"female\" | \"other\" | null")]
    pub gender: Option<Gender>,
    /// Hồ sơ hiện hành của người ở cuối chặng.
    pub profile_id: Uuid,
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
    /// Hôn nhân hoặc việc nhận nuôi đã chấm dứt.
    pub former: bool,
    /// Chỉ còn nối qua hôn nhân hoặc việc nhận nuôi đã kết thúc vì một người qua đời: vẫn gọi như
    /// cũ, không tính là `former`.
    pub ended_by_death: bool,
    /// Có ít nhất một đường chắc chắn tại mốc. Không gửi mốc thì luôn chắc chắn.
    pub certain: bool,
    /// Các đường ID quan hệ từ người xem.
    pub via: Vec<Vec<Uuid>>,
    /// Đường đi của vai mẹ kế, cha dượng khi vai đó bị vai đang giữ che; còn lại thì rỗng.
    pub extra_path: Vec<PathStep>,
}
/// Một người trong cây.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FamilyMember {
    /// Hồ sơ hiện hành.
    pub profile_id: Uuid,
    /// Đời theo đường ngắn nhất, người xem là 0.
    pub generation: i32,
    /// Nối được với người xem chỉ qua các cạnh chắc chắn.
    pub certain: bool,
    /// Đường đi từ người xem, rỗng khi người này đã có vai hoặc ở quá bốn chặng.
    pub path: Vec<PathStep>,
}
/// Một quan hệ trong cây.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FamilyEdge {
    /// ID quan hệ.
    pub relation_id: Uuid,
    /// Biết chắc tình trạng tại mốc, kể cả khi đã kết thúc.
    pub certain: bool,
    /// Đã chấm dứt tại mốc.
    pub former: bool,
    /// Đã kết thúc tại mốc vì một người qua đời; khi đó `former` là sai.
    pub ended_by_death: bool,
}
/// Thành phần gia đình liên thông với người xem.
#[derive(Debug, PartialEq, Eq)]
pub struct FamilyTree {
    /// Xếp theo lượt duyệt rộng từ người xem.
    pub nodes: Vec<FamilyMember>,
    /// Xếp theo ID.
    pub edges: Vec<FamilyEdge>,
}
