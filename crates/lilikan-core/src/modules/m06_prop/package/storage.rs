//! Đọc và ghi trọn mệnh đề. Lúc chụp mỗi bảng đúng một câu SQL, không theo số mệnh đề.
use super::{super::turns::insert_seen, record::*, *};
use crate::{
    common::clock::{Clock, SystemClock},
    foundation::n2_library::review::{TurnReview, sync_turn_review},
};
use std::collections::{BTreeMap, HashMap};

const TABLES: [&str; 8] = [
    "prop_propositions",
    "prop_answers",
    "prop_participants",
    "prop_pins",
    "prop_turns",
    "prop_turn_people",
    "prop_turn_seen_answers",
    "prop_closings",
];

/// Bảng codec chưa mang mà có hàng thì báo lỗi, xét toàn kho kể cả khi chọn một Truyện.
pub(super) fn check_tables(db: &Connection) -> Result<(), AppError> {
    let mut stmt = db.prepare(
        "SELECT name FROM sqlite_schema WHERE type='table' AND name GLOB 'prop_*' ORDER BY name",
    )?;
    for name in stmt.query_map([], |r| r.get::<_, String>(0))? {
        let name = name?;
        if TABLES.contains(&name.as_str()) {
            continue;
        }
        let quoted = name.replace('"', "\"\"");
        if db.query_row(
            &format!("SELECT EXISTS(SELECT 1 FROM \"{quoted}\")"),
            [],
            |r| r.get::<_, bool>(0),
        )? {
            let mut error = unreadable(format!("Unsupported proposition table: {name}"));
            error.fields = Some(vec![FieldError {
                field: name,
                reason_key: "unsupported_table".into(),
            }]);
            return Err(error);
        }
    }
    Ok(())
}

pub(super) fn purged_endpoints(db: &Connection) -> Result<BTreeSet<Uuid>, AppError> {
    Ok(db
        .prepare(
            "SELECT object_id FROM objects
             WHERE kind IN ('wiki_profile', 'tl_scene') AND lifecycle='purged_stub'",
        )?
        .query_map([], |r| uuid(r, 0))?
        .collect::<Result<_, _>>()?)
}

fn optional(r: &rusqlite::Row<'_>, index: usize) -> rusqlite::Result<Option<Uuid>> {
    Ok(r.get::<_, Option<[u8; 16]>>(index)?.map(Uuid::from_bytes))
}

/// Cặp ID và loại. Codec chỉ mang ID nên loại lạ phải báo lỗi thay vì mất.
fn endpoint(r: &rusqlite::Row<'_>, index: usize, kind: &str) -> Result<Option<Endpoint>, AppError> {
    let id = optional(r, index)?;
    let stored = r.get::<_, Option<String>>(index + 1)?;
    if stored.as_deref() != id.map(|_| kind) {
        return Err(unreadable(format!("Unexpected endpoint kind: {stored:?}")));
    }
    Ok(id.map(|id| Endpoint::Inside { id }))
}

fn required(end: Option<Endpoint>) -> Result<Endpoint, AppError> {
    end.ok_or_else(|| unreadable("Missing profile endpoint"))
}

pub(super) fn read_one(db: &Connection, id: Uuid) -> Result<Option<Record>, AppError> {
    Ok(read(db, Some(id))?.pop())
}

/// Đọc mọi mệnh đề, hoặc một mệnh đề. Mệnh đề nằm ở hơn một ngữ cảnh trả `io.unreadable`.
pub(super) fn read(db: &Connection, only: Option<Uuid>) -> Result<Vec<Record>, AppError> {
    let key = only.map(Uuid::into_bytes);
    let args = rusqlite::params_from_iter(key);
    let filter = if only.is_some() {
        "WHERE p.proposition_id=?1"
    } else {
        ""
    };
    // Bảng con lấy qua mệnh đề để dùng được khóa (ngữ cảnh, mệnh đề) khi đọc một mệnh đề.
    let load = |columns: &str, table: &str, order: &str| {
        db.prepare_cached(&format!(
            "SELECT p.proposition_id, {columns} FROM prop_propositions p
             CROSS JOIN {table} t ON t.context_id=p.context_id
             AND t.proposition_id=p.proposition_id {filter} {order}"
        ))
    };
    let mut records = Vec::<Record>::new();
    let mut index = HashMap::new();
    let mut stmt = db.prepare_cached(&format!(
        "SELECT p.proposition_id, c.scope_id, p.context_id, o.lifecycle='archived', p.question,
                p.start_chapter_id, p.start_scene_id, p.start_scene_kind, p.status,
                p.closed_reason, p.created_utc_ms, p.start_before_story, p.note
         FROM prop_propositions p JOIN contexts c USING(context_id)
         JOIN objects o ON o.object_id=p.proposition_id {filter} ORDER BY p.proposition_id"
    ))?;
    let mut rows = stmt.query(args.clone())?;
    while let Some(r) = rows.next()? {
        let id = uuid(r, 0)?;
        if index.insert(id, records.len()).is_some() {
            return Err(unreadable(format!(
                "Proposition exists in several contexts: {id}"
            )));
        }
        records.push(Record {
            archived: r.get(3)?,
            question: r.get(4)?,
            start_chapter_id: optional(r, 5)?,
            start_scene: endpoint(r, 6, "tl_scene")?,
            status: r.get(8)?,
            closed_reason: r.get(9)?,
            created_utc_ms: r.get(10)?,
            start_before_story: r.get(11)?,
            note: r.get(12)?,
            ..Record::new(id, uuid(r, 1)?, uuid(r, 2)?)
        });
    }
    let slot = |r: &rusqlite::Row<'_>| -> Result<usize, AppError> {
        let id = uuid(r, 0)?;
        index
            .get(&id)
            .copied()
            .ok_or_else(|| unreadable(format!("Missing proposition: {id}")))
    };

    let mut stmt = load(
        "t.answer_id, t.answer_version, t.answer_text, t.group_key, t.is_final,
         t.created_utc_ms, t.answer_profile_id, t.answer_profile_kind",
        "prop_answers",
        "ORDER BY p.proposition_id, t.answer_id, t.answer_version",
    )?;
    let mut rows = stmt.query(args.clone())?;
    while let Some(r) = rows.next()? {
        records[slot(r)?].answers.push(AnswerRow {
            answer_id: uuid(r, 1)?,
            answer_version: r.get(2)?,
            answer_text: r.get(3)?,
            group_key: r.get(4)?,
            is_final: r.get(5)?,
            created_utc_ms: r.get(6)?,
            profile: endpoint(r, 7, "wiki_profile")?,
        });
    }
    let mut stmt = load(
        "t.subject_id, t.subject_kind, t.role_code",
        "prop_participants",
        "ORDER BY p.proposition_id, t.subject_id, t.role_code",
    )?;
    let mut rows = stmt.query(args.clone())?;
    while let Some(r) = rows.next()? {
        records[slot(r)?].participants.push(ParticipantRow {
            profile: required(endpoint(r, 1, "wiki_profile")?)?,
            role_code: r.get(3)?,
        });
    }
    let mut stmt = load(
        "t.profile_id, t.profile_kind, t.sort",
        "prop_pins",
        "ORDER BY p.proposition_id, t.profile_id",
    )?;
    let mut rows = stmt.query(args.clone())?;
    while let Some(r) = rows.next()? {
        records[slot(r)?].pins.push(PinRow {
            profile: required(endpoint(r, 1, "wiki_profile")?)?,
            sort: r.get(3)?,
        });
    }
    let mut stmt = load(
        "t.chapter_id, t.scene_id, t.scene_kind, t.kind_code, t.final_answers, t.closed_utc_ms",
        "prop_closings",
        "",
    )?;
    let mut rows = stmt.query(args.clone())?;
    while let Some(r) = rows.next()? {
        records[slot(r)?].closing = Some(ClosingRow {
            chapter_id: optional(r, 1)?,
            scene: endpoint(r, 2, "tl_scene")?,
            kind_code: r.get(4)?,
            final_answers: serde_json::from_str(&r.get::<_, String>(5)?)
                .map_err(|e| unreadable(format!("Invalid closing answers: {e}")))?,
            closed_utc_ms: r.get(6)?,
        });
    }
    let mut turns = HashMap::new();
    let mut stmt = load(
        "t.turn_id, t.chapter_id, t.scene_id, t.scene_kind, t.sort, t.implication,
         t.leans_answer_id, t.leans_version, t.hidden, t.orphan_code, t.orphan_hidden,
         t.turn_kind, t.answer_negated, t.implied_proposition_id, t.implied_answer_id,
         t.implied_answer_version, t.before_story, t.quote",
        "prop_turns",
        "ORDER BY t.rowid",
    )?;
    let mut rows = stmt.query(args.clone())?;
    while let Some(r) = rows.next()? {
        let at = slot(r)?;
        let id = uuid(r, 1)?;
        turns.insert(id, (at, records[at].turns.len()));
        records[at].turns.push(TurnRow {
            turn_id: id,
            chapter_id: optional(r, 2)?,
            scene: endpoint(r, 3, "tl_scene")?,
            sort: r.get(5)?,
            implication: r.get(6)?,
            leans_answer_id: optional(r, 7)?,
            leans_version: r.get(8)?,
            hidden: r.get(9)?,
            orphan_code: r.get(10)?,
            orphan_hidden: r.get(11)?,
            turn_kind: r.get(12)?,
            answer_negated: r.get(13)?,
            implied_proposition_id: optional(r, 14)?,
            implied_answer_id: optional(r, 15)?,
            implied_answer_version: r.get(16)?,
            before_story: r.get(17)?,
            quote: r.get(18)?,
            seen_answers: vec![],
            people: vec![],
        });
    }
    let mut stmt = load(
        "t.turn_id, t.answer_id, t.answer_version",
        "prop_turn_seen_answers",
        "ORDER BY p.proposition_id, t.turn_id, t.answer_id",
    )?;
    let mut rows = stmt.query(args.clone())?;
    while let Some(r) = rows.next()? {
        let id = uuid(r, 1)?;
        let &(at, turn) = turns
            .get(&id)
            .ok_or_else(|| unreadable(format!("Missing turn: {id}")))?;
        records[at].turns[turn].seen_answers.push(SeenRow {
            answer_id: uuid(r, 2)?,
            answer_version: r.get(3)?,
        });
    }
    let mut stmt = db.prepare_cached(&format!(
        "SELECT h.turn_id, h.subject_id, h.subject_kind, h.is_reader, h.role_code, h.reaction_code
         FROM prop_propositions p CROSS JOIN prop_turns t ON t.context_id=p.context_id
         AND t.proposition_id=p.proposition_id CROSS JOIN prop_turn_people h USING(turn_id)
         {filter} ORDER BY h.rowid"
    ))?;
    let mut rows = stmt.query(args)?;
    while let Some(r) = rows.next()? {
        let id = uuid(r, 0)?;
        let &(at, turn) = turns
            .get(&id)
            .ok_or_else(|| unreadable(format!("Missing turn: {id}")))?;
        records[at].turns[turn].people.push(PersonRow {
            profile: endpoint(r, 1, "wiki_profile")?,
            is_reader: r.get(3)?,
            role_code: r.get(4)?,
            reaction_code: r.get(5)?,
        });
    }
    Ok(records)
}

/// Các đáp án của mệnh đề đang được lượt của mệnh đề khác ngụ ý.
pub(super) fn held_answers(
    db: &Connection,
    record: &Record,
) -> Result<BTreeSet<(Uuid, i64)>, AppError> {
    Ok(db
        .prepare_cached(
            "SELECT DISTINCT implied_answer_id, implied_answer_version FROM prop_turns
             WHERE context_id=?1 AND implied_proposition_id=?2 AND proposition_id<>?2",
        )?
        .query_map(
            params![record.context_id.as_bytes(), record.id.as_bytes()],
            |r| Ok((uuid(r, 0)?, r.get(1)?)),
        )?
        .collect::<Result<_, _>>()?)
}

/// Mọi ngụ ý phải có đích sau khi áp quyết định. Kiểm trước câu ghi đầu tiên.
fn check_implied(tx: &Transaction, records: &[Record]) -> Result<(), AppError> {
    let batch: BTreeMap<Uuid, &Record> = records.iter().map(|r| (r.id, r)).collect();
    let mut local = tx.prepare_cached(
        "SELECT EXISTS(SELECT 1 FROM prop_answers WHERE context_id=?1 AND proposition_id=?2
         AND answer_id=?3 AND answer_version=?4)",
    )?;
    for record in records {
        for (target, answer, version) in record.turns.iter().filter_map(TurnRow::implied) {
            if let Some(incoming) = batch.get(&target) {
                // Cả hai cùng lấy từ gói nên thiếu đích là gói sai, không phải do lựa chọn.
                if !incoming
                    .answers
                    .iter()
                    .any(|a| (a.answer_id, a.answer_version) == (answer, version))
                {
                    return Err(unreadable(format!("Missing implied answer: {target}")));
                }
            } else if !local.query_row(
                params![
                    record.context_id.as_bytes(),
                    target.as_bytes(),
                    answer.as_bytes(),
                    version
                ],
                |r| r.get::<_, bool>(0),
            )? {
                return Err(conflict(target));
            }
        }
    }
    Ok(())
}

/// Nạp cả lô, thay tại chỗ các mệnh đề trong `replace`. Khóa ngoại của ngụ ý nối các mệnh đề
/// nên mọi lượt cũ đi trước, mọi đáp án của lô vào trước lượt đầu tiên.
/// Ngụ ý tới đáp án không có ở kho đích trả `conflict.state` kèm ID mệnh đề đích.
pub(super) fn write(
    tx: &Transaction,
    records: &[Record],
    replace: &BTreeSet<Uuid>,
) -> Result<(), AppError> {
    check_implied(tx, records)?;
    let mut old_turns = Vec::new();
    for record in records.iter().filter(|r| replace.contains(&r.id)) {
        old_turns.push((record, clear(tx, record)?));
    }
    for record in records {
        proposition(tx, record, replace.contains(&record.id))?;
    }
    for record in records {
        links(tx, record)?;
    }
    for record in records {
        turns(tx, record)?;
    }
    reviews(tx, records, &old_turns)
}

/// Bỏ hàng con cũ, trừ đáp án. Trả ID các lượt đã bỏ để đóng việc của chúng.
fn clear(tx: &Transaction, record: &Record) -> Result<BTreeSet<Uuid>, AppError> {
    let key = params![record.context_id.as_bytes(), record.id.as_bytes()];
    let old = tx
        .prepare_cached("SELECT turn_id FROM prop_turns WHERE context_id=?1 AND proposition_id=?2")?
        .query_map(key, |r| uuid(r, 0))?
        .collect::<Result<_, _>>()?;
    tx.execute(
        "DELETE FROM prop_turn_people WHERE turn_id IN
         (SELECT turn_id FROM prop_turns WHERE context_id=?1 AND proposition_id=?2)",
        key,
    )?;
    for table in [
        "prop_turn_seen_answers",
        "prop_turns",
        "prop_participants",
        "prop_pins",
        "prop_closings",
    ] {
        tx.execute(
            &format!("DELETE FROM {table} WHERE context_id=?1 AND proposition_id=?2"),
            key,
        )?;
    }
    Ok(old)
}

fn scene_kind(end: Option<Endpoint>) -> Option<&'static str> {
    end.map(|_| "tl_scene")
}

fn bytes(id: Option<Uuid>) -> Option<[u8; 16]> {
    id.map(Uuid::into_bytes)
}

fn proposition(tx: &Transaction, record: &Record, replace: bool) -> Result<(), AppError> {
    let (ctx, id) = (record.context_id.as_bytes(), record.id.as_bytes());
    let owned = tx
        .query_row(
            "SELECT kind=?2 AND owner_scope_id IS ?3 FROM objects WHERE object_id=?1",
            params![id, KIND, record.owner_scope_id.as_bytes()],
            |r| r.get::<_, bool>(0),
        )
        .optional()?;
    match owned {
        Some(true) => {}
        Some(false) => {
            return Err(AppError::new("db.integrity").with_detail("Proposition ledger mismatch"));
        }
        None => create_object(
            tx,
            record.id,
            KIND,
            Some(record.owner_scope_id),
            record.created_utc_ms,
        )?,
    }
    // Ngữ cảnh phải thuộc đúng Truyện, nếu không hàng ghi ra không màn nào đọc được.
    if story_of(tx, ContextId(record.context_id)).map(|s| s.0).ok() != Some(record.owner_scope_id) {
        return Err(unreadable("Proposition context belongs to another scope"));
    }
    let written = tx.execute(
        if replace {
            "UPDATE prop_propositions SET question=?3, start_chapter_id=?4, start_scene_id=?5,
                    start_scene_kind=?6, status=?7, closed_reason=?8, created_utc_ms=?9,
                    start_before_story=?10, note=?11
             WHERE context_id=?1 AND proposition_id=?2"
        } else {
            "INSERT INTO prop_propositions(context_id, proposition_id, question, start_chapter_id,
                    start_scene_id, start_scene_kind, status, closed_reason, created_utc_ms,
                    start_before_story, note)
             VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)"
        },
        params![
            ctx,
            id,
            record.question,
            bytes(record.start_chapter_id),
            bytes(record.start_scene.map(Endpoint::id)),
            scene_kind(record.start_scene),
            record.status,
            record.closed_reason,
            record.created_utc_ms,
            record.start_before_story,
            record.note
        ],
    )?;
    if written != 1 {
        return Err(AppError::new("db.integrity").with_detail("Missing proposition to replace"));
    }
    if replace {
        let kept: BTreeSet<_> = record
            .answers
            .iter()
            .map(|a| (a.answer_id, a.answer_version))
            .collect();
        // Lượt của mệnh đề này đã bỏ hết, nên ngụ ý còn lại là của mệnh đề khác.
        let held = held_answers(tx, record)?;
        let stored = tx
            .prepare_cached(
                "SELECT answer_id, answer_version FROM prop_answers
                 WHERE context_id=?1 AND proposition_id=?2",
            )?
            .query_map(params![ctx, id], |r| Ok((uuid(r, 0)?, r.get(1)?)))?
            .collect::<Result<Vec<(Uuid, i64)>, _>>()?;
        for key in stored {
            if !kept.contains(&key) && !held.contains(&key) {
                tx.execute(
                    "DELETE FROM prop_answers WHERE context_id=?1 AND proposition_id=?2
                     AND answer_id=?3 AND answer_version=?4",
                    params![ctx, id, key.0.as_bytes(), key.1],
                )?;
            }
        }
    }
    let mut stmt = tx.prepare_cached(
        "INSERT INTO prop_answers(context_id, proposition_id, answer_id, answer_version,
                answer_text, group_key, is_final, created_utc_ms, answer_profile_id,
                answer_profile_kind)
         VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
         ON CONFLICT(context_id, proposition_id, answer_id, answer_version) DO UPDATE
         SET answer_text=excluded.answer_text, group_key=excluded.group_key,
             is_final=excluded.is_final, created_utc_ms=excluded.created_utc_ms,
             answer_profile_id=excluded.answer_profile_id,
             answer_profile_kind=excluded.answer_profile_kind",
    )?;
    for a in &record.answers {
        stmt.execute(params![
            ctx,
            id,
            a.answer_id.as_bytes(),
            a.answer_version,
            a.answer_text,
            a.group_key,
            a.is_final,
            a.created_utc_ms,
            bytes(a.profile.map(Endpoint::id)),
            a.profile.map(|_| "wiki_profile")
        ])?;
    }
    Ok(())
}

fn links(tx: &Transaction, record: &Record) -> Result<(), AppError> {
    let (ctx, id) = (record.context_id.as_bytes(), record.id.as_bytes());
    for p in &record.participants {
        insert_role(
            tx,
            ContextId(record.context_id),
            record.id,
            p.profile.id(),
            &p.role_code,
        )?;
    }
    let mut stmt = tx.prepare_cached(
        "INSERT INTO prop_pins(context_id, proposition_id, profile_id, profile_kind, sort)
         VALUES(?1, ?2, ?3, 'wiki_profile', ?4)",
    )?;
    for p in &record.pins {
        stmt.execute(params![ctx, id, p.profile.id().as_bytes(), p.sort])?;
    }
    if let Some(c) = &record.closing {
        tx.execute(
            "INSERT INTO prop_closings(context_id, proposition_id, chapter_id, scene_id,
                    scene_kind, kind_code, final_answers, closed_utc_ms)
             VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                ctx,
                id,
                bytes(c.chapter_id),
                bytes(c.scene.map(Endpoint::id)),
                scene_kind(c.scene),
                c.kind_code,
                serde_json::to_string(&c.final_answers)
                    .map_err(|e| AppError::new("internal.bug").with_detail(e.to_string()))?,
                c.closed_utc_ms
            ],
        )?;
    }
    Ok(())
}

/// Chèn theo thứ tự tạo, vì `automatic_sort` suy số thứ tự từ `rowid`.
fn turns(tx: &Transaction, record: &Record) -> Result<(), AppError> {
    let mut turn = tx.prepare_cached(
        "INSERT INTO prop_turns(turn_id, context_id, proposition_id, chapter_id, scene_id,
                scene_kind, sort, implication, leans_answer_id, leans_version, hidden,
                orphan_code, orphan_hidden, turn_kind, answer_negated, implied_proposition_id,
                implied_answer_id, implied_answer_version, before_story, quote)
         VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18,
                ?19, ?20)",
    )?;
    let mut person = tx.prepare_cached(
        "INSERT INTO prop_turn_people(turn_id, subject_id, subject_kind, is_reader, role_code,
                reaction_code)
         VALUES(?1, ?2, ?3, ?4, ?5, ?6)",
    )?;
    for t in &record.turns {
        turn.execute(params![
            t.turn_id.as_bytes(),
            record.context_id.as_bytes(),
            record.id.as_bytes(),
            bytes(t.chapter_id),
            bytes(t.scene.map(Endpoint::id)),
            scene_kind(t.scene),
            t.sort,
            t.implication,
            bytes(t.leans_answer_id),
            t.leans_version,
            t.hidden,
            t.orphan_code,
            t.orphan_hidden,
            t.turn_kind,
            t.answer_negated,
            bytes(t.implied_proposition_id),
            bytes(t.implied_answer_id),
            t.implied_answer_version,
            t.before_story,
            t.quote
        ])?;
        for p in &t.people {
            person.execute(params![
                t.turn_id.as_bytes(),
                bytes(p.profile.map(Endpoint::id)),
                p.profile.map(|_| "wiki_profile"),
                p.is_reader,
                p.role_code,
                p.reaction_code
            ])?;
        }
        insert_seen(
            tx,
            (ContextId(record.context_id), record.id, t.turn_id),
            t.seen_answers
                .iter()
                .map(|a| (a.answer_id, a.answer_version)),
        )?;
    }
    Ok(())
}

/// Gói không mang hàng đợi Cần xử lý, nên mở lại việc của lượt mất cảnh đang hiện và đóng
/// việc của lượt đã bỏ hay không còn mất cảnh.
fn reviews(
    tx: &Transaction,
    records: &[Record],
    old_turns: &[(&Record, BTreeSet<Uuid>)],
) -> Result<(), AppError> {
    let now = SystemClock::default().utc_now_ms()?;
    let mut switches = BTreeMap::new();
    let mut sync = |record: &Record, turn: Uuid, code: &str, shown: bool| {
        let ctx = ContextId(record.context_id);
        let enabled = match switches.get(&record.context_id) {
            Some(on) => *on,
            None => {
                let on = match enabled(tx, ctx) {
                    Ok(_) => true,
                    Err(e) if e.code == "module.off" => false,
                    Err(e) => return Err(e),
                };
                switches.insert(record.context_id, on);
                on
            }
        };
        sync_turn_review(
            tx,
            TurnReview {
                scope: record.owner_scope_id,
                context: ctx,
                proposition: record.id,
                turn,
                code,
                visible: shown,
                enabled,
            },
            now,
        )
    };
    let mut replaced = BTreeMap::new();
    for (record, old) in old_turns {
        for turn in old {
            if !record.turns.iter().any(|t| t.turn_id == *turn) {
                sync(record, *turn, "none", false)?;
            }
        }
        replaced.insert(record.id, old);
    }
    for record in records {
        // Thay tại chỗ không đổi vòng đời ở máy, nên cờ của gói chỉ đúng với bản ghi mới.
        let old = replaced.get(&record.id);
        let active = (old.is_some() || !record.archived)
            && tx.query_row(
                "SELECT lifecycle='active' FROM objects WHERE object_id=?1",
                [record.id.as_bytes()],
                |r| r.get::<_, bool>(0),
            )?;
        for t in &record.turns {
            let known = old.is_some_and(|old| old.contains(&t.turn_id));
            if t.orphan_code != "none" || known {
                sync(
                    record,
                    t.turn_id,
                    &t.orphan_code,
                    active && !t.hidden && !t.orphan_hidden,
                )?;
            }
        }
    }
    Ok(())
}
