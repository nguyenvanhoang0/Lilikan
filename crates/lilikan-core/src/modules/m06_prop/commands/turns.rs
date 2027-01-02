//! Hợp đồng IPC lượt của mệnh đề.
use super::*;

/// Người nhận và phản ứng.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropRecipient {
    /// Người nhận.
    pub subject: PropSubject,
    /// Phản ứng, trống khi loại lượt không ghi phản ứng.
    pub reaction: Option<PropReaction>,
}

/// Đáp án mà lượt nói ra.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropSpokenAnswer {
    /// ID đáp án.
    pub answer_id: Uuid,
    /// Nói «Không phải X».
    pub negated: bool,
}

/// Mệnh đề khác và đáp án của nó mà người nghe hiểu ra.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropImplication {
    /// ID mệnh đề được ngụ ý.
    pub proposition_id: Uuid,
    /// ID đáp án.
    pub answer_id: Uuid,
}

/// Bộ trường tác giả gửi khi tạo và khi sửa lượt.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropTurnContent {
    /// Loại lượt.
    pub kind: PropTurnKind,
    /// Chỗ.
    pub place: PropPlace,
    /// Số thứ tự. Trống thì lõi tự xếp; Hoàn tác một lần dời thì gửi lại số cũ kèm chỗ cũ.
    #[ts(optional)]
    pub sort: Option<i64>,
    /// Người nói.
    pub from: Vec<PropSubject>,
    /// Người nhận.
    pub to: Vec<PropRecipient>,
    /// Đáp án được nói.
    pub answer: Option<PropSpokenAnswer>,
    /// Điều ngụ ý.
    pub implication: Option<PropImplication>,
    /// Câu đã nói, rỗng là không có.
    pub quote: String,
}

impl PropTurnContent {
    /// Chỗ sai dạng trả `input.invalid` (`location`). Phép kiểm còn lại ở `create_turn`.
    pub(super) fn parse(self) -> Result<prop::TurnContent, AppError> {
        Ok(prop::TurnContent {
            kind: self.kind.into(),
            place: self.place.parse("location")?,
            sort: self.sort,
            from: self.from.into_iter().map(Into::into).collect(),
            to: self.to.into_iter().map(Into::into).collect(),
            answer: self.answer.map(|a| prop::SpokenAnswer {
                answer_id: a.answer_id,
                negated: a.negated,
            }),
            implication: self.implication.map(|i| prop::Implication {
                proposition_id: i.proposition_id,
                answer_id: i.answer_id,
            }),
            quote: self.quote,
        })
    }
}

impl From<PropRecipient> for prop::Recipient {
    fn from(to: PropRecipient) -> Self {
        Self {
            subject: to.subject.into(),
            reaction: to.reaction.map(Into::into),
        }
    }
}

/// Đáp án ở đúng phiên bản lượt đã ghi.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropRecordedAnswer {
    /// ID đáp án.
    pub answer_id: Uuid,
    /// Phiên bản lúc nói.
    pub version: i64,
    /// Chữ lúc nói.
    pub text: String,
}

/// Điều ngụ ý ở đúng phiên bản đã ghi.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropRecordedImplication {
    /// ID mệnh đề được ngụ ý.
    pub proposition_id: Uuid,
    /// Đáp án của mệnh đề đó.
    pub answer: PropRecordedAnswer,
}

/// Trọn một lượt đã lưu, đủ để đặt lại nguyên hàng.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropTurn {
    /// ID lượt.
    pub turn_id: Uuid,
    /// Loại lượt.
    pub kind: PropTurnKind,
    /// Chỗ để hiện. Cảnh để trống khi Timeline tắt.
    pub place: PropPlace,
    /// Chỗ đang lưu, có cả khi Timeline tắt. Chỉ để gửi lại khi đặt thứ tự, sửa hay Hoàn tác,
    /// không hiện tên cảnh từ đây.
    pub stored_place: PropPlace,
    /// Số thứ tự trong mệnh đề.
    pub sort: i64,
    /// Người nói.
    pub from: Vec<PropSubject>,
    /// Người nhận.
    pub to: Vec<PropRecipient>,
    /// Đáp án được nói.
    pub answer: Option<PropRecordedAnswer>,
    /// Nói «Không phải X».
    pub answer_negated: bool,
    /// Điều ngụ ý.
    pub implication: Option<PropRecordedImplication>,
    /// Câu đã nói.
    pub quote: String,
    /// Đang tắt.
    pub hidden: bool,
    /// Mã mất chỗ đứng theo danh mục, `none` khi còn chỗ.
    pub orphan_code: String,
    /// Đã ẩn khỏi dải lượt mất cảnh.
    pub orphan_hidden: bool,
}

impl From<prop::RecordedAnswer> for PropRecordedAnswer {
    fn from(a: prop::RecordedAnswer) -> Self {
        Self {
            answer_id: a.id,
            version: a.version,
            text: a.text,
        }
    }
}
impl From<PropRecordedAnswer> for prop::RecordedAnswer {
    fn from(a: PropRecordedAnswer) -> Self {
        Self {
            id: a.answer_id,
            version: a.version,
            text: a.text,
        }
    }
}

impl From<prop::Turn> for PropTurn {
    fn from(t: prop::Turn) -> Self {
        Self {
            turn_id: t.id,
            kind: t.kind.into(),
            place: PropPlace {
                before_story: t.before_story,
                chapter_id: t.chapter,
                scene_id: t.scene,
            },
            stored_place: PropPlace {
                before_story: t.before_story,
                chapter_id: t.chapter,
                scene_id: t.stored_scene,
            },
            sort: t.sort,
            from: t.from.into_iter().map(Into::into).collect(),
            to: t
                .to
                .into_iter()
                .map(|to| PropRecipient {
                    subject: to.subject.into(),
                    reaction: to.reaction.map(Into::into),
                })
                .collect(),
            answer: t.answer.map(Into::into),
            answer_negated: t.answer_negated,
            implication: t
                .implication
                .map(|(proposition_id, answer)| PropRecordedImplication {
                    proposition_id,
                    answer: answer.into(),
                }),
            quote: t.quote,
            hidden: t.hidden,
            orphan_code: t.orphan,
            orphan_hidden: t.orphan_hidden,
        }
    }
}
impl From<PropTurn> for prop::Turn {
    fn from(t: PropTurn) -> Self {
        Self {
            id: t.turn_id,
            kind: t.kind.into(),
            chapter: t.stored_place.chapter_id,
            scene: t.stored_place.scene_id,
            stored_scene: t.stored_place.scene_id,
            before_story: t.stored_place.before_story,
            sort: t.sort,
            from: t.from.into_iter().map(Into::into).collect(),
            to: t.to.into_iter().map(Into::into).collect(),
            answer: t.answer.map(Into::into),
            answer_negated: t.answer_negated,
            implication: t.implication.map(|i| (i.proposition_id, i.answer.into())),
            quote: t.quote,
            hidden: t.hidden,
            orphan: t.orphan_code,
            orphan_hidden: t.orphan_hidden,
        }
    }
}

/// Yêu cầu đọc lượt.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropTurnListReq {
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// ID mệnh đề.
    pub proposition_id: Uuid,
}

/// Kết quả đọc lượt.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropTurnListRes {
    /// Mọi lượt theo thứ tự kể, gồm lượt đang tắt và mất cảnh.
    pub turns: Vec<PropTurn>,
}

/// Đọc mọi lượt của một mệnh đề, được cả khi tắt Mệnh đề. Lỗi như `list_turns`.
pub fn prop_turn_list(
    vault: &Vault,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    req: PropTurnListReq,
) -> Result<PropTurnListRes, AppError> {
    let turns = vault.read_transaction(DbFile::Workspace, |tx| {
        prop::list_turns(tx, timeline, req.context_id, req.proposition_id)
    })?;
    Ok(PropTurnListRes {
        turns: turns.into_iter().map(Into::into).collect(),
    })
}

/// Yêu cầu tạo lượt.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropTurnCreateReq {
    /// ID lượt ghi, cũng là ID lượt.
    pub op_id: OpId,
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// ID mệnh đề.
    pub proposition_id: Uuid,
    /// Nội dung lượt.
    pub turn: PropTurnContent,
}

/// Kết quả tạo lượt.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropTurnCreateRes {
    /// ID lượt.
    pub turn_id: Uuid,
}

/// Tạo một lượt. Lỗi và quy tắc gửi lại như `create_turn`.
pub fn prop_turn_create(
    vault: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    req: PropTurnCreateReq,
) -> Result<PropTurnCreateRes, AppError> {
    let turn_id = prop::create_turn(
        vault,
        wiki,
        timeline,
        req.context_id,
        req.proposition_id,
        req.op_id,
        &req.turn.parse()?,
    )?;
    Ok(PropTurnCreateRes { turn_id })
}

/// Yêu cầu sửa lượt.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropTurnUpdateReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// ID mệnh đề.
    pub proposition_id: Uuid,
    /// ID lượt.
    pub turn_id: Uuid,
    /// Nội dung lượt.
    pub turn: PropTurnContent,
}

/// Kết quả sửa lượt.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropTurnUpdateRes {
    /// ID lượt.
    pub turn_id: Uuid,
}

/// Ghi lại đủ bộ trường của lượt. Lỗi như `update_turn`.
pub fn prop_turn_update(
    vault: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    req: PropTurnUpdateReq,
    now: UtcMs,
) -> Result<PropTurnUpdateRes, AppError> {
    prop::update_turn(
        vault,
        wiki,
        timeline,
        req.context_id,
        req.proposition_id,
        req.turn_id,
        &req.turn.parse()?,
        now,
    )?;
    Ok(PropTurnUpdateRes {
        turn_id: req.turn_id,
    })
}

/// Yêu cầu xóa lượt.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropTurnRemoveReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// ID mệnh đề.
    pub proposition_id: Uuid,
    /// ID lượt.
    pub turn_id: Uuid,
}

/// Kết quả xóa lượt.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropTurnRemoveRes {
    /// Trọn lượt đã xóa để Hoàn tác, trống khi lượt đã được xóa từ trước.
    pub turn: Option<PropTurn>,
}

/// Xóa hẳn một lượt. Lỗi và quy tắc gửi lại như `remove_turn`.
pub fn prop_turn_remove(
    vault: &Vault,
    req: PropTurnRemoveReq,
    now: UtcMs,
) -> Result<PropTurnRemoveRes, AppError> {
    let turn = prop::remove_turn(vault, req.context_id, req.proposition_id, req.turn_id, now)?;
    Ok(PropTurnRemoveRes {
        turn: turn.map(Into::into),
    })
}

/// Yêu cầu đặt lại lượt đã xóa.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropTurnRestoreReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// ID mệnh đề.
    pub proposition_id: Uuid,
    /// Lượt mà `prop_turn_remove` đã trả, gửi nguyên.
    pub turn: PropTurn,
}

/// Kết quả đặt lại lượt đã xóa.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropTurnRestoreRes {
    /// ID lượt.
    pub turn_id: Uuid,
}

/// Đặt lại nguyên hàng của lượt đã xóa, chỉ để Hoàn tác. Lỗi và quy tắc gửi lại như `restore_turn`.
pub fn prop_turn_restore(
    vault: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    req: PropTurnRestoreReq,
    now: UtcMs,
) -> Result<PropTurnRestoreRes, AppError> {
    let turn = prop::Turn::from(req.turn);
    let (ctx, id) = (req.context_id, req.proposition_id);
    prop::restore_turn(vault, wiki, timeline, ctx, id, &turn, now)?;
    Ok(PropTurnRestoreRes { turn_id: turn.id })
}

/// Yêu cầu tắt hay bật lượt.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropTurnHiddenSetReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// ID mệnh đề.
    pub proposition_id: Uuid,
    /// ID lượt.
    pub turn_id: Uuid,
    /// Tắt lượt.
    pub hidden: bool,
}

/// Kết quả tắt hay bật lượt.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropTurnHiddenSetRes {
    /// ID lượt.
    pub turn_id: Uuid,
}

/// Tắt hoặc bật một lượt. Lỗi như `set_turn_hidden`.
pub fn prop_turn_hidden_set(
    vault: &Vault,
    req: PropTurnHiddenSetReq,
    now: UtcMs,
) -> Result<PropTurnHiddenSetRes, AppError> {
    let (ctx, id) = (req.context_id, req.proposition_id);
    prop::set_turn_hidden(vault, ctx, id, req.turn_id, req.hidden, now)?;
    Ok(PropTurnHiddenSetRes {
        turn_id: req.turn_id,
    })
}

/// Yêu cầu ẩn hay hiện lượt mất cảnh.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropOrphanHiddenSetReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// ID lượt.
    pub turn_id: Uuid,
    /// Ẩn khỏi dải lượt mất cảnh.
    pub hidden: bool,
}

/// Kết quả ẩn hay hiện lượt mất cảnh.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropOrphanHiddenSetRes {
    /// ID lượt.
    pub turn_id: Uuid,
}

/// Ẩn riêng lượt mất cảnh. Lỗi như `set_orphan_hidden`.
pub fn prop_orphan_hidden_set(
    vault: &Vault,
    req: PropOrphanHiddenSetReq,
    now: UtcMs,
) -> Result<PropOrphanHiddenSetRes, AppError> {
    prop::set_orphan_hidden(vault, req.context_id, req.turn_id, req.hidden, now)?;
    Ok(PropOrphanHiddenSetRes {
        turn_id: req.turn_id,
    })
}

/// Yêu cầu đặt thứ tự các việc cùng chỗ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropTurnOrderSetReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// ID mệnh đề.
    pub proposition_id: Uuid,
    /// Chỗ, lấy từ `stored_place` của các việc.
    pub place: PropPlace,
    /// Mọi việc ở chỗ đó, gồm việc đang tắt, theo thứ tự mới.
    pub turn_ids: Vec<Uuid>,
}

/// Kết quả đặt thứ tự các việc cùng chỗ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropTurnOrderSetRes {
    /// ID mệnh đề.
    pub proposition_id: Uuid,
}

/// Đặt thứ tự các việc trong một chỗ, được cả khi Timeline tắt. Chỗ sai dạng trả `input.invalid`
/// (`location`). Lỗi khác như `reorder_turns`.
pub fn prop_turn_order_set(
    vault: &Vault,
    req: PropTurnOrderSetReq,
) -> Result<PropTurnOrderSetRes, AppError> {
    let place = req.place.parse("location")?;
    prop::reorder_turns(
        vault,
        req.context_id,
        req.proposition_id,
        place,
        &req.turn_ids,
    )?;
    Ok(PropTurnOrderSetRes {
        proposition_id: req.proposition_id,
    })
}

/// Yêu cầu đếm lượt mất chỗ nếu cất một Chương hoặc một Quyển lúc này.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropChapterTurnsCountReq {
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// Chương sắp cất. Gửi đúng một trong hai: `chapter_id` hoặc `volume_id`.
    #[ts(optional)]
    pub chapter_id: Option<ChapterId>,
    /// Quyển sắp cất, tính mọi Chương trong Quyển.
    #[ts(optional)]
    pub volume_id: Option<VolumeId>,
}

/// Kết quả đếm lượt mất chỗ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropChapterTurnsCountRes {
    /// Lượt của mệnh đề đang dùng đứng ở các Chương đó, gồm lượt đang tắt.
    #[ts(type = "number")]
    pub turn_count: i64,
    /// Lượt sẽ thành việc mới ở Cần xử lý nếu không ẩn.
    #[ts(type = "number")]
    pub review_count: i64,
}

/// Đếm trước, không ghi gì. Lỗi như `chapter_turns_count`.
pub fn prop_chapter_turns_count(
    vault: &Vault,
    req: PropChapterTurnsCountReq,
) -> Result<PropChapterTurnsCountRes, AppError> {
    let target = match (req.chapter_id, req.volume_id) {
        (Some(chapter), None) => prop::places::LeavingPlace::Chapter(chapter),
        (None, Some(volume)) => prop::places::LeavingPlace::Volume(volume),
        _ => return Err(AppError::new("input.invalid").with_detail("chapter_id or volume_id")),
    };
    let (turn_count, review_count) =
        prop::places::chapter_turns_count(vault, req.context_id, target)?;
    Ok(PropChapterTurnsCountRes {
        turn_count,
        review_count,
    })
}

/// Yêu cầu dời điểm bắt đầu. Không có `op_id`: gửi lại thấy đã ở đúng chỗ đích thì thành công, không ghi.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropStartSetReq {
    /// Ngữ cảnh chính của Truyện.
    pub context_id: ContextId,
    /// ID mệnh đề.
    pub proposition_id: Uuid,
    /// Điểm bắt đầu mà màn đang thấy.
    pub seen: PropPlace,
    /// Chỗ mới, «Nền» cũng được.
    pub place: PropPlace,
}

/// Kết quả dời điểm bắt đầu.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropStartSetRes {
    /// ID mệnh đề.
    pub proposition_id: Uuid,
}

/// Dời điểm bắt đầu. Lỗi và quy tắc gửi lại như `set_proposition_start`.
pub fn prop_start_set(
    vault: &Vault,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    req: PropStartSetReq,
    now: UtcMs,
) -> Result<PropStartSetRes, AppError> {
    let (seen, place) = (req.seen.parse("seen")?, req.place.parse("place")?);
    let (ctx, id) = (req.context_id, req.proposition_id);
    prop::set_proposition_start(vault, timeline, ctx, id, seen, place, now)?;
    Ok(PropStartSetRes { proposition_id: id })
}
