//! N2 · Tạo tức thì và sắp xếp Truyện, Quyển, Chương trong kho.

mod chapter;
mod chapter_moves;
mod chapter_split;
pub use chapter_split::{
    ChapterSplitPoint, LibChapterSplitPreviewReq, LibChapterSplitPreviewRes, LibChapterSplitReq,
    LibChapterSplitRes, LibChapterSplitUndoReq, LibChapterSplitUndoRes, lib_chapter_split,
    lib_chapter_split_preview, lib_chapter_split_undo, split_docs,
};
mod chapter_stages;
pub use chapter_moves::*;
pub use chapter_stages::*;
mod archive_commands;
pub use archive_commands::*;
mod archive_doc;
pub use archive_doc::*;
mod archive_list;
pub use archive_list::*;
mod archive_preview;
pub use archive_preview::*;
mod narrative;
pub use narrative::*;
mod draft_copy;
pub use draft_copy::*;
mod draft_companions;
pub use draft_companions::draft_with_companions;
mod draft_move;
mod draft_move_hook;
mod draft_moves;
mod draft_order;
mod draft_placement;
mod draft_references;
pub use draft_references::{DraftReferenceHook, LeftBehind};
mod draft_to_chapter_undo;
pub use draft_move::*;
pub use draft_move_hook::{DraftMoveHook, DraftRelocation, DraftReturnBlocker};
pub use draft_moves::{
    DraftMove, LibDraftsMoveReq, LibDraftsMoveRes, LibDraftsMoveUndoReq, LibDraftsMoveUndoRes,
    drafts_leaving_library, drafts_returning_to_library, lib_drafts_move, lib_drafts_move_undo,
};
pub use draft_to_chapter_undo::*;
mod drafts;
pub use drafts::*;
mod empty_items;
mod file_import;
pub use file_import::*;
mod images;
mod progress;
mod progress_batch;
pub use progress_batch::{
    LibProgressConfirmManyPreviewReq, LibProgressConfirmManyPreviewRes, LibProgressConfirmManyReq,
    LibProgressConfirmManyRes, LibProgressConfirmManyUndoReq, LibProgressConfirmManyUndoRes,
    ProgressBlockedChapter, lib_progress_confirm_many, lib_progress_confirm_many_preview,
    lib_progress_confirm_many_undo,
};
mod progress_commands;
pub use progress_commands::*;
pub(super) mod rebuild_rows;
pub(crate) mod review;
mod review_commands;
pub use review_commands::*;
mod review_places;
pub use review_places::*;
mod numbering;
pub mod shared_refs;
mod storage;
mod story;
mod structure;
mod translation_places;
pub(super) mod update;
mod volume;
mod volume_chapters_move;
mod volume_lifecycle;
mod volume_order;
mod volume_restore_items;
mod volume_undo;

pub use chapter::*;
pub(in crate::foundation) use draft_placement::{
    draft_sort_key, draft_volume, place_draft, require_draft_volume,
};
pub use images::*;
pub(crate) use numbering::{chapter_no_sql, main_offset_sql};
pub use progress::*;
pub(super) use storage::ensure_library_scope;
pub use storage::library_scope_id;
pub use story::*;
pub(in crate::foundation) use translation_places::place_without_chapter;
pub use translation_places::{
    DraftBecameChapter, DraftChapterHook, JoinedTranslation, attach_translation, chapter_of_doc,
    detach_translation,
};
pub use update::*;
pub use volume::*;
pub use volume_chapters_move::{
    LibVolumeChaptersMoveReq, LibVolumeChaptersMoveRes, lib_volume_chapters_move,
};
pub use volume_lifecycle::{
    PreviousVolumePlacement, VolumeLifecycleAction, VolumeLifecycleHook, VolumeLifecycleOperation,
    VolumePlacement, invalidate_volume_undo_placement,
};
pub use volume_order::{LibVolumeMoveReq, LibVolumeMoveRes, lib_volume_move};
pub use volume_undo::{
    LibVolumeDeleteUndoReq, LibVolumeDeleteUndoRes, lib_volume_delete_undo, undo_volume_delete,
};

#[cfg(test)]
mod tests;
