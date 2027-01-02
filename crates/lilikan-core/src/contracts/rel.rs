//! Hợp đồng đọc Quan hệ do M3 cung cấp.
/// Phiên bản 1, dùng ảnh chụp của bên gọi.
pub mod v1 {
    use crate::common::{core_text::core_text, error::AppError, id::ContextId};
    use serde::{Deserialize, Serialize};
    use uuid::Uuid;

    /// Chiều nhìn từ hồ sơ được hỏi.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(rename_all = "lowercase")]
    pub enum Direction {
        In,
        Out,
        Both,
    }
    /// Trạng thái còn đọc được của quan hệ.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(rename_all = "lowercase")]
    pub enum Lifecycle {
        Active,
        Archived,
    }
    /// Đầu bị giới hạn số lượng.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(rename_all = "lowercase")]
    pub enum Side {
        Source,
        Target,
    }
    /// Cách xác định biên.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(rename_all = "lowercase")]
    pub enum BoundMode {
        Chapter,
        Scene,
        World,
        Unknown,
        Ongoing,
    }
    /// Hồ sơ cần đọc trong nhánh.
    #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
    pub struct RelationsOfRequest {
        pub context_id: ContextId,
        pub profile_id: Uuid,
    }
    /// Lô ID trong cùng nhánh, tính cả ID lặp.
    #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
    pub struct RelationGetRequest {
        pub context_id: ContextId,
        pub ids: Vec<Uuid>,
    }
    /// Truyện sở hữu danh mục.
    #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
    pub struct TypesListRequest {
        pub scope_id: Uuid,
    }
    /// Biên cuối bao gồm cả chương hoặc cảnh được chỉ ra.
    #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
    pub struct Bound {
        pub mode: BoundMode,
        pub chapter_id: Option<Uuid>,
        pub scene_id: Option<Uuid>,
        pub world_min: Option<f64>,
    }
    /// Khoảng tồn tại theo thứ tự ghi.
    #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
    pub struct Span {
        pub id: Uuid,
        pub start: Bound,
        pub end: Bound,
        pub note: Option<String>,
        /// Đã kết thúc trước Chương đầu, hai biên là `unknown`. Vắng nghĩa là `false`.
        #[serde(default)]
        pub before_story: bool,
    }
    /// Quan hệ nhìn từ một hồ sơ, với mức quan trọng hiệu lực.
    #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
    pub struct RelationItem {
        pub relation_id: Uuid,
        pub type_id: Uuid,
        pub type_code: Option<String>,
        pub family_no: i64,
        pub label: String,
        pub direction: Direction,
        pub other_id: Uuid,
        pub half_edge: bool,
        pub important: bool,
        pub variant: Option<String>,
        pub note: Option<String>,
        pub spans: Vec<Span>,
    }
    /// Quan hệ theo ID, giữ nguyên hai đầu kể cả khi lưu trữ.
    #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
    pub struct RelationCard {
        pub id: Uuid,
        pub type_id: Uuid,
        pub type_code: Option<String>,
        pub source_id: Uuid,
        pub target_id: Uuid,
        pub directed: bool,
        pub variant: Option<String>,
        pub lifecycle: Lifecycle,
        pub spans: Vec<Span>,
    }
    /// Mỗi danh sách theo thứ tự gặp đầu, không lặp ID.
    #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
    pub struct RelationGetResult {
        pub relations: Vec<RelationCard>,
        pub missing: Vec<Uuid>,
    }
    /// Loại quan hệ đang dùng trong Truyện.
    #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
    pub struct RelationType {
        pub id: Uuid,
        pub code: Option<String>,
        pub family_no: i64,
        pub name: String,
        pub inverse_name: Option<String>,
        pub directed: bool,
        pub half_edge: bool,
        pub max_count: Option<i64>,
        pub max_side: Option<Side>,
    }
    /// Cạnh có tính vào số tối đa của loại không, dùng chung cho lúc ghi và lúc tra theo mốc.
    /// Cha mẹ nuôi không chiếm chỗ của cha mẹ ruột (phiếu P-G05). Biến thể lạ coi như ruột.
    pub fn counts_toward_limit(type_code: Option<&str>, variant: Option<&str>) -> bool {
        !(type_code == Some("parent") && is_adoptive(variant))
    }
    /// Biến thể «nuôi» của loại mẫu `parent`, ở chữ của bất kỳ ngôn ngữ nào: kho chỉ lưu chữ, và Truyện
    /// tiếng Việt vẫn mở được trên máy tiếng Anh (P-U06 ca 8).
    pub fn is_adoptive(variant: Option<&str>) -> bool {
        variant.is_some_and(|variant| {
            core_text().is_ok_and(|text| text.relation_variant.adoptive.matches(variant))
        })
    }
    /// Việc phải làm khi một đầu vượt số tối đa của loại.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum LimitPolicy {
        /// Từ chối lượt ghi.
        Block,
        /// Vẫn ghi, màn nhắc các quan hệ đang trùng lúc.
        Remind,
    }
    /// Vợ chồng và sư phụ chỉ nhắc (chủ dự án chốt 30/12, phiếu P-G06), loại khác vẫn chặn.
    pub fn limit_policy(type_code: Option<&str>) -> LimitPolicy {
        match type_code {
            Some("spouse" | "mentor") => LimitPolicy::Remind,
            _ => LimitPolicy::Block,
        }
    }
    /// Đọc trong giao dịch bên gọi. Tắt Wiki hoặc Quan hệ trả `contract.provider_off`.
    pub trait RelationProvider<Tx: ?Sized> {
        /// Theo chuyển hướng, thiếu hồ sơ trả rỗng, thiếu nhánh trả `notfound.object`.
        fn relations_of(
            &self,
            tx: &Tx,
            request: RelationsOfRequest,
        ) -> Result<Vec<RelationItem>, AppError>;
        /// Ngoài 1–500 ID trả `input.invalid`, thiếu nhánh trả `notfound.object`.
        fn relation_get(
            &self,
            tx: &Tx,
            request: RelationGetRequest,
        ) -> Result<RelationGetResult, AppError>;
        /// Chỉ đọc loại đã gieo, xếp theo họ, tên và ID.
        fn types_list(
            &self,
            tx: &Tx,
            request: TypesListRequest,
        ) -> Result<Vec<RelationType>, AppError>;
    }
}
