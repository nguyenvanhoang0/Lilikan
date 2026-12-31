//! M3 · Đọc theo lô cho màn Quan hệ: số câu SQL không tăng theo số quan hệ.
use super::data::{load_spans_by, read_span, uuid};
use super::*;
use crate::contracts::profile_merge::ProfileMergeLog;
use rusqlite::{Connection, Row, params_from_iter};
use std::collections::{HashMap, HashSet};

/// Số ID trong một câu SQL, bằng lô của `profile_get`.
pub(in crate::modules::m03_rel) const BATCH: usize = 500;

/// `?1,?2,…` cho một lô ID, bắt đầu từ `first`.
fn marks(first: usize, len: usize) -> String {
    let marks: Vec<_> = (first..first + len).map(|n| format!("?{n}")).collect();
    marks.join(",")
}

fn blobs<'a>(first: Option<&'a Uuid>, ids: &'a [Uuid]) -> Vec<&'a [u8]> {
    let all = first.into_iter().chain(ids);
    all.map(|id| id.as_bytes().as_slice()).collect()
}

fn plain(row: &Row, context: Uuid) -> rusqlite::Result<Relation> {
    Ok(Relation {
        id: uuid(row, 0)?,
        context,
        type_id: uuid(row, 1)?,
        source: uuid(row, 2)?,
        target: uuid(row, 3)?,
        variant: row.get(4)?,
        note: row.get(5)?,
        important: row.get(6)?,
        spans: vec![],
    })
}

fn attach_spans(relations: &mut [Relation], mut spans: HashMap<Uuid, Vec<Span>>) {
    for r in relations {
        r.spans = spans.remove(&r.id).unwrap_or_default();
    }
}

/// Đọc nhiều quan hệ theo ID, kể cả đã gỡ, giữ thứ tự gửi vào. ID không có thì bỏ qua.
pub(in crate::modules::m03_rel) fn relations_by_ids(
    c: &Connection,
    context: Uuid,
    ids: &[Uuid],
) -> Result<Vec<Relation>, AppError> {
    let mut found = HashMap::new();
    for chunk in ids.chunks(BATCH) {
        let within = format!("relation_id IN ({})", marks(2, chunk.len()));
        let mut rows = c
            .prepare(&format!(
                "SELECT relation_id,type_id,source_id,target_id,variant,scope_note,important
                 FROM rel_relations WHERE context_id=?1 AND {within}"
            ))?
            .query_map(params_from_iter(blobs(Some(&context), chunk)), |r| {
                plain(r, context)
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let spans = load_spans_by(c, &within, params_from_iter(blobs(Some(&context), chunk)))?;
        attach_spans(&mut rows, spans);
        found.extend(rows.into_iter().map(|r| (r.id, r)));
    }
    Ok(ids.iter().filter_map(|id| found.remove(id)).collect())
}

/// Quan hệ đang hiện có một đầu thuộc `profiles` (tối đa một lô), theo giờ tạo rồi ID.
/// Cùng bộ lọc với `visible`.
pub(in crate::modules::m03_rel) fn relations_touching(
    c: &Connection,
    context: Uuid,
    profiles: &[Uuid],
) -> Result<Vec<Relation>, AppError> {
    let set = marks(2, profiles.len());
    let mut rows = c
        .prepare(&format!(
            "SELECT r.relation_id,r.type_id,r.source_id,r.target_id,r.variant,r.scope_note,
             r.important FROM rel_relations r JOIN objects o ON o.object_id=r.relation_id
             JOIN objects a ON a.object_id=r.source_id JOIN objects b ON b.object_id=r.target_id
             WHERE r.context_id=?1 AND (r.source_id IN ({set}) OR r.target_id IN ({set}))
             AND o.lifecycle='active' AND a.lifecycle='active' AND b.lifecycle='active'
             ORDER BY r.created_utc_ms,r.relation_id"
        ))?
        .query_map(params_from_iter(blobs(Some(&context), profiles)), |r| {
            plain(r, context)
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let within = format!(
        "relation_id IN (SELECT relation_id FROM rel_relations WHERE context_id=?1
         AND (source_id IN ({set}) OR target_id IN ({set})))"
    );
    let spans = load_spans_by(
        c,
        &within,
        params_from_iter(blobs(Some(&context), profiles)),
    )?;
    attach_spans(&mut rows, spans);
    Ok(rows)
}

/// ID trong `profiles` thuộc Truyện khác, để không hỏi công tắc Wiki của Truyện đó.
pub(in crate::modules::m03_rel) fn foreign_profiles(
    c: &Connection,
    scope: Uuid,
    profiles: &[Uuid],
) -> Result<HashSet<Uuid>, AppError> {
    Ok(c.prepare(&format!(
        "SELECT o.object_id FROM objects o JOIN stories s ON s.story_id=o.owner_scope_id
         WHERE s.story_id<>?1 AND o.object_id IN ({})",
        marks(2, profiles.len())
    ))?
    .query_map(params_from_iter(blobs(Some(&scope), profiles)), |r| {
        uuid(r, 0)
    })?
    .collect::<rusqlite::Result<_>>()?)
}

/// Hồ sơ không thuộc Truyện nào là hồ sơ Dùng chung.
pub(in crate::modules::m03_rel) fn is_shared_profile(
    c: &Connection,
    id: Uuid,
) -> Result<bool, AppError> {
    Ok(c.prepare(
        "SELECT 1 FROM objects WHERE object_id=?1 AND kind='wiki_profile'
         AND owner_scope_id IS NOT NULL
         AND owner_scope_id NOT IN (SELECT story_id FROM stories)",
    )?
    .exists([id.as_bytes()])?)
}

/// Truyện của ngữ cảnh, trả `input.invalid` tại `context_id` khi không thuộc Truyện nào.
pub(in crate::modules::m03_rel) fn scope_of(
    tx: &Transaction,
    context: Uuid,
) -> Result<Uuid, AppError> {
    story_scope(tx, context)?.ok_or_else(|| invalid("context_id"))
}

/// Một loại quan hệ với phần màn cần để dựng câu và hộp chọn.
pub(in crate::modules::m03_rel) struct TypeRow {
    pub id: Uuid,
    pub code: Option<String>,
    pub removed: bool,
    pub spec: CreateRelationType,
}

impl TypeRow {
    /// Quá số tối đa thì chỉ nhắc (vợ chồng, sư phụ).
    pub fn reminds(&self) -> bool {
        use crate::contracts::rel::v1::{LimitPolicy, limit_policy};
        limit_policy(self.code.as_deref()) == LimitPolicy::Remind
    }
}

const TYPE_COLUMNS: &str = "SELECT t.type_id,t.builtin_code,o.lifecycle<>'active',t.scope_id,
    t.family_no,t.name,t.from_types,t.to_types,t.half_edge,t.directed,t.inverse_name,t.max_count,
    t.max_side,t.variants,t.important,t.must_coexist,t.acyclic,t.transitive,t.min_age_gap
    FROM rel_types t JOIN objects o ON o.object_id=t.type_id";

fn type_row(r: &Row) -> rusqlite::Result<TypeRow> {
    let list = |i: usize| {
        r.get::<_, Option<String>>(i)?
            .map(|text| {
                serde_json::from_str::<Vec<String>>(&text).map_err(|e| {
                    let kind = rusqlite::types::Type::Text;
                    rusqlite::Error::FromSqlConversionFailure(i, kind, Box::new(e))
                })
            })
            .transpose()
    };
    Ok(TypeRow {
        id: uuid(r, 0)?,
        code: r.get(1)?,
        removed: r.get(2)?,
        spec: CreateRelationType {
            scope_id: uuid(r, 3)?,
            family_no: r.get(4)?,
            name: r.get(5)?,
            from_types: list(6)?.unwrap_or_default(),
            to_types: list(7)?.unwrap_or_default(),
            half_edge: r.get(8)?,
            directed: r.get(9)?,
            inverse_name: r.get(10)?,
            max_count: r.get(11)?,
            max_side: r.get(12)?,
            variants: list(13)?,
            important: r.get(14)?,
            must_coexist: r.get(15)?,
            acyclic: r.get(16)?,
            transitive: r.get(17)?,
            min_age_gap: r.get(18)?,
        },
    })
}

/// Loại của một Truyện theo họ rồi tên. Đọc được khi tắt tính năng; `removed` gồm cả loại đã bỏ.
pub(in crate::modules::m03_rel) fn types_of_scope(
    c: &Connection,
    scope: Uuid,
    removed: bool,
) -> Result<Vec<TypeRow>, AppError> {
    Ok(c.prepare(&format!(
        "{TYPE_COLUMNS} WHERE t.scope_id=?1 AND o.presence='present'
         AND (o.lifecycle='active' OR (?2 AND o.lifecycle='archived'))
         ORDER BY t.family_no,t.name,t.type_id"
    ))?
    .query_map(params![scope.as_bytes(), removed], type_row)?
    .collect::<rusqlite::Result<_>>()?)
}

/// Loại theo ID, kể cả loại đã bỏ.
pub(in crate::modules::m03_rel) fn types_by_ids(
    c: &Connection,
    ids: &[Uuid],
) -> Result<HashMap<Uuid, TypeRow>, AppError> {
    let mut found = HashMap::new();
    for chunk in ids.chunks(BATCH) {
        let sql = format!(
            "{TYPE_COLUMNS} WHERE t.type_id IN ({})",
            marks(1, chunk.len())
        );
        for row in c
            .prepare(&sql)?
            .query_map(params_from_iter(blobs(None, chunk)), type_row)?
        {
            let row = row?;
            found.insert(row.id, row);
        }
    }
    Ok(found)
}

/// Quan hệ là gốc của một lượt gỡ còn hiệu lực.
pub(in crate::modules::m03_rel) struct RemovedRelation {
    pub relation_id: Uuid,
    pub removed_at: UtcMs,
    pub attitudes: u32,
}

/// Quan hệ đã gỡ của hồ sơ hiện hành, mới gỡ đứng trước. Quan hệ đi theo loại đã bỏ không phải là
/// gốc nên không có ở đây; cạnh do gộp hồ sơ cất đi thì bỏ qua vì hoàn tác gộp mới trả lại.
pub(in crate::modules::m03_rel) fn removed_relations(
    tx: &Transaction,
    merges: &dyn ProfileMergeLog,
    scope: Uuid,
    context: Uuid,
    profile: Uuid,
) -> Result<Vec<RemovedRelation>, AppError> {
    let rows = tx
        .prepare(
            "SELECT r.relation_id,p.op_id,p.requested_utc_ms,(SELECT count(*)
             FROM archive_op_items i WHERE i.op_id=p.op_id AND i.item_role='child')
             FROM rel_relations r JOIN objects o ON o.object_id=r.relation_id
             JOIN archive_ops p ON p.root_object_id=r.relation_id
             WHERE r.context_id=?1 AND (r.source_id=?2 OR r.target_id=?2)
             AND o.lifecycle='archived' AND o.presence='present'
             AND p.op_kind='archive' AND p.done_utc_ms IS NOT NULL
             AND NOT EXISTS (SELECT 1 FROM archive_ops u WHERE u.undo_of_op_id=p.op_id)
             ORDER BY p.requested_utc_ms DESC,r.relation_id",
        )?
        .query_map(params![context.as_bytes(), profile.as_bytes()], |r| {
            let removed = RemovedRelation {
                relation_id: uuid(r, 0)?,
                removed_at: r.get(2)?,
                attitudes: r.get(3)?,
            };
            Ok((uuid(r, 1)?, removed))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    if rows.is_empty() {
        return Ok(vec![]);
    }
    let merges = merges.merge_ids(tx, scope)?;
    let by_merge = |op: Uuid, id| {
        let mut ids = merges.iter();
        ids.any(|merge| merge::archive_step(*merge, id).0 == op)
    };
    Ok(rows
        .into_iter()
        .filter(|(op, removed)| !by_merge(*op, removed.relation_id))
        .map(|(_, removed)| removed)
        .collect())
}

/// Các ngữ cảnh đang có quan hệ thuộc loại này.
pub(in crate::modules::m03_rel) fn contexts_of_type(
    c: &Connection,
    type_id: Uuid,
) -> Result<Vec<Uuid>, AppError> {
    Ok(
        c.prepare("SELECT DISTINCT context_id FROM rel_relations WHERE type_id=?1 ORDER BY 1")?
            .query_map([type_id.as_bytes()], |r| uuid(r, 0))?
            .collect::<rusqlite::Result<_>>()?,
    )
}

/// Gom khoảng theo quan hệ từ một câu đã xếp theo `rowid`.
pub(super) fn group_spans(
    rows: impl Iterator<Item = rusqlite::Result<(Uuid, Span)>>,
) -> Result<HashMap<Uuid, Vec<Span>>, AppError> {
    let mut spans = HashMap::<_, Vec<_>>::new();
    for row in rows {
        let (id, span) = row?;
        spans.entry(id).or_default().push(span);
    }
    Ok(spans)
}

/// Một hàng khoảng kèm ID quan hệ ở cột 0.
pub(super) fn keyed_span(row: &Row) -> rusqlite::Result<(Uuid, Span)> {
    Ok((uuid(row, 0)?, read_span(row)?))
}
