//! N2 · Giữ vị trí khi Lưu trữ và báo thay đổi mạch kể ngay trong giao dịch.
use super::{
    Chapter,
    chapter::read_chapters,
    storage::story_context,
    structure::{Change, record_changes},
    volume::archive_children,
    volume_lifecycle::{
        VolumeLifecycleAction, VolumeLifecycleHook, VolumeLifecycleOperation, move_placements,
    },
    volume_restore_items::{require_unchanged_volume, volume_items},
    volume_undo::previous_placements,
};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ChapterId, ContextId, OpId, StoryId, VolumeId},
    },
    foundation::n1_vault::{
        archive::{ArchiveOperation, archive_with_undo, restore},
        object_registry::read_object,
        storage::{DbFile, Vault},
    },
};
use rusqlite::{OptionalExtension, Transaction, params};
use serde_json::json;
use std::{any::Any, collections::HashSet};
use uuid::Uuid;

/// Yêu cầu theo gốc của lượt, mặc định ở ngữ cảnh chính.
#[derive(Clone, Copy)]
pub struct LifecycleReq<T> {
    pub op_id: OpId,
    pub story_id: StoryId,
    pub context_id: Option<ContextId>,
    pub id: T,
}

/// Chỉ chứa Chương đổi trạng thái, theo thứ tự kể. `Moved` theo thứ tự kể sau khi dời.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NarrativeKind {
    Moved(Vec<ChapterId>),
    Archived(Vec<ChapterId>),
    Restored(Vec<ChapterId>),
}
/// Một lượt làm thay đổi dãy Chương đang được kể.
pub struct NarrativeChange {
    pub op_id: OpId,
    pub story_id: StoryId,
    pub context_id: ContextId,
    pub now: UtcMs,
    pub kind: NarrativeKind,
}
/// Mô-đun nghe mạch kể trước và sau khi ghi. Lỗi ở lần nào cũng quay lui toàn bộ lượt.
pub trait NarrativeChangeHook {
    /// Đọc phần mô-đun cần giữ khi kho còn ở trạng thái cũ, trong cùng giao dịch. Không được ghi.
    /// `chapters` là các Chương sẽ đổi chỗ, theo thứ tự kể sau khi dời; Lưu trữ và khôi phục
    /// chưa biết trước nên truyền rỗng. Lượt không đổi mạch kể thì thứ trả về bị bỏ.
    fn before(
        &self,
        _tx: &Transaction<'_>,
        _context_id: ContextId,
        _chapters: &[ChapterId],
    ) -> Result<Option<Box<dyn Any>>, AppError> {
        Ok(None)
    }
    /// Ghi phần thuộc mô-đun trong giao dịch N2, chuyển nguyên lỗi nghiệp vụ cho bên gọi.
    fn apply(&self, tx: &Transaction<'_>, change: &NarrativeChange) -> Result<(), AppError>;
    /// N2 gọi sau khi ghi, `held` là đúng thứ [`Self::before`] trả về ở lượt này.
    fn apply_after(
        &self,
        tx: &Transaction<'_>,
        change: &NarrativeChange,
        _held: Option<Box<dyn Any>>,
    ) -> Result<(), AppError> {
        self.apply(tx, change)
    }
}

impl NarrativeChange {
    /// Trả cho mỗi mô-đun đúng thứ nó đã giữ, theo thứ tự danh sách.
    pub(super) fn notify(
        &self,
        tx: &Transaction<'_>,
        listeners: Listeners,
    ) -> Result<(), AppError> {
        let mut held = listeners.held.into_iter();
        for hook in listeners.hooks {
            hook.apply_after(tx, self, held.next().flatten())?;
        }
        Ok(())
    }
}

/// Các mô-đun của một lượt và thứ chúng giữ từ lần gọi trước. Bỏ giá trị này là bỏ thứ đã giữ.
pub(super) struct Listeners<'a> {
    hooks: &'a [&'a dyn NarrativeChangeHook],
    held: Vec<Option<Box<dyn Any>>>,
}
impl<'a> Listeners<'a> {
    /// Gọi lần trước. Bên gọi chưa được ghi gì trong lượt.
    fn call(
        tx: &Transaction<'_>,
        context_id: ContextId,
        chapters: &[ChapterId],
        hooks: &'a [&'a dyn NarrativeChangeHook],
    ) -> Result<Self, AppError> {
        let held = hooks
            .iter()
            .map(|hook| hook.before(tx, context_id, chapters))
            .collect::<Result<_, _>>()?;
        Ok(Self { hooks, held })
    }

    /// Lần gọi trước của lượt dời `moved`. `foretell` tính thứ tự kể sẽ có mà không đọc kho; thứ tự
    /// không đổi, hoặc lượt sắp bị từ chối (`None`), thì không gọi mô-đun nào.
    pub(super) fn before_move(
        tx: &Transaction<'_>,
        context_id: ContextId,
        before: &[Chapter],
        moved: &[ChapterId],
        hooks: &'a [&'a dyn NarrativeChangeHook],
        foretell: impl FnOnce() -> Option<Vec<ChapterId>>,
    ) -> Result<Self, AppError> {
        let order = if hooks.is_empty() { None } else { foretell() };
        match order {
            Some(order) if !before.iter().map(|c| &c.chapter_id).eq(&order) => {
                Self::call(tx, context_id, &in_order(order, moved), hooks)
            }
            _ => Ok(Self {
                hooks,
                held: vec![],
            }),
        }
    }
}

/// Các Chương `moved` theo thứ tự kể `order`.
pub(super) fn in_order(
    order: impl IntoIterator<Item = ChapterId>,
    moved: &[ChapterId],
) -> Vec<ChapterId> {
    let moved: HashSet<_> = moved.iter().collect();
    order.into_iter().filter(|id| moved.contains(id)).collect()
}

pub(super) struct Sequence<'a> {
    story_id: StoryId,
    context_id: ContextId,
    op_id: OpId,
    now: UtcMs,
    before: Vec<Chapter>,
    listeners: Listeners<'a>,
}
impl<'a> Sequence<'a> {
    /// Gọi lần trước rồi giữ dãy Chương đang kể. Chạy trước khi lượt ghi.
    pub(super) fn capture(
        tx: &Transaction<'_>,
        story_id: StoryId,
        context_id: ContextId,
        op_id: OpId,
        now: UtcMs,
        hooks: &'a [&'a dyn NarrativeChangeHook],
    ) -> Result<Self, AppError> {
        let listeners = Listeners::call(tx, context_id, &[], hooks)?;
        let before = if hooks.is_empty() {
            vec![]
        } else {
            read_chapters(tx, context_id)?
        };
        Ok(Self {
            story_id,
            context_id,
            op_id,
            now,
            before,
            listeners,
        })
    }
    pub(super) fn finish(self, tx: &Transaction<'_>, restoring: bool) -> Result<(), AppError> {
        if self.listeners.hooks.is_empty() {
            return Ok(());
        }
        let after = read_chapters(tx, self.context_id)?;
        let (source, other) = if restoring {
            (&after, &self.before)
        } else {
            (&self.before, &after)
        };
        let unchanged: HashSet<_> = other.iter().map(|c| c.chapter_id).collect();
        let changed: Vec<_> = source
            .iter()
            .map(|c| c.chapter_id)
            .filter(|id| !unchanged.contains(id))
            .collect();
        if changed.is_empty() {
            return Ok(());
        }
        NarrativeChange {
            op_id: self.op_id,
            story_id: self.story_id,
            context_id: self.context_id,
            now: self.now,
            kind: if restoring {
                NarrativeKind::Restored(changed)
            } else {
                NarrativeKind::Archived(changed)
            },
        }
        .notify(tx, self.listeners)
    }
}

/// Lưu trữ Chương riêng. Trả conflict.state nếu còn vị trí ở nhánh khác.
pub fn archive_chapter(
    vault: &Vault,
    req: LifecycleReq<ChapterId>,
    now: UtcMs,
    hooks: &[&dyn NarrativeChangeHook],
) -> Result<(), AppError> {
    apply(
        vault,
        req.map_id(req.id.0),
        Action::ArchiveChapter,
        now,
        &[],
        hooks,
    )
}
/// Hoàn tác đúng lượt khôi phục Chương. Lượt sai hoặc vị trí đã đổi trả
/// conflict.state. Lỗi điểm nối quay lui cả liên kết Quyển và lượt Lưu trữ.
pub fn undo_restore_chapter(
    vault: &Vault,
    req: LifecycleReq<ChapterId>,
    undo_of: OpId,
    now: UtcMs,
    hooks: &[&dyn NarrativeChangeHook],
) -> Result<(), AppError> {
    apply(
        vault,
        req.map_id(req.id.0),
        Action::UndoRestore(undo_of),
        now,
        &[],
        hooks,
    )
}
/// Đưa Quyển và đúng các mục của lượt khôi phục `undo_of` về lại Lưu trữ, không bao giờ xóa Quyển.
/// Lượt không còn mới nhất, thiếu ảnh vị trí, hoặc Chương, bản thảo của Quyển đã khác: `conflict.state`.
/// `hooks` dời cảnh dự kiến, ý tưởng về Truyện như lượt Lưu trữ Quyển. Lỗi điểm nối quay lui cả lượt.
pub fn undo_restore_volume(
    vault: &Vault,
    req: LifecycleReq<VolumeId>,
    undo_of: OpId,
    now: UtcMs,
    hooks: &[&dyn VolumeLifecycleHook],
    narrative: &[&dyn NarrativeChangeHook],
) -> Result<(), AppError> {
    apply(
        vault,
        req.map_id(req.id.0),
        Action::UndoRestoreVolume(undo_of),
        now,
        hooks,
        narrative,
    )
}

/// Khôi phục Chương riêng. Trả conflict.state khi phải khôi phục từ Quyển hoặc chưa cho phép đặt ngoài.
pub fn restore_chapter(
    vault: &Vault,
    req: LifecycleReq<ChapterId>,
    outside_volume: bool,
    now: UtcMs,
    hooks: &[&dyn NarrativeChangeHook],
) -> Result<(), AppError> {
    apply(
        vault,
        req.map_id(req.id.0),
        Action::RestoreChapter(outside_volume),
        now,
        &[],
        hooks,
    )
}
/// Khôi phục đúng lượt của Quyển. Sai ngữ cảnh hoặc trùng mã lượt trả conflict.state.
/// `hooks` trả cảnh dự kiến, ý tưởng, hồ sơ mà lượt cất đó đã dời và chưa bị dời tiếp về lại Quyển.
/// Lỗi điểm nối quay lui cả lượt.
pub fn restore_volume(
    vault: &Vault,
    req: LifecycleReq<VolumeId>,
    now: UtcMs,
    hooks: &[&dyn VolumeLifecycleHook],
    narrative: &[&dyn NarrativeChangeHook],
) -> Result<(), AppError> {
    apply(
        vault,
        req.map_id(req.id.0),
        Action::RestoreVolume,
        now,
        hooks,
        narrative,
    )
}
impl<T> LifecycleReq<T> {
    fn map_id(self, id: Uuid) -> LifecycleReq<Uuid> {
        LifecycleReq {
            op_id: self.op_id,
            story_id: self.story_id,
            context_id: self.context_id,
            id,
        }
    }
}

#[derive(Clone, Copy)]
enum Action {
    ArchiveChapter,
    UndoRestore(OpId),
    RestoreChapter(bool),
    RestoreVolume,
    UndoRestoreVolume(OpId),
}
impl Action {
    fn kind(self) -> &'static str {
        match self {
            Self::ArchiveChapter | Self::UndoRestore(_) => "chapter_archive",
            Self::RestoreChapter(_) => "chapter_restore",
            Self::RestoreVolume => "volume_restore",
            Self::UndoRestoreVolume(_) => "volume_archive",
        }
    }
    fn object(self) -> &'static str {
        if matches!(self, Self::RestoreVolume | Self::UndoRestoreVolume(_)) {
            "volume"
        } else {
            "chapter"
        }
    }
    fn outside(self) -> Option<bool> {
        if let Self::RestoreChapter(flag) = self {
            Some(flag)
        } else {
            None
        }
    }
    fn undo_target(self) -> Option<OpId> {
        match self {
            Self::UndoRestore(id) | Self::UndoRestoreVolume(id) => Some(id),
            _ => None,
        }
    }
    fn restoring(self) -> bool {
        matches!(self, Self::RestoreChapter(_) | Self::RestoreVolume)
    }
}
fn conflict() -> AppError {
    AppError::new("conflict.state")
}

// Biên nhận N1 không phân biệt hoàn tác xóa với khôi phục từ Lưu trữ.
// Sau dựng lại kho chỉ N1 còn biết lượt gốc.
fn replay(
    tx: &Transaction<'_>,
    req: LifecycleReq<Uuid>,
    action: Action,
    ctx: ContextId,
) -> Result<bool, AppError> {
    let previous = tx
        .query_row(
            "SELECT s.op_kind=?2 AND s.context_id=?3 AND i.object_id=?4
             AND json_extract(i.after,'$.outside_volume') IS ?5
             AND a.root_object_id=?4 AND a.op_kind=?6 AND a.done_utc_ms IS NOT NULL
             AND (?6='restore' OR (s.undo_of_op_id IS ?7 AND a.undo_of_op_id IS ?7))
             AND (?6='archive' OR original.op_kind='archive')
             FROM structure_ops s LEFT JOIN structure_op_items i ON i.op_id=s.op_id AND i.item_no=0
             LEFT JOIN archive_ops a ON a.op_id=s.op_id
             LEFT JOIN archive_ops original ON original.op_id=a.undo_of_op_id
             WHERE s.op_id=?1 OR s.operation_id=?1",
            params![
                req.op_id.to_bytes(),
                action.kind(),
                ctx.to_bytes(),
                req.id.as_bytes(),
                action.outside(),
                if action.restoring() {
                    "restore"
                } else {
                    "archive"
                },
                action.undo_target().map(|id| id.to_bytes())
            ],
            |r| r.get::<_, Option<bool>>(0),
        )
        .optional()?;
    match previous {
        Some(Some(true)) => Ok(true),
        Some(_) => Err(conflict()),
        None => {
            if tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM archive_ops WHERE op_id=?1)",
                [req.op_id.to_bytes()],
                |r| r.get::<_, bool>(0),
            )? {
                return Err(conflict());
            }
            Ok(false)
        }
    }
}

fn apply(
    vault: &Vault,
    req: LifecycleReq<Uuid>,
    action: Action,
    now: UtcMs,
    volume_hooks: &[&dyn VolumeLifecycleHook],
    hooks: &[&dyn NarrativeChangeHook],
) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let ctx = story_context(tx, req.story_id, None)?;
        if req.context_id.is_some_and(|id| id != ctx) {
            return Err(conflict());
        }
        if replay(tx, req, action, ctx)? {
            return Ok(());
        }
        let root = read_object(tx, req.id)?
            .filter(|o| {
                o.kind == action.object()
                    && o.owner_scope_id == Some(req.story_id.0)
                    && o.presence == "present"
            })
            .ok_or_else(|| AppError::new("notfound.object"))?;
        let seq = Sequence::capture(tx, req.story_id, ctx, req.op_id, now, hooks)?;
        let op = ArchiveOperation {
            op_id: req.op_id,
            root_object_id: req.id,
            reason: None,
            now,
        };
        let mut before = json!({"lifecycle":root.lifecycle});
        let mut items = vec![];
        if let Action::UndoRestoreVolume(target) = action {
            // Kiểm Chương ở nhánh dưới không áp cho Quyển nên phải rẽ trước.
            require_unchanged_volume(tx, ctx, req.id, target)?;
            let lifecycle = VolumeLifecycleOperation {
                story_id: req.story_id,
                volume_id: VolumeId(req.id),
                context_id: ctx,
                op_id: req.op_id,
                action: VolumeLifecycleAction::Archive,
            };
            items = move_placements(tx, &lifecycle, volume_hooks)?;
            archive_with_undo(
                tx,
                &op,
                &archive_children(tx, VolumeId(req.id))?,
                Some(target),
            )?;
        } else if action.restoring() {
            restore(tx, &op, |tx, _| {
                if let Action::RestoreChapter(outside) = action {
                    restore_position(tx, ctx, req.id, outside, &mut before)?;
                }
                Ok(())
            })?;
            if matches!(action, Action::RestoreVolume) {
                items = volume_items(tx, req.id)?
                    .into_iter()
                    .map(|item| item.restored(req.id))
                    .collect();
                let placements = match root.archive_op_id {
                    Some(archived) => previous_placements(tx, OpId(archived), ctx, Some("false"))?,
                    None => vec![],
                };
                let lifecycle = VolumeLifecycleOperation {
                    story_id: req.story_id,
                    volume_id: VolumeId(req.id),
                    context_id: ctx,
                    op_id: req.op_id,
                    action: VolumeLifecycleAction::Restore {
                        placements: &placements,
                    },
                };
                items.extend(move_placements(tx, &lifecycle, volume_hooks)?);
            }
        } else {
            let (shared, placed): (bool, bool) = tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM chapter_placements
                   WHERE chapter_id=?1 AND context_id<>?2),
            EXISTS(SELECT 1 FROM chapter_placements p JOIN chapters c USING(chapter_id)
                   WHERE p.chapter_id=?1 AND p.context_id=?2 AND c.detached=0)",
                params![req.id.as_bytes(), ctx.to_bytes()],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )?;
            if shared {
                return Err(conflict());
            }
            if !placed {
                return Err(AppError::new("notfound.object"));
            }
            if let Action::UndoRestore(target) = action {
                if root.lifecycle != "active" {
                    return Err(conflict());
                }
                undo_position(tx, ctx, req.id, target)?;
            }
            archive_with_undo(tx, &op, &[], action.undo_target())?;
        }
        let mut after = json!({"lifecycle":if action.restoring(){"active"}else{"archived"}});
        if let Some(flag) = action.outside() {
            after["outside_volume"] = json!(flag);
        }
        if matches!(action, Action::RestoreVolume) {
            // Phân biệt Quyển rỗng với lượt cũ hoặc hoàn tác xóa, vốn không ghi ảnh các mục.
            after["items_recorded"] = json!(true);
        }
        let change = Change {
            object_id: req.id,
            kind: action.object(),
            before: Some(before),
            after: Some(after),
            neighbors: None,
        };
        items.insert(0, change);
        record_changes(tx, req.op_id, ctx, action.kind(), &items, now)?;
        if let Some(target) = action.undo_target() {
            tx.execute(
                "UPDATE structure_ops SET undo_of_op_id=?2 WHERE op_id=?1",
                params![req.op_id.to_bytes(), target.to_bytes()],
            )?;
        } else if let Some(original) = root.archive_op_id {
            tx.execute(
                "UPDATE structure_ops SET undo_of_op_id=(
                SELECT op_id FROM structure_ops WHERE op_id=?2 AND op_kind=?3
             ) WHERE op_id=?1",
                params![
                    req.op_id.to_bytes(),
                    original.as_bytes(),
                    if matches!(action, Action::RestoreVolume) {
                        "volume_archive"
                    } else {
                        "chapter_archive"
                    }
                ],
            )?;
        }
        seq.finish(tx, action.restoring())
    })
}

fn restore_position(
    tx: &Transaction<'_>,
    ctx: ContextId,
    id: Uuid,
    outside: bool,
    before: &mut serde_json::Value,
) -> Result<(), AppError> {
    let keys = params![ctx.to_bytes(), id.as_bytes()];
    let (archived, volume, key) = tx
        .query_row(
            "SELECT o.lifecycle IS 'archived', p.volume_id, p.sort_key FROM chapter_placements p
         LEFT JOIN objects o ON o.object_id=p.volume_id
         WHERE p.context_id=?1 AND p.chapter_id=?2",
            keys,
            |r| {
                Ok((
                    r.get::<_, bool>(0)?,
                    r.get::<_, Option<[u8; 16]>>(1)?,
                    r.get::<_, String>(2)?,
                ))
            },
        )
        .optional()?
        .ok_or_else(conflict)?;
    before["volume_id"] = json!(volume.map(VolumeId::from_bytes));
    before["sort_key"] = json!(key);
    // Cờ cho phép đặt ngoài bị bỏ qua khi Quyển đang dùng.
    before["volume_archived"] = json!(archived);
    before["archive_count"] = json!(archive_count(tx, id)?);
    if archived {
        if !outside {
            return Err(conflict());
        }
        tx.execute(
            "UPDATE chapter_placements SET volume_id=NULL WHERE context_id=?1 AND chapter_id=?2",
            keys,
        )?;
    }
    Ok(())
}

// Mỗi lượt Lưu trữ, kể cả đi cùng Quyển, thêm đúng một mục cho Chương.
// Hai lượt có thể trùng giờ và trùng vị trí. Sự kiện nền có thể đã bị dọn.
fn archive_count(tx: &Transaction<'_>, id: Uuid) -> Result<i64, AppError> {
    Ok(tx.query_row(
        "SELECT count(*) FROM archive_op_items i JOIN archive_ops a USING(op_id)
        WHERE i.object_id=?1 AND a.op_kind='archive'",
        [id.as_bytes()],
        |r| r.get(0),
    )?)
}

fn undo_position(
    tx: &Transaction<'_>,
    ctx: ContextId,
    id: Uuid,
    target: OpId,
) -> Result<(), AppError> {
    let raw: String = tx
        .query_row(
            "SELECT i.before FROM structure_ops s JOIN structure_op_items i USING(op_id)
         WHERE s.op_id=?1 AND s.context_id=?2 AND s.op_kind='chapter_restore'
           AND i.item_no=0 AND i.object_id=?3 AND i.before IS NOT NULL
           AND json_type(i.before,'$.volume_id') IS NOT NULL",
            params![target.to_bytes(), ctx.to_bytes(), id.as_bytes()],
            |r| r.get(0),
        )
        .optional()?
        .ok_or_else(conflict)?;
    #[derive(serde::Deserialize)]
    struct Position {
        volume_id: Option<VolumeId>,
        sort_key: String,
        volume_archived: bool,
        archive_count: i64,
    }
    let old: Position = serde_json::from_str(&raw).map_err(|_| conflict())?;
    if old.archive_count != archive_count(tx, id)? {
        return Err(conflict());
    }
    // Bỏ nhóm xóa dòng Quyển và gỡ liên kết, nhưng giữ nguyên khóa.
    let volume = tx
        .query_row(
            "SELECT volume_id FROM volumes WHERE volume_id=?1",
            [old.volume_id.map(|v| v.to_bytes())],
            |r| r.get::<_, [u8; 16]>(0),
        )
        .optional()?;
    let expected = volume.filter(|_| !old.volume_archived);
    let matched = tx.execute(
        "UPDATE chapter_placements SET volume_id=?3
        WHERE context_id=?1 AND chapter_id=?2 AND sort_key=?4 AND volume_id IS ?5",
        params![
            ctx.to_bytes(),
            id.as_bytes(),
            volume,
            old.sort_key,
            expected
        ],
    )?;
    if matched != 1 {
        return Err(conflict());
    }
    Ok(())
}
