//! M9 · Tiến độ và đăng kỳ. M9 giữ đích và lần đăng, N2 giữ mốc tiến độ.

const OFFSET_MINUTES: std::ops::RangeInclusive<i32> = -840..=840;

mod batch;
mod codec;
pub mod commands;
pub use codec::PubPackageCodec;
mod corrections;
mod draft_references;
pub use draft_references::PublicationReferences;
mod edited;
mod language;
mod marks;
mod progress;
mod records;
mod snapshot;
pub use progress::{confirm_untargeted, lib_progress_revoke, lib_progress_undo};
mod summary;
mod targets;

pub use batch::{
    BatchOutcome, BatchPublication, PublicationBatch, PublishedChapter, record_publications,
};
pub use corrections::{
    PublicationEdit, PublicationPick, restore_publications, update_publication, void_publications,
};
pub use records::{
    NewPublication, PublicationScope, PublishedRevision, bind_publication, confirm_readiness,
    record_publication, revoke_readiness,
};
pub use summary::{
    ProgressSummary, Publication, RecordedNumber, list_publications, summarize_progress,
};
pub use targets::{
    PublicationTarget, create_target, default_target, rename_target, set_default_target,
};

use rusqlite::{Connection, OptionalExtension, params};
use uuid::Uuid;

use crate::{
    common::{
        UtcMs,
        error::{AppError, FieldError},
        id::{ContextId, StoryId},
    },
    foundation::n6_framework::configuration::{ScopeTarget, read_scope_features},
};

fn require_enabled(conn: &Connection, target: ScopeTarget) -> Result<(), AppError> {
    let features = read_scope_features(conn, target)?;
    if !features.get("lib.pub").is_some_and(|feature| feature.value) {
        return Err(AppError::new("module.off").with_detail("lib.pub"));
    }
    Ok(())
}

fn target_in_context(
    conn: &Connection,
    context_id: ContextId,
    target_id: Uuid,
) -> Result<(StoryId, bool), AppError> {
    conn.query_row(
        "SELECT pt.story_id, pt.is_default
         FROM pub_targets pt JOIN contexts c ON c.scope_id = pt.story_id
         WHERE c.context_id = ?1 AND c.context_kind = 'main' AND pt.target_id = ?2",
        params![context_id.to_bytes(), target_id.as_bytes()],
        |row| Ok((StoryId::from_bytes(row.get(0)?), row.get(1)?)),
    )
    .optional()?
    .ok_or_else(|| AppError::new("notfound.object"))
}

// MHT-06: gửi lại trả ID cũ khi hàng đang lưu còn khớp yêu cầu, không thì là xung đột.
fn replayed(id: Uuid, same: bool) -> Result<Uuid, AppError> {
    if same {
        Ok(id)
    } else {
        Err(AppError::new("conflict.state").with_detail("Operation ID already used"))
    }
}

// Ngày đăng do tác giả nhập, dùng chung cho ghi mới và sửa.
fn check_date(published_utc_ms: UtcMs, tz_offset_min: i32, now: UtcMs) -> Result<(), AppError> {
    if !OFFSET_MINUTES.contains(&tz_offset_min) {
        return Err(invalid(
            "tz_offset_min",
            "invalid",
            "Invalid publication offset",
        ));
    }
    if published_utc_ms > now {
        return Err(invalid(
            "published_utc_ms",
            "invalid",
            "A publication date cannot be in the future",
        ));
    }
    Ok(())
}

fn invalid(field: &str, reason_key: &str, detail: &str) -> AppError {
    let mut error = AppError::new("input.invalid").with_detail(detail);
    error.fields = Some(vec![FieldError {
        field: field.to_owned(),
        reason_key: reason_key.to_owned(),
    }]);
    error
}

#[cfg(test)]
mod tests;
