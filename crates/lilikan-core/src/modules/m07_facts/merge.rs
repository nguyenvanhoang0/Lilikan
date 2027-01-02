//! Nối chuỗi từ ảnh hai phía trước khi ghi, tránh để hàng vừa chuyển tự cắt hàng cùng phía.
use super::*;
use crate::contracts::profile_merge::{
    MergePart, MergeSurvey, ProfileMerge, ProfileMergeHook, RelationDuplicate, ReviewItem,
    ReviewKind, held_kinds,
};
use crate::foundation::n2_library::review;
use rusqlite::Row;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

mod remap;
pub(super) use remap::remap_log;

/// Dùng thứ tự kể của M4 kể cả khi phần tra cứu wiki.time đang tắt.
/// Wiki chỉ cho biết trường nào giữ nhiều điều, hỏi được cả khi nó tắt.
pub struct FactsMerge<'a>(
    pub &'a dyn for<'db> TimelineProvider<Transaction<'db>>,
    pub &'a dyn for<'db> WikiProvider<Transaction<'db>>,
);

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
    // Biên khác Chương, cảnh thì không có chỗ trong mạch kể.
    fn place(&self) -> Option<Bound> {
        match self.chapter {
            Some(id) => Some(Bound::Chapter(ChapterId::from_bytes(id))),
            None => Some(Bound::Scene(Uuid::from_bytes(self.scene?))),
        }
    }
    fn index(&self, v: &View) -> Option<u64> {
        v.index(self.place()?)
    }
    /// Chỗ trong mạch kể, kể cả khi ở Lưu trữ, như lúc đọc (phiếu P-G71).
    fn spot(&self, v: &View) -> Option<Spot> {
        v.spot(self.place()?)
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
    // Đứng ngoài chuỗi, không phải mốc kết thúc của khoảng nào.
    fn only_here(&self) -> bool {
        self.start.chapter.is_some() && self.start.chapter == self.end.chapter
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

fn subject(state: &State) -> review::ShiftSubject<'static> {
    // Dời hồ sơ chỉ cần khóa của dữ kiện, không dựng lại payload.
    review::ShiftSubject::Fact {
        id: state.id,
        attribute: "",
    }
}

/// Tính hàng nào chuyển hay bị cắt, chưa ghi gì.
fn chain(
    source: Uuid,
    destination: Uuid,
    view: &View,
    many: bool,
    mut rows: Vec<State>,
    log: &mut Vec<Change>,
) -> Result<(), AppError> {
    let starts: Vec<_> = rows.iter().map(|r| r.start.spot(view)).collect();
    let values = rows
        .iter()
        .map(|r| serde_json::from_str::<Value>(&r.value).map_err(|_| AppError::new("db.integrity")))
        .collect::<Result<Vec<_>, _>>()?;
    let mut cuts = vec![false; rows.len()];
    for i in 0..rows.len() {
        // Trường nhiều điều: hai bên chạy song song, không bên nào kết thúc bên nào.
        if many || rows[i].end.mode != "ongoing" {
            continue;
        }
        let Some(at) = starts[i] else { continue };
        if let Some((_, j)) = starts
            .iter()
            .enumerate()
            .filter(|(j, _)| rows[*j].profile != rows[i].profile && !rows[*j].only_here())
            .filter_map(|(j, spot)| spot.filter(|k| *k > at).map(|k| (k, j)))
            .min()
        {
            rows[i].end = rows[j].start.clone();
            cuts[i] = true;
        }
    }
    // So sau khi cắt cả hai phía. Bản trùng của nguồn không nhận cả thay đổi biên tạm.
    let ends: Vec<_> = rows.iter().map(|r| r.end.spot(view)).collect();
    let same = |a: Option<Spot>, b: Option<Spot>, x: &Boundary, y: &Boundary| {
        x == y || (a.is_some() && a == b)
    };
    let mut skip = vec![false; rows.len()];
    for (i, r) in rows.iter().enumerate() {
        if r.profile == source {
            skip[i] = rows.iter().enumerate().any(|(j, d)| {
                d.profile == destination
                    && values[i] == values[j]
                    && same(starts[i], starts[j], &r.start, &d.start)
                    && same(ends[i], ends[j], &r.end, &d.end)
            });
        }
    }
    for (i, mut after) in rows.into_iter().enumerate() {
        let moved = after.profile == source;
        if skip[i] || (!moved && !cuts[i]) {
            continue;
        }
        after.profile = destination;
        log.push(Change {
            after,
            moved,
            cut: cuts[i],
            review_id: None,
        });
    }
    Ok(())
}

impl FactsMerge<'_> {
    /// Mạch kể của một ngữ cảnh kèm chỗ của mục ở Lưu trữ, trống khi Timeline tắt.
    fn line(
        &self,
        tx: &Transaction,
        context_id: ContextId,
    ) -> Result<(Vec<NarrativeUnit>, Kept), AppError> {
        match narrative_line(tx, self.0, context_id) {
            Err(e) if e.code == "module.off" => Ok(Default::default()),
            line => line,
        }
    }
    /// Đơn vị kể cho giá trị của quan hệ, trống khi Timeline tắt. Lượt đọc quan hệ cũng bỏ qua mục ở
    /// Lưu trữ.
    fn units(
        &self,
        tx: &Transaction,
        context_id: ContextId,
    ) -> Result<Vec<NarrativeUnit>, AppError> {
        match self.0.narrative_units(
            tx,
            NarrativeUnitsRequest {
                context_id,
                from_chapter_id: None,
                to_chapter_id: None,
            },
        ) {
            Ok(units) => Ok(units),
            Err(e) if e.code == "contract.provider_off" => Ok(vec![]),
            Err(e) => Err(e),
        }
    }
    /// Luật chung của xem trước và gộp: các dữ kiện của hồ sơ sẽ đổi, chưa ghi gì.
    fn plan(
        &self,
        tx: &Transaction,
        source: Uuid,
        destination: Uuid,
    ) -> Result<Vec<Change>, AppError> {
        let mut groups = BTreeMap::new();
        let mut stmt = tx.prepare(&format!(
            "{SELECT} WHERE profile_id IN (?,?) ORDER BY fact_id"
        ))?;
        for row in stmt.query_map(
            params![source.as_bytes(), destination.as_bytes()],
            State::read,
        )? {
            let row = row?;
            groups
                .entry((row.context, row.attribute.clone(), row.line))
                .or_insert_with(Vec::new)
                .push(row);
        }
        let codes: BTreeSet<_> = groups
            .keys()
            .map(|(context, attribute, _)| (*context, attribute.clone()))
            .collect();
        let mut log = vec![];
        let mut current = None;
        let mut view = View {
            profile: destination,
            units: vec![],
            kept: Kept::default(),
            many: HashSet::new(),
        };
        for ((context, attribute, _), rows) in groups {
            // Bản ghi đã gỡ chỉ theo hồ sơ: không cắt, không bị cắt và không làm hàng nào bị coi là trùng.
            let (rows, removed): (Vec<_>, Vec<_>) =
                rows.into_iter().partition(|r| r.removed.is_none());
            for mut after in removed.into_iter().filter(|r| r.profile == source) {
                after.profile = destination;
                log.push(Change {
                    after,
                    moved: true,
                    cut: false,
                    review_id: None,
                });
            }
            if !rows.iter().any(|r| r.profile == source) {
                continue;
            }
            if current != Some(context) {
                (view.units, view.kept) = self.line(tx, context)?;
                let scope = tx.query_row(
                    "SELECT scope_id FROM contexts WHERE context_id=?",
                    [context.to_bytes()],
                    |r| r.get(0),
                )?;
                let here = codes.iter().filter(|(other, _)| *other == context);
                let here = here.map(|(_, code)| code.as_str());
                view.many = many_codes(tx, self.1, Uuid::from_bytes(scope), here)?;
                current = Some(context);
            }
            let many = view.many.contains(&attribute);
            chain(source, destination, &view, many, rows, &mut log)?;
        }
        Ok(log)
    }
    /// Luật chung cho dữ kiện của các cặp quan hệ trùng, chưa ghi gì.
    fn plan_relations(
        &self,
        tx: &Transaction,
        pairs: &[RelationDuplicate],
    ) -> Result<(Vec<RelationChange>, BTreeSet<Uuid>), AppError> {
        let mut states = RelationState::load(tx, pairs)?;
        let mut changes = vec![];
        let mut review = BTreeSet::new();
        let mut current = None;
        let mut view = View {
            profile: Uuid::nil(),
            units: vec![],
            kept: Kept::default(),
            many: HashSet::new(),
        };
        for pair in pairs {
            let Some(source) = states.remove(&(pair.context, pair.archived)) else {
                continue;
            };
            let target = states.entry((pair.context, pair.kept)).or_default();
            if !target.is_empty() && current != Some(pair.context) {
                view.units = self.units(tx, ContextId(pair.context))?;
                current = Some(pair.context);
            }
            let existing = target
                .iter()
                .map(|s| s.period(&view))
                .collect::<Result<Vec<_>, _>>()?;
            let mut moved = vec![];
            for mut state in source {
                let period = state.period(&view)?;
                if existing.iter().any(|other| period.identical(other)) {
                    continue;
                }
                if existing.iter().any(|other| period.conflicts(other)) {
                    review.insert(pair.kept);
                }
                state.relation = pair.kept;
                moved.push(state);
            }
            // Cặp sau cùng giữ quan hệ này phải thấy cả dữ kiện vừa chuyển tới.
            target.extend(moved.iter().cloned());
            changes.extend(moved.into_iter().map(|relation_after| RelationChange {
                previous: pair.archived,
                relation_after,
            }));
        }
        Ok((changes, review))
    }
}

impl ProfileMergeHook for FactsMerge<'_> {
    fn part(&self) -> &'static str {
        "m07_moc"
    }
    // Dữ kiện đã gỡ không còn hiện ở đâu để tác giả dời đi, nên không giữ hồ sơ lại.
    fn holdings(&self, tx: &Transaction, profile: Uuid) -> Result<Vec<&'static str>, AppError> {
        held_kinds(
            tx,
            profile,
            &[(
                "facts",
                "SELECT 1 FROM moc_fact_states WHERE profile_id=?1 AND removed_utc_ms IS NULL",
            )],
        )
    }
    fn survey(
        &self,
        tx: &Transaction,
        source: Uuid,
        destination: Uuid,
        survey: &mut MergeSurvey,
    ) -> Result<(), AppError> {
        let moved = self.plan(tx, source, destination)?;
        // Bản ghi đã gỡ vẫn theo hồ sơ, nhưng tác giả không thấy nó ở đâu để đối chiếu với số này.
        survey.counts.facts += moved
            .iter()
            .filter(|change| change.moved && change.after.removed.is_none())
            .count() as u32;
        survey.stamp_rows(
            tx,
            &format!("{SELECT} WHERE profile_id IN (?,?) ORDER BY fact_id"),
            params![source.as_bytes(), destination.as_bytes()],
        )?;
        Ok(())
    }
    fn survey_relations(
        &self,
        tx: &Transaction,
        pairs: &[RelationDuplicate],
        survey: &mut MergeSurvey,
    ) -> Result<(), AppError> {
        survey.counts.facts += self.plan_relations(tx, pairs)?.0.len() as u32;
        survey.stamp_rows(
            tx,
            &format!("{RELATION_SELECT} {OF_RELATIONS} ORDER BY context_id,state_id"),
            [relation_ids(pairs)],
        )?;
        Ok(())
    }
    fn merge(&self, tx: &Transaction, op: &ProfileMerge) -> Result<MergePart, AppError> {
        let mut log = self.plan(tx, op.source, op.destination)?;
        for change in &mut log {
            change.after.write(tx)?;
            if change.moved {
                change.review_id = review::move_shift_review(
                    tx,
                    subject(&change.after),
                    op.source,
                    op.destination,
                )?;
            }
        }
        let log = if log.is_empty() {
            Value::Null
        } else {
            serde_json::to_value(log).map_err(|_| AppError::new("internal.bug"))?
        };
        Ok(MergePart {
            duplicates: vec![],
            log,
            needs_review: vec![],
        })
    }
    fn merge_relations(
        &self,
        tx: &Transaction,
        _op: &ProfileMerge,
        pairs: &[RelationDuplicate],
        log: &mut Value,
    ) -> Result<Vec<ReviewItem>, AppError> {
        let (moved, review) = self.plan_relations(tx, pairs)?;
        for change in moved {
            change.relation_after.write(tx)?;
            if log.is_null() {
                *log = Value::Array(vec![]);
            }
            log.as_array_mut()
                .ok_or_else(|| AppError::new("internal.bug"))?
                .push(serde_json::to_value(change).map_err(|_| AppError::new("internal.bug"))?);
        }
        // ID là của quan hệ, thuộc M3, nên M7 không cài `review_kind`.
        Ok(review
            .into_iter()
            .map(|id| ReviewItem {
                kind: ReviewKind::Relation,
                id,
            })
            .collect())
    }
    fn undo(&self, tx: &Transaction, op: &ProfileMerge, log: &Value) -> Result<(), AppError> {
        let conflict = || AppError::new("conflict.state").with_detail("Merged fact changed");
        let changes: Vec<LogEntry> = serde_json::from_value(log.clone()).map_err(|_| conflict())?;
        let mut stmt = tx.prepare(&format!("{SELECT} WHERE fact_id=?"))?;
        for change in changes {
            let change = match change {
                LogEntry::Fact(change) => change,
                LogEntry::Relation(change) => {
                    let mut row = change.relation_after;
                    let current = tx
                        .query_row(
                            &format!("{RELATION_SELECT} WHERE state_id=?"),
                            [row.id.as_bytes()],
                            RelationState::read,
                        )
                        .optional()?;
                    if current.as_ref() != Some(&row) {
                        return Err(conflict());
                    }
                    row.relation = change.previous;
                    row.write(tx)?;
                    continue;
                }
            };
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

// Nhật ký cũ là mảng Change không có nhãn. Hai dạng có khóa bắt buộc khác nhau.
#[derive(Serialize, Deserialize)]
#[serde(untagged)]
enum LogEntry {
    Fact(Change),
    Relation(RelationChange),
}
#[derive(Serialize, Deserialize)]
struct RelationChange {
    previous: Uuid,
    relation_after: RelationState,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
struct RelationState {
    id: Uuid,
    context: Uuid,
    relation: Uuid,
    kind: String,
    value: String,
    start: Boundary,
    end: Boundary,
    evidence: Option<[u8; 16]>,
    line: Option<[u8; 16]>,
}

// Đọc cả dòng phụ và biên chưa xếp được để không bỏ sót khi chuyển hoặc hoàn tác.
const RELATION_SELECT:&str="SELECT state_id,context_id,relation_id,relation_kind,value,
start_mode,start_chapter_id,start_scene_id,start_anchor_id,start_binding_no,start_world_min,start_event_id,start_event_edge,
end_mode,end_chapter_id,end_scene_id,end_anchor_id,end_binding_no,end_world_min,end_event_id,end_event_edge,
evidence_id,line_id FROM moc_relation_states";
const OF_RELATIONS: &str = "WHERE relation_id IN (SELECT unhex(value) FROM json_each(?1))";

fn relation_ids(pairs: &[RelationDuplicate]) -> String {
    let ids: BTreeSet<_> = pairs.iter().flat_map(|p| [p.archived, p.kept]).collect();
    Value::from_iter(ids.into_iter().map(|id| id.simple().to_string())).to_string()
}

impl RelationState {
    fn read(r: &Row) -> rusqlite::Result<Self> {
        Ok(Self {
            id: Uuid::from_bytes(r.get(0)?),
            context: Uuid::from_bytes(r.get(1)?),
            relation: Uuid::from_bytes(r.get(2)?),
            kind: r.get(3)?,
            value: r.get(4)?,
            start: Boundary::read(r, 5)?,
            end: Boundary::read(r, 13)?,
            evidence: r.get(21)?,
            line: r.get(22)?,
        })
    }
    /// Đọc một lượt cho mọi cặp để số câu SQL không theo số cặp.
    fn load(
        tx: &Transaction,
        pairs: &[RelationDuplicate],
    ) -> Result<BTreeMap<(Uuid, Uuid), Vec<Self>>, AppError> {
        let mut q = tx.prepare(&format!(
            "{RELATION_SELECT} {OF_RELATIONS} ORDER BY state_id"
        ))?;
        let mut states = BTreeMap::<_, Vec<Self>>::new();
        for state in q.query_map([relation_ids(pairs)], Self::read)? {
            let state = state?;
            states
                .entry((state.context, state.relation))
                .or_default()
                .push(state);
        }
        Ok(states)
    }
    fn write(&self, tx: &Transaction) -> Result<(), AppError> {
        if tx.execute(
            "UPDATE moc_relation_states SET relation_id=? WHERE state_id=?",
            params![self.relation.as_bytes(), self.id.as_bytes()],
        )? != 1
        {
            return Err(AppError::new("conflict.state"));
        }
        Ok(())
    }
    fn period(&self, view: &View) -> Result<Period<'_>, AppError> {
        Ok(Period {
            row: self,
            value: serde_json::from_str(&self.value).map_err(|_| AppError::new("db.integrity"))?,
            start: self.start.index(view),
            end: self.end.index(view),
        })
    }
}

struct Period<'a> {
    row: &'a RelationState,
    value: Value,
    start: Option<u64>,
    end: Option<u64>,
}
impl Period<'_> {
    fn identical(&self, b: &Self) -> bool {
        self.row.line == b.row.line
            && self.value == b.value
            && (self.row.start == b.row.start || (self.start.is_some() && self.start == b.start))
            && (self.row.end == b.row.end || (self.end.is_some() && self.end == b.end))
    }
    fn conflicts(&self, b: &Self) -> bool {
        // Hai khoảng nửa mở chỉ chắc chắn rời nhau khi so được ít nhất một cặp cuối–đầu.
        let before =
            |a: &Self, b: &Self| a.end.zip(b.start).is_some_and(|(end, start)| end <= start);
        self.row.line == b.row.line && self.value != b.value && !before(self, b) && !before(b, self)
    }
}
