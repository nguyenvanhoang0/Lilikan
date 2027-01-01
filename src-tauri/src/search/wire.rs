//! Dạng JSON của ba lệnh đọc Tìm kiếm (P-B29).

use std::num::NonZeroU32;

use lilikan_core::{
    common::id::{ContextId, DocId, VolumeId},
    foundation::{
        n3_editor::EdDocOpenRes,
        n5_search::{
            ResolvedSearchTarget, SearchCounts, SearchDocKind, SearchHit,
            SearchQueryReq as CoreQuery, SearchScope as CoreScope, SearchSources, SearchStatus,
            SearchTargetPosition as CorePosition, SearchTargetStatus as CoreStatus,
            SearchTargetVersion as CoreVersion,
        },
    },
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Phạm vi N5 được chọn trên màn Tìm kiếm.
#[derive(Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(tag = "kind", rename_all = "snake_case")]
enum SearchScope {
    Context {
        context_id: ContextId,
    },
    Volume {
        context_id: ContextId,
        volume_id: VolumeId,
    },
    Doc {
        context_id: ContextId,
        doc_id: DocId,
    },
}

impl From<SearchScope> for CoreScope {
    fn from(scope: SearchScope) -> Self {
        match scope {
            SearchScope::Context { context_id } => Self::Context(context_id),
            SearchScope::Volume {
                context_id,
                volume_id,
            } => Self::Volume(context_id, volume_id),
            SearchScope::Doc { context_id, doc_id } => Self::Doc(context_id, doc_id),
        }
    }
}

/// Truy vấn, cùng giới hạn số hit trả về và bộ lọc loại bản thảo.
#[derive(Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct SearchQueryReq {
    query: String,
    scope: SearchScope,
    limit: NonZeroU32,
    doc_kinds: Option<Vec<SearchDocKind>>,
    /// Vắng thì tìm mọi nguồn.
    source_parts: Option<Vec<String>>,
}

impl SearchQueryReq {
    pub(super) fn with_query<T>(self, read: impl FnOnce(CoreQuery<'_>) -> T) -> T {
        read(CoreQuery {
            query: &self.query,
            scope: self.scope.into(),
            limit: self.limit,
            doc_kinds: self.doc_kinds,
            sources: self.source_parts.map(|parts| SearchSources {
                parts,
                docs: Vec::new(),
            }),
        })
    }
}

/// Vị trí tô sáng là cặp đầu–cuối UTF-16 trên đoạn gốc.
#[derive(Deserialize, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct SearchResultHit {
    source_part: String,
    source_kind: String,
    source_id: Uuid,
    context_id: ContextId,
    revision_id: Option<Uuid>,
    segment_key: String,
    excerpt: String,
    match_utf16: Option<[usize; 2]>,
    title: Option<String>,
    volume_title: Option<String>,
    chapter_title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    language_tag: Option<String>,
}

impl From<SearchHit> for SearchResultHit {
    fn from(hit: SearchHit) -> Self {
        Self {
            source_part: hit.source_part,
            source_kind: hit.source_kind,
            source_id: hit.source_id,
            context_id: hit.context_id,
            revision_id: hit.revision_id,
            segment_key: hit.segment_key,
            excerpt: hit.excerpt,
            match_utf16: hit.match_utf16.map(|range| [range.start, range.end]),
            title: hit.title,
            volume_title: hit.volume_title,
            chapter_title: hit.chapter_title,
            language_tag: hit.language_tag,
        }
    }
}

impl From<SearchResultHit> for SearchHit {
    fn from(hit: SearchResultHit) -> Self {
        Self {
            source_part: hit.source_part,
            source_kind: hit.source_kind,
            source_id: hit.source_id,
            context_id: hit.context_id,
            revision_id: hit.revision_id,
            segment_key: hit.segment_key,
            excerpt: hit.excerpt,
            match_utf16: hit.match_utf16.map(|[start, end]| start..end),
            title: hit.title,
            volume_title: hit.volume_title,
            chapter_title: hit.chapter_title,
            language_tag: hit.language_tag,
        }
    }
}

/// Hit đã giới hạn, số đếm toàn phạm vi.
#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct SearchQueryRes {
    pub(super) hits: Vec<SearchResultHit>,
    pub(super) counts: SearchCounts,
    /// Số đoạn khớp nhiều hơn `counts.segments`; khi đó số Chương và số nháp khớp chưa đếm.
    pub(super) counts_capped: bool,
}

/// Lệnh đọc trạng thái dùng kho hiện hành.
#[derive(Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct SearchStatusReq {}

/// Trạng thái, thế hệ và phiên bản bộ phân tích của chỉ mục.
#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct SearchStatusRes {
    updating: bool,
    /// Lượt chỉ mục gần nhất lỗi hoặc không có luồng cập nhật: kết quả có thể thiếu chữ mới.
    stalled: bool,
    generation: Option<i64>,
    analyzer_version: Option<i64>,
}

impl SearchStatusRes {
    pub(super) fn new(status: SearchStatus, stalled: bool) -> Self {
        Self {
            updating: status.updating,
            stalled,
            generation: status.generation,
            analyzer_version: status.analyzer_version,
        }
    }
}

/// Chọn mốc đã tìm hoặc bản chính hiện hành.
#[derive(Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub(crate) enum SearchOpenVersion {
    HitRevision,
    MainTip,
}

impl From<SearchOpenVersion> for CoreVersion {
    fn from(version: SearchOpenVersion) -> Self {
        match version {
            SearchOpenVersion::HitRevision => Self::HitRevision,
            SearchOpenVersion::MainTip => Self::MainTip,
        }
    }
}

/// Giải đích từ hit mà giao diện đã nhận.
#[derive(Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct SearchTargetResolveReq {
    pub(super) hit: SearchResultHit,
    pub(super) version: SearchOpenVersion,
}

/// Vị trí nằm trong revision đã trả về.
#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(tag = "kind", rename_all = "snake_case")]
enum SearchOpenPosition {
    Start,
    Segment {
        segment_key: String,
        offset_utf16: usize,
    },
}

impl From<CorePosition> for SearchOpenPosition {
    fn from(position: CorePosition) -> Self {
        match position {
            CorePosition::Start => Self::Start,
            CorePosition::Segment {
                segment_key,
                offset_utf16,
            } => Self::Segment {
                segment_key,
                offset_utf16,
            },
        }
    }
}

/// Kết quả P-C15. Mốc và vị trí rỗng khi đích không dùng được; snapshot chỉ có cho mốc cũ.
#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct SearchTargetResolveRes {
    doc_id: DocId,
    revision_id: Option<Uuid>,
    position: Option<SearchOpenPosition>,
    snapshot: Option<EdDocOpenRes>,
    #[cfg_attr(
        test,
        ts(type = "\"khop\" | \"da_doi\" | \"bi_xoa\" | \"ban_cu_da_don\"")
    )]
    status: &'static str,
}

impl From<(ResolvedSearchTarget, Option<EdDocOpenRes>)> for SearchTargetResolveRes {
    fn from((target, snapshot): (ResolvedSearchTarget, Option<EdDocOpenRes>)) -> Self {
        Self {
            doc_id: target.doc_id,
            revision_id: target.revision_id,
            position: target.position.map(Into::into),
            snapshot,
            status: CoreStatus::code(target.status),
        }
    }
}
