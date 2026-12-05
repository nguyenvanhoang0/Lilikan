//! Hợp đồng đọc `lich.v1` của Lịch (M5).

/// Các kiểu và phương thức theo hợp đồng Lịch v1.
pub mod v1 {
    use std::collections::BTreeMap;

    use serde::{Deserialize, Deserializer, Serialize, de::Error};
    use serde_json::Number;
    use uuid::Uuid;

    use crate::common::error::AppError;
    use crate::common::id::ContextId;
    use crate::contracts::as_safe_integer;

    /// Nhánh cần liệt kê dòng thời gian.
    #[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct LinesRequest {
        /// Nhánh sở hữu các dòng thời gian cần liệt kê.
        pub context_id: ContextId,
    }

    /// ID cảnh cần tra giờ trong nhánh, từ 1 đến 500 ID mỗi lô.
    #[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct SceneTimesRequest {
        /// Nhánh cần tra giờ cảnh.
        pub context_id: ContextId,
        /// Danh sách từ 1 đến 500 ID cảnh.
        pub scene_ids: Vec<Uuid>,
    }

    /// Một dòng thời gian trong nhánh và hai cận phút thế giới nếu có.
    #[derive(Clone, Debug, PartialEq, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct EventsInRangeRequest {
        /// Nhánh chứa dòng thời gian cần đọc.
        pub context_id: ContextId,
        /// ID dòng thời gian cần tra sự kiện.
        pub line_id: Uuid,
        /// Cận đầu theo phút thế giới, nếu có.
        pub from_world_min: Option<f64>,
        /// Cận cuối theo phút thế giới, nếu có.
        pub to_world_min: Option<f64>,
    }

    /// Lịch và giá trị phút thế giới cần quy đổi.
    #[derive(Clone, Debug, PartialEq, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct FormatRequest {
        /// ID lịch dùng để quy đổi.
        pub calendar_id: Uuid,
        /// Giá trị phút thế giới cần quy đổi.
        pub world_min: f64,
    }

    /// Loại dòng thời gian theo hợp đồng đọc Lịch.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum WorldLineKind {
        /// Dòng chính.
        Main,
        /// Dòng rẽ tự động.
        Auto,
        /// Dòng mới.
        New,
        /// Dòng trùng sinh.
        Rebirth,
    }

    /// Dòng thời gian và điểm rẽ từ dòng gốc, nếu có.
    #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
    pub struct WorldLine {
        /// ID dòng thời gian.
        pub id: Uuid,
        /// Loại dòng thời gian.
        pub kind: WorldLineKind,
        /// Tên dòng nếu đã đặt.
        pub name: Option<String>,
        /// ID dòng gốc nếu có điểm rẽ.
        pub from_line_id: Option<Uuid>,
        /// Phút thế giới tại điểm rẽ nếu có.
        pub split_world_min: Option<f64>,
    }

    /// Giờ của cảnh theo phút thế giới, có thể suy ra giờ cuối.
    #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
    pub struct SceneTime {
        /// ID cảnh được tra giờ.
        pub scene_id: Uuid,
        /// ID dòng thời gian, nếu cảnh đã gắn với một dòng.
        pub line_id: Option<Uuid>,
        /// Giờ đầu theo phút thế giới, nếu đã đặt.
        pub start_world_min: Option<f64>,
        /// Giờ cuối đã đặt hoặc suy ra. Trống nếu chưa có cả hai.
        pub end_world_min: Option<f64>,
        /// Đúng nếu giờ cuối lấy từ giờ đầu cảnh kế tiếp trên cùng dòng theo thứ tự kể.
        pub end_inferred: bool,
        /// Trống khi liên kết đến lịch đã bỏ; phút thế giới vẫn được giữ.
        pub calendar_id: Option<Uuid>,
    }

    /// Mức xác nhận của vị trí sự kiện trên dòng thời gian.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum EventPlacement {
        /// Vị trí thử.
        Trial,
        /// Vị trí đã xác nhận.
        Confirmed,
    }

    /// Vị trí sự kiện trên dòng và các cảnh kể lại sự kiện.
    #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
    pub struct WorldEvent {
        /// ID sự kiện được đặt trên dòng.
        pub event_id: Uuid,
        /// Tiêu đề sự kiện.
        pub title: String,
        /// ID dòng thời gian của vị trí sự kiện.
        pub line_id: Uuid,
        /// Giờ đầu theo phút thế giới, nếu đã đặt.
        pub start_world_min: Option<f64>,
        /// Giờ cuối theo phút thế giới, nếu đã đặt.
        pub end_world_min: Option<f64>,
        /// Mức xác nhận của vị trí.
        pub placement: EventPlacement,
        /// ID các cảnh kể lại sự kiện.
        pub told_in: Vec<Uuid>,
    }

    /// Nhãn đã quy đổi; các thành phần số nguyên tùy theo lịch.
    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    pub struct Label {
        /// Nhãn hiển thị do lịch quy đổi.
        pub text: String,
        /// Các thành phần theo tên trong miền số nguyên MHT-01, nếu lịch cung cấp thêm ngoài nhãn.
        #[serde(
            default,
            deserialize_with = "deserialize_label_parts",
            skip_serializing_if = "Option::is_none"
        )]
        pub parts: Option<BTreeMap<String, i64>>,
    }

    fn deserialize_label_parts<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<BTreeMap<String, i64>>, D::Error> {
        let parts = Option::<BTreeMap<String, Number>>::deserialize(deserializer)?;
        parts
            .map(|parts| {
                parts
                    .into_iter()
                    .map(|(key, number)| {
                        let value = as_safe_integer(&number).ok_or_else(|| {
                            D::Error::custom("expected a safe integer for a label part")
                        })?;
                        Ok((key, value))
                    })
                    .collect()
            })
            .transpose()
    }

    /// Cổng đọc Lịch trong giao dịch do bên gọi giữ (Hợp đồng giao tiếp §6).
    ///
    /// Khi Lịch tắt, trả `contract.provider_off`. Bên đọc chỉ dùng thứ tự kể.
    pub trait CalendarProvider<Tx: ?Sized> {
        /// Đọc các dòng thời gian của nhánh.
        fn lines(&self, tx: &Tx, request: LinesRequest) -> Result<Vec<WorldLine>, AppError>;

        /// Nếu thiếu giờ cuối, dùng giờ đầu cảnh kế tiếp trên cùng dòng theo thứ tự kể
        /// và đặt `end_inferred`. Nếu vẫn thiếu thì giờ cuối là `null`.
        /// Bên cung cấp kiểm lô 1 đến 500 ID trước khi tra. Ngoài cận trả `input.invalid`.
        fn scene_times(
            &self,
            tx: &Tx,
            request: SceneTimesRequest,
        ) -> Result<Vec<SceneTime>, AppError>;

        /// Đọc sự kiện đã đặt trên dòng trong khoảng phút thế giới, kèm các cảnh kể lại.
        fn events_in_range(
            &self,
            tx: &Tx,
            request: EventsInRangeRequest,
        ) -> Result<Vec<WorldEvent>, AppError>;

        /// Quy đổi phút thế giới sang nhãn của lịch.
        fn format(&self, tx: &Tx, request: FormatRequest) -> Result<Label, AppError>;
    }
}
