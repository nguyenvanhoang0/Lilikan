//! M3 · Quan hệ trực tiếp và vòng đời trong giao dịch N1.

use super::*;
use crate::{
    common::id::OpId,
    contracts::{timeline::v1::TimelineProvider, wiki::v1::WikiProvider},
    foundation::n1_vault::archive,
};
use rusqlite::Transaction;

use crate::contracts::wiki::v1::{Lifecycle, ProfileGetRequest, ResolveRequest};
use rusqlite::OptionalExtension;
mod coverage;
mod data;
mod graph;
pub(super) mod lists;
pub(super) mod merge;
mod reader;
mod shift;
mod transfer;
pub use data::{get_relation, list_relations};
use data::{load, read_span, store, uuid};
use graph::SpanSource;
pub use merge::RelationMerge;
pub use reader::RelationReader;
pub use shift::RelationsShift;
pub use transfer::*;

/// Biên tồn tại. Chương và cảnh cuối được tính trọn.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Bound {
    Chapter(Uuid),
    Scene(Uuid),
    World(f64),
    Unknown,
    Ongoing,
}

/// Thời gian của một khoảng. «Trước truyện» là dạng riêng để nơi đọc nào cũng phải xét,
/// không lẫn với khoảng chưa rõ cả hai đầu.
#[derive(Debug, Clone, PartialEq)]
pub enum Period {
    /// Đã kết thúc trước Chương đầu, không có hiệu lực ở Chương hay cảnh nào.
    BeforeStory,
    Between {
        start: Bound,
        end: Bound,
    },
}

/// Một khoảng tồn tại của quan hệ.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(try_from = "data::FlatSpan", into = "data::FlatSpan")]
pub struct Span {
    pub id: Uuid,
    pub period: Period,
    pub note: Option<String>,
    /// Vì sao kết thúc, theo `m03.relation.end_reason`. Trống là chấm dứt.
    pub end_reason: Option<String>,
}

/// Mã «một người qua đời» của `m03.relation.end_reason`.
const DEATH: &str = "death";

impl Span {
    /// Ghép từ dạng phẳng của kho và lệnh. Vừa «Trước truyện» vừa có biên trả input.invalid.
    pub fn from_parts(
        id: Uuid,
        before_story: bool,
        start: Bound,
        end: Bound,
        note: Option<String>,
        end_reason: Option<String>,
    ) -> Result<Self, AppError> {
        let period = if !before_story {
            Period::Between { start, end }
        } else if (&start, &end) == (&Bound::Unknown, &Bound::Unknown) {
            Period::BeforeStory
        } else {
            return Err(invalid("spans"));
        };
        Ok(Self {
            id,
            period,
            note,
            end_reason,
        })
    }
    /// Một trong hai người đã qua đời.
    fn by_death(&self) -> bool {
        self.end_reason.as_deref() == Some(DEATH)
    }
    fn between(&self) -> Option<(&Bound, &Bound)> {
        match &self.period {
            Period::BeforeStory => None,
            Period::Between { start, end } => Some((start, end)),
        }
    }
}

/// Dữ liệu nền. Khi tạo, id là op_id của lượt ghi.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Relation {
    pub id: Uuid,
    pub context: Uuid,
    pub type_id: Uuid,
    pub source: Uuid,
    pub target: Uuid,
    pub spans: Vec<Span>,
    pub note: Option<String>,
    pub variant: Option<String>,
    pub important: Option<bool>,
}

fn invalid(field: &str) -> AppError {
    invalid_fields([(field, "invalid")])
}

fn story_scope(tx: &Transaction, context: Uuid) -> Result<Option<Uuid>, AppError> {
    Ok(tx
        .query_row(
            "SELECT scope_id FROM contexts JOIN stories ON story_id=scope_id WHERE context_id=?1",
            [context.as_bytes()],
            |row| uuid(row, 0),
        )
        .optional()?)
}
fn scope_for(tx: &Transaction, context: Uuid) -> Result<(Uuid, bool), AppError> {
    let scope = story_scope(tx, context)?.ok_or_else(|| invalid("context_id"))?;
    Ok((scope, require_features(tx, scope)?))
}

fn check_object(
    tx: &Transaction,
    scope: Uuid,
    id: Uuid,
    kind: &str,
    field: &str,
) -> Result<(), AppError> {
    if !tx
        .prepare(
            "SELECT 1 FROM objects WHERE owner_scope_id=?1 AND object_id=?2 AND kind=?3
            AND presence='present' AND lifecycle='active'",
        )?
        .exists(params![scope.as_bytes(), id.as_bytes(), kind])?
    {
        return Err(invalid(field));
    }
    Ok(())
}

fn profile(
    tx: &Transaction,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    scope: Uuid,
    id: Uuid,
    field: &str,
    types: &[String],
) -> Result<Uuid, AppError> {
    check_object(tx, scope, id, "wiki_profile", field)?;
    let current = wiki.resolve(tx, ResolveRequest { id })?;
    check_object(tx, scope, current, "wiki_profile", field)?;
    let cards = wiki.profile_get(tx, ProfileGetRequest { ids: vec![current] })?;
    let card = cards
        .profiles
        .iter()
        .find(|p| p.id == current && p.lifecycle == Lifecycle::Active)
        .ok_or_else(|| invalid(field))?;
    if !types.is_empty() && !types.iter().any(|t| card.types.contains(t)) {
        return Err(invalid_fields([(field, "profile_type_mismatch")]));
    }
    Ok(current)
}

fn bounds(tx: &Transaction, scope: Uuid, world: bool, spans: &[Span]) -> Result<(), AppError> {
    let mut ids = std::collections::HashSet::new();
    for s in spans {
        if !ids.insert(s.id) {
            return Err(invalid("spans"));
        }
        let Some((start, end)) = s.between() else {
            continue;
        };
        // Còn tiếp thì chưa có lý do kết thúc; chưa rõ lúc kết thúc thì vẫn ghi được lý do.
        if *start == Bound::Ongoing || (*end == Bound::Ongoing && s.end_reason.is_some()) {
            return Err(invalid("spans"));
        }
        for b in [start, end] {
            match b {
                Bound::Chapter(id) => {
                    if !tx
                        .prepare("SELECT 1 FROM chapters WHERE story_id=?1 AND chapter_id=?2")?
                        .exists(params![scope.as_bytes(), id.as_bytes()])?
                    {
                        return Err(invalid("spans"));
                    }
                }
                Bound::Scene(id) => check_object(tx, scope, *id, "tl_scene", "spans")?,
                Bound::World(_) if !world => {
                    return Err(invalid_fields([("spans", "world_disabled")]));
                }
                Bound::World(t) if !t.is_finite() => return Err(invalid("spans")),
                _ => {}
            }
        }
        if let (Bound::World(a), Bound::World(b)) = (start, end)
            && a >= b
        {
            return Err(invalid("spans"));
        }
    }
    Ok(())
}

/// Lý do kết thúc phải có trong danh mục. Mã lạ đang có trong kho, do gói của bản app mới hơn mang
/// tới, thì được giữ.
fn known_reasons(spans: &[Span], stored: &[Span]) -> Result<(), AppError> {
    let known = &relation_codes()?.end_reason;
    let mut given = spans.iter().filter_map(|s| s.end_reason.as_ref());
    if given.any(|reason| {
        !known.contains(reason)
            && !stored
                .iter()
                .any(|old| old.end_reason.as_ref() == Some(reason))
    }) {
        return Err(invalid("spans"));
    }
    Ok(())
}

/// Đăng ký ID và ghi hàng quan hệ, chưa ghi khoảng.
fn insert_relation(
    tx: &Transaction,
    scope: Uuid,
    r: &Relation,
    now: UtcMs,
) -> Result<(), AppError> {
    create_object(tx, r.id, "rel_relation", Some(scope), now)?;
    tx.execute(
        "INSERT INTO rel_relations(context_id, relation_id, type_id, source_id,
            source_kind, target_id, target_kind, variant, scope_note, important,
            created_utc_ms) VALUES(?1, ?2, ?3, ?4, 'wiki_profile', ?5, 'wiki_profile',
            ?6, ?7, ?8, ?9)",
        params![
            r.context.as_bytes(),
            r.id.as_bytes(),
            r.type_id.as_bytes(),
            r.source.as_bytes(),
            r.target.as_bytes(),
            r.variant,
            r.note,
            r.important,
            now
        ],
    )?;
    Ok(())
}

/// Tạo cạnh và các khoảng nguyên tử. Gửi lại khác dữ liệu trả conflict.state.
pub fn create_relation(
    v: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    request: &Relation,
    now: UtcMs,
) -> Result<Uuid, AppError> {
    v.write(DbFile::Workspace, |tx| {
        let mut r = request.clone();
        let (scope, world) = scope_for(tx, r.context)?;
        // MHT-06: so ý định đã ghi trước khi áp cờ của loại mới hoặc gieo mẫu.
        if tx
            .prepare("SELECT 1 FROM objects WHERE object_id=?1")?
            .exists([r.id.as_bytes()])?
        {
            let conflict = || AppError::new("conflict.state");
            let old = load(tx, r.context, r.id).map_err(|e| {
                if e.code == "notfound.object" {
                    conflict()
                } else {
                    e
                }
            })?;
            for (id, stored) in [(&mut r.source, old.source), (&mut r.target, old.target)] {
                if *id != stored {
                    check_object(tx, scope, *id, "wiki_profile", "relation_id")
                        .map_err(|_| conflict())?;
                    *id = wiki.resolve(tx, ResolveRequest { id: *id })?;
                }
            }
            return if old == r { Ok(r.id) } else { Err(conflict()) };
        }
        catalog::seed(tx, scope, now)?;
        let rules = graph::rules(tx, scope, r.type_id)?;
        r.source = profile(tx, wiki, scope, r.source, "source_id", &rules.from)?;
        r.target = profile(tx, wiki, scope, r.target, "target_id", &rules.to)?;
        bounds(tx, scope, world, &r.spans)?;
        known_reasons(&r.spans, &[])?;
        if let Some(id) = graph::validate(tx, &r, &rules, SpanSource::Submitted)? {
            return Ok(id);
        }
        insert_relation(tx, scope, &r, now)?;
        store(tx, &r)?;
        shift::refresh(tx, None, r.context)?;
        Ok(r.id)
    })
}

/// Sửa biến thể, ghi chú và mức quan trọng. Không sửa hai đầu qua ca dùng này.
/// Đổi cha mẹ nuôi thành ruột khi đã đủ người thì trả input.invalid, không ghi.
pub fn edit_relation(v: &Vault, r: &Relation) -> Result<(), AppError> {
    edit_relation_seen(v, r, None)
}

/// Biến thể, ghi chú và mức quan trọng mà màn đọc được trước khi sửa.
#[derive(Debug, Clone, PartialEq)]
pub struct RelationDetails {
    pub variant: Option<String>,
    pub note: Option<String>,
    pub important: Option<bool>,
}
impl RelationDetails {
    fn of(r: &Relation) -> Self {
        Self {
            variant: r.variant.clone(),
            note: r.note.clone(),
            important: r.important,
        }
    }
}

/// Như `edit_relation`, thêm phép so với bản màn đang thấy. Kho đã bằng giá trị gửi lên thì thành
/// công, xét trước `seen` (MHT-06); khác `seen` trả conflict.stale.
pub fn edit_relation_seen(
    v: &Vault,
    r: &Relation,
    seen: Option<&RelationDetails>,
) -> Result<(), AppError> {
    v.write(DbFile::Workspace, |tx| {
        let (scope, _) = scope_for(tx, r.context)?;
        check_object(tx, scope, r.id, "rel_relation", "relation_id")?;
        let mut stored = load(tx, r.context, r.id)?;
        let current = RelationDetails::of(&stored);
        if current == RelationDetails::of(r) {
            return Ok(());
        }
        if seen.is_some_and(|seen| *seen != current) {
            return Err(AppError::new("conflict.stale"));
        }
        if stored.variant != r.variant {
            let mut rules = graph::rules(tx, scope, stored.type_id)?;
            // Chỉ xét khi cạnh bắt đầu chiếm chỗ: quan hệ vượt số từ lượt gộp hồ sơ vẫn sửa được.
            if !rules.counts(stored.variant.as_deref()) && rules.counts(r.variant.as_deref()) {
                stored.variant.clone_from(&r.variant);
                // Đổi biến thể không sinh vòng mới nên không để vòng có sẵn chặn lượt sửa.
                rules.acyclic = false;
                graph::validate(tx, &stored, &rules, SpanSource::Stored)?;
            }
        }
        if tx.execute(
            "UPDATE rel_relations SET variant=?3, scope_note=?4, important=?5 WHERE
            context_id=?1 AND relation_id=?2",
            params![
                r.context.as_bytes(),
                r.id.as_bytes(),
                r.variant,
                r.note,
                r.important
            ],
        )? == 0
        {
            return Err(AppError::new("notfound.object"));
        }
        shift::refresh(tx, None, r.context)
    })
}

fn validate_change(
    tx: &Transaction,
    r: &Relation,
    scope: Uuid,
    world: bool,
    source: SpanSource,
) -> Result<(), AppError> {
    bounds(tx, scope, world, &r.spans)?;
    let rules = graph::rules(tx, scope, r.type_id)?;
    if graph::validate(tx, r, &rules, source)?.is_some() {
        return Err(invalid("relation_id"));
    }
    Ok(())
}

/// Thêm, sửa hoặc bỏ khoảng bằng tập mới. Tập rỗng nghĩa là suốt Truyện.
pub fn replace_spans(v: &Vault, context: Uuid, id: Uuid, spans: &[Span]) -> Result<(), AppError> {
    replace_spans_seen(v, None, context, id, spans, None)
}

/// Hai tập khoảng như nhau, không kể thứ tự gửi.
fn same_spans(a: &[Span], b: &[Span]) -> bool {
    a.len() == b.len() && a.iter().all(|span| b.contains(span))
}

/// Như `replace_spans`, thêm phép so với tập màn đang thấy. Kho đã bằng tập gửi lên thì thành công,
/// xét trước `seen` (MHT-06); khác `seen` trả conflict.stale.
/// Lý do kết thúc ngoài danh mục trả input.invalid tại `spans`.
/// Có `timeline` thì việc dời mốc của biên cảnh cũng theo kịp lượt sửa.
pub fn replace_spans_seen(
    v: &Vault,
    timeline: Option<&dyn for<'a> TimelineProvider<Transaction<'a>>>,
    context: Uuid,
    id: Uuid,
    spans: &[Span],
    seen: Option<&[Span]>,
) -> Result<(), AppError> {
    v.write(DbFile::Workspace, |tx| {
        let (scope, world) = scope_for(tx, context)?;
        check_object(tx, scope, id, "rel_relation", "relation_id")?;
        let mut r = load(tx, context, id)?;
        if let Some(seen) = seen {
            if same_spans(&r.spans, spans) {
                return Ok(());
            }
            if !same_spans(&r.spans, seen) {
                return Err(AppError::new("conflict.stale"));
            }
        }
        known_reasons(spans, &r.spans)?;
        r.spans = spans.to_vec();
        validate_change(tx, &r, scope, world, SpanSource::Submitted)?;
        store(tx, &r)?;
        shift::refresh(tx, timeline, context)
    })
}

/// Lưu trữ hoặc khôi phục qua N1. Vi phạm khi khôi phục không sinh sự kiện.
pub fn set_archived(
    v: &Vault,
    context: Uuid,
    id: Uuid,
    op_id: OpId,
    archived: bool,
    now: UtcMs,
) -> Result<(), AppError> {
    if archived {
        remove_relation(v, context, op_id, id, &[], now)
    } else {
        restore_removed(v, context, op_id, id, now)
    }
}

/// Khôi phục cả lượt. Vi phạm trả input.invalid và quay lui cả sự kiện N1.
pub fn restore_removed(
    v: &Vault,
    context: Uuid,
    op_id: OpId,
    id: Uuid,
    now: UtcMs,
) -> Result<(), AppError> {
    v.write(DbFile::Workspace, |tx| {
        let (scope, world) = scope_for(tx, context)?;
        load(tx, context, id)?;
        let mut members = Vec::new();
        archive::restore(tx, &operation(op_id, id, now), |_, items| {
            members.extend(items.iter().map(|o| o.object_id));
            Ok(())
        })?;
        // Trước khi N1 đổi trạng thái, đồ thị chưa thấy các cạnh khác trong lượt.
        let restored = members
            .into_iter()
            .map(|item| load(tx, context, item))
            .collect::<Result<Vec<_>, _>>()?;
        removal::check_restored(tx, scope, &restored)?;
        for r in restored {
            check_object(tx, scope, r.source, "wiki_profile", "source_id")?;
            check_object(tx, scope, r.target, "wiki_profile", "target_id")?;
            validate_change(tx, &r, scope, world, SpanSource::Stored)?;
        }
        shift::refresh(tx, None, context)
    })
}

fn operation(op_id: OpId, root_object_id: Uuid, now: UtcMs) -> archive::ArchiveOperation<'static> {
    archive::ArchiveOperation {
        op_id,
        root_object_id,
        now,
        reason: None,
    }
}

mod places;
pub use places::*;
mod removal;
pub use removal::*;
mod family;
pub use family::*;
pub(super) mod overlaps;
pub use overlaps::overlapping_relations;
