//! Hợp đồng IPC của Quan hệ, loại quan hệ, cây gia đình, nơi chốn (P-E36), cấp bậc và cây kỹ năng
//! (P-E62). Giữ nguyên lỗi của M3; mọi lệnh đọc chạy trong giao dịch chỉ đọc nên dùng được ở kho
//! chỉ đọc, và vẫn đọc khi tắt Quan hệ. Tắt Wiki thì lệnh cần tên hồ sơ trả
//! `contract.provider_off`.
use super::{
    Bound, CreateRelationType, PathStep, Period, Relation, RelationDetails, RemovalMode, Role,
    Span, Term, UtcMs, direct::lists, invalid_fields,
};
use crate::{
    common::{
        error::AppError,
        id::{ChapterId, ContextId, OpId, StoryId},
    },
    contracts::{
        profile_merge::ProfileMergeLog,
        timeline::v1::TimelineProvider,
        wiki::v1::{Lifecycle, ProfileGetRequest, WikiProvider},
    },
    foundation::n1_vault::storage::{DbFile, Vault},
};
use rusqlite::Transaction;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap};
use ts_rs::TS;
use uuid::Uuid;

mod ranks;
mod read_models;
mod relations;
mod skills;
mod types;
pub use ranks::*;
pub use read_models::*;
pub use relations::*;
pub use skills::*;
pub use types::*;

/// Hồ sơ hiện hành sau gộp, kèm tên để màn không phải gọi thêm.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelProfile {
    /// ID hiện hành.
    pub profile_id: Uuid,
    /// Tên, trống khi hồ sơ đã xóa vĩnh viễn.
    pub title: Option<String>,
    /// Hồ sơ đang ở Lưu trữ.
    pub archived: bool,
}

/// Biên của một khoảng. Chương và cảnh cuối được tính trọn.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "mode", rename_all = "snake_case")]
pub enum RelBound {
    /// Ở một Chương.
    Chapter { chapter_id: Uuid },
    /// Ở một cảnh.
    Scene { scene_id: Uuid },
    /// Ở một phút thế giới.
    World { world_min: f64 },
    /// Chưa rõ.
    Unknown,
    /// Còn tiếp, chỉ dùng cho biên cuối.
    Ongoing,
}

impl From<Bound> for RelBound {
    fn from(bound: Bound) -> Self {
        match bound {
            Bound::Chapter(chapter_id) => Self::Chapter { chapter_id },
            Bound::Scene(scene_id) => Self::Scene { scene_id },
            Bound::World(world_min) => Self::World { world_min },
            Bound::Unknown => Self::Unknown,
            Bound::Ongoing => Self::Ongoing,
        }
    }
}

impl From<RelBound> for Bound {
    fn from(bound: RelBound) -> Self {
        match bound {
            RelBound::Chapter { chapter_id } => Self::Chapter(chapter_id),
            RelBound::Scene { scene_id } => Self::Scene(scene_id),
            RelBound::World { world_min } => Self::World(world_min),
            RelBound::Unknown => Self::Unknown,
            RelBound::Ongoing => Self::Ongoing,
        }
    }
}

/// Một khoảng tồn tại. Danh sách khoảng rỗng là suốt Truyện.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelSpan {
    /// ID khoảng, màn tự đặt khi thêm.
    pub span_id: Uuid,
    /// Đã kết thúc trước Chương đầu; khi đó hai biên là `unknown`.
    pub before_story: bool,
    /// Biên đầu.
    pub start: RelBound,
    /// Biên cuối.
    pub end: RelBound,
    /// Ghi chú.
    pub note: Option<String>,
    /// Vì sao kết thúc: `death` là một người qua đời; vắng là chấm dứt, hoặc chưa kết thúc.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub end_reason: Option<String>,
}

impl From<Span> for RelSpan {
    fn from(span: Span) -> Self {
        let (before_story, start, end) = match span.period {
            Period::BeforeStory => (true, Bound::Unknown, Bound::Unknown),
            Period::Between { start, end } => (false, start, end),
        };
        Self {
            span_id: span.id,
            before_story,
            start: start.into(),
            end: end.into(),
            note: span.note,
            end_reason: span.end_reason,
        }
    }
}

/// Khoảng của lõi. Vừa «Trước truyện» vừa có biên trả `input.invalid` tại `spans`.
fn core_spans(spans: Vec<RelSpan>) -> Result<Vec<Span>, AppError> {
    let core = |s: RelSpan| {
        Span::from_parts(
            s.span_id,
            s.before_story,
            s.start.into(),
            s.end.into(),
            s.note,
            s.end_reason,
        )
    };
    spans.into_iter().map(core).collect()
}

/// Trọn một quan hệ, đọc từ đầu nào cũng như nhau.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelRelation {
    /// ID quan hệ.
    pub relation_id: Uuid,
    /// Ngữ cảnh.
    pub context_id: ContextId,
    /// ID loại.
    pub type_id: Uuid,
    /// Mã loại mẫu, trống khi là loại tự đặt.
    pub type_code: Option<String>,
    /// Tên loại, đọc từ nguồn tới đích.
    pub type_name: String,
    /// Tên nghịch, đọc từ đích về nguồn.
    pub inverse_name: Option<String>,
    /// Loại có hướng.
    pub directed: bool,
    /// Đầu nguồn.
    pub source: RelProfile,
    /// Đầu đích.
    pub target: RelProfile,
    /// Biến thể.
    pub variant: Option<String>,
    /// Ghi chú.
    pub note: Option<String>,
    /// Mức quan trọng đặt riêng, trống là theo loại.
    pub important: Option<bool>,
    /// Các khoảng tồn tại.
    pub spans: Vec<RelSpan>,
}

/// Tên và ID hiện hành của một tập hồ sơ, hỏi Wiki theo lô 500 ID.
struct Names(HashMap<Uuid, RelProfile>);

impl Names {
    fn read<'a>(
        tx: &Transaction<'a>,
        wiki: &impl WikiProvider<Transaction<'a>>,
        ids: impl IntoIterator<Item = Uuid>,
    ) -> Result<Self, AppError> {
        let ids: Vec<_> = ids
            .into_iter()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let mut names = HashMap::new();
        for chunk in ids.chunks(lists::BATCH) {
            let request = ProfileGetRequest {
                ids: chunk.to_vec(),
            };
            for card in wiki.profile_get(tx, request)?.profiles {
                let profile = RelProfile {
                    profile_id: card.id,
                    title: Some(card.title),
                    archived: card.lifecycle == Lifecycle::Archived,
                };
                names.insert(card.redirected_from.unwrap_or(card.id), profile);
            }
        }
        Ok(Self(names))
    }

    fn get(&self, id: Uuid) -> RelProfile {
        self.0.get(&id).cloned().unwrap_or(RelProfile {
            profile_id: id,
            title: None,
            archived: false,
        })
    }
}

/// Ghép tên loại và tên hai đầu vào các quan hệ của lõi, giữ thứ tự.
fn describe<'a>(
    tx: &Transaction<'a>,
    wiki: &impl WikiProvider<Transaction<'a>>,
    relations: Vec<Relation>,
) -> Result<Vec<RelRelation>, AppError> {
    let types: BTreeSet<_> = relations.iter().map(|r| r.type_id).collect();
    let types = lists::types_by_ids(tx, &types.into_iter().collect::<Vec<_>>())?;
    let names = Names::read(
        tx,
        wiki,
        relations.iter().flat_map(|r| [r.source, r.target]),
    )?;
    relations
        .into_iter()
        .map(|r| {
            let kind = types.get(&r.type_id).ok_or_else(|| {
                AppError::new("db.integrity").with_detail("Missing relation type")
            })?;
            Ok(RelRelation {
                relation_id: r.id,
                context_id: ContextId(r.context),
                type_id: r.type_id,
                type_code: kind.code.clone(),
                type_name: kind.spec.name.clone(),
                inverse_name: kind.spec.inverse_name.clone(),
                directed: kind.spec.directed,
                source: names.get(r.source),
                target: names.get(r.target),
                variant: r.variant,
                note: r.note,
                important: r.important,
                spans: r.spans.into_iter().map(Into::into).collect(),
            })
        })
        .collect()
}

/// Như `describe`, đọc theo ID.
fn describe_ids<'a>(
    tx: &Transaction<'a>,
    wiki: &impl WikiProvider<Transaction<'a>>,
    context: Uuid,
    ids: &[Uuid],
) -> Result<Vec<RelRelation>, AppError> {
    describe(tx, wiki, lists::relations_by_ids(tx, context, ids)?)
}
