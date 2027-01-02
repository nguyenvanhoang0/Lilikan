//! P-M70. Hai nguồn báo dùng cùng ảnh chụp và cùng quy tắc ưu tiên.
use super::{
    closings::ClosingMap,
    shift::{self, Moved},
    turn_read::NarrativeOrder,
    *,
};
use crate::{
    common::id::VolumeId,
    contracts::scene_change::{SceneChange, SceneChangeHook},
    foundation::{
        n2_library::{
            NarrativeChange, NarrativeChangeHook, NarrativeKind,
            review::{self, TurnReview},
        },
        n6_framework::configuration::read_scope_setting,
    },
};
use std::{any::Any, collections::HashSet};

/// Điểm nối cho N2 và Timeline. Lựa chọn hộp xóa thắng thiết lập của Truyện.
pub struct PropositionPlaces<'a, T> {
    pub timeline: &'a T,
    pub hide: Option<bool>,
}

enum Affected {
    Scenes(HashSet<Uuid>),
    Chapters(HashSet<ChapterId>),
    Proposition(Option<Uuid>),
    Turn(Uuid),
}

impl NarrativePlace {
    fn touched(self, by: &Affected) -> bool {
        match by {
            Affected::Scenes(ids) => self.scene().is_some_and(|id| ids.contains(&id)),
            Affected::Chapters(ids) => self.chapter().is_some_and(|id| ids.contains(&id)),
            _ => false,
        }
    }
    fn current(self, order: &NarrativeOrder) -> Self {
        match self {
            Self::Scene {
                chapter_id,
                scene_id,
            } => Self::Scene {
                chapter_id: order.current_chapter(chapter_id, Some(scene_id)),
                scene_id,
            },
            _ => self,
        }
    }
}
struct Row {
    proposition: Uuid,
    start: NarrativePlace,
    active: bool,
    turn: Option<TurnRow>,
}
struct TurnRow {
    id: Uuid,
    place: NarrativePlace,
    old: String,
    hidden: bool,
    orphan_hidden: bool,
}
impl Row {
    fn affected(&self, by: &Affected) -> bool {
        match by {
            Affected::Proposition(id) => id.is_none_or(|id| id == self.proposition),
            Affected::Turn(id) => self.turn.as_ref().is_some_and(|turn| turn.id == *id),
            _ => {
                self.start.touched(by)
                    || self
                        .turn
                        .as_ref()
                        .is_some_and(|turn| turn.place.touched(by))
            }
        }
    }
}
impl TurnRow {
    fn code(
        &self,
        start: NarrativePlace,
        order: &NarrativeOrder,
        active: &HashSet<ChapterId>,
    ) -> &str {
        // Nền không dựa vào Chương hay cảnh nào nên không có chỗ để mất.
        if self.place.is_before_story() {
            return "none";
        }
        if self.place.chapter().is_some_and(|c| !active.contains(&c)) {
            return "chapter_archived";
        }
        let Some(scenes) = &order.scenes else {
            return if self.old == "chapter_archived" {
                "none"
            } else {
                &self.old
            };
        };
        if self.place.scene().is_some_and(|s| !scenes.contains_key(&s)) {
            return "scene_deleted";
        }
        if let (Some(at), Some(start)) = (
            order.standing(self.place, active),
            order.standing(start, active),
        ) && at < start
        {
            return "scene_moved";
        }
        "none"
    }
}

// LEFT JOIN để dời được cả mốc của mệnh đề chưa có lượt.
fn affected(tx: &Transaction, ctx: ContextId, by: &Affected) -> Result<Vec<Row>, AppError> {
    let mut stmt = tx.prepare_cached(
        "SELECT p.proposition_id,p.start_before_story,p.start_chapter_id,p.start_scene_id,
 o.lifecycle='active',t.turn_id,t.before_story,t.chapter_id,t.scene_id,t.orphan_code,t.hidden,t.orphan_hidden
 FROM prop_propositions p JOIN objects o ON o.object_id=p.proposition_id
 LEFT JOIN prop_turns t ON t.context_id=p.context_id AND t.proposition_id=p.proposition_id
 WHERE p.context_id=?1 AND o.presence='present'",
    )?;
    let mut rows = stmt.query([ctx.to_bytes()])?;
    let mut selected = Vec::new();
    while let Some(r) = rows.next()? {
        let turn = match r.get::<_, Option<[u8; 16]>>(5)? {
            Some(id) => Some(TurnRow {
                id: Uuid::from_bytes(id),
                place: NarrativePlace::read(r, 6)?,
                old: r.get(9)?,
                hidden: r.get(10)?,
                orphan_hidden: r.get(11)?,
            }),
            None => None,
        };
        let row = Row {
            proposition: uuid(r, 0)?,
            start: NarrativePlace::read(r, 1)?,
            active: r.get(4)?,
            turn,
        };
        if row.affected(by) {
            selected.push(row)
        }
    }
    Ok(selected)
}

/// Chỗ đóng theo cảnh, để Chương đã lưu đi theo cảnh như ở lượt (P-M91 Bất biến 7).
/// Đọc riêng vì chỗ đóng có thể ở cảnh không có lượt nào.
fn affected_closings(
    tx: &Transaction,
    ctx: ContextId,
    by: &Affected,
) -> Result<Vec<(Uuid, NarrativePlace)>, AppError> {
    let mut stmt = tx.prepare_cached(
        "SELECT proposition_id,0,chapter_id,scene_id FROM prop_closings
 WHERE context_id=?1 AND scene_id IS NOT NULL",
    )?;
    let mut rows = stmt.query([ctx.to_bytes()])?;
    let mut selected = Vec::new();
    while let Some(r) = rows.next()? {
        let (id, place) = (uuid(r, 0)?, NarrativePlace::read(r, 1)?);
        if match by {
            Affected::Proposition(target) => target.is_none_or(|target| target == id),
            _ => place.touched(by),
        } {
            selected.push((id, place))
        }
    }
    Ok(selected)
}

pub(super) fn active_chapters(
    tx: &Transaction,
    ctx: ContextId,
) -> Result<HashSet<ChapterId>, AppError> {
    // Cùng điều kiện với N2 read_chapters, gồm cả vòng đời Quyển.
    let mut stmt = tx.prepare_cached(
        "SELECT p.chapter_id FROM chapter_placements p
 JOIN chapters c USING(chapter_id) JOIN objects o ON o.object_id=c.chapter_id
 LEFT JOIN volumes v ON v.volume_id=p.volume_id LEFT JOIN objects vo ON vo.object_id=v.volume_id
 WHERE p.context_id=?1 AND c.detached=0 AND o.lifecycle='active' AND o.presence='present'
 AND (p.volume_id IS NULL OR (v.detached=0 AND vo.lifecycle='active' AND vo.presence='present'))",
    )?;
    Ok(stmt
        .query_map([ctx.to_bytes()], |r| uuid(r, 0).map(ChapterId))?
        .collect::<Result<_, _>>()?)
}

impl<T: for<'a> timeline::TimelineProvider<Transaction<'a>>> PropositionPlaces<'_, T> {
    /// Tính lại một mệnh đề hoặc cả ngữ cảnh. Trả nguyên lỗi cổng và lỗi giao dịch.
    pub fn recalculate(
        &self,
        tx: &Transaction,
        ctx: ContextId,
        id: Option<Uuid>,
        now: UtcMs,
    ) -> Result<(), AppError> {
        self.refresh(tx, ctx, Affected::Proposition(id), now)
            .map(|_| ())
    }
    pub(super) fn refresh_turn(
        &self,
        tx: &Transaction,
        ctx: ContextId,
        id: Uuid,
        order: &NarrativeOrder,
        now: UtcMs,
    ) -> Result<(), AppError> {
        let rows = affected(tx, ctx, &Affected::Turn(id))?;
        self.refresh_rows(tx, ctx, rows, order, now)
    }
    /// Trả thứ tự kể đã đọc, trống khi không lượt hay chỗ đóng nào bị động tới.
    fn refresh(
        &self,
        tx: &Transaction,
        ctx: ContextId,
        by: Affected,
        now: UtcMs,
    ) -> Result<Option<NarrativeOrder>, AppError> {
        let rows = affected(tx, ctx, &by)?;
        let closings = affected_closings(tx, ctx, &by)?;
        if rows.is_empty() && closings.is_empty() {
            return Ok(None);
        }
        let order = NarrativeOrder::load(tx, self.timeline, ctx)?;
        if order.scenes.is_none() && matches!(by, Affected::Scenes(_)) {
            return Ok(None);
        }
        for (proposition, stored) in closings {
            let chapter = stored.current(&order).chapter();
            if chapter != stored.chapter() {
                tx.prepare_cached(
                    "UPDATE prop_closings SET chapter_id=?3
                     WHERE context_id=?1 AND proposition_id=?2",
                )?
                .execute(params![
                    ctx.to_bytes(),
                    proposition.as_bytes(),
                    chapter.map(|c| c.to_bytes())
                ])?;
            }
        }
        self.refresh_rows(tx, ctx, rows, &order, now)?;
        Ok(Some(order))
    }

    /// Nhãn trước khi dời, giữ tới lúc thao tác ghi xong.
    fn hold(
        &self,
        tx: &Transaction,
        ctx: ContextId,
        moved: &Moved,
    ) -> Result<Option<Box<dyn Any>>, AppError> {
        let held = shift::hold(tx, self.timeline, ctx, moved)?;
        Ok(held.map(|held| Box::new(held) as _))
    }

    /// Cập nhật lượt mất cảnh rồi mới so nhãn, vì bảng bỏ lượt mất cảnh.
    fn settle(
        &self,
        tx: &Transaction,
        ctx: ContextId,
        moved: &Moved,
        held: Option<Box<dyn Any>>,
        now: UtcMs,
    ) -> Result<(), AppError> {
        let by = match moved {
            Moved::Chapters(ids) => Affected::Chapters(ids.iter().copied().collect()),
            Moved::Scenes(ids) => Affected::Scenes(ids.iter().copied().collect()),
        };
        let Some(order) = self.refresh(tx, ctx, by, now)? else {
            return Ok(());
        };
        let map = ClosingMap {
            order,
            active: active_chapters(tx, ctx)?,
        };
        let held = held.and_then(|held| held.downcast::<shift::Kept>().ok());
        shift::compare(tx, &map, ctx, moved, held.map(|held| *held), now)
    }

    fn refresh_rows(
        &self,
        tx: &Transaction,
        ctx: ContextId,
        rows: Vec<Row>,
        order: &NarrativeOrder,
        now: UtcMs,
    ) -> Result<(), AppError> {
        let active = active_chapters(tx, ctx)?;
        let story = StoryId(tx.query_row(
            "SELECT scope_id FROM contexts WHERE context_id=?1",
            [ctx.to_bytes()],
            |r| uuid(r, 0),
        )?);
        let on = match enabled(tx, ctx) {
            Ok(_) => true,
            Err(e) if e.code == "module.off" => false,
            Err(e) => return Err(e),
        };
        let hide = match self.hide {
            Some(value) => value,
            None => read_scope_setting(
                tx,
                Some(ScopeTarget::Story(story)),
                "prop.hide_orphans_on_delete",
            )?
            .as_bool()
            .ok_or_else(|| AppError::new("db.integrity"))?,
        };
        let mut updated = HashSet::new();
        for row in rows {
            let start = row.start.current(order);
            if start != row.start && updated.insert(row.proposition) {
                tx.prepare_cached(
                    "UPDATE prop_propositions SET start_chapter_id=?3
                     WHERE context_id=?1 AND proposition_id=?2",
                )?
                .execute(params![
                    ctx.to_bytes(),
                    row.proposition.as_bytes(),
                    start.chapter().map(|c| c.to_bytes())
                ])?;
            }
            let Some(mut turn) = row.turn else {
                continue;
            };
            let stored = turn.place;
            turn.place = stored.current(order);
            let code = turn.code(start, order, &active);
            let hidden = code != "none"
                && (turn.orphan_hidden
                    || (code != turn.old
                        && hide
                        && matches!(code, "chapter_archived" | "scene_deleted")));
            if stored != turn.place || code != turn.old || hidden != turn.orphan_hidden {
                tx.prepare_cached(
                    "UPDATE prop_turns SET chapter_id=?2, orphan_code=?3, orphan_hidden=?4
                     WHERE turn_id=?1",
                )?
                .execute(params![
                    turn.id.as_bytes(),
                    turn.place.chapter().map(|c| c.to_bytes()),
                    code,
                    hidden
                ])?;
            }
            review::sync_turn_review(
                tx,
                TurnReview {
                    scope: story.0,
                    context: ctx,
                    proposition: row.proposition,
                    turn: turn.id,
                    code,
                    visible: row.active && !turn.hidden && !hidden,
                    enabled: on,
                },
                now,
            )?;
        }
        Ok(())
    }
}
impl<T: for<'a> timeline::TimelineProvider<Transaction<'a>>> NarrativeChangeHook
    for PropositionPlaces<'_, T>
{
    /// Chỉ lượt dời mới biết trước Chương, nên chỉ nó mới mở việc nhãn đổi.
    fn before(
        &self,
        tx: &Transaction,
        context: ContextId,
        chapters: &[ChapterId],
    ) -> Result<Option<Box<dyn Any>>, AppError> {
        self.hold(tx, context, &Moved::Chapters(chapters))
    }
    fn apply(&self, tx: &Transaction, change: &NarrativeChange) -> Result<(), AppError> {
        NarrativeChangeHook::apply_after(self, tx, change, None)
    }
    fn apply_after(
        &self,
        tx: &Transaction,
        change: &NarrativeChange,
        held: Option<Box<dyn Any>>,
    ) -> Result<(), AppError> {
        let (NarrativeKind::Archived(ids)
        | NarrativeKind::Restored(ids)
        | NarrativeKind::Moved(ids)) = &change.kind;
        let moved = Moved::Chapters(ids);
        self.settle(tx, change.context_id, &moved, held, change.now)
    }
}
impl<T: for<'a> timeline::TimelineProvider<Transaction<'a>>> SceneChangeHook
    for PropositionPlaces<'_, T>
{
    fn before(
        &self,
        tx: &Transaction,
        context: ContextId,
        scenes: Option<&[Uuid]>,
    ) -> Result<Option<Box<dyn Any>>, AppError> {
        self.hold(tx, context, &Moved::Scenes(scenes.unwrap_or_default()))
    }
    fn apply(&self, tx: &Transaction, change: &SceneChange) -> Result<(), AppError> {
        SceneChangeHook::apply_after(self, tx, change, None)
    }
    fn apply_after(
        &self,
        tx: &Transaction,
        change: &SceneChange,
        held: Option<Box<dyn Any>>,
    ) -> Result<(), AppError> {
        let moved = Moved::Scenes(change.scenes);
        self.settle(tx, change.context_id, &moved, held, change.now)
    }
}

pub(super) fn sync_visibility(
    tx: &Transaction,
    ctx: ContextId,
    story: StoryId,
    proposition: Uuid,
    turn: &Turn,
    now: UtcMs,
) -> Result<(), AppError> {
    review::sync_turn_review(
        tx,
        TurnReview {
            scope: story.0,
            context: ctx,
            proposition,
            turn: turn.id,
            code: &turn.orphan,
            visible: !turn.hidden && !turn.orphan_hidden,
            enabled: true,
        },
        now,
    )
}

/// Ẩn riêng lượt mất cảnh. Trả input.invalid nếu lượt đã có chỗ, notfound.object nếu sai ngữ cảnh.
pub fn set_orphan_hidden(
    vault: &Vault,
    ctx: ContextId,
    id: Uuid,
    hidden: bool,
    now: UtcMs,
) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let mut stored = turn_read::stored_turn(tx, id)?
            .filter(|s| s.context == ctx)
            .ok_or_else(|| AppError::new("notfound.object"))?;
        let story = turns::writable(tx, ctx, stored.proposition)?;
        if stored.turn.orphan == "none" {
            return Err(invalid("turn_id"));
        }
        tx.execute(
            "UPDATE prop_turns SET orphan_hidden=?2 WHERE turn_id=?1",
            params![id.as_bytes(), hidden],
        )?;
        stored.turn.orphan_hidden = hidden;
        sync_visibility(tx, ctx, story, stored.proposition, &stored.turn, now)
    })
}

/// Chỗ sắp vào Lưu trữ.
#[derive(Clone, Copy)]
pub(super) enum LeavingPlace {
    Chapter(ChapterId),
    Volume(VolumeId),
}

/// Số lượt của mệnh đề đang dùng đứng ở Chương sắp cất, và số lượt trong đó sẽ thành việc mới ở
/// Cần xử lý. Chỉ đếm Chương đang được kể. Công cụ tắt thì không có gì để hỏi, trả 0.
/// Truyện đang ở Lưu trữ trả `notfound.archived`, ngữ cảnh không phải của Truyện trả `input.invalid`.
pub(super) fn chapter_turns_count(
    vault: &Vault,
    ctx: ContextId,
    target: LeavingPlace,
) -> Result<(i64, i64), AppError> {
    vault.read(DbFile::Workspace, |db| {
        let story = story_of(db, ctx)?;
        if db.query_row(
            "SELECT lifecycle<>'active' FROM objects WHERE object_id=?1",
            [story.0.as_bytes()],
            |r| r.get::<_, bool>(0),
        )? {
            return Err(AppError::new("notfound.archived")
                .with_detail(serde_json::json!({ "story_id": story.0 }).to_string()));
        }
        match enabled(db, ctx) {
            Ok(_) => {}
            Err(e) if e.code == "module.off" => return Ok((0, 0)),
            Err(e) => return Err(e),
        }
        let (chapter, volume) = match target {
            LeavingPlace::Chapter(id) => (Some(id.to_bytes()), None),
            LeavingPlace::Volume(id) => (None, Some(id.to_bytes())),
        };
        Ok(db.query_row(
            "SELECT count(*),
 coalesce(sum(t.hidden=0 AND t.orphan_hidden=0 AND t.orphan_code='none'),0)
 FROM prop_turns t JOIN objects o ON o.object_id=t.proposition_id
 JOIN chapter_placements p ON p.context_id=t.context_id AND p.chapter_id=t.chapter_id
 JOIN objects c ON c.object_id=p.chapter_id
 WHERE t.context_id=?1 AND (p.chapter_id=?2 OR p.volume_id=?3)
 AND o.lifecycle='active' AND o.presence='present'
 AND c.lifecycle='active' AND c.presence='present'",
            params![ctx.to_bytes(), chapter, volume],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?)
    })
}
