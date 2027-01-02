//! Giữ mốc Đã đăng của N2 khớp với lần đăng mới nhất còn hiệu lực và đã gắn bản.
//!
//! Bất biến: mốc do M9 đặt luôn thay thẳng mốc không đích của tác giả, không thay một mốc khác của M9.
//! Nhờ vậy bỏ hết lần đăng thì `undo_progress` trả đúng mốc tác giả đã đặt trước khi ghi lần đăng.

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use uuid::Uuid;

use super::{
    PublicationScope, PublishedRevision,
    language::{in_language_sql, record_language_sql},
    summary::ordered_publications,
};
use crate::{
    common::{UtcMs, error::AppError, id::DocId},
    foundation::n2_library::{
        ConfirmProgress, confirm_progress, mark_language_sql, replaced_progress, undo_progress,
    },
};

/// Mốc Đã đăng hiện hành do M9 đặt. Đọc trước khi đổi lần đăng.
#[derive(Clone, Copy)]
pub(super) struct OwnedMark {
    progress_id: Uuid,
    revision_id: Uuid,
}

/// Lần đăng mới nhất đã gắn bản của Chương ở mọi đích, kèm bản đại diện: Doc chính đầu tiên, không có
/// Doc chính thì bản đầu tiên.
fn latest_bound(
    conn: &Connection,
    scope: PublicationScope<'_>,
) -> Result<Option<(Uuid, PublishedRevision)>, AppError> {
    let ordered = ordered_publications();
    Ok(conn
        .query_row(
            &format!(
                "WITH RECURSIVE {ordered}, latest AS (
                    SELECT publication_id FROM ordered_publications
                    WHERE record_kind IN ('publish', 'republish') AND unbound = 0
                    ORDER BY event_order LIMIT 1
                 )
                 SELECT r.publication_id, r.doc_id, r.revision_id
                 FROM latest JOIN pub_record_revisions r USING (publication_id)
                 LEFT JOIN chapter_docs cd ON cd.context_id = ?1 AND cd.chapter_id = ?4
                      AND cd.doc_id = r.doc_id AND cd.role_code = 'main'
                 ORDER BY cd.doc_id IS NULL, r.position LIMIT 1"
            ),
            params![
                scope.context_id.to_bytes(),
                scope.language_tag,
                rusqlite::types::Null,
                scope.chapter_id.to_bytes(),
            ],
            |row| {
                Ok((
                    Uuid::from_bytes(row.get(0)?),
                    PublishedRevision {
                        doc_id: DocId::from_bytes(row.get(1)?),
                        revision_id: Uuid::from_bytes(row.get(2)?),
                    },
                ))
            },
        )
        .optional()?)
}

fn current_mark(
    conn: &Connection,
    scope: PublicationScope<'_>,
) -> Result<Option<(OwnedMark, UtcMs)>, AppError> {
    Ok(conn
        .query_row(
            &format!(
                "SELECT progress_id, revision_id, confirmed_utc_ms FROM work_progress mark
                 WHERE context_id = ?1 AND {} AND chapter_id = ?3
                   AND stage_code = 'published' AND revoked_utc_ms IS NULL
                 ORDER BY confirmed_utc_ms DESC, progress_id DESC LIMIT 1",
                in_language_sql(&mark_language_sql("mark"))
            ),
            params![
                scope.context_id.to_bytes(),
                scope.language_tag,
                scope.chapter_id.to_bytes(),
            ],
            |row| {
                Ok((
                    OwnedMark {
                        progress_id: Uuid::from_bytes(row.get(0)?),
                        revision_id: Uuid::from_bytes(row.get(1)?),
                    },
                    row.get(2)?,
                ))
            },
        )
        .optional()?)
}

/// Mốc hiện hành là của M9 khi nó trỏ một bản của lần đăng mới nhất đã gắn bản. Lần đăng chưa gắn bản
/// không đặt mốc, nên mốc đang có lúc đó là của tác giả.
pub(super) fn owned_mark(
    conn: &Connection,
    scope: PublicationScope<'_>,
) -> Result<Option<OwnedMark>, AppError> {
    let Some((mark, _)) = current_mark(conn, scope)? else {
        return Ok(None);
    };
    let Some((publication_id, _)) = latest_bound(conn, scope)? else {
        return Ok(None);
    };
    let owned: bool = conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM pub_record_revisions
                        WHERE publication_id = ?1 AND revision_id = ?2)",
        params![publication_id.as_bytes(), mark.revision_id.as_bytes()],
        |row| row.get(0),
    )?;
    Ok(owned.then_some(mark))
}

/// Đặt mốc theo lần đăng vừa ghi hoặc vừa gắn bản, chỉ khi nó là lần mới nhất đã gắn bản.
/// Ghi lần cũ hơn không kéo mốc lùi.
pub(super) fn confirm_latest_bound(
    tx: &Transaction<'_>,
    scope: PublicationScope<'_>,
    owned: Option<OwnedMark>,
    publication_id: Uuid,
    now: UtcMs,
) -> Result<(), AppError> {
    match latest_bound(tx, scope)? {
        Some((latest, revision)) if latest == publication_id => {
            replace_mark(tx, scope, owned, Some(revision), now)
        }
        _ => Ok(()),
    }
}

/// Gỡ các mốc chồng từ trước P-G22 nằm dưới mốc hiện hành của M9. Gọi trước khi đổi bản của một lần
/// đăng: `chained_mark` nhận ra mốc cũ qua bản của lần đăng, đổi bản rồi thì không còn nhận ra được.
/// Không có mốc chồng thì giữ nguyên ID và giờ của mốc hiện hành.
pub(super) fn unstack_marks(
    tx: &Transaction<'_>,
    scope: PublicationScope<'_>,
    owned: Option<OwnedMark>,
    now: UtcMs,
) -> Result<Option<OwnedMark>, AppError> {
    let Some(mark) = owned else {
        return Ok(None);
    };
    let stacked = match replaced_progress(tx, mark.progress_id)? {
        Some(replaced) => is_from_record(tx, scope, replaced)?,
        None => false,
    };
    if !stacked {
        return Ok(Some(mark));
    }
    let latest = latest_bound(tx, scope)?.map(|(_, revision)| revision);
    replace_mark(tx, scope, Some(mark), latest, now)?;
    owned_mark(tx, scope)
}

/// Tính lại mốc sau khi sửa, bỏ hoặc trả lại lần đăng. Mốc vốn đã đúng thì giữ nguyên ID và giờ.
pub(super) fn refresh_mark(
    tx: &Transaction<'_>,
    scope: PublicationScope<'_>,
    owned: Option<OwnedMark>,
    now: UtcMs,
) -> Result<(), AppError> {
    let latest = latest_bound(tx, scope)?.map(|(_, revision)| revision);
    if owned.map(|mark| mark.revision_id) == latest.map(|revision| revision.revision_id) {
        return Ok(());
    }
    replace_mark(tx, scope, owned, latest, now)
}

fn replace_mark(
    tx: &Transaction<'_>,
    scope: PublicationScope<'_>,
    owned: Option<OwnedMark>,
    revision: Option<PublishedRevision>,
    now: UtcMs,
) -> Result<(), AppError> {
    // `undo_progress` nhận ra hàng bị thay qua giờ thu hồi bằng giờ xác nhận của mốc mới. Thu hồi mốc
    // cũ sớm hơn một mili-giây để chỉ mốc của tác giả mang giờ đó.
    let revoked = now.saturating_sub(1);
    let mut stale = owned.map(|mark| mark.progress_id);
    while let Some(progress_id) = stale {
        undo_progress(tx, progress_id, revoked)?;
        stale = chained_mark(tx, scope)?;
    }
    let Some(revision) = revision else {
        return Ok(());
    };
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
    Ok(())
}

/// Trước P-G22 mỗi lần đăng đặt mốc chồng lên mốc của lần trước. Mốc vừa được trả lại mang đúng bản
/// và đúng giờ ghi của một lần đăng thì là mốc của M9, phải gỡ tiếp.
fn chained_mark(conn: &Connection, scope: PublicationScope<'_>) -> Result<Option<Uuid>, AppError> {
    let Some((mark, _)) = current_mark(conn, scope)? else {
        return Ok(None);
    };
    Ok(is_from_record(conn, scope, mark.progress_id)?.then_some(mark.progress_id))
}

/// Mốc mang đúng bản và đúng giờ ghi của một lần đăng. Lần đăng cũ không có giờ ghi thì không khớp: kho
/// không phân biệt được với mốc tác giả tự đặt, thà để sót còn hơn gỡ nhầm (P-F71).
fn is_from_record(
    conn: &Connection,
    scope: PublicationScope<'_>,
    progress_id: Uuid,
) -> Result<bool, AppError> {
    Ok(conn.query_row(
        &format!(
            "SELECT EXISTS (SELECT 1 FROM work_progress m JOIN pub_records p
                              ON p.recorded_utc_ms = m.confirmed_utc_ms
                            JOIN pub_record_revisions r
                              ON r.publication_id = p.publication_id AND r.revision_id = m.revision_id
                            WHERE p.context_id = ?1 AND {} AND p.chapter_id = ?3
                              AND m.progress_id = ?4)",
            in_language_sql(&record_language_sql("p"))
        ),
        params![
            scope.context_id.to_bytes(),
            scope.language_tag,
            scope.chapter_id.to_bytes(),
            progress_id.as_bytes(),
        ],
        |row| row.get(0),
    )?)
}
