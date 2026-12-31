//! Hòa giải định nghĩa và tùy chọn trong phạm vi đích, rồi giữ ref hợp lệ.

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde_json::Value;
use uuid::Uuid;

use super::{
    super::records::{Attribute, FieldOption, Profile, RefState, Reference},
    PROFILE_KIND, require_written, unreadable,
};
use crate::{
    common::{UtcMs, error::AppError},
    foundation::n2_library::{
        review::{
            OutsideWikiRefReview, WikiRefReview, enqueue_outside_wiki_ref_review,
            enqueue_wiki_ref_review,
        },
        shared_refs::add_shared_ref,
    },
};

/// Nạp một trường. Trả các đích không dùng được: ở ngoài gói hoặc đã dọn.
pub(super) fn load(
    tx: &Transaction<'_>,
    profile: &Profile,
    field: &Attribute,
    now: UtcMs,
    options: &mut Options,
) -> Result<Vec<Uuid>, AppError> {
    let scope = profile.owner_scope_id.as_bytes();
    let definition = &field.definition;
    let local = local_field(tx, profile.owner_scope_id, &field.attribute_code)?;
    match local {
        Some(local) if local.value_kind != definition.value_kind => {
            return Err(AppError::new("conflict.state").with_detail(format!(
                "Wiki attribute definition has a different value kind: {}",
                field.attribute_code
            )));
        }
        Some(_) => {}
        None => {
            tx.execute(
                "INSERT INTO wiki_attribute_defs (scope_id,attribute_code,name,value_kind,ref_kind,unit,
                   function_key,time_varying,hidden,builtin,sort,created_utc_ms,many)
                 VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13)",
                params![scope,field.attribute_code,definition.name,definition.value_kind,definition.ref_kind,
                    definition.unit,definition.function_key,definition.time_varying,definition.hidden,
                    definition.builtin,definition.sort,definition.created_utc_ms,definition.many],
            )?;
        }
    }

    let value = match &field.option {
        Some(option) => Value::String(
            options
                .resolve(tx, scope, &field.attribute_code, option)?
                .to_string(),
        ),
        None => field.value.clone(),
    };
    let written = tx.execute(
        "INSERT INTO wiki_attributes (attribute_id,profile_id,section_code,attribute_code,value,position,updated_utc_ms)
         VALUES (?1,?2,?3,?4,?5,?6,?7)
         ON CONFLICT(attribute_id) DO UPDATE SET section_code=excluded.section_code,
            attribute_code=excluded.attribute_code,value=excluded.value,position=excluded.position,
            updated_utc_ms=excluded.updated_utc_ms
         WHERE profile_id=excluded.profile_id",
        params![field.attribute_id.as_bytes(),profile.id.as_bytes(),field.section_code,field.attribute_code,
            value.to_string(),field.position,field.updated_utc_ms],
    )?;
    require_written(written, "field", field.attribute_id)?;

    let mut missing = Vec::new();
    let mut purged = Vec::new();
    for link in &field.refs {
        match load_reference(tx, profile, field.attribute_id, link)? {
            Availability::Present => {}
            Availability::OutsidePackage => {
                missing.push(link.target_id);
                enqueue_outside_wiki_ref_review(
                    tx,
                    &OutsideWikiRefReview {
                        scope_id: profile.owner_scope_id,
                        owner_id: profile.id,
                        attribute_id: field.attribute_id,
                        outside_profile_id: link.target_id,
                    },
                    now,
                )?;
            }
            Availability::Purged => purged.push(link.target_id),
        }
    }
    if let Some(&first) = purged.first() {
        enqueue_wiki_ref_review(
            tx,
            &WikiRefReview {
                scope_id: profile.owner_scope_id,
                owner_id: profile.id,
                attribute_id: field.attribute_id,
                purged_profile_id: first,
                referenced_profiles: &purged,
            },
            field.updated_utc_ms,
        )?;
    }
    missing.extend(purged);
    Ok(missing)
}

/// Định nghĩa trường ở máy, phần cần để so với gói và gọi tên cho tác giả.
pub(in crate::modules::m02_wiki::package) struct LocalField {
    pub(in crate::modules::m02_wiki::package) name: String,
    pub(in crate::modules::m02_wiki::package) value_kind: String,
}

pub(in crate::modules::m02_wiki::package) fn local_field(
    db: &Connection,
    scope: Uuid,
    code: &str,
) -> Result<Option<LocalField>, AppError> {
    Ok(db
        .query_row(
            "SELECT name,value_kind FROM wiki_attribute_defs WHERE scope_id=?1 AND attribute_code=?2",
            params![scope.as_bytes(), code],
            |row| {
                Ok(LocalField {
                    name: row.get(0)?,
                    value_kind: row.get(1)?,
                })
            },
        )
        .optional()?)
}

pub(super) struct Options {
    importing: bool,
    mapped: BTreeMap<Uuid, Uuid>,
    inserted: BTreeSet<Uuid>,
}

impl Options {
    pub(super) fn new(importing: bool) -> Self {
        Self {
            importing,
            mapped: BTreeMap::new(),
            inserted: BTreeSet::new(),
        }
    }

    fn resolve(
        &mut self,
        tx: &Transaction<'_>,
        scope: &[u8; 16],
        code: &str,
        option: &FieldOption,
    ) -> Result<Uuid, AppError> {
        if let Some(&id) = self.mapped.get(&option.option_id) {
            return Ok(id);
        }
        // Trường của tác giả chỉ nhận tên. Phục hồi giữ nguyên bản ghi nguồn.
        let mut key = option.builtin_code.as_deref();
        if self.importing && key.is_some() {
            let builtin: bool = tx.query_row(
                "SELECT builtin FROM wiki_attribute_defs WHERE scope_id=?1 AND attribute_code=?2",
                params![scope, code],
                |r| r.get(0),
            )?;
            if !builtin {
                key = None;
            }
        }
        if self.importing
            && let Some(id) = self.match_local(tx, scope, code, &option.name, key)?
        {
            self.mapped.insert(option.option_id, id);
            return Ok(id);
        }
        let mut id = option.option_id;
        if self.importing {
            let mut occupied =
                tx.prepare_cached("SELECT 1 FROM wiki_attribute_options WHERE option_id=?1")?;
            let mut attempt = 0_u64;
            while occupied.exists([id.as_bytes()])? {
                attempt += 1;
                id = Uuid::new_v5(&option.option_id, &attempt.to_be_bytes());
            }
        }
        let inserted = tx.execute(
            "INSERT INTO wiki_attribute_options (option_id,scope_id,attribute_code,name,sort,hidden,builtin,builtin_code)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8) ON CONFLICT(option_id) DO NOTHING",
            params![id.as_bytes(),scope,code,option.name,option.sort,option.hidden,option.builtin && (option.builtin_code.is_none() || key.is_some()),key],
        )?;
        if inserted != 0 {
            self.inserted.insert(id);
        }
        self.mapped.insert(option.option_id, id);
        Ok(id)
    }

    fn match_local(
        &self,
        tx: &Transaction<'_>,
        scope: &[u8; 16],
        code: &str,
        name: &str,
        key: Option<&str>,
    ) -> Result<Option<Uuid>, AppError> {
        if let Some(key)=key && let Some(id)=tx.query_row(
            "SELECT option_id FROM wiki_attribute_options WHERE scope_id=?1 AND attribute_code=?2 AND builtin_code=?3",
            params![scope,code,key], |r| r.get(0).map(Uuid::from_bytes)
        ).optional()? {
            return Ok(Some(id));
        }
        // Gói cũ không có mã vẫn khớp theo tên với mọi lựa chọn.
        let mut query = tx.prepare_cached(
            "SELECT option_id FROM wiki_attribute_options WHERE scope_id=?1 AND attribute_code=?2 AND name=?3 AND (?4 IS NULL OR builtin_code IS NULL)",
        )?;
        let options = query.query_map(params![scope, code, name, key], |row| {
            row.get::<_, [u8; 16]>(0).map(Uuid::from_bytes)
        })?;
        let mut matched = None;
        for id in options {
            let id = id?;
            // Tùy chọn vừa tạo trong lô không thuộc tập tùy chọn có sẵn của kho.
            if !self.inserted.contains(&id) && matched.replace(id).is_some() {
                return Err(AppError::new("conflict.state")
                    .with_detail("Wiki field option name is ambiguous"));
            }
        }
        Ok(matched)
    }
}

enum Availability {
    Present,
    OutsidePackage,
    Purged,
}

fn load_reference(
    tx: &Transaction<'_>,
    profile: &Profile,
    attribute: Uuid,
    link: &Reference,
) -> Result<Availability, AppError> {
    let target = tx
        .query_row(
            "SELECT o.kind,o.lifecycle,o.presence,s.scope_kind,
            EXISTS(SELECT 1 FROM wiki_profiles WHERE profile_id=o.object_id)
         FROM objects o LEFT JOIN scopes s ON s.scope_id=o.owner_scope_id WHERE o.object_id=?1",
            [link.target_id.as_bytes()],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, Option<String>>(3)?,
                    row.get::<_, bool>(4)?,
                ))
            },
        )
        .optional()?;
    let Some((kind, lifecycle, presence, owner_kind, has_profile)) = target else {
        // N1 phải nạp đích ngoài gói trước bước ghi ref của M2.
        let reason = match link.state {
            RefState::OutsidePackage | RefState::PurgedStub => {
                "Wiki reference requires an N1 object placeholder"
            }
            _ => "Wiki reference requires its profile before loading",
        };
        return Err(unreadable(format!("{reason}: {}", link.target_id)));
    };
    if kind != PROFILE_KIND {
        return Err(
            AppError::new("db.integrity").with_detail("Wiki reference target has a different kind")
        );
    }
    let purged = lifecycle == "purged_stub";
    let outside = presence == "outside_package";
    if !purged && !outside && (presence != "present" || !has_profile) {
        return Err(unreadable("Wiki reference target is missing profile data"));
    }
    if !purged
        && !outside
        && (link.state == RefState::Library || owner_kind.as_deref() == Some("library"))
        && tx
            .prepare_cached("SELECT 1 FROM scopes WHERE scope_id=?1 AND scope_kind='story'")?
            .exists([profile.owner_scope_id.as_bytes()])?
    {
        add_shared_ref(
            tx,
            profile.owner_scope_id,
            link.target_id,
            PROFILE_KIND,
            profile.updated_utc_ms,
        )?;
    }
    tx.execute(
        "INSERT INTO wiki_attribute_refs (attribute_id,position,target_id,target_kind) VALUES (?1,?2,?3,?4)",
        params![attribute.as_bytes(),link.position,link.target_id.as_bytes(),link.target_kind],
    )?;
    Ok(if purged {
        Availability::Purged
    } else if outside {
        Availability::OutsidePackage
    } else {
        Availability::Present
    })
}

pub(super) fn equivalent(source: &[Attribute], target: &[Attribute], preserve_ids: bool) -> bool {
    source.len() == target.len()
        && source.iter().zip(target).all(|(left, right)| {
            left.attribute_id == right.attribute_id
                && left.section_code == right.section_code
                && left.attribute_code == right.attribute_code
                && left.position == right.position
                && left.updated_utc_ms == right.updated_utc_ms
                && left.definition.value_kind == right.definition.value_kind
                && match (&left.option, &right.option) {
                    (Some(left), Some(right)) if preserve_ids => left == right,
                    (Some(left), Some(right)) => match (&left.builtin_code, &right.builtin_code) {
                        (Some(a), Some(b)) => a == b,
                        _ => left.name == right.name,
                    },
                    (None, None) => left.value == right.value,
                    _ => false,
                }
                && left
                    .refs
                    .iter()
                    .map(ref_key)
                    .eq(right.refs.iter().map(ref_key))
        })
}

fn ref_key(link: &Reference) -> (i64, Uuid, &str) {
    (link.position, link.target_id, &link.target_kind)
}
