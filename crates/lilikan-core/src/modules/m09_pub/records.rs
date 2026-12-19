//! Xác nhận theo đích và lưu lịch sử lần đăng với đúng tập revision.

use std::collections::HashSet;

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use uuid::Uuid;

use super::{invalid, require_enabled, target_in_context};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ChapterId, ContextId, DocId, VolumeId},
    },
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n2_library::{ConfirmProgress, confirm_progress, revoke_progress},
        n6_framework::configuration::ScopeTarget,
    },
};

/// Khóa Chương, nhánh chính, ngôn ngữ và đích dùng để ghi, đọc lần đăng.
#[derive(Clone, Copy)]
pub struct PublicationScope<'a> {
    pub context_id: ContextId,
    pub chapter_id: ChapterId,
    pub language_tag: &'a str,
    pub target_id: Uuid,
}

/// Một Doc và mốc nội dung chính xác của Doc đó.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PublishedRevision {
    pub doc_id: DocId,
    pub revision_id: Uuid,
}

/// Xác nhận Sẵn sàng đăng ở đích mặc định. N2 thay mốc hiện hành và M9 gắn đích cùng giao dịch.
/// Tính năng tắt trả `module.off`, đích không mặc định trả `conflict.state`;
/// Chương thiếu hoặc mốc không hợp lệ trả `notfound.object` hoặc `input.invalid`.
pub fn confirm_readiness(
    vault: &Vault,
    scope: PublicationScope<'_>,
    revision: PublishedRevision,
    now: UtcMs,
) -> Result<Uuid, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        require_writable(tx, scope, true)?;
        let progress_id = confirm_stage(tx, scope, revision, "ready", now)?;
        tx.execute(
            "INSERT INTO pub_readiness (progress_id, target_id) VALUES (?1, ?2)",
            params![progress_id.as_bytes(), scope.target_id.as_bytes()],
        )?;
        Ok(progress_id)
    })
}

/// Thu hồi mốc Sẵn sàng đăng qua N2, giữ liên kết đích trong lịch sử.
/// ID thiếu trả `notfound.object`, đã thu hồi trả `conflict.state`, tính năng tắt trả `module.off`.
pub fn revoke_readiness(vault: &Vault, progress_id: Uuid, now: UtcMs) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let (context_id, chapter_id, language_tag, target_id) = tx
            .query_row(
                "SELECT wp.context_id, wp.chapter_id, wp.language_tag, pr.target_id
             FROM pub_readiness pr JOIN work_progress wp USING (progress_id)
             WHERE pr.progress_id = ?1 AND wp.stage_code = 'ready'",
                [progress_id.as_bytes()],
                scope_fields,
            )
            .optional()?
            .ok_or_else(|| AppError::new("notfound.object"))?;
        require_writable(
            tx,
            PublicationScope {
                context_id,
                chapter_id,
                language_tag: &language_tag,
                target_id,
            },
            false,
        )?;
        revoke_progress(tx, progress_id, now)
    })
}

/// Ghi lần đăng thủ công ở đích mặc định. Danh sách rỗng là lần đăng chưa gắn bản.
/// Tính năng tắt trả `module.off`, đích không mặc định trả `conflict.state`;
/// Chương thiếu hoặc mốc không hợp lệ trả `notfound.object` hoặc `input.invalid`.
pub fn record_publication(
    vault: &Vault,
    scope: PublicationScope<'_>,
    revisions: &[PublishedRevision],
    now: UtcMs,
) -> Result<Uuid, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        require_writable(tx, scope, true)?;
        if scope.language_tag.trim().is_empty() {
            return Err(invalid("language_tag", "required", "A publication language is required"));
        }
        let publication_id = Uuid::new_v4();
        tx.execute(
            "INSERT INTO pub_records
               (publication_id, context_id, chapter_id, target_id, language_tag, published_utc_ms, unbound)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                publication_id.as_bytes(), scope.context_id.to_bytes(), scope.chapter_id.to_bytes(),
                scope.target_id.as_bytes(), scope.language_tag, now, revisions.is_empty(),
            ],
        )?;
        if let Some(&revision) = revisions.first() {
            write_revisions(tx, scope, publication_id, revisions)?;
            confirm_latest_publication(tx, scope, publication_id, revision, now)?;
        }
        Ok(publication_id)
    })
}

/// Bổ sung ít nhất một revision vào lần đăng chưa gắn bản, giữ ID và ngày đăng.
/// Mốc đại diện N2 lấy từ Doc vai main đầu tiên theo thứ tự công bố.
/// ID thiếu trả `notfound.object`, đã gắn trả `conflict.state`, mốc sai trả `input.invalid`,
/// tính năng tắt trả `module.off`.
pub fn bind_publication(
    vault: &Vault,
    publication_id: Uuid,
    revisions: &[PublishedRevision],
    now: UtcMs,
) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let ((context_id, chapter_id, language_tag, target_id), unbound) = tx
            .query_row(
                "SELECT context_id, chapter_id, language_tag, target_id, unbound FROM pub_records
                 WHERE publication_id = ?1 AND record_kind IN ('publish', 'republish') AND edition_id IS NULL",
                [publication_id.as_bytes()],
                |row| Ok((scope_fields(row)?, row.get::<_, bool>(4)?)),
            )
            .optional()?
            .ok_or_else(|| AppError::new("notfound.object"))?;
        let scope = PublicationScope {
            context_id,
            chapter_id,
            language_tag: &language_tag,
            target_id,
        };
        require_writable(tx, scope, false)?;
        if !unbound {
            return Err(
                AppError::new("conflict.state").with_detail("Publication already has revisions")
            );
        }
        if revisions.is_empty() {
            return Err(invalid(
                "revisions",
                "required",
                "A binding requires at least one revision",
            ));
        }

        tx.execute(
            "UPDATE pub_records SET unbound = 0 WHERE publication_id = ?1",
            [publication_id.as_bytes()],
        )?;
        write_revisions(tx, scope, publication_id, revisions)?;

        let main_revision = tx.query_row(
            "SELECT entry.doc_id, entry.revision_id
             FROM pub_record_revisions entry JOIN chapter_docs cd USING (doc_id)
             WHERE entry.publication_id = ?1 AND cd.context_id = ?2 AND cd.chapter_id = ?3
               AND cd.role_code = 'main'
             ORDER BY entry.position LIMIT 1",
            params![publication_id.as_bytes(), context_id.to_bytes(), chapter_id.to_bytes()],
            |row| Ok(PublishedRevision {
                doc_id: DocId::from_bytes(row.get(0)?),
                revision_id: Uuid::from_bytes(row.get(1)?),
            }),
        ).optional()?;
        if let Some(revision) = main_revision {
            confirm_latest_publication(tx, scope, publication_id, revision, now)?;
        }
        Ok(())
    })
}

fn scope_fields(row: &rusqlite::Row<'_>) -> rusqlite::Result<(ContextId, ChapterId, String, Uuid)> {
    Ok((
        ContextId::from_bytes(row.get(0)?),
        ChapterId::from_bytes(row.get(1)?),
        row.get(2)?,
        Uuid::from_bytes(row.get(3)?),
    ))
}

fn require_writable(
    conn: &Connection,
    scope: PublicationScope<'_>,
    needs_default: bool,
) -> Result<(), AppError> {
    let (story_id, is_default) = target_in_context(conn, scope.context_id, scope.target_id)?;
    let volume = chapter_volume(conn, scope)?;
    let target = volume.map_or(ScopeTarget::Story(story_id), ScopeTarget::Volume);
    require_enabled(conn, target)?;
    if needs_default && !is_default {
        return Err(AppError::new("conflict.state").with_detail("Target is not the story default"));
    }
    Ok(())
}

pub(super) fn chapter_volume(
    conn: &Connection,
    scope: PublicationScope<'_>,
) -> Result<Option<VolumeId>, AppError> {
    conn.query_row(
        "SELECT volume_id FROM chapter_placements WHERE context_id = ?1 AND chapter_id = ?2",
        params![scope.context_id.to_bytes(), scope.chapter_id.to_bytes()],
        |row| Ok(row.get::<_, Option<[u8; 16]>>(0)?.map(VolumeId::from_bytes)),
    )
    .optional()?
    .ok_or_else(|| AppError::new("notfound.object"))
}

fn confirm_stage(
    tx: &Transaction<'_>,
    scope: PublicationScope<'_>,
    revision: PublishedRevision,
    stage_code: &str,
    now: UtcMs,
) -> Result<Uuid, AppError> {
    confirm_progress(
        tx,
        &ConfirmProgress {
            context_id: scope.context_id,
            chapter_id: scope.chapter_id,
            language_tag: scope.language_tag,
            stage_code,
            doc_id: Some(revision.doc_id),
            revision_id: Some(revision.revision_id),
            now,
        },
    )
}

fn write_revisions(
    tx: &Transaction<'_>,
    scope: PublicationScope<'_>,
    publication_id: Uuid,
    revisions: &[PublishedRevision],
) -> Result<(), AppError> {
    let mut seen_docs = HashSet::new();
    let mut validate = tx.prepare(
        "SELECT EXISTS (
             SELECT 1 FROM chapter_docs cd JOIN docs d USING (doc_id)
             JOIN doc_revisions r USING (context_id, doc_id)
             WHERE cd.context_id = ?1 AND cd.chapter_id = ?2 AND d.language_tag = ?3
               AND d.doc_id = ?4 AND r.revision_id = ?5
         )",
    )?;
    let mut insert = tx.prepare(
        "INSERT INTO pub_record_revisions (publication_id, position, doc_id, revision_id)
         VALUES (?1, ?2, ?3, ?4)",
    )?;
    for (position, revision) in (1_i64..).zip(revisions) {
        let matches: bool = validate.query_row(
            params![
                scope.context_id.to_bytes(),
                scope.chapter_id.to_bytes(),
                scope.language_tag,
                revision.doc_id.to_bytes(),
                revision.revision_id.as_bytes()
            ],
            |row| row.get(0),
        )?;
        if !matches || !seen_docs.insert(revision.doc_id) {
            return Err(invalid(
                "revisions",
                "invalid",
                "Expected one revision per document of the chapter and language",
            ));
        }
        // Khóa ngoại của danh sách ghim cả các mốc ngoài mốc đại diện của N2.
        insert.execute(params![
            publication_id.as_bytes(),
            position,
            revision.doc_id.to_bytes(),
            revision.revision_id.as_bytes()
        ])?;
    }
    Ok(())
}

fn confirm_latest_publication(
    tx: &Transaction<'_>,
    scope: PublicationScope<'_>,
    publication_id: Uuid,
    revision: PublishedRevision,
    now: UtcMs,
) -> Result<(), AppError> {
    // N2 chỉ có một mốc Đã đăng hiện hành. Gắn bản cho lần cũ không được kéo mốc lùi.
    let is_latest_bound: bool = tx.query_row(
        "SELECT publication_id = ?4 FROM pub_records
         WHERE context_id = ?1 AND chapter_id = ?2 AND language_tag = ?3
           AND record_kind IN ('publish', 'republish') AND edition_id IS NULL AND unbound = 0
         ORDER BY published_utc_ms DESC, publication_id DESC LIMIT 1",
        params![
            scope.context_id.to_bytes(),
            scope.chapter_id.to_bytes(),
            scope.language_tag,
            publication_id.as_bytes()
        ],
        |row| row.get(0),
    )?;
    if is_latest_bound {
        confirm_stage(tx, scope, revision, "published", now)?;
    }
    Ok(())
}
