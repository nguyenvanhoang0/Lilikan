//! Nạp và kiểm các bản ghi Wiki trong giao dịch của kho đích.

mod fields;

pub(super) use fields::local_field_kind;

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde_json::Value;
use uuid::Uuid;

use super::super::load_wiki_profile;
use super::{
    PROFILE_KIND,
    capture::{read_merge, read_profile, read_sections, read_types},
    records::{Catalog, Details, Merge, MergeLog, Placement, Profile, Record, Tag, unreadable},
};
use crate::{
    common::{
        clock::{Clock, SystemClock},
        error::AppError,
    },
    foundation::n2_library::review::close_outside_wiki_ref_reviews,
};

pub(super) fn load(
    tx: &Transaction<'_>,
    values: &[Value],
    context: Option<&super::ImportLoadContext>,
) -> Result<(), AppError> {
    let importing = context.is_some();
    let records = super::copies::decode(values, context)?;
    let now = SystemClock::default().utc_now_ms()?;
    let mut profile_ids = Vec::new();
    // Dựng các hàng gốc trước để các khóa ngoại không phụ thuộc thứ tự lô.
    for record in &records {
        match record {
            Record::Profile(base, profile) => {
                load_wiki_profile(tx, base)?;
                profile_ids.push(profile.id);
                if let Some(details) = &profile.details {
                    load_profile(tx, profile, details)?;
                }
            }
            Record::Catalog(catalog) => load_catalog(tx, catalog)?,
            Record::Merge(_) => {}
        }
    }
    for record in &records {
        if let Record::Merge(merge) = record {
            load_merge(tx, merge, context)?;
        }
    }
    let mut options = fields::Options::new(importing);
    for record in &records {
        if let Record::Profile(_, profile) = record
            && let Some(details) = &profile.details
        {
            for field in &details.attributes {
                fields::load(tx, profile, field, now, &mut options)?;
            }
            load_redirects(tx, profile, details)?;
        }
    }
    if !importing {
        // Dựng kho mới phải giữ định danh nguồn, kể cả hai tùy chọn trùng nhãn.
        for record in &records {
            if let Record::Profile(_, profile) = record
                && !verify_profile(tx, profile, true)?
            {
                return Err(unreadable("Restored Wiki profile differs from package"));
            }
        }
    }
    close_outside_wiki_ref_reviews(tx, &profile_ids, now)
}

fn load_profile(
    tx: &Transaction<'_>,
    profile: &Profile,
    details: &Details,
) -> Result<(), AppError> {
    let id = profile.id.as_bytes();
    let scope = profile.owner_scope_id.as_bytes();
    tx.execute(
        "UPDATE wiki_profiles SET summary=?2,body_doc_id=?3,cover_asset_id=?4 WHERE profile_id=?1",
        params![
            id,
            details.summary,
            details.body_doc_id.as_ref().map(Uuid::as_bytes),
            details.cover_asset_id.as_ref().map(Uuid::as_bytes)
        ],
    )?;
    for kind in &details.types {
        if Some(kind) != profile.profile_type.as_ref() {
            tx.execute(
                "INSERT INTO wiki_profile_types VALUES (?1,?2)",
                params![id, kind],
            )?;
        }
    }
    for name in &details.names {
        tx.execute(
            "INSERT INTO wiki_names (name_id,profile_id,language_tag,name_text,name_role,review_code)
             VALUES (?1,?2,?3,?4,?5,?6)",
            params![name.name_id.as_bytes(),id,name.language_tag,name.name_text,name.name_role,name.review_code],
        )?;
    }
    for section in &details.sections {
        tx.execute(
            "INSERT INTO wiki_sections (profile_id,section_code,position,collapsed,name,parent_section_code,hidden)
             VALUES (?1,?2,?3,?4,?5,?6,?7)",
            params![id,section.section_code,section.position,section.collapsed,section.name,
                section.parent_section_code,section.hidden],
        )?;
    }
    for placement in stored_placements(tx, scope, details)? {
        // Lỗi nằm ở gói, nên trả `io.unreadable` và N1 bỏ cả lô.
        let inserted = tx.execute(
            "INSERT INTO wiki_placements (context_id,profile_id,volume_id) SELECT ?1,?2,?3
             WHERE EXISTS (SELECT 1 FROM contexts WHERE context_id=?1 AND scope_id=?4)
               AND EXISTS (SELECT 1 FROM volumes WHERE volume_id=?3 AND story_id=?4)",
            params![
                placement.context_id.as_bytes(),
                id,
                placement.volume_id.as_bytes(),
                scope
            ],
        )?;
        if inserted == 0 {
            return Err(unreadable("Wiki placement is outside the profile's story"));
        }
    }
    for tag in &details.tags {
        let target = resolve_tag(tx, scope, tag)?;
        tx.execute(
            "INSERT INTO wiki_tag_links (profile_id,tag_id) VALUES (?1,?2)",
            params![id, target.as_bytes()],
        )?;
    }
    Ok(())
}

/// Chỗ xếp kho nhận được. Quyển của chính Truyện mà máy đã xóa thì hồ sơ về Truyện như lượt xóa đó,
/// nếu không một Quyển đã xóa sẽ chặn cả gói.
fn stored_placements(
    db: &Connection,
    scope: &[u8; 16],
    details: &Details,
) -> Result<Vec<Placement>, AppError> {
    let mut purged = db.prepare_cached(
        "SELECT 1 FROM objects WHERE object_id=?1 AND kind='volume' AND owner_scope_id=?2
           AND lifecycle='purged_stub'",
    )?;
    let mut kept = Vec::new();
    for placement in &details.placements {
        if !purged.exists(params![placement.volume_id.as_bytes(), scope])? {
            kept.push(placement.clone());
        }
    }
    Ok(kept)
}

fn resolve_tag(tx: &Transaction<'_>, scope: &[u8; 16], tag: &Tag) -> Result<Uuid, AppError> {
    if let Some(id) = tx
        .query_row(
            "SELECT tag_id FROM wiki_tags WHERE scope_id=?1 AND name=?2",
            params![scope, tag.name],
            |row| row.get::<_, [u8; 16]>(0).map(Uuid::from_bytes),
        )
        .optional()?
    {
        return Ok(id);
    }
    tx.execute(
        "INSERT INTO wiki_tags (tag_id,scope_id,name,color,builtin,hidden) VALUES (?1,?2,?3,?4,?5,?6)",
        params![tag.tag_id.as_bytes(),scope,tag.name,tag.color,tag.builtin,tag.hidden],
    )?;
    Ok(tag.tag_id)
}

// Khi chỉ chép hồ sơ bị gộp, đích được giữ ở máy nên không nạp lại
// danh sách chuyển hướng của đích. Nhật ký là nơi duy nhất còn cả hai ID.
fn redirect_from_log(merge: &Merge, context: Option<&super::ImportLoadContext>) -> bool {
    merge.kept_stub.is_some()
        || (merge.log.undone_utc_ms.is_none()
            && context.is_some_and(|ctx| {
                ctx.copy_origin(merge.log.merged_profile_id).is_some()
                    && ctx.copy_origin(merge.log.kept_profile_id).is_none()
            }))
}

fn load_merge(
    tx: &Transaction<'_>,
    merge: &Merge,
    context: Option<&super::ImportLoadContext>,
) -> Result<(), AppError> {
    let log = &merge.log;
    if let Some(stub) = &merge.kept_stub {
        // N1 đã giữ ID. M2 chỉ thêm hàng trống cần cho khóa ngoại của gộp và chuyển hướng.
        tx.execute(
            "INSERT INTO wiki_profiles (profile_id,title,created_utc_ms,updated_utc_ms)
             SELECT object_id,'',?2,?3 FROM objects
             WHERE object_id=?1 AND kind=?4 AND lifecycle='purged_stub'
             ON CONFLICT(profile_id) DO NOTHING",
            params![
                log.kept_profile_id.as_bytes(),
                stub.created_utc_ms,
                stub.updated_utc_ms,
                PROFILE_KIND
            ],
        )?;
    }
    if !has_profile(tx, log.kept_profile_id)? || !has_profile(tx, log.merged_profile_id)? {
        return Err(unreadable(
            "Wiki merge requires both profile endpoints before loading",
        ));
    }
    if let Some(existing) = read_merge(tx, log.id)? {
        if existing != *log {
            return Err(AppError::new("conflict.state")
                .with_detail("Wiki merge already has different data"));
        }
    } else {
        tx.execute(
            "INSERT INTO wiki_merges (merge_id,kept_profile_id,merged_profile_id,field_choices,
            moved_links,dropped,merged_utc_ms,undone_utc_ms) VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
            params![
                log.id.as_bytes(),
                log.kept_profile_id.as_bytes(),
                log.merged_profile_id.as_bytes(),
                log.field_choices.to_string(),
                log.moved_links.to_string(),
                log.dropped.to_string(),
                log.merged_utc_ms,
                log.undone_utc_ms
            ],
        )?;
    }
    if redirect_from_log(merge, context) {
        load_redirect(tx, log)?;
    }
    Ok(())
}

fn has_profile(db: &Connection, id: Uuid) -> Result<bool, AppError> {
    Ok(db
        .prepare_cached("SELECT 1 FROM wiki_profiles WHERE profile_id=?1")?
        .exists([id.as_bytes()])?)
}

fn load_redirects(
    tx: &Transaction<'_>,
    profile: &Profile,
    details: &Details,
) -> Result<(), AppError> {
    for link in &details.redirects {
        let Some(merge) = read_merge(tx, link.merge_id)? else {
            return Err(unreadable(
                "Wiki redirect requires its merge before loading",
            ));
        };
        if merge.kept_profile_id != profile.id
            || merge.merged_profile_id != link.from_profile_id
            || merge.undone_utc_ms.is_some()
        {
            return Err(unreadable("Wiki redirect does not match an active merge"));
        }
        load_redirect(tx, &merge)?;
    }
    Ok(())
}

fn has_redirect(db: &Connection, log: &MergeLog) -> Result<bool, AppError> {
    Ok(db.prepare_cached(
        "SELECT 1 FROM wiki_redirects WHERE from_profile_id=?1 AND to_profile_id=?2 AND merge_id=?3",
    )?.exists(params![
        log.merged_profile_id.as_bytes(), log.kept_profile_id.as_bytes(), log.id.as_bytes()
    ])?)
}

fn load_redirect(tx: &Transaction<'_>, log: &MergeLog) -> Result<(), AppError> {
    if has_redirect(tx, log)? {
        return Ok(());
    }
    let cycle = tx.prepare_cached(
            "WITH RECURSIVE path (id) AS (
                 SELECT ?1 UNION SELECT r.to_profile_id FROM wiki_redirects r JOIN path ON r.from_profile_id=path.id
             ) SELECT 1 FROM path WHERE id=?2",
        )?.exists(params![log.kept_profile_id.as_bytes(), log.merged_profile_id.as_bytes()])?;
    if cycle {
        return Err(unreadable("Wiki redirect would create a cycle"));
    }
    tx.execute(
        "INSERT INTO wiki_redirects (from_profile_id,to_profile_id,merge_id) VALUES (?1,?2,?3)",
        params![
            log.merged_profile_id.as_bytes(),
            log.kept_profile_id.as_bytes(),
            log.id.as_bytes()
        ],
    )?;
    Ok(())
}

fn load_catalog(tx: &Transaction<'_>, catalog: &Catalog) -> Result<(), AppError> {
    let scope = catalog.owner_scope_id.as_bytes();
    for kind in &catalog.types {
        tx.execute(
            "INSERT INTO wiki_type_catalog (scope_id,type_code,name,builtin,hidden) VALUES (?1,?2,?3,?4,?5)
             ON CONFLICT(scope_id,type_code) DO NOTHING",
            params![scope,kind.type_code,kind.name,kind.builtin,kind.hidden],
        )?;
    }
    for section in &catalog.sections {
        tx.execute(
            "INSERT INTO wiki_section_catalog (scope_id,section_code,name,applies_to,feature_key,builtin,sort)
             VALUES (?1,?2,?3,?4,?5,?6,?7) ON CONFLICT(scope_id,section_code) DO NOTHING",
            params![scope,section.section_code,section.name,serde_json::json!(section.applies_to).to_string(),
                section.feature_key,section.builtin,section.sort],
        )?;
    }
    Ok(())
}

pub(super) fn verify(
    db: &Connection,
    values: &[Value],
    context: Option<&super::ImportLoadContext>,
) -> Result<(), AppError> {
    for record in super::copies::decode(values, context)? {
        let same = match record {
            Record::Profile(_, profile) => verify_profile(db, &profile, false)?,
            Record::Catalog(catalog) => {
                let types = read_types(db, catalog.owner_scope_id)?;
                let sections = read_sections(db, catalog.owner_scope_id)?;
                catalog.types.iter().all(|item| types.contains(item))
                    && catalog.sections.iter().all(|item| sections.contains(item))
            }
            Record::Merge(merge) => {
                read_merge(db, merge.log.id)?.as_ref() == Some(&merge.log)
                    && (!redirect_from_log(&merge, context) || has_redirect(db, &merge.log)?)
            }
        };
        if !same {
            return Err(unreadable("Wiki package record differs from workspace"));
        }
    }
    Ok(())
}

fn verify_profile(
    db: &Connection,
    expected: &Profile,
    preserve_ids: bool,
) -> Result<bool, AppError> {
    let Some(actual) = read_profile(db, expected.id)? else {
        return Ok(false);
    };
    let Some(details) = actual.details else {
        return Ok(false);
    };
    if expected.owner_scope_id != actual.owner_scope_id
        || expected.title != actual.title
        || expected.created_utc_ms != actual.created_utc_ms
        || expected.updated_utc_ms != actual.updated_utc_ms
        || !details.matches_primary_type(expected.profile_type.as_deref())
    {
        return Ok(false);
    }
    let scope = expected.owner_scope_id;
    let Some(expected) = &expected.details else {
        return Ok(true);
    };
    Ok(expected.summary == details.summary
        && expected.body_doc_id == details.body_doc_id
        && expected.cover_asset_id == details.cover_asset_id
        && expected.types == details.types
        && expected.names == details.names
        && expected.sections == details.sections
        && expected.redirects == details.redirects
        && stored_placements(db, scope.as_bytes(), expected)? == details.placements
        && expected
            .tags
            .iter()
            .map(|r| &r.name)
            .eq(details.tags.iter().map(|r| &r.name))
        && fields::equivalent(&expected.attributes, &details.attributes, preserve_ids))
}
