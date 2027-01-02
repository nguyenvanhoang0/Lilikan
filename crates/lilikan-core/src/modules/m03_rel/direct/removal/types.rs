//! M3 · Chuyển loại và hoàn tác bằng nhật ký của lượt lưu trữ.
use super::*;
use crate::foundation::n1_vault::core_events::{NewCoreEvent, append_core_event};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Mã sự kiện của lượt bỏ loại.
const TYPE_REMOVED: &str = "rel.type_removed";

/// Payload của lượt bỏ loại.
#[derive(Default, Serialize, Deserialize)]
struct TypeRemoved {
    op_id: Uuid,
    /// Quan hệ đã ở chỗ vượt số hay vòng ngay lúc bỏ, nên không chặn lượt lấy lại.
    items: BTreeSet<Uuid>,
}

fn record_removal(
    tx: &Transaction,
    scope: Uuid,
    type_id: Uuid,
    removed: &TypeRemoved,
    now: UtcMs,
) -> Result<(), AppError> {
    let payload = serde_json::to_value(removed).map_err(|_| AppError::new("internal.bug"))?;
    append_core_event(
        tx,
        &NewCoreEvent {
            event_kind: TYPE_REMOVED,
            scope_id: Some(scope),
            context_id: None,
            object_id: Some(type_id),
            object_kind: Some("rel_type"),
            payload: Some(&payload),
        },
        now,
    )?;
    Ok(())
}

// Lượt bỏ trước P-G89, sự kiện đã dọn hay kho dựng từ gói thì không có gì để nhớ.
fn recorded_removal(
    tx: &Transaction,
    op_id: Uuid,
    type_id: Uuid,
) -> Result<BTreeSet<Uuid>, AppError> {
    let payload: Option<String> = tx
        .query_row(
            "SELECT payload FROM core_events WHERE event_kind=?1 AND object_id=?2
             AND json_extract(payload,'$.op_id')=?3",
            params![TYPE_REMOVED, type_id.as_bytes(), op_id.to_string()],
            |row| row.get(0),
        )
        .optional()?;
    let removed: Option<TypeRemoved> = payload.and_then(|text| serde_json::from_str(&text).ok());
    Ok(removed.unwrap_or_default().items)
}

/// Chiều phải do bên gọi chọn khi chuyển từ loại không hướng sang có hướng.
#[derive(Clone, Debug)]
pub enum RemovalMode {
    RemoveAll,
    Convert {
        to: Uuid,
        reversed: Vec<Uuid>,
        kept: Vec<Uuid>,
    },
}

/// Liệt kê mã và tên loại đang dùng, kể cả khi tắt tính năng.
pub fn list_types(v: &Vault, scope: Uuid) -> Result<Vec<(Uuid, String)>, AppError> {
    v.read(DbFile::Workspace, |c| {
        let mut q = c.prepare(
            "SELECT type_id,name FROM rel_types JOIN objects ON object_id=type_id WHERE
             scope_id=?1 AND lifecycle='active' AND presence='present' ORDER BY
             name,type_id",
        )?;
        Ok(
            q.query_map([scope.as_bytes()], |row| Ok((uuid(row, 0)?, row.get(1)?)))?
                .collect::<rusqlite::Result<_>>()?,
        )
    })
}

fn owner(c: &Connection, id: Uuid) -> Result<Uuid, AppError> {
    c.query_row(
        "SELECT scope_id FROM rel_types WHERE type_id=?1",
        [id.as_bytes()],
        |row| uuid(row, 0),
    )
    .optional()?
    .ok_or_else(|| invalid("type_id"))
}

/// Xem cả quan hệ đang lưu trữ. Sai loại trả input.invalid.
pub fn preview_type_removal(v: &Vault, id: Uuid) -> Result<Vec<TypeMember>, AppError> {
    v.read(DbFile::Workspace, |c| {
        owner(c, id)?;
        members(c, id)
    })
}

/// Xóa loại bằng lưu trữ. Sai chiều, cặp, loại hoặc đồ thị trả input.invalid, tắt trả module.off.
pub fn remove_type(
    v: &Vault,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    op_id: OpId,
    id: Uuid,
    mode: RemovalMode,
    now: UtcMs,
) -> Result<(), AppError> {
    v.write(DbFile::Workspace, |tx| {
        remove_type_in(tx, wiki, op_id, id, mode, now)?;
        shift::refresh_scope(tx, owner(tx, id)?)
    })
}

fn remove_type_in(
    tx: &Transaction,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    op_id: OpId,
    id: Uuid,
    mode: RemovalMode,
    now: UtcMs,
) -> Result<(), AppError> {
    let scope = owner(tx, id)?;
    require_features(tx, scope)?;
    let req = operation(op_id, id, now);
    if replay(tx, &req)? {
        return Ok(());
    }
    let source = graph::rules(tx, scope, id)?;
    let mut rows = members(tx, id)?;
    let removed = TypeRemoved {
        op_id: op_id.0,
        items: batch::standing(tx, &source, &rows)?,
    };
    let RemovalMode::Convert { to, reversed, kept } = mode else {
        let ids: HashSet<_> = rows
            .iter()
            .filter(|m| !m.archived)
            .map(|m| m.relation.id)
            .collect();
        archive::archive(tx, &req, &ids.into_iter().collect::<Vec<_>>())?;
        return record_removal(tx, scope, id, &removed, now);
    };
    let target = graph::rules(tx, scope, to).map_err(|e| first_error(e, &rows))?;
    if id == to || source.half != target.half {
        return Err(first_error(invalid("type_id"), &rows));
    }
    let existing = members(tx, to)?;
    let reverse = check_rows(
        tx,
        wiki,
        &mut rows,
        &existing,
        &target,
        !source.directed && target.directed,
        (reversed, kept),
    )?;
    archive::archive(tx, &req, &[])?;
    record_removal(tx, scope, id, &removed, now)?;
    let mut log = tx.prepare(
            "INSERT INTO
             rel_type_changes(op_id,context_id,relation_id,from_type_id,to_type_id,reversed,old_variant)
             VALUES(?1,?2,?3,?4,?5,?6,?7)",
        )?;
    let mut update = tx.prepare(
        "UPDATE rel_relations SET type_id=?3,source_id=?4,target_id=?5, variant=CASE
             WHEN variant IN (SELECT value FROM json_each((SELECT variants FROM
             rel_types WHERE type_id=?3))) THEN variant END WHERE context_id=?1 AND
             relation_id=?2",
    )?;
    for m in rows {
        let r = m.relation;
        log.execute(params![
            op_id.0.as_bytes(),
            r.context.as_bytes(),
            r.id.as_bytes(),
            id.as_bytes(),
            to.as_bytes(),
            reverse.contains(&r.id),
            r.variant
        ])?;
        update.execute(params![
            r.context.as_bytes(),
            r.id.as_bytes(),
            to.as_bytes(),
            r.source.as_bytes(),
            r.target.as_bytes()
        ])?;
    }
    Ok(())
}

fn first_error(error: AppError, rows: &[TypeMember]) -> AppError {
    match rows.first() {
        Some(m) => error.with_detail(m.detail()),
        None => error,
    }
}

// Duyệt theo giờ tạo rồi ID. Nếu gặp lỗi chiều hay trùng cặp, vẫn phải kiểm
// hồ sơ và đồ thị của các cạnh phía trước để trả đúng lỗi đầu tiên.
fn check_rows(
    tx: &Transaction,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    rows: &mut [TypeMember],
    existing: &[TypeMember],
    target: &graph::Rules,
    choose: bool,
    (reversed, kept): (Vec<Uuid>, Vec<Uuid>),
) -> Result<HashSet<Uuid>, AppError> {
    let ids: HashSet<_> = rows.iter().map(|m| m.relation.id).collect();
    let mut choices = HashMap::new();
    let mut errors = HashMap::new();
    // Lỗi nguồn được ưu tiên. Nếu chỉ còn ID lạ, xét reversed trước kept.
    let mut foreign_field = None;
    for (field, list, reverse) in [("reversed", reversed, true), ("kept", kept, false)] {
        for id in list {
            if !ids.contains(&id) {
                foreign_field.get_or_insert(field);
                continue;
            }
            if !choose || choices.insert(id, reverse).is_some() {
                errors.entry(id).or_insert(field);
            }
        }
    }
    let mut pairs: HashSet<_> = existing
        .iter()
        .filter(|m| !m.archived)
        .map(|m| Pair::new(&m.relation, target))
        .collect();
    let mut reverse = HashSet::new();
    for i in 0..rows.len() {
        let m = &mut rows[i];
        let r = &mut m.relation;
        let id = r.id;
        if choose && !choices.contains_key(&id) {
            errors.insert(id, "kept");
        }
        if choices.get(&id) == Some(&true) {
            reverse.insert(id);
            std::mem::swap(&mut r.source, &mut r.target);
        }
        let error = if let Some(field) = errors.get(&id) {
            invalid(field).with_detail(id.to_string())
        } else if !m.archived && !pairs.insert(Pair::new(r, target)) {
            duplicate(id)
        } else {
            continue;
        };
        validate_conversion(tx, wiki, &rows[..i], target, existing)?;
        return Err(error);
    }
    validate_conversion(tx, wiki, rows, target, existing)?;
    if let Some(field) = foreign_field {
        return Err(invalid(field));
    }
    Ok(reverse)
}

fn validate_conversion(
    tx: &Transaction,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    rows: &[TypeMember],
    rules: &graph::Rules,
    existing: &[TypeMember],
) -> Result<(), AppError> {
    if rules.from.is_empty() && rules.to.is_empty() {
        return batch::validate(tx, rules, existing, rows);
    }
    let mut resolved = HashMap::new();
    for m in rows {
        for id in [m.relation.source, m.relation.target] {
            if let std::collections::hash_map::Entry::Vacant(entry) = resolved.entry(id) {
                entry.insert(
                    wiki.resolve(tx, ResolveRequest { id })
                        .map_err(|e| e.with_detail(m.detail()))?,
                );
            }
        }
    }
    let ids: Vec<_> = resolved
        .values()
        .copied()
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let mut types = HashMap::new();
    // wiki.v1 profile_get nhận tối đa 500 ID, kể cả hồ sơ lưu trữ.
    for chunk in ids.chunks(500) {
        for card in wiki
            .profile_get(
                tx,
                ProfileGetRequest {
                    ids: chunk.to_vec(),
                },
            )?
            .profiles
        {
            types.insert(card.id, card.types);
        }
    }
    for (i, m) in rows.iter().enumerate() {
        for (id, allowed, field) in [
            (m.relation.source, &rules.from, "source_id"),
            (m.relation.target, &rules.to, "target_id"),
        ] {
            let Some(labels) = types.get(&resolved[&id]) else {
                batch::validate(tx, rules, existing, &rows[..i])?;
                return Err(invalid(field).with_detail(m.detail()));
            };
            if !allowed.is_empty() && !allowed.iter().any(|t| labels.contains(t)) {
                batch::validate(tx, rules, existing, &rows[..i])?;
                return Err(
                    invalid_fields([(field, "profile_type_mismatch")]).with_detail(m.detail())
                );
            }
        }
    }
    batch::validate(tx, rules, existing, rows)
}

/// Khôi phục loại và trả số quan hệ bỏ qua. Chỗ vượt số hay vòng có từ lúc bỏ loại thì nhận lại như cũ.
/// Đồ thị sai thêm trả input.invalid, tắt trả module.off.
pub fn restore_type(v: &Vault, op_id: OpId, id: Uuid, now: UtcMs) -> Result<i64, AppError> {
    v.write(DbFile::Workspace, |tx| {
        let scope = owner(tx, id)?;
        require_features(tx, scope)?;
        let mut fresh = false;
        archive::restore(tx, &operation(op_id, id, now), |_, _| {
            fresh = true;
            Ok(())
        })?;
        let prior = tx.query_row(
            "SELECT undo_of_op_id FROM archive_ops WHERE op_id=?1",
            [op_id.0.as_bytes()],
            |r| uuid(r, 0),
        )?;
        if fresh {
            // Hai vế SET đều đọc hàng cũ. Không động vào ghi chú và khoảng đã được sửa.
            tx.execute(
                "UPDATE rel_relations AS r SET type_id=h.from_type_id,variant=h.old_variant,
                 source_id=CASE WHEN h.reversed THEN r.target_id ELSE r.source_id END,
                 target_id=CASE WHEN h.reversed THEN r.source_id ELSE r.target_id END
                 FROM rel_type_changes h WHERE h.op_id=?1 AND r.context_id=h.context_id
                 AND r.relation_id=h.relation_id AND r.type_id=h.to_type_id",
                [prior.as_bytes()],
            )?;
            let rules = graph::rules(tx, scope, id)?;
            let standing = recorded_removal(tx, prior, id)?;
            let (standing, rows): (Vec<_>, Vec<_>) = members(tx, id)?
                .into_iter()
                .partition(|m| standing.contains(&m.relation.id));
            batch::validate(tx, &rules, &standing, &rows)?;
            shift::refresh_scope(tx, scope)?;
        }
        // MHT-06: gửi lại trước lượt sửa kế tiếp, đọc kết quả theo nhật ký gốc.
        Ok(tx.query_row(
            "SELECT count(*) FROM rel_type_changes h JOIN rel_relations r
             USING(context_id,relation_id) WHERE h.op_id=?1 AND
             r.type_id<>h.from_type_id",
            [prior.as_bytes()],
            |r| r.get(0),
        )?)
    })
}
