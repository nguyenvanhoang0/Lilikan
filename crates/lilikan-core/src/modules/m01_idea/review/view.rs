//! Đọc lượt duyệt đang dở cho màn, không ghi vị trí. Kho chỉ đọc vẫn dùng được.
use super::*;

/// Bước hoàn tác được gần nhất.
#[derive(Debug)]
pub struct ReviewStep {
    pub idea_id: Uuid,
    /// Tiêu đề lưu trong kho, trống khi ý đã mất.
    pub title: Option<String>,
    pub action: String,
    /// Vòng đời của ý sau khi hoàn tác. Trống khi hoàn tác không đổi ý nào.
    pub returns_to: Option<String>,
}

/// Lượt đang dở trong một ảnh chụp.
pub struct ReviewView {
    /// `position` là vị trí của `card`. Hết thẻ thì bằng tổng, chỉ mục chưa kịp thì là vị trí đang lưu.
    pub session: ReviewSession,
    pub rated_count: i64,
    pub card: ReviewOutcome<Option<Idea>>,
    pub last_step: Option<ReviewStep>,
}

/// Lượt đang dở của phạm vi, kể cả khi tắt duyệt. Truyền lỗi đọc kho.
pub fn view_review(vault: &Vault, scope: Uuid) -> Result<Option<ReviewView>, AppError> {
    let Some(searched) = open_review(vault, scope)? else {
        return Ok(None);
    };
    let evidence = matches(vault, scope, searched.text.as_deref())?;
    vault.read(DbFile::Workspace, |c| {
        let Some(mut s) = session(c, Some(scope), None)? else {
            return Ok(None);
        };
        // Lượt vừa bị thay thì kết quả tìm thuộc bộ lọc của lượt cũ.
        let evidence = if s.id == searched.id {
            evidence
        } else {
            SearchEvidence::Pending
        };
        let card = match resolve(c, &s, evidence)? {
            Ready(card) => {
                s.position = card.map_or(s.total, |(pos, _)| pos);
                Ready(card.map(|(_, id)| ideas::read_record(c, id)).transpose()?)
            }
            IndexPending => IndexPending,
        };
        let rated_count = c.query_row(
            "SELECT count(*) FROM local_idea_review_steps WHERE session_id=?1",
            [s.id.as_bytes()],
            |r| r.get(0),
        )?;
        let last_step = last_step(c, s.id)?;
        Ok(Some(ReviewView {
            session: s,
            rated_count,
            card,
            last_step,
        }))
    })
}

/// Vị trí và tổng số thẻ đi kèm kết quả của `next_card`. Vị trí của thẻ lấy từ danh sách đã chốt,
/// nên không lệch khi lượt vừa đổi. Lượt đã đóng trả notfound.object.
pub fn card_position(
    vault: &Vault,
    id: Uuid,
    card: &ReviewOutcome<Option<Idea>>,
) -> Result<(i64, i64), AppError> {
    vault.read(DbFile::Workspace, |c| {
        let s = load(c, id)?;
        let position = match card {
            Ready(Some(idea)) => c.query_row(
                "SELECT position FROM local_idea_review_cards WHERE session_id=?1 AND idea_id=?2",
                params![id.as_bytes(), idea.id.as_bytes()],
                |r| r.get(0),
            )?,
            Ready(None) => s.total,
            IndexPending => s.position,
        };
        Ok((position, s.total))
    })
}

// Cùng cách chọn thẻ với next_card, nhưng không ghi vị trí.
fn resolve(
    c: &Connection,
    s: &ReviewSession,
    evidence: SearchEvidence,
) -> Result<ReviewOutcome<Option<(i64, Uuid)>>, AppError> {
    Ok(match evidence.verify(c)? {
        Ready(hits) => Ready(current(c, s, hits.as_ref())?),
        // Workspace vẫn quyết định được nếu không còn ứng viên nào cần xét chữ.
        IndexPending if current(c, s, None)?.is_none() => Ready(None),
        IndexPending => IndexPending,
    })
}

// Cùng luật với undo_review: Bỏ qua không đổi ý, Lưu trữ chỉ khôi phục, còn lại về mã trước khi chấm.
fn last_step(c: &Connection, id: Uuid) -> Result<Option<ReviewStep>, AppError> {
    let step = c
        .query_row(
            "SELECT idea_id, action, previous_code FROM local_idea_review_steps
             WHERE session_id=?1 ORDER BY position DESC LIMIT 1",
            [id.as_bytes()],
            |r| {
                Ok((
                    Uuid::from_bytes(r.get(0)?),
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                ))
            },
        )
        .optional()?;
    let Some((idea_id, action, previous)) = step else {
        return Ok(None);
    };
    let idea = c
        .query_row(
            "SELECT i.title, i.lifecycle_code FROM ideas i JOIN objects o ON o.object_id=i.idea_id
             WHERE i.idea_id=?1 AND o.presence='present' AND o.lifecycle<>'purged_stub'",
            [idea_id.as_bytes()],
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)),
        )
        .optional()?;
    let (title, current_code) = idea.unzip();
    let returns_to = match action.as_str() {
        "skip" => None,
        "archive" => current_code,
        _ => current_code.map(|_| previous),
    };
    Ok(Some(ReviewStep {
        idea_id,
        title,
        action,
        returns_to,
    }))
}
