//! Hợp đồng đọc `timeline.v1` của Timeline (M4).

/// Các kiểu và phương thức theo hợp đồng Timeline v1.
pub mod v1 {
    use std::num::NonZeroU64;

    use serde::{Deserialize, Serialize};
    use uuid::Uuid;

    use crate::common::error::AppError;
    use crate::common::id::{ChapterId, ContextId};

    /// Khoảng chương cần đọc theo thứ tự kể trong nhánh.
    #[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct NarrativeUnitsRequest {
        pub context_id: ContextId,
        pub from_chapter_id: Option<ChapterId>,
        pub to_chapter_id: Option<ChapterId>,
    }

    /// ID cảnh cần đọc trong nhánh, từ 1 đến 500 ID mỗi lô.
    #[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct SceneGetRequest {
        pub context_id: ContextId,
        pub ids: Vec<Uuid>,
    }

    /// Hồ sơ cần tra liên kết đã xác nhận trong nhánh.
    #[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct PresenceRequest {
        pub context_id: ContextId,
        pub subject_id: Uuid,
    }

    /// Loại đơn vị trong thứ tự kể.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum NarrativeUnitKind {
        Scene,
        Chapter,
    }

    /// Cảnh hoặc chương chưa chia cảnh; chỉ số thứ tự kể bắt đầu từ 1.
    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    pub struct NarrativeUnit {
        pub index: NonZeroU64,
        pub kind: NarrativeUnitKind,
        /// Trống khi cảnh chưa có bản văn.
        pub chapter_id: Option<ChapterId>,
        pub scene_id: Option<Uuid>,
    }

    /// Trạng thái lập kế hoạch của cảnh theo hợp đồng đọc Timeline.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum ScenePlanning {
        Planned,
        Drafted,
        Written,
        Cut,
    }

    /// Thông tin cảnh theo schema Timeline v1.
    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    pub struct Scene {
        pub id: Uuid,
        pub title: String,
        pub summary: Option<String>,
        pub planning: ScenePlanning,
        pub type_code: Option<String>,
        pub lane_id: Option<Uuid>,
    }

    /// Kết quả tra lô cảnh, tách các ID không tìm thấy.
    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    pub struct SceneGetResult {
        pub scenes: Vec<Scene>,
        pub missing: Vec<Uuid>,
    }

    /// Cách hồ sơ được liên kết với đơn vị kể.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum PresenceCode {
        Present,
        Mentioned,
        Pov,
    }

    /// Nơi một hồ sơ xuất hiện, được nhắc đến hoặc làm góc nhìn.
    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    pub struct Presence {
        pub code: PresenceCode,
        pub chapter_id: Option<ChapterId>,
        pub scene_id: Option<Uuid>,
    }

    /// Cổng đọc Timeline trong giao dịch do bên gọi giữ (Hợp đồng giao tiếp §6).
    ///
    /// Khi Timeline tắt, trả `contract.provider_off`. Bên đọc dùng thứ tự chương từ N2.
    pub trait TimelineProvider<Tx: ?Sized> {
        /// Đọc cảnh theo vị trí neo của phần đầu; cảnh chưa có bản văn đứng sau theo `plan_sort_key`.
        /// Chương theo `sort_key`; chương chưa chia cảnh là một đơn vị kể.
        fn narrative_units(
            &self,
            tx: &Tx,
            request: NarrativeUnitsRequest,
        ) -> Result<Vec<NarrativeUnit>, AppError>;

        /// Đọc thông tin cảnh theo lô và gom ID thiếu vào `missing`.
        fn scene_get(&self, tx: &Tx, request: SceneGetRequest) -> Result<SceneGetResult, AppError>;

        /// Đọc liên kết đã xác nhận giữa hồ sơ và các đơn vị kể.
        fn presence(&self, tx: &Tx, request: PresenceRequest) -> Result<Vec<Presence>, AppError>;
    }
}
