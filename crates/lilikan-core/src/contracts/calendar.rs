//! Hợp đồng đọc `lich.v1` của Lịch (M5).

/// Các kiểu và phương thức theo hợp đồng Lịch v1.
pub mod v1 {
    use std::collections::BTreeMap;

    use serde::{Deserialize, Serialize};
    use uuid::Uuid;

    use crate::common::error::AppError;
    use crate::common::id::ContextId;

    /// Nhánh cần liệt kê dòng thời gian.
    #[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct LinesRequest {
        pub context_id: ContextId,
    }

    /// ID cảnh cần tra giờ trong nhánh, từ 1 đến 500 ID mỗi lô.
    #[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct SceneTimesRequest {
        pub context_id: ContextId,
        pub scene_ids: Vec<Uuid>,
    }

    /// Một dòng thời gian trong nhánh và hai cận phút thế giới nếu có.
    #[derive(Clone, Debug, PartialEq, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct EventsInRangeRequest {
        pub context_id: ContextId,
        pub line_id: Uuid,
        pub from_world_min: Option<f64>,
        pub to_world_min: Option<f64>,
    }

    /// Lịch và giá trị phút thế giới cần quy đổi.
    #[derive(Clone, Debug, PartialEq, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct FormatRequest {
        pub calendar_id: Uuid,
        pub world_min: f64,
    }

    /// Loại dòng thời gian theo hợp đồng đọc Lịch.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum WorldLineKind {
        Main,
        Auto,
        New,
        Rebirth,
    }

    /// Dòng thời gian và điểm rẽ từ dòng gốc, nếu có.
    #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
    pub struct WorldLine {
        pub id: Uuid,
        pub kind: WorldLineKind,
        pub name: Option<String>,
        pub from_line_id: Option<Uuid>,
        pub split_world_min: Option<f64>,
    }

    /// Giờ của cảnh theo phút thế giới, có thể suy ra giờ cuối.
    #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
    pub struct SceneTime {
        pub scene_id: Uuid,
        pub line_id: Option<Uuid>,
        pub start_world_min: Option<f64>,
        pub end_world_min: Option<f64>,
        pub end_inferred: bool,
        /// Trống khi liên kết đến lịch đã bỏ; phút thế giới vẫn được giữ.
        pub calendar_id: Option<Uuid>,
    }

    /// Mức xác nhận của vị trí sự kiện trên dòng thời gian.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum EventPlacement {
        Trial,
        Confirmed,
    }

    /// Vị trí sự kiện trên dòng và các cảnh kể lại sự kiện.
    #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
    pub struct WorldEvent {
        pub event_id: Uuid,
        pub title: String,
        pub line_id: Uuid,
        pub start_world_min: Option<f64>,
        pub end_world_min: Option<f64>,
        pub placement: EventPlacement,
        pub told_in: Vec<Uuid>,
    }

    /// Nhãn đã quy đổi; các thành phần số nguyên tùy theo lịch.
    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    pub struct Label {
        pub text: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub parts: Option<BTreeMap<String, i64>>,
    }

    /// Cổng đọc Lịch trong giao dịch do bên gọi giữ (Hợp đồng giao tiếp §6).
    ///
    /// Khi Lịch tắt, trả `contract.provider_off`. Bên đọc chỉ dùng thứ tự kể.
    pub trait CalendarProvider<Tx: ?Sized> {
        /// Đọc các dòng thời gian của nhánh.
        fn lines(&self, tx: &Tx, request: LinesRequest) -> Result<Vec<WorldLine>, AppError>;

        /// Nếu thiếu giờ cuối, dùng giờ đầu cảnh kế tiếp trên cùng dòng theo thứ tự kể
        /// và đặt `end_inferred`. Nếu vẫn thiếu thì giờ cuối là `null`.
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
