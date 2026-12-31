//! Lấy bản gói cho hồ sơ đã có ở máy: điều kiện để thay và phần dọn trước khi ghi lại.
//! Hàng con cùng ID được sửa tại chỗ ở bước nạp, vì bảng khác trỏ tới chúng.

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{Connection, Transaction, params};
use serde_json::Value;
use uuid::Uuid;

use super::{
    super::{lifecycle::record_ref_replacement, section::section_bodies},
    PROFILE_KIND,
    load::stored_placements,
    records::{Details, MERGE, Profile, Record, unreadable},
};
use crate::{
    common::{UtcMs, error::AppError, id::ContextId},
    foundation::{
        n1_vault::{import::ImportLoadContext, package::IncomingSupport},
        n2_library::{invalidate_volume_undo_placement, review::settle_wiki_ref_reviews},
    },
};

/// Lượt gộp quanh hồ sơ ở gói khác ở máy.
const MERGE_STATE: &str = "merge_state";
/// Hàng con sắp bỏ còn được bảng gói chưa mang trỏ tới.
const IN_USE: &str = "in_use";
/// Mục ở máy đã có bài, còn gói bỏ mục đó hoặc trỏ nó tới bài khác.
const BODY_UNLINKED: &str = "body_unlinked";

/// Các cặp (trường, hồ sơ đích) mà trường của hồ sơ đang trỏ tới.
pub(super) type RefLinks = BTreeSet<(Uuid, Uuid)>;
/// Một chuyển hướng: nguồn đã gộp, đích giữ lại, lượt gộp.
type Link = (Uuid, Uuid, Uuid);
/// Mọi chuyển hướng chạm tới một hồ sơ, cả hai chiều.
type Links = BTreeMap<Uuid, BTreeSet<Link>>;

pub(super) fn support(
    db: &Connection,
    record: &Value,
    group: &[Value],
) -> Result<IncomingSupport, AppError> {
    let profile = match Record::decode(record)? {
        Record::Profile(_, profile) => profile,
        // Bản ghi con thay từng hàng, nên không chặn lựa chọn Lấy của Doc hay ý.
        Record::Link(_) | Record::Adoption(_) | Record::Mark(_) | Record::Review(_) => {
            return Ok(IncomingSupport::Allowed);
        }
        _ => return Ok(IncomingSupport::Unsupported),
    };
    let links = read_links(group, Some(profile.id), |id| id)?;
    profile_support(db, &profile, &links)
}

/// Kiểm lại mọi hồ sơ sắp thay, trước câu ghi đầu tiên của lô.
pub(super) fn require_replaceable(
    db: &Connection,
    records: &[Record],
    replacements: &BTreeSet<Uuid>,
    context: &ImportLoadContext,
) -> Result<(), AppError> {
    // Hồ sơ được chép mang ID mới trong lô. Lượt gộp phải so theo ID nguồn.
    let source = |id| context.copy_origin(id).unwrap_or(id);
    let links = read_links(context.module_records(), None, source)?;
    for record in records {
        if let Record::Profile(_, profile) = record
            && replacements.contains(&profile.id)
            && let IncomingSupport::Blocked { detail, .. } = profile_support(db, profile, &links)?
        {
            return Err(AppError::new("conflict.state").with_detail(detail));
        }
    }
    Ok(())
}

// Hồ sơ chỉ ghi chiều đi vào. Chiều đi ra nằm ở hồ sơ đích hoặc ở bản ghi gộp.
fn read_links(
    group: &[Value],
    only: Option<Uuid>,
    source: impl Fn(Uuid) -> Uuid,
) -> Result<Links, AppError> {
    let id = |value: &Value| {
        value
            .as_str()
            .and_then(|text| Uuid::parse_str(text).ok())
            .ok_or_else(|| unreadable("Invalid Wiki merge reference"))
    };
    let mut links = Links::new();
    let mut add = |profile: Uuid, link: Link| {
        if only.is_none_or(|only| only == profile) {
            links.entry(profile).or_default().insert(link);
        }
    };
    for record in group {
        if record["kind"] == PROFILE_KIND {
            for link in record["redirects"].as_array().into_iter().flatten() {
                let from = source(id(&link["from_profile_id"])?);
                let kept = source(id(&record["id"])?);
                let link = (from, kept, id(&link["merge_id"])?);
                add(from, link);
                add(kept, link);
            }
        } else if record["kind"] == MERGE && record["undone_utc_ms"].is_null() {
            let from = source(id(&record["merged_profile_id"])?);
            let kept = source(id(&record["kept_profile_id"])?);
            add(from, (from, kept, id(&record["id"])?));
        }
    }
    Ok(links)
}

fn profile_support(
    db: &Connection,
    profile: &Profile,
    links: &Links,
) -> Result<IncomingSupport, AppError> {
    // Gói cũ chỉ có tên và loại. Đường thay không chạm hàng con nào nên không có gì để mất.
    let Some(details) = &profile.details else {
        return Ok(IncomingSupport::Allowed);
    };
    let blocked = |reason_key, detail| Ok(IncomingSupport::Blocked { reason_key, detail });
    let local = local_links(db, profile.id)?;
    if links
        .get(&profile.id)
        .map_or(!local.is_empty(), |links| *links != local)
    {
        return blocked(
            MERGE_STATE,
            format!("Wiki profile {} is merged differently here", profile.id),
        );
    }
    if let Some(table) = table_in_use(db, profile.id, details)? {
        return blocked(
            IN_USE,
            format!(
                "{table} still uses rows the package drops from {}",
                profile.id
            ),
        );
    }
    if let Some(code) = unlinked_body(db, profile.id, details)? {
        return blocked(
            BODY_UNLINKED,
            format!(
                "Taking {} would unlink the local body of section {code}",
                profile.id
            ),
        );
    }
    Ok(IncomingSupport::Allowed)
}

/// Mục đầu tiên có bài ở máy mà gói bỏ mục hoặc trỏ sang bài khác. Mục ở gói chưa viết thì
/// không tính: bước nạp giữ bài ở máy.
fn unlinked_body(db: &Connection, id: Uuid, details: &Details) -> Result<Option<String>, AppError> {
    let incoming: BTreeMap<_, _> = details
        .sections
        .iter()
        .map(|item| (item.section_code.as_str(), item.body_doc_id))
        .collect();
    Ok(section_bodies(db, id)?
        .into_iter()
        .find(|(code, local)| {
            incoming
                .get(code.as_str())
                .is_none_or(|doc| doc.is_some_and(|doc| doc != *local))
        })
        .map(|(code, _)| code))
}

fn local_links(db: &Connection, id: Uuid) -> Result<BTreeSet<Link>, AppError> {
    let mut query = db.prepare_cached(
        "SELECT from_profile_id,to_profile_id,merge_id FROM wiki_redirects WHERE from_profile_id=?1
         UNION SELECT from_profile_id,to_profile_id,merge_id FROM wiki_redirects WHERE to_profile_id=?1",
    )?;
    let rows = query.query_map([id.as_bytes()], |row| {
        let id = |i| row.get(i).map(Uuid::from_bytes);
        Ok((id(0)?, id(1)?, id(2)?))
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Hồ sơ đầu tiên đã gộp vào hồ sơ khác ở máy, nên không nhận thêm tham chiếu.
pub(super) fn merged_away(db: &Connection, ids: &BTreeSet<Uuid>) -> Result<Option<Uuid>, AppError> {
    let mut merged = db.prepare_cached("SELECT 1 FROM wiki_redirects WHERE from_profile_id=?1")?;
    for id in ids {
        if merged.exists([id.as_bytes()])? {
            return Ok(Some(*id));
        }
    }
    Ok(None)
}

/// Bảng đầu tiên còn trỏ tới hàng con mà gói bỏ. Bài của mục do `unlinked_body` xét.
fn table_in_use(
    db: &Connection,
    id: Uuid,
    details: &Details,
) -> Result<Option<&'static str>, AppError> {
    let used = |sql: &str| -> Result<Vec<Uuid>, AppError> {
        let mut query = db.prepare_cached(sql)?;
        let rows = query.query_map([id.as_bytes()], |row| row.get(0).map(Uuid::from_bytes))?;
        Ok(rows.collect::<Result<_, _>>()?)
    };
    let fields: BTreeSet<_> = details
        .attributes
        .iter()
        .map(|item| item.attribute_id)
        .collect();
    let citations = used(
        "SELECT DISTINCT c.attribute_id FROM wiki_attributes a
         JOIN wiki_citations c ON c.attribute_id=a.attribute_id WHERE a.profile_id=?1",
    )?;
    Ok(citations
        .iter()
        .any(|id| !fields.contains(id))
        .then_some("wiki_citations"))
}

/// Sửa hàng gốc, bỏ hàng con gói không có và gỡ các liên kết để bước nạp ghi lại.
/// Trạng thái Lưu trữ nằm ở `objects` nên không bị chạm. Trả các tham chiếu ở máy trước khi
/// thay, để bước nạp biết tham chiếu nào vừa quay về.
pub(super) fn prepare(
    tx: &Transaction<'_>,
    profile: &Profile,
    now: UtcMs,
) -> Result<RefLinks, AppError> {
    let id = profile.id.as_bytes();
    let changed = tx.execute(
        "UPDATE wiki_profiles SET title=?2,created_utc_ms=?3,updated_utc_ms=?4
         WHERE profile_id=?1 AND EXISTS (SELECT 1 FROM objects
             WHERE object_id=?1 AND kind=?5 AND owner_scope_id IS ?6)",
        params![
            id,
            profile.title,
            profile.created_utc_ms,
            profile.updated_utc_ms,
            PROFILE_KIND,
            profile.owner_scope_id.as_bytes()
        ],
    )?;
    if changed == 0 {
        return Err(
            AppError::new("db.integrity").with_detail("Missing Wiki profile row to replace")
        );
    }
    let Some(details) = &profile.details else {
        // Gói cũ chỉ biết loại chính. Loại thêm ở máy ở lại nếu vẫn hợp với loại đó.
        if let Some(kind) = &profile.profile_type {
            tx.execute(
                "INSERT INTO wiki_profile_types VALUES (?1,?2) ON CONFLICT DO NOTHING",
                params![id, kind],
            )?;
        } else {
            tx.execute("DELETE FROM wiki_profile_types WHERE profile_id=?1", [id])?;
        }
        return Ok(RefLinks::new());
    };
    tx.execute("DELETE FROM wiki_profile_types WHERE profile_id=?1", [id])?;
    if let Some(kind) = &profile.profile_type {
        tx.execute(
            "INSERT INTO wiki_profile_types VALUES (?1,?2)",
            params![id, kind],
        )?;
    }
    tx.execute("DELETE FROM wiki_tag_links WHERE profile_id=?1", [id])?;
    release_placements(tx, profile, details)?;

    let local = local_refs(tx, profile.id)?;
    let incoming: BTreeMap<Uuid, BTreeSet<(i64, Uuid)>> = details
        .attributes
        .iter()
        .map(|field| {
            let refs = field
                .refs
                .iter()
                .map(|link| (link.position, link.target_id));
            (field.attribute_id, refs.collect())
        })
        .collect();
    // Như sửa tay: giá trị `ref` bị thay thì hoàn tác gộp không được đổi nó nữa.
    for (field, refs) in &local {
        if incoming.get(field) != Some(refs) {
            record_ref_replacement(tx, *field)?;
        }
    }
    let kept = links_of(&incoming);
    let local = links_of(&local);
    let dropped = local.difference(&kept).copied().collect::<Vec<_>>();
    settle_wiki_ref_reviews(tx, &dropped, false, now)?;
    tx.execute(
        "DELETE FROM wiki_attribute_refs WHERE attribute_id IN
            (SELECT attribute_id FROM wiki_attributes WHERE profile_id=?1)",
        [id],
    )?;

    let fields = details.attributes.iter().map(|item| hex(item.attribute_id));
    let names = details.names.iter().map(|item| hex(item.name_id));
    let sections = details
        .sections
        .iter()
        .map(|item| item.section_code.clone());
    let names = names.collect::<Vec<_>>();
    for (sql, keep) in [
        (
            // Như gỡ bí danh bằng tay: liên kết ở lại, chỉ thôi ghi tên.
            "UPDATE wiki_text_links SET name_id=NULL WHERE name_id IN
                (SELECT name_id FROM wiki_names WHERE profile_id=?1
                 AND lower(hex(name_id)) NOT IN (SELECT value FROM json_each(?2)))",
            names.clone(),
        ),
        (
            "DELETE FROM wiki_attributes WHERE profile_id=?1
                AND lower(hex(attribute_id)) NOT IN (SELECT value FROM json_each(?2))",
            fields.collect::<Vec<_>>(),
        ),
        (
            "DELETE FROM wiki_names WHERE profile_id=?1
                AND lower(hex(name_id)) NOT IN (SELECT value FROM json_each(?2))",
            names,
        ),
        (
            "DELETE FROM wiki_sections WHERE profile_id=?1
                AND section_code NOT IN (SELECT value FROM json_each(?2))",
            sections.collect(),
        ),
    ] {
        tx.execute(sql, params![id, serde_json::json!(keep).to_string()])?;
    }
    Ok(local)
}

/// Gỡ chỗ xếp để bước nạp ghi lại. Chỗ đổi thì hoàn tác xóa Quyển không được dời hồ sơ nữa,
/// như khi sửa tay.
fn release_placements(
    tx: &Transaction<'_>,
    profile: &Profile,
    details: &Details,
) -> Result<(), AppError> {
    let id = profile.id.as_bytes();
    let local: BTreeSet<(Uuid, Uuid)> = tx
        .prepare_cached("SELECT context_id,volume_id FROM wiki_placements WHERE profile_id=?1")?
        .query_map([id], |row| {
            let id = |i| row.get(i).map(Uuid::from_bytes);
            Ok((id(0)?, id(1)?))
        })?
        .collect::<Result<_, _>>()?;
    let incoming = stored_placements(tx, profile.owner_scope_id.as_bytes(), details)?
        .into_iter()
        .map(|placement| (placement.context_id, placement.volume_id))
        .collect();
    let moved: BTreeSet<Uuid> = local
        .symmetric_difference(&incoming)
        .map(|(context, _)| *context)
        .collect();
    for context in moved {
        invalidate_volume_undo_placement(tx, ContextId(context), profile.id)?;
    }
    tx.execute("DELETE FROM wiki_placements WHERE profile_id=?1", [id])?;
    Ok(())
}

/// Trường → các hàng (vị trí, hồ sơ đích) đang có ở máy.
fn local_refs(
    db: &Connection,
    id: Uuid,
) -> Result<BTreeMap<Uuid, BTreeSet<(i64, Uuid)>>, AppError> {
    let mut query = db.prepare_cached(
        "SELECT r.attribute_id,r.position,r.target_id FROM wiki_attribute_refs r
         JOIN wiki_attributes a ON a.attribute_id=r.attribute_id WHERE a.profile_id=?1",
    )?;
    let rows = query.query_map([id.as_bytes()], |row| {
        let id = |i| row.get(i).map(Uuid::from_bytes);
        Ok((id(0)?, (row.get(1)?, id(2)?)))
    })?;
    let mut fields = BTreeMap::<_, BTreeSet<_>>::new();
    for row in rows {
        let (field, link) = row?;
        fields.entry(field).or_default().insert(link);
    }
    Ok(fields)
}

fn links_of(fields: &BTreeMap<Uuid, BTreeSet<(i64, Uuid)>>) -> RefLinks {
    fields
        .iter()
        .flat_map(|(field, refs)| refs.iter().map(|(_, target)| (*field, *target)))
        .collect()
}

fn hex(id: Uuid) -> String {
    id.simple().to_string()
}
