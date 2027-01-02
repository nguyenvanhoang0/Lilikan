//! Hợp đồng đọc `timeline.v1` của Timeline (M4).

/// Các kiểu và phương thức theo hợp đồng Timeline v1.
pub mod v1 {
    use std::num::NonZeroU64;

    use serde::{Deserialize, Deserializer, Serialize, de::Error};
    use serde_json::Number;
    use uuid::Uuid;

    use crate::common::error::AppError;
    use crate::common::id::{ChapterId, ContextId};
    use crate::contracts::as_safe_integer;

    /// Khoảng chương cần đọc theo thứ tự kể trong nhánh.
    #[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct NarrativeUnitsRequest {
        /// Nhánh quy định thứ tự kể.
        pub context_id: ContextId,
        /// Cận chương đầu. Trống thì bắt đầu từ đầu nhánh.
        pub from_chapter_id: Option<ChapterId>,
        /// Cận chương cuối. Trống thì đọc đến hết nhánh.
        pub to_chapter_id: Option<ChapterId>,
    }

    /// Nhánh cần đọc cả mục ở Lưu trữ.
    #[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct UnitPlacesRequest {
        /// Nhánh quy định thứ tự kể.
        pub context_id: ContextId,
    }

    /// ID cảnh cần đọc trong nhánh, từ 1 đến 500 ID mỗi lô.
    #[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct SceneGetRequest {
        /// Nhánh cần tra cảnh.
        pub context_id: ContextId,
        /// Danh sách từ 1 đến 500 ID cảnh.
        pub ids: Vec<Uuid>,
    }

    /// Hồ sơ cần tra liên kết đã xác nhận trong nhánh.
    #[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct PresenceRequest {
        /// Nhánh cần tra liên kết.
        pub context_id: ContextId,
        /// ID hồ sơ làm chủ thể của liên kết đã xác nhận.
        pub subject_id: Uuid,
    }

    /// Loại đơn vị trong thứ tự kể.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum NarrativeUnitKind {
        /// Một cảnh trong thứ tự kể.
        Scene,
        /// Một chương chưa chia cảnh.
        Chapter,
    }

    /// Cảnh hoặc chương chưa chia cảnh; chỉ số thứ tự kể bắt đầu từ 1.
    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    pub struct NarrativeUnit {
        /// Thứ tự kể liên tục từ 1, trong miền số nguyên MHT-01.
        #[serde(deserialize_with = "deserialize_index")]
        pub index: NonZeroU64,
        /// Đơn vị được tính theo cảnh hay chương.
        pub kind: NarrativeUnitKind,
        /// Trống khi cảnh chưa có bản văn.
        pub chapter_id: Option<ChapterId>,
        /// ID cảnh nếu đơn vị là cảnh. Trống với chương chưa chia cảnh.
        pub scene_id: Option<Uuid>,
        /// Chương không có cảnh nào bắt đầu nhưng còn phần của cảnh ở Chương khác: ID cảnh đó, nên Chương
        /// không phải «chưa chia cảnh» (phiếu P-K46). Trống ở mọi đơn vị khác.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub continued_scene_id: Option<Uuid>,
    }

    /// Mục trong dãy kể cả mục ở Lưu trữ còn giữ chỗ.
    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    pub struct UnitPlace {
        /// Mục đang dùng có đúng `index` của `narrative_units`. Mục ở Lưu trữ không chiếm chỗ: `index`
        /// là chỗ nó sẽ đứng nếu chỉ mình nó được khôi phục, tức của đơn vị còn lại ngay sau nó.
        #[serde(flatten)]
        pub unit: NarrativeUnit,
        /// Cảnh, Chương hay Quyển chứa nó đang ở Lưu trữ.
        pub archived: bool,
    }

    fn deserialize_index<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<NonZeroU64, D::Error> {
        let number = Number::deserialize(deserializer)?;
        as_safe_integer(&number)
            .and_then(|value| u64::try_from(value).ok())
            .and_then(NonZeroU64::new)
            .ok_or_else(|| {
                D::Error::custom("expected a positive safe integer for a narrative index")
            })
    }

    /// Trạng thái lập kế hoạch của cảnh theo hợp đồng đọc Timeline.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum ScenePlanning {
        /// Cảnh đã lên kế hoạch.
        Planned,
        /// Cảnh đã có bản nháp.
        Drafted,
        /// Cảnh đã viết.
        Written,
        /// Cảnh đã cắt.
        Cut,
    }

    /// Thông tin cảnh theo schema Timeline v1.
    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    pub struct Scene {
        /// ID cảnh trong nhánh được tra.
        pub id: Uuid,
        /// Tiêu đề cảnh.
        pub title: String,
        /// Tóm tắt cảnh, nếu có.
        pub summary: Option<String>,
        /// Trạng thái lập kế hoạch của cảnh.
        pub planning: ScenePlanning,
        /// Mã loại cảnh, nếu đã phân loại.
        pub type_code: Option<String>,
        /// ID làn Timeline, nếu cảnh thuộc một làn.
        pub lane_id: Option<Uuid>,
    }

    /// Kết quả tra lô cảnh, tách các ID không tìm thấy.
    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    pub struct SceneGetResult {
        /// Các cảnh tìm được trong nhánh.
        pub scenes: Vec<Scene>,
        /// ID yêu cầu mà bên cung cấp không tìm thấy trong nhánh.
        pub missing: Vec<Uuid>,
    }

    /// Cách hồ sơ được liên kết với đơn vị kể.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum PresenceCode {
        /// Hồ sơ có mặt.
        Present,
        /// Hồ sơ được nhắc đến.
        Mentioned,
        /// Hồ sơ là điểm nhìn.
        Pov,
    }

    /// Nơi một hồ sơ xuất hiện, được nhắc đến hoặc làm góc nhìn.
    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    pub struct Presence {
        /// Cách hồ sơ liên hệ với đơn vị kể.
        pub code: PresenceCode,
        /// ID chương nếu liên kết chỉ tới chương.
        pub chapter_id: Option<ChapterId>,
        /// ID cảnh nếu liên kết chỉ tới cảnh.
        pub scene_id: Option<Uuid>,
    }

    /// Cổng đọc Timeline trong giao dịch do bên gọi giữ (Hợp đồng giao tiếp §6).
    ///
    /// Khi Timeline tắt, trả `contract.provider_off`. Bên đọc dùng thứ tự chương từ N2.
    pub trait TimelineProvider<Tx: ?Sized> {
        /// Cảnh theo phần bản văn đầu, gồm cả cảnh cắt và lưu trữ. Cổng không hỗ trợ trả contract.provider_off.
        fn scenes_of_chapters(
            &self,
            _tx: &Tx,
            _context: ContextId,
            _chapters: &[ChapterId],
        ) -> Result<Vec<Uuid>, AppError> {
            Err(AppError::new("contract.provider_off"))
        }
        /// Đọc cảnh theo vị trí neo của phần đầu; cảnh chưa có bản văn đứng sau theo `plan_sort_key`.
        /// Chương theo `sort_key`; chương chưa chia cảnh là một đơn vị kể.
        fn narrative_units(
            &self,
            tx: &Tx,
            request: NarrativeUnitsRequest,
        ) -> Result<Vec<NarrativeUnit>, AppError>;

        /// Như `narrative_units` của cả nhánh, kèm mục ở Lưu trữ còn giữ chỗ, xếp theo chỗ cũ.
        /// Mục đã xóa vĩnh viễn, đã tách khỏi mạch, cảnh đã cắt và cảnh ở Lưu trữ chưa có bản văn thì không có.
        /// Chương đang dùng mà mọi cảnh ở Lưu trữ thì các cảnh ấy đứng trước đơn vị của chính Chương.
        /// Cổng không hỗ trợ trả đúng các mục đang dùng.
        fn unit_places(
            &self,
            tx: &Tx,
            request: UnitPlacesRequest,
        ) -> Result<Vec<UnitPlace>, AppError> {
            let request = NarrativeUnitsRequest {
                context_id: request.context_id,
                from_chapter_id: None,
                to_chapter_id: None,
            };
            let units = self.narrative_units(tx, request)?;
            Ok(units
                .into_iter()
                .map(|unit| UnitPlace {
                    unit,
                    archived: false,
                })
                .collect())
        }

        /// Đọc thông tin cảnh theo lô và gom ID thiếu vào `missing`.
        /// Bên cung cấp kiểm lô 1 đến 500 ID trước khi tra. Ngoài cận trả `input.invalid`.
        fn scene_get(&self, tx: &Tx, request: SceneGetRequest) -> Result<SceneGetResult, AppError>;

        /// Đọc liên kết đã xác nhận giữa hồ sơ và các đơn vị kể.
        fn presence(&self, tx: &Tx, request: PresenceRequest) -> Result<Vec<Presence>, AppError>;
    }
}
