//! Chụp hồ sơ và các phần phụ thuộc từ cùng ảnh đọc của N1.

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{Connection, OptionalExtension};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use uuid::{Builder, Uuid};

use super::{
    super::lifecycle::{Dropped, displaced_in},
    PROFILE_KIND,
    chapter_marks::ChapterMarks,
    placed::Candidates,
    records::{
        ADOPTION, AttributeDef, CATALOG, CHAPTER_REVIEW, CITATION, Catalog, Details, KeptStub,
        MERGE, Merge, MergeLog, Profile, Record, Redirect, RefState, SUGGESTION_MARK, ScopeKind,
        SectionCatalog, TEXT_LINK, TypeCatalog, VERSION, unreadable,
    },
};
use crate::{
    common::error::AppError,
    foundation::n1_vault::package::{ExternalEndpoint, ModuleRecords, PackageSelection},
};

pub(super) fn capture(
    db: &Connection,
    selection: &PackageSelection,
) -> Result<ModuleRecords, AppError> {
    let mut query = db.prepare(
        "SELECT object_id,owner_scope_id,presence='outside_package'
         FROM objects WHERE kind=?1 AND lifecycle<>'purged_stub'
             AND presence IN ('present','outside_package')
         ORDER BY object_id",
    )?;
    let mut pending = BTreeSet::new();
    let mut usage = BTreeMap::<Uuid, CatalogUsage>::new();
    let rows = query.query_map([PROFILE_KIND], |row| {
        Ok((
            row.get::<_, [u8; 16]>(0).map(Uuid::from_bytes)?,
            row.get::<_, Option<[u8; 16]>>(1)?.map(Uuid::from_bytes),
            row.get::<_, bool>(2)?,
        ))
    })?;
    for row in rows {
        let (id, owner, outside) = row?;
        if !selection.contains_object(id) {
            continue;
        }
        if outside {
            // Dấu đã biết chủ đi theo phạm vi, kể cả khi không có trường ref trong gói.
            if let Some(owner) = owner {
                usage.entry(owner).or_default().outside_profile_ids.push(id);
            }
        } else {
            pending.insert(id);
        }
    }

    let placed = Candidates::read(db, selection)?;
    let mut marks = ChapterMarks::read(db, selection)?;
    pending.extend(placed.merged_into(db, selection, marks.profiles())?);

    let mut output = ModuleRecords::default();
    let mut visited = BTreeSet::new();
    let mut merges = BTreeSet::new();
    let mut endpoints = BTreeSet::new();
    let mut purged_targets = BTreeSet::new();
    while let Some(id) = pending.pop_first() {
        if !visited.insert(id) {
            continue;
        }
        let mut profile = read_profile(db, id)?
            .ok_or_else(|| unreadable(format!("Missing Wiki profile {id}")))?;
        let details = profile
            .details
            .as_mut()
            .ok_or_else(|| unreadable("Missing details in captured Wiki profile"))?;
        collect_dependencies(db, details, &mut output)?;
        let used = usage.entry(profile.owner_scope_id).or_default();
        used.add(details);
        used.definitions = true;
        // Chuyển hướng của hồ sơ đã chọn có thể là đường duy nhất tới đích đã dọn.
        let mut purged = read_purged_destination(db, id)?
            .into_iter()
            .collect::<Vec<_>>();
        for field in &mut details.attributes {
            for link in &mut field.refs {
                match link.state {
                    RefState::Library => {
                        pending.insert(link.target_id);
                    }
                    RefState::InPackage if !selection.contains_object(link.target_id) => {
                        link.state = RefState::OutsidePackage;
                    }
                    _ => {}
                }
                let reason = match link.state {
                    RefState::OutsidePackage => "Endpoint is outside the selected scope",
                    RefState::PurgedStub => {
                        purged.push(link.target_id);
                        continue;
                    }
                    _ => continue,
                };
                endpoints.insert(ExternalEndpoint {
                    id: link.target_id,
                    kind: link.target_kind.clone(),
                    reason: reason.to_owned(),
                });
            }
        }
        for target in purged.into_iter().filter(|id| purged_targets.insert(*id)) {
            endpoints.insert(ExternalEndpoint {
                id: target,
                kind: PROFILE_KIND.to_owned(),
                reason: "Endpoint has been purged".to_owned(),
            });
            for merge in read_purged_merges(db, target, selection)? {
                if merges.insert(merge.log.id) {
                    pending.insert(merge.log.merged_profile_id);
                    output.records.push(encode(MERGE, &merge)?);
                }
            }
        }
        for redirect in &details.redirects {
            if merges.insert(redirect.merge_id) {
                let log = merge_for_redirect(db, id, redirect)?;
                pending.insert(redirect.from_profile_id);
                // Bài rỗng nhường chỗ chỉ còn nhật ký trỏ tới.
                for doc in displaced_in(&log.moved_links)? {
                    require_doc_head(db, doc)?;
                    output.document_ids.insert(doc);
                }
                // Ảnh không được chọn lúc gộp cũng vậy. Ảnh đã dọn thì hoàn tác bỏ qua.
                let dropped: Vec<Dropped> = super::records::decode(&log.dropped)?;
                for asset in dropped.iter().filter_map(Dropped::cover) {
                    if has_current_asset(db, asset)? {
                        output.asset_ids.insert(asset);
                    }
                }
                output.records.push(encode(MERGE, &log)?);
            }
        }
        output.records.push(encode(PROFILE_KIND, &profile)?);
    }
    for scope in defined_scopes(db)? {
        if selection.contains_scope(scope) {
            usage.entry(scope).or_default().definitions = true;
        }
    }
    for (scope, usage) in usage {
        let types = read_types(db, scope)?
            .into_iter()
            .filter(|entry| !entry.builtin && usage.types.contains(&entry.type_code))
            .collect::<Vec<_>>();
        let sections = read_sections(db, scope)?
            .into_iter()
            .filter(|entry| !entry.builtin && usage.sections.contains(&entry.section_code))
            .collect::<Vec<_>>();
        // Cả từ điển, không lọc theo hồ sơ: bản ghi theo Chương thuộc mô-đun khác cũng dùng nó.
        let attribute_defs = if usage.definitions {
            read_attribute_defs(db, scope)?
        } else {
            Vec::new()
        };
        if !types.is_empty()
            || !sections.is_empty()
            || !usage.outside_profile_ids.is_empty()
            || !attribute_defs.is_empty()
        {
            output.records.push(encode(
                CATALOG,
                &Catalog {
                    id: catalog_id(scope),
                    owner_scope_id: scope,
                    types,
                    sections,
                    outside_profile_ids: usage.outside_profile_ids,
                    attribute_defs,
                },
            )?);
        }
    }
    let placed = placed.settle(&visited, &mut endpoints);
    for link in &placed.links {
        output.records.push(encode(TEXT_LINK, link)?);
    }
    for adoption in &placed.adoptions {
        // Doc của ý do codec Ý tưởng mang; khai lại để gói không bao giờ thiếu nguồn đã ghi.
        let anchored = adoption.source_anchor.as_ref().map(|anchor| anchor.doc_id);
        let docs = adoption.source_doc_id.into_iter().chain(anchored);
        output.document_ids.extend(docs);
        output.records.push(encode(ADOPTION, adoption)?);
    }
    for citation in super::cited::capture(db, selection, &visited, &mut endpoints)? {
        output.records.push(encode(CITATION, &citation)?);
    }
    for mark in marks.settle(&visited, &mut endpoints) {
        output.records.push(encode(SUGGESTION_MARK, &mark)?);
    }
    for review in &marks.reviews {
        output.records.push(encode(CHAPTER_REVIEW, review)?);
    }
    output.external_endpoints = endpoints.into_iter().collect();
    Ok(output)
}

fn require_doc_head(db: &Connection, doc: Uuid) -> Result<(), AppError> {
    if !db
        .prepare_cached("SELECT 1 FROM doc_heads WHERE doc_id=?1")?
        .exists([doc.as_bytes()])?
    {
        return Err(unreadable("Wiki body document is missing its head"));
    }
    Ok(())
}

fn has_current_asset(db: &Connection, asset: Uuid) -> Result<bool, AppError> {
    Ok(db
        .prepare_cached(
            "SELECT 1 FROM asset_items a JOIN asset_versions v
             ON v.asset_id=a.asset_id AND v.ver=a.current_ver WHERE a.asset_id=?1",
        )?
        .exists([asset.as_bytes()])?)
}

fn collect_dependencies(
    db: &Connection,
    details: &Details,
    output: &mut ModuleRecords,
) -> Result<(), AppError> {
    // Kể cả bài của mục đang ẩn: ẩn không bỏ chữ.
    let section_bodies = details.sections.iter().map(|item| item.body_doc_id);
    for doc in section_bodies.chain([details.body_doc_id]).flatten() {
        require_doc_head(db, doc)?;
        output.document_ids.insert(doc);
    }
    if let Some(asset) = details.cover_asset_id {
        if !has_current_asset(db, asset)? {
            return Err(unreadable(
                "Wiki cover is missing its current asset version",
            ));
        }
        output.asset_ids.insert(asset);
    }
    Ok(())
}

#[derive(Default)]
struct CatalogUsage {
    types: BTreeSet<String>,
    sections: BTreeSet<String>,
    outside_profile_ids: Vec<Uuid>,
    /// Phạm vi thuộc gói, hoặc có hồ sơ đi cùng gói.
    definitions: bool,
}

impl CatalogUsage {
    fn add(&mut self, details: &Details) {
        self.types.extend(details.types.iter().cloned());
        self.sections.extend(
            details
                .sections
                .iter()
                .map(|item| item.section_code.clone()),
        );
        self.sections.extend(
            details
                .attributes
                .iter()
                .map(|item| item.section_code.clone()),
        );
    }
}

fn catalog_id(scope: Uuid) -> Uuid {
    derived_id(CATALOG, &[scope.as_bytes()])
}

/// ID v8 băm từ loại và khóa chính, cho bản ghi không có UUID trong SQLite mà N1 vẫn cần ghi
/// biên nhận.
pub(super) fn derived_id(kind: &str, key: &[&[u8]]) -> Uuid {
    let mut hash = Sha256::new();
    hash.update(kind);
    for part in key {
        hash.update(part);
    }
    let digest = hash.finalize();
    let mut bytes = [0; 16];
    bytes.copy_from_slice(&digest[..16]);
    Builder::from_custom_bytes(bytes).into_uuid()
}

fn encode(kind: &str, row: &impl Serialize) -> Result<Value, AppError> {
    let mut record = serde_json::to_value(row)
        .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?;
    record["kind"] = json!(kind);
    record["codec_version"] = json!(VERSION);
    Record::decode(&record)?;
    Ok(record)
}

pub(super) fn read_profile(db: &Connection, id: Uuid) -> Result<Option<Profile>, AppError> {
    let mut query = db.prepare_cached(
        "SELECT json_object('id', hex(p.profile_id), 'owner_scope_id', hex(o.owner_scope_id),
            'owner_scope_kind', owner.scope_kind,
            'title', p.title, 'created_utc_ms', p.created_utc_ms, 'updated_utc_ms', p.updated_utc_ms,
            'profile_type', (SELECT min(type_code) FROM wiki_profile_types WHERE profile_id=p.profile_id),
            'summary', p.summary, 'body_doc_id', nullif(hex(p.body_doc_id),''),
            'cover_asset_id', nullif(hex(p.cover_asset_id),''),
            'types', (SELECT json_group_array(type_code ORDER BY type_code)
                      FROM wiki_profile_types WHERE profile_id=p.profile_id),
            'names', (SELECT json_group_array(json_object('name_id',hex(name_id),'language_tag',language_tag,
                        'name_text',name_text,'name_role',name_role,'review_code',review_code) ORDER BY name_id)
                      FROM wiki_names WHERE profile_id=p.profile_id),
            'sections', (SELECT json_group_array(json_object('section_code',section_code,'name',name,
                        'parent_section_code',parent_section_code,'position',position,'collapsed',collapsed,
                        'hidden',hidden,'body_doc_id',nullif(hex(body_doc_id),''))
                        ORDER BY section_code) FROM wiki_sections WHERE profile_id=p.profile_id),
            'tags', (SELECT json_group_array(json_object('tag_id',hex(t.tag_id),'name',t.name,
                        'color',t.color,'builtin',t.builtin,'hidden',t.hidden) ORDER BY t.name)
                     FROM wiki_tag_links l JOIN wiki_tags t USING (tag_id) WHERE l.profile_id=p.profile_id),
            'redirects', (SELECT json_group_array(json_object('from_profile_id',hex(from_profile_id),
                        'merge_id',hex(merge_id)) ORDER BY from_profile_id)
                        FROM wiki_redirects WHERE to_profile_id=p.profile_id),
            'placements', (SELECT json_group_array(json_object('context_id',hex(context_id),
                        'volume_id',hex(volume_id)) ORDER BY context_id)
                        FROM wiki_placements WHERE profile_id=p.profile_id)
        )
        FROM wiki_profiles p JOIN objects o ON o.object_id=p.profile_id
        LEFT JOIN scopes owner ON owner.scope_id=o.owner_scope_id
        WHERE p.profile_id=?1 AND o.kind='wiki_profile' AND o.presence='present' AND o.lifecycle<>'purged_stub'",
    )?;
    let Some(raw) = query
        .query_row([id.as_bytes()], |row| row.get::<_, String>(0))
        .optional()?
    else {
        return Ok(None);
    };
    let mut data: Value =
        serde_json::from_str(&raw).map_err(|error| unreadable(error.to_string()))?;
    data["attributes"] = serde_json::to_value(read_attributes(db, id)?)
        .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?;
    let mut profile: Profile = super::records::decode(&data)?;
    profile.details = Some(super::records::decode(&data)?);
    Ok(Some(profile))
}

fn read_attributes(db: &Connection, id: Uuid) -> Result<Vec<super::records::Attribute>, AppError> {
    read_rows(db, id,
        "SELECT json_object(
            'attribute_id',hex(a.attribute_id),'section_code',a.section_code,'attribute_code',a.attribute_code,
            'value',json(a.value),'position',a.position,'updated_utc_ms',a.updated_utc_ms,
            'definition',json_object('name',d.name,'value_kind',d.value_kind,'ref_kind',d.ref_kind,
                'unit',d.unit,'function_key',d.function_key,'time_varying',d.time_varying,
                'hidden',d.hidden,'builtin',d.builtin,'sort',d.sort,'created_utc_ms',d.created_utc_ms,'many',d.many),
            'option',CASE WHEN op.option_id IS NOT NULL THEN json_object('option_id',hex(op.option_id),
                'name',op.name,'sort',op.sort,'hidden',op.hidden,'builtin',op.builtin,'builtin_code',op.builtin_code) END,
            'refs',(SELECT json_group_array(json_object('position',r.position,'target_id',hex(r.target_id),
                'target_kind',r.target_kind,'target_scope_id',nullif(hex(target.owner_scope_id),''),
                'state',CASE
                    WHEN target.lifecycle='purged_stub' THEN 'purged_stub'
                    WHEN target.presence<>'present' THEN 'outside_package'
                    WHEN owner.scope_kind='library' THEN 'library' ELSE 'in_package' END) ORDER BY r.position)
                FROM wiki_attribute_refs r JOIN objects target ON target.object_id=r.target_id
                LEFT JOIN scopes owner ON owner.scope_id=target.owner_scope_id WHERE r.attribute_id=a.attribute_id)
        )
        FROM wiki_attributes a JOIN objects o ON o.object_id=a.profile_id
        LEFT JOIN wiki_attribute_defs d ON d.scope_id=o.owner_scope_id AND d.attribute_code=a.attribute_code
        LEFT JOIN wiki_attribute_options op ON d.value_kind='option'
            AND op.scope_id=d.scope_id AND op.attribute_code=d.attribute_code
            AND op.option_id=unhex(replace(json_extract(a.value,'$'),'-',''))
        WHERE a.profile_id=?1 ORDER BY a.attribute_id",
    )
}

fn read_purged_destination(db: &Connection, source: Uuid) -> Result<Option<Uuid>, AppError> {
    Ok(db
        .prepare_cached(
            "SELECT r.to_profile_id FROM wiki_redirects r
             JOIN objects target ON target.object_id=r.to_profile_id
             WHERE r.from_profile_id=?1 AND target.lifecycle='purged_stub'",
        )?
        .query_row([source.as_bytes()], |row| {
            row.get::<_, [u8; 16]>(0).map(Uuid::from_bytes)
        })
        .optional()?)
}

fn read_purged_merges(
    db: &Connection,
    id: Uuid,
    selection: &PackageSelection,
) -> Result<Vec<Merge>, AppError> {
    let Some(stub) = read_rows::<KeptStub>(
        db,
        id,
        "SELECT json_object('owner_scope_id',nullif(hex(o.owner_scope_id),''),
            'owner_scope_kind',s.scope_kind,'created_utc_ms',p.created_utc_ms,
            'updated_utc_ms',p.updated_utc_ms)
         FROM wiki_profiles p JOIN objects o ON o.object_id=p.profile_id
         LEFT JOIN scopes s ON s.scope_id=o.owner_scope_id
         WHERE p.profile_id=?1 AND o.lifecycle='purged_stub'",
    )?
    .pop() else {
        return Ok(Vec::new());
    };
    // Hồ sơ riêng của Truyện khác vẫn nằm ngoài gói.
    read_redirects(db, id)?
        .into_iter()
        .filter(|redirect| {
            selection.contains_object(redirect.from_profile_id)
                || stub.owner_scope_kind == Some(ScopeKind::Library)
        })
        .map(|redirect| {
            Ok(Merge {
                log: merge_for_redirect(db, id, &redirect)?,
                kept_stub: Some(stub.clone()),
                kept_is_local: false,
            })
        })
        .collect()
}

fn read_redirects(db: &Connection, target: Uuid) -> Result<Vec<Redirect>, AppError> {
    read_rows(
        db,
        target,
        "SELECT json_object('from_profile_id',hex(r.from_profile_id),'merge_id',hex(r.merge_id))
         FROM wiki_redirects r JOIN objects source ON source.object_id=r.from_profile_id
         WHERE r.to_profile_id=?1 AND source.presence='present' AND source.lifecycle<>'purged_stub'
         ORDER BY r.from_profile_id",
    )
}

fn merge_for_redirect(
    db: &Connection,
    target: Uuid,
    redirect: &Redirect,
) -> Result<MergeLog, AppError> {
    let log = read_merge(db, redirect.merge_id)?
        .ok_or_else(|| unreadable("Missing Wiki merge for redirect"))?;
    if log.kept_profile_id != target
        || log.merged_profile_id != redirect.from_profile_id
        || log.undone_utc_ms.is_some()
    {
        return Err(unreadable("Wiki redirect does not match its merge"));
    }
    Ok(log)
}

pub(super) fn read_merge(db: &Connection, id: Uuid) -> Result<Option<MergeLog>, AppError> {
    Ok(read_rows(
        db,
        id,
        "SELECT json_object('id',hex(merge_id),'kept_profile_id',hex(kept_profile_id),
            'merged_profile_id',hex(merged_profile_id),'field_choices',json(field_choices),
            'moved_links',json(moved_links),'dropped',json(dropped),'merged_utc_ms',merged_utc_ms,
            'undone_utc_ms',undone_utc_ms) FROM wiki_merges WHERE merge_id=?1",
    )?
    .pop())
}

pub(super) fn read_types(db: &Connection, scope: Uuid) -> Result<Vec<TypeCatalog>, AppError> {
    read_rows(
        db,
        scope,
        "SELECT json_object('type_code',type_code,'name',name,'builtin',builtin,'hidden',hidden)
            FROM wiki_type_catalog WHERE scope_id=?1 ORDER BY type_code",
    )
}

pub(super) fn read_sections(db: &Connection, scope: Uuid) -> Result<Vec<SectionCatalog>, AppError> {
    read_rows(
        db,
        scope,
        "SELECT json_object('section_code',section_code,'name',name,'applies_to',json(applies_to),
                'feature_key',feature_key,'builtin',builtin,'sort',sort)
            FROM wiki_section_catalog WHERE scope_id=?1 ORDER BY section_code",
    )
}

/// Phạm vi có trường, trừ phạm vi đã xóa vĩnh viễn vì gói không mang dòng `scope` của nó.
fn defined_scopes(db: &Connection) -> Result<Vec<Uuid>, AppError> {
    let mut query = db.prepare_cached(
        "SELECT DISTINCT d.scope_id FROM wiki_attribute_defs d
         JOIN objects o ON o.object_id=d.scope_id
         WHERE o.lifecycle<>'purged_stub' ORDER BY d.scope_id",
    )?;
    let scopes = query.query_map([], |row| row.get(0).map(Uuid::from_bytes))?;
    Ok(scopes.collect::<Result<_, _>>()?)
}

pub(super) fn read_attribute_defs(
    db: &Connection,
    scope: Uuid,
) -> Result<Vec<AttributeDef>, AppError> {
    read_rows(
        db,
        scope,
        "SELECT json_object('attribute_code',d.attribute_code,'name',d.name,'value_kind',d.value_kind,
                'ref_kind',d.ref_kind,'unit',d.unit,'function_key',d.function_key,
                'time_varying',d.time_varying,'hidden',d.hidden,'builtin',d.builtin,'sort',d.sort,
                'created_utc_ms',d.created_utc_ms,'many',d.many,
                'options',(SELECT json_group_array(json_object('option_id',hex(op.option_id),
                    'name',op.name,'sort',op.sort,'hidden',op.hidden,'builtin',op.builtin,
                    'builtin_code',op.builtin_code) ORDER BY op.option_id)
                    FROM wiki_attribute_options op
                    WHERE op.scope_id=d.scope_id AND op.attribute_code=d.attribute_code))
            FROM wiki_attribute_defs d WHERE d.scope_id=?1 ORDER BY d.attribute_code",
    )
}

fn read_rows<T: DeserializeOwned>(
    db: &Connection,
    id: Uuid,
    sql: &str,
) -> Result<Vec<T>, AppError> {
    let mut statement = db.prepare_cached(sql)?;
    let rows = statement.query_map([id.as_bytes()], |row| row.get::<_, String>(0))?;
    rows.map(|raw| serde_json::from_str(&raw?).map_err(|error| unreadable(error.to_string())))
        .collect()
}
