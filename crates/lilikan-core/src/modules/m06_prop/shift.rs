//! Dời Chương, dời cảnh làm đổi nhãn của bảng câu trả lời thì có một việc ở Cần xử lý (P-E51 phần 2).
//!
//! Chỉ xét mệnh đề có lượt ở chỗ bị động tới. Nhãn gồm câu trả lời cuối của từng người và loại của
//! từng lời nói. Việc không chặn lượt dời và không sửa lượt nào.
use super::{closings::ClosingMap, commands, *};
use crate::{
    common::clock::{Clock, SystemClock},
    foundation::n2_library::review::{
        ShiftedProposition, save_shifted_propositions, shifted_propositions,
    },
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap};

/// Chỗ mà một thao tác động tới.
pub(super) enum Moved<'a> {
    Chapters(&'a [ChapterId]),
    Scenes(&'a [Uuid]),
}

/// Nhãn của một mệnh đề, dạng cất ở việc của N2.
#[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
struct Labels {
    /// Câu trả lời cuối theo người.
    people: BTreeMap<String, Value>,
    /// Loại lời nói theo lượt rồi theo người nói. Có đủ mọi lượt đang được tính, lượt không có lời nói
    /// thì rỗng, để biết bảng vẫn gồm đúng những lượt cũ.
    turns: BTreeMap<Uuid, BTreeMap<String, Value>>,
}

struct Snapshot {
    labels: Labels,
    table: AnswerTable,
    late: Vec<Uuid>,
}

/// Nhãn và thứ tự lượt trước khi dời của các mệnh đề bị động tới, giữ từ `before` tới sau khi ghi.
pub(super) type Kept = HashMap<Uuid, (Value, Vec<Uuid>)>;

impl Snapshot {
    fn order(&self) -> impl Iterator<Item = Uuid> + '_ {
        self.table.steps.iter().filter_map(|step| step.turn_id)
    }
}

fn wire<T: Serialize>(value: T) -> Result<Value, AppError> {
    serde_json::to_value(value)
        .map_err(|e| AppError::new("internal.bug").with_detail(e.to_string()))
}

fn who(subject: TurnSubject) -> String {
    match subject {
        TurnSubject::Profile(id) => id.to_string(),
        TurnSubject::Reader => "reader".into(),
    }
}

/// Mệnh đề đang dùng có lượt ở chỗ bị động tới, kể cả lượt của mệnh đề khác ngụ ý vào nó.
fn touched(tx: &Transaction, ctx: ContextId, moved: &Moved) -> Result<Vec<Uuid>, AppError> {
    let (column, ids): (_, Vec<Uuid>) = match moved {
        Moved::Chapters(ids) => ("chapter_id", ids.iter().map(|id| id.0).collect()),
        Moved::Scenes(ids) => ("scene_id", ids.to_vec()),
    };
    if ids.is_empty() {
        return Ok(vec![]);
    }
    let ids: Vec<_> = ids.iter().map(|id| id.simple().to_string()).collect();
    Ok(tx
        .prepare_cached(&format!(
            "WITH here AS (
                 SELECT t.proposition_id, t.implied_proposition_id
                 FROM json_each(?2) j CROSS JOIN prop_turns t ON t.{column}=unhex(j.value)
                 WHERE t.context_id=?1 AND t.hidden=0)
             SELECT p.proposition_id FROM prop_propositions p
             JOIN objects o ON o.object_id=p.proposition_id
             WHERE p.context_id=?1 AND o.lifecycle='active' AND o.presence='present'
             AND p.proposition_id IN (SELECT proposition_id FROM here
                                      UNION SELECT implied_proposition_id FROM here)
             ORDER BY p.created_utc_ms, p.proposition_id"
        ))?
        .query_map(params![ctx.to_bytes(), json!(ids).to_string()], |r| {
            uuid(r, 0)
        })?
        .collect::<Result<_, _>>()?)
}

fn snapshot(
    tx: &Transaction,
    ctx: ContextId,
    id: Uuid,
    map: &ClosingMap,
    limits: &Limits,
) -> Result<Snapshot, AppError> {
    let board = board(tx, ctx, id, &map.order, limits)?;
    let mut labels = Labels::default();
    for (&person, cell) in board.table.people.iter().zip(&board.standing) {
        labels.people.insert(who(person), final_label(cell)?);
    }
    let mut live = tx.prepare_cached(
        "SELECT t.turn_id FROM prop_turns t JOIN objects o ON o.object_id=t.proposition_id
         WHERE t.context_id=?1 AND (t.proposition_id=?2 OR t.implied_proposition_id=?2)
         AND t.hidden=0 AND t.orphan_code='none'
         AND o.lifecycle='active' AND o.presence='present'",
    )?;
    let mut rows = live.query(params![ctx.to_bytes(), id.as_bytes()])?;
    while let Some(r) = rows.next()? {
        labels.turns.insert(uuid(r, 0)?, BTreeMap::new());
    }
    for step in &board.table.steps {
        let Some(turn) = step.turn_id else { continue };
        for statement in &step.statements {
            let kind = wire(commands::PropStatementKind::from(statement.kind))?;
            let said = labels.turns.entry(turn).or_default();
            said.insert(who(statement.speaker), kind);
        }
    }
    Ok(Snapshot {
        labels,
        table: board.table,
        late: board.late,
    })
}

/// Chữ ở ô, kèm điều đang giữ khi chữ đó chưa nói hết: hai người cùng «Tin sai» vẫn có thể tin hai
/// điều khác nhau. «Biết» thì chứng kiến hay được kể cũng là một câu trả lời.
fn final_label(cell: &Cell) -> Result<Value, AppError> {
    let verdict = wire(commands::PropVerdict::from(cell.verdict))?;
    Ok(match cell.held {
        Held::Answer(_) if cell.verdict != Verdict::Known => {
            json!([verdict, wire(commands::PropHeld::from(cell.held))?])
        }
        _ => json!([verdict]),
    })
}

/// Lượt đầu tiên theo thứ tự kể mới có lời nói đổi loại, hoặc từ đó một người giữ câu trả lời cuối mới.
/// Các lượt đầu còn y thứ tự cũ thì ô của chúng cũng như cũ, nên không tính.
fn first_changed_turn(
    before: &Labels,
    order: &[Uuid],
    after: &Snapshot,
) -> Result<Option<Uuid>, AppError> {
    let now = &after.labels;
    let steps = &after.table.steps;
    let same = after
        .order()
        .zip(order)
        .take_while(|(new, old)| new == *old);
    let unmoved = match same.count() {
        count if count < steps.len() => count,
        _ => 0,
    };
    let mut first = steps.iter().position(|step| {
        step.turn_id
            .is_some_and(|id| before.turns.get(&id) != now.turns.get(&id))
    });
    for (column, &person) in after.table.people.iter().enumerate() {
        let key = who(person);
        let last = now.people.get(&key);
        if before.people.get(&key) == last {
            continue;
        }
        let mut settled = None;
        for (i, step) in steps.iter().enumerate().rev() {
            if Some(&final_label(&step.cells[column])?) != last {
                break;
            }
            settled = Some(i.max(unmoved));
        }
        first = [first, settled].into_iter().flatten().min();
    }
    // Lời nói dời ra sau chỗ đóng không còn cột trong phần được tính, nhưng vẫn là lượt đã đổi.
    let late = || {
        let mut late = after.late.iter().copied();
        late.find(|id| before.turns.get(id) != now.turns.get(id))
    };
    Ok(first
        .and_then(|i| steps[i..].iter().find_map(|step| step.turn_id))
        .or_else(late)
        .or_else(|| steps.iter().rev().find_map(|step| step.turn_id)))
}

/// Đọc nhãn khi kho còn ở trạng thái cũ. Trống khi công cụ tắt, hoặc không mệnh đề nào có lượt ở chỗ sắp
/// động tới: khi đó không đọc mạch kể.
pub(super) fn hold<'a>(
    tx: &Transaction<'a>,
    timeline: &impl timeline::TimelineProvider<Transaction<'a>>,
    ctx: ContextId,
    moved: &Moved,
) -> Result<Option<Kept>, AppError> {
    match enabled(tx, ctx) {
        Ok(_) => {}
        Err(e) if e.code == "module.off" => return Ok(None),
        Err(e) => return Err(e),
    }
    let ids = touched(tx, ctx, moved)?;
    if ids.is_empty() {
        return Ok(None);
    }
    let map = ClosingMap::load(tx, timeline, ctx)?;
    // Timeline tắt thì lượt đứng theo Chương, dời cảnh không đổi gì.
    if map.order.scenes.is_none() && matches!(moved, Moved::Scenes(_)) {
        return Ok(None);
    }
    let limits = map.limits(tx, ctx)?;
    let mut held = Kept::with_capacity(ids.len());
    for id in ids {
        let snapshot = snapshot(tx, ctx, id, &map, &limits)?;
        let order = snapshot.order().collect();
        held.insert(id, (wire(snapshot.labels)?, order));
    }
    Ok(Some(held))
}

/// So nhãn sau khi ghi rồi cập nhật việc. Chỉ lượt có `held` mới đưa thêm mệnh đề vào việc; không có thì
/// chỉ xét lại mệnh đề đang ở trong việc. Mệnh đề có lượt mất chỗ hay vừa lấy lại chỗ thì để nguyên: việc
/// «Lượt mệnh đề mất cảnh» đã báo nó, và hai bảng khác lượt thì không so được.
pub(super) fn compare<'a>(
    tx: &Transaction<'a>,
    map: &ClosingMap,
    ctx: ContextId,
    moved: &Moved,
    held: Option<Kept>,
    now: UtcMs,
) -> Result<(), AppError> {
    let scope = match enabled(tx, ctx) {
        Ok(story) => story.0,
        Err(e) if e.code == "module.off" => return Ok(()),
        Err(e) => return Err(e),
    };
    let mut items = shifted_propositions(tx, ctx)?;
    let held = held.unwrap_or_default();
    if items.is_empty() && held.is_empty() {
        return Ok(());
    }
    let mut ids = touched(tx, ctx, moved)?;
    ids.retain(|id| held.contains_key(id) || items.iter().any(|item| item.proposition_id == *id));
    if ids.is_empty() {
        return Ok(());
    }
    let limits = map.limits(tx, ctx)?;
    for id in ids {
        let known = items.iter().position(|item| item.proposition_id == id);
        let Some((base, order)) = known
            .map(|i| (items[i].before.clone(), items[i].order.clone()))
            .or_else(|| held.get(&id).cloned())
        else {
            continue;
        };
        let after = snapshot(tx, ctx, id, map, &limits)?;
        let before: Labels = serde_json::from_value(base.clone())
            .map_err(|e| AppError::new("db.integrity").with_detail(e.to_string()))?;
        if !before.turns.keys().eq(after.labels.turns.keys()) {
            continue;
        }
        if before == after.labels {
            if let Some(i) = known {
                items.remove(i);
            }
            continue;
        }
        let turn_id = first_changed_turn(&before, &order, &after)?;
        let labels = wire(&after.labels)?;
        match known {
            Some(i) => {
                items[i].turn_id = turn_id;
                items[i].now = labels;
            }
            None => items.push(ShiftedProposition {
                proposition_id: id,
                turn_id,
                before: base,
                order,
                now: labels,
                dismissed: None,
            }),
        }
    }
    save_shifted_propositions(tx, scope, ctx, items, now)
}

/// Tác giả vừa sửa chính mệnh đề này nên nhãn gốc hết nghĩa: mệnh đề rời khỏi việc, hết thì việc đóng.
pub(super) fn forget(tx: &Transaction, ctx: ContextId, id: Uuid) -> Result<(), AppError> {
    let mut items = shifted_propositions(tx, ctx)?;
    let count = items.len();
    items.retain(|item| item.proposition_id != id);
    if items.len() == count {
        return Ok(());
    }
    let scope = story_of(tx, ctx)?;
    // Nhiều thao tác sửa không nhận giờ từ bên gọi.
    let now = SystemClock::default().utc_now_ms()?;
    save_shifted_propositions(tx, scope.0, ctx, items, now)
}
