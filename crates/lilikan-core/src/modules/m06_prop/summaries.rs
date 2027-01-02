//! Danh sách mệnh đề kèm phần tóm tắt lượt và dấu của từng người tại một chỗ (P-E41).
use super::closings::{ClosingMap, asked_limit};
use super::read::{filtered, set_current_chapters};
use super::turn_read::start_of;
use super::*;
use std::collections::{BTreeSet, HashMap};

/// Chỗ tính của danh sách. Trống cả hai là cuối truyện. Hỏi được chỉ bằng cảnh.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReadingPlace {
    pub chapter_id: Option<ChapterId>,
    pub scene_id: Option<Uuid>,
}

/// Lượt đứng cuối theo thứ tự kể.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LatestTurn {
    pub id: Uuid,
    pub kind: TurnKind,
    /// Chương hiện hành, trống khi lượt ở «Nền».
    pub chapter: Option<ChapterId>,
    /// Trống khi Timeline tắt.
    pub scene: Option<Uuid>,
    pub before_story: bool,
}

/// Chỗ đóng của một dòng trong danh sách, cùng kết quả với [`closing_state`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListedClosing {
    /// Chương hiện hành.
    pub chapter: Option<ChapterId>,
    /// Trống là đóng ở cả Chương.
    pub scene: Option<Uuid>,
    pub reopen: Vec<ReopenReason>,
}

/// Một dòng của danh sách. Phần lượt chỉ tính lượt đang bật và không mất cảnh, trong cả truyện.
#[derive(Debug, PartialEq, Eq)]
pub struct PropositionSummary {
    pub proposition: Proposition,
    /// Mọi người có trong lượt, gồm người nhận, theo ID; Độc giả đứng cuối.
    pub people: Vec<TurnSubject>,
    /// Riêng người nói, giả vờ hay để lộ.
    pub speakers: Vec<TurnSubject>,
    pub turn_count: usize,
    /// Số lượt mất cảnh mà tác giả chưa ẩn, kể cả lượt đang tắt: bằng số nổi ở dải của trang mệnh đề.
    pub lost_turn_count: usize,
    /// Các Chương có lượt, theo thứ tự kể, mỗi Chương một lần.
    pub chapters: Vec<ChapterId>,
    pub latest: Option<LatestTurn>,
    /// Trống khi đang mở hoặc đóng mà không ghi chỗ. Không phụ thuộc chỗ tính.
    pub closing: Option<ListedClosing>,
    /// Nhãn từng người tại chỗ tính, theo thứ tự cột của bảng. Bỏ người chưa biết có câu hỏi.
    /// Trống khi mệnh đề bắt đầu sau chỗ tính.
    pub marks: Vec<(TurnSubject, Verdict)>,
}

/// Như [`list_propositions`], thêm phần tóm tắt và dấu. Dấu và `Filter::standing` tính tại `at`,
/// cắt ở chỗ đóng nếu chỗ đóng sớm hơn. Mệnh đề bắt đầu sau `at` vẫn có trong danh sách, không có
/// dấu và không khớp `standing`. Thứ tự kể đọc một lần cho cả danh sách.
/// Chỗ không có thật trả `input.invalid` (`chapter_id`, `scene_id`), hỏi cảnh khi Timeline tắt
/// trả `module.off` (`tl.lin`). Đọc được cả khi tắt Mệnh đề.
pub fn list_summaries<'a>(
    tx: &Transaction<'a>,
    timeline: &impl timeline::TimelineProvider<Transaction<'a>>,
    ctx: ContextId,
    f: &Filter,
    at: ReadingPlace,
) -> Result<Vec<PropositionSummary>, AppError> {
    let map = ClosingMap::load(tx, timeline, ctx)?;
    let story = story_of(tx, ctx)?;
    let asked = asked_limit(tx, &map, story, (at.chapter_id, at.scene_id))?.map(|(limit, _)| limit);
    let mut limits = map.limits(tx, ctx)?;
    let mut closings = map.closings(tx, ctx)?;
    let mut found = filtered(tx, ctx, f)?;
    set_current_chapters(&map.order, &mut found);
    if f.chapter.is_some() {
        found.retain(|p| p.chapter == f.chapter);
    }
    let mut told = told(tx, &map, ctx)?;
    let mut list = Vec::new();
    for proposition in found {
        let id = proposition.id;
        let before = match asked {
            Some(asked) => map
                .order
                .position_of(start_of(tx, ctx, id)?)
                .is_some_and(|start| asked < start),
            None => false,
        };
        let mut marks = vec![];
        if !before {
            // Chỉ đổi chỗ cắt của chính mệnh đề rồi trả lại, các mệnh đề khác giữ chỗ đóng.
            let closed = limits.get(&id).copied();
            if let Some(asked) = asked {
                limits.insert(id, closed.map_or(asked, |closed| asked.min(closed)));
            }
            let board = board(tx, ctx, id, &map.order, &limits)?;
            match closed {
                Some(closed) => limits.insert(id, closed),
                None => limits.remove(&id),
            };
            if f.standing.is_some_and(|(who, s)| !board.stands(who, s)) {
                continue;
            }
            marks = board
                .table
                .people
                .into_iter()
                .zip(board.standing)
                .map(|(who, cell)| (who, cell.verdict))
                .filter(|(_, verdict)| *verdict != Verdict::Unaware)
                .collect();
        } else if f.standing.is_some() {
            continue;
        }
        let told = told.remove(&id).unwrap_or_default();
        let closing = closings.remove(&id).map(|closing| {
            let finals = proposition
                .answers
                .iter()
                .filter(|a| a.is_final)
                .map(|a| a.id)
                .collect();
            ListedClosing {
                reopen: closing.reopen(&finals, limits.contains_key(&id)),
                chapter: closing.chapter,
                scene: closing.scene,
            }
        });
        list.push(PropositionSummary {
            closing,
            proposition,
            people: told.people.into_iter().collect(),
            speakers: told.speakers.into_iter().collect(),
            turn_count: told.turns,
            lost_turn_count: told.lost,
            chapters: told.chapters,
            latest: told.latest,
            marks,
        });
    }
    Ok(list)
}

#[derive(Default)]
struct Told {
    people: BTreeSet<TurnSubject>,
    speakers: BTreeSet<TurnSubject>,
    turns: usize,
    lost: usize,
    chapters: Vec<ChapterId>,
    latest: Option<LatestTurn>,
}

/// Phần lượt của mọi mệnh đề trong ngữ cảnh bằng ba câu đọc, không đọc riêng từng mệnh đề.
fn told(
    tx: &Transaction,
    map: &ClosingMap,
    ctx: ContextId,
) -> Result<HashMap<Uuid, Told>, AppError> {
    let mut stmt = tx.prepare_cached(
        "SELECT proposition_id, turn_id, turn_kind, before_story, chapter_id, scene_id, sort
             FROM prop_turns
             WHERE context_id=?1
             AND hidden=0
             AND orphan_code='none'",
    )?;
    let mut rows = stmt.query([ctx.to_bytes()])?;
    let mut turns = Vec::new();
    while let Some(r) = rows.next()? {
        let place = NarrativePlace::read(r, 3)?;
        let position = map.order.position_of(place);
        let id = uuid(r, 1)?;
        let turn = LatestTurn {
            id,
            kind: TurnKind::from_code(&r.get::<_, String>(2)?)?,
            chapter: map.order.current_chapter(place.chapter(), place.scene()),
            scene: place.scene().filter(|_| map.order.scenes.is_some()),
            before_story: place.is_before_story(),
        };
        let key = (position.is_none(), position, r.get::<_, i64>(6)?, id);
        turns.push((key, uuid(r, 0)?, turn));
    }
    turns.sort_by_key(|(key, ..)| *key);
    let mut told = HashMap::<_, Told>::new();
    for (_, proposition, turn) in turns {
        let told = told.entry(proposition).or_default();
        told.turns += 1;
        if let Some(chapter) = turn.chapter
            && !told.chapters.contains(&chapter)
        {
            told.chapters.push(chapter);
        }
        told.latest = Some(turn);
    }
    let mut stmt = tx.prepare_cached(
        "SELECT DISTINCT t.proposition_id, p.subject_id, p.role_code='from'
             FROM prop_turns t
             JOIN prop_turn_people p ON p.turn_id=t.turn_id
             WHERE t.context_id=?1
             AND t.hidden=0
             AND t.orphan_code='none'",
    )?;
    let mut rows = stmt.query([ctx.to_bytes()])?;
    while let Some(r) = rows.next()? {
        let who = r
            .get::<_, Option<[u8; 16]>>(1)?
            .map_or(TurnSubject::Reader, |id| {
                TurnSubject::Profile(Uuid::from_bytes(id))
            });
        let told = told.entry(uuid(r, 0)?).or_default();
        told.people.insert(who);
        if r.get(2)? {
            told.speakers.insert(who);
        }
    }
    let mut stmt = tx.prepare_cached(
        "SELECT proposition_id
             FROM prop_turns
             WHERE context_id=?1
             AND orphan_code<>'none'
             AND orphan_hidden=0",
    )?;
    let mut rows = stmt.query([ctx.to_bytes()])?;
    while let Some(r) = rows.next()? {
        told.entry(uuid(r, 0)?).or_default().lost += 1;
    }
    Ok(told)
}
