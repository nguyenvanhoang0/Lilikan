//! Hợp đồng IPC bảng câu trả lời và điểm đóng.
use super::*;
use std::collections::BTreeSet;

/// Điều một người đang giữ.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PropHeld {
    /// Chưa giữ điều gì.
    Unknown,
    /// Biết sự thật, theo mọi đáp án cuối.
    Truth,
    /// Giữ một đáp án.
    Answer {
        /// ID đáp án.
        answer_id: Uuid,
        /// Giữ «Không phải X».
        negated: bool,
    },
}

impl From<prop::Held> for PropHeld {
    fn from(held: prop::Held) -> Self {
        match held {
            prop::Held::Unknown => Self::Unknown,
            prop::Held::Truth => Self::Truth,
            prop::Held::Answer(a) => Self::Answer {
                answer_id: a.answer_id,
                negated: a.negated,
            },
        }
    }
}

/// Một điều đang giữ.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropBelief {
    /// ID đáp án.
    pub answer_id: Uuid,
    /// Giữ «Không phải X».
    pub negated: bool,
    /// Mức tin.
    pub level: PropLevel,
    /// Căn cứ.
    pub basis: PropBasis,
}

impl From<prop::Belief> for PropBelief {
    fn from(b: prop::Belief) -> Self {
        Self {
            answer_id: b.answer.answer_id,
            negated: b.answer.negated,
            level: b.level.into(),
            basis: b.basis.into(),
        }
    }
}

/// Một ô của bảng: một người sau một bước kể.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropCell {
    /// Nhãn của ô.
    pub verdict: PropVerdict,
    /// Điều đang giữ trong lòng, là điều đại diện khi giữ nhiều điều.
    pub held: PropHeld,
    /// Mọi điều đang giữ, theo thứ tự nhận. Khi `held` là `truth` thì chỉ gồm điều giữ thêm.
    pub beliefs: Vec<PropBelief>,
    /// Số đáp án cuối đã biết, 0 khi chỉ biết ai không phải.
    pub known_count: usize,
    /// Số đáp án cuối của mệnh đề.
    pub total_count: usize,
    /// Mức tin, vắng khi chưa giữ điều gì.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub level: Option<PropLevel>,
    /// Căn cứ, vắng khi chưa giữ điều gì.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub basis: Option<PropBasis>,
    /// Điều thể hiện ra, chỉ có khi khác điều đang giữ.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub shown: Option<PropHeld>,
}

/// Nhãn lời nói của một người trong lượt.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropStatement {
    /// Người nói.
    pub speaker: PropSubject,
    /// Loại lời nói.
    pub kind: PropStatementKind,
    /// Chủ ý, trống khi lượt không có ngụ ý sai.
    pub implied: Option<PropImplied>,
}

/// Một bước kể.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropStep {
    /// ID lượt, trống ở bước cuối gom các ngụ ý từ mệnh đề khác.
    pub turn_id: Option<Uuid>,
    /// Lời nói trong lượt.
    pub statements: Vec<PropStatement>,
    /// Ô theo đúng thứ tự `people` của bảng.
    pub cells: Vec<PropCell>,
}

/// Yêu cầu đọc bảng câu trả lời.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropTableGetReq {
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// ID mệnh đề.
    pub proposition_id: Uuid,
}

/// Kết quả đọc bảng câu trả lời.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropTableGetRes {
    /// Các cột: người tham gia, người xuất hiện thêm, rồi Độc giả.
    pub people: Vec<PropSubject>,
    /// Các bước theo thứ tự kể.
    pub steps: Vec<PropStep>,
}

/// Đọc bảng câu trả lời, được cả khi tắt Mệnh đề. Lỗi như `answer_table`.
pub fn prop_table_get(
    vault: &Vault,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    req: PropTableGetReq,
) -> Result<PropTableGetRes, AppError> {
    let table = vault.read_transaction(DbFile::Workspace, |tx| {
        prop::answer_table(tx, timeline, req.context_id, req.proposition_id)
    })?;
    Ok(PropTableGetRes {
        people: table.people.into_iter().map(Into::into).collect(),
        steps: table
            .steps
            .into_iter()
            .map(|step| PropStep {
                turn_id: step.turn_id,
                statements: step
                    .statements
                    .into_iter()
                    .map(|s| PropStatement {
                        speaker: s.speaker.into(),
                        kind: s.kind.into(),
                        implied: s.implied.map(Into::into),
                    })
                    .collect(),
                cells: step
                    .cells
                    .into_iter()
                    .map(|cell| PropCell {
                        verdict: cell.verdict.into(),
                        held: cell.held.into(),
                        beliefs: cell.beliefs.into_iter().map(Into::into).collect(),
                        known_count: cell.score.known,
                        total_count: cell.score.total,
                        level: cell.level.map(Into::into),
                        basis: cell.basis.map(Into::into),
                        shown: cell.pretends.then(|| cell.shown.into()),
                    })
                    .collect(),
            })
            .collect(),
    })
}

/// Chỗ đóng hoặc chỗ hỏi gợi ý. Bỏ trống cảnh là tính tới hết Chương.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropClosingPlace {
    /// Chương.
    pub chapter_id: ChapterId,
    /// Cảnh.
    pub scene_id: Option<Uuid>,
}

impl From<PropClosingPlace> for prop::ClosingPlace {
    fn from(at: PropClosingPlace) -> Self {
        Self {
            chapter_id: at.chapter_id,
            scene_id: at.scene_id,
        }
    }
}

/// Tùy chọn khi hỏi gợi ý và khi đóng, không lưu.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropClosingOptions {
    /// Tính Độc giả là thành viên.
    pub count_reader: bool,
    /// Tính người đúng nhờ căn cứ sai.
    pub count_lucky: bool,
}

impl From<PropClosingOptions> for prop::ClosingOptions {
    fn from(options: PropClosingOptions) -> Self {
        Self {
            count_reader: options.count_reader,
            count_lucky: options.count_lucky,
        }
    }
}

/// Nội dung một lần đóng có chỗ.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropClosing {
    /// Chương đóng.
    pub chapter_id: Option<ChapterId>,
    /// Cảnh đóng, trống là hết Chương.
    pub scene_id: Option<Uuid>,
    /// Kiểu đóng.
    pub kind: PropClosingKind,
    /// ID các đáp án cuối lúc đóng.
    #[ts(type = "Array<string>")]
    pub final_answer_ids: BTreeSet<Uuid>,
    /// Giờ đóng.
    pub closed_utc_ms: UtcMs,
}

/// Bản ghi đóng để Hoàn tác. Mệnh đề đang mở không có bản ghi (`null`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropClosingRecord {
    /// Trống khi mệnh đề đóng mà không ghi chỗ.
    pub placed: Option<PropClosing>,
}

impl From<prop::ClosingRecord> for PropClosingRecord {
    fn from(record: prop::ClosingRecord) -> Self {
        Self {
            placed: match record {
                prop::ClosingRecord::Unplaced => None,
                prop::ClosingRecord::Placed(c) => Some(PropClosing {
                    chapter_id: c.chapter,
                    scene_id: c.scene,
                    kind: c.kind.into(),
                    final_answer_ids: c.final_answers,
                    closed_utc_ms: c.closed_at,
                }),
            },
        }
    }
}
impl From<PropClosingRecord> for prop::ClosingRecord {
    fn from(record: PropClosingRecord) -> Self {
        record.placed.map_or(Self::Unplaced, |c| {
            Self::Placed(prop::Closing {
                chapter: c.chapter_id,
                scene: c.scene_id,
                kind: c.kind.into(),
                final_answers: c.final_answer_ids,
                closed_at: c.closed_utc_ms,
            })
        })
    }
}

/// Trạng thái của mệnh đề đã đóng.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropClosingState {
    /// Bản ghi đóng, Chương là Chương hiện hành của cảnh.
    pub record: PropClosingRecord,
    /// Lượt đứng sau chỗ đóng nên không tính, theo thứ tự kể.
    pub ignored_turn_ids: Vec<Uuid>,
    /// Người còn tin sai tại chỗ đóng.
    pub still_wrong: Vec<PropSubject>,
    /// Lý do cần mở lại, rỗng khi không cần.
    pub reopen: Vec<PropReopenReason>,
}

/// Yêu cầu đọc điểm đóng.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropClosingGetReq {
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// ID mệnh đề.
    pub proposition_id: Uuid,
}

/// Kết quả đọc điểm đóng.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropClosingGetRes {
    /// Trống khi mệnh đề đang mở.
    pub closing: Option<PropClosingState>,
}

/// Đọc trạng thái đóng, được cả khi tắt Mệnh đề. Lỗi như `closing_state`.
pub fn prop_closing_get(
    vault: &Vault,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    req: PropClosingGetReq,
) -> Result<PropClosingGetRes, AppError> {
    let state = vault.read_transaction(DbFile::Workspace, |tx| {
        prop::closing_state(tx, timeline, req.context_id, req.proposition_id)
    })?;
    Ok(PropClosingGetRes {
        closing: state.map(|s| PropClosingState {
            record: s.record.into(),
            ignored_turn_ids: s.ignored_turns,
            still_wrong: s.still_wrong.into_iter().map(Into::into).collect(),
            reopen: s.reopen.into_iter().map(Into::into).collect(),
        }),
    })
}

/// Người chưa đủ điều kiện đóng.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropLacking {
    /// Người.
    pub subject: PropSubject,
    /// Mức: `wrong` hoặc `unknown`.
    pub grade: PropGrade,
}

/// Gợi ý đóng tại một chỗ.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum PropClosingSuggestion {
    /// Chưa có đáp án cuối hoặc chưa có thành viên.
    Unavailable,
    /// Chưa nên đóng.
    Open {
        /// Người còn sai hoặc chưa biết, theo thứ tự cột của bảng.
        lacking: Vec<PropLacking>,
    },
    /// Đủ điều kiện đóng.
    Close {
        /// Kiểu nên đóng.
        kind: PropClosingKind,
    },
}

/// Yêu cầu gợi ý đóng.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropClosingSuggestReq {
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// ID mệnh đề.
    pub proposition_id: Uuid,
    /// Chỗ định đóng.
    pub place: PropClosingPlace,
    /// Tính Độc giả là thành viên.
    pub count_reader: bool,
    /// Tính người đúng nhờ căn cứ sai.
    pub count_lucky: bool,
}

/// Kết quả gợi ý đóng.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropClosingSuggestRes {
    /// Gợi ý.
    pub suggestion: PropClosingSuggestion,
}

/// Gợi ý đóng tại một chỗ, không ghi gì. Lỗi như `suggest_closing`.
pub fn prop_closing_suggest(
    vault: &Vault,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    req: PropClosingSuggestReq,
) -> Result<PropClosingSuggestRes, AppError> {
    let options = prop::ClosingOptions {
        count_reader: req.count_reader,
        count_lucky: req.count_lucky,
    };
    let (ctx, id) = (req.context_id, req.proposition_id);
    let suggestion = vault.read_transaction(DbFile::Workspace, |tx| {
        prop::suggest_closing(tx, timeline, ctx, id, req.place.into(), options)
    })?;
    Ok(PropClosingSuggestRes {
        suggestion: match suggestion {
            prop::ClosingSuggestion::Unavailable => PropClosingSuggestion::Unavailable,
            prop::ClosingSuggestion::Open(people) => PropClosingSuggestion::Open {
                lacking: people
                    .into_iter()
                    .map(|(who, grade)| PropLacking {
                        subject: who.into(),
                        grade: grade.into(),
                    })
                    .collect(),
            },
            prop::ClosingSuggestion::Close(kind) => {
                PropClosingSuggestion::Close { kind: kind.into() }
            }
        },
    })
}

/// Yêu cầu đóng mệnh đề.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropCloseReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// ID mệnh đề.
    pub proposition_id: Uuid,
    /// Chỗ đóng.
    pub at: PropClosingPlace,
    /// Kiểu đóng.
    pub kind: PropClosingKind,
    /// Tùy chọn đã dùng khi hỏi gợi ý.
    pub options: PropClosingOptions,
}

/// Kết quả đóng mệnh đề.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropCloseRes {
    /// Bản ghi sau thao tác, trống khi đang mở. Gửi lại ở `seen` khi Hoàn tác.
    pub current: Option<PropClosingRecord>,
}

/// Đóng tại một chỗ. Lỗi và quy tắc gửi lại như `close_proposition`.
pub fn prop_close(
    vault: &Vault,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    req: PropCloseReq,
    now: UtcMs,
) -> Result<PropCloseRes, AppError> {
    let current = prop::closings::close(
        vault,
        timeline,
        (req.context_id, req.proposition_id),
        req.at.into(),
        req.kind.into(),
        req.options.into(),
        now,
    )?
    .current;
    Ok(PropCloseRes {
        current: current.map(Into::into),
    })
}

/// Yêu cầu mở lại mệnh đề.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropReopenReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// ID mệnh đề.
    pub proposition_id: Uuid,
}

/// Kết quả mở lại mệnh đề.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropReopenRes {
    /// Bản ghi sau thao tác, trống khi đang mở. Gửi lại ở `seen` khi Hoàn tác.
    pub current: Option<PropClosingRecord>,
}

/// Bỏ điểm đóng. Lỗi như `reopen_proposition`.
pub fn prop_reopen(vault: &Vault, req: PropReopenReq) -> Result<PropReopenRes, AppError> {
    let current = prop::closings::reopen(vault, req.context_id, req.proposition_id)?.current;
    Ok(PropReopenRes {
        current: current.map(Into::into),
    })
}

/// Yêu cầu giữ đóng.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropClosingKeepReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// ID mệnh đề.
    pub proposition_id: Uuid,
}

/// Kết quả giữ đóng.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropClosingKeepRes {
    /// Bản ghi sau thao tác, trống khi đang mở. Gửi lại ở `seen` khi Hoàn tác.
    pub current: Option<PropClosingRecord>,
}

/// Giữ đóng sau khi đáp án cuối đổi. Lỗi như `keep_closed`.
pub fn prop_closing_keep(
    vault: &Vault,
    req: PropClosingKeepReq,
) -> Result<PropClosingKeepRes, AppError> {
    let current = prop::closings::keep(vault, req.context_id, req.proposition_id)?.current;
    Ok(PropClosingKeepRes {
        current: current.map(Into::into),
    })
}

/// Yêu cầu hoàn tác đóng, mở lại hay giữ đóng.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropClosingRestoreReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// ID mệnh đề.
    pub proposition_id: Uuid,
    /// Bản ghi đọc được trước thao tác, trống khi lúc đó đang mở.
    pub previous: Option<PropClosingRecord>,
    /// `current` mà thao tác đó đã trả.
    pub seen: Option<PropClosingRecord>,
}

/// Kết quả hoàn tác đóng, mở lại hay giữ đóng.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropClosingRestoreRes {
    /// Bản ghi sau thao tác, trống khi đang mở. Gửi lại ở `seen` khi Hoàn tác.
    pub current: Option<PropClosingRecord>,
}

/// Đặt lại trạng thái đóng trước thao tác. Lỗi và quy tắc gửi lại như `restore_closing`.
pub fn prop_closing_restore(
    vault: &Vault,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    req: PropClosingRestoreReq,
) -> Result<PropClosingRestoreRes, AppError> {
    let current = prop::closings::restore(
        vault,
        timeline,
        (req.context_id, req.proposition_id),
        req.previous.map(Into::into),
        req.seen.map(Into::into),
    )?
    .current;
    Ok(PropClosingRestoreRes {
        current: current.map(Into::into),
    })
}
