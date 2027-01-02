//! ID lồng trong gói Wiki v1. Nạp và hậu kiểm cùng dùng ánh xạ của cả lô.
use super::{
    super::lifecycle::{Dropped, MovedBody, MovedProfile},
    AppError, ImportLoadContext, PROFILE_KIND, Record,
    capture::read_merge,
    records::{CITATION, FieldOption, MERGE, MergeLog, unreadable},
};
use rusqlite::Connection;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use uuid::Uuid;

pub(super) fn child(parent: Uuid, field: &str, id: Uuid) -> Uuid {
    Uuid::new_v5(&parent, format!("{field}:{id}").as_bytes())
}

// Trường của hồ sơ và từ điển của phạm vi phải ra cùng một ID.
fn copy_option(scope: Uuid, option: &mut FieldOption) {
    option.package_id = Some(option.option_id);
    option.option_id = child(scope, "option_id", option.option_id);
}

/// Đích của lượt gộp khi chỉ đích được chép, còn nguồn thì không.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kept {
    /// Theo gói đã ánh xạ.
    Package,
    /// Hồ sơ gốc ở máy. Nhật ký giữ nguyên ID của gói.
    Local(Uuid),
    /// Lượt gộp thuộc về máy, gói không đổi.
    Nothing,
}

// Nguồn gộp chưa chép chỉ có một đích. Máy đã có lượt gộp đó, hoặc nguồn không nạp trong lô
// vì đang do máy giữ, thì bỏ. Nguồn mới vào kho luôn phải kèm lượt gộp, nếu không nó thành
// hồ sơ rời. Trước và sau khi nạp phải ra cùng kết quả vì hậu kiểm gọi lại.
fn kept_side(
    db: &Connection,
    log: &MergeLog,
    loaded: &BTreeSet<Uuid>,
    ctx: &ImportLoadContext,
) -> Result<Kept, AppError> {
    let Some(original) = ctx.copy_origin(log.kept_profile_id) else {
        // Nguồn đang riêng ở máy thì vẫn riêng: nạp nhật ký mà không dựng chuyển hướng là để
        // một lượt gộp treo (P-G46 Bất biến 3). Bản ghi đã có thì bước nạp tự so.
        let apart = log.undone_utc_ms.is_none()
            && ctx.copy_origin(log.merged_profile_id).is_none()
            && !loaded.contains(&log.merged_profile_id)
            && !loaded.contains(&log.kept_profile_id)
            && read_merge(db, log.id)?.is_none();
        return Ok(if apart { Kept::Nothing } else { Kept::Package });
    };
    if ctx.copy_origin(log.merged_profile_id).is_some() {
        return Ok(Kept::Package);
    }
    if !loaded.contains(&log.merged_profile_id) {
        return Ok(Kept::Nothing);
    }
    if let Some(mut local) = read_merge(db, log.id)? {
        let same_kept = local.kept_profile_id == original;
        local.kept_profile_id = log.kept_profile_id;
        return Ok(if same_kept && local.same_entry(log) {
            Kept::Local(original)
        } else {
            Kept::Nothing
        });
    }
    let present = db
        .prepare_cached(
            "SELECT 1 FROM wiki_profiles JOIN objects ON object_id=profile_id
             WHERE profile_id=?1 AND kind=?2 AND presence='present' AND lifecycle<>'purged_stub'",
        )?
        .exists(rusqlite::params![original.as_bytes(), PROFILE_KIND])?;
    Ok(if present {
        Kept::Local(original)
    } else {
        Kept::Package
    })
}

pub(super) fn decode(
    db: &Connection,
    values: &[Value],
    context: Option<&ImportLoadContext>,
) -> Result<Vec<Record>, AppError> {
    let records = values
        .iter()
        .map(Record::decode)
        .collect::<Result<Vec<_>, _>>()?;
    let Some(ctx) = context else {
        return Ok(records);
    };
    let copied = |id| ctx.copy_origin(id).is_some();
    let loaded: BTreeSet<Uuid> = records
        .iter()
        .filter_map(|record| match record {
            Record::Profile(_, profile) => Some(profile.id),
            _ => None,
        })
        .collect();
    let mut from_package = BTreeSet::new();
    let mut settled = Vec::with_capacity(records.len());
    for mut record in records {
        match &mut record {
            Record::Link(link) => link.remap(db, ctx)?,
            Record::Adoption(adoption) => adoption.remap(db, ctx)?,
            Record::Citation(citation) => citation.remap(ctx),
            Record::Mark(mark) => mark.remap(db, ctx)?,
            _ => {}
        }
        if let Record::Merge(merge) = &mut record {
            match kept_side(db, &merge.log, &loaded, ctx)? {
                // Không ghi gì thì biên nhận không được nói là đã lấy.
                Kept::Nothing => {
                    ctx.skip_record(MERGE, merge.log.id);
                    continue;
                }
                Kept::Local(original) => {
                    merge.log.kept_profile_id = original;
                    merge.kept_is_local = merge.log.undone_utc_ms.is_none();
                }
                Kept::Package => {
                    from_package.insert(merge.log.id);
                    // Đích không đi cùng lô vì máy giữ bản của mình, hoặc chỉ hồ sơ bị gộp được chép.
                    merge.kept_is_local = merge.log.undone_utc_ms.is_none()
                        && !copied(merge.log.kept_profile_id)
                        && (copied(merge.log.merged_profile_id)
                            || !loaded.contains(&merge.log.kept_profile_id));
                }
            }
        }
        settled.push(record);
    }
    let mut records = settled;
    let moved = |id| ctx.remapped_id(PROFILE_KIND, id);
    for record in &mut records {
        let Record::Profile(_, profile) = record else {
            continue;
        };
        let own_copy = copied(profile.id);
        let Some(details) = &mut profile.details else {
            continue;
        };
        for link in details
            .attributes
            .iter_mut()
            .flat_map(|field| &mut field.refs)
        {
            link.target_id = moved(link.target_id).unwrap_or(link.target_id);
        }
        if own_copy {
            for link in &mut details.redirects {
                link.from_profile_id = moved(link.from_profile_id).unwrap_or(link.from_profile_id);
            }
        } else {
            // Nguồn được chép có lượt gộp mới, chuyển hướng của nó dựng từ nhật ký.
            details
                .redirects
                .retain(|link| moved(link.from_profile_id).is_none());
        }
    }
    let mut fields = BTreeMap::new();
    let mut merges = BTreeMap::new();
    // Một lượt gộp có thể chuyển trường của hồ sơ xuất hiện sau nó trong gói.
    for record in &mut records {
        match record {
            Record::Profile(_, profile) if copied(profile.id) => {
                let Some(details) = &mut profile.details else {
                    continue;
                };
                details.redirects.retain(|link| {
                    copied(link.from_profile_id) || from_package.contains(&link.merge_id)
                });
                let scope = profile.owner_scope_id;
                for name in &mut details.names {
                    name.name_id = child(profile.id, "name_id", name.name_id);
                }
                for field in &mut details.attributes {
                    let original = field.attribute_id;
                    field.attribute_id = child(profile.id, "attribute_id", original);
                    fields.insert(original, field.attribute_id);
                    if copied(scope)
                        && let Some(option) = &mut field.option
                    {
                        copy_option(scope, option);
                        field.value = json!(option.option_id);
                    }
                }
                if copied(scope) {
                    for tag in &mut details.tags {
                        tag.tag_id = child(scope, "tag_id", tag.tag_id);
                    }
                }
                details.sort();
            }
            Record::Catalog(catalog) if copied(catalog.owner_scope_id) => {
                for option in catalog
                    .attribute_defs
                    .iter_mut()
                    .flat_map(|field| &mut field.options)
                {
                    copy_option(catalog.owner_scope_id, option);
                }
            }
            Record::Merge(merge) => {
                let log = &merge.log;
                if let Some(parent) = [log.kept_profile_id, log.merged_profile_id]
                    .into_iter()
                    .find(|id| copied(*id))
                {
                    merges.insert(log.id, child(parent, "merge_id", log.id));
                }
            }
            _ => {}
        }
    }
    if merges.is_empty() {
        return Ok(records);
    }
    for record in &mut records {
        match record {
            Record::Profile(_, profile) if copied(profile.id) => {
                if let Some(details) = &mut profile.details {
                    for redirect in &mut details.redirects {
                        if let Some(id) = merges.get(&redirect.merge_id) {
                            redirect.merge_id = *id;
                        }
                    }
                }
            }
            Record::Merge(merge) => {
                let log = &mut merge.log;
                let kept_copied = copied(log.kept_profile_id);
                let Some(&id) = merges.get(&log.id) else {
                    continue;
                };
                log.id = id;
                let moved = &log.moved_links;
                let refs: Vec<(Uuid, i64)> = super::records::decode(&moved["wiki_attribute_refs"])?;
                let refs: Vec<_> = refs
                    .into_iter()
                    .filter_map(|(old, pos)| fields.get(&old).map(|new| (*new, pos)))
                    .collect();
                // Phần của mô-đun khác do codec mô-đun đó đổi ID. Phần không đi theo bản sao
                // phải rời cả `order`, nếu không hoàn tác sẽ báo thiếu nhật ký.
                let logged: BTreeMap<String, Value> = match &moved["parts"] {
                    Value::Null => BTreeMap::new(),
                    parts => super::records::decode(parts)?,
                };
                let mut parts = BTreeMap::new();
                for (part, log) in logged {
                    if let Some(log) = ctx.remap_merge_part(&part, &log)? {
                        parts.insert(part, log);
                    }
                }
                let mut order: Vec<String> = match &moved["order"] {
                    Value::Null => Vec::new(),
                    order => super::records::decode(order)?,
                };
                order.retain(|part| parts.contains_key(part));
                let mut links = json!({"parts":parts,"order":order,"needs_review":[],
                    "wiki_attribute_refs":refs});
                if let Some(old) = moved["replaced_attribute"].as_str() {
                    let old = Uuid::parse_str(old)
                        .map_err(|_| unreadable("Invalid replaced attribute"))?;
                    if let Some(new) = fields.get(&old) {
                        links["replaced_attribute"] = json!(new);
                    }
                }
                // Bài chỉ đi theo bản sao khi Doc cũng được chép. Bài còn chung thì hoàn tác ở bản
                // sao không được kéo nó khỏi bản gốc.
                let mut bodies: Vec<MovedBody> = match &moved["moved_bodies"] {
                    Value::Null => Vec::new(),
                    bodies => super::records::decode(bodies)?,
                };
                let new_doc = |id| ctx.remapped_id("doc", id);
                bodies.retain_mut(|body| {
                    body.displaced_doc_id = body.displaced_doc_id.and_then(new_doc);
                    new_doc(body.doc_id).map(|id| body.doc_id = id).is_some()
                });
                if !bodies.is_empty() {
                    links["moved_bodies"] = json!(bodies);
                }
                // Mục đã thêm thuộc về đích, đích không được chép thì không được gỡ.
                if kept_copied && !moved["added_sections"].is_null() {
                    links["added_sections"] = moved["added_sections"].clone();
                }
                // Trường chép sang đích, và giá trị của đích phải nhường chỗ, theo đúng bên được chép.
                let sides = (
                    kept_copied.then_some(log.kept_profile_id),
                    copied(log.merged_profile_id).then_some(log.merged_profile_id),
                );
                if !moved["profile"].is_null() {
                    let mut profile: MovedProfile = super::records::decode(&moved["profile"])?;
                    profile.remap(sides.0, sides.1, child);
                    links["profile"] = json!(profile);
                }
                let mut dropped: Vec<Dropped> = super::records::decode(&log.dropped)?;
                // Đích không được chép thì hoàn tác ở bản sao không trả gì cho nó.
                dropped.retain(|_| kept_copied);
                for item in &mut dropped {
                    item.remap(
                        sides,
                        |parent, id| child(parent, "attribute_id", id),
                        |parent, id| {
                            ctx.remapped_id(CITATION, id)
                                .unwrap_or_else(|| child(parent, "citation_id", id))
                        },
                        |id| ctx.remapped_id("asset", id).unwrap_or(id),
                    );
                }
                log.dropped = json!(dropped);
                log.moved_links = links;
            }
            _ => {}
        }
    }
    Ok(records)
}
