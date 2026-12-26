//! Nối chuỗi từ ảnh hai phía trước khi ghi, tránh để hàng vừa chuyển tự cắt hàng cùng phía.
use super::*;
use crate::contracts::profile_merge::{MergePart, ProfileMerge, ProfileMergeHook};
use crate::foundation::n2_library::review;
use rusqlite::Row;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Dùng thứ tự kể của M4 kể cả khi phần tra cứu wiki.time đang tắt.
pub struct FactsMerge<'a>(pub &'a dyn for<'db> TimelineProvider<Transaction<'db>>);

#[derive(Clone, PartialEq, Serialize, Deserialize)]
struct Boundary {
    mode: String,
    chapter: Option<[u8; 16]>,
    scene: Option<[u8; 16]>,
    anchor: Option<[u8; 16]>,
    binding: Option<i64>,
    world: Option<f64>,
    event: Option<[u8; 16]>,
    edge: Option<String>,
}
impl Boundary {
    fn read(row: &Row, i: usize) -> rusqlite::Result<Self> {
        Ok(Self {
            mode: row.get(i)?,
            chapter: row.get(i + 1)?,
            scene: row.get(i + 2)?,
            anchor: row.get(i + 3)?,
            binding: row.get(i + 4)?,
            world: row.get(i + 5)?,
            event: row.get(i + 6)?,
            edge: row.get(i + 7)?,
        })
    }
    fn index(&self, v: &View) -> Option<u64> {
        if let Some(id) = self.chapter {
            v.index(Bound::Chapter(ChapterId::from_bytes(id)))
        } else {
            v.index(Bound::Scene(Uuid::from_bytes(self.scene?)))
        }
    }
}

#[derive(PartialEq, Serialize, Deserialize)]
struct State {
    id: Uuid,
    context: ContextId,
    profile: Uuid,
    kind: String,
    attribute: String,
    value: String,
    start: Boundary,
    end: Boundary,
    basis: String,
    evidence: Option<[u8; 16]>,
    created: i64,
    line: Option<[u8; 16]>,
    // Nhật ký gộp ghi trước P-M63 chưa có trường này.
    #[serde(default)]
    removed: Option<UtcMs>,
}
const SELECT:&str="SELECT fact_id,context_id,profile_id,profile_kind,attribute_code,value,
start_mode,start_chapter_id,start_scene_id,start_anchor_id,start_binding_no,start_world_min,start_event_id,start_event_edge,
end_mode,end_chapter_id,end_scene_id,end_anchor_id,end_binding_no,end_world_min,end_event_id,end_event_edge,
basis_code,evidence_id,created_utc_ms,line_id,removed_utc_ms FROM moc_fact_states";
impl State {
    fn read(r: &Row) -> rusqlite::Result<Self> {
        Ok(Self {
            id: Uuid::from_bytes(r.get(0)?),
            context: ContextId::from_bytes(r.get(1)?),
            profile: Uuid::from_bytes(r.get(2)?),
            kind: r.get(3)?,
            attribute: r.get(4)?,
            value: r.get(5)?,
            start: Boundary::read(r, 6)?,
            end: Boundary::read(r, 14)?,
            basis: r.get(22)?,
            evidence: r.get(23)?,
            created: r.get(24)?,
            line: r.get(25)?,
            removed: r.get(26)?,
        })
    }
    fn write(&self, tx: &Transaction) -> Result<(), AppError> {
        tx.execute(
            "UPDATE moc_fact_states SET profile_id=?,end_mode=?,end_chapter_id=?,end_scene_id=?
             WHERE fact_id=?",
            params![
                self.profile.as_bytes(),
                self.end.mode,
                self.end.chapter,
                self.end.scene,
                self.id.as_bytes()
            ],
        )?;
        Ok(())
    }
}
#[derive(Serialize, Deserialize)]
struct Change {
    after: State,
    moved: bool,
    cut: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    review_id: Option<Uuid>,
}

fn chain(
    tx: &Transaction,
    op: &ProfileMerge,
    view: &View,
    mut rows: Vec<State>,
    log: &mut Vec<Change>,
) -> Result<(), AppError> {
    let starts: Vec<_> = rows.iter().map(|r| r.start.index(view)).collect();
    let values = rows
        .iter()
        .map(|r| serde_json::from_str::<Value>(&r.value).map_err(|_| AppError::new("db.integrity")))
        .collect::<Result<Vec<_>, _>>()?;
    let mut cuts = vec![false; rows.len()];
    for i in 0..rows.len() {
        if rows[i].end.mode != "ongoing" {
            continue;
        }
        let Some(at) = starts[i] else { continue };
        if let Some((_, j)) = starts
            .iter()
            .enumerate()
            .filter(|(j, _)| rows[*j].profile != rows[i].profile)
            .filter_map(|(j, index)| index.filter(|k| *k > at).map(|k| (k, j)))
            .min()
        {
            rows[i].end = rows[j].start.clone();
            cuts[i] = true;
        }
    }
    // So sau khi cắt cả hai phía. Bản trùng của nguồn không nhận cả thay đổi biên tạm.
    let ends: Vec<_> = rows.iter().map(|r| r.end.index(view)).collect();
    let same = |a: Option<u64>, b: Option<u64>, x: &Boundary, y: &Boundary| {
        x == y || (a.is_some() && a == b)
    };
    let mut skip = vec![false; rows.len()];
    for (i, r) in rows.iter().enumerate() {
        if r.profile == op.source {
            skip[i] = rows.iter().enumerate().any(|(j, d)| {
                d.profile == op.destination
                    && values[i] == values[j]
                    && same(starts[i], starts[j], &r.start, &d.start)
                    && same(ends[i], ends[j], &r.end, &d.end)
            });
        }
    }
    for (i, mut after) in rows.into_iter().enumerate() {
        let moved = after.profile == op.source;
        if skip[i] || (!moved && !cuts[i]) {
            continue;
        }
        after.profile = op.destination;
        after.write(tx)?;
        log.push(Change {
            after,
            moved,
            cut: cuts[i],
            review_id: None,
        });
    }
    Ok(())
}

impl ProfileMergeHook for FactsMerge<'_> {
    fn part(&self) -> &'static str {
        "m07_moc"
    }
    fn merge(&self, tx: &Transaction, op: &ProfileMerge) -> Result<MergePart, AppError> {
        let mut groups = BTreeMap::new();
        let mut stmt = tx.prepare(&format!(
            "{SELECT} WHERE profile_id IN (?,?) ORDER BY fact_id"
        ))?;
        for row in stmt.query_map(
            params![op.source.as_bytes(), op.destination.as_bytes()],
            State::read,
        )? {
            let row = row?;
            groups
                .entry((row.context, row.attribute.clone(), row.line))
                .or_insert_with(Vec::new)
                .push(row);
        }
        let mut log = vec![];
        let mut current = None;
        let mut view = View {
            profile: op.destination,
            units: vec![],
        };
        for ((context, _, _), rows) in groups {
            // Bản ghi đã gỡ chỉ theo hồ sơ: không cắt, không bị cắt và không làm hàng nào bị coi là trùng.
            let (rows, removed): (Vec<_>, Vec<_>) =
                rows.into_iter().partition(|r| r.removed.is_none());
            for mut after in removed.into_iter().filter(|r| r.profile == op.source) {
                after.profile = op.destination;
                after.write(tx)?;
                log.push(Change {
                    after,
                    moved: true,
                    cut: false,
                    review_id: None,
                });
            }
            if !rows.iter().any(|r| r.profile == op.source) {
                continue;
            }
            if current != Some(context) {
                view.units = match self.0.narrative_units(
                    tx,
                    NarrativeUnitsRequest {
                        context_id: context,
                        from_chapter_id: None,
                        to_chapter_id: None,
                    },
                ) {
                    Ok(units) => units,
                    Err(e) if e.code == "contract.provider_off" => vec![],
                    Err(e) => return Err(e),
                };
                current = Some(context);
            }
            chain(tx, op, &view, rows, &mut log)?;
        }
        for change in &mut log {
            if change.moved {
                change.review_id =
                    review::move_shift_review(tx, change.after.id, op.source, op.destination)?;
            }
        }
        let log = if log.is_empty() {
            Value::Null
        } else {
            serde_json::to_value(log).map_err(|_| AppError::new("internal.bug"))?
        };
        Ok(MergePart {
            log,
            needs_review: vec![],
        })
    }
    fn undo(&self, tx: &Transaction, op: &ProfileMerge, log: &Value) -> Result<(), AppError> {
        let conflict = || AppError::new("conflict.state").with_detail("Merged fact changed");
        let changes: Vec<Change> = serde_json::from_value(log.clone()).map_err(|_| conflict())?;
        let mut stmt = tx.prepare(&format!("{SELECT} WHERE fact_id=?"))?;
        for change in changes {
            let mut row = change.after;
            if stmt
                .query_row([row.id.as_bytes()], State::read)
                .optional()?
                .as_ref()
                != Some(&row)
            {
                return Err(conflict());
            }
            if let Some(item) = change.review_id {
                review::restore_shift_review(tx, item, op.source)?;
            }
            if change.moved {
                row.profile = op.source
            }
            // Chỉ biên ongoing mới từng bị cắt, luôn ở mốc chương hoặc cảnh.
            if change.cut {
                row.end.mode = "ongoing".into();
                row.end.chapter = None;
                row.end.scene = None;
            }
            row.write(tx)?;
        }
        Ok(())
    }
}
