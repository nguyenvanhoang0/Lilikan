//! So bản đang viết với bản đã đăng (P-G61), bản chính với bản đã xác nhận sẵn sàng (P-K43).
//!
//! So theo `content_key`, không theo giờ hay số lần lưu, nên viết về đúng chữ cũ thì hết dấu. Xác nhận sẵn sàng
//! nói về bản sẽ đăng nên chữ đang viết ở phiên bản khác không làm nó cũ đi. Không biết bản đã đăng
//! thì trả `unknown`, không trả `no`.
use super::snapshot::{ChapterTarget, EditedSince, StoryChapter, StoryTarget};
use crate::common::{
    error::AppError,
    id::{ChapterId, ContextId, DocId},
};
use rusqlite::Connection;
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Default)]
struct Pair {
    /// Thứ tự của lần đăng gần nhất và bản nó gắn, bản trống là chưa gắn.
    published: Option<(usize, Option<Uuid>)>,
    ready: Option<Uuid>,
}

/// Các cặp Chương, nơi đăng có bản để so.
pub(super) struct Compared {
    enabled: bool,
    pairs: HashMap<(ChapterId, Option<Uuid>), Pair>,
}

impl Compared {
    /// Đăng kỳ tắt thì gộp mọi nơi đăng của Chương thành một cặp không đích.
    pub(super) fn new(enabled: bool) -> Self {
        Self {
            enabled,
            pairs: HashMap::new(),
        }
    }

    fn pair(&mut self, chapter_id: ChapterId, target_id: Option<Uuid>) -> &mut Pair {
        let target_id = target_id.filter(|_| self.enabled);
        self.pairs.entry((chapter_id, target_id)).or_default()
    }

    /// Lần đăng hoặc mốc Đã đăng còn hiệu lực. `order` lớn hơn là mới hơn.
    pub(super) fn publish(
        &mut self,
        chapter_id: ChapterId,
        target_id: Option<Uuid>,
        order: usize,
        revision_id: Option<Uuid>,
    ) {
        let pair = self.pair(chapter_id, target_id);
        if pair.published.is_none_or(|(latest, _)| latest <= order) {
            pair.published = Some((order, revision_id));
        }
    }

    pub(super) fn confirm(
        &mut self,
        chapter_id: ChapterId,
        target_id: Option<Uuid>,
        revision_id: Uuid,
    ) {
        self.pair(chapter_id, target_id).ready = Some(revision_id);
    }

    /// Trả các cặp theo thứ tự kể rồi theo nơi đăng, cặp không đích đứng cuối. Chương đã rời mạch bị bỏ.
    pub(super) fn finish(
        mut self,
        conn: &Connection,
        context: ContextId,
        chapters: &[StoryChapter],
        targets: &[StoryTarget],
    ) -> Result<Vec<ChapterTarget>, AppError> {
        if self.pairs.is_empty() {
            return Ok(vec![]);
        }
        let now = current_contents(conn, context)?;
        let saved = compared_revisions(conn, context)?;
        let edited = |revision: Option<Uuid>, side: fn(&CurrentContent) -> Option<&String>| {
            let Some(saved) = revision.and_then(|id| saved.get(&id)) else {
                return EditedSince::Unknown;
            };
            match (&saved.content_key, now.get(&saved.doc_id).and_then(side)) {
                (Some(then), Some(now)) if then == now => EditedSince::No,
                (Some(_), Some(_)) => EditedSince::Yes,
                _ => EditedSince::Unknown,
            }
        };
        let places: Vec<_> = targets
            .iter()
            .map(|target| Some(target.target_id))
            .chain([None])
            .collect();
        let mut rows = Vec::with_capacity(self.pairs.len());
        for chapter in chapters {
            for &target_id in &places {
                let Some(pair) = self.pairs.remove(&(chapter.chapter_id, target_id)) else {
                    continue;
                };
                let ready = pair.ready.and_then(|id| saved.get(&id));
                rows.push(ChapterTarget {
                    chapter_id: chapter.chapter_id,
                    target_id,
                    edited_after_published: pair
                        .published
                        .map_or(EditedSince::No, |(_, revision)| {
                            edited(revision, |now| Some(&now.working))
                        }),
                    edited_after_ready: pair.ready.map_or(EditedSince::No, |revision| {
                        edited(Some(revision), |now| now.main.as_ref())
                    }),
                    ready_saved_utc_ms: ready.map(|revision| revision.saved_utc_ms),
                    ready_version_no: ready.map(|revision| revision.version_no),
                    ready_version_label: ready.and_then(|revision| revision.label.clone()),
                });
            }
        }
        Ok(rows)
    }
}

/// Khóa nội dung hiện nay của một Doc.
struct CurrentContent {
    working: String,
    /// Trống khi bản chính không còn dùng được.
    main: Option<String>,
}

fn current_contents(
    conn: &Connection,
    context: ContextId,
) -> Result<HashMap<DocId, CurrentContent>, AppError> {
    Ok(conn
        .prepare(
            "SELECT h.doc_id, w.content_key,
                    CASE WHEN o.lifecycle = 'active' AND o.presence = 'present' THEN m.content_key END
             FROM doc_heads h
             JOIN doc_revisions w ON w.revision_id = h.working_revision_id
             JOIN doc_version_tips t ON t.context_id = h.context_id AND t.doc_id = h.doc_id
                AND t.version_id = h.main_version_id
             JOIN doc_revisions m ON m.revision_id = t.revision_id
             JOIN objects o ON o.object_id = h.main_version_id
             WHERE h.context_id = ?1",
        )?
        .query_map([context.to_bytes()], |row| {
            Ok((
                DocId::from_bytes(row.get(0)?),
                CurrentContent {
                    working: row.get(1)?,
                    main: row.get(2)?,
                },
            ))
        })?
        .collect::<Result<_, _>>()?)
}

struct ComparedRevision {
    doc_id: DocId,
    /// Trống khi phiên bản đã xóa hoặc nội dung không còn trong kho.
    content_key: Option<String>,
    saved_utc_ms: i64,
    version_no: i64,
    label: Option<String>,
}

fn compared_revisions(
    conn: &Connection,
    context: ContextId,
) -> Result<HashMap<Uuid, ComparedRevision>, AppError> {
    Ok(conn
        .prepare(
            "WITH refs AS (
                SELECT revision_id FROM work_progress
                WHERE context_id = ?1 AND revoked_utc_ms IS NULL AND stage_code IN ('ready', 'published')
                UNION
                SELECT revision_id FROM pub_record_revisions JOIN pub_records USING (publication_id)
                WHERE context_id = ?1 AND voided_utc_ms IS NULL
             )
             SELECT r.revision_id, r.doc_id,
                    CASE WHEN o.lifecycle <> 'purged_stub' AND o.presence = 'present' THEN b.content_key END,
                    r.saved_utc_ms, v.version_no, v.label
             FROM refs JOIN doc_revisions r USING (revision_id)
             JOIN doc_versions v ON v.version_id = r.version_id
             JOIN objects o ON o.object_id = r.version_id
             LEFT JOIN content_blobs b ON b.content_key = r.content_key",
        )?
        .query_map([context.to_bytes()], |row| {
            Ok((
                Uuid::from_bytes(row.get(0)?),
                ComparedRevision {
                    doc_id: DocId::from_bytes(row.get(1)?),
                    content_key: row.get(2)?,
                    saved_utc_ms: row.get(3)?,
                    version_no: row.get(4)?,
                    label: row.get(5)?,
                },
            ))
        })?
        .collect::<Result<_, _>>()?)
}
