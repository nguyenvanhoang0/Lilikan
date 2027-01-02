//! M3 chuyển đầu trước, rồi kiểm trên đồ thị cuối cùng, không phụ thuộc wiki.rel.
use super::*;
use crate::common::id::ContextId;
use crate::contracts::profile_merge::{
    MergePart, MergeSurvey, ProfileMerge, ProfileMergeHook, RelationDuplicate, ReviewItem,
    ReviewKind, held_kinds,
};
use crate::foundation::n2_library::review::{
    SavedReview, ShiftSubject, closed_since, move_shift_review, relation_shift_reviews,
    reopen_closed, restore_shift_review,
};
use crate::modules::m03_rel::{
    package::{copied_row, copied_span},
    skills::can_learn,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

mod survey;

/// Đọc nhãn hồ sơ qua Wiki ngay trong giao dịch của bên gọi.
pub struct RelationMerge<'a>(pub &'a dyn for<'db> WikiProvider<Transaction<'db>>);

/// Xếp theo ID, không gom theo loại.
type Reviews = BTreeMap<Uuid, ReviewKind>;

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

/// Mã lượt N1 của một bước trong lượt gộp, tính lại được từ nhật ký gộp.
fn step(merge: Uuid, id: Uuid, action: &str) -> OpId {
    let hash = Sha256::new()
        .chain_update(merge.as_bytes())
        .chain_update(action)
        .chain_update(id.as_bytes())
        .finalize();
    let mut bytes = [0; 16];
    bytes.copy_from_slice(&hash[..16]);
    OpId(Uuid::from_bytes(bytes))
}

/// Mã lượt cất một cạnh tự trỏ hoặc trùng của lượt gộp `merge`.
pub(super) fn archive_step(merge: Uuid, id: Uuid) -> OpId {
    step(merge, id, "archive")
}

fn operation(op: &ProfileMerge, id: Uuid, action: &str) -> archive::ArchiveOperation<'static> {
    archive::ArchiveOperation {
        op_id: step(op.op_id.0, id, action),
        root_object_id: id,
        reason: None,
        now: op.now,
    }
}

fn same_periods(a: &[Span], b: &[Span]) -> bool {
    let subset = |x: &[Span], y: &[Span]| {
        x.iter().all(|s| {
            y.iter()
                .any(|t| (&s.period, &s.end_reason) == (&t.period, &t.end_reason))
        })
    };
    subset(a, b) && subset(b, a)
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

// Ảnh sau gộp gồm cả các cột của dữ liệu cũ. Không dùng vị trí kể vì nó có thể đổi.
// `only_here` thiếu ở nhật ký ghi trước P-G48, khi mọi hàng đều là hàng thường.
#[derive(Serialize, Deserialize, PartialEq)]
struct HoldingImage {
    id: Uuid,
    context: Uuid,
    system: Uuid,
    rank: Option<String>,
    sub_no: Option<i64>,
    holder: Uuid,
    kind: String,
    mode: String,
    chapter: Option<Uuid>,
    scene: Option<Uuid>,
    world: Option<f64>,
    #[serde(default)]
    only_here: bool,
}

#[derive(Serialize, Deserialize, PartialEq)]
struct LearnedImage {
    id: Uuid,
    context: Uuid,
    tree: Uuid,
    node: String,
    learner: Uuid,
    kind: String,
    mode: String,
    chapter: Option<Uuid>,
    scene: Option<Uuid>,
    world: Option<f64>,
    lost: bool,
    #[serde(default)]
    only_here: bool,
}

// `learned` thiếu ở nhật ký ghi trước P-M55, `reviews` thiếu ở nhật ký ghi trước P-G13.
#[derive(Serialize, Deserialize)]
struct MergeLog {
    relations: Vec<Change>,
    holdings: Vec<HoldingImage>,
    #[serde(default)]
    learned: Vec<LearnedImage>,
    /// Việc dời mốc đã chuyển sang hồ sơ đích, để hoàn tác trả đúng các việc đó.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    reviews: Vec<Uuid>,
    /// Việc mà lượt gộp làm hết lý do, như việc của quan hệ trùng bị cất.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    closed_reviews: Vec<SavedReview>,
}

/// Các ngữ cảnh có quan hệ trong lượt gộp, mỗi ngữ cảnh một lần.
fn contexts(changes: &[Change]) -> BTreeSet<Uuid> {
    changes.iter().map(|change| change.after.context).collect()
}

/// Đổi ID trong phần nhật ký đi theo bản sao. Chỉ giữ hàng đã được chép, vì hàng khác vẫn thuộc
/// hồ sơ gốc. Không còn hàng nào thì cả phần không đi theo.
pub(in crate::modules::m03_rel) fn remap_log(
    log: &Value,
    ids: &dyn Fn(Uuid) -> Option<Uuid>,
) -> Result<Option<Value>, serde_json::Error> {
    let MergeLog {
        relations,
        holdings,
        learned,
        // Việc ở hàng đợi không đi theo bản sao.
        reviews: _,
        closed_reviews: _,
    } = parse_log(log)?;
    let moved = |id: Uuid| ids(id).unwrap_or(id);
    let copied = |owner: Uuid, holder: Uuid, key: &str, row: Uuid| {
        let (new_owner, new_holder) = (ids(owner), ids(holder));
        (new_owner.is_some() || new_holder.is_some())
            .then(|| copied_row(new_owner, new_holder.unwrap_or(holder), key, row))
    };
    let bound = |b: Bound| match b {
        Bound::Chapter(id) => Bound::Chapter(moved(id)),
        Bound::Scene(id) => Bound::Scene(moved(id)),
        other => other,
    };
    let relations: Vec<_> = relations
        .into_iter()
        .filter_map(|mut change| {
            let r = &mut change.after;
            r.id = ids(r.id)?;
            for id in [
                &mut r.context,
                &mut r.type_id,
                &mut r.source,
                &mut r.target,
                &mut change.source,
                &mut change.target,
            ] {
                *id = moved(*id);
            }
            for span in &mut r.spans {
                span.id = copied_span(r.id, span.id);
                if let Period::Between { start, end } = &mut span.period {
                    for b in [start, end] {
                        *b = bound(std::mem::replace(b, Bound::Unknown));
                    }
                }
            }
            // Nhật ký giữ khoảng theo thứ tự ID để so khi hoàn tác.
            r.spans.sort_by_key(|span| span.id);
            Some(change)
        })
        .collect();
    let holdings: Vec<_> = holdings
        .into_iter()
        .filter_map(|mut image| {
            // N1 không biết ID lồng trong danh sách của người giữ, nên tính lại như lúc nạp.
            image.id = copied(image.system, image.holder, "holding_id", image.id)?;
            image.context = moved(image.context);
            image.system = moved(image.system);
            image.holder = moved(image.holder);
            image.chapter = image.chapter.map(moved);
            image.scene = image.scene.map(moved);
            Some(image)
        })
        .collect();
    let learned: Vec<_> = learned
        .into_iter()
        .filter_map(|mut image| {
            image.id = copied(image.tree, image.learner, "learn_id", image.id)?;
            image.context = moved(image.context);
            image.tree = moved(image.tree);
            image.learner = moved(image.learner);
            image.chapter = image.chapter.map(moved);
            image.scene = image.scene.map(moved);
            Some(image)
        })
        .collect();
    if !holdings.is_empty() || !learned.is_empty() {
        serde_json::to_value(MergeLog {
            relations,
            holdings,
            learned,
            reviews: vec![],
            closed_reviews: vec![],
        })
        .map(Some)
    } else if relations.is_empty() {
        Ok(None)
    } else {
        serde_json::to_value(relations).map(Some)
    }
}

// Nhật ký P-M57 chỉ là mảng quan hệ. Lượt gộp không đụng M3 ghi `null`.
fn parse_log(log: &Value) -> Result<MergeLog, serde_json::Error> {
    if log.is_object() {
        return serde_json::from_value(log.clone());
    }
    Ok(MergeLog {
        relations: serde_json::from_value::<Option<_>>(log.clone())?.unwrap_or_default(),
        holdings: Vec::new(),
        learned: Vec::new(),
        reviews: Vec::new(),
        closed_reviews: Vec::new(),
    })
}

fn holding_image(tx: &Transaction, id: Uuid) -> Result<HoldingImage, AppError> {
    tx.query_row(
        "SELECT context_id,system_id,rank_id,sub_no,holder_id,holder_kind,
                from_mode,from_chapter_id,from_scene_id,from_world_min,only_here
         FROM rel_rank_holdings WHERE holding_id=?",
        [id.as_bytes()],
        |r| {
            Ok(HoldingImage {
                id,
                context: uuid(r, 0)?,
                system: uuid(r, 1)?,
                rank: r.get(2)?,
                sub_no: r.get(3)?,
                holder: uuid(r, 4)?,
                kind: r.get(5)?,
                mode: r.get(6)?,
                chapter: r.get::<_, Option<[u8; 16]>>(7)?.map(Uuid::from_bytes),
                scene: r.get::<_, Option<[u8; 16]>>(8)?.map(Uuid::from_bytes),
                world: r.get(9)?,
                only_here: r.get(10)?,
            })
        },
    )
    .optional()?
    .ok_or_else(conflict)
}

fn learned_image(tx: &Transaction, id: Uuid) -> Result<LearnedImage, AppError> {
    tx.query_row(
        "SELECT context_id,tree_id,node_id,learner_id,learner_kind,
                from_mode,from_chapter_id,from_scene_id,from_world_min,lost,only_here
         FROM rel_skill_learned WHERE learn_id=?",
        [id.as_bytes()],
        |r| {
            Ok(LearnedImage {
                id,
                context: uuid(r, 0)?,
                tree: uuid(r, 1)?,
                node: r.get(2)?,
                learner: uuid(r, 3)?,
                kind: r.get(4)?,
                mode: r.get(5)?,
                chapter: r.get::<_, Option<[u8; 16]>>(6)?.map(Uuid::from_bytes),
                scene: r.get::<_, Option<[u8; 16]>>(7)?.map(Uuid::from_bytes),
                world: r.get(8)?,
                lost: r.get(9)?,
                only_here: r.get(10)?,
            })
        },
    )
    .optional()?
    .ok_or_else(conflict)
}

const MOVE_HOLDING: &str =
    "UPDATE rel_rank_holdings SET holder_id=? WHERE holding_id=? AND holder_id=?";
const MOVE_LEARNED: &str =
    "UPDATE rel_skill_learned SET learner_id=? WHERE learn_id=? AND learner_id=?";

// Chỉ mục duy nhất của 0008 so đúng mốc và cờ trong từng nhánh, hệ hoặc kỹ năng. Khi trùng,
// SQLite hủy riêng câu UPDATE, giữ cả hai hàng để đối chiếu hoặc hoàn tác.
fn move_row(tx: &Transaction, sql: &str, id: Uuid, from: Uuid, to: Uuid) -> Result<bool, AppError> {
    match tx.execute(sql, params![to.as_bytes(), id.as_bytes(), from.as_bytes()]) {
        Ok(1) => Ok(true),
        Ok(_) => Err(conflict()),
        Err(rusqlite::Error::SqliteFailure(e, _))
            if e.extended_code == rusqlite::ffi::SQLITE_CONSTRAINT_UNIQUE =>
        {
            Ok(false)
        }
        Err(e) => Err(e.into()),
    }
}

fn merge_holdings(
    tx: &Transaction,
    op: &ProfileMerge,
    review: &mut Reviews,
) -> Result<Vec<HoldingImage>, AppError> {
    let ids = tx.prepare(
        "SELECT holding_id FROM rel_rank_holdings WHERE holder_id=? AND holder_kind='wiki_profile'
         ORDER BY holding_id",
    )?.query_map([op.source.as_bytes()], |row| uuid(row,0))?.collect::<Result<Vec<_>,_>>()?;
    let mut moved = Vec::new();
    for id in ids {
        if move_row(tx, MOVE_HOLDING, id, op.source, op.destination)? {
            moved.push(holding_image(tx, id)?);
        } else {
            review.insert(id, ReviewKind::RankHolding);
        }
    }
    Ok(moved)
}

fn learned_ids(tx: &Transaction, learner: Uuid) -> Result<Vec<Uuid>, AppError> {
    Ok(tx
        .prepare(
            "SELECT learn_id FROM rel_skill_learned WHERE learner_id=? AND learner_kind='wiki_profile'
             ORDER BY learn_id",
        )?
        .query_map([learner.as_bytes()], |row| uuid(row, 0))?
        .collect::<Result<_, _>>()?)
}

// Đích không học được kỹ năng thì mọi hàng ở lại nguồn chờ tác giả xem (P-M55 bất biến 8).
fn merge_learned(
    tx: &Transaction,
    op: &ProfileMerge,
    ids: Vec<Uuid>,
    types: &[String],
    review: &mut Reviews,
) -> Result<Vec<LearnedImage>, AppError> {
    let allowed = can_learn(types);
    let mut moved = Vec::new();
    for id in ids {
        if allowed && move_row(tx, MOVE_LEARNED, id, op.source, op.destination)? {
            moved.push(learned_image(tx, id)?);
        } else {
            review.insert(id, ReviewKind::SkillLearned);
        }
    }
    Ok(moved)
}

impl ProfileMergeHook for RelationMerge<'_> {
    fn part(&self) -> &'static str {
        "m03_rel"
    }
    fn survey(
        &self,
        tx: &Transaction,
        source: Uuid,
        destination: Uuid,
        survey: &mut MergeSurvey,
    ) -> Result<(), AppError> {
        self.survey_all(tx, source, destination, survey)
    }
    fn holdings(&self, tx: &Transaction, profile: Uuid) -> Result<Vec<&'static str>, AppError> {
        held_kinds(
            tx,
            profile,
            &[
                (
                    "relations",
                    "SELECT 1 FROM rel_relations JOIN objects ON object_id=relation_id
                     WHERE (source_id=?1 OR target_id=?1) AND presence='present'
                     AND lifecycle IN ('active','archived')",
                ),
                (
                    "rank_holdings",
                    "SELECT 1 FROM rel_rank_holdings
                     WHERE holder_id=?1 AND holder_kind='wiki_profile'",
                ),
                (
                    "learned_skills",
                    "SELECT 1 FROM rel_skill_learned
                     WHERE learner_id=?1 AND learner_kind='wiki_profile'",
                ),
            ],
        )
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
        let mut review = Reviews::new();
        let holdings = merge_holdings(tx, op, &mut review)?;
        let learned = learned_ids(tx, op.source)?;
        let types = if keys.is_empty() && learned.is_empty() {
            Vec::new()
        } else {
            self.0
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
                .types
        };
        let learned = merge_learned(tx, op, learned, &types, &mut review)?;
        let mut changes = vec![];
        let mut reviews = vec![];
        let mut archived_ids = BTreeSet::new();
        // Tính trước khi đổi đầu quan hệ nào, để xem trước và gộp dùng cùng một ảnh.
        let duplicates = survey::fold(tx, op.source, op.destination)?.duplicates;
        let folded: BTreeSet<_> = duplicates.iter().map(|d| (d.context, d.archived)).collect();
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
            let subject = ShiftSubject::Relation { id, was_gap: false };
            reviews.extend(move_shift_review(tx, subject, op.source, op.destination)?);
            if !was_archived {
                let ends = r.source == r.target || folded.contains(&(context, id));
                if ends && archived_ids.insert(id) {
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
                    review.insert(r.id, ReviewKind::Relation);
                }
            }
        }
        // Quan hệ trùng bị cất có thể là lý do của việc khác, nên xét cả ngữ cảnh.
        let mut closed_reviews = vec![];
        for context in contexts(&changes) {
            let known = relation_shift_reviews(tx, ContextId(context))?;
            shift::refresh(tx, None, context)?;
            let saved = known.into_iter().map(|r| r.saved).collect();
            closed_reviews.extend(closed_since(tx, saved)?);
        }
        // Giữ nguyên dạng nhật ký P-M57 nếu chỉ có quan hệ.
        let log = if !holdings.is_empty()
            || !learned.is_empty()
            || !reviews.is_empty()
            || !closed_reviews.is_empty()
        {
            serde_json::to_value(MergeLog {
                relations: changes,
                holdings,
                learned,
                reviews,
                closed_reviews,
            })
        } else if changes.is_empty() {
            Ok(Value::Null)
        } else {
            serde_json::to_value(changes)
        }
        .map_err(|_| AppError::new("internal.bug"))?;
        Ok(MergePart {
            duplicates,
            log,
            needs_review: review
                .into_iter()
                .map(|(id, kind)| ReviewItem { kind, id })
                .collect(),
        })
    }
    fn review_kind(&self, tx: &Transaction, id: Uuid) -> Result<Option<ReviewKind>, AppError> {
        for (kind, sql) in [
            (
                ReviewKind::Relation,
                "SELECT 1 FROM rel_relations WHERE relation_id=?",
            ),
            (
                ReviewKind::RankHolding,
                "SELECT 1 FROM rel_rank_holdings WHERE holding_id=?",
            ),
            (
                ReviewKind::SkillLearned,
                "SELECT 1 FROM rel_skill_learned WHERE learn_id=?",
            ),
        ] {
            if tx.prepare(sql)?.exists([id.as_bytes()])? {
                return Ok(Some(kind));
            }
        }
        Ok(None)
    }
    fn undo(&self, tx: &Transaction, op: &ProfileMerge, log: &Value) -> Result<(), AppError> {
        let MergeLog {
            relations: changes,
            holdings,
            learned,
            reviews,
            closed_reviews,
        } = parse_log(log).map_err(|_| conflict())?;
        let contexts = contexts(&changes);
        for image in &holdings {
            if image.holder != op.destination || holding_image(tx, image.id)? != *image {
                return Err(conflict());
            }
        }
        for image in holdings {
            if !move_row(tx, MOVE_HOLDING, image.id, op.destination, op.source)? {
                return Err(conflict());
            }
        }
        for image in &learned {
            if image.learner != op.destination || learned_image(tx, image.id)? != *image {
                return Err(conflict());
            }
        }
        for image in learned {
            if !move_row(tx, MOVE_LEARNED, image.id, op.destination, op.source)? {
                return Err(conflict());
            }
        }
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
        for item in reviews {
            restore_shift_review(tx, item, op.source)?;
        }
        for review in &closed_reviews {
            reopen_closed(tx, review)?;
        }
        // Mạch kể có thể đã đổi từ lúc gộp: lý do đã hết thì việc đóng lại.
        for context in contexts {
            shift::refresh(tx, None, context)?;
        }
        Ok(())
    }
}
