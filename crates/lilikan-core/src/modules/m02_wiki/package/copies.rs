//! ID lồng trong gói Wiki v1. Nạp và hậu kiểm cùng dùng ánh xạ của cả lô.
use super::{AppError, ImportLoadContext, Record, records::unreadable};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use uuid::Uuid;

fn child(parent: Uuid, field: &str, id: Uuid) -> Uuid {
    Uuid::new_v5(&parent, format!("{field}:{id}").as_bytes())
}

pub(super) fn decode(
    values: &[Value],
    context: Option<&ImportLoadContext>,
) -> Result<Vec<Record>, AppError> {
    let mut records = values
        .iter()
        .map(Record::decode)
        .collect::<Result<Vec<_>, _>>()?;
    let Some(ctx) = context else {
        return Ok(records);
    };
    let copied = |id| ctx.copy_origin(id).is_some();
    // Mỗi nguồn gộp chỉ có một đích. Nếu chỉ chép đích thì cả nhật ký
    // và chuyển hướng vẫn thuộc nguồn cũ, kể cả khi hậu kiểm bản sao.
    let keep_merge = |source, destination| !copied(destination) || copied(source);
    records.retain(|record| match record {
        Record::Merge(merge) => keep_merge(merge.log.merged_profile_id, merge.log.kept_profile_id),
        _ => true,
    });
    let mut fields = BTreeMap::new();
    let mut merges = BTreeMap::new();
    // Một lượt gộp có thể chuyển trường của hồ sơ xuất hiện sau nó trong gói.
    for record in &mut records {
        match record {
            Record::Profile(_, profile) if copied(profile.id) => {
                let Some(details) = &mut profile.details else {
                    continue;
                };
                details
                    .redirects
                    .retain(|link| keep_merge(link.from_profile_id, profile.id));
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
                        option.option_id = child(scope, "option_id", option.option_id);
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
                log.moved_links = links;
            }
            _ => {}
        }
    }
    Ok(records)
}
