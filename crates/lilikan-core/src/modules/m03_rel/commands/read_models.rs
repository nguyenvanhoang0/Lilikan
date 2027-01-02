//! Lệnh đọc dựng sẵn: cây gia đình, xưng hô, cây nơi chốn, người ở một nơi.
use super::*;
use crate::modules::m03_rel::{family_view, kinship, occupants, place_tree};

/// Yêu cầu đọc cây gia đình của một người.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelFamilyGetReq {
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// Người xem.
    pub profile_id: Uuid,
    /// Chương làm mốc, trống là không chọn mốc.
    pub chapter_id: Option<ChapterId>,
}

/// Một người trong cây.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelFamilyMember {
    /// Hồ sơ hiện hành.
    pub profile: RelProfile,
    /// Đời so với người xem: âm là đời trên, dương là đời dưới.
    pub generation: i32,
    /// Nối được với người xem chỉ qua các cạnh chắc chắn.
    pub certain: bool,
    /// Đường đi từ người xem để màn ghép chữ; rỗng khi người này đã có vai hoặc ở quá bốn chặng.
    pub path: Vec<PathStep>,
}

/// Quan hệ của một cạnh trong cây.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum RelFamilyEdgeKind {
    /// Đầu nguồn là cha mẹ của đầu đích.
    Parent,
    /// Vợ chồng.
    Spouse,
}

/// Một cạnh của cây, đủ để vẽ mà không gọi thêm.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelFamilyEdge {
    /// ID quan hệ.
    pub relation_id: Uuid,
    /// Cha mẹ hay vợ chồng.
    pub kind: RelFamilyEdgeKind,
    /// Hồ sơ hiện hành ở đầu nguồn, là cha mẹ khi `kind` là `parent`.
    pub source_id: Uuid,
    /// Hồ sơ hiện hành ở đầu đích.
    pub target_id: Uuid,
    /// Cha mẹ nuôi.
    pub adopted: bool,
    /// Đã chấm dứt tại mốc.
    pub former: bool,
    /// Đã kết thúc tại mốc vì một người qua đời; khi đó `former` là sai.
    pub ended_by_death: bool,
    /// Biết chắc tình trạng tại mốc.
    pub certain: bool,
    /// Các khoảng tồn tại, rỗng là suốt Truyện.
    pub spans: Vec<RelSpan>,
}

/// Cây gia đình của người xem.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelFamilyGetRes {
    /// Người trong cây. Người đứng riêng thì rỗng.
    pub members: Vec<RelFamilyMember>,
    /// Các cạnh theo ID.
    pub edges: Vec<RelFamilyEdge>,
    /// Hồ sơ chưa ghi giới tính nên từ xưng hô chưa chốt được.
    pub missing_gender: Vec<RelProfile>,
    /// Họ hàng còn thiếu thứ bậc tuổi nên từ xưng hô chưa chốt được.
    pub missing_seniority: Vec<RelProfile>,
}

/// Đọc cây gia đình. Lỗi như `family_view`.
pub fn rel_family_get(
    vault: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    req: RelFamilyGetReq,
) -> Result<RelFamilyGetRes, AppError> {
    let (context, ego, at) = (req.context_id.0, req.profile_id, req.chapter_id);
    vault.read_transaction(DbFile::Workspace, |tx| {
        let (tree, gaps) = family_view(tx, wiki, timeline, context, ego, at)?;
        let ids: Vec<_> = tree.edges.iter().map(|e| e.relation_id).collect();
        let relations = lists::relations_by_ids(tx, context, &ids)?;
        let types: BTreeSet<_> = relations.iter().map(|r| r.type_id).collect();
        let types = lists::types_by_ids(tx, &types.into_iter().collect::<Vec<_>>())?;
        let people = tree.nodes.iter().map(|n| n.profile_id);
        let ends = relations.iter().flat_map(|r| [r.source, r.target]);
        let gaps_ids = gaps.gender.iter().chain(&gaps.seniority).copied();
        let names = Names::read(tx, wiki, people.chain(ends).chain(gaps_ids))?;
        let edges = tree.edges.iter().zip(relations).map(|(edge, r)| {
            let code = types.get(&r.type_id).and_then(|t| t.code.as_deref());
            let parent = code == Some("parent");
            RelFamilyEdge {
                relation_id: r.id,
                kind: if parent {
                    RelFamilyEdgeKind::Parent
                } else {
                    RelFamilyEdgeKind::Spouse
                },
                source_id: names.get(r.source).profile_id,
                target_id: names.get(r.target).profile_id,
                adopted: parent && r.variant.as_deref() == Some("nuôi"),
                former: edge.former,
                ended_by_death: edge.ended_by_death,
                certain: edge.certain,
                spans: r.spans.into_iter().map(Into::into).collect(),
            }
        });
        let profiles = |ids: &[Uuid]| ids.iter().map(|&id| names.get(id)).collect();
        Ok(RelFamilyGetRes {
            members: tree
                .nodes
                .into_iter()
                .map(|n| RelFamilyMember {
                    profile: names.get(n.profile_id),
                    generation: n.generation,
                    certain: n.certain,
                    path: n.path,
                })
                .collect(),
            edges: edges.collect(),
            missing_gender: profiles(&gaps.gender),
            missing_seniority: profiles(&gaps.seniority),
        })
    })
}

/// Yêu cầu đọc xưng hô của một người.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelKinshipGetReq {
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// Người xem.
    pub profile_id: Uuid,
    /// Chương làm mốc, trống là không chọn mốc.
    pub chapter_id: Option<ChapterId>,
}

/// Một người họ hàng và các từ gọi còn có thể.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelKin {
    /// Hồ sơ hiện hành.
    pub profile: RelProfile,
    /// Vai ưu tiên.
    pub role: Role,
    /// Các từ còn có thể; nhiều hơn một là còn thiếu giới tính hoặc thứ bậc.
    pub terms: Vec<Term>,
    /// Qua việc nhận nuôi.
    pub adopted: bool,
    /// Cùng cha khác mẹ hoặc cùng mẹ khác cha.
    pub half: bool,
    /// Hôn nhân hoặc việc nhận nuôi đã chấm dứt.
    pub former: bool,
    /// Chỉ còn nối qua hôn nhân hoặc việc nhận nuôi đã kết thúc vì một người qua đời: vẫn gọi như
    /// cũ, không tính là `former`.
    pub ended_by_death: bool,
    /// Có ít nhất một đường chắc chắn tại mốc.
    pub certain: bool,
    /// Các đường ID quan hệ từ người xem.
    pub via: Vec<Vec<Uuid>>,
    /// Đường đi của vai mẹ kế, cha dượng bị vai này che, như dì ruột lấy cha; còn lại thì rỗng.
    pub extra_path: Vec<PathStep>,
}

/// Xưng hô của người xem.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelKinshipGetRes {
    /// Họ hàng theo vai.
    pub kin: Vec<RelKin>,
}

/// Đọc xưng hô. Thứ bậc tuổi là chưa biết tới khi có Lịch. Lỗi như `kinship`.
pub fn rel_kinship_get(
    vault: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    req: RelKinshipGetReq,
) -> Result<RelKinshipGetRes, AppError> {
    let (context, ego, at) = (req.context_id.0, req.profile_id, req.chapter_id);
    vault.read_transaction(DbFile::Workspace, |tx| {
        let kin = kinship(tx, wiki, timeline, context, ego, at, |_, _| None)?;
        let names = Names::read(tx, wiki, kin.iter().map(|k| k.profile_id))?;
        let kin = kin.into_iter().map(|k| RelKin {
            profile: names.get(k.profile_id),
            role: k.role,
            terms: k.terms,
            adopted: k.adopted,
            half: k.half,
            former: k.former,
            ended_by_death: k.ended_by_death,
            certain: k.certain,
            via: k.via,
            extra_path: k.extra_path,
        });
        Ok(RelKinshipGetRes { kin: kin.collect() })
    })
}

/// Yêu cầu đọc cây nơi chốn.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelPlaceTreeReq {
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// Chương làm mốc, trống là không chọn mốc.
    pub chapter_id: Option<ChapterId>,
}

/// Một nơi liên quan và quan hệ dẫn tới đó.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelPlaceLink {
    /// Nơi ở đầu kia.
    pub place: RelProfile,
    /// ID quan hệ.
    pub relation_id: Uuid,
    /// Biết chắc quan hệ có hiệu lực tại mốc.
    pub certain: bool,
}

/// Một nơi trong cây.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelPlaceNode {
    /// Nơi.
    pub place: RelProfile,
    /// Nơi chứa nó, trống khi là gốc.
    pub parent_id: Option<Uuid>,
    /// Độ sâu, gốc là 0.
    pub depth: u32,
    /// Quan hệ «nằm trong» dẫn lên nơi chứa.
    pub relation_id: Option<Uuid>,
    /// Biết chắc nơi chứa tại mốc.
    pub certain: bool,
    /// Các nơi chứa khác không được chọn làm cha.
    pub other_parents: Vec<RelPlaceLink>,
    /// Các nơi giáp.
    pub adjacent: Vec<RelPlaceLink>,
}

/// Cây nơi chốn theo thứ tự duyệt trước.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelPlaceTreeRes {
    /// Các nơi.
    pub nodes: Vec<RelPlaceNode>,
}

/// Đọc cây nơi chốn. Lỗi như `place_tree`.
pub fn rel_place_tree(
    vault: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    req: RelPlaceTreeReq,
) -> Result<RelPlaceTreeRes, AppError> {
    vault.read_transaction(DbFile::Workspace, |tx| {
        let tree = place_tree(tx, wiki, req.context_id.0, req.chapter_id)?;
        let names = Names::read(tx, wiki, tree.iter().map(|n| n.profile_id))?;
        let links = |links: Vec<crate::modules::m03_rel::PlaceLink>| {
            let link = |l: crate::modules::m03_rel::PlaceLink| RelPlaceLink {
                place: names.get(l.profile_id),
                relation_id: l.relation_id,
                certain: l.certain,
            };
            links.into_iter().map(link).collect()
        };
        let nodes = tree.into_iter().map(|n| RelPlaceNode {
            place: names.get(n.profile_id),
            parent_id: n.parent_id,
            depth: u32::try_from(n.depth).unwrap_or(u32::MAX),
            relation_id: n.relation_id,
            certain: n.certain,
            other_parents: links(n.other_parents),
            adjacent: links(n.adjacent),
        });
        Ok(RelPlaceTreeRes {
            nodes: nodes.collect(),
        })
    })
}

/// Yêu cầu đọc hồ sơ đang ở một nơi.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelOccupantsListReq {
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// Nơi được hỏi, tính cả các nơi nằm trong nó.
    pub place_id: Uuid,
    /// Chương làm mốc, trống là không chọn mốc.
    pub chapter_id: Option<ChapterId>,
}

/// Một hồ sơ đang ở hoặc đặt tại nơi được hỏi.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelOccupant {
    /// Hồ sơ.
    pub profile: RelProfile,
    /// Nơi trực tiếp.
    pub at_place: RelProfile,
    /// ID quan hệ.
    pub relation_id: Uuid,
    /// Biết chắc hồ sơ ở đó tại mốc.
    pub certain: bool,
}

/// Hồ sơ ở nơi được hỏi.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelOccupantsListRes {
    /// Các hồ sơ.
    pub occupants: Vec<RelOccupant>,
}

/// Đọc hồ sơ đang ở một nơi. Lỗi như `occupants`.
pub fn rel_occupants_list(
    vault: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    req: RelOccupantsListReq,
) -> Result<RelOccupantsListRes, AppError> {
    let (context, place, at) = (req.context_id.0, req.place_id, req.chapter_id);
    vault.read_transaction(DbFile::Workspace, |tx| {
        let found = occupants(tx, wiki, context, place, at)?;
        let ids = found.iter().flat_map(|o| [o.profile_id, o.at_place_id]);
        let names = Names::read(tx, wiki, ids)?;
        let occupants = found.iter().map(|o| RelOccupant {
            profile: names.get(o.profile_id),
            at_place: names.get(o.at_place_id),
            relation_id: o.relation_id,
            certain: o.certain,
        });
        Ok(RelOccupantsListRes {
            occupants: occupants.collect(),
        })
    })
}
