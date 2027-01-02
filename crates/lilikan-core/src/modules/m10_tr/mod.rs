//! M10 · Đối chiếu bản dịch. Lưu quan hệ nguồn theo mốc bất biến của N4.

mod clear;
mod codec;
mod comparison;
mod context;
mod create;
mod draft_moves;
mod language;
mod placement;
mod review;
mod source;
mod status;
mod story_status;
mod take_over;
mod term_copy;
mod terms;
mod text_move;
mod types;
mod versions;

pub use clear::{clear_source, undo_clear_source};
pub use codec::{TR_CODEC_NAME, TrPackageCodec};
pub use comparison::{list_sources, list_translations, list_unlinked_drafts};
pub use context::{
    Choice, Item, Preview, Selection, Suggestions, export, open_export, preview, suggestions,
};
pub use create::create_translation;
pub use draft_moves::TranslationDraftMoves;
pub use language::TranslationLinks;
pub use placement::TranslationPlaces;
pub use review::{record_review, undo_review};
pub use source::set_source;
pub use story_status::story_status;
pub use take_over::TermTakeOver;
pub use term_copy::{
    TrTermCopyChange, TrTermCopyFrom, TrTermCopyPreview, TrTermCopyPreviewReq,
    TrTermCopyPreviewRes, TrTermCopyReq, TrTermCopyRes, TrTermCopyStory, tr_term_copy,
    tr_term_copy_preview,
};
pub use terms::{
    Term, TermInput, TrTermListReq, TrTermListRes, TrTermMissingListReq, TrTermMissingListRes,
    TrTermMissingProfile, TrTermPair, TrTermPairCount, TrTermProfile, TrTermRemoveReq,
    TrTermRemoveRes, TrTermRow, TrTermSaveReq, TrTermSaveRes, TrTermStatus, TrTermStatusSetReq,
    TrTermStatusSetRes, remove_term, review_term, save_term, set_term_status, terms, tr_term_list,
    tr_term_missing_list, tr_term_remove, tr_term_save, tr_term_status_set,
};
pub use text_move::TranslationTextMove;
pub use types::{
    ActiveSource, CreateTranslationReq, ExternalSource, RecordReviewReq, SetSourceReq,
    SourceReference, SourceReview, SourceStatus, SourceVersion, TrChapterTranslations,
    TrDraftListReq, TrDraftListRes, TrReviewRecordReq, TrReviewRecordRes, TrReviewUndoReq,
    TrReviewUndoRes, TrSourceClearReq, TrSourceClearRes, TrSourceClearUndoReq,
    TrSourceClearUndoRes, TrSourceListReq, TrSourceListRes, TrSourceSetReq, TrSourceSetRes,
    TrStoryStatusReq, TrStoryStatusRes, TrStoryTranslation, TrTranslationCreateRes,
    TrTranslationListReq, TrTranslationListRes, TrTranslationStatus, Translation, UnlinkedDraft,
    VersionSource,
};
pub use versions::TranslationVersions;

use rusqlite::{Connection, OptionalExtension, params};

use crate::common::{
    error::AppError,
    id::{ContextId, DocId},
};

fn require_translation(
    conn: &Connection,
    context_id: ContextId,
    doc_id: DocId,
) -> Result<(), AppError> {
    let state: Option<String> = conn
        .query_row(
            "SELECT o.lifecycle FROM doc_heads h JOIN objects o ON o.object_id = h.doc_id
         WHERE h.context_id = ?1 AND h.doc_id = ?2 AND o.presence = 'present'",
            params![context_id.to_bytes(), doc_id.to_bytes()],
            |row| row.get(0),
        )
        .optional()?;
    match state.as_deref() {
        Some("active") => Ok(()),
        Some("archived") => Err(AppError::new("notfound.archived")),
        _ => Err(AppError::new("notfound.object")),
    }
}

#[cfg(test)]
mod tests;
