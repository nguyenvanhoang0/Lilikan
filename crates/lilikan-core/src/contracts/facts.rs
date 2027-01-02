//! Hợp đồng đọc `moc.v1` của Dữ kiện theo mốc (M7).

/// Các kiểu và phương thức theo hợp đồng Dữ kiện theo mốc v1.
pub mod v1 {
    use serde::{Deserialize, Deserializer, Serialize, de::Error};
    use serde_json::{Number, Value};
    use uuid::Uuid;

    use crate::common::error::AppError;
    use crate::common::id::{ChapterId, ContextId};
    use crate::contracts::as_safe_integer;

    /// Pha tương đối với đơn vị kể được chọn.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum Phase {
        /// Đơn vị liền trước.
        Before,
        /// Chính đơn vị đó.
        During,
        /// Đơn vị liền sau.
        After,
    }

    /// Một thuộc tính tại một đơn vị kể. Đúng một trong `chapter_id`, `scene_id` có giá trị.
    #[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct StateAtRequest {
        /// Nhánh quy định thứ tự kể.
        pub context_id: ContextId,
        /// Hồ sơ cần tra, có thể là ID đã gộp.
        pub profile_id: Uuid,
        /// Mã thuộc tính.
        pub attribute_code: String,
        /// Chương, tính trọn: tại Chương là tới hết Chương, trước và sau là hai đơn vị kề nó.
        pub chapter_id: Option<ChapterId>,
        /// Cảnh.
        pub scene_id: Option<Uuid>,
        /// Tra trước, tại hoặc sau Chương hay cảnh đó.
        pub phase: Phase,
    }

    /// Chuỗi bản ghi của một hồ sơ.
    #[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct FactHistoryRequest {
        /// Nhánh quy định thứ tự kể.
        pub context_id: ContextId,
        /// Hồ sơ cần đọc, có thể là ID đã gộp.
        pub profile_id: Uuid,
        /// Trống thì đọc mọi thuộc tính.
        pub attribute_code: Option<String>,
    }

    /// Cách tìm giá trị trong khoảng.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum QueryMode {
        /// Mỗi đoạn liền nhau cùng giá trị là một kết quả.
        Sometime,
        /// Chỉ nhận giá trị giữ nguyên suốt khoảng.
        Throughout,
        /// Mỗi đơn vị đổi sang giá trị mới là một kết quả.
        Changed,
    }

    /// Tìm hồ sơ theo một thuộc tính trong khoảng, tính cả hai đầu.
    /// Mỗi đầu có đúng một ID: Chương hoặc cảnh.
    #[derive(Clone, Debug, PartialEq, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct StatesQueryRequest {
        /// Nhánh quy định thứ tự kể.
        pub context_id: ContextId,
        /// Mã thuộc tính.
        pub attribute_code: String,
        /// Trống là mọi giá trị. So JSON có phân biệt kiểu: `1`, `1.0` và `true` khác nhau.
        pub value: Option<Value>,
        /// Chương đầu, tính từ đơn vị đầu của nó.
        pub from_chapter_id: Option<ChapterId>,
        /// Cảnh đầu.
        pub from_scene_id: Option<Uuid>,
        /// Chương cuối, tính tới hết đơn vị cuối của nó.
        pub to_chapter_id: Option<ChapterId>,
        /// Cảnh cuối.
        pub to_scene_id: Option<Uuid>,
        /// Cách tìm.
        pub mode: QueryMode,
    }

    /// Bốn kết quả của lượt tra tại mốc.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum StateStatus {
        /// Có đúng một giá trị chắc chắn.
        Value,
        /// Chưa đủ căn cứ, xem `reason`.
        Undetermined,
        /// Có hai giá trị khác nhau cùng chắc chắn.
        Conflict,
        /// Không có bản ghi nào phủ mốc.
        Empty,
    }

    /// Vì sao chưa xác định được giá trị.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum UndeterminedReason {
        /// Chương hoặc cảnh làm biên không còn vị trí.
        BoundaryMissing,
        /// Biên ghi là chưa rõ.
        UncertainBoundary,
        /// Tác giả ghi là chưa quyết.
        AuthorUndecided,
    }

    /// Giá trị tại một đơn vị kể kèm căn cứ.
    #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
    pub struct StateAt {
        /// Kết quả tra.
        pub status: StateStatus,
        /// `null` khi `status` khác `value`.
        pub value: Value,
        /// Chỉ có khi `status` là `undetermined`.
        pub reason: Option<UndeterminedReason>,
        /// Mọi bản ghi đã xét, theo ID. Khoảng bị bản ghi «chỉ trong Chương này» đè lên thì không kể.
        pub fact_ids: Vec<Uuid>,
        /// Chỉ có ở trường nhiều điều: điều chắc chắn trước, rồi điều chưa rõ, mỗi nhóm theo mốc đầu.
        /// `status`, `value`, `reason` ở trên khi đó là của điều đầu.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub items: Option<Vec<StateItem>>,
        /// Giá trị chung ở hồ sơ, khi hồ sơ có ghi trường này. Trường nhiều điều: có với mọi `status`.
        /// Trường một giá trị: chỉ khi `status` là `empty` và không có `empty_after_remove`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub base: Option<Value>,
        /// Căn cứ có đầu ở Chương, cảnh đang Lưu trữ: đang tính từ đơn vị kể kế tiếp nên không chắc.
        /// Là một phần của `fact_ids`, kể cả của các điều trong `items`. Vắng là không có.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        pub uncertain_fact_ids: Vec<Uuid>,
        /// `status` là `empty` vì tác giả đã gỡ bản ghi phủ chỗ này, trong khi trước đó còn bản ghi khác
        /// đang dùng. Vắng là sai.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        pub empty_after_remove: bool,
    }

    /// Một điều của trường nhiều điều tại một đơn vị kể.
    #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
    pub struct StateItem {
        /// `value` hoặc `undetermined`.
        pub status: StateStatus,
        /// Điều đã ghi, có cả khi chưa chắc. `null` là tác giả chưa quyết.
        pub value: Value,
        /// Chỉ có khi `status` là `undetermined`.
        pub reason: Option<UndeterminedReason>,
        /// Các bản ghi cùng điều này, theo ID.
        pub fact_ids: Vec<Uuid>,
    }

    /// Cách xác định biên của một bản ghi.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum BoundMode {
        /// Theo Chương.
        Chapter,
        /// Theo cảnh.
        Scene,
        /// Chưa rõ.
        Unknown,
        /// Còn tiếp diễn, chỉ ở biên cuối.
        Ongoing,
    }

    /// Biên như tác giả đã ghi, không phụ thuộc vị trí hiện tại.
    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    pub struct Bound {
        /// Cách xác định biên.
        pub mode: BoundMode,
        /// Chỉ có khi `mode` là `chapter`.
        pub chapter_id: Option<ChapterId>,
        /// Chỉ có khi `mode` là `scene`.
        pub scene_id: Option<Uuid>,
    }

    /// Một bản ghi trong lịch sử của hồ sơ.
    #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
    pub struct FactItem {
        /// ID bản ghi.
        pub fact_id: Uuid,
        /// Mã thuộc tính.
        pub attribute_code: String,
        /// `null` là tác giả chưa quyết.
        pub value: Value,
        /// Biên đầu.
        pub start: Bound,
        /// Biên cuối, không thuộc khoảng.
        pub end: Bound,
        /// Trống khi biên đầu không có vị trí.
        #[serde(deserialize_with = "deserialize_optional_index")]
        pub start_index: Option<u64>,
        /// Trống khi biên cuối không có vị trí.
        #[serde(deserialize_with = "deserialize_optional_index")]
        pub end_index: Option<u64>,
        /// Bản ghi góp vào ít nhất một mốc Cần đối chiếu.
        pub conflicting: bool,
    }

    /// Một đoạn khớp, tính cả hai đầu.
    #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
    pub struct StateHit {
        /// Hồ sơ khớp.
        pub profile_id: Uuid,
        /// Giá trị trong đoạn.
        pub value: Value,
        /// Đơn vị kể đầu của đoạn.
        #[serde(deserialize_with = "deserialize_index")]
        pub from_index: u64,
        /// Đơn vị kể cuối của đoạn.
        #[serde(deserialize_with = "deserialize_index")]
        pub to_index: u64,
        /// Căn cứ của mọi đơn vị trong đoạn, theo ID, không lặp.
        pub fact_ids: Vec<Uuid>,
    }

    /// Kết quả tìm theo khoảng.
    #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
    pub struct StatesQueryResult {
        /// Xếp theo `from_index` rồi `profile_id`.
        pub hits: Vec<StateHit>,
        /// Hồ sơ có đơn vị chưa xác định hoặc Cần đối chiếu trong khoảng, theo ID.
        pub unresolved: Vec<Uuid>,
    }

    fn deserialize_index<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u64, D::Error> {
        index_from(&Number::deserialize(deserializer)?)
    }

    fn deserialize_optional_index<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<u64>, D::Error> {
        Option::<Number>::deserialize(deserializer)?
            .as_ref()
            .map(index_from)
            .transpose()
    }

    // Chỉ số kể bắt đầu từ 1 và nằm trong miền số nguyên MHT-01.
    fn index_from<E: Error>(number: &Number) -> Result<u64, E> {
        as_safe_integer(number)
            .and_then(|value| u64::try_from(value).ok())
            .filter(|value| *value > 0)
            .ok_or_else(|| E::custom("expected a positive safe integer for a narrative index"))
    }

    /// Cổng đọc Dữ kiện theo mốc trong giao dịch do bên gọi giữ (Hợp đồng giao tiếp §6).
    ///
    /// Khi `wiki.time` hoặc `tl.lin` tắt ở Truyện, trả `contract.provider_off`. Bên đọc ẩn phần
    /// theo mốc, dữ liệu giữ nguyên.
    ///
    /// Đơn vị kể không có đúng một ID trả `input.invalid`; ID không có vị trí trong nhánh trả
    /// `notfound.object`.
    pub trait FactsProvider<Tx: ?Sized> {
        /// Đọc giá trị của một thuộc tính tại một đơn vị kể.
        fn state_at(&self, tx: &Tx, request: StateAtRequest) -> Result<StateAt, AppError>;

        /// Đọc chuỗi bản ghi của một hồ sơ theo thứ tự kể hiện tại.
        fn fact_history(
            &self,
            tx: &Tx,
            request: FactHistoryRequest,
        ) -> Result<Vec<FactItem>, AppError>;

        /// Tìm hồ sơ theo giá trị trong khoảng. Đầu nằm sau cuối trả `input.invalid`.
        /// Hồ sơ đang Lưu trữ hoặc đã gộp vào hồ sơ khác không có trong kết quả.
        fn states_query(
            &self,
            tx: &Tx,
            request: StatesQueryRequest,
        ) -> Result<StatesQueryResult, AppError>;
    }
}
