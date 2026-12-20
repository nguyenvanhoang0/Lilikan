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
    records::{Catalog, Details, Merge, Profile, Record, Tag, unreadable},
};
use crate::{
    common::{
        clock::{Clock, SystemClock},
        error::AppError,
    },
    foundation::n2_library::review::close_outside_wiki_ref_reviews,
};

pub(super) fn load(tx: &Transaction<'_>, values: &[Value]) -> Result<(), AppError> {
    let records = values
        .iter()
        .map(Record::decode)
        .collect::<Result<Vec<_>, _>>()?;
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
            load_merge(tx, merge)?;
        }
    }
    for record in &records {
        if let Record::Profile(_, profile) = record
            && let Some(details) = &profile.details
        {
            for field in &details.attributes {
                fields::load(tx, profile, field, now)?;
            }
            load_redirects(tx, profile, details)?;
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
        if *kind != profile.profile_type {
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
    for tag in &details.tags {
        let target = resolve_tag(tx, scope, tag)?;
        tx.execute(
            "INSERT INTO wiki_tag_links (profile_id,tag_id) VALUES (?1,?2)",
            params![id, target.as_bytes()],
        )?;
    }
    Ok(())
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

fn load_merge(tx: &Transaction<'_>, merge: &Merge) -> Result<(), AppError> {
    if let Some(existing) = read_merge(tx, merge.id)? {
        return if existing == *merge {
            Ok(())
        } else {
            Err(AppError::new("conflict.state")
                .with_detail("Wiki merge already has different data"))
        };
    }
    if !has_profile(tx, merge.kept_profile_id)? || !has_profile(tx, merge.merged_profile_id)? {
        return Err(unreadable(
            "Wiki merge requires both profile endpoints before loading",
        ));
    }
    tx.execute(
        "INSERT INTO wiki_merges (merge_id,kept_profile_id,merged_profile_id,field_choices,
            moved_links,dropped,merged_utc_ms,undone_utc_ms) VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
        params![
            merge.id.as_bytes(),
            merge.kept_profile_id.as_bytes(),
            merge.merged_profile_id.as_bytes(),
            merge.field_choices.to_string(),
            merge.moved_links.to_string(),
            merge.dropped.to_string(),
            merge.merged_utc_ms,
            merge.undone_utc_ms
        ],
    )?;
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
        let cycle = tx.prepare_cached(
            "WITH RECURSIVE path (id) AS (
                 SELECT ?1 UNION SELECT r.to_profile_id FROM wiki_redirects r JOIN path ON r.from_profile_id=path.id
             ) SELECT 1 FROM path WHERE id=?2",
        )?.exists(params![profile.id.as_bytes(), link.from_profile_id.as_bytes()])?;
        if cycle {
            return Err(unreadable("Wiki redirect would create a cycle"));
        }
        tx.execute(
            "INSERT INTO wiki_redirects (from_profile_id,to_profile_id,merge_id) VALUES (?1,?2,?3)",
            params![
                link.from_profile_id.as_bytes(),
                profile.id.as_bytes(),
                link.merge_id.as_bytes()
            ],
        )?;
    }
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

pub(super) fn verify(db: &Connection, values: &[Value]) -> Result<(), AppError> {
    for value in values {
        let same = match Record::decode(value)? {
            Record::Profile(_, profile) => verify_profile(db, &profile)?,
            Record::Catalog(catalog) => {
                let types = read_types(db, catalog.owner_scope_id)?;
                let sections = read_sections(db, catalog.owner_scope_id)?;
                catalog.types.iter().all(|item| types.contains(item))
                    && catalog.sections.iter().all(|item| sections.contains(item))
            }
            Record::Merge(merge) => read_merge(db, merge.id)?.as_ref() == Some(&merge),
        };
        if !same {
            return Err(unreadable("Wiki package record differs from workspace"));
        }
    }
    Ok(())
}

fn verify_profile(db: &Connection, expected: &Profile) -> Result<bool, AppError> {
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
        || !details.types.contains(&expected.profile_type)
    {
        return Ok(false);
    }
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
        && expected
            .tags
            .iter()
            .map(|r| &r.name)
            .eq(details.tags.iter().map(|r| &r.name))
        && fields::equivalent(&expected.attributes, &details.attributes))
}
