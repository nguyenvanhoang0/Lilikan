//! Tổng hợp theo nhánh, ngôn ngữ và đích từ một ảnh chụp nhất quán của kho.

use rusqlite::params;
use uuid::Uuid;

use super::{PublicationScope, PublishedRevision, records::chapter_volume, target_in_context};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ChapterId, ContextId, DocId},
    },
    foundation::n1_vault::storage::{DbFile, Vault},
};

/// Lần đăng đã xác nhận. Danh sách mốc theo thứ tự công bố; `None` là chưa gắn bản.
#[derive(Debug, PartialEq, Eq)]
pub struct Publication {
    pub publication_id: Uuid,
    pub published_utc_ms: UtcMs,
    pub revisions: Option<Vec<PublishedRevision>>,
}

/// Số Chương ở từng mốc, kho và bản cập nhật theo thứ tự kể, cùng ID các lần chưa gắn bản.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct ProgressSummary {
    pub draft_done: i64,
    pub edited: i64,
    pub published: i64,
    pub backlog: Vec<ChapterId>,
    pub pending_updates: Vec<ChapterId>,
    pub unbound_publications: Vec<Uuid>,
}

/// Đọc lịch sử đúng mốc ở đích, kể cả khi tính năng tắt hoặc Chương lưu trữ.
/// Đích khác Truyện hay Chương ngoài nhánh trả `notfound.object`.
pub fn list_publications(
    vault: &Vault,
    scope: PublicationScope<'_>,
) -> Result<Vec<Publication>, AppError> {
    vault.read(DbFile::Workspace, |conn| {
        target_in_context(conn, scope.context_id, scope.target_id)?;
        chapter_volume(conn, scope)?;
        let mut query = conn.prepare(
            "SELECT p.publication_id, p.published_utc_ms, p.unbound, r.doc_id, r.revision_id
             FROM pub_records p LEFT JOIN pub_record_revisions r USING (publication_id)
             WHERE p.context_id = ?1 AND p.chapter_id = ?2 AND p.language_tag = ?3 AND p.target_id = ?4
               AND p.record_kind = 'publish' AND p.edition_id IS NULL
             ORDER BY p.published_utc_ms DESC, p.publication_id DESC, r.position",
        )?;
        let mut rows = query.query(params![scope.context_id.to_bytes(), scope.chapter_id.to_bytes(),
                                           scope.language_tag, scope.target_id.as_bytes()])?;
        let mut history = Vec::<Publication>::new();
        while let Some(row) = rows.next()? {
            let publication_id = Uuid::from_bytes(row.get(0)?);
            if history.last().is_none_or(|last| last.publication_id != publication_id) {
                let unbound: bool = row.get(2)?;
                history.push(Publication {
                    publication_id,
                    published_utc_ms: row.get(1)?,
                    revisions: (!unbound).then(Vec::new),
                });
            }
            if let Some(revisions) = history.last_mut().and_then(|entry| entry.revisions.as_mut()) {
                revisions.push(PublishedRevision {
                    doc_id: DocId::from_bytes(row.get(3)?),
                    revision_id: Uuid::from_bytes(row.get(4)?),
                });
            }
        }
        Ok(history)
    })
}

/// Đọc tổng hợp, Chương trong kho và bản cập nhật chờ đăng, kể cả khi tính năng tắt.
/// Đích ngoài Truyện hoặc ngữ cảnh ngoài nhánh chính trả `notfound.object`.
pub fn summarize_progress(
    vault: &Vault,
    context_id: ContextId,
    language_tag: &str,
    target_id: Uuid,
) -> Result<ProgressSummary, AppError> {
    vault.read(DbFile::Workspace, |conn| {
        target_in_context(conn, context_id, target_id)?;
        let scope = params![context_id.to_bytes(), language_tag, target_id.as_bytes()];
        let (draft_done, edited) = conn.query_row(
            "SELECT count(DISTINCT CASE WHEN stage_code = 'draft_done' THEN chapter_id END),
                    count(DISTINCT CASE WHEN stage_code = 'edited' THEN chapter_id END)
             FROM work_progress
             WHERE context_id = ?1 AND language_tag = ?2 AND revoked_utc_ms IS NULL
               AND stage_code IN ('draft_done', 'edited')",
            params![context_id.to_bytes(), language_tag],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;
        let published = conn.query_row(
            "SELECT count(DISTINCT chapter_id) FROM pub_records
             WHERE context_id = ?1 AND language_tag = ?2 AND target_id = ?3
               AND record_kind = 'publish' AND edition_id IS NULL",
            scope, |row| row.get(0),
        )?;
        let mut unbound = conn.prepare(
            "SELECT publication_id FROM pub_records
             WHERE context_id = ?1 AND language_tag = ?2 AND target_id = ?3
               AND record_kind = 'publish' AND edition_id IS NULL AND unbound = 1
             ORDER BY published_utc_ms DESC, publication_id DESC",
        )?;
        let unbound_publications = unbound.query_map(scope, |row| Ok(Uuid::from_bytes(row.get(0)?)))?
            .collect::<Result<_, _>>()?;

        // Chọn mốc hiện hành như N2, rồi mới lọc đích. Lọc đích trước có thể hồi sinh mốc cũ.
        let mut ready = conn.prepare(
            "WITH current_ready AS (
                SELECT progress_id, chapter_id, revision_id,
                       row_number() OVER (PARTITION BY chapter_id
                           ORDER BY confirmed_utc_ms DESC, progress_id DESC) AS rank
                FROM work_progress
                WHERE context_id = ?1 AND language_tag = ?2
                  AND stage_code = 'ready' AND revoked_utc_ms IS NULL
             )
             SELECT r.chapter_id, p.publication_id IS NULL,
                    COALESCE(p.unbound = 0 AND NOT EXISTS (
                        SELECT 1 FROM pub_record_revisions rev
                        WHERE rev.publication_id = p.publication_id AND rev.revision_id = r.revision_id
                    ), 0)
             FROM current_ready r JOIN pub_readiness pr USING (progress_id)
             JOIN chapter_placements cp ON cp.context_id = ?1 AND cp.chapter_id = r.chapter_id
             LEFT JOIN pub_records p ON p.publication_id = (
                 SELECT latest.publication_id FROM pub_records latest
                 WHERE latest.context_id = ?1 AND latest.language_tag = ?2
                   AND latest.target_id = ?3 AND latest.chapter_id = r.chapter_id
                   AND latest.record_kind = 'publish' AND latest.edition_id IS NULL
                 ORDER BY latest.published_utc_ms DESC, latest.publication_id DESC LIMIT 1
             )
             WHERE r.rank = 1 AND pr.target_id = ?3
             ORDER BY cp.sort_key, r.chapter_id",
        )?;
        let mut backlog = Vec::new();
        let mut pending_updates = Vec::new();
        let mut rows = ready.query(scope)?;
        while let Some(row) = rows.next()? {
            let chapter = ChapterId::from_bytes(row.get(0)?);
            if row.get::<_, bool>(1)? {
                backlog.push(chapter);
            } else if row.get::<_, bool>(2)? {
                pending_updates.push(chapter);
            }
        }
        Ok(ProgressSummary { draft_done, edited, published, backlog, pending_updates, unbound_publications })
    })
}
