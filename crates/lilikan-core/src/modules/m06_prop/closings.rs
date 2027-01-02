//! Đóng mệnh đề tại một chỗ, gợi ý đóng và báo cần mở lại (P-M91, luật R21–R24 của A8).
//! Chỉ tác giả đóng. Vị trí, lượt không tính và lý do cần mở lại đều tính khi đọc, không lưu.
use super::places::active_chapters;
use super::turn_read::{NarrativeOrder, Position, start_of};
use super::*;
use std::collections::{BTreeSet, HashMap, HashSet};

/// Kiểu đóng theo `[m06.prop] closing_kind`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClosingKind {
    Resolved,
    Partial,
    LeftOpen,
    Irrelevant,
}

impl ClosingKind {
    /// Mọi kiểu theo thứ tự danh mục.
    pub const ALL: [Self; 4] = [
        Self::Resolved,
        Self::Partial,
        Self::LeftOpen,
        Self::Irrelevant,
    ];

    /// Mã trong danh mục.
    pub fn code(self) -> &'static str {
        match self {
            Self::Resolved => "resolved",
            Self::Partial => "partial",
            Self::LeftOpen => "left_open",
            Self::Irrelevant => "irrelevant",
        }
    }

    pub(super) fn from_code(code: &str) -> Result<Self, AppError> {
        Self::ALL
            .into_iter()
            .find(|kind| kind.code() == code)
            .ok_or_else(|| AppError::new("db.integrity"))
    }
}

/// Chỗ tác giả hỏi gợi ý hoặc muốn đóng. Bỏ trống cảnh là tính tới hết Chương.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClosingPlace {
    pub chapter_id: ChapterId,
    pub scene_id: Option<Uuid>,
}

/// Tùy chọn của bên gọi, không lưu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClosingOptions {
    /// Tính Độc giả là thành viên.
    pub count_reader: bool,
    /// Tính người giữ điều đúng nhờ căn cứ sai. Không tính thì người đó là chưa biết.
    pub count_lucky: bool,
}
impl Default for ClosingOptions {
    fn default() -> Self {
        Self {
            count_reader: true,
            count_lucky: true,
        }
    }
}

/// Mức của một thành viên so với đáp án cuối, đọc từ tin thật.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grade {
    Full,
    Partial,
    Wrong,
    Unknown,
}

/// Gợi ý của app tại một chỗ.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClosingSuggestion {
    /// Chưa có đáp án cuối hoặc chưa có thành viên.
    Unavailable,
    /// Đang mở, kèm người còn sai hoặc chưa biết theo thứ tự cột của bảng.
    Open(Vec<(TurnSubject, Grade)>),
    /// Đủ điều kiện, chỉ nhận `Resolved` hoặc `Partial`.
    Close(ClosingKind),
}

/// Nội dung một lần đóng của tác giả.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Closing {
    pub chapter: Option<ChapterId>,
    pub scene: Option<Uuid>,
    pub kind: ClosingKind,
    /// ID các đáp án cuối lúc đóng.
    pub final_answers: BTreeSet<Uuid>,
    pub closed_at: UtcMs,
}

impl Closing {
    /// Còn cảnh thì Chương chỉ là giá trị suy ra, dời cảnh không làm bản ghi thành bản khác.
    fn same(&self, other: &Self) -> bool {
        self.scene == other.scene
            && (self.scene.is_some() || self.chapter == other.chapter)
            && self.kind == other.kind
            && self.final_answers == other.final_answers
            && self.closed_at == other.closed_at
    }

    /// Vì sao cần mở lại. `placed`: chỗ đóng còn vị trí kể.
    pub(super) fn reopen(&self, finals: &BTreeSet<Uuid>, placed: bool) -> Vec<ReopenReason> {
        let mut reasons = vec![];
        if self.final_answers != *finals {
            reasons.push(ReopenReason::FinalChanged);
        }
        if !placed {
            reasons.push(ReopenReason::PlaceLost);
        }
        reasons
    }
}

/// Trạng thái đóng để đọc và để Hoàn tác. Mệnh đề đang mở không có bản ghi.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClosingRecord {
    /// Đóng bằng [`set_closed`], không có chỗ đóng: mọi lượt vẫn tính.
    Unplaced,
    Placed(Closing),
}

/// Lý do cần mở lại. App chỉ báo, không tự mở.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReopenReason {
    /// Tập đáp án cuối khác lúc đóng, so theo ID.
    FinalChanged,
    /// Chỗ đóng không còn vị trí kể. Khi đó mọi lượt lại được tính.
    PlaceLost,
}

/// Trạng thái của mệnh đề đã đóng, tính lại ở mỗi lần đọc.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClosingState {
    /// Chương trong bản ghi là Chương hiện hành của cảnh.
    pub record: ClosingRecord,
    /// Lượt của chính mệnh đề đứng sau chỗ đóng, theo thứ tự kể. Bỏ lượt đang tắt hay mất cảnh.
    pub ignored_turns: Vec<Uuid>,
    /// Người còn tin sai tại chỗ đóng, gồm cả Độc giả.
    pub still_wrong: Vec<TurnSubject>,
    pub reopen: Vec<ReopenReason>,
}

/// Thứ tự kể và Chương đang dùng trong một ảnh chụp.
pub(super) struct ClosingMap {
    pub order: NarrativeOrder,
    pub active: HashSet<ChapterId>,
}

impl ClosingMap {
    pub(super) fn load<'a>(
        tx: &Transaction<'a>,
        timeline: &impl timeline::TimelineProvider<Transaction<'a>>,
        ctx: ContextId,
    ) -> Result<Self, AppError> {
        Ok(Self {
            order: NarrativeOrder::load(tx, timeline, ctx)?,
            active: active_chapters(tx, ctx)?,
        })
    }

    /// Vị trí cuối còn được tính, trống khi chỗ đóng mất vị trí kể. Cả Chương thì tính hết
    /// Chương, kể cả các cảnh chia sau này. Timeline tắt thì chỉ xét tới Chương đã lưu.
    pub(super) fn limit(
        &self,
        chapter: Option<ChapterId>,
        scene: Option<Uuid>,
    ) -> Option<Position> {
        let (chapter, index) = match (scene, &self.order.scenes) {
            (Some(scene), Some(_)) => self.order.placed(Some(scene))?,
            _ => (chapter?, u64::MAX),
        };
        if !self.active.contains(&chapter) {
            return None;
        }
        let (rank, _) = self.order.position(Some(chapter), None)?;
        Some((rank, index))
    }

    /// Mọi chỗ đóng còn vị trí của ngữ cảnh, đọc một lần cho cả mệnh đề nguồn lẫn đích.
    pub(super) fn limits(&self, tx: &Transaction, ctx: ContextId) -> Result<Limits, AppError> {
        let mut stmt = tx.prepare_cached(
            "SELECT proposition_id, chapter_id, scene_id
             FROM prop_closings
             WHERE context_id=?1",
        )?;
        let mut rows = stmt.query([ctx.to_bytes()])?;
        let mut limits = Limits::new();
        while let Some(r) = rows.next()? {
            if let Some(limit) = self.limit(optional(r, 1)?.map(ChapterId), optional(r, 2)?) {
                limits.insert(uuid(r, 0)?, limit);
            }
        }
        Ok(limits)
    }

    /// Mọi lần đóng có chỗ của ngữ cảnh, như [`closing_state`] trả cho từng mệnh đề.
    pub(super) fn closings(
        &self,
        tx: &Transaction,
        ctx: ContextId,
    ) -> Result<HashMap<Uuid, Closing>, AppError> {
        let mut stmt = tx.prepare_cached(
            "SELECT proposition_id, chapter_id, scene_id, kind_code, final_answers, closed_utc_ms
             FROM prop_closings
             WHERE context_id=?1",
        )?;
        let mut rows = stmt.query([ctx.to_bytes()])?;
        let mut closings = HashMap::new();
        while let Some(r) = rows.next()? {
            let mut closing = read_closing(r, r.get(3)?)?;
            closing.chapter = self.order.current_chapter(closing.chapter, closing.scene);
            closings.insert(uuid(r, 0)?, closing);
        }
        Ok(closings)
    }

    /// Kiểm chỗ tác giả đưa vào. `stored` là bản ghi đang có của mệnh đề.
    fn locate(
        &self,
        tx: &Transaction,
        story: StoryId,
        start: NarrativePlace,
        stored: Option<&ClosingRecord>,
        at: ClosingPlace,
    ) -> Result<Position, AppError> {
        chapter_in_story(tx, story, at.chapter_id, "at")?;
        if let Some(scene) = at.scene_id {
            if self.order.scenes.is_some() {
                // Đơn vị kể đã bỏ cảnh cut. Cảnh chưa đặt vào Chương thì chưa có chỗ kể.
                active(tx, story, scene, "tl_scene", "at")?;
                if self
                    .order
                    .placed(Some(scene))
                    .is_none_or(|(chapter, _)| chapter != at.chapter_id)
                {
                    return Err(invalid("at"));
                }
            } else if !matches!(stored, Some(ClosingRecord::Placed(old))
                if old.scene == Some(scene) && old.chapter == Some(at.chapter_id))
            {
                // Như lượt: Timeline tắt chỉ nhận lại đúng cảnh đang lưu.
                return Err(AppError::new("module.off").with_detail("tl.lin"));
            }
        }
        let limit = self
            .limit(Some(at.chapter_id), at.scene_id)
            .ok_or_else(|| invalid("at"))?;
        if self
            .order
            .position_of(start)
            .is_some_and(|start| limit < start)
        {
            return Err(invalid("at"));
        }
        Ok(limit)
    }
}

fn optional(r: &rusqlite::Row<'_>, index: usize) -> rusqlite::Result<Option<Uuid>> {
    Ok(r.get::<_, Option<[u8; 16]>>(index)?.map(Uuid::from_bytes))
}

/// Mức theo nhãn của ô và điều đang giữ, không theo điều thể hiện (Bất biến 3).
/// Trống khi người đó không biết có câu hỏi.
fn grade(cell: &Cell, count_lucky: bool) -> Option<Grade> {
    use Verdict::*;
    let negated = matches!(cell.held, Held::Answer(a) if a.negated);
    Some(match cell.verdict {
        Unaware => return None,
        RightForWrongReason if !count_lucky => Grade::Unknown,
        RightForWrongReason if negated => Grade::Partial,
        Known | RightForWrongReason => Grade::Full,
        Partial | Doubt(Some(true)) => Grade::Partial,
        Wrong | HardWrong | Doubt(Some(false)) => Grade::Wrong,
        Unknown | Undetermined | Doubt(None) => Grade::Unknown,
    })
}

impl Standing {
    fn includes(self, grade: Grade) -> bool {
        match self {
            Self::Correct => matches!(grade, Grade::Full | Grade::Partial),
            Self::Wrong => grade == Grade::Wrong,
        }
    }
}

impl Board {
    /// Người đó có thuộc nhóm sau lượt cuối còn được tính, theo tùy chọn mặc định của điểm đóng.
    pub(super) fn stands(&self, who: TurnSubject, standing: Standing) -> bool {
        self.grades(ClosingOptions::default())
            .any(|(person, grade)| person == who && standing.includes(grade))
    }

    fn grades(&self, options: ClosingOptions) -> impl Iterator<Item = (TurnSubject, Grade)> {
        self.table
            .people
            .iter()
            .zip(&self.standing)
            .filter(move |(who, _)| options.count_reader || **who != TurnSubject::Reader)
            .filter_map(move |(who, cell)| Some((*who, grade(cell, options.count_lucky)?)))
    }

    fn suggestion(&self, options: ClosingOptions) -> ClosingSuggestion {
        let members: Vec<_> = self.grades(options).collect();
        if self.truth.is_empty() || members.is_empty() {
            return ClosingSuggestion::Unavailable;
        }
        let partial = members.iter().any(|(_, grade)| *grade == Grade::Partial);
        let lacking: Vec<_> = members
            .into_iter()
            .filter(|(_, grade)| matches!(grade, Grade::Wrong | Grade::Unknown))
            .collect();
        if !lacking.is_empty() {
            ClosingSuggestion::Open(lacking)
        } else if partial {
            ClosingSuggestion::Close(ClosingKind::Partial)
        } else {
            ClosingSuggestion::Close(ClosingKind::Resolved)
        }
    }

    fn finals(&self) -> BTreeSet<Uuid> {
        self.truth.iter().copied().collect()
    }
}

/// Một lần đóng có chỗ, từ hàng có Chương, cảnh, kiểu, đáp án cuối, giờ đóng ở cột 1 đến 5.
fn read_closing(r: &rusqlite::Row<'_>, kind: String) -> Result<Closing, AppError> {
    Ok(Closing {
        chapter: optional(r, 1)?.map(ChapterId),
        scene: optional(r, 2)?,
        kind: ClosingKind::from_code(&kind)?,
        final_answers: serde_json::from_str(&r.get::<_, String>(4)?)
            .map_err(|e| AppError::new("db.integrity").with_detail(e.to_string()))?,
        closed_at: r.get(5)?,
    })
}

/// Bản ghi như đã lưu. Trống khi mệnh đề đang mở, thiếu mệnh đề trả `notfound.object`.
pub(super) fn stored_record(
    tx: &Transaction,
    ctx: ContextId,
    id: Uuid,
) -> Result<Option<ClosingRecord>, AppError> {
    let mut stmt = tx.prepare_cached(
        "SELECT p.status='closed', c.chapter_id, c.scene_id, c.kind_code, c.final_answers,
                 c.closed_utc_ms
             FROM prop_propositions p
             LEFT JOIN prop_closings c ON c.context_id=p.context_id
             AND c.proposition_id=p.proposition_id
             WHERE p.context_id=?1
             AND p.proposition_id=?2",
    )?;
    let mut rows = stmt.query(params![ctx.to_bytes(), id.as_bytes()])?;
    let r = rows
        .next()?
        .ok_or_else(|| AppError::new("notfound.object"))?;
    if !r.get::<_, bool>(0)? {
        return Ok(None);
    }
    let Some(kind) = r.get::<_, Option<String>>(3)? else {
        return Ok(Some(ClosingRecord::Unplaced));
    };
    Ok(Some(ClosingRecord::Placed(read_closing(r, kind)?)))
}

/// Ghi trọn trạng thái đóng: `status` và bản ghi luôn đổi trong cùng giao dịch.
pub(super) fn save_record(
    tx: &Transaction,
    ctx: ContextId,
    id: Uuid,
    record: Option<&ClosingRecord>,
) -> Result<(), AppError> {
    tx.execute(
        "UPDATE prop_propositions
             SET status=?3, closed_reason=?4
             WHERE context_id=?1
             AND proposition_id=?2",
        params![
            ctx.to_bytes(),
            id.as_bytes(),
            if record.is_some() { "closed" } else { "open" },
            record.map(|_| "author")
        ],
    )?;
    let Some(ClosingRecord::Placed(closing)) = record else {
        tx.execute(
            "DELETE FROM prop_closings
             WHERE context_id=?1
             AND proposition_id=?2",
            params![ctx.to_bytes(), id.as_bytes()],
        )?;
        return Ok(());
    };
    tx.execute(
        "INSERT INTO prop_closings(context_id, proposition_id, chapter_id, scene_id, scene_kind,
                 kind_code, final_answers, closed_utc_ms)
             VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             ON CONFLICT(context_id, proposition_id) DO UPDATE
             SET chapter_id=excluded.chapter_id, scene_id=excluded.scene_id,
                 scene_kind=excluded.scene_kind, kind_code=excluded.kind_code,
                 final_answers=excluded.final_answers, closed_utc_ms=excluded.closed_utc_ms",
        params![
            ctx.to_bytes(),
            id.as_bytes(),
            closing.chapter.map(|c| c.to_bytes()),
            closing.scene.map(Uuid::into_bytes),
            closing.scene.map(|_| "tl_scene"),
            closing.kind.code(),
            // BTreeSet giữ thứ tự tăng dần của UUID, trùng thứ tự chữ thường đã lưu.
            serde_json::to_string(&closing.final_answers)
                .map_err(|e| AppError::new("internal.bug").with_detail(e.to_string()))?,
            closing.closed_at
        ],
    )?;
    Ok(())
}

/// Bảng tới hết chỗ hỏi, như khi mệnh đề chưa đóng. Mệnh đề khác vẫn theo chỗ đóng của nó.
fn board_at(
    tx: &Transaction,
    map: &ClosingMap,
    story: StoryId,
    (ctx, id): (ContextId, Uuid),
    stored: Option<&ClosingRecord>,
    at: ClosingPlace,
) -> Result<Board, AppError> {
    let limit = map.locate(tx, story, start_of(tx, ctx, id)?, stored, at)?;
    let mut limits = map.limits(tx, ctx)?;
    limits.insert(id, limit);
    board(tx, ctx, id, &map.order, &limits)
}

/// Vị trí cuối còn tính khi bên đọc hỏi ở một chỗ kể (P-M92). Trống cả hai là cuối truyện.
/// Khác [`ClosingMap::locate`]: hỏi được chỉ bằng cảnh, và lỗi nêu trường của yêu cầu đọc.
fn asked_position(
    tx: &Transaction,
    map: &ClosingMap,
    story: StoryId,
    start: NarrativePlace,
    at: (Option<ChapterId>, Option<Uuid>),
) -> Result<Option<Position>, AppError> {
    let Some((limit, field)) = asked_limit(tx, map, story, at)? else {
        return Ok(None);
    };
    if map
        .order
        .position_of(start)
        .is_some_and(|start| limit < start)
    {
        return Err(invalid(field));
    }
    Ok(Some(limit))
}

/// Phần của [`asked_position`] không phụ thuộc mệnh đề, kèm trường để báo lỗi.
/// Danh sách hỏi một lần cho mọi mệnh đề.
pub(super) fn asked_limit(
    tx: &Transaction,
    map: &ClosingMap,
    story: StoryId,
    (chapter, scene): (Option<ChapterId>, Option<Uuid>),
) -> Result<Option<(Position, &'static str)>, AppError> {
    if scene.is_some() && map.order.scenes.is_none() {
        return Err(AppError::new("module.off").with_detail("tl.lin"));
    }
    if let Some(chapter) = chapter {
        chapter_in_story(tx, story, chapter, "chapter_id")?;
    }
    let (at, field) = match (chapter, scene) {
        (None, None) => return Ok(None),
        (Some(chapter), None) => (chapter, "chapter_id"),
        (_, Some(scene)) => {
            active(tx, story, scene, "tl_scene", "scene_id")?;
            let (current, _) = map
                .order
                .placed(Some(scene))
                .filter(|(current, _)| chapter.is_none_or(|chapter| chapter == *current))
                .ok_or_else(|| invalid("scene_id"))?;
            (current, "scene_id")
        }
    };
    map.limit(Some(at), scene)
        .map(|limit| Some((limit, field)))
        .ok_or_else(|| invalid(field))
}

/// Bảng tới chỗ sớm hơn giữa chỗ hỏi và chỗ đóng của chính mệnh đề. Không dùng [`board_at`],
/// hàm đó cố ý bỏ qua chỗ đóng để gợi ý đóng lại.
pub(super) fn board_until<'a>(
    tx: &Transaction<'a>,
    timeline: &impl timeline::TimelineProvider<Transaction<'a>>,
    story: StoryId,
    (ctx, id): (ContextId, Uuid),
    at: (Option<ChapterId>, Option<Uuid>),
) -> Result<Board, AppError> {
    let start = start_of(tx, ctx, id)?;
    let map = ClosingMap::load(tx, timeline, ctx)?;
    let mut limits = map.limits(tx, ctx)?;
    if let Some(asked) = asked_position(tx, &map, story, start, at)? {
        limits
            .entry(id)
            .and_modify(|closed| *closed = asked.min(*closed))
            .or_insert(asked);
    }
    board(tx, ctx, id, &map.order, &limits)
}

/// Gợi ý đóng tại một chỗ, không ghi gì. Đọc được cả khi tắt Mệnh đề hay mệnh đề đã Lưu trữ.
/// Chỗ không có thật hoặc trước điểm bắt đầu trả `input.invalid`, trường `at`. Timeline tắt mà
/// đưa cảnh khác cảnh đang lưu trả `module.off`. Thiếu mệnh đề trả `notfound.object`.
pub fn suggest_closing<'a>(
    tx: &Transaction<'a>,
    timeline: &impl timeline::TimelineProvider<Transaction<'a>>,
    ctx: ContextId,
    id: Uuid,
    at: ClosingPlace,
    options: ClosingOptions,
) -> Result<ClosingSuggestion, AppError> {
    let stored = stored_record(tx, ctx, id)?;
    let map = ClosingMap::load(tx, timeline, ctx)?;
    let story = story_of(tx, ctx)?;
    Ok(board_at(tx, &map, story, (ctx, id), stored.as_ref(), at)?.suggestion(options))
}

/// Trạng thái đóng, trống khi mệnh đề đang mở. Đọc được cả khi tắt Mệnh đề hay đã Lưu trữ.
/// Mệnh đề đóng bằng [`set_closed`] không bao giờ báo cần mở lại.
/// Thiếu mệnh đề trả `notfound.object`, lỗi của cổng Timeline trả nguyên.
pub fn closing_state<'a>(
    tx: &Transaction<'a>,
    timeline: &impl timeline::TimelineProvider<Transaction<'a>>,
    ctx: ContextId,
    id: Uuid,
) -> Result<Option<ClosingState>, AppError> {
    let mut closing = match stored_record(tx, ctx, id)? {
        None => return Ok(None),
        Some(ClosingRecord::Unplaced) => {
            return Ok(Some(ClosingState {
                record: ClosingRecord::Unplaced,
                ignored_turns: vec![],
                still_wrong: vec![],
                reopen: vec![],
            }));
        }
        Some(ClosingRecord::Placed(closing)) => closing,
    };
    let map = ClosingMap::load(tx, timeline, ctx)?;
    let limits = map.limits(tx, ctx)?;
    let board = board(tx, ctx, id, &map.order, &limits)?;
    let reopen = closing.reopen(&board.finals(), limits.contains_key(&id));
    closing.chapter = map.order.current_chapter(closing.chapter, closing.scene);
    Ok(Some(ClosingState {
        still_wrong: board
            .grades(ClosingOptions::default())
            .filter(|(_, grade)| *grade == Grade::Wrong)
            .map(|(who, _)| who)
            .collect(),
        ignored_turns: board.late,
        record: ClosingRecord::Placed(closing),
        reopen,
    }))
}

/// Đóng tại một chỗ, trả bản ghi trước đó để Hoàn tác. «Sáng tỏ» và «sáng tỏ một phần» chỉ nhận
/// khi đúng gợi ý ở chỗ đó, sai trả `input.invalid`, trường `kind`. Lỗi của `at` như
/// [`suggest_closing`]. Cùng chỗ, kiểu và tập đáp án cuối thì không ghi, giữ giờ đóng cũ.
/// Tắt tính năng trả `module.off`, thiếu mệnh đề hoạt động trả `notfound.object`.
#[allow(clippy::too_many_arguments, reason = "chữ ký chốt ở phiếu P-M91")]
pub fn close_proposition(
    v: &Vault,
    timeline: &impl for<'a> timeline::TimelineProvider<Transaction<'a>>,
    ctx: ContextId,
    id: Uuid,
    at: ClosingPlace,
    kind: ClosingKind,
    options: ClosingOptions,
    now: UtcMs,
) -> Result<Option<ClosingRecord>, AppError> {
    close(v, timeline, (ctx, id), at, kind, options, now).map(|change| change.previous)
}

/// Bản ghi trước và sau một thao tác đóng, mở, giữ đóng hay Hoàn tác, đọc trong cùng giao dịch ghi.
pub(super) struct ClosingChange {
    pub previous: Option<ClosingRecord>,
    pub current: Option<ClosingRecord>,
}

fn changed(
    v: &Vault,
    (ctx, id): (ContextId, Uuid),
    write: impl FnOnce(&Transaction, StoryId, Option<ClosingRecord>) -> Result<(), AppError>,
) -> Result<ClosingChange, AppError> {
    change(v, ctx, id, |tx, story| {
        let previous = stored_record(tx, ctx, id)?;
        write(tx, story, previous.clone())?;
        Ok(ClosingChange {
            previous,
            current: stored_record(tx, ctx, id)?,
        })
    })
}

pub(super) fn close(
    v: &Vault,
    timeline: &impl for<'a> timeline::TimelineProvider<Transaction<'a>>,
    (ctx, id): (ContextId, Uuid),
    at: ClosingPlace,
    kind: ClosingKind,
    options: ClosingOptions,
    now: UtcMs,
) -> Result<ClosingChange, AppError> {
    changed(v, (ctx, id), |tx, story, previous| {
        let map = ClosingMap::load(tx, timeline, ctx)?;
        let board = board_at(tx, &map, story, (ctx, id), previous.as_ref(), at)?;
        if matches!(kind, ClosingKind::Resolved | ClosingKind::Partial)
            && board.suggestion(options) != ClosingSuggestion::Close(kind)
        {
            return Err(invalid("kind"));
        }
        let mut next = Closing {
            chapter: Some(at.chapter_id),
            scene: at.scene_id,
            kind,
            final_answers: board.finals(),
            closed_at: now,
        };
        if let Some(ClosingRecord::Placed(old)) = &previous {
            next.closed_at = old.closed_at;
            if old.same(&next) {
                return Ok(());
            }
            next.closed_at = now;
        }
        save_record(tx, ctx, id, Some(&ClosingRecord::Placed(next)))
    })
}

/// Bỏ bản ghi đóng, mọi lượt được tính lại. Trả bản ghi trước đó, trống khi đang mở sẵn.
/// Tắt tính năng trả `module.off`, thiếu mệnh đề hoạt động trả `notfound.object`.
pub fn reopen_proposition(
    v: &Vault,
    ctx: ContextId,
    id: Uuid,
) -> Result<Option<ClosingRecord>, AppError> {
    reopen(v, ctx, id).map(|change| change.previous)
}

pub(super) fn reopen(v: &Vault, ctx: ContextId, id: Uuid) -> Result<ClosingChange, AppError> {
    changed(v, (ctx, id), |tx, _, _| save_record(tx, ctx, id, None))
}

/// Giữ đóng sau khi đáp án cuối đổi: chỉ thay tập đáp án cuối đã lưu bằng tập hiện nay.
/// Trả bản ghi trước đó. Đóng không có chỗ thì không có gì để thay. Đang mở trả `conflict.state`.
/// Tắt tính năng trả `module.off`, thiếu mệnh đề hoạt động trả `notfound.object`.
pub fn keep_closed(v: &Vault, ctx: ContextId, id: Uuid) -> Result<Option<ClosingRecord>, AppError> {
    keep(v, ctx, id).map(|change| change.previous)
}

pub(super) fn keep(v: &Vault, ctx: ContextId, id: Uuid) -> Result<ClosingChange, AppError> {
    changed(v, (ctx, id), |tx, _, previous| {
        let previous = previous.ok_or_else(|| conflict(id))?;
        if let ClosingRecord::Placed(closing) = &previous {
            let finals = read_one(tx, ctx, id)?
                .answers
                .into_iter()
                .filter(|a| a.is_final)
                .map(|a| a.id)
                .collect();
            let next = Closing {
                final_answers: finals,
                ..closing.clone()
            };
            save_record(tx, ctx, id, Some(&ClosingRecord::Placed(next)))?;
        }
        Ok(())
    })
}

/// Hoàn tác một lần đóng, mở lại hay giữ đóng: đặt lại nguyên `previous`, không kiểm gợi ý.
/// `seen` là trạng thái bên gọi thấy sau thao tác đó, hiện trạng khác thì trả `conflict.state`.
/// Hiện trạng đã bằng `previous` là lượt gửi lại, thành công và không ghi gì.
/// Chương đi theo cảnh nếu cảnh đã dời trong lúc đó.
/// Không đóng được ở «Nền»: `previous` thiếu cả Chương lẫn cảnh trả `input.invalid`, trường `at`.
/// Tắt tính năng trả `module.off`, thiếu mệnh đề hoạt động trả `notfound.object`.
pub fn restore_closing(
    v: &Vault,
    timeline: &impl for<'a> timeline::TimelineProvider<Transaction<'a>>,
    ctx: ContextId,
    id: Uuid,
    previous: Option<ClosingRecord>,
    seen: Option<ClosingRecord>,
) -> Result<(), AppError> {
    restore(v, timeline, (ctx, id), previous, seen).map(|_| ())
}

pub(super) fn restore(
    v: &Vault,
    timeline: &impl for<'a> timeline::TimelineProvider<Transaction<'a>>,
    (ctx, id): (ContextId, Uuid),
    previous: Option<ClosingRecord>,
    seen: Option<ClosingRecord>,
) -> Result<ClosingChange, AppError> {
    if let Some(ClosingRecord::Placed(closing)) = &previous
        && closing.chapter.is_none()
        && closing.scene.is_none()
    {
        return Err(invalid("at"));
    }
    changed(v, (ctx, id), |tx, _, now| {
        let is_now = |other: &Option<ClosingRecord>| match (&now, other) {
            (Some(ClosingRecord::Placed(now)), Some(ClosingRecord::Placed(other))) => {
                now.same(other)
            }
            (now, other) => now == other,
        };
        if is_now(&previous) {
            return Ok(());
        }
        if !is_now(&seen) {
            return Err(conflict(id));
        }
        let mut target = previous;
        if let Some(ClosingRecord::Placed(closing)) = &mut target {
            closing.chapter = NarrativeOrder::load(tx, timeline, ctx)?
                .current_chapter(closing.chapter, closing.scene);
        }
        save_record(tx, ctx, id, target.as_ref())
    })
}
