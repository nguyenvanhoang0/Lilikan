//! Hợp đồng đọc Wiki v1 của M2 trên kết nối do bên gọi giữ.

use std::{
    cmp::Reverse,
    collections::{BTreeMap, BTreeSet},
};

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use uuid::Uuid;

use crate::{
    common::{error::AppError, id::VolumeId},
    contracts::{
        ATTRIBUTE_CODE_BATCH_SIZE, validate_batch, validate_id_batch,
        wiki::v1::{
            AttributeDefinition, AttributeDefinitionsRequest, AttributeDefinitionsResult,
            AttributeKind, AttributeOption, BaseValue, BaseValuesRequest, FindByNameRequest,
            Gender, IdeaAdoption, IdeaAdoptionsRequest, Lifecycle, LinkedProfile,
            LinkedProfilesRequest, ManyValueCodesRequest, Name, NameMatch, NameRole, ProfileCard,
            ProfileGetRequest, ProfileGetResult, ProfileListItem, ProfilePage, ProfilesListRequest,
            ResolveRequest, WikiProvider,
        },
    },
    foundation::n5_search::{fold_accents, keep_accents},
};

use super::{
    PROFILE_KIND,
    adoption::read_idea_adoptions,
    definition::{Definition, ValueKind, read_definitions_in, read_options_in},
    invalid,
    lifecycle::resolve_profile_in,
    placement::{LIVE_PLACEMENTS, require_story_volume},
    profile::read_types,
    read_model::read_types_of,
    require_wiki_enabled,
};

// Giá trị của hợp đồng đọc wiki.v1.
const MAX_BATCH: usize = 500;
const DEFAULT_FIND_LIMIT: u32 = 20;
const DEFAULT_LIST_LIMIT: u32 = 50;
const MAX_LIST_LIMIT: u32 = 500;

// Cùng thứ tự khóa xếp và con trỏ của truy vấn tham chiếu wiki.v1.
type ProfileSortKey = (String, String, Uuid);

/// Đọc Wiki từ kho thật, trong ảnh chụp dữ liệu do bên gọi giữ.
/// Khi Wiki tắt ở phạm vi của hồ sơ hoặc yêu cầu, trả `contract.provider_off`, trừ `idea_adoptions`,
/// `many_value_codes` và `base_values`.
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

    fn linked_profiles(
        &self,
        tx: &Transaction<'_>,
        request: LinkedProfilesRequest,
    ) -> Result<Vec<LinkedProfile>, AppError> {
        <Self as WikiProvider<Connection>>::linked_profiles(self, tx, request)
    }

    fn idea_adoptions(
        &self,
        tx: &Transaction<'_>,
        request: IdeaAdoptionsRequest,
    ) -> Result<Vec<IdeaAdoption>, AppError> {
        <Self as WikiProvider<Connection>>::idea_adoptions(self, tx, request)
    }

    fn attribute_definitions(
        &self,
        tx: &Transaction<'_>,
        request: AttributeDefinitionsRequest,
    ) -> Result<AttributeDefinitionsResult, AppError> {
        <Self as WikiProvider<Connection>>::attribute_definitions(self, tx, request)
    }

    fn many_value_codes(
        &self,
        tx: &Transaction<'_>,
        request: ManyValueCodesRequest,
    ) -> Result<Vec<String>, AppError> {
        <Self as WikiProvider<Connection>>::many_value_codes(self, tx, request)
    }

    fn base_values(
        &self,
        tx: &Transaction<'_>,
        request: BaseValuesRequest,
    ) -> Result<Vec<BaseValue>, AppError> {
        <Self as WikiProvider<Connection>>::base_values(self, tx, request)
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
            if let Some(scope) = owner_scope(conn, current, PROFILE_KIND)?
                && checked_scopes.insert(scope)
            {
                require_provider(conn, scope)?;
            }
            match read_card(conn, id, current)? {
                Some(card) => result.profiles.push(card),
                None => result.missing.push(id),
            }
        }
        read_genders(conn, &mut result.profiles)?;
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
        for known in read_known_names(conn, request.scope_id, request.language_tag.as_deref())? {
            let KnownName {
                profile_id,
                text: matched_text,
                role,
            } = known;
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
            if priority_within_profile(&item) < priority_within_profile(best) {
                *best = item;
            }
        }

        let mut matches: Vec<_> = matches.into_values().collect();
        // Mọi ứng viên đã có cùng khóa bỏ dấu của truy vấn.
        matches.sort_by_key(|item| (!item.exact, item.profile_id));
        matches.truncate(request.limit.unwrap_or(DEFAULT_FIND_LIMIT) as usize);
        Ok(matches)
    }

    fn profiles_list(
        &self,
        conn: &Connection,
        request: ProfilesListRequest,
    ) -> Result<ProfilePage, AppError> {
        require_provider(conn, request.scope_id)?;
        list_profiles(conn, request)
    }

    fn resolve(&self, conn: &Connection, request: ResolveRequest) -> Result<Uuid, AppError> {
        let id = resolve_profile_in(conn, request.id)?;
        if let Some(scope) = owner_scope(conn, id, PROFILE_KIND)? {
            require_provider(conn, scope)?;
        }
        Ok(id)
    }

    fn linked_profiles(
        &self,
        conn: &Connection,
        request: LinkedProfilesRequest,
    ) -> Result<Vec<LinkedProfile>, AppError> {
        let scope = owner_scope(conn, request.doc_id, "doc")?
            .ok_or_else(|| AppError::new("notfound.object"))?;
        require_provider(conn, scope)?;

        // Chọn quyết định trước khi lọc từ chối để không làm sống lại xác nhận cũ.
        let mut statement = conn.prepare(
            "SELECT link.profile_id, COUNT(*)
             FROM text_anchors AS anchor
             JOIN anchor_revisions AS current ON current.anchor_id = anchor.anchor_id
                 AND current.binding_no = anchor.current_binding_no
             JOIN wiki_text_links AS link ON link.anchor_id = anchor.anchor_id
                 AND link.binding_no = (
                     SELECT decision.binding_no FROM wiki_text_links AS decision
                     WHERE decision.anchor_id = anchor.anchor_id
                       AND decision.context_id = anchor.context_id
                       AND decision.binding_no <= anchor.current_binding_no
                     ORDER BY decision.binding_no DESC LIMIT 1
                 )
             WHERE anchor.doc_id = ?1
               AND (?2 IS NULL OR current.revision_id = ?2)
               AND current.attachment_code <> 'lost'
               AND link.confirm_code = 'confirmed'
             GROUP BY link.profile_id",
        )?;
        let counts = statement.query_map(
            params![
                request.doc_id.as_bytes(),
                request.revision_id.as_ref().map(Uuid::as_bytes),
            ],
            |row| Ok((Uuid::from_bytes(row.get(0)?), row.get::<_, i64>(1)?)),
        )?;
        let mut counts_by_destination = BTreeMap::new();
        for count in counts {
            let (id, link_count) = count?;
            let destination = resolve_profile_in(conn, id)?;
            *counts_by_destination.entry(destination).or_insert(0) += link_count;
        }

        let mut available = conn
            .prepare("SELECT 1 FROM objects WHERE object_id = ?1 AND lifecycle <> 'purged_stub'")?;
        let mut result = Vec::new();
        for (profile_id, link_count) in counts_by_destination {
            if available.exists([profile_id.as_bytes()])? {
                result.push(LinkedProfile {
                    profile_id,
                    link_count,
                });
            }
        }
        result.sort_unstable_by_key(|profile| (Reverse(profile.link_count), profile.profile_id));
        Ok(result)
    }

    fn idea_adoptions(
        &self,
        conn: &Connection,
        request: IdeaAdoptionsRequest,
    ) -> Result<Vec<IdeaAdoption>, AppError> {
        read_idea_adoptions(conn, &request)
    }

    fn attribute_definitions(
        &self,
        conn: &Connection,
        request: AttributeDefinitionsRequest,
    ) -> Result<AttributeDefinitionsResult, AppError> {
        validate_batch("codes", request.codes.len(), &ATTRIBUTE_CODE_BATCH_SIZE)?;
        require_provider(conn, request.scope_id)?;

        let mut found: BTreeMap<_, _> =
            read_definitions_in(conn, request.scope_id, &request.codes)?
                .into_iter()
                .map(|definition| (definition.code.clone(), published(definition)))
                .collect();
        for (code, option) in read_options_in(conn, request.scope_id, &request.codes)? {
            // Đổi kiểu trường giữ tùy chọn đã lưu, nhưng chỉ kiểu `option` mới dùng chúng.
            if let Some(field) = found.get_mut(&code)
                && field.kind == AttributeKind::Option
            {
                field.options.push(AttributeOption {
                    option_id: option.id,
                    label: option.name,
                    hidden: option.hidden,
                });
            }
        }

        let mut result = AttributeDefinitionsResult {
            items: Vec::new(),
            missing: Vec::new(),
        };
        for code in request.codes {
            match found.get(&code) {
                Some(field) => result.items.push(field.clone()),
                None => result.missing.push(code),
            }
        }
        Ok(result)
    }

    fn many_value_codes(
        &self,
        conn: &Connection,
        request: ManyValueCodesRequest,
    ) -> Result<Vec<String>, AppError> {
        validate_batch("codes", request.codes.len(), &ATTRIBUTE_CODE_BATCH_SIZE)?;
        Ok(conn
            .prepare_cached(
                "SELECT attribute_code FROM wiki_attribute_defs
                 WHERE scope_id = ?1 AND many = 1
                   AND attribute_code IN (SELECT value FROM json_each(?2))
                 ORDER BY attribute_code",
            )?
            .query_map(
                params![
                    request.scope_id.as_bytes(),
                    serde_json::json!(request.codes).to_string()
                ],
                |row| row.get(0),
            )?
            .collect::<Result<_, _>>()?)
    }

    fn base_values(
        &self,
        conn: &Connection,
        request: BaseValuesRequest,
    ) -> Result<Vec<BaseValue>, AppError> {
        validate_id_batch("profile_ids", request.profile_ids.len())?;
        validate_batch("codes", request.codes.len(), &ATTRIBUTE_CODE_BATCH_SIZE)?;
        let ids: Vec<_> = request
            .profile_ids
            .iter()
            .map(|id| id.simple().to_string())
            .collect();
        let mut query = conn.prepare_cached(
            "SELECT profile_id, attribute_code, value FROM (
                 SELECT profile_id, attribute_code, value, row_number() OVER (
                     PARTITION BY profile_id, attribute_code
                     ORDER BY section_code, position, attribute_id
                 ) AS place
                 FROM wiki_attributes
                 WHERE profile_id IN (SELECT unhex(value) FROM json_each(?1))
                   AND attribute_code IN (SELECT value FROM json_each(?2))
             ) WHERE place = 1 ORDER BY profile_id, attribute_code",
        )?;
        let rows = query.query_map(
            params![
                serde_json::json!(ids).to_string(),
                serde_json::json!(request.codes).to_string()
            ],
            |row| {
                Ok((
                    Uuid::from_bytes(row.get(0)?),
                    row.get(1)?,
                    row.get::<_, String>(2)?,
                ))
            },
        )?;
        rows.map(|row| {
            let (profile_id, attribute_code, value) = row?;
            Ok(BaseValue {
                profile_id,
                attribute_code,
                value: serde_json::from_str(&value).map_err(|_| AppError::new("db.integrity"))?,
            })
        })
        .collect()
    }
}

fn published(definition: Definition) -> AttributeDefinition {
    AttributeDefinition {
        code: definition.code,
        label: definition.name,
        kind: match definition.kind {
            ValueKind::Text => AttributeKind::Text,
            ValueKind::Number => AttributeKind::Number,
            ValueKind::Date => AttributeKind::Date,
            ValueKind::Option => AttributeKind::Option,
            ValueKind::Ref => AttributeKind::Ref,
        },
        unit: definition.unit,
        options: Vec::new(),
        hidden: definition.hidden,
        many: definition.many,
    }
}

pub(super) fn require_provider(conn: &Connection, scope: Uuid) -> Result<(), AppError> {
    require_wiki_enabled(conn, scope).map_err(|error| {
        if error.code == "module.off" {
            AppError::new("contract.provider_off").with_detail(super::WIKI_FEATURE)
        } else {
            error
        }
    })
}

fn owner_scope(conn: &Connection, id: Uuid, kind: &str) -> Result<Option<Uuid>, AppError> {
    let scope: Option<Option<[u8; 16]>> = conn
        .query_row(
            "SELECT owner_scope_id FROM objects WHERE object_id = ?1 AND kind = ?2",
            params![id.as_bytes(), kind],
            |row| row.get(0),
        )
        .optional()?;
    Ok(scope.flatten().map(Uuid::from_bytes))
}

// Dùng ID hiện hành để các thẻ cùng đích nhận cùng mã trong một lượt đọc.
fn read_genders(conn: &Connection, cards: &mut [ProfileCard]) -> Result<(), AppError> {
    if cards.is_empty() {
        return Ok(());
    }
    let marks = std::iter::repeat_n("?", cards.len())
        .collect::<Vec<_>>()
        .join(",");
    let mut stmt=conn.prepare(&format!("SELECT a.profile_id,min(op.builtin_code)
 FROM wiki_attributes a JOIN objects o ON o.object_id=a.profile_id
 JOIN wiki_attribute_defs d ON d.scope_id=o.owner_scope_id AND d.attribute_code=a.attribute_code
 LEFT JOIN wiki_attribute_options op ON op.scope_id=d.scope_id AND op.attribute_code=d.attribute_code
 AND op.option_id=unhex(replace(json_extract(a.value,'$'),'-',''))
 WHERE a.profile_id IN ({marks}) AND a.attribute_code='gender' AND d.builtin=1 AND d.value_kind='option'
 GROUP BY a.profile_id HAVING count(DISTINCT op.builtin_code)=1 AND count(*)=count(op.builtin_code)"))?;
    let codes = stmt
        .query_map(
            rusqlite::params_from_iter(cards.iter().map(|c| c.id.as_bytes())),
            |r| Ok((Uuid::from_bytes(r.get(0)?), r.get::<_, String>(1)?)),
        )?
        .collect::<rusqlite::Result<BTreeMap<_, _>>>()?;
    use super::catalog::{Gender as CatalogGender, gender_from_code};
    for card in cards {
        card.gender = codes
            .get(&card.id)
            .and_then(|code| gender_from_code(code))
            .map(|gender| match gender {
                CatalogGender::Male => Gender::Male,
                CatalogGender::Female => Gender::Female,
                CatalogGender::Other => Gender::Other,
            });
    }
    Ok(())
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
        gender: None,
        redirected_from: (requested != id).then_some(requested),
    }))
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

fn priority_within_profile(item: &NameMatch) -> (bool, bool) {
    (!item.exact, item.role != NameRole::Primary)
}

/// Liệt kê hồ sơ nội bộ kể cả khi Wiki tắt. Giới hạn và con trỏ sai trả `input.invalid`.
pub fn list_profiles(
    conn: &Connection,
    request: ProfilesListRequest,
) -> Result<ProfilePage, AppError> {
    let (page, _) = list_in_scopes(
        conn,
        Some(request.scope_id),
        None,
        request.types,
        request.after,
        request.limit,
    )?;
    Ok(page)
}

// Chỉ duyệt theo chủ sở hữu, không nối các lần dùng chung vào tập toàn kho.
// Cả danh mục lẫn danh sách phải loại cùng một tập Truyện.
pub(super) const ACTIVE_SCOPES: &str = "SELECT s.scope_id FROM scopes s
 JOIN objects root ON root.object_id = s.scope_id
 WHERE root.lifecycle = 'active' AND root.presence = 'present'";

pub(super) fn list_in_scopes(
    conn: &Connection,
    scope_id: Option<Uuid>,
    volume_id: Option<VolumeId>,
    types: Option<Vec<String>>,
    after: Option<String>,
    limit: Option<u32>,
) -> Result<(ProfilePage, usize), AppError> {
    let limit = limit.unwrap_or(DEFAULT_LIST_LIMIT);
    if !(1..=MAX_LIST_LIMIT).contains(&limit) {
        return Err(invalid("limit"));
    }
    let limit = limit as usize;
    if let Some(volume) = volume_id {
        require_story_volume(conn, scope_id.ok_or_else(|| invalid("scope_id"))?, volume)?;
    }
    let after: Option<ProfileSortKey> = after
        .as_deref()
        .map(|after| serde_json::from_str(after).map_err(|_| invalid("after")))
        .transpose()?;
    let types = types
        .filter(|types| !types.is_empty())
        .map(|types| serde_json::json!(types).to_string());

    // Tính khóa bỏ dấu bằng cùng bộ phân tích với tìm tên, trên số hồ sơ trong phạm vi.
    let visibility = if scope_id.is_some() {
        format!(
            "{VISIBLE} SELECT p.profile_id, p.title FROM wiki_profiles p
          JOIN objects o ON o.object_id = p.profile_id
          WHERE (o.owner_scope_id = ?1 OR o.object_id IN shared)"
        )
    } else {
        format!(
            "SELECT p.profile_id, p.title FROM wiki_profiles p
          JOIN objects o ON o.object_id = p.profile_id
          WHERE o.owner_scope_id IN ({ACTIVE_SCOPES})"
        )
    };
    let mut query = conn.prepare(&format!("{visibility} AND o.lifecycle = 'active' AND o.presence = 'present'
               AND NOT EXISTS (SELECT 1 FROM wiki_redirects r WHERE r.from_profile_id = p.profile_id)
               AND (?2 IS NULL OR EXISTS (
                 SELECT 1 FROM wiki_profile_types t JOIN json_each(?2) f ON f.value = t.type_code
                 WHERE t.profile_id = p.profile_id
               ))
               AND (?3 IS NULL OR NOT EXISTS (
                 {LIVE_PLACEMENTS} AND wp.profile_id = p.profile_id AND wp.volume_id <> ?3
               ))"),
        )?;
    let rows = query.query_map(
        params![
            scope_id.as_ref().map(Uuid::as_bytes),
            types,
            volume_id.map(|id| id.to_bytes())
        ],
        |row| {
            let id = Uuid::from_bytes(row.get(0)?);
            let title = row.get::<_, String>(1)?;
            Ok((fold_accents(&title), title, id))
        },
    )?;
    let mut keys = rows.collect::<Result<Vec<_>, _>>()?;
    let total = keys.len();
    if let Some(after) = after {
        keys.retain(|key| key > &after);
    }
    keys.sort_unstable();
    let has_more = keys.len() > limit;
    keys.truncate(limit);
    let next = if has_more {
        keys.last().map(|key| serde_json::json!(key).to_string())
    } else {
        None
    };
    let ids: Vec<_> = keys.iter().map(|(_, _, id)| *id).collect();
    let mut types = read_types_of(conn, &ids)?;
    let items = keys
        .into_iter()
        .map(|(_, title, id)| ProfileListItem {
            id,
            title,
            types: types.remove(&id).unwrap_or_default(),
        })
        .collect();
    Ok((ProfilePage { items, next }, total))
}

// Đi xuôi từ ID đã tham chiếu trước khi tìm ngược các tên cũ của hồ sơ đích.
/// Một tên đang tìm được trong Truyện hay Thư viện, theo hồ sơ hiện hành.
pub(super) struct KnownName {
    pub profile_id: Uuid,
    pub text: String,
    role: String,
}

/// Tiêu đề và tên đã xác nhận của mọi hồ sơ đang dùng thấy được từ `scope`, kể cả tên của hồ sơ đã
/// gộp vào. `language` trống thì lấy mọi ngôn ngữ.
pub(super) fn read_known_names(
    conn: &Connection,
    scope: Uuid,
    language: Option<&str>,
) -> Result<Vec<KnownName>, AppError> {
    let mut query = conn.prepare(&format!(
        "{VISIBLE} , candidates(id, target) AS (
           SELECT p.profile_id, p.profile_id
           FROM wiki_profiles p JOIN objects o ON o.object_id = p.profile_id
           WHERE (o.owner_scope_id = ?1 OR o.object_id IN shared) AND o.lifecycle = 'active' AND o.presence = 'present'
             AND NOT EXISTS (SELECT 1 FROM wiki_redirects r WHERE r.from_profile_id = p.profile_id)
           UNION
           SELECT r.from_profile_id, c.target
           FROM wiki_redirects r JOIN candidates c ON r.to_profile_id = c.id
           JOIN objects o ON o.object_id = r.from_profile_id
           JOIN objects target ON target.object_id = c.target
           WHERE o.owner_scope_id = target.owner_scope_id AND o.lifecycle = 'active' AND o.presence = 'present'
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
         ORDER BY 1, 2, 3"
    ))?;
    let names = query
        .query_map(params![scope.as_bytes(), language], |row| {
            Ok(KnownName {
                profile_id: Uuid::from_bytes(row.get(0)?),
                text: row.get(1)?,
                role: row.get(2)?,
            })
        })?
        .collect::<Result<_, _>>()?;
    Ok(names)
}

pub(super) const VISIBLE: &str = "WITH RECURSIVE shared(id) AS (
 SELECT object_id FROM scope_shared_refs WHERE using_scope_id=?1 AND object_kind='wiki_profile'
 UNION SELECT r.to_profile_id FROM wiki_redirects r JOIN shared ON shared.id=r.from_profile_id
)";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_limits_match_the_wiki_contract_catalog() {
        let wiki: toml::Value = toml::from_str(include_str!(
            "../../../../../docs/phat-trien/hop-dong/doc/wiki.v1.toml"
        ))
        .unwrap();
        let methods = &wiki["phuong_thuc"];
        assert_eq!(
            methods["profile_get"]["tham_so"]["ids"].as_str(),
            Some(format!("Id[] (1–{MAX_BATCH})").as_str()),
        );
        assert_eq!(
            methods["find_by_name"]["tham_so"]["limit"].as_str(),
            Some(format!("int (mặc định {DEFAULT_FIND_LIMIT})").as_str()),
        );
        assert_eq!(
            methods["profiles_list"]["tham_so"]["limit"].as_str(),
            Some(format!("int (mặc định {DEFAULT_LIST_LIMIT}, tối đa {MAX_LIST_LIMIT})").as_str()),
        );
    }

    #[test]
    fn family_card_gender() {
        // Nghiệm thu P-M71: đọc theo mã, kể cả sau đổi tên và gộp.
        use super::super::{
            catalog::initialize_scope,
            definition::*,
            lifecycle::merge_profiles,
            profile::{NewProfile, create_profile},
            tests::set_wiki_level,
            value::*,
        };
        use crate::{
            common::{file_ops::TempDir, id::OpId},
            foundation::{
                n1_vault::storage::{DbFile, Vault},
                n2_library::{LibStoryCreateReq, lib_story_create},
                n6_framework::configuration::{ModuleLevel, ScopeTarget},
            },
        };
        use serde_json::json;
        let dir = TempDir::new();
        let v = Vault::open(&dir.0).unwrap();
        let story = lib_story_create(&v, LibStoryCreateReq { op_id: OpId::new() }, 1)
            .unwrap()
            .story_id;
        set_wiki_level(&v, ScopeTarget::Story(story), ModuleLevel::Basic);
        initialize_scope(&v, story.0, 2).unwrap();
        let ids = ["A", "B", "C", "D", "E"].map(|title| {
            create_profile(
                &v,
                &NewProfile {
                    op_id: OpId::new(),
                    scope_id: story.0,
                    title,
                    type_codes: &["character"],
                },
                3,
            )
            .unwrap()
        });
        let opts = list_selectable_options(&v, story.0, "gender").unwrap();
        let extra = add_option(&v, story.0, "gender", "Custom", 4).unwrap();
        for (&profile_id, option) in ids.iter().zip([opts[1].id, opts[0].id, extra, opts[2].id]) {
            v.write(DbFile::Workspace,|tx|{tx.execute("INSERT OR IGNORE INTO wiki_sections(profile_id,section_code) VALUES(?,'overview')",[profile_id.as_bytes()])?;Ok(())}).unwrap();
            set_attribute(
                &v,
                &SetAttribute {
                    id: Uuid::new_v4(),
                    profile_id,
                    section_code: "overview",
                    attribute_code: "gender",
                    position: 0,
                    value: &AttributeValue::Option(option),
                },
                5,
            )
            .unwrap();
        }
        rename_option(&v, opts[0].id, "Renamed").unwrap();
        merge_profiles(&v, OpId::new(), ids[4], ids[0], 6).unwrap();
        let result = v
            .read(DbFile::Workspace, |c| {
                WikiReadProvider.profile_get(c, ProfileGetRequest { ids: ids.into() })
            })
            .unwrap();
        let mut schema: serde_json::Value = serde_json::from_str(include_str!(
            "../../../../../docs/phat-trien/hop-dong/json/wiki.v1.schema.json"
        ))
        .unwrap();
        let check = json!({"$defs":schema["$defs"].take(),"$ref":"#/$defs/ProfileGetResult"});
        jsonschema::validator_for(&check)
            .unwrap()
            .validate(&json!(result))
            .unwrap();
        assert_eq!(result.profiles.len(), 5);
        assert!(json!(result.profiles[2]).get("gender").is_none());
        assert_eq!(result.profiles[3].gender, Some(Gender::Other));
        for (card, want) in result.profiles.iter().zip([
            json!("female"),
            json!("male"),
            json!(null),
            json!("other"),
            json!("female"),
        ]) {
            assert_eq!(json!(card)["gender"], want);
        }
    }
}
