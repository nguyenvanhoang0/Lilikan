//! M2 · Wiki. Định nghĩa theo phạm vi, giá trị nền và mục riêng của hồ sơ.

use std::collections::BTreeMap;

use rusqlite::{Connection, OptionalExtension};
use uuid::Uuid;

use crate::{
    common::{
        error::{AppError, FieldError},
        id::{LibraryId, StoryId},
    },
    foundation::n6_framework::configuration::{Effective, ScopeTarget, read_scope_features},
};

mod adoption;
mod anchor_save;
pub mod candidates;
pub mod catalog;
pub mod citations;
pub mod commands;
pub mod copy;
pub mod definition;
mod draft_references;
mod edit;
pub mod lifecycle;
mod package;
pub mod placement;
pub mod profile;
mod read_model;
pub mod rename;
mod restore;
pub mod scope;
pub mod search;
pub mod section;
mod shared_stamp;
mod summary;
pub mod tags;
pub mod text_links;
mod text_move;
pub mod value;
mod wiki_reader;

#[cfg(test)]
mod tests;

pub use adoption::{
    AdoptIdea, AdoptedField, AdoptedIdea, AdoptionSource, AdoptionTarget, FieldMode, IdeaPart,
    SeenDoc, adopt_idea,
};
pub use anchor_save::WikiAnchorSave;
pub use catalog::{Gender, profile_gender};
pub use draft_references::WikiReferences;
pub use package::{LegacyWikiCodec, WikiPackageCodec};
pub use placement::{WikiVolumeLifecycle, place_profile};
pub use read_model::{
    WikiFieldValue, WikiOtherName, WikiProfileField, WikiProfileSection, WikiRedirectedFrom,
    WikiRefTarget, WikiSectionSuggestion, WikiTypeEntry,
};
pub use restore::{WikiProfileRecord, load_wiki_profile};
pub use shared_stamp::shared_wiki_stamp;
pub use text_move::WikiTextMove;
pub use wiki_reader::{WikiReadProvider, list_profiles};

const OWNER_PART: &str = "m02_wiki";
const PROFILE_KIND: &str = "wiki_profile";
const WIKI_FEATURE: &str = "wiki.prof";

fn invalid(field: &str) -> AppError {
    let mut error = AppError::new("input.invalid");
    error.fields = Some(vec![FieldError {
        field: field.into(),
        reason_key: "invalid".into(),
    }]);
    error
}

fn require_scope(conn: &Connection, scope_id: Uuid) -> Result<(), AppError> {
    let exists = conn
        .prepare("SELECT 1 FROM scopes WHERE scope_id = ?1")?
        .exists([scope_id.as_bytes()])?;
    if !exists {
        return Err(AppError::new("notfound.object").with_detail("Wiki scope not found"));
    }
    Ok(())
}

fn profile_scope(conn: &Connection, profile_id: Uuid) -> Result<Uuid, AppError> {
    let scope: Option<[u8; 16]> = conn.query_row(
        "SELECT o.owner_scope_id FROM wiki_profiles AS p JOIN objects AS o ON o.object_id = p.profile_id
         WHERE p.profile_id = ?1 AND o.kind = ?2 AND o.lifecycle <> 'purged_stub'",
        rusqlite::params![profile_id.as_bytes(), PROFILE_KIND],
        |row| row.get(0),
    ).optional()?.flatten();
    scope
        .map(Uuid::from_bytes)
        .ok_or_else(|| AppError::new("notfound.object").with_detail("Wiki profile scope not found"))
}

fn scope_target(conn: &Connection, scope_id: Uuid) -> Result<ScopeTarget, AppError> {
    let kind: String = conn
        .query_row(
            "SELECT scope_kind FROM scopes WHERE scope_id = ?1",
            [scope_id.as_bytes()],
            |row| row.get(0),
        )
        .optional()?
        .ok_or_else(|| AppError::new("notfound.object").with_detail("Wiki scope not found"))?;
    Ok(if kind == "library" {
        ScopeTarget::Library(LibraryId(scope_id))
    } else {
        ScopeTarget::Story(StoryId(scope_id))
    })
}

fn available_wiki_features(
    conn: &Connection,
    scope_id: Uuid,
) -> Result<BTreeMap<String, Effective<bool>>, AppError> {
    let target = scope_target(conn, scope_id)?;
    features_with_wiki(conn, target)
}

fn features_with_wiki(
    conn: &Connection,
    target: ScopeTarget,
) -> Result<BTreeMap<String, Effective<bool>>, AppError> {
    let features = read_scope_features(conn, target)?;
    if !features
        .get(WIKI_FEATURE)
        .is_some_and(|status| status.value)
    {
        return Err(AppError::new("module.off").with_detail(WIKI_FEATURE));
    }
    Ok(features)
}

// Ca dùng ghi của tác giả phải kiểm trong giao dịch để dùng cùng trạng thái N6 với lượt ghi.
fn require_wiki_enabled(conn: &Connection, scope_id: Uuid) -> Result<(), AppError> {
    available_wiki_features(conn, scope_id).map(drop)
}

// Quyển không có hàng trong `scopes`, nên bên gọi đưa thẳng đích đã kiểm.
fn require_wiki_at(conn: &Connection, target: ScopeTarget) -> Result<(), AppError> {
    features_with_wiki(conn, target).map(drop)
}

#[cfg(test)]
mod package_tests;

/// Đọc theo lô tên đích Cần xử lý trong giao dịch của N2.
pub struct WikiReviewNames;

impl crate::foundation::n2_library::ReviewTargetNames for WikiReviewNames {
    fn story_rank(&self) -> Option<i64> {
        Some(1)
    }
    fn kind(&self) -> &str {
        "wiki_profile"
    }
    fn titles(
        &self,
        conn: &rusqlite::Connection,
        targets: &[crate::foundation::n2_library::ReviewTarget],
    ) -> Result<crate::foundation::n2_library::ReviewTitles, crate::common::error::AppError> {
        crate::foundation::n2_library::review_titles(
            conn,
            targets,
            "SELECT ctx,id,title FROM targets JOIN wiki_profiles ON profile_id=id",
        )
    }
}

impl crate::foundation::n2_library::ReviewItemPlaces for WikiReviewNames {
    fn kinds(&self) -> &[&str] {
        &["wiki_ref_purged", "wiki_ref_outside_package"]
    }
    fn places(
        &self,
        conn: &rusqlite::Connection,
        items: &[&crate::foundation::n2_library::ReviewItemRef],
    ) -> Result<
        std::collections::HashMap<uuid::Uuid, crate::foundation::n2_library::ReviewPlace>,
        crate::common::error::AppError,
    > {
        use crate::foundation::n2_library::{ReviewPlace, optional_id, review_rows};
        let keys = items
            .iter()
            .filter_map(|i| Some((i.item_id, i.scope_id, i.context_id, i.target_id?)));
        // Việc của hồ sơ không mang ngữ cảnh thì xét chỗ ở mạch chính của Truyện.
        let rows = review_rows(
            conn,
            keys,
            "SELECT t.item,p.volume_id FROM targets t
             JOIN contexts c ON c.context_id=t.ctx
               OR (t.ctx IS NULL AND c.scope_id=t.scope AND c.context_kind='main')
             JOIN wiki_placements p ON p.context_id=c.context_id AND p.profile_id=t.id",
            |r| {
                let place = ReviewPlace {
                    volume_id: optional_id(r, 1)?.map(crate::common::id::VolumeId),
                    ..ReviewPlace::default()
                };
                Ok((uuid::Uuid::from_bytes(r.get(0)?), place))
            },
        )?;
        Ok(rows.into_iter().collect())
    }
}
