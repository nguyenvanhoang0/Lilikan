//! Đọc cả tập đích một tầng, không truy vấn riêng từng lượt hay từng người.
use super::super::turn_read::NarrativeOrder;
use super::*;

// INDEXED BY và CROSS JOIN ở các câu của tệp này buộc đi từ mệnh đề được hỏi ra. Để SQLite tự
// chọn thì mỗi bảng duyệt mọi lượt và đáp án của ngữ cảnh, lọc 1.000 mệnh đề mất vài giây (P-K10).
// Mệnh đề được hỏi có thể đã lưu trữ. Các đích để xét chủ ý thì phải còn hoạt động.
const TARGETS: &str = "WITH targets(id) AS (
 SELECT ?2
 UNION
 SELECT t.implied_proposition_id
 FROM prop_turns t INDEXED BY ix_prop_turns_context_proposition_leans_answer_leans_version
 JOIN objects o ON o.object_id=t.implied_proposition_id
 JOIN prop_propositions p ON p.context_id=t.context_id AND p.proposition_id=o.object_id
 WHERE t.context_id=?1 AND t.proposition_id=?2 AND t.hidden=0 AND t.orphan_code='none'
 AND o.lifecycle='active' AND o.presence='present'
)";

pub(super) struct Inputs {
    pub main: Script,
    pub others: HashMap<Uuid, Script>,
    pub people: Vec<TurnSubject>,
    /// Lượt gốc của `root` bị cắt vì đứng sau chỗ đóng, theo thứ tự kể.
    pub late: Vec<Uuid>,
}

pub(super) fn read(
    tx: &Transaction,
    order: &NarrativeOrder,
    limits: &Limits,
    ctx: ContextId,
    root: Uuid,
) -> Result<Inputs, AppError> {
    let args = params![ctx.to_bytes(), root.as_bytes()];
    let people = tx
        .prepare_cached(
            "SELECT DISTINCT subject_id FROM prop_participants
 WHERE context_id=?1 AND proposition_id=?2 ORDER BY subject_id",
        )?
        .query_map(args, |r| uuid(r, 0).map(TurnSubject::Profile))?
        .collect::<Result<Vec<_>, _>>()?;
    let mut scripts = HashMap::<Uuid, Script>::new();
    let mut finals=tx.prepare_cached(&format!("{TARGETS}
 SELECT a.proposition_id,a.answer_id FROM targets x
 CROSS JOIN prop_answers a ON a.proposition_id=x.id AND a.context_id=?1
 WHERE a.is_final=1 AND a.answer_version=(SELECT max(b.answer_version) FROM prop_answers b
 WHERE b.context_id=a.context_id AND b.proposition_id=a.proposition_id AND b.answer_id=a.answer_id)"))?;
    let mut rows = finals.query(args)?;
    while let Some(r) = rows.next()? {
        scripts
            .entry(uuid(r, 0)?)
            .or_default()
            .truth
            .insert(uuid(r, 1)?);
    }

    // Một lượt có thể đóng hai vai ở hai bảng. Giữ người nói ở bản ngụ ý
    // chỉ để tra chủ ý trước lượt, không đưa họ vào danh sách người của đích.
    let mut stmt = tx.prepare_cached(&format!(
        "{TARGETS}, selected(board,incoming,id) AS (
 SELECT x.id,0,t.turn_id FROM targets x CROSS JOIN prop_turns t
 ON t.context_id=?1 AND t.proposition_id=x.id
 UNION ALL
 SELECT x.id,1,t.turn_id FROM targets x
 CROSS JOIN prop_turns t INDEXED BY ix_prop_turns_context_implied
 ON t.context_id=?1 AND t.implied_proposition_id=x.id
 JOIN prop_propositions q ON q.context_id=t.context_id AND q.proposition_id=t.proposition_id
 JOIN objects o ON o.object_id=q.proposition_id
 WHERE o.lifecycle='active' AND o.presence='present'
 )
 SELECT s.board,s.incoming,t.turn_id,t.before_story,t.chapter_id,t.scene_id,t.sort,t.turn_kind,
 CASE WHEN s.incoming THEN t.implied_answer_id ELSE t.leans_answer_id END,
 t.answer_negated,p.role_code,p.subject_id,p.reaction_code,t.proposition_id
 FROM selected s CROSS JOIN prop_turns t ON t.turn_id=s.id
 CROSS JOIN prop_turn_people p ON p.turn_id=t.turn_id
 WHERE t.hidden=0 AND t.orphan_code='none'
 ORDER BY s.board,t.turn_id,p.subject_id IS NULL,p.subject_id"
    ))?;
    let mut rows = stmt.query(args)?;
    while let Some(r) = rows.next()? {
        let events = &mut scripts.entry(uuid(r, 0)?).or_default().events;
        let id = uuid(r, 2)?;
        let optional = |i| {
            r.get::<_, Option<[u8; 16]>>(i)
                .map(|v| v.map(Uuid::from_bytes))
        };
        if events.last().is_none_or(|e| e.id != id) {
            let incoming: bool = r.get(1)?;
            let kind = if incoming {
                TurnKind::Say
            } else {
                TurnKind::from_code(&r.get::<_, String>(7)?)?
            };
            let negated = !incoming && r.get(9)?;
            let spoken = match optional(8)? {
                Some(answer_id) => Claim::Answer(SpokenAnswer { answer_id, negated }),
                None if matches!(kind, TurnKind::Witness | TurnKind::Evidence) => Claim::Truth,
                None => return Err(AppError::new("db.integrity")),
            };
            events.push(Event {
                id,
                source: uuid(r, 13)?,
                position: order.position_of(NarrativePlace::read(r, 3)?),
                sort: r.get(6)?,
                incoming,
                kind,
                spoken,
                from: vec![],
                to: vec![],
            });
        }
        let event = events
            .last_mut()
            .ok_or_else(|| AppError::new("db.integrity"))?;
        let subject = optional(11)?.map_or(TurnSubject::Reader, TurnSubject::Profile);
        match r.get::<_, String>(10)?.as_str() {
            "from" => event.from.push(subject),
            "to" => event.to.push(Recipient {
                subject,
                reaction: r
                    .get::<_, Option<String>>(12)?
                    .as_deref()
                    .map(Reaction::from_code)
                    .transpose()?,
            }),
            _ => return Err(AppError::new("db.integrity")),
        }
    }
    read_seen(tx, args, &mut scripts)?;
    let mut late = vec![];
    for (board, script) in &mut scripts {
        script
            .events
            .sort_by_key(|e| (e.position.is_none(), e.position, e.incoming, e.sort, e.id));
        // Mệnh đề nguồn đóng thì lượt không còn tác động ra ngoài. Mệnh đề đích đóng thì lượt
        // không vào bảng đó nữa. Lượt mất chỗ đứng cuối thứ tự kể nên cũng là sau chỗ đóng.
        script.events.retain(|e| {
            let after = |id| {
                limits
                    .get(id)
                    .is_some_and(|limit| e.position.is_none_or(|at| at > *limit))
            };
            let closed = after(board);
            if closed && !e.incoming && *board == root {
                late.push(e.id);
            }
            !closed && !after(&e.source)
        });
    }
    Ok(Inputs {
        main: scripts.remove(&root).unwrap_or_default(),
        others: scripts,
        people,
        late,
    })
}

/// Đổi lượt thấy đủ thành lượt chỉ thấy các đáp án tác giả đã chọn. Không lượt nào có thể có hàng
/// thì không đọc, vì danh sách mệnh đề gọi hàm này cho từng mệnh đề.
fn read_seen(
    tx: &Transaction,
    args: &[&dyn rusqlite::ToSql],
    scripts: &mut HashMap<Uuid, Script>,
) -> Result<(), AppError> {
    let mut events = scripts.values_mut().flat_map(|script| &mut script.events);
    if !events.any(|e| e.spoken == Claim::Truth) {
        return Ok(());
    }
    let mut stmt = tx.prepare_cached(&format!(
        "{TARGETS}
 SELECT s.turn_id,s.answer_id FROM targets x
 CROSS JOIN prop_turn_seen_answers s ON s.context_id=?1 AND s.proposition_id=x.id"
    ))?;
    let mut rows = stmt.query(args)?;
    let mut seen = HashMap::<Uuid, Vec<Uuid>>::new();
    while let Some(r) = rows.next()? {
        seen.entry(uuid(r, 0)?).or_default().push(uuid(r, 1)?);
    }
    if seen.is_empty() {
        return Ok(());
    }
    for e in scripts.values_mut().flat_map(|script| &mut script.events) {
        if e.spoken == Claim::Truth
            && let Some(ids) = seen.remove(&e.id)
        {
            e.spoken = Claim::Seen(ids);
        }
    }
    Ok(())
}
