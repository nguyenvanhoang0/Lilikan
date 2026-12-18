//! Hợp đồng đọc Wiki v1 của M2 trên kết nối do bên gọi giữ.

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use uuid::Uuid;

use crate::{
    common::error::AppError,
    contracts::wiki::v1::{
        FindByNameRequest, Lifecycle, Name, NameMatch, NameRole, ProfileCard, ProfileGetRequest,
        ProfileGetResult, ProfileListItem, ProfilePage, ProfilesListRequest, ResolveRequest,
        WikiProvider,
    },
    foundation::n5_search::{fold_accents, keep_accents},
};

use super::{PROFILE_KIND, invalid, lifecycle::resolve_profile_in, require_wiki_enabled};

// Giá trị của hợp đồng đọc wiki.v1.
const MAX_BATCH: usize = 500;
const DEFAULT_FIND_LIMIT: u32 = 20;
const DEFAULT_LIST_LIMIT: u32 = 50;
const MAX_LIST_LIMIT: u32 = 500;

/// Đọc Wiki từ kho thật, trong ảnh chụp dữ liệu do bên gọi giữ.
/// Khi Wiki tắt ở phạm vi của hồ sơ hoặc yêu cầu, trả `contract.provider_off`.
#[derive(Clone, Copy, Debug, Default)]
pub struct WikiReadProvider;

impl WikiProvider<Transaction<'_>> for WikiReadProvider {
    fn profile_get(
        &self,
        tx: &Transaction<'_>,
        request: ProfileGetRequest,
    ) -> Result<ProfileGetResult, AppError> {
        <Self as WikiProvider<Connection>>::profile_get(self, tx, request)
    }

    fn find_by_name(
        &self,
        tx: &Transaction<'_>,
        request: FindByNameRequest,
    ) -> Result<Vec<NameMatch>, AppError> {
        <Self as WikiProvider<Connection>>::find_by_name(self, tx, request)
    }

    fn profiles_list(
        &self,
        tx: &Transaction<'_>,
        request: ProfilesListRequest,
    ) -> Result<ProfilePage, AppError> {
        <Self as WikiProvider<Connection>>::profiles_list(self, tx, request)
    }

    fn resolve(&self, tx: &Transaction<'_>, request: ResolveRequest) -> Result<Uuid, AppError> {
        <Self as WikiProvider<Connection>>::resolve(self, tx, request)
    }
}

impl WikiProvider<Connection> for WikiReadProvider {
    fn profile_get(
        &self,
        conn: &Connection,
        request: ProfileGetRequest,
    ) -> Result<ProfileGetResult, AppError> {
        if !(1..=MAX_BATCH).contains(&request.ids.len()) {
            return Err(invalid("ids"));
        }

        let mut checked_scopes = BTreeSet::new();
        let mut result = ProfileGetResult {
            profiles: Vec::new(),
            missing: Vec::new(),
        };
        for id in request.ids {
            let current = resolve_profile_in(conn, id)?;
            if let Some(scope) = owner_scope(conn, current)?
                && checked_scopes.insert(scope)
            {
                require_provider(conn, scope)?;
            }
            match read_card(conn, id, current)? {
                Some(card) => result.profiles.push(card),
                None => result.missing.push(id),
            }
        }
        Ok(result)
    }

    fn find_by_name(
        &self,
        conn: &Connection,
        request: FindByNameRequest,
    ) -> Result<Vec<NameMatch>, AppError> {
        require_provider(conn, request.scope_id)?;
        let key = fold_accents(&request.text);
        let exact_key = keep_accents(&request.text).to_lowercase();
        let mut matches = BTreeMap::<_, NameMatch>::new();
        let mut query = conn.prepare(
            "WITH RECURSIVE candidates(id, target) AS (
               SELECT p.profile_id, p.profile_id
               FROM wiki_profiles p JOIN objects o ON o.object_id = p.profile_id
               WHERE o.owner_scope_id = ?1 AND o.lifecycle = 'active' AND o.presence = 'present'
                 AND NOT EXISTS (SELECT 1 FROM wiki_redirects r WHERE r.from_profile_id = p.profile_id)
               UNION
               SELECT r.from_profile_id, c.target
               FROM wiki_redirects r JOIN candidates c ON r.to_profile_id = c.id
               JOIN objects o ON o.object_id = r.from_profile_id
               WHERE o.owner_scope_id = ?1 AND o.lifecycle = 'active' AND o.presence = 'present'
             )
             SELECT c.target, n.name_text,
               CASE WHEN c.id <> c.target AND n.name_role = 'primary' THEN 'alias' ELSE n.name_role END
             FROM candidates c JOIN wiki_names n ON n.profile_id = c.id
             WHERE n.review_code = 'confirmed' AND (?2 IS NULL OR n.language_tag = ?2)
             UNION ALL
             SELECT c.target, p.title, CASE WHEN c.id = c.target THEN 'primary' ELSE 'alias' END
             FROM candidates c JOIN wiki_profiles p ON p.profile_id = c.id
             WHERE ?2 IS NULL AND NOT EXISTS (
               SELECT 1 FROM wiki_names n WHERE n.profile_id = c.id AND n.name_text = p.title
                 AND n.name_role = 'primary' AND n.review_code = 'confirmed'
             )
             ORDER BY 1, 2, 3",
        )?;
        let rows = query.query_map(
            params![request.scope_id.as_bytes(), request.language_tag],
            |row| {
                Ok((
                    Uuid::from_bytes(row.get(0)?),
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                ))
            },
        )?;
        for row in rows {
            let (profile_id, matched_text, role) = row?;
            if fold_accents(&matched_text) != key {
                continue;
            }
            let item = NameMatch {
                profile_id,
                exact: keep_accents(&matched_text).to_lowercase() == exact_key,
                matched_text,
                role: name_role(&role)?,
            };
            let best = matches.entry(profile_id).or_insert_with(|| item.clone());
            if match_priority(&item) < match_priority(best) {
                *best = item;
            }
        }

        let mut matches: Vec<_> = matches.into_values().collect();
        matches.sort_by_key(|item| (match_priority(item), item.profile_id));
        matches.truncate(request.limit.unwrap_or(DEFAULT_FIND_LIMIT) as usize);
        Ok(matches)
    }

    fn profiles_list(
        &self,
        conn: &Connection,
        request: ProfilesListRequest,
    ) -> Result<ProfilePage, AppError> {
        require_provider(conn, request.scope_id)?;
        let limit = request.limit.unwrap_or(DEFAULT_LIST_LIMIT);
        if limit > MAX_LIST_LIMIT {
            return Err(invalid("limit"));
        }
        let after = request.after.as_deref().map(parse_cursor).transpose()?;
        if limit == 0 {
            return Ok(ProfilePage {
                items: Vec::new(),
                next: None,
            });
        }

        let types = request
            .types
            .map(|types| serde_json::json!(types).to_string());
        let mut query = conn.prepare(
            "SELECT p.profile_id, p.title
             FROM wiki_profiles p JOIN objects o ON o.object_id = p.profile_id
             WHERE o.owner_scope_id = ?1 AND o.lifecycle = 'active' AND o.presence = 'present'
               AND NOT EXISTS (SELECT 1 FROM wiki_redirects r WHERE r.from_profile_id = p.profile_id)
               AND (?2 IS NULL OR EXISTS (
                 SELECT 1 FROM wiki_profile_types t JOIN json_each(?2) f ON f.value = t.type_code
                 WHERE t.profile_id = p.profile_id
               ))
               AND (?3 IS NULL OR (p.title, p.profile_id) > (?3, ?4))
             ORDER BY p.title, p.profile_id LIMIT ?5",
        )?;
        let heads = query.query_map(
            params![
                request.scope_id.as_bytes(),
                types,
                after.as_ref().map(|(_, title)| title),
                after.as_ref().map(|(id, _)| id.as_bytes().as_slice()),
                limit + 1,
            ],
            |row| Ok((Uuid::from_bytes(row.get(0)?), row.get::<_, String>(1)?)),
        )?;
        let mut heads = heads.collect::<Result<Vec<_>, _>>()?;
        let next = if heads.len() > limit as usize {
            heads.pop();
            heads.last().map(|(id, title)| format!("{id}:{title}"))
        } else {
            None
        };
        let items = heads
            .into_iter()
            .map(|(id, title)| {
                Ok(ProfileListItem {
                    id,
                    title,
                    types: read_types(conn, id)?,
                })
            })
            .collect::<Result<_, AppError>>()?;
        Ok(ProfilePage { items, next })
    }

    fn resolve(&self, conn: &Connection, request: ResolveRequest) -> Result<Uuid, AppError> {
        let id = resolve_profile_in(conn, request.id)?;
        if let Some(scope) = owner_scope(conn, id)? {
            require_provider(conn, scope)?;
        }
        Ok(id)
    }
}

fn require_provider(conn: &Connection, scope: Uuid) -> Result<(), AppError> {
    require_wiki_enabled(conn, scope).map_err(|error| {
        if error.code == "module.off" {
            AppError::new("contract.provider_off").with_detail(super::WIKI_FEATURE)
        } else {
            error
        }
    })
}

fn owner_scope(conn: &Connection, id: Uuid) -> Result<Option<Uuid>, AppError> {
    let scope: Option<Option<[u8; 16]>> = conn
        .query_row(
            "SELECT owner_scope_id FROM objects WHERE object_id = ?1 AND kind = ?2",
            params![id.as_bytes(), PROFILE_KIND],
            |row| row.get(0),
        )
        .optional()?;
    Ok(scope.flatten().map(Uuid::from_bytes))
}

fn read_card(
    conn: &Connection,
    requested: Uuid,
    id: Uuid,
) -> Result<Option<ProfileCard>, AppError> {
    let head = conn.query_row(
        "SELECT p.title, p.summary, o.lifecycle = 'archived'
         FROM wiki_profiles p JOIN objects o ON o.object_id = p.profile_id
         WHERE p.profile_id = ?1 AND o.kind = ?2 AND o.presence = 'present' AND o.lifecycle <> 'purged_stub'",
        params![id.as_bytes(), PROFILE_KIND],
        |row| Ok((row.get::<_, String>(0)?, row.get(1)?, row.get::<_, bool>(2)?)),
    ).optional()?;
    let Some((title, summary, archived)) = head else {
        return Ok(None);
    };
    let mut query = conn.prepare(
        "SELECT name_text, language_tag, name_role FROM wiki_names
         WHERE profile_id = ?1 AND review_code = 'confirmed'
           AND NOT (name_role = 'primary' AND name_text = ?2)
         ORDER BY name_text, language_tag, name_role",
    )?;
    let rows = query.query_map(params![id.as_bytes(), title], |row| {
        Ok((row.get(0)?, row.get(1)?, row.get::<_, String>(2)?))
    })?;
    let names = rows
        .map(|row| {
            let (text, language_tag, role) = row?;
            Ok(Name {
                text,
                language_tag,
                role: name_role(&role)?,
            })
        })
        .collect::<Result<_, AppError>>()?;

    Ok(Some(ProfileCard {
        id,
        title,
        summary,
        names,
        types: read_types(conn, id)?,
        lifecycle: if archived {
            Lifecycle::Archived
        } else {
            Lifecycle::Active
        },
        redirected_from: (requested != id).then_some(requested),
    }))
}

fn read_types(conn: &Connection, id: Uuid) -> Result<Vec<String>, AppError> {
    let mut query = conn.prepare(
        "SELECT type_code FROM wiki_profile_types WHERE profile_id = ?1 ORDER BY type_code",
    )?;
    Ok(query
        .query_map([id.as_bytes()], |row| row.get(0))?
        .collect::<Result<_, _>>()?)
}

fn name_role(role: &str) -> Result<NameRole, AppError> {
    match role {
        "primary" => Ok(NameRole::Primary),
        "alias" => Ok(NameRole::Alias),
        "title" => Ok(NameRole::Title),
        "nickname" => Ok(NameRole::Nickname),
        "translated" => Ok(NameRole::Translated),
        _ => Err(AppError::new("db.integrity").with_detail("Unknown Wiki name role")),
    }
}

fn match_priority(item: &NameMatch) -> (bool, bool) {
    (!item.exact, item.role != NameRole::Primary)
}

fn parse_cursor(cursor: &str) -> Result<(Uuid, &str), AppError> {
    let (id, title) = cursor.split_once(':').ok_or_else(|| invalid("after"))?;
    Ok((id.parse().map_err(|_| invalid("after"))?, title))
}
