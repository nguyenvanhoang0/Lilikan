//! Nạp và kiểm các bản ghi Wiki trong giao dịch của kho đích.

mod fields;

pub(super) use fields::local_field;

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde_json::Value;
use uuid::Uuid;

use super::super::load_wiki_profile;
use super::{
    PROFILE_KIND,
    capture::{read_attribute_defs, read_merge, read_profile, read_sections, read_types},
    chapter_marks, cited, incoming, placed,
    records::{
        CATALOG, Catalog, Details, MERGE, Merge, MergeLog, Placement, Profile, Record, Tag,
        unreadable,
    },
};
use crate::{
    common::{
        clock::{Clock, SystemClock},
        error::AppError,
    },
    foundation::n2_library::review::{close_outside_wiki_ref_reviews, settle_wiki_ref_reviews},
};

pub(super) fn load(
    tx: &Transaction<'_>,
    values: &[Value],
    context: Option<&super::ImportLoadContext>,
) -> Result<(), AppError> {
    load_replacing(tx, values, context, &BTreeSet::new())
}

/// Nạp một lô, sửa tại chỗ các hồ sơ trong `replacements`. Hồ sơ không thay được trả
/// `conflict.state` trước câu ghi đầu tiên.
pub(super) fn load_replacing(
    tx: &Transaction<'_>,
    values: &[Value],
    context: Option<&super::ImportLoadContext>,
    replacements: &BTreeSet<Uuid>,
) -> Result<(), AppError> {
    let importing = context.is_some();
    let mut records = super::copies::decode(tx, values, context)?;
    if let Some(context) = context
        && !replacements.is_empty()
    {
        incoming::require_replaceable(tx, &records, replacements, context)?;
    }
    let now = SystemClock::default().utc_now_ms()?;
    let mut profile_ids = Vec::new();
    let mut replaced = BTreeMap::new();
    let mut untouched = BTreeSet::new();
    // Dựng các hàng gốc trước để các khóa ngoại không phụ thuộc thứ tự lô.
    for record in &records {
        match record {
            Record::Profile(base, profile) => {
                if replacements.contains(&profile.id) {
                    replaced.insert(profile.id, incoming::prepare(tx, profile, now)?);
                } else {
                    load_wiki_profile(tx, base)?;
                }
                profile_ids.push(profile.id);
                if let Some(details) = &profile.details {
                    load_profile(tx, profile, details, importing)?;
                }
            }
            Record::Catalog(catalog) => {
                if !load_catalog(tx, catalog)? && catalog.outside_profile_ids.is_empty() {
                    untouched.insert(catalog.id);
                }
            }
            Record::Merge(_)
            | Record::Link(_)
            | Record::Adoption(_)
            | Record::Mark(_)
            | Record::Review(_)
            | Record::Citation(_) => {}
        }
    }
    let mut options = fields::Options::new(importing);
    let mut returned = Vec::new();
    for record in &records {
        if let Record::Profile(_, profile) = record
            && let Some(details) = &profile.details
        {
            for field in &details.attributes {
                let missing = fields::load(tx, profile, field, now, &mut options)?;
                // Tham chiếu có sẵn ở máy thì việc của nó theo cách tác giả đã xử lý.
                if let Some(local) = replaced.get(&profile.id) {
                    returned.extend(
                        missing
                            .into_iter()
                            .map(|target| (field.attribute_id, target))
                            .filter(|link| !local.contains(link)),
                    );
                }
            }
        }
    }
    // Sau mọi trường, để lựa chọn có hồ sơ dùng vẫn theo luật của trường đó.
    for record in &records {
        if let Record::Catalog(catalog) = record {
            load_options(tx, catalog, &mut options, context, &untouched)?;
        }
    }
    // Nhật ký gộp mang giá trị của trường, nên phải chờ biết lựa chọn nào đã đổi ID.
    for record in &mut records {
        if let Record::Merge(merge) = record {
            map_logged_values(&mut merge.log, context)?;
            // Lượt gộp đã có thì không tính là đã nhận, như danh mục ở trên.
            if !load_merge(tx, merge)?
                && let Some(context) = context
            {
                context.skip_record(MERGE, merge.log.id);
            }
        }
    }
    for record in &records {
        if let Record::Profile(_, profile) = record
            && let Some(details) = &profile.details
        {
            load_redirects(tx, profile, details)?;
        }
    }
    settle_wiki_ref_reviews(tx, &returned, true, now)?;
    if let Some(context) = context {
        placed::take_removals(tx, replacements, context)?;
    }
    chapter_marks::clear_taken(tx, &records, context)?;
    // Sau mọi hồ sơ và tên của lô: liên kết và lượt đưa ý có khóa ngoại tới chúng, còn dấu ở
    // gợi ý phải biết hồ sơ nào thật sự có ở kho.
    for record in &records {
        match record {
            Record::Link(link) => link.load(tx, context)?,
            Record::Adoption(adoption) => adoption.load(tx, context)?,
            Record::Mark(mark) => mark.load(tx, context)?,
            Record::Review(review) => review.load(tx, context)?,
            _ => {}
        }
    }
    let citations = records.iter().filter_map(|record| match record {
        Record::Citation(citation) => Some(citation),
        _ => None,
    });
    cited::load_all(tx, citations, context, &profile_ids)?;
    if !importing {
        // Dựng kho mới phải giữ định danh nguồn, kể cả hai tùy chọn trùng nhãn.
        for record in &records {
            if let Record::Profile(_, profile) = record
                && !verify_profile(tx, profile, Check::Identical)?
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
    importing: bool,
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
        let written = tx.execute(
            "INSERT INTO wiki_names (name_id,profile_id,language_tag,name_text,name_role,review_code)
             VALUES (?1,?2,?3,?4,?5,?6)
             ON CONFLICT(name_id) DO UPDATE SET language_tag=excluded.language_tag,
                name_text=excluded.name_text,name_role=excluded.name_role,review_code=excluded.review_code
             WHERE profile_id=excluded.profile_id",
            params![name.name_id.as_bytes(),id,name.language_tag,name.name_text,name.name_role,name.review_code],
        )?;
        require_written(written, "name", name.name_id)?;
    }
    for section in &details.sections {
        // Mục ở gói chưa viết thì bài ở máy ở lại. Bài khác đã bị `incoming` chặn từ trước.
        tx.execute(
            "INSERT INTO wiki_sections (profile_id,section_code,position,collapsed,name,parent_section_code,hidden,
                body_doc_id) VALUES (?1,?2,?3,?4,?5,?6,?7,?8)
             ON CONFLICT(profile_id,section_code) DO UPDATE SET position=excluded.position,
                collapsed=excluded.collapsed,name=excluded.name,
                parent_section_code=excluded.parent_section_code,hidden=excluded.hidden,
                body_doc_id=coalesce(excluded.body_doc_id,body_doc_id)",
            params![id,section.section_code,section.position,section.collapsed,section.name,
                section.parent_section_code,section.hidden,section.body_doc_id.as_ref().map(Uuid::as_bytes)],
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
        let target = resolve_tag(tx, scope, tag, importing)?;
        // Hai thẻ của gói có thể cùng về một thẻ ở máy: một theo ID, một theo tên.
        tx.execute(
            "INSERT INTO wiki_tag_links (profile_id,tag_id) VALUES (?1,?2) ON CONFLICT DO NOTHING",
            params![id, target.as_bytes()],
        )?;
    }
    Ok(())
}

/// Chỗ xếp kho nhận được. Quyển của chính Truyện mà máy đã xóa thì hồ sơ về Truyện như lượt xóa đó,
/// nếu không một Quyển đã xóa sẽ chặn cả gói.
pub(super) fn stored_placements(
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

/// Hàng cùng ID đang thuộc hồ sơ khác thì không được ghi đè.
pub(super) fn require_written(rows: usize, what: &str, id: Uuid) -> Result<(), AppError> {
    if rows == 0 {
        return Err(AppError::new("db.integrity")
            .with_detail(format!("Wiki {what} {id} belongs to another profile")));
    }
    Ok(())
}

/// Thẻ ở máy ứng với thẻ của gói. Khi nhập, thẻ cùng ID đứng trước thẻ cùng tên và
/// tên ở máy được giữ. Phục hồi chỉ khớp theo tên. Nạp và so dùng chung hàm này.
fn local_tag(
    db: &Connection,
    scope: &[u8; 16],
    tag: &Tag,
    importing: bool,
) -> Result<Option<Uuid>, AppError> {
    Ok(db
        .prepare_cached(
            "SELECT tag_id FROM wiki_tags WHERE scope_id=?1 AND (name=?2 OR tag_id=?3)
             ORDER BY tag_id=?3 DESC LIMIT 1",
        )?
        .query_row(
            params![scope, tag.name, importing.then_some(tag.tag_id.as_bytes())],
            |row| row.get(0).map(Uuid::from_bytes),
        )
        .optional()?)
}

fn resolve_tag(
    tx: &Transaction<'_>,
    scope: &[u8; 16],
    tag: &Tag,
    importing: bool,
) -> Result<Uuid, AppError> {
    if let Some(id) = local_tag(tx, scope, tag, importing)? {
        return Ok(id);
    }
    tx.execute(
        "INSERT INTO wiki_tags (tag_id,scope_id,name,color,builtin,hidden) VALUES (?1,?2,?3,?4,?5,?6)",
        params![tag.tag_id.as_bytes(),scope,tag.name,tag.color,tag.builtin,tag.hidden],
    )?;
    Ok(tag.tag_id)
}

fn redirect_from_log(merge: &Merge) -> bool {
    merge.kept_stub.is_some() || merge.kept_is_local
}

/// Trả đúng khi kho đổi.
fn load_merge(tx: &Transaction<'_>, merge: &Merge) -> Result<bool, AppError> {
    let log = &merge.log;
    let mut added = 0;
    if let Some(stub) = &merge.kept_stub {
        // N1 đã giữ ID. M2 chỉ thêm hàng trống cần cho khóa ngoại của gộp và chuyển hướng.
        added += tx.execute(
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
    let existing = read_merge(tx, log.id)?;
    // Lượt gộp đã có thì hiệu lực theo máy: máy đã hoàn tác thì không dựng lại chuyển hướng.
    let active = existing.as_ref().unwrap_or(log).undone_utc_ms.is_none();
    if let Some(existing) = existing {
        if !existing.same_entry(log) {
            return Err(AppError::new("conflict.state")
                .with_detail("Wiki merge already has different data"));
        }
    } else {
        added += tx.execute(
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
    if active && redirect_from_log(merge) && load_redirect(tx, log)? {
        added += 1;
    }
    Ok(added != 0)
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

/// Trả đúng khi vừa thêm.
fn load_redirect(tx: &Transaction<'_>, log: &MergeLog) -> Result<bool, AppError> {
    if has_redirect(tx, log)? {
        return Ok(false);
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
    Ok(true)
}

/// Nạp phần danh mục không phụ thuộc hồ sơ. Trả đúng khi kho đổi.
fn load_catalog(tx: &Transaction<'_>, catalog: &Catalog) -> Result<bool, AppError> {
    let scope = catalog.owner_scope_id.as_bytes();
    let mut added = 0;
    for kind in &catalog.types {
        added += tx.execute(
            "INSERT INTO wiki_type_catalog (scope_id,type_code,name,builtin,hidden) VALUES (?1,?2,?3,?4,?5)
             ON CONFLICT(scope_id,type_code) DO NOTHING",
            params![scope,kind.type_code,kind.name,kind.builtin,kind.hidden],
        )?;
    }
    for section in &catalog.sections {
        added += tx.execute(
            "INSERT INTO wiki_section_catalog (scope_id,section_code,name,applies_to,feature_key,builtin,sort)
             VALUES (?1,?2,?3,?4,?5,?6,?7) ON CONFLICT(scope_id,section_code) DO NOTHING",
            params![scope,section.section_code,section.name,serde_json::json!(section.applies_to).to_string(),
                section.feature_key,section.builtin,section.sort],
        )?;
    }
    for field in &catalog.attribute_defs {
        added += usize::from(fields::load_definition(tx, catalog.owner_scope_id, field)?);
    }
    Ok(added != 0)
}

/// Nạp mọi lựa chọn của từ điển và báo N1 ID nào đã đổi, để mô-đun khác đổi giá trị theo.
/// Danh mục không thêm gì thì không tính là đã nhận, nên nhập lại đúng gói không đổi kho.
fn load_options(
    tx: &Transaction<'_>,
    catalog: &Catalog,
    options: &mut fields::Options,
    context: Option<&super::ImportLoadContext>,
    untouched: &BTreeSet<Uuid>,
) -> Result<(), AppError> {
    let scope = catalog.owner_scope_id.as_bytes();
    let before = options.added();
    for field in &catalog.attribute_defs {
        if fields::clashes(tx, catalog.owner_scope_id, field)? {
            continue;
        }
        for option in &field.options {
            let id = options.adopt(tx, scope, &field.attribute_code, option)?;
            if let Some(context) = context {
                context.map_value_id(option.package_id.unwrap_or(option.option_id), id);
            }
        }
    }
    if let Some(context) = context
        && untouched.contains(&catalog.id)
        && options.added() == before
    {
        context.skip_record(CATALOG, catalog.id);
    }
    Ok(())
}

/// ID lựa chọn mà bản ghi ở mô-đun khác phải đổi khi so với kho, trước khi lô Wiki được nạp.
pub(super) fn local_value_ids(
    db: &Connection,
    values: &[Value],
    target: &dyn Fn(Uuid) -> Uuid,
) -> Result<BTreeMap<Uuid, Uuid>, AppError> {
    let options = fields::Options::new(true);
    let mut ids = BTreeMap::new();
    for value in values.iter().filter(|value| value["kind"] == CATALOG) {
        let Record::Catalog(catalog) = Record::decode(value)? else {
            continue;
        };
        let scope = target(catalog.owner_scope_id);
        for field in &catalog.attribute_defs {
            for option in &field.options {
                if let fields::Local::Found(id) =
                    options.find_local(db, scope.as_bytes(), &field.attribute_code, option)?
                    && id != option.option_id
                {
                    ids.insert(option.option_id, id);
                }
            }
        }
    }
    Ok(ids)
}

fn map_logged_values(
    log: &mut MergeLog,
    context: Option<&super::ImportLoadContext>,
) -> Result<(), AppError> {
    if let Some(context) = context
        && let Some(parts) = log.moved_links.get_mut("parts")
        && let Some(parts) = parts.as_object_mut()
    {
        for (part, log) in parts {
            context.remap_merge_values(part, log)?;
        }
    }
    Ok(())
}

/// Từ điển đã có đủ trong kho. Dựng kho mới thì phải giống hệt; nhập thì định nghĩa, tên và ID
/// lựa chọn ở máy được giữ.
fn has_definitions(
    db: &Connection,
    catalog: &Catalog,
    context: Option<&super::ImportLoadContext>,
) -> Result<bool, AppError> {
    let local = read_attribute_defs(db, catalog.owner_scope_id)?;
    Ok(catalog.attribute_defs.iter().all(|field| {
        let Some(found) = local
            .iter()
            .find(|item| item.attribute_code == field.attribute_code)
        else {
            return false;
        };
        let Some(context) = context else {
            return found == field;
        };
        // Khác kiểu mà tới được đây là trường không ai dùng, định nghĩa ở máy được giữ.
        found.definition.value_kind != field.definition.value_kind
            || found.definition.many >= field.definition.many
                && field.options.iter().all(|option| {
                    let id = context.value_id(option.package_id.unwrap_or(option.option_id));
                    found.options.iter().any(|item| item.option_id == id)
                })
    }))
}

pub(super) fn verify(
    db: &Connection,
    values: &[Value],
    context: Option<&super::ImportLoadContext>,
) -> Result<(), AppError> {
    for mut record in super::copies::decode(db, values, context)? {
        if let Record::Merge(merge) = &mut record {
            map_logged_values(&mut merge.log, context)?;
        }
        let same = match record {
            Record::Profile(_, profile) => {
                verify_profile(db, &profile, Check::for_context(context))?
            }
            Record::Catalog(catalog) => {
                let types = read_types(db, catalog.owner_scope_id)?;
                let sections = read_sections(db, catalog.owner_scope_id)?;
                let same_entries = if context.is_some() {
                    // Nhập chỉ thêm loại và mục còn thiếu. Tên ở máy được giữ.
                    let kinds: BTreeSet<_> = types.iter().map(|item| &item.type_code).collect();
                    let codes: BTreeSet<_> =
                        sections.iter().map(|item| &item.section_code).collect();
                    catalog
                        .types
                        .iter()
                        .all(|item| kinds.contains(&item.type_code))
                        && catalog
                            .sections
                            .iter()
                            .all(|item| codes.contains(&item.section_code))
                } else {
                    catalog.types.iter().all(|item| types.contains(item))
                        && catalog.sections.iter().all(|item| sections.contains(item))
                };
                same_entries && has_definitions(db, &catalog, context)?
            }
            Record::Merge(merge) => {
                let redirected = !redirect_from_log(&merge) || has_redirect(db, &merge.log)?;
                read_merge(db, merge.log.id)?.is_some_and(|local| {
                    // Dựng kho mới giữ cả dấu «đã thay». Nhập thì dấu đó và việc hoàn tác là của máy.
                    if context.is_some() {
                        local.same_entry(&merge.log)
                            && (redirected || local.undone_utc_ms.is_some())
                    } else {
                        local == merge.log && redirected
                    }
                })
            }
            Record::Link(link) => link.is_stored(db)?,
            // Lượt nhập để trạng thái gỡ theo lựa chọn của hồ sơ, nên không đòi giống gói.
            Record::Adoption(adoption) if context.is_some() => adoption.is_stored(db)?,
            Record::Adoption(adoption) => adoption.is_restored(db)?,
            Record::Citation(citation) => citation.is_stored(db)?,
            // Lượt nhập đã loại hàng bị bỏ khỏi hậu kiểm, nên ở đó phải khớp tuyệt đối.
            Record::Mark(mark) if context.is_some() => mark.is_stored(db)?,
            Record::Mark(mark) => mark.is_restored(db)?,
            Record::Review(review) if context.is_some() => review.is_stored(db)?,
            Record::Review(review) => review.is_restored(db)?,
        };
        if !same {
            return Err(unreadable("Wiki package record differs from workspace"));
        }
    }
    Ok(())
}

/// So trước khi nhập bằng đúng luật của bước nạp: thẻ và lựa chọn có thể mang ID ở máy.
/// Chiều gộp đi ra không có trong bản ghi nên không so ở đây.
pub(super) fn is_stored(db: &Connection, value: &Value) -> Result<bool, AppError> {
    match Record::decode(value)? {
        Record::Profile(_, profile) => verify_profile(db, &profile, Check::Incoming),
        Record::Link(link) => link.is_stored(db),
        Record::Adoption(adoption) => adoption.is_stored(db),
        Record::Citation(citation) => citation.is_stored(db),
        Record::Mark(mark) => mark.matches(db),
        Record::Review(review) => review.is_stored(db),
        // N1 chỉ so bản ghi có đối tượng ở sổ. Danh mục và nhật ký gộp luôn nạp thêm cái thiếu.
        _ => Ok(false),
    }
}

/// Nhật ký gộp đã có ở máy chưa. Không xét việc hoàn tác, như bước nạp. Loại khác trả `None`.
pub(super) fn merge_stored(db: &Connection, value: &Value) -> Result<Option<bool>, AppError> {
    if value["kind"] != MERGE {
        return Ok(None);
    }
    let Record::Merge(merge) = Record::decode(value)? else {
        return Ok(None);
    };
    Ok(Some(
        read_merge(db, merge.log.id)?.is_some_and(|local| local.same_entry(&merge.log)),
    ))
}

/// Mức so một hồ sơ với kho.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Check {
    /// Dựng kho mới: giữ cả ID lựa chọn.
    Identical,
    /// Hậu kiểm phục hồi: thẻ và lựa chọn theo tên.
    Restored,
    /// So trước khi nhập: thẻ theo thẻ ở máy mà bước nạp sẽ chọn.
    Incoming,
    /// Hậu kiểm nhập: như trên, thêm được chuyển hướng dựng từ nhật ký gộp.
    Imported,
}

impl Check {
    fn for_context(context: Option<&super::ImportLoadContext>) -> Self {
        if context.is_some() {
            Self::Imported
        } else {
            Self::Restored
        }
    }
}

fn verify_profile(db: &Connection, expected: &Profile, check: Check) -> Result<bool, AppError> {
    let Some(actual) = read_profile(db, expected.id)? else {
        return Ok(false);
    };
    let Some(mut details) = actual.details else {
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
    if matches!(check, Check::Incoming | Check::Imported) {
        // Như bước nạp: mục ở gói chưa viết thì gói không nói gì về bài ở máy.
        for (package, local) in expected.sections.iter().zip(&mut details.sections) {
            if package.body_doc_id.is_none() {
                local.body_doc_id = None;
            }
        }
    }
    let same_redirects = if check == Check::Imported {
        expected
            .redirects
            .iter()
            .all(|link| details.redirects.contains(link))
    } else {
        expected.redirects == details.redirects
    };
    let same_tags = if matches!(check, Check::Incoming | Check::Imported) {
        let mut tags = BTreeSet::new();
        for tag in &expected.tags {
            tags.insert(local_tag(db, scope.as_bytes(), tag, true)?);
        }
        tags == details.tags.iter().map(|tag| Some(tag.tag_id)).collect()
    } else {
        expected
            .tags
            .iter()
            .map(|tag| &tag.name)
            .eq(details.tags.iter().map(|tag| &tag.name))
    };
    Ok(expected.summary == details.summary
        && expected.body_doc_id == details.body_doc_id
        && expected.cover_asset_id == details.cover_asset_id
        && expected.types == details.types
        && expected.names == details.names
        && expected.sections == details.sections
        && same_redirects
        && same_tags
        && stored_placements(db, scope.as_bytes(), expected)? == details.placements
        && fields::equivalent(
            db,
            scope.as_bytes(),
            &expected.attributes,
            &details.attributes,
            check == Check::Identical,
        )?)
}
