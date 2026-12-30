//! M3 · Quan hệ trùng lúc của loại chỉ nhắc khi quá số tối đa (vợ chồng, sư phụ).
use super::*;
use crate::contracts::{
    rel::v1::{LimitPolicy, limit_policy},
    timeline::v1::TimelineProvider,
};
use crate::modules::m03_rel::ranks::Positions;

/// Hai khoảng chắc chắn không chồng nhau. Biên chưa rõ, đã mất chỗ, hoặc ở cảnh khi Timeline tắt
/// thì chưa loại trừ được, nên không tính là rời nhau.
fn apart(a: &Span, b: &Span, positions: &Positions) -> bool {
    let (Some(a), Some(b)) = (a.between(), b.between()) else {
        // «Trước truyện» không cùng lúc với khoảng nào.
        return true;
    };
    let before = |end: &Bound, start: &Bound| match (end, start) {
        // Phút cuối nửa mở, như lúc kiểm số tối đa.
        (Bound::World(end), Bound::World(start)) => end <= start,
        // Chương, cảnh cuối tính trọn.
        _ => positions
            .units(end)
            .zip(positions.units(start))
            .is_some_and(|((_, last), (first, _))| last < first),
    };
    // Dời Chương có thể làm biên cuối đứng trước biên đầu: khoảng đó không phủ đơn vị nào.
    before(a.1, b.0) || before(b.1, a.0) || before(a.1, a.0) || before(b.1, b.0)
}

fn overlap(a: &[Span], b: &[Span], positions: &Positions) -> bool {
    // Không khai khoảng là suốt Truyện.
    let whole = [Span {
        id: Uuid::nil(),
        period: Period::Between {
            start: Bound::Unknown,
            end: Bound::Ongoing,
        },
        note: None,
    }];
    let or_whole = |spans: &'_ [Span]| {
        if spans.is_empty() {
            whole.to_vec()
        } else {
            spans.to_vec()
        }
    };
    let b = or_whole(b);
    or_whole(a)
        .iter()
        .any(|x| b.iter().any(|y| !apart(x, y, positions)))
}

/// Quan hệ cùng loại đang trùng lúc với quan hệ này ở đầu mà loại giới hạn, để màn nhắc sau khi
/// ghi. Trống khi loại vẫn chặn hoặc không có số tối đa, khi chưa quá số, và khi quan hệ đang
/// Lưu trữ. Quan hệ có một đầu Lưu trữ không hiện ở hồ sơ nên không được nhắc.
/// Thiếu quan hệ trả notfound.object, ngữ cảnh không thuộc Truyện trả input.invalid.
pub fn overlapping_relations(
    v: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    timeline: &impl for<'a> TimelineProvider<Transaction<'a>>,
    context: Uuid,
    relation: Uuid,
) -> Result<Vec<Uuid>, AppError> {
    v.read_transaction(DbFile::Workspace, |tx| {
        let scope = story_scope(tx, context)?.ok_or_else(|| invalid("context_id"))?;
        let r = load(tx, context, relation)?;
        let (code, max, side, directed): (Option<String>, Option<i64>, Option<String>, bool) = tx
            .query_row(
            "SELECT builtin_code,max_count,max_side,directed FROM rel_types WHERE type_id=?1",
            [r.type_id.as_bytes()],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )?;
        let Some(max) = max.filter(|_| limit_policy(code.as_deref()) == LimitPolicy::Remind) else {
            return Ok(vec![]);
        };
        let peers = tx
            .prepare(
                "SELECT r.relation_id,r.source_id,r.target_id FROM rel_relations r
                 JOIN objects o ON o.object_id=r.relation_id
                 JOIN objects a ON a.object_id=r.source_id JOIN objects b ON b.object_id=r.target_id
                 WHERE r.context_id=?1 AND r.type_id=?2 AND o.lifecycle='active'
                 AND o.presence='present' AND a.lifecycle='active' AND b.lifecycle='active'
                 ORDER BY r.created_utc_ms,r.relation_id",
            )?
            .query_map(params![context.as_bytes(), r.type_id.as_bytes()], |row| {
                Ok((uuid(row, 0)?, uuid(row, 1)?, uuid(row, 2)?))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        if !peers.iter().any(|(id, ..)| *id == relation) {
            return Ok(vec![]);
        }
        let positions = Ranks::new(tx, wiki, timeline).positions(context, scope)?;
        let mut found = std::collections::HashSet::new();
        for (end, name) in [(r.source, "source"), (r.target, "target")] {
            if directed && side.as_deref() != Some(name) {
                continue;
            }
            let mut here = vec![];
            for &(id, source, target) in &peers {
                let shares = match (directed, name) {
                    (false, _) => source == end || target == end,
                    (true, "source") => source == end,
                    (true, _) => target == end,
                };
                if shares
                    && id != relation
                    && overlap(&r.spans, &data::load_spans(tx, context, id)?, &positions)
                {
                    here.push(id);
                }
            }
            if here.len() as i64 >= max {
                found.extend(here);
            }
        }
        Ok(peers
            .into_iter()
            .map(|(id, ..)| id)
            .filter(|id| found.contains(id))
            .collect())
    })
}
