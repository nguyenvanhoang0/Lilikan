//! Điểm nối tạm của ca đỏ. M9 trên main chưa có đường đọc hoặc ghi.

use uuid::Uuid;

use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ChapterId, ContextId, DocId, StoryId},
    },
    foundation::n1_vault::storage::Vault,
};

#[derive(Clone, Copy)]
pub struct PublicationScope<'a> {
    pub context_id: ContextId,
    pub chapter_id: ChapterId,
    pub language_tag: &'a str,
    pub target_id: Uuid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PublishedRevision {
    pub doc_id: DocId,
    pub revision_id: Uuid,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Publication {
    pub publication_id: Uuid,
    pub published_utc_ms: UtcMs,
    pub revisions: Option<Vec<PublishedRevision>>,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct ProgressSummary {
    pub draft_done: usize,
    pub edited: usize,
    pub published: usize,
    pub backlog: Vec<ChapterId>,
    pub pending_updates: Vec<ChapterId>,
    pub unbound_publications: Vec<Uuid>,
}

pub fn create_target(_: &Vault, _: StoryId, _: &str, _: UtcMs) -> Result<Uuid, AppError> {
    Ok(Uuid::new_v4())
}

pub fn rename_target(_: &Vault, _: Uuid, _: &str) -> Result<(), AppError> {
    Ok(())
}

pub fn set_default_target(_: &Vault, _: Uuid) -> Result<(), AppError> {
    Ok(())
}

pub fn confirm_readiness(
    _: &Vault,
    _: PublicationScope<'_>,
    _: PublishedRevision,
    _: UtcMs,
) -> Result<Uuid, AppError> {
    Ok(Uuid::new_v4())
}

pub fn revoke_readiness(_: &Vault, _: Uuid, _: UtcMs) -> Result<(), AppError> {
    Ok(())
}

pub fn record_publication(
    _: &Vault,
    _: PublicationScope<'_>,
    _: &[PublishedRevision],
    _: UtcMs,
) -> Result<Uuid, AppError> {
    Ok(Uuid::new_v4())
}

pub fn bind_publication(
    _: &Vault,
    _: Uuid,
    _: &[PublishedRevision],
    _: UtcMs,
) -> Result<(), AppError> {
    Ok(())
}

pub fn list_publications(_: &Vault, _: PublicationScope<'_>) -> Result<Vec<Publication>, AppError> {
    Ok(Vec::new())
}

pub fn summarize_progress(
    _: &Vault,
    _: ContextId,
    _: &str,
    _: Uuid,
) -> Result<ProgressSummary, AppError> {
    Ok(ProgressSummary::default())
}
