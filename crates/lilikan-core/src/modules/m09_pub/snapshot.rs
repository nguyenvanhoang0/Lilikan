//! Dữ liệu trang Tiến độ trong một giao dịch đọc.
use super::{
    ScopeTarget, read_scope_features,
    summary::{ORDERED_PUBLICATIONS, ready_rows},
};
use crate::{
    common::{
        error::AppError,
        id::{ChapterId, ContextId, DocId, StoryId, VolumeId},
    },
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n2_library::{read_chapters, read_volumes},
        n3_editor::default_doc_language,
        n4_versions::revision_write_order,
    },
};
use rusqlite::{Connection, OptionalExtension, params};
use std::collections::{HashMap, HashSet};
use uuid::Uuid;
/// Ngữ cảnh chính cần đọc.
#[derive(Debug, serde::Serialize, serde::Deserialize, ts_rs::TS)]
#[ts(export)]
pub struct PubStoryProgressGetReq {
    pub context_id: ContextId,
}
/// Ảnh chụp Tiến độ của Truyện.
#[derive(Debug, serde::Serialize, serde::Deserialize, ts_rs::TS)]
#[ts(export)]
pub struct PubStoryProgressGetRes {
    pub enabled: bool,
    pub story_title: String,
    pub language_tag: String,
    pub volumes: Vec<StoryVolume>,
    pub chapters: Vec<StoryChapter>,
    pub targets: Vec<StoryTarget>,
    pub readiness: Vec<StoryReady>,
    pub untargeted: Vec<StoryMark>,
    pub records: Vec<StoryRecord>,
}
/// Quyển trong mạch.
#[derive(Debug, serde::Serialize, serde::Deserialize, ts_rs::TS)]
#[ts(export)]
pub struct StoryVolume {
    pub volume_id: VolumeId,
    pub title: String,
}
/// Chương theo thứ tự kể.
#[derive(Debug, serde::Serialize, serde::Deserialize, ts_rs::TS)]
#[ts(export)]
pub struct StoryChapter {
    pub chapter_id: ChapterId,
    pub chapter_no: Option<i64>,
    pub title: String,
    pub volume_id: Option<VolumeId>,
    pub doc_id: Option<DocId>,
    pub stage: Option<String>,
    pub revisions: Vec<StoryRevision>,
}
/// Bản lưu để tra nhãn hoặc chọn đăng.
#[derive(Debug, serde::Serialize, serde::Deserialize, ts_rs::TS)]
#[ts(export)]
pub struct StoryRevision {
    pub revision_id: Uuid,
    pub version_no: i64,
    pub pickable: bool,
}
/// Nơi đăng của Truyện.
#[derive(Debug, serde::Serialize, serde::Deserialize, ts_rs::TS)]
#[ts(export)]
pub struct StoryTarget {
    pub target_id: Uuid,
    pub name: String,
    pub is_default: bool,
}
/// Mốc chờ đăng hoặc cập nhật.
#[derive(Debug, serde::Serialize, serde::Deserialize, ts_rs::TS)]
#[ts(export)]
pub struct StoryReady {
    pub progress_id: Uuid,
    pub chapter_id: ChapterId,
    pub target_id: Uuid,
    pub revision_id: Uuid,
}
/// Mốc không đích.
#[derive(Debug, serde::Serialize, serde::Deserialize, ts_rs::TS)]
#[ts(export)]
pub struct StoryMark {
    pub progress_id: Uuid,
    pub chapter_id: ChapterId,
    pub stage: String,
    pub revision_id: Uuid,
}
/// Lần đăng kèm ngày địa phương.
#[derive(Debug, serde::Serialize, serde::Deserialize, ts_rs::TS)]
#[ts(export)]
pub struct StoryRecord {
    pub publication_id: Uuid,
    pub chapter_id: ChapterId,
    pub target_id: Uuid,
    pub language_tag: String,
    pub record_kind: String,
    pub replaces_publication_id: Option<Uuid>,
    pub published_utc_ms: i64,
    pub published_link: Option<String>,
    pub revision_id: Option<Uuid>,
    pub local_day: i64,
}
/// Đọc cả khi tắt Đăng kỳ. Sai ngữ cảnh trả `notfound.object`.
pub fn pub_story_progress_get(
    vault: &Vault,
    req: PubStoryProgressGetReq,
) -> Result<PubStoryProgressGetRes, AppError> {
    vault.read(DbFile::Workspace, |conn| read(conn, req.context_id))
}

pub(super) fn read(
    conn: &Connection,
    context: ContextId,
) -> Result<PubStoryProgressGetRes, AppError> {
    let key = context.to_bytes();
    let (story, story_title) = conn
        .query_row(
            "SELECT s.story_id, s.title FROM stories s
         JOIN contexts c ON c.scope_id = s.story_id
         WHERE c.context_kind = 'main' AND c.context_id = ?1",
            [key],
            |r| Ok((StoryId::from_bytes(r.get(0)?), r.get(1)?)),
        )
        .optional()?
        .ok_or_else(|| AppError::new("notfound.object"))?;
    let enabled = read_scope_features(conn, ScopeTarget::Story(story))?
        .get("lib.pub")
        .is_some_and(|f| f.value);
    let language_tag = default_doc_language(conn, context, None)?;
    let volumes = read_volumes(conn, story)?
        .into_iter()
        .map(|v| StoryVolume {
            volume_id: v.volume_id,
            title: v.title,
        })
        .collect();
    let targets = conn
        .prepare(
            "SELECT target_id, name, is_default FROM pub_targets
         WHERE story_id = ?1 ORDER BY created_utc_ms, target_id",
        )?
        .query_map([story.to_bytes()], |r| {
            Ok(StoryTarget {
                target_id: Uuid::from_bytes(r.get(0)?),
                name: r.get(1)?,
                is_default: r.get(2)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    let readiness = ready_rows(conn, context, &language_tag, None)?
        .into_iter()
        .map(|(item, _)| item)
        .collect();
    let mut events = conn.prepare(&format!(
        "WITH RECURSIVE {ORDERED_PUBLICATIONS}
         SELECT p.publication_id, p.chapter_id, p.target_id, p.language_tag,
                p.record_kind, p.replaces_publication_id, p.published_utc_ms, p.published_link,
                (SELECT rr.revision_id FROM pub_record_revisions rr
                 WHERE rr.publication_id = p.publication_id AND rr.doc_id = (
                    SELECT d.doc_id FROM chapter_docs d
                    WHERE d.context_id = ?1 AND d.chapter_id = p.chapter_id AND d.role_code = 'main'
                    ORDER BY d.position, d.doc_id LIMIT 1)), o.local_day
         FROM ordered_publications o JOIN pub_records p USING(publication_id)
         ORDER BY o.event_order DESC"
    ))?;
    let records = events
        .query_map(
            params![key, None::<String>, None::<String>, None::<String>],
            |r| {
                Ok(StoryRecord {
                    publication_id: Uuid::from_bytes(r.get(0)?),
                    chapter_id: ChapterId::from_bytes(r.get(1)?),
                    target_id: Uuid::from_bytes(r.get(2)?),
                    language_tag: r.get(3)?,
                    record_kind: r.get(4)?,
                    replaces_publication_id: r.get::<_, Option<_>>(5)?.map(Uuid::from_bytes),
                    published_utc_ms: r.get(6)?,
                    published_link: r.get(7)?,
                    revision_id: r.get::<_, Option<_>>(8)?.map(Uuid::from_bytes),
                    local_day: r.get(9)?,
                })
            },
        )?
        .collect::<Result<Vec<_>, _>>()?;
    let recorded: HashSet<_> = records
        .iter()
        .filter(|r| r.language_tag == language_tag)
        .map(|r| r.chapter_id)
        .collect();
    let mut stages = HashMap::new();
    let mut untargeted = vec![];
    let mut marks = conn.prepare(
        "WITH ranked AS (
            SELECT progress_id, chapter_id, stage_code, revision_id,
                   row_number() OVER (PARTITION BY chapter_id, stage_code
                       ORDER BY confirmed_utc_ms DESC, progress_id DESC) AS n
            FROM work_progress WHERE context_id = ?1 AND language_tag = ?2 AND revoked_utc_ms IS NULL
         )
         SELECT chapter_id, stage_code, progress_id, revision_id
         FROM ranked LEFT JOIN pub_readiness pr USING(progress_id)
         WHERE n = 1 AND pr.progress_id IS NULL
         ORDER BY CASE stage_code WHEN 'planned' THEN 1 WHEN 'writing' THEN 2
                                  WHEN 'draft_done' THEN 3 WHEN 'edited' THEN 4 END"
    )?;
    let mut rows = marks.query(params![key, language_tag])?;
    while let Some(r) = rows.next()? {
        let chapter_id = ChapterId::from_bytes(r.get(0)?);
        let stage: String = r.get(1)?;
        match stage.as_str() {
            "planned" | "writing" | "draft_done" | "edited" => {
                stages.insert(chapter_id, stage);
            }
            "ready" | "published" if stage == "ready" || !recorded.contains(&chapter_id) => {
                if let Some(id) = r.get::<_, Option<_>>(3)? {
                    untargeted.push(StoryMark {
                        chapter_id,
                        stage,
                        progress_id: Uuid::from_bytes(r.get(2)?),
                        revision_id: Uuid::from_bytes(id),
                    })
                }
            }
            _ => {}
        }
    }
    let mut versions = revisions(conn, context, &language_tag)?;
    let chapters = read_chapters(conn, context)?
        .into_iter()
        .map(|c| StoryChapter {
            chapter_id: c.chapter_id,
            chapter_no: c.chapter_no,
            title: c.title,
            volume_id: c.volume_id,
            doc_id: c.doc_id,
            stage: stages.remove(&c.chapter_id),
            revisions: c
                .doc_id
                .and_then(|id| versions.remove(&id))
                .unwrap_or_default(),
        })
        .collect();
    Ok(PubStoryProgressGetRes {
        enabled,
        story_title,
        language_tag,
        volumes,
        chapters,
        targets,
        readiness,
        untargeted,
        records,
    })
}

// Như latest_main_writes, đầu khôi phục có thể không phải lượt ghi nội dung.
fn revisions(
    conn: &Connection,
    context: ContextId,
    language: &str,
) -> Result<HashMap<DocId, Vec<StoryRevision>>, AppError> {
    let order = revision_write_order(conn)?;
    let mut stmt = conn.prepare(&format!(
        "WITH chosen AS (
            SELECT tip.doc_id, CASE WHEN tip.is_content_write = 1 THEN tip.{order} ELSE (
                SELECT coalesce(max(w.{order}) FILTER (WHERE w.content_key = tip.content_key),
                                max(w.{order}))
                FROM doc_revisions w
                WHERE w.doc_id = tip.doc_id AND w.version_id = tip.version_id
                  AND w.is_content_write = 1 AND w.{order} < tip.{order}
            ) END AS seq
            FROM doc_version_tips t JOIN doc_revisions tip USING(revision_id)
            JOIN objects o ON o.object_id = t.version_id AND o.lifecycle = 'active' AND o.presence = 'present'
            WHERE t.context_id = ?1
         ), refs AS (
            SELECT revision_id FROM work_progress WHERE context_id = ?1 AND revoked_utc_ms IS NULL
            UNION
            SELECT revision_id FROM pub_record_revisions JOIN pub_records USING(publication_id)
            WHERE context_id = ?1
         )
         SELECT r.doc_id, r.revision_id, v.version_no, c.seq IS NOT NULL AS pickable
         FROM doc_heads h JOIN docs d USING(doc_id) JOIN doc_revisions r USING(doc_id)
         JOIN doc_versions v ON v.version_id = r.version_id
         LEFT JOIN chosen c ON c.doc_id = r.doc_id AND c.seq = r.{order}
         WHERE h.context_id = ?1 AND d.language_tag = ?2 AND (c.seq IS NOT NULL OR r.revision_id IN refs)
         ORDER BY pickable, v.version_id = h.main_version_id, v.version_no, r.{order}"
    ))?;
    let mut rows = stmt.query(params![context.to_bytes(), language])?;
    let mut out = HashMap::<DocId, Vec<StoryRevision>>::new();
    while let Some(r) = rows.next()? {
        out.entry(DocId::from_bytes(r.get(0)?))
            .or_default()
            .push(StoryRevision {
                revision_id: Uuid::from_bytes(r.get(1)?),
                version_no: r.get(2)?,
                pickable: r.get(3)?,
            });
    }
    Ok(out)
}
