//! P-M70. Hai nguồn báo dùng cùng ảnh chụp và cùng quy tắc ưu tiên.
use super::{turn_read::NarrativeOrder, *};
use crate::{
    contracts::scene_change::{SceneChange, SceneChangeHook},
    foundation::{
        n2_library::{
            NarrativeChange, NarrativeChangeHook, NarrativeKind,
            review::{self, TurnReview},
        },
        n6_framework::configuration::read_scope_setting,
    },
};
use std::collections::HashSet;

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

#[derive(Clone, Copy)]
struct Place {
    chapter: Option<ChapterId>,
    scene: Option<Uuid>,
}
impl Place {
    fn read(r: &rusqlite::Row<'_>, i: usize) -> rusqlite::Result<Self> {
        let id = |i| {
            r.get::<_, Option<[u8; 16]>>(i)
                .map(|v| v.map(Uuid::from_bytes))
        };
        Ok(Self {
            chapter: id(i)?.map(ChapterId),
            scene: id(i + 1)?,
        })
    }
    fn touched(self, by: &Affected) -> bool {
        match by {
            Affected::Scenes(ids) => self.scene.is_some_and(|id| ids.contains(&id)),
            Affected::Chapters(ids) => self.chapter.is_some_and(|id| ids.contains(&id)),
            _ => false,
        }
    }
    fn current(self, order: &NarrativeOrder) -> Self {
        Self {
            chapter: order.current_chapter(self.chapter, self.scene),
            ..self
        }
    }
    // P-M41 lùi về Chương để xếp danh sách. Mốc chưa đặt không dùng được để so.
    fn position(self, order: &NarrativeOrder, active: &HashSet<ChapterId>) -> Option<(usize, u64)> {
        if !active.contains(&self.chapter?) {
            return None;
        }
        if let Some(scene) = self.scene {
            order.scenes.as_ref()?.get(&scene)?.0?;
        }
        order.position(self.chapter, self.scene)
    }
}
struct Row {
    proposition: Uuid,
    start: Place,
    active: bool,
    turn: Option<Uuid>,
    place: Place,
    old: String,
    hidden: bool,
    orphan_hidden: bool,
}
impl Row {
    fn affected(&self, by: &Affected) -> bool {
        match by {
            Affected::Proposition(id) => id.is_none_or(|id| id == self.proposition),
            Affected::Turn(id) => self.turn == Some(*id),
            _ => self.start.touched(by) || self.place.touched(by),
        }
    }
    fn code(&self, order: &NarrativeOrder, active: &HashSet<ChapterId>) -> &str {
        if self.place.chapter.is_some_and(|c| !active.contains(&c)) {
            return "chapter_archived";
        }
        let Some(scenes) = &order.scenes else {
            return if self.old == "chapter_archived" {
                "none"
            } else {
                &self.old
            };
        };
        if self.place.scene.is_some_and(|s| !scenes.contains_key(&s)) {
            return "scene_deleted";
        }
        if let (Some(at), Some(start)) = (
            self.place.position(order, active),
            self.start.position(order, active),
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
        "SELECT p.proposition_id,p.start_chapter_id,p.start_scene_id,o.lifecycle='active',
 t.turn_id,t.chapter_id,t.scene_id,t.orphan_code,t.hidden,t.orphan_hidden
 FROM prop_propositions p JOIN objects o ON o.object_id=p.proposition_id
 LEFT JOIN prop_turns t ON t.context_id=p.context_id AND t.proposition_id=p.proposition_id
 WHERE p.context_id=?1 AND o.presence='present'",
    )?;
    let rows = stmt.query_map([ctx.to_bytes()], |r| {
        Ok(Row {
            proposition: uuid(r, 0)?,
            start: Place::read(r, 1)?,
            active: r.get(3)?,
            turn: r.get::<_, Option<[u8; 16]>>(4)?.map(Uuid::from_bytes),
            place: Place::read(r, 5)?,
            old: r.get::<_, Option<String>>(7)?.unwrap_or_default(),
            hidden: r.get::<_, Option<bool>>(8)?.unwrap_or_default(),
            orphan_hidden: r.get::<_, Option<bool>>(9)?.unwrap_or_default(),
        })
    })?;
    let mut selected = Vec::new();
    for row in rows {
        let row = row?;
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
) -> Result<Vec<(Uuid, Place)>, AppError> {
    let mut stmt = tx.prepare_cached(
        "SELECT proposition_id,chapter_id,scene_id FROM prop_closings
 WHERE context_id=?1 AND scene_id IS NOT NULL",
    )?;
    let rows = stmt.query_map([ctx.to_bytes()], |r| Ok((uuid(r, 0)?, Place::read(r, 1)?)))?;
    let mut selected = Vec::new();
    for row in rows {
        let (id, place) = row?;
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
    fn refresh(
        &self,
        tx: &Transaction,
        ctx: ContextId,
        by: Affected,
        now: UtcMs,
    ) -> Result<(), AppError> {
        let rows = affected(tx, ctx, &by)?;
        let closings = affected_closings(tx, ctx, &by)?;
        if rows.is_empty() && closings.is_empty() {
            return Ok(());
        }
        let order = NarrativeOrder::load(tx, self.timeline, ctx)?;
        if order.scenes.is_none() && matches!(by, Affected::Scenes(_)) {
            return Ok(());
        }
        for (proposition, stored) in closings {
            let chapter = stored.current(&order).chapter;
            if chapter != stored.chapter {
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
        self.refresh_rows(tx, ctx, rows, &order, now)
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
        for mut row in rows {
            let start = row.start.current(order);
            if start.chapter != row.start.chapter && updated.insert(row.proposition) {
                tx.prepare_cached(
                    "UPDATE prop_propositions SET start_chapter_id=?3
                     WHERE context_id=?1 AND proposition_id=?2",
                )?
                .execute(params![
                    ctx.to_bytes(),
                    row.proposition.as_bytes(),
                    start.chapter.map(|c| c.to_bytes())
                ])?;
            }
            row.start = start;
            let Some(id) = row.turn else { continue };
            let stored = row.place.chapter;
            row.place = row.place.current(order);
            let code = row.code(order, &active);
            let hidden = code != "none"
                && (row.orphan_hidden
                    || (code != row.old
                        && hide
                        && matches!(code, "chapter_archived" | "scene_deleted")));
            if stored != row.place.chapter || code != row.old || hidden != row.orphan_hidden {
                tx.prepare_cached(
                    "UPDATE prop_turns SET chapter_id=?2, orphan_code=?3, orphan_hidden=?4
                     WHERE turn_id=?1",
                )?
                .execute(params![
                    id.as_bytes(),
                    row.place.chapter.map(|c| c.to_bytes()),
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
                    turn: id,
                    code,
                    visible: row.active && !row.hidden && !hidden,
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
    fn apply(&self, tx: &Transaction, change: &NarrativeChange) -> Result<(), AppError> {
        let (NarrativeKind::Archived(ids)
        | NarrativeKind::Restored(ids)
        | NarrativeKind::Moved(ids)) = &change.kind;
        self.refresh(
            tx,
            change.context_id,
            Affected::Chapters(ids.iter().copied().collect()),
            change.now,
        )
    }
}
impl<T: for<'a> timeline::TimelineProvider<Transaction<'a>>> SceneChangeHook
    for PropositionPlaces<'_, T>
{
    fn apply(&self, tx: &Transaction, change: &SceneChange) -> Result<(), AppError> {
        self.refresh(
            tx,
            change.context_id,
            Affected::Scenes(change.scenes.iter().copied().collect()),
            change.now,
        )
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
