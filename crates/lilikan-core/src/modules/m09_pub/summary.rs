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
    pub recorded_utc_ms: Option<UtcMs>,
    pub tz_offset_min: Option<i32>,
    pub published_link: Option<String>,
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

// Giữ cùng điều kiện Chương và Quyển còn trong mạch như danh sách N2.
const ACTIVE_CHAPTERS: &str = "
    SELECT cp.chapter_id, cp.sort_key
    FROM chapter_placements cp
    JOIN chapters c USING (chapter_id)
    JOIN objects o ON o.object_id = c.chapter_id
    LEFT JOIN volumes v ON v.volume_id = cp.volume_id
    LEFT JOIN objects vo ON vo.object_id = v.volume_id
    WHERE cp.context_id = ?1 AND c.detached = 0 AND o.lifecycle = 'active' AND o.presence = 'present'
      AND (cp.volume_id IS NULL OR (v.detached = 0 AND vo.lifecycle = 'active' AND vo.presence = 'present'))";

// Giữ cả lần gỡ khi lần chuỗi. Chỉ nối cùng Chương và cùng giờ trong phạm vi này.
// UNION bỏ cặp đã gặp để chuỗi vòng của gói sửa tay cũng dừng.
// ?3 trống khi N2 chọn trên mọi đích. Tách phần dư trước khi cộng độ lệch
// để không tràn i64. Dịch phần dư lên hai ngày rồi trừ lại để SQLite chia
// số không âm, tương đương lấy sàn ngay cả trước 1970.
pub(super) const ORDERED_PUBLICATIONS: &str = "
    scoped_publications AS (
        SELECT publication_id, chapter_id, target_id, published_utc_ms, published_link,
               record_kind, unbound, replaces_publication_id, recorded_utc_ms, tz_offset_min,
               published_utc_ms / 86400000 +
               (published_utc_ms % 86400000 + coalesce(tz_offset_min, 0) * 60000
                + 2 * 86400000) / 86400000 - 2 AS local_day
        FROM pub_records
        WHERE context_id = ?1 AND language_tag = ?2 AND (?3 IS NULL OR target_id = ?3) AND edition_id IS NULL
          AND (?4 IS NULL OR chapter_id = ?4)
    ), same_time_replacements AS (
        SELECT child.publication_id AS child_id, parent.publication_id AS parent_id
        FROM scoped_publications child JOIN scoped_publications parent
          ON parent.publication_id = child.replaces_publication_id
         AND parent.target_id = child.target_id AND parent.chapter_id = child.chapter_id AND parent.published_utc_ms = child.published_utc_ms
    ), publication_predecessors(publication_id, predecessor_id) AS (
        SELECT child_id, parent_id FROM same_time_replacements
        UNION
        SELECT p.publication_id, r.parent_id
        FROM publication_predecessors p JOIN same_time_replacements r ON r.child_id = p.predecessor_id
    ), publication_depths AS (
        SELECT publication_id, count(*) AS depth
        FROM publication_predecessors WHERE publication_id <> predecessor_id
        GROUP BY publication_id
    ), ordered_publications AS (
        SELECT p.publication_id, p.chapter_id, p.published_utc_ms, p.published_link, p.record_kind, p.unbound,
               p.recorded_utc_ms, p.tz_offset_min,
               row_number() OVER (ORDER BY p.local_day DESC, p.recorded_utc_ms DESC, p.published_utc_ms DESC,
                   coalesce(d.depth, 0) DESC, p.publication_id DESC) AS event_order
        FROM scoped_publications p LEFT JOIN publication_depths d USING (publication_id)
    )";

const LATEST_PUBLICATIONS: &str = "
    latest_publications AS (
        SELECT publication_id, chapter_id, record_kind, unbound FROM ordered_publications
        WHERE event_order IN (SELECT min(event_order) FROM ordered_publications GROUP BY chapter_id)
    )";

const CURRENT_READY: &str = "current_ready AS (
    SELECT progress_id, chapter_id, doc_id, revision_id,
           row_number() OVER (PARTITION BY chapter_id
               ORDER BY confirmed_utc_ms DESC, progress_id DESC) AS rank
    FROM work_progress
    WHERE context_id = ?1 AND language_tag = ?2
      AND stage_code = 'ready' AND revoked_utc_ms IS NULL
 )";

// Mỗi Doc có lịch sử riêng. Chuyển UUID sang hex để SQL khôi phục đúng BLOB qua unhex.
fn ready_history(
    conn: &rusqlite::Connection,
    context_id: ContextId,
    language_tag: &str,
) -> Result<String, AppError> {
    let mut stmt = conn.prepare(&format!(
        "WITH {CURRENT_READY} SELECT DISTINCT doc_id FROM current_ready WHERE rank = 1 AND doc_id IS NOT NULL"
    ))?;
    let docs = stmt.query_map(params![context_id.to_bytes(), language_tag], |row| {
        row.get(0).map(DocId::from_bytes)
    })?;
    let mut pairs = Vec::new();
    for doc in docs {
        let doc = doc?;
        let [current, earlier] =
            crate::foundation::n4_versions::history_contexts(conn, context_id, doc)?;
        pairs.push([doc.0.simple().to_string(), current.0.simple().to_string()]);
        if earlier != current {
            pairs.push([doc.0.simple().to_string(), earlier.0.simple().to_string()]);
        }
    }
    Ok(serde_json::json!(pairs).to_string())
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
        let mut query = conn.prepare(&format!(
            "WITH RECURSIVE {ORDERED_PUBLICATIONS}
             SELECT p.publication_id, p.published_utc_ms, p.unbound, r.doc_id, r.revision_id, p.published_link,
                    p.recorded_utc_ms, p.tz_offset_min
             FROM ordered_publications p LEFT JOIN pub_record_revisions r USING (publication_id)
             WHERE p.record_kind IN ('publish', 'republish')
             ORDER BY p.event_order, r.position"
        ))?;
        let mut rows = query.query(params![
            scope.context_id.to_bytes(),
            scope.language_tag,
            scope.target_id.as_bytes(),
            scope.chapter_id.to_bytes(),
        ])?;
        let mut history = Vec::<Publication>::new();
        while let Some(row) = rows.next()? {
            let publication_id = Uuid::from_bytes(row.get(0)?);
            if history
                .last()
                .is_none_or(|last| last.publication_id != publication_id)
            {
                let unbound: bool = row.get(2)?;
                history.push(Publication {
                    publication_id,
                    published_utc_ms: row.get(1)?,
                    published_link: row.get(5)?,
                    recorded_utc_ms: row.get(6)?,
                    tz_offset_min: row.get(7)?,
                    revisions: (!unbound).then(Vec::new),
                });
            }
            if let Some(revisions) = history
                .last_mut()
                .and_then(|entry| entry.revisions.as_mut())
            {
                revisions.push(PublishedRevision {
                    doc_id: DocId::from_bytes(row.get(3)?),
                    revision_id: Uuid::from_bytes(row.get(4)?),
                });
            }
        }
        Ok(history)
    })
}

/// Đọc tiến độ và kho của Chương còn trong mạch, cả khi tính năng tắt.
/// Số đã đăng và danh sách chưa gắn bản giữ cả lịch sử đã rời mạch.
/// Đích ngoài Truyện hoặc ngữ cảnh ngoài nhánh chính trả `notfound.object`.
pub fn summarize_progress(
    vault: &Vault,
    context_id: ContextId,
    language_tag: &str,
    target_id: Uuid,
) -> Result<ProgressSummary, AppError> {
    vault.read(DbFile::Workspace, |conn| {
        target_in_context(conn, context_id, target_id)?;
        let scope = params![context_id.to_bytes(), language_tag, target_id.as_bytes(), rusqlite::types::Null];
        let (draft_done, edited) = conn.query_row(
            &format!("WITH active_chapters AS ({ACTIVE_CHAPTERS})
             SELECT count(DISTINCT chapter_id),
                    count(DISTINCT CASE WHEN stage_code IN ('edited', 'ready', 'published') THEN chapter_id END)
             FROM work_progress JOIN active_chapters USING (chapter_id)
             WHERE context_id = ?1 AND language_tag = ?2 AND revoked_utc_ms IS NULL
               AND stage_code IN ('draft_done', 'edited', 'ready', 'published')"),
            params![context_id.to_bytes(), language_tag],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;
        // Mốc N2 không mang đích. Chỉ dùng mốc khi chưa có lịch sử đăng cho Chương và ngôn ngữ này.
        let published = conn.query_row(
            &format!("WITH RECURSIVE {ORDERED_PUBLICATIONS}, {LATEST_PUBLICATIONS}
             SELECT count(*) FROM (
                 SELECT chapter_id FROM latest_publications
                 WHERE record_kind IN ('publish', 'republish')
                 UNION
                 SELECT wp.chapter_id FROM work_progress wp
                 WHERE wp.context_id = ?1 AND wp.language_tag = ?2
                   AND wp.stage_code = 'published' AND wp.revoked_utc_ms IS NULL
                   AND NOT EXISTS (
                       SELECT 1 FROM pub_records p
                       WHERE p.context_id = wp.context_id AND p.chapter_id = wp.chapter_id
                         AND p.language_tag = wp.language_tag
                   )
             )"),
            scope, |row| row.get(0),
        )?;
        let mut unbound = conn.prepare(&format!(
            "WITH RECURSIVE {ORDERED_PUBLICATIONS}
             SELECT publication_id FROM ordered_publications
             WHERE record_kind IN ('publish', 'republish') AND unbound = 1
             ORDER BY event_order"
        ))?;
        let unbound_publications = unbound.query_map(scope, |row| Ok(Uuid::from_bytes(row.get(0)?)))?
            .collect::<Result<_, _>>()?;

        // Chọn mốc hiện hành như N2, rồi mới lọc đích. Lọc đích trước có thể hồi sinh mốc cũ.
        // Dùng thứ tự ghi trong Workspace như N4 (A08-Q1). Dọn mốc kỹ thuật
        // có thể cắt chuỗi cha. Lần đăng từ gói có thể chưa qua kiểm của write_revisions.
        let write_order = crate::foundation::n4_versions::revision_write_order(conn)?;
        let history = ready_history(conn, context_id, language_tag)?;
        let mut ready = conn.prepare(
            &format!("WITH RECURSIVE {ORDERED_PUBLICATIONS}, {LATEST_PUBLICATIONS},
             active_chapters AS ({ACTIVE_CHAPTERS}), {CURRENT_READY},
             history(doc_id, context_id) AS MATERIALIZED (
                SELECT unhex(json_extract(value, '$[0]')), unhex(json_extract(value, '$[1]'))
                FROM json_each(?5)
             )
             SELECT r.chapter_id, p.publication_id IS NULL,
                    COALESCE(p.record_kind IN ('publish', 'republish') AND p.unbound = 0 AND EXISTS (
                        SELECT 1 FROM pub_record_revisions entry
                        JOIN doc_revisions bound USING (revision_id)
                        JOIN doc_versions bound_version ON bound_version.version_id = bound.version_id
                        WHERE entry.publication_id = p.publication_id AND entry.doc_id = r.doc_id
                          AND bound.doc_id = r.doc_id AND candidate.doc_id = r.doc_id
                          AND EXISTS (SELECT 1 FROM history h WHERE h.doc_id = r.doc_id AND h.context_id = bound.context_id)
                          AND EXISTS (SELECT 1 FROM history h WHERE h.doc_id = r.doc_id AND h.context_id = candidate.context_id)
                          AND (candidate_version.version_no > bound_version.version_no
                               OR (candidate.version_id = bound.version_id AND candidate.{write_order} > bound.{write_order}))
                    ) AND NOT EXISTS (
                        SELECT 1 FROM pub_record_revisions entry
                        JOIN pub_records prior USING (publication_id)
                        WHERE entry.doc_id = r.doc_id AND entry.revision_id = r.revision_id
                          AND prior.context_id = ?1 AND prior.chapter_id = r.chapter_id
                          AND prior.language_tag = ?2 AND prior.target_id = ?3
                          AND prior.record_kind IN ('publish', 'republish') AND prior.edition_id IS NULL
                    ), 0)
             FROM current_ready r JOIN pub_readiness pr USING (progress_id)
             JOIN active_chapters cp USING (chapter_id)
             JOIN doc_revisions candidate USING (revision_id)
             JOIN doc_versions candidate_version ON candidate_version.version_id = candidate.version_id
             LEFT JOIN latest_publications p ON p.chapter_id = r.chapter_id
             WHERE r.rank = 1 AND pr.target_id = ?3
             ORDER BY cp.sort_key, r.chapter_id"),
        )?;
        let mut backlog = Vec::new();
        let mut pending_updates = Vec::new();
        let mut rows = ready.query(params![
            context_id.to_bytes(), language_tag, target_id.as_bytes(), rusqlite::types::Null, history
        ])?;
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
