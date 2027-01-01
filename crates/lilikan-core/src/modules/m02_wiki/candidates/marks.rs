//! Dấu «để sau» theo hồ sơ và lượt duyệt của Chương, cùng việc Cần xử lý đi theo dấu.

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use uuid::Uuid;

use super::super::lifecycle::resolve_profile_in;
use crate::{
    common::{UtcMs, error::AppError, id::ContextId},
    foundation::{
        n2_library::review::{WikiCandidateReview, sync_wiki_candidates},
        n3_editor::DocTarget,
    },
};

/// Khóa của gợi ý gắn với một hồ sơ trong `wiki_suggestion_marks`.
const CANDIDATE: &str = "cand:";

fn key_of(profile: Uuid) -> String {
    format!("{CANDIDATE}{profile}")
}

/// Hồ sơ đang để sau trong một Doc. `stored` là ID lúc bấm, `profile` là ID hiện hành sau gộp.
pub(super) struct LaterMark {
    pub stored: Uuid,
    pub profile: Uuid,
}

pub(super) fn read_later(conn: &Connection, target: DocTarget) -> Result<Vec<LaterMark>, AppError> {
    conn.prepare_cached(
        "SELECT suggestion_key FROM wiki_suggestion_marks
         WHERE context_id = ?1 AND doc_id = ?2 AND mark = 'later' ORDER BY suggestion_key",
    )?
    .query_map(
        params![target.context_id.to_bytes(), target.doc_id.to_bytes()],
        |row| row.get::<_, String>(0),
    )?
    .filter_map(|key| key.map(|key| stored_profile(&key)).transpose())
    .map(|stored| {
        let stored = stored?;
        Ok(LaterMark {
            stored,
            profile: resolve_profile_in(conn, stored)?,
        })
    })
    .collect()
}

fn stored_profile(key: &str) -> Option<Uuid> {
    Uuid::parse_str(key.strip_prefix(CANDIDATE)?).ok()
}

pub(super) fn add_later(
    tx: &Transaction<'_>,
    target: DocTarget,
    profile: Uuid,
) -> Result<(), AppError> {
    tx.prepare_cached(
        "INSERT INTO wiki_suggestion_marks (context_id, doc_id, suggestion_key, mark)
         VALUES (?1, ?2, ?3, 'later')
         ON CONFLICT DO UPDATE SET mark = excluded.mark, until_utc_ms = NULL",
    )?
    .execute(params![
        target.context_id.to_bytes(),
        target.doc_id.to_bytes(),
        key_of(profile)
    ])?;
    Ok(())
}

pub(super) fn remove_later(
    tx: &Transaction<'_>,
    target: DocTarget,
    stored: Uuid,
) -> Result<(), AppError> {
    tx.prepare_cached(
        "DELETE FROM wiki_suggestion_marks
         WHERE context_id = ?1 AND doc_id = ?2 AND suggestion_key = ?3 AND mark = 'later'",
    )?
    .execute(params![
        target.context_id.to_bytes(),
        target.doc_id.to_bytes(),
        key_of(stored)
    ])?;
    Ok(())
}

/// Hồ sơ còn dấu «để sau» ở bất kỳ Doc nào.
pub(super) fn is_marked(conn: &Connection, profile: Uuid) -> Result<bool, AppError> {
    Ok(conn
        .prepare_cached(
            "SELECT 1 FROM wiki_suggestion_marks WHERE suggestion_key = ?1 AND mark = 'later'",
        )?
        .exists([key_of(profile)])?)
}

/// Xóa dấu của hồ sơ bị xóa vĩnh viễn, kể cả dấu ghi dưới tên các hồ sơ đã gộp vào nó.
pub(in crate::modules::m02_wiki) fn purge_marks(
    tx: &Transaction<'_>,
    profile: Uuid,
) -> Result<(), AppError> {
    for id in merged_into(tx, profile)? {
        tx.execute(
            "DELETE FROM wiki_suggestion_marks WHERE suggestion_key = ?1",
            [key_of(id)],
        )?;
    }
    Ok(())
}

/// Chuyển dấu «để sau» trong một Truyện sang hồ sơ nhận chỗ nối, kể cả dấu ghi dưới tên các hồ sơ đã
/// gộp vào `from`. Bên gọi tính lại việc Cần xử lý.
pub(in crate::modules::m02_wiki) fn move_marks(
    tx: &Transaction<'_>,
    story: Uuid,
    from: Uuid,
    to: Uuid,
) -> Result<(), AppError> {
    let mut rename = tx.prepare(
        "UPDATE OR REPLACE wiki_suggestion_marks SET suggestion_key = ?3
         WHERE suggestion_key = ?2
           AND context_id IN (SELECT context_id FROM contexts WHERE scope_id = ?1)",
    )?;
    for id in merged_into(tx, from)? {
        rename.execute(params![story.as_bytes(), key_of(id), key_of(to)])?;
    }
    Ok(())
}

/// Hồ sơ và mọi ID đã gộp vào nó.
fn merged_into(conn: &Connection, profile: Uuid) -> Result<Vec<Uuid>, AppError> {
    Ok(conn
        .prepare(
            "WITH RECURSIVE gone(id) AS (
                SELECT ?1 UNION
                SELECT r.from_profile_id FROM wiki_redirects r JOIN gone ON r.to_profile_id = gone.id
             ) SELECT id FROM gone",
        )?
        .query_map([profile.as_bytes()], |row| row.get(0).map(Uuid::from_bytes))?
        .collect::<Result<_, _>>()?)
}

/// Tính lại việc Cần xử lý từ mọi dấu «để sau» của mạch chính, trong giao dịch đã đổi dấu hay hồ sơ.
/// `asked` là các cặp (hồ sơ, Chương) tác giả vừa bấm «Để sau»: việc họ từng bỏ qua thì mở lại.
pub(in crate::modules::m02_wiki) fn sync_reviews(
    tx: &Transaction<'_>,
    asked: &BTreeSet<(Uuid, Uuid)>,
    now: UtcMs,
) -> Result<(), AppError> {
    let rows = tx
        .prepare_cached(
            "SELECT m.suggestion_key, d.chapter_id, m.context_id, c.scope_id
             FROM wiki_suggestion_marks m
             JOIN chapter_docs d ON d.context_id = m.context_id AND d.doc_id = m.doc_id
                 AND d.role_code = 'main'
             JOIN contexts c ON c.context_id = m.context_id AND c.context_kind = 'main'
             WHERE m.mark = 'later'",
        )?
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                Uuid::from_bytes(row.get(1)?),
                ContextId::from_bytes(row.get(2)?),
                Uuid::from_bytes(row.get(3)?),
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    let mut wanted = BTreeMap::<(Uuid, Uuid), WikiCandidateReview>::new();
    for (key, chapter_id, context_id, scope_id) in rows {
        let Some(stored) = stored_profile(&key) else {
            continue;
        };
        let profile_id = resolve_profile_in(tx, stored)?;
        let active = tx
            .prepare_cached(
                "SELECT 1 FROM objects
                 WHERE object_id = ?1 AND lifecycle = 'active' AND presence = 'present'",
            )?
            .exists([profile_id.as_bytes()])?;
        if active {
            wanted
                .entry((profile_id, chapter_id))
                .or_insert_with(|| WikiCandidateReview {
                    scope_id,
                    context_id,
                    chapter_id,
                    profile_id,
                    marked: Vec::new(),
                    asked: asked.contains(&(profile_id, chapter_id)),
                })
                .marked
                .push(stored);
        }
    }
    sync_wiki_candidates(tx, wanted.values(), now)
}

/// Mốc bản văn tác giả đã duyệt và giờ duyệt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReviewedAt {
    pub revision_id: Uuid,
    pub reviewed_at: UtcMs,
}

/// Chương chứa Doc và vai của Doc. Trống khi Doc không thuộc Chương nào.
pub(super) fn chapter_of(
    conn: &Connection,
    target: DocTarget,
) -> Result<Option<(Uuid, bool)>, AppError> {
    Ok(conn
        .prepare_cached(
            "SELECT chapter_id, role_code = 'main' FROM chapter_docs
             WHERE context_id = ?1 AND doc_id = ?2",
        )?
        .query_row(
            params![target.context_id.to_bytes(), target.doc_id.to_bytes()],
            |row| Ok((Uuid::from_bytes(row.get(0)?), row.get(1)?)),
        )
        .optional()?)
}

pub(super) fn read_reviewed(
    conn: &Connection,
    target: DocTarget,
    chapter: Uuid,
) -> Result<Option<ReviewedAt>, AppError> {
    Ok(conn
        .prepare_cached(
            "SELECT reviewed_revision_id, reviewed_utc_ms FROM wiki_chapter_reviews
             WHERE context_id = ?1 AND chapter_id = ?2 AND doc_id = ?3",
        )?
        .query_row(
            params![
                target.context_id.to_bytes(),
                chapter.as_bytes(),
                target.doc_id.to_bytes()
            ],
            |row| {
                Ok(ReviewedAt {
                    revision_id: Uuid::from_bytes(row.get(0)?),
                    reviewed_at: row.get(1)?,
                })
            },
        )
        .optional()?)
}

/// Đặt lượt duyệt của Chương, `None` thì đưa về chưa duyệt.
pub(super) fn write_reviewed(
    tx: &Transaction<'_>,
    target: DocTarget,
    chapter: Uuid,
    reviewed: Option<ReviewedAt>,
) -> Result<(), AppError> {
    let context = target.context_id.to_bytes();
    let doc = target.doc_id.to_bytes();
    if let Some(reviewed) = reviewed {
        tx.prepare_cached(
            "INSERT INTO wiki_chapter_reviews
                (context_id, chapter_id, doc_id, reviewed_revision_id, reviewed_utc_ms)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT DO UPDATE SET reviewed_revision_id = excluded.reviewed_revision_id,
                reviewed_utc_ms = excluded.reviewed_utc_ms",
        )?
        .execute(params![
            context,
            chapter.as_bytes(),
            doc,
            reviewed.revision_id.as_bytes(),
            reviewed.reviewed_at
        ])?;
    } else {
        tx.execute(
            "DELETE FROM wiki_chapter_reviews
             WHERE context_id = ?1 AND chapter_id = ?2 AND doc_id = ?3",
            params![context, chapter.as_bytes(), doc],
        )?;
    }
    Ok(())
}
