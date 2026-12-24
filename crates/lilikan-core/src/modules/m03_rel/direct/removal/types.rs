//! M3 · Chuyển loại và hoàn tác bằng nhật ký của lượt lưu trữ.
use super::*;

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
        let scope = owner(tx, id)?;
        require_features(tx, scope)?;
        let req = operation(op_id, id, now);
        if replay(tx, &req)? {
            return Ok(());
        }
        let source = graph::rules(tx, scope, id)?;
        let mut rows = members(tx, id)?;
        let RemovalMode::Convert { to, reversed, kept } = mode else {
            let ids: HashSet<_> = rows
                .iter()
                .filter(|m| !m.archived)
                .map(|m| m.relation.id)
                .collect();
            return archive::archive(tx, &req, &ids.into_iter().collect::<Vec<_>>());
        };
        let target = graph::rules(tx, scope, to).map_err(|e| match rows.first() {
            Some(m) => e.with_detail(m.detail()),
            None => e,
        })?;
        if id == to || source.half != target.half {
            return Err(invalid("type_id"));
        }
        let choices: HashSet<_> = reversed.iter().chain(&kept).copied().collect();
        let required: HashSet<_> = rows
            .iter()
            .filter(|_| !source.directed && target.directed)
            .map(|m| m.relation.id)
            .collect();
        if choices != required || choices.len() != reversed.len() + kept.len() {
            return Err(invalid("relation_ids"));
        }
        let reverse: HashSet<_> = reversed.into_iter().collect();
        for m in &mut rows {
            let r = &mut m.relation;
            if reverse.contains(&r.id) {
                std::mem::swap(&mut r.source, &mut r.target)
            }
        }
        let existing = members(tx, to)?;
        check_pairs(&existing, &rows, target.directed)?;
        check_profiles(tx, wiki, &rows, &target)?;
        batch::validate(tx, &target, &existing, &rows)?;
        archive::archive(tx, &req, &[])?;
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
    })
}

fn check_pairs(
    existing: &[TypeMember],
    rows: &[TypeMember],
    directed: bool,
) -> Result<(), AppError> {
    let key = |m: &TypeMember| {
        let r = &m.relation;
        if !directed && r.source > r.target {
            (r.context, r.target, r.source)
        } else {
            (r.context, r.source, r.target)
        }
    };
    let mut pairs: HashSet<_> = existing.iter().map(key).collect();
    for m in rows {
        if !pairs.insert(key(m)) {
            return Err(invalid_fields([("type_id", "duplicate_pair")]).with_detail(m.detail()));
        }
    }
    Ok(())
}

fn check_profiles(
    tx: &Transaction,
    wiki: &impl for<'a> WikiProvider<Transaction<'a>>,
    rows: &[TypeMember],
    rules: &graph::Rules,
) -> Result<(), AppError> {
    if rules.from.is_empty() && rules.to.is_empty() {
        return Ok(());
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
    for m in rows {
        for (id, allowed, field) in [
            (m.relation.source, &rules.from, "source_id"),
            (m.relation.target, &rules.to, "target_id"),
        ] {
            let Some(labels) = types.get(&resolved[&id]) else {
                return Err(invalid(field).with_detail(m.detail()));
            };
            if !allowed.is_empty() && !allowed.iter().any(|t| labels.contains(t)) {
                return Err(
                    invalid_fields([(field, "profile_type_mismatch")]).with_detail(m.detail())
                );
            }
        }
    }
    Ok(())
}

/// Khôi phục loại và trả số quan hệ bỏ qua. Đồ thị sai trả input.invalid, tắt trả module.off.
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
                 FROM rel_type_changes h JOIN objects o ON o.object_id=h.relation_id
                 WHERE h.op_id=?1 AND r.context_id=h.context_id AND
                 r.relation_id=h.relation_id AND r.type_id=h.to_type_id AND
                 o.lifecycle='active' AND o.presence='present' AND NOT EXISTS(SELECT 1
                 FROM rel_type_changes later WHERE later.context_id=h.context_id AND
                 later.relation_id=h.relation_id AND later.rowid>h.rowid)",
                [prior.as_bytes()],
            )?;
            let rules = graph::rules(tx, scope, id)?;
            batch::validate(tx, &rules, &[], &members(tx, id)?)?;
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
