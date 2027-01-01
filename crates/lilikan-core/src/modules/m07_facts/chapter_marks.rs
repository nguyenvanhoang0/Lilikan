//! Đếm và chuyển mọi mốc đang trỏ một Chương, gồm cả mốc trỏ cảnh của nó (phiếu P-G71).
use super::neighbours::{context_view, load_group, refresh_groups, remember, remove, replayed};
use super::storage::{Chain, Removal, Series};
use super::*;
use crate::common::breakpoint::breakpoint;
use serde_json::json;
use std::collections::BTreeMap;

/// Số bản ghi đang trỏ các Chương được hỏi, gồm cả mốc trỏ cảnh của chúng.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChapterFacts {
    /// Chuyển được sang Chương khác.
    pub movable: usize,
    /// «Chỉ trong Chương này»: ở lại.
    pub only_here: usize,
}

/// Bản ghi đang dùng của nhánh có biên trỏ các Chương hay cảnh của chúng.
struct Pointing {
    scenes: HashSet<Uuid>,
    groups: shift::Groups,
}

impl Pointing {
    /// Hồ sơ đã gộp vào hồ sơ khác để lại bản ghi trùng không còn hiện ở đâu, nên không tính.
    fn read<'db>(
        tx: &Transaction<'db>,
        wiki: &dyn WikiProvider<Transaction<'db>>,
        context_id: ContextId,
        chapters: &[ChapterId],
        scenes: Vec<Uuid>,
    ) -> Result<Self, AppError> {
        let mut groups = shift::Groups::new();
        let ids: Vec<_> = chapters.iter().map(|c| c.to_bytes()).collect();
        shift::collect(tx, context_id, "chapter", &ids, &mut groups)?;
        let ids: Vec<_> = scenes.iter().map(|s| *s.as_bytes()).collect();
        shift::collect(tx, context_id, "scene", &ids, &mut groups)?;
        let mut current = HashMap::new();
        for (profile, _) in groups.keys() {
            if !current.contains_key(profile) {
                let id = wiki.resolve(tx, ResolveRequest { id: *profile })?;
                current.insert(*profile, id == *profile);
            }
        }
        groups.retain(|(profile, _), _| current[profile]);
        Ok(Self {
            scenes: scenes.into_iter().collect(),
            groups,
        })
    }
}

/// Đếm bản ghi đang trỏ các Chương. Một bản ghi trỏ hai Chương cùng hỏi chỉ tính một lần.
/// Timeline tắt thì chỉ đếm được mốc trỏ Chương. `wiki.time` tắt trả module.off.
pub fn count_chapter_facts<'db>(
    tx: &Transaction<'db>,
    timeline: &dyn TimelineProvider<Transaction<'db>>,
    wiki: &dyn WikiProvider<Transaction<'db>>,
    context_id: ContextId,
    chapters: &[ChapterId],
) -> Result<ChapterFacts, AppError> {
    readable_story(tx, context_id, None)?;
    let scenes = match timeline.scenes_of_chapters(tx, context_id, chapters) {
        Ok(scenes) => scenes,
        Err(e) if e.code == "contract.provider_off" => vec![],
        Err(e) => return Err(e),
    };
    let pointing = Pointing::read(tx, wiki, context_id, chapters, scenes)?;
    let mut count = ChapterFacts::default();
    for (key, ids) in &pointing.groups {
        let mut facts = load_group(tx, context_id, key)?;
        facts.retain(|fact| ids.contains(&fact.id));
        for fact in facts {
            if fact.only_here() {
                count.only_here += 1;
            } else {
                count.movable += 1;
            }
        }
    }
    Ok(count)
}

/// Chuyển mọi mốc đang trỏ `from`, gồm cả mốc trỏ cảnh của nó, sang đầu Chương `to`. `from` có thể đã ở
/// Lưu trữ, `to` phải đang trong mạch kể. Bản ghi «chỉ trong Chương này» ở lại.
/// Bản ghi chuyển xong không còn phủ đâu thì được đánh dấu gỡ với biên cũ.
/// Sai Chương trả notfound.object; gửi lại như [`Facts::update_fact_with_neighbours`].
#[allow(
    clippy::too_many_arguments,
    reason = "giao dịch, hai cổng đọc và nội dung lượt chuyển"
)]
pub fn move_chapter_facts<'db>(
    tx: &Transaction<'db>,
    timeline: &dyn TimelineProvider<Transaction<'db>>,
    wiki: &dyn WikiProvider<Transaction<'db>>,
    op_id: OpId,
    context_id: ContextId,
    from: ChapterId,
    to: ChapterId,
    now: UtcMs,
) -> Result<FactsChange, AppError> {
    let mut v = context_view(tx, timeline, context_id)?;
    let request = json!({
        "kind": "move",
        "context_id": context_id,
        "from_chapter_id": from,
        "to_chapter_id": to,
    });
    if let Some(change) = replayed(tx, op_id, &request)? {
        return Ok(change);
    }
    if from == to {
        return Err(invalid("to_chapter_id", "invalid"));
    }
    let target = Bound::Chapter(to);
    v.required(target, "to_chapter_id")?;
    v.spot(Bound::Chapter(from)).ok_or_else(missing)?;
    let scenes = timeline
        .scenes_of_chapters(tx, context_id, &[from])
        .map_err(timeline_off)?;
    let pointing = Pointing::read(tx, wiki, context_id, &[from], scenes)?;
    let moved = |b| match b {
        Bound::Chapter(id) if id == from => target,
        Bound::Scene(id) if pointing.scenes.contains(&id) => target,
        other => other,
    };
    let mut change = FactsChange {
        context_id,
        groups: vec![],
    };
    // Xếp theo hồ sơ rồi trường để kết quả không phụ thuộc thứ tự băm.
    let groups: BTreeMap<_, _> = pointing.groups.iter().collect();
    for (key, ids) in groups {
        let (profile, attribute_code) = key;
        v.profile = *profile;
        let chain = Chain {
            tx,
            context_id,
            view: &v,
            series: Series::Fact {
                profile: *profile,
                attribute_code,
            },
        };
        let mut rows = vec![];
        for fact in load_group(tx, context_id, key)? {
            if !ids.contains(&fact.id) || fact.only_here() {
                continue;
            }
            let (start, end) = (moved(fact.start), moved(fact.end));
            let empty = |start, end| v.spot(start).zip(v.spot(end)).is_some_and(|(s, e)| s >= e);
            // Hai biên cùng về Chương mới không được thành «trọn Chương» đó. Khoảng đảo từ trước thì
            // giữ nguyên để việc của nó ở Cần xử lý còn.
            if only_here(start, end) || (empty(start, end) && !empty(fact.start, fact.end)) {
                rows.push(remove(&chain, &fact, Removal::Move, now)?);
            } else {
                rows.push(GroupRow {
                    row: chain.rewrite(&fact, None, start, end)?,
                    removed: false,
                });
            }
            breakpoint!("m7.neighbours.write");
        }
        if !rows.is_empty() {
            change.groups.push(FactGroup {
                profile_id: *profile,
                attribute_code: attribute_code.clone(),
                rows,
            });
        }
    }
    refresh_groups(tx, timeline, wiki, &mut v, &change, now)?;
    remember(tx, op_id, &request, &change, now)?;
    Ok(change)
}
