//! Dữ liệu trang Tiến độ trong một giao dịch đọc.
use super::{
    ScopeTarget,
    edited::Compared,
    language::{in_language_sql, on_page_sql, record_language_sql},
    read_scope_features,
    summary::{RecordedNumber, ordered_publications, ready_rows, recorded_number_sql},
};
use crate::{
    common::{
        error::AppError,
        id::{ChapterId, ContextId, DocId, StoryId, VolumeId},
    },
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n2_library::{NUMBERS, mark_language_sql, read_chapters, read_volumes},
        n3_editor::default_doc_language,
        n4_versions::{revision_write_order, session_saves},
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
    /// Chương có lần đăng còn hiệu lực hoặc mốc sẵn sàng, theo thứ tự kể rồi theo nơi đăng.
    pub chapter_targets: Vec<ChapterTarget>,
}
/// Một Chương ở một nơi đăng, kèm hai cờ so bản đang viết với bản đã đăng và bản đã xác nhận. Chỉ để báo,
/// tính lại mỗi lượt đọc.
#[derive(Debug, serde::Serialize, serde::Deserialize, ts_rs::TS)]
#[ts(export)]
pub struct ChapterTarget {
    pub chapter_id: ChapterId,
    /// Trống với mốc không đích. Đăng kỳ tắt thì luôn trống, mỗi Chương một phần tử.
    pub target_id: Option<Uuid>,
    /// So với lần đăng gần nhất ở nơi này. `no` cả khi Chương chưa đăng ở đây.
    pub edited_after_published: EditedSince,
    /// So với bản của mốc sẵn sàng đang chờ. `no` cả khi không có mốc.
    pub edited_after_ready: EditedSince,
    /// Giờ lưu, số và tên phiên bản của bản đã xác nhận sẵn sàng.
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ready_saved_utc_ms: Option<i64>,
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ready_version_no: Option<i64>,
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ready_version_label: Option<String>,
}
/// Bản đang viết có khác nội dung bản đem so không. `unknown` khi không biết hay không còn bản đó.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, ts_rs::TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum EditedSince {
    Yes,
    No,
    Unknown,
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
    /// Nhãn đặt gần nhất trong bốn mức viết, cùng luật với trang Quyển. Trống là chưa đặt nhãn.
    pub stage: Option<String>,
    pub revisions: Vec<StoryRevision>,
    /// Bản lưu cuối mỗi buổi viết, gần nhất trước, để chọn bản khi ghi lần đăng.
    #[ts(optional)]
    pub saves: Option<Vec<StorySave>>,
    /// Dấu «Đã đăng»: còn lần đăng hiệu lực chưa bị gỡ ở một đích, hoặc mốc Đã đăng không đích.
    #[ts(optional)]
    pub published: Option<bool>,
}
/// Bản lưu để tra nhãn hoặc chọn đăng.
#[derive(Debug, serde::Serialize, serde::Deserialize, ts_rs::TS)]
#[ts(export)]
pub struct StoryRevision {
    pub revision_id: Uuid,
    pub version_no: i64,
    pub pickable: bool,
}
/// Bản lưu cuối của một buổi viết.
#[derive(Debug, serde::Serialize, serde::Deserialize, ts_rs::TS)]
#[ts(export)]
pub struct StorySave {
    pub revision_id: Uuid,
    pub version_no: i64,
    pub saved_utc_ms: i64,
    /// Bản ghi lúc nhập tệp, màn ghi «Nhập từ …».
    #[ts(optional)]
    pub imported: Option<bool>,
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
    /// Chương đã đăng ở đích này: mốc chờ là bản cập nhật, không phải Chương mới.
    #[ts(optional)]
    pub is_update: Option<bool>,
}
/// Mốc không đích.
#[derive(Debug, serde::Serialize, serde::Deserialize, ts_rs::TS)]
#[ts(export)]
pub struct StoryMark {
    pub progress_id: Uuid,
    pub chapter_id: ChapterId,
    pub stage: String,
    pub revision_id: Uuid,
    /// Ngôn ngữ lúc ghi mốc.
    pub language_tag: String,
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
    /// Giờ ghi và độ lệch của ngày đăng, để nói số dưới đây là của lúc đăng hay của lúc ghi.
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recorded_utc_ms: Option<i64>,
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tz_offset_min: Option<i32>,
    /// Dãy của số Chương lúc ghi: `main`, hoặc mã loại Chương của dãy riêng. Trống khi không biết số.
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recorded_series: Option<String>,
    /// Số của Chương lúc ghi, không đổi theo số hiện nay.
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recorded_chapter_no: Option<i64>,
    /// Tên đang dùng của loại ở dãy riêng. Trống với dãy chính và loại đã xóa.
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recorded_series_name: Option<String>,
    /// Có mặt khi Chương không còn trong mạch, nên `chapters` không có hàng của nó.
    #[ts(optional)]
    pub archived_chapter: Option<ArchivedChapter>,
}
/// Tên và số của Chương đang ở Lưu trữ, cùng số phiên bản của bản đã đăng.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, ts_rs::TS)]
#[ts(export)]
pub struct ArchivedChapter {
    pub title: String,
    /// Số hiện ở màn Lưu trữ. Loại Chương không đánh số thì trống.
    pub chapter_no: Option<i64>,
    pub version_no: Option<i64>,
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
    let targets: Vec<StoryTarget> = conn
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
    let readiness: Vec<StoryReady> = ready_rows(conn, context, &language_tag, None, true)?
        .into_iter()
        .map(|(item, _)| item)
        .collect();
    let ordered = ordered_publications();
    let on_page = on_page_sql("p", &record_language_sql("p"), "?5");
    let number = recorded_number_sql("p");
    let mut events = conn.prepare(&format!(
        "WITH RECURSIVE {ordered}
         SELECT p.publication_id, p.chapter_id, p.target_id, p.language_tag,
                p.record_kind, p.replaces_publication_id, p.published_utc_ms, p.published_link,
                (SELECT rr.revision_id FROM pub_record_revisions rr
                 WHERE rr.publication_id = p.publication_id AND rr.doc_id = (
                    SELECT d.doc_id FROM chapter_docs d
                    WHERE d.context_id = ?1 AND d.chapter_id = p.chapter_id AND d.role_code = 'main'
                    ORDER BY d.position, d.doc_id LIMIT 1)), o.local_day, {on_page},
                p.recorded_utc_ms, p.tz_offset_min, {number}
         FROM ordered_publications o JOIN pub_records p USING(publication_id)
         ORDER BY o.event_order DESC"
    ))?;
    let rows = events
        .query_map(
            params![
                key,
                None::<String>,
                None::<String>,
                None::<String>,
                language_tag
            ],
            |r| {
                let number = RecordedNumber::from_row(r, 13)?;
                let record = StoryRecord {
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
                    recorded_utc_ms: r.get(11)?,
                    tz_offset_min: r.get(12)?,
                    recorded_series: number.series,
                    recorded_chapter_no: number.chapter_no,
                    recorded_series_name: number.series_name,
                    archived_chapter: None,
                };
                Ok((record, r.get::<_, bool>(10)?))
            },
        )?
        .collect::<Result<Vec<_>, _>>()?;
    let on_page = || rows.iter().filter(|(_, on_page)| *on_page).map(|(r, _)| r);
    let recorded: HashSet<_> = on_page().map(|r| r.chapter_id).collect();
    // Lần đăng xếp cũ trước nên giá trị ghi sau cùng là lần mới nhất ở từng đích.
    let latest: HashMap<_, _> = on_page()
        .enumerate()
        .map(|(order, r)| {
            let live = (r.record_kind != "unpublish").then_some((order, r.revision_id));
            ((r.chapter_id, r.target_id), live)
        })
        .collect();
    let mut published: HashSet<_> = latest
        .iter()
        .filter_map(|((chapter_id, _), live)| live.map(|_| *chapter_id))
        .collect();
    let mut records: Vec<_> = rows.into_iter().map(|(record, _)| record).collect();
    let mut stages = HashMap::new();
    let mut untargeted = vec![];
    let on_page = on_page_sql("mark", &mark_language_sql("mark"), "?2");
    let mut marks = conn.prepare(&format!(
        "WITH ranked AS (
            SELECT progress_id, chapter_id, stage_code, revision_id, confirmed_utc_ms, language_tag,
                   row_number() OVER (PARTITION BY chapter_id, stage_code
                       ORDER BY confirmed_utc_ms DESC, progress_id DESC) AS n
            FROM work_progress mark WHERE context_id = ?1 AND {on_page} AND revoked_utc_ms IS NULL
         )
         SELECT chapter_id, stage_code, progress_id, revision_id, language_tag
         FROM ranked LEFT JOIN pub_readiness pr USING(progress_id)
         WHERE n = 1 AND pr.progress_id IS NULL
         ORDER BY confirmed_utc_ms, CASE stage_code WHEN 'planned' THEN 4 WHEN 'writing' THEN 3
                                                    WHEN 'draft_done' THEN 2 WHEN 'edited' THEN 1 END"
    ))?;
    // Nhãn đọc sau ghi đè nhãn đọc trước: lần đặt gần nhất thắng, cùng giờ thì mức thấp hơn, như
    // `currentMark` ở trang Quyển.
    let mut rows = marks.query(params![key, language_tag])?;
    while let Some(r) = rows.next()? {
        let chapter_id = ChapterId::from_bytes(r.get(0)?);
        let stage: String = r.get(1)?;
        match stage.as_str() {
            "planned" | "writing" | "draft_done" | "edited" => {
                stages.insert(chapter_id, stage);
            }
            "ready" | "published" if stage == "ready" || !recorded.contains(&chapter_id) => {
                if stage == "published" {
                    published.insert(chapter_id);
                }
                if let Some(id) = r.get::<_, Option<_>>(3)? {
                    untargeted.push(StoryMark {
                        chapter_id,
                        stage,
                        progress_id: Uuid::from_bytes(r.get(2)?),
                        revision_id: Uuid::from_bytes(id),
                        language_tag: r.get(4)?,
                    })
                }
            }
            _ => {}
        }
    }
    let mut versions = revisions(conn, context, &language_tag)?;
    let mut saves = session_saves(conn, context, &language_tag)?;
    let chapters: Vec<_> = read_chapters(conn, context)?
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
            saves: Some(
                c.doc_id
                    .and_then(|id| saves.remove(&id))
                    .unwrap_or_default()
                    .into_iter()
                    .map(|save| StorySave {
                        revision_id: save.revision_id,
                        version_no: save.version_no,
                        saved_utc_ms: save.saved_utc_ms,
                        imported: Some(save.is_import),
                    })
                    .collect(),
            ),
            published: Some(published.contains(&c.chapter_id)),
        })
        .collect();
    name_archived_chapters(conn, context, &chapters, &mut records)?;
    let mut compared = Compared::new(enabled);
    for ((chapter_id, target_id), live) in latest {
        if let Some((order, revision_id)) = live {
            compared.publish(chapter_id, Some(target_id), order, revision_id);
        }
    }
    for item in &readiness {
        compared.confirm(item.chapter_id, Some(item.target_id), item.revision_id);
    }
    for mark in &untargeted {
        if mark.stage == "published" {
            compared.publish(mark.chapter_id, None, 0, Some(mark.revision_id));
        } else {
            compared.confirm(mark.chapter_id, None, mark.revision_id);
        }
    }
    let chapter_targets = compared.finish(conn, context, &chapters, &targets)?;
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
        chapter_targets,
    })
}

/// Điền tên, số cho lần đăng của Chương đã rời mạch. Không có lần nào như vậy thì không đọc thêm.
fn name_archived_chapters(
    conn: &Connection,
    context: ContextId,
    chapters: &[StoryChapter],
    records: &mut [StoryRecord],
) -> Result<(), AppError> {
    let active: HashSet<_> = chapters.iter().map(|c| c.chapter_id).collect();
    if records.iter().all(|r| active.contains(&r.chapter_id)) {
        return Ok(());
    }
    let mut stmt = conn.prepare(&format!(
        "{NUMBERS}
         SELECT p.publication_id, c.title, n.num, v.version_no
         FROM pub_records p JOIN chapters c USING (chapter_id)
         LEFT JOIN chapter_numbers n ON n.context_id = p.context_id AND n.chapter_id = p.chapter_id
         LEFT JOIN pub_record_revisions rr ON rr.publication_id = p.publication_id AND rr.doc_id = (
            SELECT d.doc_id FROM chapter_docs d
            WHERE d.context_id = p.context_id AND d.chapter_id = p.chapter_id AND d.role_code = 'main'
            ORDER BY d.position, d.doc_id LIMIT 1)
         LEFT JOIN doc_revisions r ON r.revision_id = rr.revision_id
         LEFT JOIN doc_versions v ON v.version_id = r.version_id
         WHERE p.context_id = ?1 AND p.voided_utc_ms IS NULL"
    ))?;
    let mut names = stmt
        .query_map([context.to_bytes()], |r| {
            Ok((
                Uuid::from_bytes(r.get(0)?),
                ArchivedChapter {
                    title: r.get(1)?,
                    chapter_no: r.get(2)?,
                    version_no: r.get(3)?,
                },
            ))
        })?
        .collect::<Result<HashMap<_, _>, _>>()?;
    for record in records {
        if !active.contains(&record.chapter_id) {
            record.archived_chapter = names.remove(&record.publication_id);
        }
    }
    Ok(())
}

// Như latest_main_writes, đầu khôi phục có thể không phải lượt ghi nội dung. Doc khác ngôn ngữ của trang
// chỉ có các bản mà mốc và lần đăng trỏ tới: trang gửi ngôn ngữ của Truyện nên chưa chọn đăng được bản khác.
fn revisions(
    conn: &Connection,
    context: ContextId,
    language: &str,
) -> Result<HashMap<DocId, Vec<StoryRevision>>, AppError> {
    let order = revision_write_order(conn)?;
    let in_language = in_language_sql("d.language_tag");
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
            WHERE context_id = ?1 AND voided_utc_ms IS NULL
         )
         SELECT r.doc_id, r.revision_id, v.version_no, c.seq IS NOT NULL AND {in_language} AS pickable
         FROM doc_heads h JOIN docs d USING(doc_id) JOIN doc_revisions r USING(doc_id)
         JOIN doc_versions v ON v.version_id = r.version_id
         LEFT JOIN chosen c ON c.doc_id = r.doc_id AND c.seq = r.{order}
         WHERE h.context_id = ?1 AND ((c.seq IS NOT NULL AND {in_language}) OR r.revision_id IN refs)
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
