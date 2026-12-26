//! M3 chuyển đầu trước, rồi kiểm trên đồ thị cuối cùng, không phụ thuộc wiki.rel.
use super::*;
use crate::contracts::profile_merge::{
    MergePart, ProfileMerge, ProfileMergeHook, RelationDuplicate,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;

/// Đọc nhãn hồ sơ qua Wiki ngay trong giao dịch của bên gọi.
pub struct RelationMerge<'a>(pub &'a dyn for<'db> WikiProvider<Transaction<'db>>);

#[derive(Serialize, Deserialize)]
struct Change {
    source: Uuid,
    target: Uuid,
    was_archived: bool,
    archived: bool,
    after: Relation,
    metadata: String,
}

// Những cột không có trong thẻ Relation vẫn phải nguyên vẹn khi hoàn tác.
fn metadata(tx: &Transaction, r: &Relation) -> Result<String, AppError> {
    tx.query_row(
        "SELECT json_array(source_kind,target_kind,secret,is_real,hex(proposition_id),
                           proposition_kind,created_utc_ms)
         FROM rel_relations WHERE context_id=? AND relation_id=?",
        params![r.context.as_bytes(), r.id.as_bytes()],
        |row| row.get(0),
    )
    .optional()?
    .ok_or_else(conflict)
}

fn conflict() -> AppError {
    AppError::new("conflict.state").with_detail("Merged relation changed")
}

fn operation(op: &ProfileMerge, id: Uuid, action: &str) -> archive::ArchiveOperation<'static> {
    let hash = Sha256::new()
        .chain_update(op.op_id.0.as_bytes())
        .chain_update(action)
        .chain_update(id.as_bytes())
        .finalize();
    let mut bytes = [0; 16];
    bytes.copy_from_slice(&hash[..16]);
    archive::ArchiveOperation {
        op_id: OpId(Uuid::from_bytes(bytes)),
        root_object_id: id,
        reason: None,
        now: op.now,
    }
}

fn same_periods(a: &[Span], b: &[Span]) -> bool {
    let subset = |x: &[Span], y: &[Span]| {
        x.iter()
            .all(|s| y.iter().any(|t| s.start == t.start && s.end == t.end))
    };
    subset(a, b) && subset(b, a)
}

fn duplicate(
    tx: &Transaction,
    r: &Relation,
    directed: bool,
    moved: &BTreeSet<Uuid>,
) -> Result<Option<Uuid>, AppError> {
    let mut q = tx.prepare(
        "SELECT relation_id FROM rel_relations JOIN objects ON object_id=relation_id
         WHERE context_id=?1 AND type_id=?2 AND relation_id<>?3 AND presence='present' AND lifecycle='active'
         AND ((source_id=?4 AND target_id=?5) OR (NOT ?6 AND source_id=?5 AND target_id=?4)) ORDER BY relation_id",
    )?;
    let mut fallback = None;
    for id in q.query_map(
        params![
            r.context.as_bytes(),
            r.type_id.as_bytes(),
            r.id.as_bytes(),
            r.source.as_bytes(),
            r.target.as_bytes(),
            directed
        ],
        |row| uuid(row, 0),
    )? {
        let id = id?;
        if same_periods(&r.spans, &load(tx, r.context, id)?.spans) {
            if !moved.contains(&id) {
                return Ok(Some(id));
            }
            fallback.get_or_insert(id);
        }
    }
    Ok(fallback)
}

fn endpoints(tx: &Transaction, r: &Relation, a: Uuid, b: Uuid) -> Result<(), AppError> {
    if tx.execute(
        "UPDATE rel_relations SET source_id=?,target_id=? WHERE context_id=? AND relation_id=?",
        params![
            a.as_bytes(),
            b.as_bytes(),
            r.context.as_bytes(),
            r.id.as_bytes()
        ],
    )? != 1
    {
        return Err(conflict());
    }
    Ok(())
}

impl ProfileMergeHook for RelationMerge<'_> {
    fn part(&self) -> &'static str {
        "m03_rel"
    }
    fn merge(&self, tx: &Transaction, op: &ProfileMerge) -> Result<MergePart, AppError> {
        let keys = tx
            .prepare(
                "SELECT context_id,relation_id,lifecycle='archived' FROM rel_relations
                 JOIN objects ON object_id=relation_id WHERE (source_id=?1 OR target_id=?1)
                 AND presence='present' AND lifecycle IN ('active','archived') ORDER BY context_id,relation_id",
            )?
            .query_map([op.source.as_bytes()], |row| {
                Ok((uuid(row, 0)?, uuid(row, 1)?, row.get::<_, bool>(2)?))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        if keys.is_empty() {
            return Ok(MergePart {
                duplicates: vec![],
                log: Value::Null,
                needs_review: vec![],
            });
        }
        let types = self
            .0
            .profile_get(
                tx,
                ProfileGetRequest {
                    ids: vec![op.destination],
                },
            )?
            .profiles
            .into_iter()
            .find(|p| p.id == op.destination)
            .ok_or_else(conflict)?
            .types;
        let mut changes = vec![];
        let mut archived_ids = BTreeSet::new();
        let mut duplicates = vec![];
        let moved = keys.iter().map(|(_, id, _)| *id).collect();
        for (context, id, was_archived) in keys {
            let mut r = load(tx, context, id)?;
            r.spans.sort_by_key(|s| s.id);
            let (source, target) = (r.source, r.target);
            if source == op.source {
                r.source = op.destination
            }
            if target == op.source {
                r.target = op.destination
            }
            endpoints(tx, &r, r.source, r.target)?;
            if !was_archived {
                let kept = if r.source == r.target {
                    None
                } else {
                    duplicate(
                        tx,
                        &r,
                        graph::rules(tx, op.scope_id, r.type_id)?.directed,
                        &moved,
                    )?
                };
                if let Some(kept) = kept {
                    duplicates.push(RelationDuplicate {
                        context,
                        archived: id,
                        kept,
                    });
                }
                if (r.source == r.target || kept.is_some()) && archived_ids.insert(id) {
                    archive::archive(tx, &operation(op, id, "archive"), &[])?;
                }
            }
            changes.push(Change {
                source,
                target,
                was_archived,
                archived: was_archived,
                metadata: metadata(tx, &r)?,
                after: r,
            });
        }
        let mut review = BTreeSet::new();
        for change in &mut changes {
            let r = &change.after;
            change.archived |= archived_ids.contains(&r.id);
            if change.archived {
                continue;
            }
            let rules = graph::rules(tx, op.scope_id, r.type_id)?;
            let allowed = if change.source == op.source {
                &rules.from
            } else {
                &rules.to
            };
            let mismatch = !allowed.is_empty() && !allowed.iter().any(|t| types.contains(t));
            match graph::validate(tx, r, &rules, SpanSource::Stored) {
                Ok(None) if !mismatch => continue,
                Err(e) if e.code != "input.invalid" => return Err(e),
                _ => {
                    review.insert(r.id);
                }
            }
        }
        Ok(MergePart {
            duplicates,
            log: serde_json::to_value(changes).map_err(|_| AppError::new("internal.bug"))?,
            needs_review: review.into_iter().collect(),
        })
    }
    fn undo(&self, tx: &Transaction, op: &ProfileMerge, log: &Value) -> Result<(), AppError> {
        let changes: Vec<Change> = serde_json::from_value(log.clone()).map_err(|_| conflict())?;
        let mut restore = BTreeSet::new();
        for change in changes {
            let r = &change.after;
            let lifecycle = if change.archived {
                "archived"
            } else {
                "active"
            };
            let present=tx.prepare(
                "SELECT 1 FROM objects WHERE object_id=? AND lifecycle=? AND presence='present'"
            )?.exists(params![r.id.as_bytes(),lifecycle])?;
            if !present || metadata(tx, r)? != change.metadata {
                return Err(conflict());
            }
            let mut current = load(tx, r.context, r.id)?;
            current.spans.sort_by_key(|s| s.id);
            if current != *r {
                return Err(conflict());
            }
            endpoints(tx, r, change.source, change.target)?;
            if change.archived && !change.was_archived {
                restore.insert(r.id);
            }
        }
        // N1 lưu vòng đời theo đối tượng, nên phải trả đầu ở mọi nhánh trước khi khôi phục.
        for id in restore {
            archive::restore(tx, &operation(op, id, "restore"), |_, _| Ok(()))?;
        }
        Ok(())
    }
}
