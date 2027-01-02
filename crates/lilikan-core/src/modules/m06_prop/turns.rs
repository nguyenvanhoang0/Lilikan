//! Ghi lượt của mệnh đề (phiếu P-M41). Lượt mất cảnh theo P-M70.
use super::turn_read::{NarrativeOrder, owned_turn, start_of, stored_turn};
use super::*;
use std::collections::{HashMap, HashSet};

// Miền số nguyên qua IPC (MHT-01).
const MAX_SAFE_INTEGER: i64 = (1_i64 << 53) - 1;

/// Tính năng bật và mệnh đề còn hoạt động. Tách hai lỗi mà `change` của P-M40 gộp chung.
pub(super) fn writable(
    c: &Connection,
    ctx: ContextId,
    proposition: Uuid,
) -> Result<StoryId, AppError> {
    let story = enabled(c, ctx)?;
    let active = c
        .query_row(
            "SELECT o.lifecycle='active'
             FROM prop_propositions p
             JOIN objects o ON o.object_id=p.proposition_id
             WHERE p.context_id=?1
             AND p.proposition_id=?2
             AND o.presence='present'",
            params![ctx.to_bytes(), proposition.as_bytes()],
            |r| r.get::<_, bool>(0),
        )
        .optional()?
        .ok_or_else(|| AppError::new("notfound.object"))?;
    if !active {
        return Err(conflict(proposition));
    }
    Ok(story)
}

pub(super) fn check_fields(r: &TurnContent) -> Result<(), AppError> {
    let rules = r.kind.rules();
    if r.from.is_empty() == rules.from {
        return Err(invalid("from"));
    }
    if r.to.is_empty() {
        return Err(invalid("to"));
    }
    let reacts = |recipient: &Recipient| recipient.reaction.is_some();
    if match rules.reaction {
        ReactionRule::Required => !r.to.iter().all(reacts),
        ReactionRule::Forbidden => r.to.iter().any(reacts),
        ReactionRule::Optional => false,
    } {
        return Err(invalid("reaction"));
    }
    if r.answer.is_some() != rules.answer {
        return Err(invalid("answer"));
    }
    if r.implication.is_some() && !rules.implication {
        return Err(invalid("implication"));
    }
    let distinct: HashSet<_> = r.seen.iter().collect();
    if distinct.len() != r.seen.len() || rules.answer && !r.seen.is_empty() {
        return Err(invalid("seen_answer_ids"));
    }
    if r.sort.is_some_and(|sort| !is_safe(sort)) {
        return Err(invalid("sort"));
    }
    Ok(())
}

pub(super) fn is_safe(value: i64) -> bool {
    (-MAX_SAFE_INTEGER..=MAX_SAFE_INTEGER).contains(&value)
}

struct People {
    from: Vec<TurnSubject>,
    to: Vec<Recipient>,
}

/// Người theo ID hiện hành, xếp ổn định để so nội dung không phụ thuộc thứ tự gửi.
fn people<'a>(
    tx: &Transaction<'a>,
    wiki: &impl wiki::WikiProvider<Transaction<'a>>,
    story: StoryId,
    r: &TurnContent,
) -> Result<People, AppError> {
    let subject = |subject, field| match subject {
        TurnSubject::Profile(id) => {
            profile(tx, wiki, story, id, field).map(|card| TurnSubject::Profile(card.id))
        }
        TurnSubject::Reader => Ok(TurnSubject::Reader),
    };
    let readers = |subjects: &mut dyn Iterator<Item = TurnSubject>| {
        subjects.filter(|s| *s == TurnSubject::Reader).count()
    };
    if readers(&mut r.from.iter().copied()) > 1 {
        return Err(invalid("from"));
    }
    if readers(&mut r.to.iter().map(|to| to.subject)) > 1 {
        return Err(invalid("to"));
    }
    let mut from = r
        .from
        .iter()
        .map(|&s| subject(s, "from"))
        .collect::<Result<Vec<_>, _>>()?;
    let mut to =
        r.to.iter()
            .map(|to| {
                Ok(Recipient {
                    subject: subject(to.subject, "to")?,
                    ..*to
                })
            })
            .collect::<Result<Vec<_>, AppError>>()?;
    from.sort();
    from.dedup();
    to.sort();
    to.dedup();
    // Còn trùng người sau khi gộp hàng giống nhau nghĩa là một người có hai phản ứng.
    if to.windows(2).any(|pair| pair[0].subject == pair[1].subject) {
        return Err(invalid("to"));
    }
    Ok(People { from, to })
}

/// Trả chỗ cần lưu và mạch đã kiểm để sửa lượt không đọc mạch lần hai.
fn location<'a>(
    tx: &Transaction<'a>,
    timeline: &impl timeline::TimelineProvider<Transaction<'a>>,
    story: StoryId,
    start: NarrativePlace,
    context_id: ContextId,
    previous: Option<&Turn>,
    r: &TurnContent,
) -> Result<(NarrativePlace, NarrativeOrder), AppError> {
    let order = NarrativeOrder::load(tx, timeline, context_id)?;
    if r.place.is_before_story() {
        // Mệnh đề chỉ lưu cảnh không có mốc để so khi Timeline tắt, nhưng vẫn sau Nền.
        return if start.is_before_story() {
            Ok((r.place, order))
        } else {
            Err(invalid("location"))
        };
    }
    let chapter_id = r.place.chapter().ok_or_else(|| invalid("chapter_id"))?;
    let scene_id = r.place.scene();
    // Timeline tắt chỉ nhận lại đúng cảnh đang lưu (Quyết định TL 23/12).
    if order.scenes.is_none()
        && scene_id.is_some()
        && scene_id != previous.and_then(|old| old.scene)
    {
        return Err(AppError::new("module.off").with_detail("tl.lin"));
    }
    chapter_in_story(tx, story, chapter_id, "chapter_id")?;
    if let (Some(scene), Some(scenes)) = (scene_id, &order.scenes) {
        // `scene_get` trả cả cảnh đã Lưu trữ nên trạng thái đọc ở sổ đối tượng.
        active(tx, story, scene, "tl_scene", "scene_id")?;
        let found = timeline.scene_get(
            tx,
            timeline::SceneGetRequest {
                context_id,
                ids: vec![scene],
            },
        )?;
        if !found
            .scenes
            .iter()
            .any(|s| s.id == scene && s.planning != timeline::ScenePlanning::Cut)
        {
            return Err(invalid("scene_id"));
        }
        let (placed, _) = scenes.get(&scene).ok_or_else(|| invalid("scene_id"))?;
        if placed.is_some_and(|chapter| chapter != chapter_id) {
            return Err(invalid("chapter_id"));
        }
    }
    let position = order
        .position_of(r.place)
        .ok_or_else(|| invalid("chapter_id"))?;
    // Chương bắt đầu đã rời ngữ cảnh, hoặc mệnh đề chỉ lưu cảnh mà Timeline tắt, thì không còn
    // mốc để so.
    if order
        .position_of(start)
        .is_some_and(|start| position < start)
    {
        return Err(invalid(if scene_id.is_some() && order.scenes.is_some() {
            "scene_id"
        } else {
            "chapter_id"
        }));
    }
    if order.scenes.is_some() {
        return Ok((r.place, order));
    }
    // Timeline tắt: sửa trong cùng Chương giữ cảnh đã lưu để bật lại thì lượt về đúng chỗ
    // (Bất biến 6), đổi Chương thì cảnh cũ không còn đúng nên bỏ.
    let scene = previous
        .filter(|old| old.chapter == Some(chapter_id))
        .and_then(|old| old.scene);
    let place = match scene {
        Some(scene_id) => NarrativePlace::Scene {
            chapter_id: Some(chapter_id),
            scene_id,
        },
        None => NarrativePlace::Chapter(chapter_id),
    };
    Ok((place, order))
}

/// Số thứ tự tự gán: `sort` hiện tại lớn nhất của các lượt tạo trước lượt `id`, cộng 1.
/// Lượt chưa có thì xét mọi lượt. `rowid` tăng theo lần tạo và không đổi khi sửa lượt.
/// Với lượt đã có, đây chỉ là số suy lại, không phải số gốc đã lưu: đúng khi chưa lượt nào tạo
/// trước nó bị đổi `sort`. Gửi lại sau một lần sửa như vậy nằm ngoài MHT-06.
fn automatic_sort(
    c: &Connection,
    ctx: ContextId,
    proposition: Uuid,
    id: Uuid,
) -> Result<i64, AppError> {
    c.query_row(
        "SELECT coalesce(max(sort), 0)
             FROM prop_turns
             WHERE context_id=?1
             AND proposition_id=?2
             AND rowid<coalesce((SELECT rowid
             FROM prop_turns
             WHERE turn_id=?3), 9223372036854775807)",
        params![ctx.to_bytes(), proposition.as_bytes(), id.as_bytes()],
        |r| r.get::<_, i64>(0),
    )?
    .checked_add(1)
    .filter(|sort| is_safe(*sort))
    .ok_or_else(|| invalid("sort"))
}

/// Điều kiện chọn các việc của mệnh đề (`?1`, `?2`) ở một chỗ (`?3` Chương, `?4` cảnh).
/// Còn cảnh thì chỉ so cảnh, như [`NarrativePlace::same`], nên hàng cũ chưa có Chương vẫn khớp.
/// Không có cả hai là «Nền».
const AT_PLACE: &str = "context_id=?1
             AND proposition_id=?2
             AND scene_id IS ?4
             AND (?4 IS NOT NULL OR chapter_id IS ?3)";

/// Số để lượt đã có đứng cuối chỗ mới. Không dùng [`automatic_sort`]: hàm đó chỉ xét lượt tạo
/// trước, nên lượt tạo sớm sẽ chen lên đầu. Không có thứ tự cảnh thì mọi lượt của Chương đọc
/// liền nhau theo `sort`, nên phải xét cả các lượt đang lưu ở cảnh của Chương đó.
fn last_sort(
    c: &Connection,
    (ctx, proposition, id): (ContextId, Uuid, Uuid),
    place: NarrativePlace,
    order: &NarrativeOrder,
) -> Result<i64, AppError> {
    let nearby = if order.scenes.is_none() && place.chapter().is_some() {
        "context_id=?1
             AND proposition_id=?2
             AND (chapter_id=?3 OR scene_id=?4)"
    } else {
        AT_PLACE
    };
    c.query_row(
        &format!(
            "SELECT coalesce(max(sort), 0)
             FROM prop_turns
             WHERE {nearby}
             AND turn_id<>?5"
        ),
        params![
            ctx.to_bytes(),
            proposition.as_bytes(),
            place.chapter().map(|c| c.to_bytes()),
            place.scene().map(Uuid::into_bytes),
            id.as_bytes(),
        ],
        |r| r.get::<_, i64>(0),
    )?
    .checked_add(1)
    .filter(|sort| is_safe(*sort))
    .ok_or_else(|| invalid("sort"))
}

fn current_version(
    c: &Connection,
    ctx: ContextId,
    proposition: Uuid,
    answer: Uuid,
    field: &str,
) -> Result<i64, AppError> {
    c.query_row(
        "SELECT max(answer_version)
             FROM prop_answers
             WHERE context_id=?1
             AND proposition_id=?2
             AND answer_id=?3",
        params![ctx.to_bytes(), proposition.as_bytes(), answer.as_bytes()],
        |r| r.get::<_, Option<i64>>(0),
    )?
    .ok_or_else(|| invalid(field))
}

/// So phần ngoài người và `sort`. Phiên bản đáp án không thuộc nội dung bên gọi gửi.
fn same_fields(turn: &Turn, r: &TurnContent) -> bool {
    let answer = turn.answer.as_ref().map(|answer| SpokenAnswer {
        answer_id: answer.id,
        negated: turn.answer_negated,
    });
    let implication = turn
        .implication
        .as_ref()
        .map(|(proposition_id, answer)| Implication {
            proposition_id: *proposition_id,
            answer_id: answer.id,
        });
    turn.kind == r.kind
        && turn.before_story == r.place.is_before_story()
        && turn.chapter == r.place.chapter()
        && turn.scene == r.place.scene()
        && answer == r.answer
        && implication == r.implication
        && turn.seen.len() == r.seen.len()
        && turn.seen.iter().all(|answer| r.seen.contains(&answer.id))
        && turn.quote == r.quote
}

/// Kiểm rồi ghi trọn lượt. `previous` có khi sửa, trống khi tạo.
fn save<'a>(
    tx: &Transaction<'a>,
    wiki: &impl wiki::WikiProvider<Transaction<'a>>,
    timeline: &impl timeline::TimelineProvider<Transaction<'a>>,
    story: StoryId,
    (ctx, proposition, id): (ContextId, Uuid, Uuid),
    previous: Option<&Turn>,
    r: &TurnContent,
) -> Result<NarrativeOrder, AppError> {
    check_fields(r)?;
    let start = start_of(tx, ctx, proposition)?;
    let (place, order) = location(tx, timeline, story, start, ctx, previous, r)?;
    let people = people(tx, wiki, story, r)?;
    // Lượt giữ câu đã nói: chọn lại cùng đáp án không nhảy sang phiên bản mới.
    let answer_version = r
        .answer
        .map(
            |answer| match previous.and_then(|turn| turn.answer.as_ref()) {
                Some(old) if old.id == answer.answer_id => Ok(old.version),
                _ => current_version(tx, ctx, proposition, answer.answer_id, "answer"),
            },
        )
        .transpose()?;
    let implied_version = r
        .implication
        .map(|implied| {
            if implied.proposition_id == proposition {
                return Err(invalid("implication"));
            }
            active(
                tx,
                story,
                implied.proposition_id,
                "prop_proposition",
                "implication",
            )?;
            match previous.and_then(|turn| turn.implication.as_ref()) {
                Some((target, old))
                    if *target == implied.proposition_id && old.id == implied.answer_id =>
                {
                    Ok(old.version)
                }
                _ => current_version(
                    tx,
                    ctx,
                    implied.proposition_id,
                    implied.answer_id,
                    "implication",
                ),
            }
        })
        .transpose()?;
    let seen = r
        .seen
        .iter()
        .map(|&answer| {
            let old = previous.and_then(|turn| turn.seen.iter().find(|old| old.id == answer));
            let version = match old {
                Some(old) => old.version,
                None => current_version(tx, ctx, proposition, answer, "seen_answer_ids")?,
            };
            Ok((answer, version))
        })
        .collect::<Result<Vec<_>, AppError>>()?;
    let sort = match (r.sort, previous) {
        (Some(sort), _) => sort,
        (None, Some(old)) if old.stands_at(place) => old.sort,
        (None, Some(_)) => last_sort(tx, (ctx, proposition, id), place, &order)?,
        (None, None) => automatic_sort(tx, ctx, proposition, id)?,
    };
    tx.execute(
        "INSERT INTO prop_turns(turn_id, context_id, proposition_id, turn_kind, chapter_id, scene_id,
                 scene_kind, sort, leans_answer_id, leans_version, answer_negated,
                 implied_proposition_id, implied_answer_id, implied_answer_version, before_story,
                 quote)
             VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)
             ON CONFLICT(turn_id) DO UPDATE SET turn_kind=excluded.turn_kind,
                 chapter_id=excluded.chapter_id, scene_id=excluded.scene_id,
                 scene_kind=excluded.scene_kind, before_story=excluded.before_story,
                 sort=excluded.sort,
                 leans_answer_id=excluded.leans_answer_id, leans_version=excluded.leans_version,
                 answer_negated=excluded.answer_negated,
                 implied_proposition_id=excluded.implied_proposition_id,
                 implied_answer_id=excluded.implied_answer_id,
                 implied_answer_version=excluded.implied_answer_version, quote=excluded.quote",
        params![
            id.as_bytes(),
            ctx.to_bytes(),
            proposition.as_bytes(),
            r.kind.code(),
            place.chapter().map(|c| c.to_bytes()),
            place.scene().map(Uuid::into_bytes),
            place.scene().map(|_| "tl_scene"),
            sort,
            r.answer.map(|a| a.answer_id.into_bytes()),
            answer_version,
            r.answer.is_some_and(|a| a.negated),
            r.implication.map(|i| i.proposition_id.into_bytes()),
            r.implication.map(|i| i.answer_id.into_bytes()),
            implied_version,
            place.is_before_story(),
            r.quote,
        ],
    )?;
    tx.execute(
        "DELETE
             FROM prop_turn_people
             WHERE turn_id=?1",
        [id.as_bytes()],
    )?;
    insert_people(tx, id, &people.from, &people.to)?;
    tx.execute(
        "DELETE
             FROM prop_turn_seen_answers
             WHERE turn_id=?1",
        [id.as_bytes()],
    )?;
    insert_seen(tx, (ctx, proposition, id), seen)?;
    Ok(order)
}

/// Ghi các đáp án đã thấy, kèm phiên bản, của một lượt chưa có hàng nào.
pub(super) fn insert_seen(
    tx: &Transaction,
    (ctx, proposition, id): (ContextId, Uuid, Uuid),
    seen: impl IntoIterator<Item = (Uuid, i64)>,
) -> Result<(), AppError> {
    let mut stmt = tx.prepare_cached(
        "INSERT INTO prop_turn_seen_answers(context_id, proposition_id, turn_id, answer_id,
                 answer_version)
             VALUES(?1, ?2, ?3, ?4, ?5)",
    )?;
    for (answer, version) in seen {
        stmt.execute(params![
            ctx.to_bytes(),
            proposition.as_bytes(),
            id.as_bytes(),
            answer.as_bytes(),
            version
        ])?;
    }
    Ok(())
}

/// Ghi mọi người của một lượt chưa có hàng người nào.
pub(super) fn insert_people(
    tx: &Transaction,
    id: Uuid,
    from: &[TurnSubject],
    to: &[Recipient],
) -> Result<(), AppError> {
    let from = from.iter().map(|&subject| (subject, "from", None));
    let to = to.iter().map(|to| (to.subject, "to", to.reaction));
    for (subject, role, reaction) in from.chain(to) {
        let profile = match subject {
            TurnSubject::Profile(id) => Some(id.into_bytes()),
            TurnSubject::Reader => None,
        };
        tx.execute(
            "INSERT INTO prop_turn_people(turn_id, subject_id, subject_kind, is_reader, role_code,
                 reaction_code)
             VALUES(?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                id.as_bytes(),
                profile,
                profile.map(|_| "wiki_profile"),
                profile.is_none(),
                role,
                reaction.map(Reaction::code)
            ],
        )?;
    }
    Ok(())
}

/// Tạo lượt trong một giao dịch, `op` cũng là ID lượt.
/// Gửi lại cùng nội dung trả ID cũ, khác nội dung trả `conflict.state` kèm ID.
/// Gửi lại mà bỏ `sort` có thể trả `conflict.state` nếu lượt tạo trước đã bị đổi `sort`.
/// Một chỗ nhận nhiều lượt, mỗi lượt là một sự việc (A1.2 #66).
/// Trường thiếu, thừa hoặc sai trả `input.invalid` theo trường. Lượt ở «Nền» chỉ nhận khi mệnh
/// đề bắt đầu ở «Nền», không thì trả `input.invalid`, trường `location`. Gửi cảnh khi Timeline
/// tắt trả `module.off` (`tl.lin`). Tắt tính năng trả `module.off`, mệnh đề đã Lưu trữ trả
/// `conflict.state`, không có mệnh đề trả `notfound.object`.
pub fn create_turn(
    v: &Vault,
    wiki: &impl for<'a> wiki::WikiProvider<Transaction<'a>>,
    timeline: &impl for<'a> timeline::TimelineProvider<Transaction<'a>>,
    ctx: ContextId,
    proposition: Uuid,
    op: OpId,
    r: &TurnContent,
) -> Result<Uuid, AppError> {
    v.write(DbFile::Workspace, |tx| {
        create_turn_in(tx, wiki, timeline, ctx, proposition, op.0, r)
    })
}

/// Phần trong giao dịch của [`create_turn`].
pub(super) fn create_turn_in<'a>(
    tx: &Transaction<'a>,
    wiki: &impl wiki::WikiProvider<Transaction<'a>>,
    timeline: &impl timeline::TimelineProvider<Transaction<'a>>,
    ctx: ContextId,
    proposition: Uuid,
    id: Uuid,
    r: &TurnContent,
) -> Result<Uuid, AppError> {
    let story = writable(tx, ctx, proposition)?;
    if let Some(old) = stored_turn(tx, id)? {
        if old.context != ctx || old.proposition != proposition || !same_fields(&old.turn, r) {
            return Err(conflict(id));
        }
        // Bỏ `sort` là yêu cầu số tự gán, không khớp với lượt đã gửi rõ một số khác.
        let sort = match r.sort {
            Some(sort) => sort,
            None => automatic_sort(tx, ctx, proposition, id)?,
        };
        if sort != old.turn.sort {
            return Err(conflict(id));
        }
        // Người không hợp lệ không thể thuộc lượt đã ghi. Lỗi kho và lỗi cổng đọc giữ nguyên.
        let people = people(tx, wiki, story, r).map_err(|e| {
            if e.code == "input.invalid" {
                conflict(id)
            } else {
                e
            }
        })?;
        return if people.from == old.turn.from && people.to == old.turn.to {
            Ok(id)
        } else {
            Err(conflict(id))
        };
    }
    // Lượt không có dòng ở sổ đối tượng, nhưng ID thao tác của đối tượng khác là gửi nhầm.
    if known_object(tx, id)? {
        return Err(conflict(id));
    }
    save(tx, wiki, timeline, story, (ctx, proposition, id), None, r)?;
    Ok(id)
}

/// Ghi lại đủ bộ trường và kiểm như lúc tạo, giữ ID, cờ tác giả và tính lại tình trạng mất cảnh.
/// Chọn lại cùng đáp án thì giữ phiên bản đã nói.
/// `sort` trống thì giữ số cũ, đổi sang chỗ khác hay gắn lại thì đứng cuối chỗ mới.
/// Khi Timeline tắt, gửi lại đúng cảnh đang lưu cũng được, đổi Chương thì bỏ cảnh.
/// Bên gọi đổi Chương lúc Timeline tắt phải để trống `scene_id`, khi đó gửi lại cho cùng kết quả.
/// Vẫn gửi cảnh đã bỏ thì trả `module.off`.
/// Số mới chạm số của cảnh khác trong Chương thì đánh lại số quanh lượt này, trừ các việc ở chỗ cũ.
/// Lỗi như `create_turn`, thêm `notfound.object` khi lượt không thuộc mệnh đề.
#[allow(
    clippy::too_many_arguments,
    reason = "chữ ký P-M41 thêm giờ theo P-M70"
)]
pub fn update_turn(
    v: &Vault,
    wiki: &impl for<'a> wiki::WikiProvider<Transaction<'a>>,
    timeline: &impl for<'a> timeline::TimelineProvider<Transaction<'a>>,
    ctx: ContextId,
    proposition: Uuid,
    id: Uuid,
    r: &TurnContent,
    now: UtcMs,
) -> Result<(), AppError> {
    v.write(DbFile::Workspace, |tx| {
        let story = writable(tx, ctx, proposition)?;
        let old = owned_turn(tx, ctx, proposition, id)?;
        let order = save(
            tx,
            wiki,
            timeline,
            story,
            (ctx, proposition, id),
            Some(&old),
            r,
        )?;
        make_room(tx, &order, (ctx, proposition, id), &old)?;
        PropositionPlaces {
            timeline,
            hide: None,
        }
        .refresh_turn(tx, ctx, id, &order, now)
    })
}

/// Giữ số của lượt vừa dời nằm giữa số của cảnh trước và cảnh sau trong Chương, để tắt Timeline
/// thì nó vẫn đứng đúng cảnh. Chỉ làm khi chính lượt này chạm số của cảnh khác: các cảnh có thể đã
/// chen số nhau từ trước vì tác giả quay lại thêm việc vào cảnh cũ.
///
/// Số ở chỗ cũ không bao giờ đổi, để Hoàn tác bằng `sort` cũ đưa lượt về đúng vị trí: dời lên thì
/// lượt và các việc đứng trước nó lùi xuống, dời xuống hoặc từ Chương khác tới thì lượt và các
/// việc đứng sau nó tăng lên. Thứ tự trong từng cảnh giữ nguyên. Lượt không đổi chỗ, hoặc
/// Timeline tắt, thì không làm gì: đặt rõ `sort` tại chỗ được lưu đúng số đó.
fn make_room(
    tx: &Transaction,
    order: &NarrativeOrder,
    (ctx, proposition, id): (ContextId, Uuid, Uuid),
    old: &Turn,
) -> Result<(), AppError> {
    if order.scenes.is_none() {
        return Ok(());
    }
    let mut stmt = tx.prepare_cached(
        "SELECT before_story, chapter_id, scene_id, sort, turn_id
             FROM prop_turns
             WHERE context_id=?1
             AND proposition_id=?2",
    )?;
    let mut rows = stmt.query(params![ctx.to_bytes(), proposition.as_bytes()])?;
    let mut turns = Vec::new();
    while let Some(r) = rows.next()? {
        if let Some(at) = order.position_of(NarrativePlace::read(r, 0)?) {
            turns.push((at, r.get::<_, i64>(3)?, uuid(r, 4)?));
        }
    }
    let Some(&(here, sort, _)) = turns.iter().find(|t| t.2 == id) else {
        return Ok(());
    };
    let was = old.place().and_then(|place| order.position_of(place));
    if was == Some(here) {
        return Ok(());
    }
    turns.retain(|t| t.0.0 == here.0);
    turns.sort_unstable();
    let earlier = turns.iter().filter(|t| t.0 < here).map(|t| t.1).max();
    let later = turns.iter().filter(|t| t.0 > here).map(|t| t.1).min();
    if earlier.is_none_or(|earlier| earlier < sort) && later.is_none_or(|later| sort < later) {
        return Ok(());
    }
    let Some(k) = turns.iter().position(|t| t.2 == id) else {
        return Ok(());
    };
    let mut sorts: Vec<_> = turns.iter().map(|t| t.1).collect();
    // Trong cùng một cảnh, số bằng nhau xếp theo ID nên chỉ phải tách khi hàng kề vừa đổi số.
    let apart =
        |a: usize, b: usize, sorts: &[i64]| turns[a].0 != turns[b].0 || sorts[a] != turns[a].1;
    if was.is_some_and(|was| was.0 == here.0 && was > here) {
        sorts[k] = later.map_or(sort, |later| sort.min(later - 1));
        for i in (0..k).rev() {
            if apart(i + 1, i, &sorts) {
                sorts[i] = sorts[i].min(sorts[i + 1] - 1);
            }
        }
    } else {
        sorts[k] = earlier.map_or(sort, |earlier| sort.max(earlier + 1));
        for i in k + 1..turns.len() {
            if apart(i - 1, i, &sorts) {
                sorts[i] = sorts[i].max(sorts[i - 1] + 1);
            }
        }
    }
    let mut update = tx.prepare_cached("UPDATE prop_turns SET sort=?2 WHERE turn_id=?1")?;
    for ((_, sort, id), new) in turns.iter().zip(sorts) {
        if !is_safe(new) {
            return Err(invalid("sort"));
        }
        if new != *sort {
            update.execute(params![id.as_bytes(), new])?;
        }
    }
    Ok(())
}

/// Đặt lại thứ tự các việc cùng chỗ. `place` là chỗ đang lưu, không phụ thuộc Timeline bật hay
/// tắt. `ids` là mọi việc ở chỗ đó, gồm việc đang ẩn, theo thứ tự mới. Gửi lại cho cùng kết quả.
/// Các việc nhận lại đúng những số mà chỗ đó đang giữ, chỉ số trùng mới tăng lên: Timeline tắt
/// thì cả Chương đọc theo `sort`, đánh lại từ 1 sẽ chen lên trước việc của cảnh khác.
/// Trùng ID trả `input.invalid` (`ids`). Thiếu hay thừa so với kho trả `conflict.state` kèm ID
/// mệnh đề. Lỗi tính năng và mệnh đề như `create_turn`.
pub fn reorder_turns(
    v: &Vault,
    ctx: ContextId,
    proposition: Uuid,
    place: NarrativePlace,
    ids: &[Uuid],
) -> Result<(), AppError> {
    v.write(DbFile::Workspace, |tx| {
        writable(tx, ctx, proposition)?;
        let sent: HashSet<_> = ids.iter().copied().collect();
        if sent.len() != ids.len() {
            return Err(invalid("ids"));
        }
        let stored = tx
            .prepare_cached(&format!(
                "SELECT turn_id, sort FROM prop_turns WHERE {AT_PLACE}"
            ))?
            .query_map(
                params![
                    ctx.to_bytes(),
                    proposition.as_bytes(),
                    place.chapter().map(|c| c.to_bytes()),
                    place.scene().map(Uuid::into_bytes),
                ],
                |r| Ok((uuid(r, 0)?, r.get::<_, i64>(1)?)),
            )?
            .collect::<Result<HashMap<_, _>, _>>()?;
        if stored.len() != sent.len() || !sent.iter().all(|id| stored.contains_key(id)) {
            return Err(conflict(proposition));
        }
        let mut held: Vec<_> = stored.into_values().collect();
        held.sort_unstable();
        let mut last = None;
        let mut update = tx.prepare_cached("UPDATE prop_turns SET sort=?2 WHERE turn_id=?1")?;
        for (id, sort) in ids.iter().zip(held) {
            let sort = last.map_or(sort, |last: i64| sort.max(last + 1));
            if !is_safe(sort) {
                return Err(invalid("sort"));
            }
            update.execute(params![id.as_bytes(), sort])?;
            last = Some(sort);
        }
        Ok(())
    })
}

/// Tắt hoặc bật lượt, chỉ đổi `hidden`. Không kiểm lại cảnh nên lượt ở cảnh đã cắt vẫn tắt được.
/// Lỗi tính năng và mệnh đề như `create_turn`, thiếu lượt trả `notfound.object`.
pub fn set_turn_hidden(
    v: &Vault,
    ctx: ContextId,
    proposition: Uuid,
    id: Uuid,
    hidden: bool,
    now: UtcMs,
) -> Result<(), AppError> {
    v.write(DbFile::Workspace, |tx| {
        let story = writable(tx, ctx, proposition)?;
        let mut turn = owned_turn(tx, ctx, proposition, id)?;
        tx.execute(
            "UPDATE prop_turns
             SET hidden=?2
             WHERE turn_id=?1",
            params![id.as_bytes(), hidden],
        )?;
        turn.hidden = hidden;
        places::sync_visibility(tx, ctx, story, proposition, &turn, now)
    })
}

/// Thêm đáp án lấy tên hiện hành của hồ sơ và giữ liên kết tới hồ sơ đó (A8 §4–5).
/// Gửi lại cùng hồ sơ trả ID cũ kể cả khi hồ sơ đã đổi tên, khác hồ sơ trả `conflict.state`.
/// Hồ sơ sai phạm vi trả `input.invalid` (`answer_profile_id`).
/// Tắt tính năng trả `module.off`, thiếu mệnh đề hoạt động trả `notfound.object`.
pub fn add_profile_answer(
    v: &Vault,
    wiki: &impl for<'a> wiki::WikiProvider<Transaction<'a>>,
    ctx: ContextId,
    id: Uuid,
    op: OpId,
    profile_id: Uuid,
    now: UtcMs,
) -> Result<Uuid, AppError> {
    change(v, ctx, id, |tx, story| {
        let card = profile(tx, wiki, story, profile_id, "answer_profile_id")?;
        let stored = tx
            .query_row(
                "SELECT answer_profile_id
             FROM prop_answers
             WHERE context_id=?1
             AND proposition_id=?2
             AND answer_id=?3",
                params![ctx.to_bytes(), id.as_bytes(), op.0.as_bytes()],
                |r| r.get::<_, Option<[u8; 16]>>(0),
            )
            .optional()?;
        if let Some(source) = stored {
            return if source == Some(card.id.into_bytes()) {
                Ok(op.0)
            } else {
                Err(conflict(id))
            };
        }
        let answer = Answer {
            id: op.0,
            text: card.title,
            version: 1,
            is_final: false,
            profile: Some(card.id),
        };
        insert_first_version(tx, ctx, id, &answer, now)?;
        Ok(op.0)
    })
}
