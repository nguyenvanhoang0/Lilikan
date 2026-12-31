//! M7 · Dữ kiện theo mốc (mã phần `m07_moc` trong danh mục).
//!
//! Chủ của các bảng ghi ở `docs/phat-trien/sqlite/so_chu_so_huu.toml`. Đặc tả: `docs/quy-trinh/chi-duong.md`.

mod change;
mod history;
mod shift;
pub use shift::FactsShift;
mod merge;
mod package;
mod reader;
mod relations;
mod review_places;
pub use review_places::FactReviewPlaces;
mod storage;
pub use crate::contracts::facts::v1::Phase;
use crate::{
    common::{
        UtcMs,
        error::{AppError, FieldError},
        id::{ChapterId, ContextId, OpId, StoryId},
    },
    contracts::{
        timeline::v1::{NarrativeUnit, NarrativeUnitsRequest, TimelineProvider},
        wiki::v1::{Lifecycle, ProfileGetRequest, ResolveRequest, WikiProvider},
    },
    foundation::n6_framework::configuration::{ScopeTarget, read_scope_features},
};
pub use change::{FactChange, FactSnapshot, RowChange};
pub use history::{HistoryItem, history};
pub use merge::FactsMerge;
pub use package::FactPackageCodec;
pub use reader::FactsReader;
pub use relations::{
    RelationAt, RelationStatus, record_relation_from, record_relation_span, relations_at,
};
use rusqlite::{OptionalExtension, Transaction, params};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

/// Biên lưu theo ID. Ba chế độ ngoài phạm vi chỉ dùng để báo lỗi đầu vào.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Bound {
    Chapter(ChapterId),
    Scene(Uuid),
    Unknown,
    Ongoing,
    Anchor,
    World,
    Event,
}

/// Kết quả tra một thuộc tính đơn trị.
#[derive(Debug, PartialEq)]
pub enum Status {
    Value(Value),
    Undetermined(&'static str),
    Conflict,
    Empty,
}

/// Giữ đủ căn cứ kể cả khi gộp giá trị giống nhau.
#[derive(Debug, PartialEq)]
pub struct StateAt {
    pub status: Status,
    pub fact_ids: Vec<Uuid>,
}

/// Phạm vi một thuộc tính trong giao dịch của bên gọi.
pub struct Facts<'a, 'db> {
    pub tx: &'a Transaction<'db>,
    pub timeline: &'a dyn TimelineProvider<Transaction<'db>>,
    pub wiki: &'a dyn WikiProvider<Transaction<'db>>,
    pub context_id: ContextId,
    pub profile_id: Uuid,
    pub attribute_code: &'a str,
}

fn invalid(field: &str, reason: &str) -> AppError {
    let mut e = AppError::new("input.invalid");
    e.fields = Some(vec![FieldError {
        field: field.into(),
        reason_key: reason.into(),
    }]);
    e
}
fn missing() -> AppError {
    AppError::new("notfound.object")
}

struct View {
    profile: Uuid,
    units: Vec<NarrativeUnit>,
}

impl View {
    // Chương bắt đầu ở đơn vị đầu tiên. Cảnh chưa có bản văn chưa xếp được.
    fn index(&self, b: Bound) -> Option<u64> {
        self.units
            .iter()
            .find(|u| match b {
                Bound::Chapter(c) => u.chapter_id == Some(c),
                Bound::Scene(s) => u.chapter_id.is_some() && u.scene_id == Some(s),
                _ => false,
            })
            .map(|u| u.index.get())
    }
    fn required(&self, b: Bound, field: &str) -> Result<u64, AppError> {
        match b {
            Bound::Chapter(_) | Bound::Scene(_) => self.index(b).ok_or_else(missing),
            Bound::Unknown | Bound::Ongoing => Err(invalid(field, "invalid")),
            _ => Err(invalid(field, "mode_not_supported")),
        }
    }
    fn phase_index(&self, unit: Bound, phase: Phase) -> Result<u64, AppError> {
        let pos = self.required(unit, "unit_ref")?;
        Ok(match phase {
            Phase::Before => pos - 1,
            Phase::During => pos,
            Phase::After => pos + 1,
        })
    }
    fn last_unit(&self) -> Option<u64> {
        self.units.last().map(|u| u.index.get())
    }
}
/// Một giá trị theo mốc. Với giá trị của quan hệ, `subject` là ID quan hệ và
/// `attribute_code` trống.
struct Fact {
    subject: Uuid,
    attribute_code: String,
    id: Uuid,
    start: Bound,
    end: Bound,
    value: Value,
    removed_utc_ms: Option<UtcMs>,
}
enum Coverage {
    Outside,
    Certain,
    Possible(&'static str),
}

impl Fact {
    fn coverage(&self, v: &View, i: u64) -> Coverage {
        coverage_within(
            v.last_unit(),
            (self.start, v.index(self.start)),
            (self.end, v.index(self.end)),
            i,
        )
    }
}

// Dùng khi mốc tra có thể nằm sau đơn vị cuối: ở đó cả biên theo mạch kể đã mất cũng
// không thể phủ. Thời gian thế giới không theo mạch kể nên vẫn chưa xác định.
fn coverage_within(
    last_unit: Option<u64>,
    start: (Bound, Option<u64>),
    end: (Bound, Option<u64>),
    i: u64,
) -> Coverage {
    if matches!(end.0, Bound::Chapter(_) | Bound::Scene(_))
        && last_unit.is_some_and(|last| i > last)
    {
        return Coverage::Outside;
    }
    coverage_at(start, end, i)
}

// Hai đường đọc dùng chung quy tắc phủ sau khi quy biên về vị trí.
fn coverage_at(
    (start_mode, start): (Bound, Option<u64>),
    (end_mode, end): (Bound, Option<u64>),
    i: u64,
) -> Coverage {
    if start.is_some_and(|s| s > i) || end.is_some_and(|e| i >= e) {
        return Coverage::Outside;
    }
    let lost = |mode, index: Option<u64>| {
        index.is_none() && !matches!(mode, Bound::Unknown | Bound::Ongoing | Bound::World)
    };
    if lost(start_mode, start) || lost(end_mode, end) {
        return Coverage::Possible("boundary_missing");
    }
    // Chỉ khoảng tồn tại của quan hệ có biên này, chờ Lịch. Dữ kiện không đọc chế độ `world`.
    if start_mode == Bound::World || end_mode == Bound::World {
        return Coverage::Possible("world_time");
    }
    if start.is_none() || (end_mode == Bound::Unknown && start != Some(i)) {
        return Coverage::Possible("uncertain_boundary");
    }
    Coverage::Certain
}
impl Facts<'_, '_> {
    fn view(&self, writing: bool) -> Result<View, AppError> {
        View::read(
            self.tx,
            self.timeline,
            self.wiki,
            self.context_id,
            self.profile_id,
            Some(self.attribute_code),
            writing,
        )
    }
}

// Truyện của nhánh, sau khi kiểm công tắc và mã thuộc tính. Dùng chung cho mọi đường đọc và ghi.
fn readable_story(
    tx: &Transaction,
    context_id: ContextId,
    attribute_code: Option<&str>,
) -> Result<[u8; 16], AppError> {
    let story = tx
        .query_row(
            "SELECT scope_id FROM contexts WHERE context_id=?",
            [context_id.to_bytes()],
            |r| r.get::<_, [u8; 16]>(0),
        )
        .optional()?
        .ok_or_else(missing)?;
    let features = read_scope_features(tx, ScopeTarget::Story(StoryId::from_bytes(story)))?;
    if !features.get("wiki.time").is_some_and(|f| f.value) {
        return Err(AppError::new("module.off").with_detail("wiki.time"));
    }
    if let Some(code) = attribute_code {
        let code = code.as_bytes();
        if code.len() > 64
            || !code.first().is_some_and(u8::is_ascii_lowercase)
            || !code
                .iter()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'.'))
        {
            return Err(invalid("attribute_code", "invalid"));
        }
    }
    Ok(story)
}

fn narrative_units<'db>(
    tx: &Transaction<'db>,
    timeline: &dyn TimelineProvider<Transaction<'db>>,
    context_id: ContextId,
) -> Result<Vec<NarrativeUnit>, AppError> {
    timeline
        .narrative_units(
            tx,
            NarrativeUnitsRequest {
                context_id,
                from_chapter_id: None,
                to_chapter_id: None,
            },
        )
        .map_err(|e| {
            if e.code == "contract.provider_off" {
                AppError::new("module.off").with_detail("tl.lin")
            } else {
                e
            }
        })
}

impl View {
    fn read<'db>(
        tx: &Transaction<'db>,
        timeline: &dyn TimelineProvider<Transaction<'db>>,
        wiki: &dyn WikiProvider<Transaction<'db>>,
        context_id: ContextId,
        profile_id: Uuid,
        attribute_code: Option<&str>,
        writing: bool,
    ) -> Result<Self, AppError> {
        let story = readable_story(tx, context_id, attribute_code)?;
        let check = |id: Uuid, active: bool| -> Result<(), AppError> {
            tx.query_row(
                "SELECT 1 FROM objects
                 WHERE object_id=? AND kind='wiki_profile' AND owner_scope_id=?
                   AND presence='present' AND lifecycle!='purged_stub'
                   AND (NOT ? OR lifecycle='active')",
                params![id.as_bytes(), story, active],
                |_| Ok(()),
            )
            .optional()?
            .ok_or_else(missing)
        };
        check(profile_id, false)?;
        let profile = wiki.resolve(tx, ResolveRequest { id: profile_id })?;
        check(profile, writing)?;
        let found = wiki.profile_get(tx, ProfileGetRequest { ids: vec![profile] })?;
        if !found
            .profiles
            .iter()
            .any(|p| p.id == profile && (!writing || p.lifecycle == Lifecycle::Active))
        {
            return Err(missing());
        }
        let units = narrative_units(tx, timeline, context_id)?;
        Ok(View { profile, units })
    }
}

impl StateAt {
    // Tra tại mốc và tìm theo khoảng cùng chọn kết quả ở đây. Bản ghi vào theo thứ tự ID.
    fn pick<'f>(facts: impl Iterator<Item = (&'f Fact, Coverage)>) -> Self {
        let mut fact_ids = Vec::new();
        let mut value = None;
        let mut conflict = false;
        let mut reason = None;
        for (fact, coverage) in facts {
            match coverage {
                Coverage::Outside => continue,
                Coverage::Possible(r) => {
                    reason.get_or_insert(r);
                }
                Coverage::Certain if fact.value.is_null() => {
                    reason.get_or_insert("author_undecided");
                }
                Coverage::Certain => {
                    if value.is_some_and(|prev| prev != &fact.value) {
                        conflict = true
                    }
                    value = Some(&fact.value)
                }
            }
            fact_ids.push(fact.id)
        }
        let status = if conflict {
            Status::Conflict
        } else if let Some(r) = reason {
            Status::Undetermined(r)
        } else {
            value.map_or(Status::Empty, |v| Status::Value(v.clone()))
        };
        Self { status, fact_ids }
    }
}

impl Facts<'_, '_> {
    /// Tra theo thứ tự hiện tại. Lỗi phạm vi và tính năng theo P-M47, mốc thiếu trả notfound.object.
    pub fn state_at(&self, unit: Bound, phase: Phase) -> Result<StateAt, AppError> {
        let v = self.view(false)?;
        let i = v.phase_index(unit, phase)?;
        let facts = self.load(v.profile)?;
        Ok(StateAt::pick(
            facts.iter().map(|fact| (fact, fact.coverage(&v, i))),
        ))
    }
}

#[cfg(test)]
mod tests;
