//! Hợp đồng đọc `prop.v1` của Mệnh đề (M6).

/// Các kiểu và phương thức theo hợp đồng Mệnh đề v1.
pub mod v1 {
    use std::ops::RangeInclusive;

    use serde::{Deserialize, Serialize};
    use uuid::Uuid;

    use crate::common::error::AppError;
    use crate::common::id::{ChapterId, ContextId};
    use crate::contracts::invalid_field;

    // Đối chiếu với `prop.v1.toml` trong bộ thử hợp đồng.
    pub(crate) const PAGE_LIMIT: RangeInclusive<u32> = 1..=500;

    /// Kiểm cỡ trang, dùng chung cho bản thật và bản giả.
    pub(crate) fn validate_page_limit(limit: u32) -> Result<(), AppError> {
        if PAGE_LIMIT.contains(&limit) {
            return Ok(());
        }
        Err(invalid_field(
            "limit",
            if limit == 0 { "invalid" } else { "too_large" },
            format!(
                "limit must be {} to {}",
                PAGE_LIMIT.start(),
                PAGE_LIMIT.end()
            ),
        ))
    }

    /// Lô ID trong cùng nhánh, tính cả ID lặp.
    #[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct PropositionsGetRequest {
        /// Nhánh chứa các mệnh đề.
        pub context_id: ContextId,
        /// 1–500 ID.
        pub ids: Vec<Uuid>,
    }

    /// Mệnh đề đang mở hay đã đóng.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum Status {
        /// Đang mở.
        Open,
        /// Tác giả đã đóng.
        Closed,
    }

    /// Mệnh đề bắt đầu ở đâu. Tập mã còn tăng nên mã lạ đọc vào [`StartKind::Other`].
    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum StartKind {
        /// Ở «Nền», trước Chương đầu. Khi đó [`Start`] trống cả hai ID.
        BeforeStory,
        /// Ở một Chương.
        Chapter,
        /// Ở một cảnh đang có chỗ kể.
        Scene,
        /// Ở một cảnh chưa thuộc Chương nào.
        Unplaced,
        /// Mã của phiên bản sau. Bên đọc coi như chưa có chỗ kể.
        #[serde(untagged)]
        Other(String),
    }

    /// Chỗ bắt đầu theo thứ tự kể hiện hành.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
    pub struct Start {
        /// Chương đang chứa cảnh, không có thì là Chương đã lưu. Trống khi bắt đầu ở «Nền».
        pub chapter_id: Option<ChapterId>,
        /// Trống khi bắt đầu ở «Nền», ở Chương hoặc Timeline tắt.
        pub scene_id: Option<Uuid>,
    }

    /// Phiên bản hiện hành của một đáp án.
    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    pub struct Answer {
        /// ID giữ nguyên qua các phiên bản.
        pub answer_id: Uuid,
        /// Chữ của phiên bản hiện hành.
        pub text: String,
        /// Là đáp án cuối, tức sự thật của mệnh đề.
        pub is_final: bool,
        /// Hồ sơ mà đáp án lấy tên.
        pub profile_id: Option<Uuid>,
    }

    /// Một vai của một người tham gia.
    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    pub struct Participant {
        /// Hồ sơ hiện hành sau gộp.
        pub profile_id: Uuid,
        /// Mã theo `[m06.prop] participant_role`.
        pub role: String,
    }

    /// Vòng đời còn đọc được của mệnh đề.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum Lifecycle {
        /// Đang dùng.
        Active,
        /// Ở Lưu trữ.
        Archived,
    }

    /// Thẻ của một mệnh đề.
    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    pub struct PropositionCard {
        /// ID mệnh đề.
        pub id: Uuid,
        /// Câu hỏi.
        pub question: String,
        /// Đang mở hay đã đóng.
        pub status: Status,
        /// Loại chỗ bắt đầu.
        pub start_kind: StartKind,
        /// Chỗ bắt đầu.
        pub start: Start,
        /// Đáp án theo giờ tạo rồi ID.
        pub answers: Vec<Answer>,
        /// Vai theo ID hồ sơ rồi mã.
        pub participants: Vec<Participant>,
        /// Số lượt đang bật và không mất cảnh.
        pub turn_count: u32,
        /// Vòng đời.
        pub lifecycle: Lifecycle,
    }

    /// Mỗi danh sách theo thứ tự gặp đầu, không lặp ID.
    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    pub struct PropositionsGetResult {
        /// Thẻ đọc được.
        pub propositions: Vec<PropositionCard>,
        /// ID không có trong nhánh.
        pub missing: Vec<Uuid>,
    }

    /// Tìm mệnh đề đang dùng. Mọi điều kiện có giá trị đều phải đúng.
    #[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct PropositionsQueryRequest {
        /// Nhánh cần tìm.
        pub context_id: ContextId,
        /// Chữ trong câu hỏi hoặc đáp án hiện hành, so không dấu.
        pub text: Option<String>,
        /// Hồ sơ có liên quan, có thể là ID đã gộp.
        pub profile_id: Option<Uuid>,
        /// Đang mở hay đã đóng.
        pub status: Option<Status>,
        /// Chương đầu của khoảng có lượt.
        pub from_chapter_id: Option<ChapterId>,
        /// Chương cuối của khoảng, tính cả Chương đó.
        pub to_chapter_id: Option<ChapterId>,
        /// Con trỏ `next` của trang trước.
        pub after: Option<String>,
        /// Cỡ trang, 1–500.
        pub limit: u32,
    }

    /// Chỗ chứa chữ khớp.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum MatchField {
        /// Câu hỏi.
        Question,
        /// Một đáp án.
        Answer,
    }

    /// Một chỗ khớp với `text`.
    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    pub struct TextMatch {
        /// Khớp ở câu hỏi hay đáp án.
        pub field: MatchField,
        /// Có giá trị khi khớp ở đáp án.
        pub answer_id: Option<Uuid>,
        /// Trọn câu hỏi hoặc đáp án.
        pub text: String,
        /// Khớp cả dấu, không phân biệt hoa thường.
        pub exact: bool,
    }

    /// Một mệnh đề tìm được.
    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    pub struct PropositionHit {
        /// ID mệnh đề.
        pub id: Uuid,
        /// Câu hỏi.
        pub question: String,
        /// Câu hỏi trước rồi tới đáp án. Trống khi không tìm theo chữ.
        pub matches: Vec<TextMatch>,
    }

    /// Một trang theo giờ tạo rồi ID.
    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    pub struct PropositionPage {
        /// Các mệnh đề của trang.
        pub hits: Vec<PropositionHit>,
        /// Con trỏ của trang sau, trống khi hết.
        pub next: Option<String>,
    }

    /// Hỏi ai đang giữ điều gì. Trống cả hai chỗ kể là cuối truyện.
    #[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct AnswersAtRequest {
        /// Nhánh quy định thứ tự kể.
        pub context_id: ContextId,
        /// Mệnh đề cần đọc.
        pub proposition_id: Uuid,
        /// Tính tới hết Chương này khi không có cảnh.
        pub chapter_id: Option<ChapterId>,
        /// Tính tới hết cảnh này.
        pub scene_id: Option<Uuid>,
    }

    /// Nhãn của một người, theo thứ tự ưu tiên ở Bất biến 11 của P-M67.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum Label {
        /// Biết có câu hỏi, chưa giữ điều gì.
        Unknown,
        /// Nghi điều đúng.
        DoubtRight,
        /// Nghi điều sai.
        DoubtWrong,
        /// Nghi, mệnh đề chưa có đáp án cuối.
        DoubtUndetermined,
        /// Giữ một điều, mệnh đề chưa có đáp án cuối.
        Undetermined,
        /// Đúng nhờ căn cứ sai.
        RightForWrongReason,
        /// Chỉ biết đáp án nào không phải.
        Partial,
        /// Biết sự thật.
        Known,
        /// Tin sai cứng.
        HardWrong,
        /// Tin sai.
        Wrong,
    }

    /// Loại điều đang giữ.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum HeldKind {
        /// Chưa giữ điều gì.
        None,
        /// Giữ một đáp án.
        Answer,
        /// Giữ sự thật, không gắn với một đáp án.
        Truth,
    }

    /// Một người biết có câu hỏi. Người chưa biết thì không có dòng.
    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    pub struct AnswerAt {
        /// Trống là Độc giả.
        pub profile_id: Option<Uuid>,
        /// Kết quả so với đáp án cuối.
        pub label: Label,
        /// Loại điều đang giữ.
        pub held: HeldKind,
        /// Chỉ có khi `held` là `answer`.
        pub answer_id: Option<Uuid>,
        /// Đang giữ «không phải đáp án đó». Chỉ có khi `held` là `answer`.
        pub negated: Option<bool>,
    }

    /// Cổng đọc Mệnh đề trong giao dịch do bên gọi giữ (Hợp đồng giao tiếp §6).
    ///
    /// Khi `wiki.prop` hoặc `wiki.prof` tắt ở Truyện, trả `contract.provider_off`. Timeline tắt
    /// thì vẫn đọc được, chỗ kể trả theo Chương. Nhánh không thuộc Truyện trả `input.invalid`.
    pub trait PropositionProvider<Tx: ?Sized> {
        /// Đọc thẻ theo ID, kể cả ở Lưu trữ. Ngoài 1–500 ID trả `input.invalid`.
        fn propositions_get(
            &self,
            tx: &Tx,
            request: PropositionsGetRequest,
        ) -> Result<PropositionsGetResult, AppError>;

        /// Tìm mệnh đề đang dùng. Chữ trống, con trỏ sai, cỡ trang ngoài 1–500 hoặc khoảng ngược
        /// trả `input.invalid`; Chương ở Lưu trữ hay ngoài nhánh trả `notfound.object`.
        fn propositions_query(
            &self,
            tx: &Tx,
            request: PropositionsQueryRequest,
        ) -> Result<PropositionPage, AppError>;

        /// Ai đang giữ điều gì tới hết chỗ kể được hỏi. Chỗ không có vị trí hoặc trước điểm bắt đầu
        /// trả `input.invalid`; Timeline tắt mà có cảnh trả `module.off`; thiếu mệnh đề trả
        /// `notfound.object`.
        fn answers_at(&self, tx: &Tx, request: AnswersAtRequest)
        -> Result<Vec<AnswerAt>, AppError>;
    }
}
