//! Chụp, nạp và so hệ cấp bậc, cây kỹ năng cùng danh sách của từng người (P-M96).

use rusqlite::params;

use super::{
    capture::{outside, rows},
    load::{differs, insert, register, rejoin, sql_value, update},
    progress_wire::*,
    wire::NODE_PROFILE,
    *,
};
use crate::foundation::n1_vault::{import::ImportChoices, package::ExternalEndpoint};

pub(super) fn at_scene(row: &Value) -> bool {
    !row[SCENE_FIELD].is_null()
}

/// Kho có lần giữ hoặc lần học nào của người này không.
pub(super) fn has_rows(db: &Connection, holder: Uuid) -> Result<bool, AppError> {
    for list in &LISTS {
        if db
            .prepare_cached(&format!(
                "SELECT 1 FROM {} WHERE {}=?1 AND {}='{PROFILE_KIND}'",
                list.table, list.holder, list.holder_kind
            ))?
            .exists([holder.as_bytes()])?
        {
            return Ok(true);
        }
    }
    Ok(false)
}

fn read_owner(db: &Connection, list: &List, key: Uuid) -> Result<Option<Value>, AppError> {
    let (kind, fields): (_, &[&str]) = if list.owner_kind == SYSTEM_KIND {
        (SYSTEM_KIND, &SYSTEM_COLUMNS)
    } else {
        (TREE_KIND, &TREE_COLUMNS)
    };
    let fields: Vec<_> = fields.iter().map(|name| format!("t.{name}")).collect();
    let mut found = rows(
        db,
        &format!(
            "SELECT '{kind}' AS kind,1 AS codec_version,t.{owner} AS id,
             t.scope_id AS owner_scope_id,o.updated_utc_ms,{} FROM {} t
             JOIN objects o ON o.object_id=t.{owner} WHERE t.{owner}=?1",
            fields.join(","),
            list.owner_table,
            owner = list.owner,
        ),
        [key.as_bytes()],
    )?;
    let Some(mut record) = found.pop() else {
        return Ok(None);
    };
    if kind == SYSTEM_KIND {
        record["ranks"] = json!(rows(
            db,
            &format!(
                "SELECT {} FROM rel_ranks WHERE system_id=?1 ORDER BY sort,rank_id",
                RANK_COLUMNS.join(",")
            ),
            [key.as_bytes()],
        )?);
    } else {
        record["nodes"] = json!(rows(
            db,
            &format!(
                "SELECT {},NULL AS outside_profile_id,NULL AS outside_profile_state
                 FROM rel_skill_nodes WHERE tree_id=?1 ORDER BY sort,node_id",
                NODE_COLUMNS.join(",")
            ),
            [key.as_bytes()],
        )?);
        record["prereqs"] = json!(rows(
            db,
            &format!(
                "SELECT {} FROM rel_skill_prereqs WHERE tree_id=?1
                 ORDER BY node_id,requires_node_id",
                PREREQ_COLUMNS.join(",")
            ),
            [key.as_bytes()],
        )?);
    }
    Ok(Some(record))
}

fn read_holder(db: &Connection, record: Uuid, holder: Uuid) -> Result<Value, AppError> {
    let mut value = json!({
        "kind": HOLDER_KIND, "codec_version": 1, "id": record, "holder_id": holder,
    });
    for list in &LISTS {
        value[list.name] = json!(rows(
            db,
            &format!(
                "SELECT {} FROM {} WHERE {}=?1 AND {}='{PROFILE_KIND}' ORDER BY {}",
                list.columns.join(","),
                list.table,
                list.holder,
                list.holder_kind,
                list.key
            ),
            [holder.as_bytes()],
        )?);
    }
    Ok(value)
}

/// Đọc bản đang có trong kho của một bản ghi trong gói.
pub(super) fn read(db: &Connection, record: &Value) -> Result<Option<Value>, AppError> {
    let key = id(record, "id")?;
    if record["kind"] == HOLDER_KIND {
        return read_holder(db, key, id(record, "holder_id")?).map(Some);
    }
    let list = LISTS
        .iter()
        .find(|list| record["kind"] == list.owner_kind)
        .ok_or_else(|| bad("kind"))?;
    read_owner(db, list, key)
}

/// Chụp hệ, cây, rồi mỗi hồ sơ của Truyện một bản ghi, cả khi danh sách trống: bên nhập cần nó
/// để biết hàng ở máy đã bị gỡ trong gói.
pub(super) fn collect(
    db: &Connection,
    selection: &PackageSelection,
    records: &mut Vec<Value>,
    endpoints: &mut BTreeSet<ExternalEndpoint>,
) -> Result<(), AppError> {
    for list in &LISTS {
        let owners = rows(
            db,
            &format!(
                "SELECT {owner},scope_id FROM {} ORDER BY {owner}",
                list.owner_table,
                owner = list.owner
            ),
            [],
        )?;
        for row in owners {
            if !selection.contains_scope(id(&row, "scope_id")?) {
                continue;
            }
            let Some(mut record) = read_owner(db, list, id(&row, list.owner)?)? else {
                continue;
            };
            if let Some(nodes) = record.get_mut("nodes").and_then(Value::as_array_mut) {
                for node in nodes
                    .iter_mut()
                    .filter(|node| !node["profile_id"].is_null())
                {
                    outside(db, selection, node, &NODE_PROFILE, endpoints)?;
                }
            }
            records.push(record);
        }
    }
    let mut holders = BTreeSet::new();
    for row in rows(
        db,
        "SELECT object_id FROM objects WHERE kind='wiki_profile' AND presence='present'
         AND lifecycle<>'purged_stub' AND owner_scope_id IN
         (SELECT scope_id FROM rel_rank_systems UNION SELECT scope_id FROM rel_skill_trees)
         ORDER BY object_id",
        [],
    )? {
        let holder = id(&row, "object_id")?;
        if selection.contains_object(holder) {
            records.push(read_holder(db, holder, holder)?);
            holders.insert(holder);
        }
    }
    // Chụp đủ hoặc báo lỗi: hàng của người không có bản ghi thì không được lặng lẽ bỏ qua,
    // trừ người đã xóa vĩnh viễn.
    for list in &LISTS {
        for row in rows(
            db,
            &format!(
                "SELECT DISTINCT {} AS holder_id,c.scope_id FROM {} JOIN contexts c USING(context_id)
                 JOIN objects ON object_id={0} WHERE lifecycle<>'purged_stub'",
                list.holder, list.table
            ),
            [],
        )? {
            if selection.contains_scope(id(&row, "scope_id")?)
                && !holders.contains(&id(&row, "holder_id")?)
            {
                return Err(bad(list.holder));
            }
        }
    }
    Ok(())
}

/// Bù cờ mà gói cũ chưa có, đổi ID lồng của bản sao và xếp như lúc đọc kho. Trong gói, bản ghi
/// mang ID người giữ; N1 cấp cho nó một ID khác ID mới của người giữ, nên hai ID khác nhau nghĩa
/// là đang Sao chép.
pub(super) fn expected(
    row: &mut Value,
    context: Option<&ImportLoadContext>,
) -> Result<(), AppError> {
    if let Some(nodes) = row.get_mut("nodes").and_then(Value::as_array_mut) {
        for node in nodes {
            rejoin(node, &NODE_PROFILE);
        }
    }
    if row["kind"] != HOLDER_KIND {
        return Ok(());
    }
    let holder = id(row, "holder_id")?;
    let copied = id(row, "id")? != holder;
    for list in &LISTS {
        let Some(entries) = row[list.name].as_array_mut() else {
            continue;
        };
        for entry in entries.iter_mut() {
            if entry.get(ONLY_HERE).is_none() {
                entry[ONLY_HERE] = json!(0);
            }
            if !copied {
                continue;
            }
            let owner = id(entry, list.owner)?;
            let owner = context
                .is_some_and(|ctx| ctx.copy_origin(owner).is_some())
                .then_some(owner);
            entry[list.key] = json!(copied_row(owner, holder, list.key, id(entry, list.key)?));
        }
        entries.sort_by_key(|entry| entry[list.key].as_str().map(str::to_owned));
    }
    Ok(())
}

/// Bỏ phần được phép lệch ở hậu kiểm lượt nhập: hàng ở cảnh chưa tới bước nạp, và bậc, kỹ năng
/// của máy ở lại vì còn được dùng.
pub(super) fn settle(row: &mut Value, stored: &mut Value) -> Result<(), AppError> {
    for list in &LISTS {
        for value in [&mut *row, &mut *stored] {
            if let Some(entries) = value.get_mut(list.name).and_then(Value::as_array_mut) {
                entries.retain(|entry| !at_scene(entry));
            }
        }
    }
    for (name, field) in [
        ("ranks", "rank_id"),
        ("nodes", "node_id"),
        ("prereqs", "node_id"),
    ] {
        let source = if name == "prereqs" { "nodes" } else { name };
        if let Some(entries) = stored.get_mut(name).and_then(Value::as_array_mut) {
            let known = part_ids(row, source)?;
            entries.retain(|entry| entry[field].as_str().is_some_and(|id| known.contains(id)));
        }
    }
    Ok(())
}

// Khi nhập, gói và kho không khớp là lựa chọn của tác giả. Khi phục hồi, đó là gói hỏng.
fn mismatch(importing: bool, list: &List, owner: Uuid, detail: String) -> AppError {
    if !importing {
        return bad(list.part).with_detail(detail);
    }
    let mut error = AppError::new("conflict.state").with_detail(detail);
    error.fields = Some(vec![FieldError {
        field: format!("{}:{owner}", list.owner_kind),
        reason_key: "missing_record".into(),
    }]);
    error
}

/// Hệ hoặc cây đang giữ bản máy mà thiếu bậc, kỹ năng của một người sắp nạp. Chỉ hỏi kho khi
/// hệ, cây không vào cùng lượt: gói luôn mang đủ phần mà người trong gói dùng.
pub(super) fn missing_owner(
    db: &Connection,
    records: &[Value],
    choices: &ImportChoices,
) -> Result<Option<(&'static str, Uuid)>, AppError> {
    for record in records.iter().filter(|row| row["kind"] == HOLDER_KIND) {
        for list in &LISTS {
            for entry in items(record, list.name)? {
                let owner = id(entry, list.owner)?;
                if !choices.loads(list.owner_kind, owner) && !has_part(db, list, owner, entry)? {
                    return Ok(Some((list.owner_kind, owner)));
                }
            }
        }
    }
    Ok(None)
}

// Lần rời hệ không trỏ bậc nào, chỉ cần có hệ.
fn has_part(db: &Connection, list: &List, owner: Uuid, entry: &Value) -> Result<bool, AppError> {
    if entry[list.part].is_null() {
        return Ok(db
            .prepare_cached(&format!(
                "SELECT 1 FROM {} WHERE {}=?1",
                list.owner_table, list.owner
            ))?
            .exists([owner.as_bytes()])?);
    }
    Ok(db
        .prepare_cached(&format!(
            "SELECT 1 FROM {} WHERE {}=?1 AND {}=?2",
            list.part_table, list.owner, list.part
        ))?
        .exists(params![owner.as_bytes(), text(entry, list.part)?])?)
}

// Người lấy bản gói mà hệ giữ bản máy thì bậc trong gói có thể không có ở hệ đó.
fn check_target(
    tx: &Transaction<'_>,
    list: &List,
    holder: Uuid,
    entry: &Value,
    importing: bool,
) -> Result<(), AppError> {
    let owner = id(entry, list.owner)?;
    let same_scope = tx
        .prepare_cached(&format!(
            "SELECT c.scope_id=t.scope_id AND o.owner_scope_id=t.scope_id
             FROM {} t,contexts c,objects o
             WHERE t.{}=?1 AND c.context_id=?2 AND o.object_id=?3",
            list.owner_table, list.owner
        ))?
        .query_row(
            params![
                owner.as_bytes(),
                id(entry, "context_id")?.as_bytes(),
                holder.as_bytes()
            ],
            |row| row.get::<_, bool>(0),
        )
        .optional()?;
    match same_scope {
        Some(true) => {}
        Some(false) => return Err(bad("context_id")),
        None => {
            return Err(mismatch(
                importing,
                list,
                owner,
                format!("Missing {} {owner}", list.owner_kind),
            ));
        }
    }
    if entry[list.part].is_null() {
        return Ok(());
    }
    let part = text(entry, list.part)?;
    if has_part(tx, list, owner, entry)? {
        return Ok(());
    }
    Err(mismatch(
        importing,
        list,
        owner,
        format!("{} {owner} has no {} {part}", list.owner_kind, list.part),
    ))
}

fn insert_entry(
    tx: &Transaction<'_>,
    list: &List,
    holder: Uuid,
    entry: &Value,
) -> Result<(), AppError> {
    let mut entry = entry.clone();
    entry[list.holder_kind] = json!(PROFILE_KIND);
    let mut fields = list.columns.to_vec();
    fields.push(list.holder_kind);
    insert(tx, list.table, &[(list.holder, holder)], &fields, &entry)
}

fn entry_exists(db: &Connection, list: &List, key: Uuid) -> Result<bool, AppError> {
    Ok(db
        .prepare_cached(&format!(
            "SELECT 1 FROM {} WHERE {}=?1",
            list.table, list.key
        ))?
        .exists([key.as_bytes()])?)
}

// Chỉ mục duy nhất tính mốc theo hệ, còn với lần học thì theo từng kỹ năng.
fn scene_taken(
    db: &Connection,
    list: &List,
    holder: Uuid,
    entry: &Value,
) -> Result<bool, AppError> {
    let part = if list.owner_kind == TREE_KIND {
        "node_id=?5"
    } else {
        "?5 IS ?5"
    };
    Ok(db
        .prepare_cached(&format!(
            "SELECT 1 FROM {} WHERE {}=?1 AND {}=?2 AND context_id=?3 AND from_scene_id=?4
             AND {part}",
            list.table, list.holder, list.owner
        ))?
        .exists(params![
            holder.as_bytes(),
            id(entry, list.owner)?.as_bytes(),
            id(entry, "context_id")?.as_bytes(),
            id(entry, SCENE_FIELD)?.as_bytes(),
            entry[list.part].as_str()
        ])?)
}

fn write_owner(
    tx: &Transaction<'_>,
    list: &List,
    row: &Value,
    replace: bool,
) -> Result<(), AppError> {
    let key = id(row, "id")?;
    let system = list.owner_kind == SYSTEM_KIND;
    let fields: &[&str] = if system {
        &SYSTEM_COLUMNS
    } else {
        &TREE_COLUMNS
    };
    if replace {
        let keys = [(list.owner, key), ("scope_id", id(row, "scope_id")?)];
        update(tx, list.owner_table, keys, fields, row)?;
    } else {
        register(tx, row, list.owner_kind)?;
        insert(tx, list.owner_table, &[(list.owner, key)], fields, row)?;
    }
    let (parts, columns): (Vec<&Value>, &[&str]) = if system {
        (parents_first(items(row, "ranks")?)?, &RANK_COLUMNS)
    } else {
        (items(row, "nodes")?.iter().collect(), &NODE_COLUMNS)
    };
    // Bậc, kỹ năng đang được trỏ tới nên sửa tại chỗ, không xóa rồi chèn lại.
    let sets: Vec<_> = columns[1..]
        .iter()
        .map(|name| format!("{name}=excluded.{name}"))
        .collect();
    let sql = format!(
        "INSERT INTO {}({},{}) VALUES(?{}) ON CONFLICT({},{}) DO UPDATE SET {}",
        list.part_table,
        list.owner,
        columns.join(","),
        ",?".repeat(columns.len()),
        list.owner,
        list.part,
        sets.join(",")
    );
    for part in &parts {
        let mut values = vec![rusqlite::types::Value::Blob(key.as_bytes().to_vec())];
        for field in columns {
            values.push(sql_value(part, field)?);
        }
        tx.prepare_cached(&sql)?
            .execute(rusqlite::params_from_iter(values))?;
    }
    if system {
        return Ok(());
    }
    if replace {
        // Điều kiện của kỹ năng ở lại máy không thuộc gói nên giữ nguyên.
        for part in &parts {
            tx.prepare_cached("DELETE FROM rel_skill_prereqs WHERE tree_id=?1 AND node_id=?2")?
                .execute(params![key.as_bytes(), text(part, "node_id")?])?;
        }
    }
    for prereq in items(row, "prereqs")? {
        insert(
            tx,
            "rel_skill_prereqs",
            &[("tree_id", key)],
            &PREREQ_COLUMNS,
            prereq,
        )?;
    }
    Ok(())
}

/// Gỡ bậc, kỹ năng mà gói đã bỏ và không còn ai dùng. Chạy sau khi nạp danh sách của mọi người
/// trong lô, vì chính lượt này có thể vừa gỡ chỗ dùng cuối.
fn prune(tx: &Transaction<'_>, list: &List, row: &Value) -> Result<(), AppError> {
    let key = id(row, "id")?;
    let system = list.owner_kind == SYSTEM_KIND;
    let known = part_ids(row, if system { "ranks" } else { "nodes" })?;
    let mut extra: Vec<String> = tx
        .prepare_cached(&format!(
            "SELECT {} FROM {} WHERE {}=?1 ORDER BY sort,{0}",
            list.part, list.part_table, list.owner
        ))?
        .query_map([key.as_bytes()], |row| row.get(0))?
        .collect::<Result<Vec<_>, _>>()?;
    extra.retain(|part| !known.contains(part.as_str()));
    // Bậc cha của bậc ở lại, điều kiện của kỹ năng ở lại cũng là còn được dùng.
    let used = if system {
        "SELECT 1 FROM rel_rank_holdings WHERE system_id=?1 AND rank_id=?2 UNION ALL
         SELECT 1 FROM rel_ranks WHERE system_id=?1 AND parent_rank_id=?2"
    } else {
        "SELECT 1 FROM rel_skill_learned WHERE tree_id=?1 AND node_id=?2 UNION ALL
         SELECT 1 FROM rel_skill_prereqs WHERE tree_id=?1 AND requires_node_id=?2"
    };
    loop {
        let before = extra.len();
        let mut kept = Vec::new();
        for part in extra {
            let address = params![key.as_bytes(), part];
            if tx.prepare_cached(used)?.exists(address)? {
                kept.push(part);
                continue;
            }
            if !system {
                tx.prepare_cached("DELETE FROM rel_skill_prereqs WHERE tree_id=?1 AND node_id=?2")?
                    .execute(address)?;
            }
            tx.prepare_cached(&format!(
                "DELETE FROM {} WHERE {}=?1 AND {}=?2",
                list.part_table, list.owner, list.part
            ))?
            .execute(address)?;
        }
        extra = kept;
        if extra.len() == before {
            break;
        }
    }
    if system {
        // Hai bậc cùng số thứ tự bị coi là ngang nhau, nên bậc ở lại mà trùng thì xuống cuối.
        for part in &extra {
            tx.prepare_cached(
                "UPDATE rel_ranks SET sort=(SELECT max(sort)+1 FROM rel_ranks WHERE system_id=?1)
                 WHERE system_id=?1 AND rank_id=?2 AND EXISTS(SELECT 1 FROM rel_ranks o
                 WHERE o.system_id=?1 AND o.rank_id<>?2 AND o.sort=rel_ranks.sort)",
            )?
            .execute(params![key.as_bytes(), part])?;
        }
    }
    Ok(())
}

/// Ghi hệ, cây rồi danh sách của từng người. Hàng ở cảnh để lại cho `write_scene_rows`, nhưng
/// đích của nó vẫn kiểm ở đây để lỗi hiện ra trước khi lô nào của M3 được chốt.
pub(super) fn write(
    tx: &Transaction<'_>,
    records: &[Value],
    replacements: &BTreeSet<Uuid>,
    context: Option<&ImportLoadContext>,
) -> Result<(), AppError> {
    let mut replaced = Vec::new();
    for list in &LISTS {
        for record in records.iter().filter(|row| row["kind"] == list.owner_kind) {
            let mut row = record.clone();
            expected(&mut row, context)?;
            let replace = replacements.contains(&id(&row, "id")?);
            write_owner(tx, list, &row, replace)?;
            if replace {
                replaced.push((list, row));
            }
        }
    }
    let mut holders = Vec::new();
    for record in records.iter().filter(|row| row["kind"] == HOLDER_KIND) {
        let holder = id(record, "holder_id")?;
        if context.is_none() && id(record, "id")? != holder {
            return Err(bad("holder_id"));
        }
        let mut row = record.clone();
        expected(&mut row, context)?;
        holders.push((holder, row));
    }
    // Gỡ hết danh sách cũ trước khi chèn: một lần giữ có thể đã sang người khác khi gộp hồ sơ.
    for (holder, _) in &holders {
        if context.is_some_and(|ctx| ctx.takes_incoming(*holder)) {
            for list in &LISTS {
                tx.prepare_cached(&format!(
                    "DELETE FROM {} WHERE {}=?1 AND {}='{PROFILE_KIND}'",
                    list.table, list.holder, list.holder_kind
                ))?
                .execute([holder.as_bytes()])?;
            }
        }
    }
    for (holder, row) in &holders {
        for list in &LISTS {
            for entry in items(row, list.name)? {
                check_target(tx, list, *holder, entry, context.is_some())?;
                let key = id(entry, list.key)?;
                if entry_exists(tx, list, key)? {
                    let owner = id(entry, list.owner)?;
                    return Err(mismatch(
                        context.is_some(),
                        list,
                        owner,
                        format!("{} {key} belongs to another profile", list.key),
                    ));
                }
                if !at_scene(entry) {
                    insert_entry(tx, list, *holder, entry)?;
                }
            }
        }
    }
    for (list, row) in replaced {
        prune(tx, list, &row)?;
    }
    Ok(())
}

/// Thêm lần giữ, lần học ở cảnh còn thiếu và trả số hàng đã thêm. Hàng đang có trong kho giữ
/// nguyên, vì tác giả có thể đã sửa khi lượt nhập trước bị ngắt.
pub(super) fn write_scene_rows(
    tx: &Transaction<'_>,
    records: &[Value],
    context: Option<&ImportLoadContext>,
) -> Result<usize, AppError> {
    let mut added = 0;
    for record in records.iter().filter(|row| row["kind"] == HOLDER_KIND) {
        let mut row = record.clone();
        expected(&mut row, context)?;
        let holder = id(&row, "holder_id")?;
        // Người nhận ở lượt trước có thể đã bị xóa vĩnh viễn trước khi chạy tiếp.
        let present = tx
            .prepare_cached(
                "SELECT 1 FROM objects WHERE object_id=?1 AND kind=?2 AND lifecycle<>'purged_stub'",
            )?
            .exists(params![holder.as_bytes(), PROFILE_KIND])?;
        for list in LISTS.iter().filter(|_| present) {
            let mut written = Vec::new();
            for entry in items(&row, list.name)?.iter().filter(|row| at_scene(row)) {
                if entry_exists(tx, list, id(entry, list.key)?)? {
                    continue;
                }
                check_target(tx, list, holder, entry, context.is_some())?;
                // Tác giả đã ghi đúng mốc này khi lượt nhập bị ngắt: giữ hàng của máy.
                if scene_taken(tx, list, holder, entry)? {
                    continue;
                }
                insert_entry(tx, list, holder, entry)?;
                written.push(entry);
            }
            if written.is_empty() {
                continue;
            }
            let stored = read_holder(tx, holder, holder)?;
            let stored = items(&stored, list.name)?;
            if !written.iter().all(|entry| stored.contains(entry)) {
                return Err(differs(record));
            }
            added += written.len();
        }
    }
    Ok(added)
}
