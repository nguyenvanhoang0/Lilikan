//! Đọc lượt và thứ tự kể của mệnh đề (phiếu P-M41 Bất biến 5, 6).
use super::*;
use std::collections::{HashMap, HashSet};

/// Mã mất chỗ đứng theo `[m06.prop] orphan_code`.
pub(super) const ORPHAN_CODES: [&str; 4] =
    ["none", "scene_deleted", "scene_moved", "chapter_archived"];

/// Thứ hạng Chương rồi chỉ số đơn vị kể.
pub(super) type Position = (usize, u64);

/// Vị trí của Nền. Thứ hạng Chương tính từ 1 nên không chỗ nào khác đứng trước hay bằng.
pub(super) const BEFORE_STORY: Position = (0, 0);

/// Thứ tự kể dùng chung cho đọc và cho phép kiểm điểm bắt đầu.
pub(super) struct NarrativeOrder {
    chapters: HashMap<ChapterId, usize>,
    /// Trống khi Timeline tắt. Mỗi cảnh giữ Chương hiện hành và chỉ số đơn vị kể.
    pub scenes: Option<HashMap<Uuid, (Option<ChapterId>, u64)>>,
}

impl NarrativeOrder {
    pub(super) fn load<'a>(
        tx: &Transaction<'a>,
        timeline: &impl timeline::TimelineProvider<Transaction<'a>>,
        context_id: ContextId,
    ) -> Result<Self, AppError> {
        let chapters = tx
            .prepare_cached(
                "SELECT chapter_id
             FROM chapter_placements
             WHERE context_id=?1
             ORDER BY sort_key, chapter_id",
            )?
            .query_map([context_id.to_bytes()], |r| uuid(r, 0).map(ChapterId))?
            .zip(1..)
            .map(|(chapter, rank)| Ok((chapter?, rank)))
            .collect::<Result<_, AppError>>()?;
        let scenes = match timeline.narrative_units(
            tx,
            timeline::NarrativeUnitsRequest {
                context_id,
                from_chapter_id: None,
                to_chapter_id: None,
            },
        ) {
            Err(e) if e.code == "contract.provider_off" => None,
            units => Some(
                units?
                    .into_iter()
                    .filter_map(|u| Some((u.scene_id?, (u.chapter_id, u.index.get()))))
                    .collect(),
            ),
        };
        Ok(Self { chapters, scenes })
    }

    /// Chương và chỉ số đơn vị kể của cảnh. Trống khi Timeline tắt, cảnh không có trong thứ tự
    /// kể hoặc chưa nằm trong Chương nào.
    pub(super) fn placed(&self, scene: Option<Uuid>) -> Option<(ChapterId, u64)> {
        let &(chapter, index) = self.scenes.as_ref()?.get(&scene?)?;
        Some((chapter?, index))
    }

    /// Chương hiện hành của điểm bắt đầu (P-M64 Bất biến 1): Chương đang chứa cảnh,
    /// không có thì là Chương đã lưu.
    pub(super) fn current_chapter(
        &self,
        stored: Option<ChapterId>,
        scene: Option<Uuid>,
    ) -> Option<ChapterId> {
        self.placed(scene).map(|(chapter, _)| chapter).or(stored)
    }

    /// Cảnh có vị trí đứng theo Chương hiện hành của nó. Lượt gắn Chương, cảnh chưa có vị trí
    /// và mọi lượt khi Timeline tắt đứng trước cảnh đầu của Chương đã lưu.
    pub(super) fn position(
        &self,
        chapter: Option<ChapterId>,
        scene: Option<Uuid>,
    ) -> Option<Position> {
        let (chapter, index) = self.placed(scene).or_else(|| Some((chapter?, 0)))?;
        self.chapters.get(&chapter).map(|&rank| (rank, index))
    }

    /// Như [`Self::position`], thêm Nền.
    pub(super) fn position_of(&self, place: NarrativePlace) -> Option<Position> {
        if place.is_before_story() {
            return Some(BEFORE_STORY);
        }
        self.position(place.chapter(), place.scene())
    }

    /// Vị trí để so hai chỗ đã lưu. Khác [`Self::position_of`]: chỗ ở Chương không còn dùng, và
    /// cảnh không có chỗ kể khi Timeline bật, thì không có vị trí thay vì lùi về Chương.
    pub(super) fn standing(
        &self,
        place: NarrativePlace,
        active: &HashSet<ChapterId>,
    ) -> Option<Position> {
        if place.is_before_story() {
            return Some(BEFORE_STORY);
        }
        if place.scene().is_some() && self.scenes.is_some() {
            self.placed(place.scene())?;
        }
        let chapter = self.current_chapter(place.chapter(), place.scene())?;
        active
            .contains(&chapter)
            .then(|| self.position_of(place))
            .flatten()
    }
}

/// Hàng của lượt theo đúng cột đã lưu, chưa đổi theo trạng thái Timeline.
pub(super) struct StoredTurn {
    pub context: ContextId,
    pub proposition: Uuid,
    pub turn: Turn,
}

fn read_turns(
    c: &Connection,
    filter: &str,
    args: impl rusqlite::Params,
) -> Result<Vec<StoredTurn>, AppError> {
    let mut stmt = c.prepare_cached(&format!(
        "SELECT t.turn_id, t.context_id, t.proposition_id, t.turn_kind, t.chapter_id, t.scene_id,
             t.sort, t.leans_answer_id, t.leans_version, a.answer_text, t.answer_negated,
             t.implied_proposition_id, t.implied_answer_id, t.implied_answer_version,
             i.answer_text, t.hidden, t.orphan_code, t.orphan_hidden, t.before_story,
             t.quote
             FROM prop_turns t
             LEFT JOIN prop_answers a ON a.context_id=t.context_id
             AND a.proposition_id=t.proposition_id
             AND a.answer_id=t.leans_answer_id
             AND a.answer_version=t.leans_version
             LEFT JOIN prop_answers i ON i.context_id=t.context_id
             AND i.proposition_id=t.implied_proposition_id
             AND i.answer_id=t.implied_answer_id
             AND i.answer_version=t.implied_answer_version
             WHERE {filter}"
    ))?;
    let mut people = c.prepare_cached(
        "SELECT subject_id, role_code, reaction_code
             FROM prop_turn_people
             WHERE turn_id=?1",
    )?;
    let mut seen = c.prepare_cached(
        "SELECT s.answer_id, s.answer_version, a.answer_text
             FROM prop_turn_seen_answers s
             JOIN prop_answers a USING(context_id, proposition_id, answer_id, answer_version)
             WHERE s.context_id=?1
             AND s.proposition_id=?2
             AND s.turn_id=?3
             ORDER BY s.answer_id",
    )?;
    let mut rows = stmt.query(args)?;
    let mut turns = Vec::new();
    while let Some(r) = rows.next()? {
        let optional = |i| -> rusqlite::Result<Option<Uuid>> {
            Ok(r.get::<_, Option<[u8; 16]>>(i)?.map(Uuid::from_bytes))
        };
        let recorded = |id: Option<Uuid>, version, text| -> rusqlite::Result<_> {
            id.map(|id| {
                Ok(RecordedAnswer {
                    id,
                    version: r.get(version)?,
                    text: r.get(text)?,
                })
            })
            .transpose()
        };
        let id = uuid(r, 0)?;
        let implied = recorded(optional(12)?, 13, 14)?;
        // P-M70 bỏ CHECK liệt kê để tập mã có thể tăng theo danh mục.
        let orphan: String = r.get(16)?;
        if !ORPHAN_CODES.contains(&orphan.as_str()) {
            return Err(AppError::new("db.integrity"));
        }
        let mut turn = Turn {
            id,
            kind: TurnKind::from_code(&r.get::<_, String>(3)?)?,
            chapter: optional(4)?.map(ChapterId),
            scene: optional(5)?,
            stored_scene: optional(5)?,
            before_story: r.get(18)?,
            sort: r.get(6)?,
            from: vec![],
            to: vec![],
            answer: recorded(optional(7)?, 8, 9)?,
            answer_negated: r.get(10)?,
            implication: optional(11)?.zip(implied),
            seen: vec![],
            quote: r.get(19)?,
            hidden: r.get(15)?,
            orphan,
            orphan_hidden: r.get(17)?,
        };
        let mut found = people.query([id.as_bytes()])?;
        while let Some(p) = found.next()? {
            let subject = p
                .get::<_, Option<[u8; 16]>>(0)?
                .map_or(TurnSubject::Reader, |id| {
                    TurnSubject::Profile(Uuid::from_bytes(id))
                });
            let reaction = p
                .get::<_, Option<String>>(2)?
                .map(|code| Reaction::from_code(&code))
                .transpose()?;
            match p.get::<_, String>(1)?.as_str() {
                "from" => turn.from.push(subject),
                "to" => turn.to.push(Recipient { subject, reaction }),
                _ => return Err(AppError::new("db.integrity")),
            }
        }
        // Loại khác luôn giữ đáp án ở chính lượt nên không có hàng nào để đọc.
        if !turn.kind.rules().answer {
            turn.seen = seen
                .query_map(
                    params![
                        r.get::<_, [u8; 16]>(1)?,
                        r.get::<_, [u8; 16]>(2)?,
                        id.as_bytes()
                    ],
                    |r| {
                        Ok(RecordedAnswer {
                            id: uuid(r, 0)?,
                            version: r.get(1)?,
                            text: r.get(2)?,
                        })
                    },
                )?
                .collect::<Result<_, _>>()?;
        }
        turn.from.sort();
        turn.to.sort();
        turns.push(StoredTurn {
            context: ContextId(uuid(r, 1)?),
            proposition: uuid(r, 2)?,
            turn,
        });
    }
    Ok(turns)
}

pub(super) fn stored_turn(c: &Connection, id: Uuid) -> Result<Option<StoredTurn>, AppError> {
    Ok(read_turns(c, "t.turn_id=?1", [id.as_bytes()])?.pop())
}

/// Lượt của đúng mệnh đề, sai chỗ coi như không có.
pub(super) fn owned_turn(
    c: &Connection,
    ctx: ContextId,
    proposition: Uuid,
    id: Uuid,
) -> Result<Turn, AppError> {
    stored_turn(c, id)?
        .filter(|old| old.context == ctx && old.proposition == proposition)
        .map(|old| old.turn)
        .ok_or_else(|| AppError::new("notfound.object"))
}

/// Chỗ bắt đầu đã lưu. Mệnh đề có thể chỉ lưu cảnh, không lưu Chương.
/// Không có mệnh đề trong ngữ cảnh trả `notfound.object`.
pub(super) fn start_of(
    c: &Connection,
    ctx: ContextId,
    proposition: Uuid,
) -> Result<NarrativePlace, AppError> {
    c.query_row(
        "SELECT start_before_story, start_chapter_id, start_scene_id
             FROM prop_propositions
             WHERE context_id=?1
             AND proposition_id=?2",
        params![ctx.to_bytes(), proposition.as_bytes()],
        |r| Ok(NarrativePlace::read(r, 0)),
    )
    .optional()?
    .ok_or_else(|| AppError::new("notfound.object"))?
}

/// Đọc mọi lượt, gồm lượt đang tắt, theo thứ tự kể rồi `sort` rồi ID. Không ghi gì.
/// Timeline tắt thì xếp theo Chương và để trống `scene`. Đọc được cả khi tắt Mệnh đề.
/// Chạy trong giao dịch của bên gọi vì cổng Timeline cần cùng ảnh chụp.
/// Không có mệnh đề trong ngữ cảnh trả `notfound.object`.
pub fn list_turns<'a>(
    tx: &Transaction<'a>,
    timeline: &impl timeline::TimelineProvider<Transaction<'a>>,
    ctx: ContextId,
    proposition: Uuid,
) -> Result<Vec<Turn>, AppError> {
    start_of(tx, ctx, proposition)?;
    let order = NarrativeOrder::load(tx, timeline, ctx)?;
    let mut turns: Vec<_> = read_turns(
        tx,
        "t.context_id=?1 AND t.proposition_id=?2",
        params![ctx.to_bytes(), proposition.as_bytes()],
    )?
    .into_iter()
    .map(|stored| stored.turn)
    .collect();
    turns.sort_by_cached_key(|turn| {
        let position = if turn.before_story {
            Some(BEFORE_STORY)
        } else {
            order.position(turn.chapter, turn.scene)
        };
        // Chỗ không còn trong ngữ cảnh đứng cuối.
        (position.is_none(), position, turn.sort, turn.id)
    });
    if order.scenes.is_none() {
        for turn in &mut turns {
            turn.scene = None;
        }
    }
    Ok(turns)
}
