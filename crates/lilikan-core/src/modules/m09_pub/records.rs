//! Xác nhận theo đích và lưu lịch sử lần đăng với đúng tập revision.

use std::collections::HashSet;

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use uuid::Uuid;

use super::{invalid, replayed, require_enabled, target_in_context};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ChapterId, ContextId, DocId, OpId, VolumeId},
    },
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n2_library::{
            ConfirmProgress, LibProgressConfirmReq, confirm_once, confirm_progress, revoke_progress,
        },
        n4_versions::find_visible_revision,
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

/// Lần đăng do tác giả ghi. Danh sách mốc rỗng là chưa gắn bản.
#[derive(Clone, Copy)]
pub struct NewPublication<'a> {
    pub scope: PublicationScope<'a>,
    pub revisions: &'a [PublishedRevision],
    pub published_utc_ms: UtcMs,
    /// Số phút cộng vào UTC để ra giờ địa phương của ngày đăng.
    pub tz_offset_min: i32,
    pub published_link: Option<&'a str>,
}

/// Xác nhận Sẵn sàng đăng ở đích mặc định. N2 thay mốc hiện hành và M9 gắn đích cùng giao dịch.
/// ID mốc là `op_id`. Gửi lại cùng nội dung trả ID cũ kể cả khi mốc đã bị thay hoặc thu hồi;
/// khác nội dung, khác đích hoặc mốc không đích trả `conflict.state` (MHT-06).
/// Tính năng tắt trả `module.off`, đích không mặc định trả `conflict.state`;
/// Chương thiếu hoặc mốc không hợp lệ trả `notfound.object` hoặc `input.invalid`.
pub fn confirm_readiness(
    vault: &Vault,
    op_id: OpId,
    scope: PublicationScope<'_>,
    revision: PublishedRevision,
    now: UtcMs,
) -> Result<Uuid, AppError> {
    let request = LibProgressConfirmReq {
        op_id,
        context_id: scope.context_id,
        chapter_id: scope.chapter_id,
        language_tag: scope.language_tag.to_owned(),
        stage_code: "ready".to_owned(),
        doc_id: Some(revision.doc_id),
        revision_id: Some(revision.revision_id),
    };
    vault.write(DbFile::Workspace, |tx| {
        // `confirm_once` chỉ gọi phần kiểm khi `op_id` chưa có mốc nào.
        let mut is_new = false;
        let progress_id = confirm_once(tx, &request, now, || {
            is_new = true;
            require_writable(tx, scope, true)
        })?
        .progress_id;
        if !is_new {
            let same_target = tx.query_row(
                "SELECT EXISTS (SELECT 1 FROM pub_readiness WHERE progress_id = ?1 AND target_id = ?2)",
                params![progress_id.as_bytes(), scope.target_id.as_bytes()],
                |row| row.get(0),
            )?;
            return replayed(progress_id, same_target);
        }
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

// N2 dùng một mốc chung cho mọi đích. Tính cả lần gỡ trong giao dịch ghi,
// không cấp lại số khi đồng hồ lùi hoặc đã chạm trần.
fn next_recorded_time(
    tx: &Transaction<'_>,
    scope: PublicationScope<'_>,
    now: UtcMs,
) -> Result<UtcMs, AppError> {
    let last: Option<i64> = tx.query_row(
        "SELECT max(recorded_utc_ms) FROM pub_records
         WHERE context_id = ?1 AND chapter_id = ?2 AND language_tag = ?3 AND edition_id IS NULL",
        params![
            scope.context_id.to_bytes(),
            scope.chapter_id.to_bytes(),
            scope.language_tag
        ],
        |row| row.get(0),
    )?;
    match last {
        Some(t) if t >= now => t
            .checked_add(1)
            .ok_or_else(|| AppError::new("conflict.state")),
        _ => Ok(now),
    }
}

/// Ghi lần đăng thủ công ở đích mặc định với ID là `op_id`. Danh sách rỗng là lần đăng chưa gắn bản.
/// Gửi lại cùng nội dung trả ID cũ; khác với hàng đang lưu, kể cả đã gắn bản, trả `conflict.state` (MHT-06).
/// Độ lệch ngoài ±840 phút trả `input.invalid`, hết giờ ghi khả dụng trả `conflict.state`.
/// Ngày đăng sau `now` trả `input.invalid`. Mốc Đã đăng của N2 lấy `now`, không lấy ngày đăng.
/// Tính năng tắt trả `module.off`, đích không mặc định trả `conflict.state`;
/// Chương thiếu hoặc mốc không hợp lệ trả `notfound.object` hoặc `input.invalid`.
pub fn record_publication(
    vault: &Vault,
    op_id: OpId,
    publication: &NewPublication<'_>,
    now: UtcMs,
) -> Result<Uuid, AppError> {
    let NewPublication {
        scope,
        revisions,
        published_utc_ms,
        tz_offset_min,
        published_link,
    } = *publication;
    let publication_id = op_id.0;
    vault.write(DbFile::Workspace, |tx| {
        if let Some(same) = matches_recorded(tx, publication_id, publication)? {
            return replayed(publication_id, same);
        }
        require_writable(tx, scope, true)?;
        if scope.language_tag.trim().is_empty() {
            return Err(invalid(
                "language_tag",
                "required",
                "A publication language is required",
            ));
        }
        if !super::OFFSET_MINUTES.contains(&tz_offset_min) {
            return Err(invalid(
                "tz_offset_min",
                "invalid",
                "Invalid publication offset",
            ));
        }
        if published_utc_ms > now {
            return Err(invalid(
                "published_utc_ms",
                "invalid",
                "A publication date cannot be in the future",
            ));
        }
        let recorded = next_recorded_time(tx, scope, now)?;
        tx.execute(
            "INSERT INTO pub_records
               (publication_id, context_id, chapter_id, target_id, language_tag, published_utc_ms,
                published_link, unbound, recorded_utc_ms, tz_offset_min)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                publication_id.as_bytes(),
                scope.context_id.to_bytes(),
                scope.chapter_id.to_bytes(),
                scope.target_id.as_bytes(),
                scope.language_tag,
                published_utc_ms,
                published_link,
                revisions.is_empty(),
                recorded,
                tz_offset_min,
            ],
        )?;
        if let Some(first) = revisions.first() {
            write_revisions(tx, scope, publication_id, revisions)?;
            confirm_latest_bound(tx, scope, publication_id, *first, now)?;
        }
        Ok(publication_id)
    })
}

// `None` là chưa có hàng. Bảng không có dòng `objects`, nên tra thẳng theo ID lần đăng.
fn matches_recorded(
    conn: &Connection,
    publication_id: Uuid,
    publication: &NewPublication<'_>,
) -> Result<Option<bool>, AppError> {
    let scope = publication.scope;
    let same_fields: Option<bool> = conn
        .query_row(
            "SELECT context_id = ?2 AND chapter_id = ?3 AND language_tag = ?4 AND target_id = ?5
                AND published_utc_ms = ?6 AND published_link IS ?7 AND tz_offset_min IS ?8
                AND record_kind = 'publish' AND edition_id IS NULL
             FROM pub_records WHERE publication_id = ?1",
            params![
                publication_id.as_bytes(),
                scope.context_id.to_bytes(),
                scope.chapter_id.to_bytes(),
                scope.language_tag,
                scope.target_id.as_bytes(),
                publication.published_utc_ms,
                publication.published_link,
                publication.tz_offset_min,
            ],
            |row| row.get(0),
        )
        .optional()?;
    if same_fields != Some(true) {
        return Ok(same_fields);
    }
    let recorded = conn
        .prepare(
            "SELECT doc_id, revision_id FROM pub_record_revisions
             WHERE publication_id = ?1 ORDER BY position",
        )?
        .query_map([publication_id.as_bytes()], |row| {
            Ok(PublishedRevision {
                doc_id: DocId::from_bytes(row.get(0)?),
                revision_id: Uuid::from_bytes(row.get(1)?),
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Some(recorded == publication.revisions))
}

/// Bổ sung ít nhất một revision vào lần đăng chưa gắn bản, giữ ID và ngày đăng.
/// Mốc đại diện khi gắn bản lấy từ Doc vai main đầu tiên trong thứ tự đã lưu.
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
        if let Some(main) = write_revisions(tx, scope, publication_id, revisions)? {
            confirm_latest_bound(tx, scope, publication_id, main, now)?;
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

fn write_revisions(
    tx: &Transaction<'_>,
    scope: PublicationScope<'_>,
    publication_id: Uuid,
    revisions: &[PublishedRevision],
) -> Result<Option<PublishedRevision>, AppError> {
    let mut seen_docs = HashSet::new();
    let mut first_main = None;
    let mut validate = tx.prepare(
        "SELECT cd.role_code = 'main' FROM chapter_docs cd JOIN docs d USING (doc_id)
         WHERE cd.context_id = ?1 AND cd.chapter_id = ?2 AND d.language_tag = ?3
           AND d.doc_id = ?4",
    )?;
    let mut insert = tx.prepare(
        "INSERT INTO pub_record_revisions (publication_id, position, doc_id, revision_id)
         VALUES (?1, ?2, ?3, ?4)",
    )?;
    for (position, revision) in (1_i64..).zip(revisions) {
        let is_main: Option<bool> = validate
            .query_row(
                params![
                    scope.context_id.to_bytes(),
                    scope.chapter_id.to_bytes(),
                    scope.language_tag,
                    revision.doc_id.to_bytes()
                ],
                |row| row.get(0),
            )
            .optional()?;
        if is_main.is_none()
            || !seen_docs.insert(revision.doc_id)
            || find_visible_revision(tx, scope.context_id, revision.doc_id, revision.revision_id)?
                .is_none()
        {
            return Err(invalid(
                "revisions",
                "invalid",
                "Expected one revision per document of the chapter and language",
            ));
        }
        if is_main == Some(true) && first_main.is_none() {
            first_main = Some(*revision);
        }
        // Khóa ngoại của danh sách ghim cả các mốc ngoài mốc đại diện của N2.
        insert.execute(params![
            publication_id.as_bytes(),
            position,
            revision.doc_id.to_bytes(),
            revision.revision_id.as_bytes()
        ])?;
    }
    Ok(first_main)
}

fn confirm_latest_bound(
    tx: &Transaction<'_>,
    scope: PublicationScope<'_>,
    publication_id: Uuid,
    revision: PublishedRevision,
    now: UtcMs,
) -> Result<(), AppError> {
    // N2 chỉ có một mốc Đã đăng hiện hành. Gắn bản cho lần cũ không được kéo mốc lùi.
    let is_latest_bound: bool = tx.query_row(
        &format!(
            "WITH RECURSIVE {}
         SELECT publication_id = ?5 FROM ordered_publications
         WHERE record_kind IN ('publish', 'republish') AND unbound = 0
         ORDER BY event_order LIMIT 1",
            super::summary::ORDERED_PUBLICATIONS
        ),
        params![
            scope.context_id.to_bytes(),
            scope.language_tag,
            rusqlite::types::Null,
            scope.chapter_id.to_bytes(),
            publication_id.as_bytes()
        ],
        |row| row.get(0),
    )?;
    if is_latest_bound {
        confirm_progress(
            tx,
            &ConfirmProgress {
                progress_id: None,
                context_id: scope.context_id,
                chapter_id: scope.chapter_id,
                language_tag: scope.language_tag,
                stage_code: "published",
                doc_id: Some(revision.doc_id),
                revision_id: Some(revision.revision_id),
                now,
            },
        )?;
    }
    Ok(())
}
