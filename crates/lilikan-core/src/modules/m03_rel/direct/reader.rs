//! M3 · Đọc rel.v1 trong giao dịch của bên gọi.
use super::data::{load_spans, uuid, visible};
use super::{Bound, Span, require_features};
use crate::{
    common::error::AppError,
    contracts::{
        rel::v1 as rel,
        wiki::v1::{ResolveRequest, WikiProvider},
    },
};
use rusqlite::{Transaction, params};
use std::collections::HashSet;
use uuid::Uuid;

/// Cổng đọc nhận bên cung cấp Wiki để lần theo ID đã gộp.
pub struct RelationReader<'a, W: ?Sized>(pub &'a W);

fn enabled(tx: &Transaction, scope: Uuid) -> Result<(), AppError> {
    require_features(tx, scope)
        .map(|_| ())
        .map_err(|mut error| {
            if error.code == "module.off" {
                let mut off = AppError::new("contract.provider_off");
                off.detail = error.detail.take();
                return off;
            }
            error
        })
}
fn context_scope(tx: &Transaction, context: Uuid) -> Result<Uuid, AppError> {
    let scope = super::story_scope(tx, context)?.ok_or_else(|| AppError::new("notfound.object"))?;
    enabled(tx, scope)?;
    Ok(scope)
}

impl From<Bound> for rel::Bound {
    fn from(bound: Bound) -> Self {
        use rel::BoundMode as Mode;
        let mut result = Self {
            mode: Mode::Unknown,
            chapter_id: None,
            scene_id: None,
            world_min: None,
        };
        result.mode = match bound {
            Bound::Chapter(id) => {
                result.chapter_id = Some(id);
                Mode::Chapter
            }
            Bound::Scene(id) => {
                result.scene_id = Some(id);
                Mode::Scene
            }
            Bound::World(min) => {
                result.world_min = Some(min);
                Mode::World
            }
            Bound::Unknown => Mode::Unknown,
            Bound::Ongoing => Mode::Ongoing,
        };
        result
    }
}
impl From<Span> for rel::Span {
    fn from(s: Span) -> Self {
        let (before_story, start, end) = s.period.into_parts();
        Self {
            id: s.id,
            start: start.into(),
            end: end.into(),
            note: s.note,
            before_story,
            end_reason: s.end_reason,
        }
    }
}
fn spans(tx: &Transaction, context: Uuid, id: Uuid) -> Result<Vec<rel::Span>, AppError> {
    Ok(load_spans(tx, context, id)?
        .into_iter()
        .map(Into::into)
        .collect())
}

impl<'tx, W: WikiProvider<Transaction<'tx>> + ?Sized> rel::RelationProvider<Transaction<'tx>>
    for RelationReader<'_, W>
{
    fn relations_of(
        &self,
        tx: &Transaction<'tx>,
        req: rel::RelationsOfRequest,
    ) -> Result<Vec<rel::RelationItem>, AppError> {
        let context = req.context_id.0;
        let scope = context_scope(tx, context)?;
        // Không hỏi công tắc Wiki của Truyện khác khi nhận nhầm ID.
        let foreign: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM objects o JOIN stories s ON s.story_id=o.owner_scope_id
             WHERE o.object_id=?1 AND s.story_id<>?2)",
            params![req.profile_id.as_bytes(), scope.as_bytes()],
            |row| row.get(0),
        )?;
        if foreign {
            return Ok(vec![]);
        }
        let profile = self.0.resolve(tx, ResolveRequest { id: req.profile_id })?;
        visible(tx, context, profile, |row| {
            let incoming = uuid(row, 3)? == profile;
            let directed: bool = row.get(4)?;
            Ok(rel::RelationItem {
                relation_id: uuid(row, 0)?,
                label: row.get(1)?,
                other_id: uuid(row, if incoming { 2 } else { 3 })?,
                direction: if !directed {
                    rel::Direction::Both
                } else if incoming {
                    rel::Direction::In
                } else {
                    rel::Direction::Out
                },
                type_id: uuid(row, 5)?,
                type_code: row.get(6)?,
                family_no: row.get(7)?,
                half_edge: row.get(8)?,
                important: row.get(9)?,
                variant: row.get(10)?,
                note: row.get(11)?,
                spans: vec![],
            })
        })?
        .into_iter()
        .map(|mut item| {
            item.spans = spans(tx, context, item.relation_id)?;
            Ok(item)
        })
        .collect()
    }
    fn relation_get(
        &self,
        tx: &Transaction<'tx>,
        req: rel::RelationGetRequest,
    ) -> Result<rel::RelationGetResult, AppError> {
        crate::contracts::validate_id_batch("ids", req.ids.len())?;
        let context = req.context_id.0;
        context_scope(tx, context)?;
        let mut stmt = tx.prepare(
            "SELECT r.type_id,t.builtin_code,r.source_id,r.target_id,
                    t.directed,r.variant,o.lifecycle
             FROM rel_relations r
             JOIN rel_types t USING(type_id) JOIN objects o ON o.object_id=r.relation_id
             WHERE r.context_id=?1 AND r.relation_id=?2 AND o.lifecycle<>'purged_stub'",
        )?;
        let mut result = rel::RelationGetResult {
            relations: vec![],
            missing: vec![],
        };
        let mut seen = HashSet::new();
        for id in req.ids.into_iter().filter(|id| seen.insert(*id)) {
            let mut rows = stmt.query(params![context.as_bytes(), id.as_bytes()])?;
            if let Some(r) = rows.next()? {
                result.relations.push(rel::RelationCard {
                    id,
                    type_id: uuid(r, 0)?,
                    type_code: r.get(1)?,
                    source_id: uuid(r, 2)?,
                    target_id: uuid(r, 3)?,
                    directed: r.get(4)?,
                    variant: r.get(5)?,
                    lifecycle: match r.get::<_, String>(6)?.as_str() {
                        "active" => rel::Lifecycle::Active,
                        "archived" => rel::Lifecycle::Archived,
                        _ => return Err(AppError::new("db.integrity")),
                    },
                    spans: spans(tx, context, id)?,
                });
            } else {
                result.missing.push(id)
            }
        }
        Ok(result)
    }
    fn types_list(
        &self,
        tx: &Transaction<'tx>,
        req: rel::TypesListRequest,
    ) -> Result<Vec<rel::RelationType>, AppError> {
        enabled(tx, req.scope_id)?;
        let mut stmt = tx.prepare(
            "SELECT t.type_id,t.builtin_code,t.family_no,t.name,t.inverse_name,t.directed,
                    t.half_edge,t.max_count,t.max_side
             FROM rel_types t JOIN objects o ON o.object_id=t.type_id
             WHERE t.scope_id=?1 AND o.lifecycle='active' AND o.presence='present' ORDER BY t.family_no,t.name,t.type_id")?;
        let mut rows = stmt.query([req.scope_id.as_bytes()])?;
        let mut types = vec![];
        while let Some(r) = rows.next()? {
            types.push(rel::RelationType {
                id: uuid(r, 0)?,
                code: r.get(1)?,
                family_no: r.get(2)?,
                name: r.get(3)?,
                inverse_name: r.get(4)?,
                directed: r.get(5)?,
                half_edge: r.get(6)?,
                max_count: r.get(7)?,
                max_side: match r.get::<_, Option<String>>(8)?.as_deref() {
                    None => None,
                    Some("source") => Some(rel::Side::Source),
                    Some("target") => Some(rel::Side::Target),
                    _ => return Err(AppError::new("db.integrity")),
                },
            });
        }
        Ok(types)
    }
}
