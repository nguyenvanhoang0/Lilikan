//! N2 · Giữ vị trí khi Lưu trữ và báo thay đổi mạch kể ngay trong giao dịch.
use super::{
    Chapter,
    chapter::read_chapters,
    storage::story_context,
    structure::{Change, record_changes},
};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ChapterId, ContextId, OpId, StoryId, VolumeId},
    },
    foundation::n1_vault::{
        archive::{ArchiveOperation, archive, restore},
        object_registry::read_object,
        storage::{DbFile, Vault},
    },
};
use rusqlite::{OptionalExtension, Transaction, params};
use serde_json::json;
use std::collections::HashSet;
use uuid::Uuid;

/// Yêu cầu theo gốc của lượt, mặc định ở ngữ cảnh chính.
#[derive(Clone, Copy)]
pub struct LifecycleReq<T> {
    pub op_id: OpId,
    pub story_id: StoryId,
    pub context_id: Option<ContextId>,
    pub id: T,
}

/// Chỉ chứa Chương đổi trạng thái, theo thứ tự kể.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NarrativeKind {
    Moved(ChapterId),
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
/// Mô-đun nhận trạng thái sau ghi, lỗi làm quay lui toàn bộ lượt.
pub trait NarrativeChangeHook {
    /// Ghi phần thuộc mô-đun trong giao dịch N2, chuyển nguyên lỗi nghiệp vụ cho bên gọi.
    fn apply(&self, tx: &Transaction<'_>, change: &NarrativeChange) -> Result<(), AppError>;
}

impl NarrativeChange {
    pub(super) fn notify(
        &self,
        tx: &Transaction<'_>,
        hooks: &[&dyn NarrativeChangeHook],
    ) -> Result<(), AppError> {
        for hook in hooks {
            hook.apply(tx, self)?;
        }
        Ok(())
    }
}

pub(super) struct Sequence {
    story_id: StoryId,
    context_id: ContextId,
    op_id: OpId,
    now: UtcMs,
    before: Vec<Chapter>,
}
impl Sequence {
    pub(super) fn capture(
        tx: &Transaction<'_>,
        story_id: StoryId,
        context_id: ContextId,
        op_id: OpId,
        now: UtcMs,
        hooks: &[&dyn NarrativeChangeHook],
    ) -> Result<Self, AppError> {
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
        })
    }
    pub(super) fn finish(
        self,
        tx: &Transaction<'_>,
        restoring: bool,
        hooks: &[&dyn NarrativeChangeHook],
    ) -> Result<(), AppError> {
        if hooks.is_empty() {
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
        .notify(tx, hooks)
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
        hooks,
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
        hooks,
    )
}
/// Khôi phục đúng lượt của Quyển. Sai ngữ cảnh hoặc trùng mã lượt trả conflict.state.
pub fn restore_volume(
    vault: &Vault,
    req: LifecycleReq<VolumeId>,
    now: UtcMs,
    hooks: &[&dyn NarrativeChangeHook],
) -> Result<(), AppError> {
    apply(
        vault,
        req.map_id(req.id.0),
        Action::RestoreVolume,
        now,
        hooks,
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
    RestoreChapter(bool),
    RestoreVolume,
}
impl Action {
    fn kind(self) -> &'static str {
        match self {
            Self::ArchiveChapter => "chapter_archive",
            Self::RestoreChapter(_) => "chapter_restore",
            Self::RestoreVolume => "volume_restore",
        }
    }
    fn object(self) -> &'static str {
        if matches!(self, Self::RestoreVolume) {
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
    fn restoring(self) -> bool {
        !matches!(self, Self::ArchiveChapter)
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
                }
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
        if action.restoring() {
            restore(tx, &op, |tx, _| {
                if let Action::RestoreChapter(outside) = action {
                    restore_position(tx, ctx, req.id, outside)?;
                }
                Ok(())
            })?;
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
            archive(tx, &op, &[])?;
        }
        let mut after = json!({"lifecycle":if action.restoring(){"active"}else{"archived"}});
        if let Some(flag) = action.outside() {
            after["outside_volume"] = json!(flag);
        }
        let change = Change {
            object_id: req.id,
            kind: action.object(),
            before: Some(json!({"lifecycle":root.lifecycle})),
            after: Some(after),
            neighbors: None,
        };
        record_changes(tx, req.op_id, ctx, action.kind(), &[change], now)?;
        if let Some(original) = root.archive_op_id {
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
        seq.finish(tx, action.restoring(), hooks)
    })
}

fn restore_position(
    tx: &Transaction<'_>,
    ctx: ContextId,
    id: Uuid,
    outside: bool,
) -> Result<(), AppError> {
    let keys = params![ctx.to_bytes(), id.as_bytes()];
    let archived = tx
        .query_row(
            "SELECT o.lifecycle IS 'archived' FROM chapter_placements p
         LEFT JOIN objects o ON o.object_id=p.volume_id
         WHERE p.context_id=?1 AND p.chapter_id=?2",
            keys,
            |r| r.get::<_, bool>(0),
        )
        .optional()?
        .ok_or_else(conflict)?;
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
