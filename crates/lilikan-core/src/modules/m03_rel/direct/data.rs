//! M3 · Ánh xạ hàng của quan hệ và các khoảng.

use super::*;
use rusqlite::{Connection, Row};

pub(super) fn uuid(row: &Row, i: usize) -> rusqlite::Result<Uuid> {
    row.get(i).map(Uuid::from_bytes)
}

fn bound(row: &Row, i: usize) -> rusqlite::Result<Bound> {
    Ok(match row.get::<_, String>(i)?.as_str() {
        "chapter" => Bound::Chapter(uuid(row, i + 1)?),
        "scene" => Bound::Scene(uuid(row, i + 2)?),
        "world" => Bound::World(row.get(i + 3)?),
        "ongoing" => Bound::Ongoing,
        "unknown" => Bound::Unknown,
        _ => return Err(rusqlite::Error::InvalidQuery),
    })
}

pub(super) fn read_span(row: &Row) -> rusqlite::Result<Span> {
    Ok(Span {
        id: uuid(row, 1)?,
        start: bound(row, 2)?,
        end: bound(row, 6)?,
        note: row.get(10)?,
    })
}

pub(super) fn load(c: &Connection, context: Uuid, id: Uuid) -> Result<Relation, AppError> {
    let key = [context.as_bytes(), id.as_bytes()];
    let mut r = c
        .query_row(
            "SELECT type_id, source_id, target_id, variant, scope_note, important FROM
            rel_relations WHERE context_id=?1 AND relation_id=?2",
            key,
            |row| {
                Ok(Relation {
                    id,
                    context,
                    type_id: uuid(row, 0)?,
                    source: uuid(row, 1)?,
                    target: uuid(row, 2)?,
                    variant: row.get(3)?,
                    note: row.get(4)?,
                    important: row.get(5)?,
                    spans: vec![],
                })
            },
        )
        .optional()?
        .ok_or_else(|| AppError::new("notfound.object"))?;
    r.spans = load_spans(c, context, id)?;
    Ok(r)
}

pub(super) fn load_spans(c: &Connection, context: Uuid, id: Uuid) -> Result<Vec<Span>, AppError> {
    let key = [context.as_bytes(), id.as_bytes()];
    Ok(c.prepare_cached(
        "SELECT relation_id, span_id, start_mode, start_chapter_id, start_scene_id,
            start_world_min, end_mode, end_chapter_id, end_scene_id, end_world_min, note
            FROM rel_spans WHERE context_id=?1 AND relation_id=?2 ORDER BY rowid",
    )?
    .query_map(key, read_span)?
    .collect::<rusqlite::Result<_>>()?)
}

/// Đọc một quan hệ kèm khoảng, trả notfound.object nếu thiếu trong ngữ cảnh.
pub fn get_relation(v: &Vault, context: Uuid, id: Uuid) -> Result<Relation, AppError> {
    v.read(DbFile::Workspace, |c| load(c, context, id))
}

/// Liệt kê hai chiều đang hiện của hồ sơ, dùng tên nghịch ở chiều vào.
pub fn list_relations(
    v: &Vault,
    context: Uuid,
    profile: Uuid,
) -> Result<Vec<(String, Relation)>, AppError> {
    v.read(DbFile::Workspace, |c| {
        visible(c, context, profile, |row| Ok((uuid(row, 0)?, row.get(1)?)))?
            .into_iter()
            .map(|item| {
                let (id, name) = item;
                Ok((name, load(c, context, id)?))
            })
            .collect()
    })
}

/// Một truy vấn cho danh sách trực tiếp và hợp đồng, cùng thứ tự và bộ lọc.
pub(super) fn visible<T>(
    c: &Connection,
    context: Uuid,
    profile: Uuid,
    read: impl FnMut(&Row) -> rusqlite::Result<T>,
) -> Result<Vec<T>, AppError> {
    let mut q = c.prepare(
            "SELECT relation_id, CASE WHEN target_id=?2 THEN coalesce(t.inverse_name,
            t.name) ELSE t.name END, r.source_id,r.target_id,t.directed,r.type_id,t.builtin_code,t.family_no,
            t.half_edge,coalesce(r.important,t.important),r.variant,r.scope_note FROM rel_relations r JOIN rel_types t
            USING(type_id)  JOIN objects o ON o.object_id=r.relation_id JOIN objects a
            ON a.object_id=r.source_id JOIN objects b ON b.object_id=r.target_id  WHERE
            context_id=?1 AND (source_id=?2 OR target_id=?2) AND o.lifecycle='active'
            AND a.lifecycle='active' AND b.lifecycle='active' ORDER BY r.created_utc_ms,
            relation_id",
        )?;
    Ok(
        q.query_map(params![context.as_bytes(), profile.as_bytes()], read)?
            .collect::<rusqlite::Result<_>>()?,
    )
}

type BoundColumns = (
    &'static str,
    Option<[u8; 16]>,
    Option<[u8; 16]>,
    Option<f64>,
);

fn columns(b: &Bound) -> BoundColumns {
    match b {
        Bound::Chapter(id) => ("chapter", Some(*id.as_bytes()), None, None),
        Bound::Scene(id) => ("scene", None, Some(*id.as_bytes()), None),
        Bound::World(t) => ("world", None, None, Some(*t)),
        Bound::Unknown => ("unknown", None, None, None),
        Bound::Ongoing => ("ongoing", None, None, None),
    }
}

pub(super) fn store(tx: &Transaction, r: &Relation) -> Result<(), AppError> {
    tx.execute(
        "DELETE FROM rel_spans WHERE context_id=?1 AND relation_id=?2",
        params![r.context.as_bytes(), r.id.as_bytes()],
    )?;
    for s in &r.spans {
        let (a, c, d, w) = columns(&s.start);
        let (b, e, f, u) = columns(&s.end);
        tx.execute(
            "INSERT INTO rel_spans(span_id, context_id, relation_id, start_mode,
            start_chapter_id, start_scene_id, start_world_min, end_mode, end_chapter_id,
            end_scene_id, end_world_min, note) VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8,
            ?9, ?10, ?11, ?12)",
            params![
                s.id.as_bytes(),
                r.context.as_bytes(),
                r.id.as_bytes(),
                a,
                c,
                d,
                w,
                b,
                e,
                f,
                u,
                s.note
            ],
        )?;
    }
    Ok(())
}
