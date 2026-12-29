//! Duyệt thẻ M1. Lượt thuộc máy, thay đổi ý và vị trí cùng giao dịch Workspace.
use super::*;
use crate::foundation::n1_vault::{
    archive::ArchiveOperation,
    storage::{DbFile, Vault},
};
use std::{collections::HashSet, num::NonZeroU32};

mod view;
pub use view::{ReviewStep, ReviewView, card_position, view_review};

/// Bộ lọc đầu lượt, mặc định chỉ lấy ý Mới.
#[derive(Default, Clone, Copy)]
pub struct ReviewFilter<'a> {
    pub lifecycle_code: Option<&'a str>,
    pub tag_id: Option<Uuid>,
    pub text: Option<&'a str>,
}

/// Vị trí tính từ 0. Bằng tổng số thẻ vẫn còn quyền hoàn tác.
#[derive(Debug)]
pub struct ReviewSession {
    pub id: Uuid,
    pub scope_id: Uuid,
    pub position: i64,
    pub total: i64,
    pub lifecycle_code: String,
    pub tag_id: Option<Uuid>,
    pub text: Option<String>,
    last_op: Uuid,
}

fn session(
    c: &Connection,
    scope: Option<Uuid>,
    id: Option<Uuid>,
) -> Result<Option<ReviewSession>, AppError> {
    Ok(c.query_row(
        "SELECT session_id, scope_id, position, total, lifecycle_code, tag_id, search_text,
            last_op_id  FROM local_idea_review_sessions WHERE scope_id=?1 OR session_id=?2",
        params![scope.map(Uuid::into_bytes), id.map(Uuid::into_bytes)],
        |r| {
            Ok(ReviewSession {
                id: Uuid::from_bytes(r.get(0)?),
                scope_id: Uuid::from_bytes(r.get(1)?),
                position: r.get(2)?,
                total: r.get(3)?,
                lifecycle_code: r.get(4)?,
                tag_id: r.get::<_, Option<[u8; 16]>>(5)?.map(Uuid::from_bytes),
                text: r.get(6)?,
                last_op: Uuid::from_bytes(r.get(7)?),
            })
        },
    )
    .optional()?)
}

fn load(c: &Connection, id: Uuid) -> Result<ReviewSession, AppError> {
    session(c, None, Some(id))?.ok_or_else(|| AppError::new("notfound.object"))
}

/// Lượt mở duy nhất của phạm vi, kể cả khi tắt duyệt. Truyền lỗi đọc kho.
pub fn open_review(vault: &Vault, scope: Uuid) -> Result<Option<ReviewSession>, AppError> {
    vault.read(DbFile::Workspace, |c| session(c, Some(scope), None))
}

/// Chỉ Ready(None) của next_card mới là hết thẻ. Khi N5 đang cập nhật,
/// gọi lại cùng thao tác sau khi chỉ mục bắt kịp, không đổi op_id.
#[derive(Debug, PartialEq, Eq)]
#[must_use]
pub enum ReviewOutcome<T> {
    Ready(T),
    IndexPending,
}

use ReviewOutcome::{IndexPending, Ready};

enum SearchEvidence {
    Unfiltered,
    Pending,
    Indexed { head: i64, ids: HashSet<Uuid> },
}

// Cùng mốc với N5 (index::event_head). Dọn sự kiện cũ không làm lùi sqlite_sequence.
// N5 có thể báo ngừng cập nhật khi tạm dừng, nên kiểm cả con trỏ đã công bố.
fn indexed_head(c: &Connection) -> Result<Option<i64>, AppError> {
    Ok(c.query_row(
        "SELECT last_seq FROM event_consumers
         WHERE consumer_key='search' AND state='running'
           AND last_seq=coalesce((SELECT seq FROM sqlite_sequence WHERE name='core_events'),0)",
        [],
        |row| row.get(0),
    )
    .optional()?)
}

impl SearchEvidence {
    // Kiểm trong cùng giao dịch với phần dùng kết quả, kể cả khi N5 đã bắt kịp lần sửa xen giữa.
    fn verify(self, c: &Connection) -> Result<ReviewOutcome<Option<HashSet<Uuid>>>, AppError> {
        Ok(match self {
            Self::Unfiltered => Ready(None),
            Self::Indexed { head, ids } if indexed_head(c)? == Some(head) => Ready(Some(ids)),
            _ => IndexPending,
        })
    }
}

// Tìm ngoài giao dịch ghi. Đọc mốc trước khi tìm để không gắn kết quả cũ vào mốc mới.
fn matches(vault: &Vault, scope_id: Uuid, text: Option<&str>) -> Result<SearchEvidence, AppError> {
    let Some(text) = text else {
        return Ok(SearchEvidence::Unfiltered);
    };
    let Some(head) = vault.read(DbFile::Workspace, indexed_head)? else {
        return Ok(SearchEvidence::Pending);
    };
    if crate::foundation::n5_search::search_status(vault)?.updating {
        return Ok(SearchEvidence::Pending);
    }
    let page = ListIdeas {
        scope_id,
        tag_id: None,
        archived: false,
        cursor: None,
        limit: NonZeroU32::MAX,
    };
    let found = search_ideas(vault, page, text)?;
    #[cfg(test)]
    super::tests::m26::after_search(vault);
    Ok(SearchEvidence::Indexed {
        head,
        ids: found.into_iter().map(|i| i.id).collect(),
    })
}

/// Chụp theo thứ tự danh sách, thay lượt trước của phạm vi. Mã lạ trả
/// input.invalid, tắt duyệt trả module.off. ID lượt là ID thao tác.
pub fn begin_review(
    vault: &Vault,
    op: OpId,
    scope: Uuid,
    filter: ReviewFilter<'_>,
) -> Result<ReviewOutcome<Uuid>, AppError> {
    let code = filter.lifecycle_code.unwrap_or("new");
    validate_code("lifecycle_code", code, |c| &c.lifecycle_code)?;
    let text = filter.text.map(str::trim).filter(|t| !t.is_empty());
    vault.read(DbFile::Workspace, |c| {
        require_feature(c, scope, "idea.review")
    })?;
    let evidence = matches(vault, scope, text)?;
    vault.write(DbFile::Workspace, |tx| {
        require_feature(tx, scope, "idea.review")?;
        if session(tx, Some(scope), None)?.is_some_and(|s| s.id == op.0) {
            return Ok(Ready(op.0));
        }
        let Ready(hits) = evidence.verify(tx)? else {
            return Ok(IndexPending);
        };
        let tag = filter.tag_id.map(Uuid::into_bytes);
        let mut stmt = tx.prepare(
            "SELECT i.idea_id FROM ideas i JOIN objects o ON o.object_id=i.idea_id
             WHERE o.owner_scope_id=?1 AND o.presence='present' AND o.lifecycle='active'
               AND i.lifecycle_code=?2
               AND (?3 IS NULL OR EXISTS(SELECT 1 FROM idea_tag_links l
                                         WHERE l.idea_id=i.idea_id AND l.tag_id=?3))
             ORDER BY i.updated_utc_ms DESC, i.idea_id DESC",
        )?;
        let mut ids = Vec::new();
        for row in stmt.query_map(params![scope.as_bytes(), code, tag], |r| {
            r.get::<_, [u8; 16]>(0)
        })? {
            let id = row?;
            if hits
                .as_ref()
                .is_none_or(|set| set.contains(&Uuid::from_bytes(id)))
            {
                ids.push(id)
            }
        }
        tx.execute(
            "DELETE FROM local_idea_review_sessions WHERE scope_id=?1",
            [scope.as_bytes()],
        )?;
        tx.execute(
            "INSERT INTO local_idea_review_sessions(session_id, scope_id, lifecycle_code, tag_id,
                search_text, total, last_op_id) VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?1)",
            params![
                op.0.as_bytes(),
                scope.as_bytes(),
                code,
                tag,
                text,
                ids.len() as i64
            ],
        )?;
        let mut insert = tx.prepare(
            "INSERT INTO local_idea_review_cards(session_id, position, idea_id) VALUES(?1, ?2, ?3)",
        )?;
        for (pos, id) in ids.iter().enumerate() {
            insert.execute(params![op.0.as_bytes(), pos as i64, id])?;
        }
        Ok(Ready(op.0))
    })
}

/// Đóng theo ID để gửi lại không đóng nhầm lượt thay thế. Truyền lỗi ghi kho.
pub fn close_review(vault: &Vault, _op: OpId, id: Uuid) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        tx.execute(
            "DELETE FROM local_idea_review_sessions WHERE session_id=?1",
            [id.as_bytes()],
        )?;
        Ok(())
    })
}

fn current(
    c: &Connection,
    s: &ReviewSession,
    hits: Option<&HashSet<Uuid>>,
) -> Result<Option<(i64, Uuid)>, AppError> {
    let mut stmt = c.prepare(
        "SELECT q.position, q.idea_id FROM local_idea_review_cards q
         JOIN ideas i ON i.idea_id=q.idea_id JOIN objects o ON o.object_id=i.idea_id
         WHERE q.session_id=?1 AND q.position>=?2 AND o.owner_scope_id=?3
           AND o.lifecycle='active' AND o.presence='present' AND i.lifecycle_code=?4
           AND (?5 IS NULL OR EXISTS(SELECT 1 FROM idea_tag_links l
                                     WHERE l.idea_id=i.idea_id AND l.tag_id=?5))
         ORDER BY q.position",
    )?;
    let mut rows = stmt.query(params![
        s.id.as_bytes(),
        s.position,
        s.scope_id.as_bytes(),
        s.lifecycle_code,
        s.tag_id.map(Uuid::into_bytes)
    ])?;
    while let Some(row) = rows.next()? {
        let id = Uuid::from_bytes(row.get(1)?);
        if hits.is_none_or(|set| set.contains(&id)) {
            return Ok(Some((row.get(0)?, id)));
        }
    }
    Ok(None)
}

fn move_to(tx: &Transaction<'_>, id: Uuid, op: OpId, pos: i64) -> Result<(), AppError> {
    tx.execute(
        "UPDATE local_idea_review_sessions SET position=?2, last_op_id=?3 WHERE session_id=?1",
        params![id.as_bytes(), pos, op.0.as_bytes()],
    )?;
    Ok(())
}

fn search_filter(vault: &Vault, id: Uuid) -> Result<SearchEvidence, AppError> {
    let s = vault.read(DbFile::Workspace, |c| load(c, id))?;
    matches(vault, s.scope_id, s.text.as_deref())
}

/// Đọc lại thẻ, bỏ qua các ý đã mất hoặc ra khỏi bộ lọc. Lượt đã đóng trả notfound.object.
pub fn next_card(
    vault: &Vault,
    op: OpId,
    id: Uuid,
) -> Result<ReviewOutcome<Option<Idea>>, AppError> {
    let evidence = search_filter(vault, id)?;
    vault.write(DbFile::Workspace, |tx| {
        let s = load(tx, id)?;
        let card = match evidence.verify(tx)? {
            Ready(hits) => current(tx, &s, hits.as_ref())?,
            // Workspace vẫn quyết định được nếu không còn ứng viên nào cần xét chữ.
            IndexPending if current(tx, &s, None)?.is_none() => None,
            IndexPending => return Ok(IndexPending),
        };
        let pos = card.map_or(s.total, |p| p.0);
        if pos != s.position {
            move_to(tx, id, op, pos)?
        }
        card.map(|(_, idea)| ideas::read_record(tx, idea))
            .transpose()
            .map(Ready)
    })
}

// Mốc mili giây không phân biệt hai lần sửa liên tiếp hoặc hai lượt lưu trữ.
fn snapshot(tx: &Transaction<'_>, id: Uuid) -> Result<Option<serde_json::Value>, AppError> {
    let sql = "SELECT i.lifecycle_code, o.lifecycle='archived', i.updated_utc_ms,
                      o.archive_op_id, o.updated_utc_ms, i.title, h.working_revision_id
               FROM ideas i JOIN objects o ON o.object_id=i.idea_id
               LEFT JOIN contexts c ON c.scope_id=o.owner_scope_id
                                    AND c.context_kind IN ('library','main')
               LEFT JOIN doc_heads h ON h.context_id=c.context_id AND h.doc_id=i.body_doc_id
               WHERE i.idea_id=?1 AND o.presence='present' AND o.lifecycle<>'purged_stub'";
    Ok(tx
        .query_row(sql, [id.as_bytes()], |r| {
            Ok(json!({
                "idea_id": id,
                "lifecycle_code": r.get::<_, String>(0)?,
                "archived": r.get::<_, bool>(1)?,
                "updated_utc_ms": r.get::<_, i64>(2)?,
                "archive_op_id": r.get::<_, Option<[u8; 16]>>(3)?.map(Uuid::from_bytes),
                "object_updated_utc_ms": r.get::<_, i64>(4)?,
                "title": r.get::<_, String>(5)?,
                "body_revision_id": r.get::<_, Option<[u8; 16]>>(6)?.map(Uuid::from_bytes)
            }))
        })
        .optional()?)
}

/// Chấm đúng thẻ đang hiện, ghi bước cùng giao dịch. Sai hành động trả input.invalid,
/// thẻ cũ trả conflict.state, tính năng tắt trả module.off. Gửi lại không chấm thẻ kế.
pub fn rate_card(
    vault: &Vault,
    op: OpId,
    id: Uuid,
    idea: Uuid,
    action: &str,
    now: UtcMs,
) -> Result<ReviewOutcome<()>, AppError> {
    validate_code("review_action", action, |c| &c.review_action)?;
    let evidence = search_filter(vault, id)?;
    vault.write(DbFile::Workspace, |tx| {
        let s = load(tx, id)?;
        if s.last_op == op.0 {
            return Ok(Ready(()));
        }
        require_feature(tx, s.scope_id, "idea.review")?;
        let Ready(hits) = evidence.verify(tx)? else { return Ok(IndexPending) };
        if current(tx, &s, hits.as_ref())? != Some((s.position, idea)) {
            return Err(AppError::new("conflict.state"));
        }
        match action {
            "keep" | "later" => lifecycle::set_tx(tx, op, idea, action, now)?,
            "archive" => lifecycle::archive_tx(
                tx,
                &ArchiveOperation {
                    op_id: op,
                    root_object_id: idea,
                    reason: None,
                    now,
                },
            )?,
            "skip" => {}
            _ => return Err(invalid("review_action", "invalid")),
        }
        let state = snapshot(tx, idea)?.ok_or_else(|| AppError::new("notfound.object"))?;
        tx.execute(
            "INSERT INTO local_idea_review_steps(session_id, position, idea_id, action, previous_code,
                post_state) VALUES(?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                id.as_bytes(),
                s.position,
                idea.as_bytes(),
                action,
                s.lifecycle_code,
                state.to_string()
            ],
        )?;
        move_to(tx, id, op, s.position + 1).map(Ready)
    })
}

/// Lùi một bước, kể cả sau khi tắt duyệt. conflict.state kèm trạng thái hiện tại
/// nếu có sửa ngoài lượt. Ý mất trả notfound.object, ép chỉ lùi vị trí.
pub fn undo_review(
    vault: &Vault,
    op: OpId,
    id: Uuid,
    force: bool,
    now: UtcMs,
) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let s = load(tx, id)?;
        if s.last_op == op.0 {
            return Ok(());
        }
        let (pos, idea, action, previous, after) = tx
            .query_row("SELECT position, idea_id, action, previous_code, post_state FROM local_idea_review_steps
                WHERE session_id=?1 ORDER BY position DESC LIMIT 1", [id.as_bytes()], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    Uuid::from_bytes(r.get(1)?),
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                ))
            })
            .optional()?
            .ok_or_else(|| AppError::new("conflict.state"))?;
        match snapshot(tx, idea)? {
            None if !force => return Err(AppError::new("notfound.object")),
            Some(state) if action != "skip" => {
                let saved: serde_json::Value = serde_json::from_str(&after)
                    .map_err(|_| AppError::new("db.integrity"))?;
                if !force && state != saved {
                    return Err(AppError::new("conflict.state").with_detail(state.to_string()));
                }
                if state["archived"] == true {
                    lifecycle::restore_tx(
                        tx,
                        &ArchiveOperation {
                            op_id: op,
                            root_object_id: idea,
                            reason: None,
                            now,
                        },
                    )?;
                }
                if action != "archive" {
                    lifecycle::set_tx(tx, op, idea, &previous, now)?
                }
            }
            _ => {}
        }
        tx.execute("DELETE FROM local_idea_review_steps WHERE session_id=?1 AND position=?2", params![id.as_bytes(), pos])?;
        move_to(tx, id, op, pos)
    })
}
