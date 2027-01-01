//! Hợp đồng đọc `lich.v1` của Lịch (M5).

/// Các kiểu và phương thức theo hợp đồng Lịch v1.
pub mod v1 {
    use std::collections::BTreeMap;

    use serde::{Deserialize, Deserializer, Serialize, de::Error};
    use serde_json::Number;
    use ts_rs::TS;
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

    /// ID sự kiện cần tra giờ trong nhánh, từ 1 đến 500 ID mỗi lô.
    #[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct EventsGetRequest {
        /// Nhánh chứa các sự kiện.
        pub context_id: ContextId,
        /// Danh sách từ 1 đến 500 ID sự kiện.
        pub event_ids: Vec<Uuid>,
    }

    /// Dạng của nhãn.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
    #[ts(export)]
    #[serde(rename_all = "snake_case")]
    pub enum LabelStyle {
        /// Đủ thứ, can chi, mùa, tuần của lịch.
        #[default]
        Full,
        /// Chỉ số và tên của các bậc, luôn có năm.
        Short,
    }

    /// Lịch, giá trị phút thế giới cần quy đổi và dạng nhãn. Thiếu cả ba trường tùy chọn thì nhãn
    /// đủ mọi bậc.
    #[derive(Clone, Debug, PartialEq, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct FormatRequest {
        /// ID lịch dùng để quy đổi.
        pub calendar_id: Uuid,
        /// Giá trị phút thế giới cần quy đổi.
        pub world_min: f64,
        /// Bậc nhỏ nhất cần hiện, là bậc nhập được của chính lịch này. Không gửi cùng
        /// `length_min`.
        #[serde(default)]
        pub min_level: Option<String>,
        /// Độ dài của mốc, theo phút: nhãn dừng ở bậc nhỏ nhất dài ít nhất bằng nó. Từ một phút
        /// trở xuống là mốc chính xác.
        #[serde(default)]
        pub length_min: Option<f64>,
        /// Dạng nhãn, thiếu là đầy đủ.
        #[serde(default)]
        pub style: Option<LabelStyle>,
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
        /// Độ dài, theo phút, của bậc nhỏ nhất đã nhập ở mốc đầu: chỉ có ngày thì 1.440. Trống là
        /// chính xác tới phút hoặc chưa có giờ.
        #[serde(default)]
        pub start_length_min: Option<f64>,
        /// Như trên, cho giờ cuối đã đặt hoặc suy ra.
        #[serde(default)]
        pub end_length_min: Option<f64>,
        /// Điểm xếp trên trục thế giới, trống khi chưa có giờ. Xếp theo điểm này rồi theo thứ tự
        /// kể: cảnh chỉ ghi tới ngày đứng ngay sau cảnh cùng ngày kể trước nó.
        #[serde(default)]
        pub axis_world_min: Option<f64>,
        /// Đúng nếu giờ cuối lấy từ giờ đầu cảnh kế tiếp trên cùng dòng theo thứ tự kể.
        pub end_inferred: bool,
        /// Trống khi liên kết đến lịch đã bỏ; phút thế giới vẫn được giữ.
        pub calendar_id: Option<Uuid>,
        /// Đúng nếu lịch của cảnh đã bỏ. Sai khi cảnh chưa từng theo lịch nào hoặc chưa có giờ.
        #[serde(default)]
        pub calendar_link_hidden: bool,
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
        /// Độ dài, theo phút, của bậc nhỏ nhất đã nhập ở giờ đầu: chỉ biết năm thì là cả năm đó.
        /// Trống là chính xác tới phút hoặc chưa có giờ.
        #[serde(default)]
        pub start_length_min: Option<f64>,
        /// Như trên, cho giờ cuối đã đặt.
        #[serde(default)]
        pub end_length_min: Option<f64>,
        /// Mức xác nhận của vị trí.
        pub placement: EventPlacement,
        /// ID các cảnh kể lại sự kiện.
        pub told_in: Vec<Uuid>,
    }

    /// Trạng thái còn đọc được của sự kiện.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(rename_all = "lowercase")]
    pub enum Lifecycle {
        /// Đang dùng.
        Active,
        /// Đang ở Lưu trữ.
        Archived,
    }

    /// Giờ đã xác nhận của sự kiện trên dòng chính.
    #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
    pub struct EventTime {
        /// ID sự kiện.
        pub event_id: Uuid,
        /// Trạng thái của sự kiện, bên đọc tự quyết hiện hay ẩn.
        pub lifecycle: Lifecycle,
        /// Giờ đầu theo phút thế giới. Trống khi sự kiện chưa có giờ xác nhận.
        pub start_world_min: Option<f64>,
        /// Giờ cuối theo phút thế giới, nếu đã đặt.
        pub end_world_min: Option<f64>,
        /// Độ dài, theo phút, của bậc nhỏ nhất đã nhập ở giờ đầu: chỉ biết năm thì là cả năm đó.
        /// Trống là chính xác tới phút hoặc chưa có giờ.
        #[serde(default)]
        pub start_length_min: Option<f64>,
        /// Như trên, cho giờ cuối đã đặt.
        #[serde(default)]
        pub end_length_min: Option<f64>,
    }

    /// Mỗi danh sách theo thứ tự gặp đầu, không lặp ID.
    #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
    pub struct EventsGetResult {
        /// Các sự kiện tìm thấy trong nhánh.
        pub events: Vec<EventTime>,
        /// ID không phải sự kiện của nhánh, hoặc đã xóa.
        pub missing: Vec<Uuid>,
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

        /// Nếu thiếu giờ cuối, dùng giờ đầu của cảnh liền sau theo thứ tự kể và đặt
        /// `end_inferred`, chỉ khi cảnh đó đã có giờ đầu, cùng dòng, không sớm hơn và cách không
        /// quá ngưỡng của Truyện. Hai mốc chồng nhau mà có mốc chưa ghi tới phút thì chưa rõ trước
        /// sau. Không thì giờ cuối là `null`.
        /// Bên cung cấp kiểm lô 1 đến 500 ID trước khi tra. Ngoài cận trả `input.invalid`.
        fn scene_times(
            &self,
            tx: &Tx,
            request: SceneTimesRequest,
        ) -> Result<Vec<SceneTime>, AppError>;

        /// Đọc sự kiện đang dùng đã xác nhận trên dòng, có khoảng giờ chạm khoảng hỏi (tính cả
        /// hai đầu), kèm các cảnh đang dùng kể lại. Dòng lạ trả `notfound.object`, cận đầu lớn
        /// hơn cận cuối trả `input.invalid`.
        fn events_in_range(
            &self,
            tx: &Tx,
            request: EventsInRangeRequest,
        ) -> Result<Vec<WorldEvent>, AppError>;

        /// Đọc giờ theo ID, kể cả sự kiện ở Lưu trữ. Bên cung cấp kiểm lô 1 đến 500 ID
        /// trước khi tra. Ngoài cận trả `input.invalid`.
        fn events_get(
            &self,
            tx: &Tx,
            request: EventsGetRequest,
        ) -> Result<EventsGetResult, AppError>;

        /// Quy đổi phút thế giới sang nhãn của lịch. Lịch ở Lưu trữ trả `notfound.archived`; gửi cả
        /// `min_level` lẫn `length_min`, bậc lạ hoặc độ dài sai trả `input.invalid`.
        fn format(&self, tx: &Tx, request: FormatRequest) -> Result<Label, AppError>;
    }
}
