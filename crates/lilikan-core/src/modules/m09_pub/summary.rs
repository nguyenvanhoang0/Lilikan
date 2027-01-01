//! Tổng hợp theo nhánh, ngôn ngữ và đích từ một ảnh chụp nhất quán của kho.

use rusqlite::params;
use uuid::Uuid;

use super::{
    PublicationScope, PublishedRevision,
    language::{in_language_sql, on_page_sql, record_language_sql},
    records::chapter_volume,
    target_in_context,
};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ChapterId, ContextId, DocId},
        language::primary_sql,
    },
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n2_library::mark_language_sql,
    },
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
    pub number: RecordedNumber,
}

/// Số của Chương lúc ghi lần đăng, giữ nguyên khi Chương đổi số (P-G88). Mọi trường trống là không biết.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct RecordedNumber {
    /// `main` là dãy chính, dãy riêng là mã loại Chương.
    pub series: Option<String>,
    pub chapter_no: Option<i64>,
    /// Tên đang dùng của loại ở dãy riêng. Trống với dãy chính và loại đã xóa.
    pub series_name: Option<String>,
}

impl RecordedNumber {
    // Cột của `recorded_number_sql`, bắt đầu từ `first`.
    pub(super) fn from_row(row: &rusqlite::Row<'_>, first: usize) -> rusqlite::Result<Self> {
        Ok(Self {
            series: row.get(first)?,
            chapter_no: row.get(first + 1)?,
            series_name: row.get(first + 2)?,
        })
    }
}

/// Ba cột của [`RecordedNumber`] cho hàng `record` của `pub_records`.
pub(super) fn recorded_number_sql(record: &str) -> String {
    format!(
        "{record}.recorded_series, {record}.recorded_chapter_no,
         (SELECT k.name FROM chapter_kinds k JOIN contexts c ON c.scope_id = k.story_id
          WHERE c.context_id = {record}.context_id AND k.kind_id = {record}.recorded_series
            AND k.kind_id <> 'main')"
    )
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

// Bỏ qua lần ghi nhầm đã bỏ (P-G22). Giữ cả lần gỡ khi lần chuỗi. Chỉ nối cùng Chương và cùng giờ trong phạm vi này.
// UNION bỏ cặp đã gặp để chuỗi vòng của gói sửa tay cũng dừng.
// Tính một lần vì ngôn ngữ của mỗi hàng phải tra Doc. ?3 trống khi N2 chọn trên mọi đích. Tách phần dư trước khi cộng độ lệch
// để không tràn i64. Dịch phần dư lên hai ngày rồi trừ lại để SQLite chia
// số không âm, tương đương lấy sàn ngay cả trước 1970.
/// Lần đăng còn hiệu lực theo thứ tự mới trước, lọc theo ngôn ngữ đang thuộc về ở `?2`, trống là mọi ngôn ngữ.
pub(super) fn ordered_publications() -> String {
    ordered_publications_where(&in_language_sql(&record_language_sql("record")))
}

fn ordered_publications_where(in_scope: &str) -> String {
    let language = primary_sql(&record_language_sql("record"));
    format!(
        "
    scoped_publications AS MATERIALIZED (
        SELECT publication_id, chapter_id, target_id, {language} AS language, published_utc_ms, published_link,
               record_kind, unbound, replaces_publication_id, recorded_utc_ms, tz_offset_min,
               published_utc_ms / 86400000 +
               (published_utc_ms % 86400000 + coalesce(tz_offset_min, 0) * 60000
                + 2 * 86400000) / 86400000 - 2 AS local_day
        FROM pub_records record
        WHERE context_id = ?1 AND (?2 IS NULL OR {in_scope}) AND (?3 IS NULL OR target_id = ?3) AND edition_id IS NULL
          AND voided_utc_ms IS NULL
          AND (?4 IS NULL OR chapter_id = ?4)
    ), same_time_replacements AS (
        SELECT child.publication_id AS child_id, parent.publication_id AS parent_id
        FROM scoped_publications child JOIN scoped_publications parent
          ON parent.publication_id = child.replaces_publication_id AND parent.language = child.language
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
        SELECT p.publication_id, p.chapter_id, p.target_id, p.local_day, p.published_utc_ms, p.published_link, p.record_kind, p.unbound,
               p.recorded_utc_ms, p.tz_offset_min,
               row_number() OVER (ORDER BY p.local_day DESC, p.recorded_utc_ms DESC, p.published_utc_ms DESC,
                   coalesce(d.depth, 0) DESC, p.publication_id DESC) AS event_order
        FROM scoped_publications p LEFT JOIN publication_depths d USING (publication_id)
    )"
    )
}

const LATEST_PUBLICATIONS: &str = "
    latest_publications AS (
        SELECT publication_id, chapter_id, target_id, record_kind, unbound FROM ordered_publications
        WHERE event_order IN (SELECT min(event_order) FROM ordered_publications GROUP BY chapter_id, target_id)
    )";

fn current_ready(in_scope: &str) -> String {
    format!(
        "current_ready AS (
    SELECT progress_id, chapter_id, doc_id, revision_id,
           row_number() OVER (PARTITION BY chapter_id
               ORDER BY confirmed_utc_ms DESC, progress_id DESC) AS rank
    FROM work_progress mark
    WHERE context_id = ?1 AND {in_scope}
      AND stage_code = 'ready' AND revoked_utc_ms IS NULL
 )"
    )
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
        let ordered = ordered_publications();
        let number = recorded_number_sql("record");
        let mut query = conn.prepare(&format!(
            "WITH RECURSIVE {ordered}
             SELECT p.publication_id, p.published_utc_ms, p.unbound, r.doc_id, r.revision_id, p.published_link,
                    p.recorded_utc_ms, p.tz_offset_min, {number}
             FROM ordered_publications p JOIN pub_records record USING (publication_id) LEFT JOIN pub_record_revisions r USING (publication_id)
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
                    number: RecordedNumber::from_row(row, 8)?,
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
        let ordered = ordered_publications();
        let marked = in_language_sql(&mark_language_sql("wp"));
        let recorded = in_language_sql(&record_language_sql("p"));
        let (draft_done, edited) = conn.query_row(
            &format!("WITH active_chapters AS ({ACTIVE_CHAPTERS})
             SELECT count(DISTINCT chapter_id),
                    count(DISTINCT CASE WHEN stage_code IN ('edited', 'ready', 'published') THEN chapter_id END)
             FROM work_progress wp JOIN active_chapters USING (chapter_id)
             WHERE context_id = ?1 AND {marked} AND revoked_utc_ms IS NULL
               AND stage_code IN ('draft_done', 'edited', 'ready', 'published')"),
            params![context_id.to_bytes(), language_tag],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;
        // Mốc N2 không mang đích. Chỉ dùng mốc khi chưa có lịch sử đăng cho Chương và ngôn ngữ này.
        let published = conn.query_row(
            &format!("WITH RECURSIVE {ordered}, {LATEST_PUBLICATIONS}
             SELECT count(*) FROM (
                 SELECT chapter_id FROM latest_publications
                 WHERE record_kind IN ('publish', 'republish')
                 UNION
                 SELECT wp.chapter_id FROM work_progress wp
                 WHERE wp.context_id = ?1 AND {marked}
                   AND wp.stage_code = 'published' AND wp.revoked_utc_ms IS NULL
                   AND NOT EXISTS (
                       SELECT 1 FROM pub_records p
                       WHERE p.context_id = wp.context_id AND p.chapter_id = wp.chapter_id
                         AND {recorded} AND p.voided_utc_ms IS NULL
                   )
             )"),
            scope, |row| row.get(0),
        )?;
        let mut unbound = conn.prepare(&format!(
            "WITH RECURSIVE {ordered}
             SELECT publication_id FROM ordered_publications
             WHERE record_kind IN ('publish', 'republish') AND unbound = 1
             ORDER BY event_order"
        ))?;
        let unbound_publications = unbound.query_map(scope, |row| Ok(Uuid::from_bytes(row.get(0)?)))?
            .collect::<Result<_, _>>()?;

        // Chọn mốc hiện hành như N2, rồi mới lọc đích. Lọc đích trước có thể hồi sinh mốc cũ.
        // Dùng thứ tự ghi trong Workspace như N4 (A08-Q1). Dọn mốc kỹ thuật
        // có thể cắt chuỗi cha. Lần đăng từ gói có thể chưa qua kiểm của write_revisions.
        let mut backlog = Vec::new();
        let mut pending_updates = Vec::new();
        for (item, initial) in ready_rows(conn, context_id, language_tag, Some(target_id), false)? {
            if initial {
                backlog.push(item.chapter_id);
            } else {
                pending_updates.push(item.chapter_id);
            }
        }
        Ok(ProgressSummary { draft_done, edited, published, backlog, pending_updates, unbound_publications })
    })
}

// Chung cho trang và thống kê. `on_page` chọn hàng theo `on_page_sql`, không thì đúng một ngôn ngữ. Lấy lịch sử của mọi Doc theo quy tắc history_contexts trong một lượt.
pub(super) fn ready_rows(
    conn: &rusqlite::Connection,
    context_id: ContextId,
    language_tag: &str,
    target: Option<Uuid>,
    on_page: bool,
) -> Result<Vec<(super::snapshot::StoryReady, bool)>, AppError> {
    let in_scope = |row: &str, language: &str| {
        if on_page {
            on_page_sql(row, language, "?2")
        } else {
            in_language_sql(language)
        }
    };
    let ordered = ordered_publications_where(&in_scope("record", &record_language_sql("record")));
    let current_ready = current_ready(&in_scope("mark", &mark_language_sql("mark")));
    let prior_in_scope = in_scope("prior", &record_language_sql("prior"));
    let write_order = crate::foundation::n4_versions::revision_write_order(conn)?;

    let mut ready = conn.prepare(
            &format!("WITH RECURSIVE {ordered}, {LATEST_PUBLICATIONS},
             active_chapters AS ({ACTIVE_CHAPTERS}), {current_ready},
             history(doc_id, context_id) AS MATERIALIZED (
                SELECT doc_id, ?1 FROM current_ready WHERE rank=1
                UNION
                SELECT r.doc_id, library.context_id FROM current_ready r
                JOIN contexts main ON main.context_id=?1 AND main.context_kind='main'
                JOIN scopes story ON story.scope_id=main.scope_id AND story.scope_kind='story'
                JOIN objects doc ON doc.object_id=r.doc_id AND doc.owner_scope_id=main.scope_id
                JOIN doc_heads head ON head.context_id=?1 AND head.doc_id=r.doc_id
                JOIN contexts library ON library.context_kind='library'
                WHERE r.rank=1 AND NOT EXISTS (SELECT 1 FROM doc_heads old WHERE old.context_id=library.context_id AND old.doc_id=r.doc_id)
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
                          AND {prior_in_scope} AND prior.target_id = pr.target_id
                          AND prior.record_kind IN ('publish', 'republish') AND prior.edition_id IS NULL
                          AND prior.voided_utc_ms IS NULL
                    ), 0), r.progress_id, pr.target_id, r.revision_id
             FROM current_ready r JOIN pub_readiness pr USING (progress_id)
             JOIN active_chapters cp USING (chapter_id)
             JOIN doc_revisions candidate USING (revision_id)
             JOIN doc_versions candidate_version ON candidate_version.version_id = candidate.version_id
             LEFT JOIN latest_publications p ON p.chapter_id = r.chapter_id AND p.target_id = pr.target_id
             WHERE r.rank = 1 AND (?3 IS NULL OR pr.target_id = ?3)
             ORDER BY cp.sort_key, r.chapter_id"),
        )?;

    let mut rows = ready.query(params![
        context_id.to_bytes(),
        language_tag,
        target.map(|id| *id.as_bytes()),
        rusqlite::types::Null
    ])?;
    let mut result = Vec::new();
    while let Some(row) = rows.next()? {
        let initial: bool = row.get(1)?;
        if initial || row.get::<_, bool>(2)? {
            result.push((
                super::snapshot::StoryReady {
                    chapter_id: ChapterId::from_bytes(row.get(0)?),
                    progress_id: Uuid::from_bytes(row.get(3)?),
                    target_id: Uuid::from_bytes(row.get(4)?),
                    revision_id: Uuid::from_bytes(row.get(5)?),
                    is_update: Some(!initial),
                },
                initial,
            ));
        }
    }
    Ok(result)
}
