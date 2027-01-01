//! N2 · Đọc trước những gì sẽ đi cùng một lượt lưu trữ (P-A83). Chỉ để báo trước: lượt lưu trữ không so lại số này.
use super::{
    ArchiveAttached, VolumeLifecycleHook,
    archive_commands::{draft_context, existing},
    archive_list::{ATTACHED, NUMBERS},
    storage::{require_active, require_scope_in_use, require_volume, story_context},
    update::invalid_field,
    volume::archive_children,
};
use crate::{
    common::{
        error::AppError,
        id::{ContextId, StoryId, VolumeId},
    },
    foundation::n1_vault::{
        object_registry::Object,
        storage::{DbFile, Vault},
    },
};
use rusqlite::{Connection, Transaction, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

/// Mục tác giả sắp lưu trữ: Truyện, Chương, bản thảo độc lập hoặc Quyển.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VaultArchivePreviewReq {
    pub object_id: Uuid,
}
/// Điều `lib_volume_delete` sẽ làm với Quyển khi chọn Lưu trữ.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum VolumeArchiveOutcome {
    /// Quyển và các mục đi cùng vào Lưu trữ.
    Archive,
    /// Quyển trống bị xóa hẳn, không có trong Lưu trữ.
    DeleteEmpty,
}
/// Loại, tên và số sẽ đi cùng nếu lưu trữ ngay lúc này.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "item_kind", rename_all = "snake_case")]
#[ts(export)]
pub enum VaultArchivePreviewRes {
    /// Các mục đang dùng của Truyện sẽ rời Kệ cùng nó. Mục đã ở Lưu trữ riêng không tính.
    Story {
        title: String,
        volumes: i64,
        chapters: i64,
        drafts: i64,
        ideas: i64,
        profiles: i64,
    },
    /// `docs` gồm cả bài chính. `extra`: có ghi chú hoặc hơn một Doc, không tính nhiều phiên bản.
    Chapter {
        title: String,
        number: Option<i64>,
        attached: ArchiveAttached,
        extra: bool,
    },
    /// `attached` là tổng của các Chương đi cùng, không gồm bản thảo. Mục đã ở Lưu trữ riêng không tính.
    Volume {
        title: String,
        chapters: i64,
        drafts: i64,
        attached: ArchiveAttached,
        outcome: VolumeArchiveOutcome,
    },
    /// Bản thảo độc lập.
    Doc { title: String, versions: i64 },
}

/// Đọc trước số sẽ đi cùng. Trả `input.invalid` với loại khác, `notfound.object` với ID lạ,
/// `notfound.archived` khi đã ở Lưu trữ, và `conflict.state` khi chính lượt lưu trữ Quyển sẽ bị từ chối.
/// `hooks` là cùng danh sách điểm nối với `lib_volume_delete`.
pub fn vault_archive_preview(
    vault: &Vault,
    req: VaultArchivePreviewReq,
    hooks: &[&dyn VolumeLifecycleHook],
) -> Result<VaultArchivePreviewRes, AppError> {
    vault.read_transaction(DbFile::Workspace, |tx| {
        read_preview(tx, req.object_id, hooks)
    })
}

pub(super) fn read_preview(
    tx: &Transaction<'_>,
    id: Uuid,
    hooks: &[&dyn VolumeLifecycleHook],
) -> Result<VaultArchivePreviewRes, AppError> {
    let object = existing(tx, id)?;
    match object.kind.as_str() {
        "story" => read_story(tx, StoryId(id)),
        "chapter" => {
            let context = story_context(tx, owner(&object)?, None)?;
            require_active(tx, id, "chapter")?;
            read_chapter(tx, id, context)
        }
        "doc" => {
            draft_context(tx, id)?;
            require_active(tx, id, "doc")?;
            require_scope_in_use(tx, owner(&object)?.0)?;
            Ok(tx.query_row(
                "SELECT title,(SELECT count(*) FROM doc_versions JOIN objects ON object_id=version_id
                               WHERE doc_id=?1 AND lifecycle<>'purged_stub')
                 FROM docs WHERE doc_id=?1",
                [id.as_bytes()],
                |r| {
                    Ok(VaultArchivePreviewRes::Doc {
                        title: r.get(0)?,
                        versions: r.get(1)?,
                    })
                },
            )?)
        }
        "volume" => read_volume(tx, owner(&object)?, VolumeId(id), hooks),
        _ => Err(invalid_field("object_id")),
    }
}

// Đếm theo sổ đối tượng. Doc của Chương, Doc `body` và hồ sơ đã gộp thuộc về mục khác.
fn read_story(conn: &Connection, story: StoryId) -> Result<VaultArchivePreviewRes, AppError> {
    let context = story_context(conn, story, None)?;
    Ok(conn.query_row(
        "SELECT s.title,count(*) FILTER (WHERE o.kind='volume'),count(*) FILTER (WHERE o.kind='chapter'),
           count(*) FILTER (WHERE o.kind='doc' AND d.doc_kind='prose' AND NOT EXISTS(
             SELECT 1 FROM chapter_docs WHERE context_id=?2 AND doc_id=o.object_id)),
           count(*) FILTER (WHERE o.kind='idea'),count(*) FILTER (WHERE o.kind='wiki_profile'
             AND NOT EXISTS(SELECT 1 FROM wiki_redirects WHERE from_profile_id=o.object_id))
         FROM stories s LEFT JOIN objects o ON o.owner_scope_id=s.story_id
           AND o.lifecycle='active' AND o.presence='present'
         LEFT JOIN docs d ON d.doc_id=o.object_id WHERE s.story_id=?1",
        params![story.to_bytes(), context.to_bytes()],
        |r| {
            Ok(VaultArchivePreviewRes::Story {
                title: r.get(0)?,
                volumes: r.get(1)?,
                chapters: r.get(2)?,
                drafts: r.get(3)?,
                ideas: r.get(4)?,
                profiles: r.get(5)?,
            })
        },
    )?)
}

fn owner(object: &Object) -> Result<StoryId, AppError> {
    object
        .owner_scope_id
        .map(StoryId)
        .ok_or_else(|| AppError::new("conflict.state"))
}

fn read_chapter(
    conn: &Connection,
    id: Uuid,
    context: ContextId,
) -> Result<VaultArchivePreviewRes, AppError> {
    Ok(conn.query_row(
        &format!(
            "{NUMBERS} SELECT c.title,
               (SELECT num FROM chapter_numbers WHERE context_id=ctx.context_id AND chapter_id=c.chapter_id),
               {ATTACHED}
             FROM objects o JOIN chapters c ON c.chapter_id=o.object_id
             JOIN contexts ctx ON ctx.context_id=?2 WHERE o.object_id=?1"
        ),
        params![id.as_bytes(), context.to_bytes()],
        |r| {
            let attached = ArchiveAttached {
                docs: r.get(2)?,
                notes: r.get(3)?,
                versions: r.get(4)?,
            };
            Ok(VaultArchivePreviewRes::Chapter {
                title: r.get(0)?,
                number: r.get(1)?,
                extra: attached.docs > 1 || attached.notes > 0,
                attached,
            })
        },
    )?)
}

fn read_volume(
    tx: &Transaction<'_>,
    story: StoryId,
    volume: VolumeId,
    hooks: &[&dyn VolumeLifecycleHook],
) -> Result<VaultArchivePreviewRes, AppError> {
    let context = story_context(tx, story, None)?;
    require_volume(tx, story, volume)?;
    let children = archive_children(tx, volume)?;
    // Cùng phép xét với `lib_volume_delete`: mục còn trong Quyển, kể cả đã ở Lưu trữ riêng, hoặc cảnh dự kiến,
    // ý tưởng do điểm nối giữ. Không gọi `apply` vì hàm đó ghi.
    let mut outcome = VolumeArchiveOutcome::DeleteEmpty;
    if !children.is_empty() {
        outcome = VolumeArchiveOutcome::Archive;
    }
    for hook in hooks {
        if hook.holds_items(tx, volume)? {
            outcome = VolumeArchiveOutcome::Archive;
        }
    }
    let ids: Vec<_> = children.iter().map(|id| id.simple().to_string()).collect();
    let (chapters, drafts, attached, blocked) = tx.query_row(
        &format!(
            "WITH members(kind,docs,notes,versions,blocked) AS (
               SELECT o.kind,{ATTACHED},o.presence<>'present' OR o.owner_scope_id IS NOT ?3
               FROM objects o JOIN contexts ctx ON ctx.context_id=?2
               WHERE o.object_id IN (SELECT unhex(value) FROM json_each(?1)) AND o.lifecycle='active')
             SELECT count(*) FILTER (WHERE kind='chapter'),count(*) FILTER (WHERE kind='doc'),
               coalesce(sum(docs),0),coalesce(sum(notes),0),coalesce(sum(versions),0),
               coalesce(max(blocked),0) FROM members"
        ),
        params![
            serde_json::json!(ids).to_string(),
            context.to_bytes(),
            story.to_bytes()
        ],
        |r| {
            Ok((
                r.get(0)?,
                r.get(1)?,
                ArchiveAttached {
                    docs: r.get(2)?,
                    notes: r.get(3)?,
                    versions: r.get(4)?,
                },
                r.get::<_, bool>(5)?,
            ))
        },
    )?;
    // N1 từ chối cả lượt khi có mục vắng mặt hoặc khác Truyện.
    if blocked {
        return Err(AppError::new("conflict.state").with_detail("Volume item cannot be archived"));
    }
    let title = tx.query_row(
        "SELECT title FROM volumes WHERE volume_id=?1",
        [volume.to_bytes()],
        |r| r.get(0),
    )?;
    Ok(VaultArchivePreviewRes::Volume {
        title,
        chapters,
        drafts,
        attached,
        outcome,
    })
}
