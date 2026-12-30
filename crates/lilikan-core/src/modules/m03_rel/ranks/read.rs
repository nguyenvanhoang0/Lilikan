//! M3 · Chiếu lịch sử lên thứ tự kể hiện tại, không lưu vị trí dẫn xuất.
use super::*;

/// Một lần giữ. Mốc không xếp được vẫn nằm trong lịch sử.
#[derive(Debug)]
pub struct Holding {
    pub holding_id: Uuid,
    pub system_id: Uuid,
    pub holder_id: Uuid,
    pub rank_id: Option<String>,
    pub from: Bound,
    pub position: Option<u64>,
}
/// Lần rời hệ có holding_id nhưng không có rank_id.
#[derive(Default, Debug)]
pub struct RankAt {
    pub holding_id: Option<Uuid>,
    pub rank_id: Option<String>,
    pub uncertain: bool,
}
/// Danh sách hồ sơ theo tên bỏ dấu.
pub struct RankGroup {
    pub rank_id: String,
    pub holders: Vec<Uuid>,
}
/// Tất cả các bậc, kể cả bậc chưa có ai.
pub struct RanksAt {
    pub groups: Vec<RankGroup>,
    pub uncertain: bool,
}

pub(in super::super) fn bound(r: &Row, i: usize) -> rusqlite::Result<Bound> {
    Ok(match r.get::<_, String>(i)?.as_str() {
        "chapter" => Bound::Chapter(id(r, i + 1)?),
        "scene" => Bound::Scene(id(r, i + 2)?),
        "world" => Bound::World(r.get(i + 3)?),
        _ => Bound::Unknown,
    })
}
#[derive(Default)]
pub(in super::super) struct Positions {
    /// Đơn vị đầu và cuối của Chương.
    chapters: HashMap<Uuid, (u64, u64)>,
    scenes: HashMap<Uuid, u64>,
    off: bool,
}
impl Positions {
    /// Đơn vị đầu và cuối, tính cả hai. Biên không xếp được trả None.
    pub(in super::super) fn units(&self, b: &Bound) -> Option<(u64, u64)> {
        match b {
            Bound::Chapter(c) => self.chapters.get(c).copied(),
            b => self.index(b).map(|i| (i, i)),
        }
    }
    pub(in super::super) fn index(&self, b: &Bound) -> Option<u64> {
        match b {
            Bound::Chapter(c) => self.chapters.get(c).map(|(first, _)| *first),
            Bound::Scene(s) => self.scenes.get(s).copied(),
            _ => None,
        }
    }
    pub(in super::super) fn at(&self, b: Bound) -> Result<u64, AppError> {
        match b {
            Bound::Scene(_) if self.off => Err(AppError::new("module.off").with_detail("tl.lin")),
            Bound::Unknown => Err(invalid("unit")),
            Bound::Chapter(_) | Bound::Scene(_) => self.index(&b).ok_or_else(missing),
            _ => Err(invalid_fields([("unit", "mode_not_supported")])),
        }
    }
}
// Unknown có hiệu lực trước đơn vị 1. Mốc mất vị trí xếp cuối và không có hiệu lực.
// Chỉ phân biệt cảnh và Chương khi cùng có vị trí kể.
pub(in super::super) fn moment_order(from: &Bound, position: Option<u64>) -> (u8, u64, bool) {
    match (from, position) {
        (Bound::Unknown, _) => (0, 0, false),
        (bound, Some(pos)) => (1, pos, matches!(bound, Bound::Scene(_))),
        (_, None) => (2, 0, false),
    }
}
/// Hàng đã có hiệu lực ở `limit` chưa. Mốc đã biết mà mất vị trí thì trả None.
pub(in super::super) fn in_effect(from: &Bound, position: Option<u64>, limit: u64) -> Option<bool> {
    match position {
        None if !matches!(from, Bound::Unknown) => None,
        position => Some(position.is_none_or(|p| p <= limit)),
    }
}
fn apply(value: &mut RankAt, row: Holding, limit: u64) {
    match in_effect(&row.from, row.position, limit) {
        None => value.uncertain = true,
        Some(false) => {}
        Some(true) => {
            value.holding_id = Some(row.holding_id);
            value.rank_id = row.rank_id;
        }
    }
}
impl Ranks<'_, '_> {
    pub(in super::super) fn positions(
        &self,
        context: Uuid,
        scope: Uuid,
    ) -> Result<Positions, AppError> {
        let mut p = Positions::default();
        if self.enabled(scope, false)? {
            let q = NarrativeUnitsRequest {
                context_id: ContextId(context),
                from_chapter_id: None,
                to_chapter_id: None,
            };
            match self.timeline.narrative_units(self.tx, q) {
                Ok(units) => {
                    for u in units {
                        if let Some(c) = u.chapter_id {
                            let i = u.index.get();
                            p.chapters.entry(c.0).or_insert((i, i)).1 = i;
                            if let Some(s) = u.scene_id {
                                p.scenes.insert(s, i);
                            }
                        }
                    }
                    return Ok(p);
                }
                Err(e) if e.code == "contract.provider_off" => {}
                Err(e) => return Err(e),
            }
        }
        p.off = true;
        let mut stmt = self.tx.prepare(
            "SELECT p.chapter_id FROM chapter_placements p
JOIN chapters c ON c.chapter_id=p.chapter_id JOIN objects o ON o.object_id=p.chapter_id
LEFT JOIN volumes v ON v.volume_id=p.volume_id LEFT JOIN objects vo ON vo.object_id=p.volume_id
WHERE p.context_id=? AND c.detached=0 AND o.lifecycle='active' AND o.presence='present'
AND (p.volume_id IS NULL OR (v.detached=0 AND vo.lifecycle='active' AND vo.presence='present'))
ORDER BY p.sort_key,p.chapter_id",
        )?;
        for (i, c) in stmt
            .query_map([context.as_bytes()], |r| id(r, 0))?
            .enumerate()
        {
            let i = i as u64 + 1;
            p.chapters.insert(c?, (i, i));
        }
        Ok(p)
    }
    fn history(
        &self,
        context: Uuid,
        p: &Positions,
        system: Option<Uuid>,
        holder: Option<Uuid>,
    ) -> Result<Vec<Holding>, AppError> {
        let sql = "SELECT
            holding_id,system_id,holder_id,rank_id,from_mode,from_chapter_id,from_scene_id,from_world_min
            FROM rel_rank_holdings WHERE context_id=?1 AND (?2 IS NULL OR system_id=?2) AND (?3 IS
            NULL OR holder_id=?3)";
        let mut stmt = self.tx.prepare(sql)?;
        let mut rows = stmt
            .query_map(
                params![
                    context.as_bytes(),
                    system.map(|s| *s.as_bytes()),
                    holder.map(|h| *h.as_bytes())
                ],
                |r| {
                    let from = bound(r, 4)?;
                    Ok(Holding {
                        holding_id: id(r, 0)?,
                        system_id: id(r, 1)?,
                        holder_id: id(r, 2)?,
                        rank_id: r.get(3)?,
                        position: p.index(&from),
                        from,
                    })
                },
            )?
            .collect::<Result<Vec<_>, _>>()?;
        rows.sort_by_key(|h: &Holding| (moment_order(&h.from, h.position), h.holding_id));
        Ok(rows)
    }
    /// Đọc mọi hệ theo thứ tự kể. Nhánh thiếu trả notfound.object.
    pub fn rank_history(&self, context: Uuid, holder: Uuid) -> Result<Vec<Holding>, AppError> {
        let p = self.positions(context, self.scope(context)?)?;
        let current = self.wiki.resolve(self.tx, ResolveRequest { id: holder })?;
        self.history(context, &p, None, Some(current))
    }
    fn query(
        &self,
        context: Uuid,
        s: Uuid,
        unit: Bound,
        holder: Option<Uuid>,
    ) -> Result<(u64, Vec<Holding>), AppError> {
        let scope = self.scope(context)?;
        if self.system(s, false)?.0 != scope {
            return Err(missing());
        }
        let p = self.positions(context, scope)?;
        let limit = p.at(unit)?;
        Ok((limit, self.history(context, &p, Some(s), holder)?))
    }
    /// Tra tới hết mốc, ưu tiên cảnh ở cùng vị trí. Cảnh khi Timeline tắt trả module.off.
    pub fn rank_at(
        &self,
        context: Uuid,
        s: Uuid,
        holder: Uuid,
        unit: Bound,
    ) -> Result<RankAt, AppError> {
        let holder = self.wiki.resolve(self.tx, ResolveRequest { id: holder })?;
        let (limit, history) = self.query(context, s, unit, Some(holder))?;
        let mut value = RankAt::default();
        for row in history {
            apply(&mut value, row, limit)
        }
        Ok(value)
    }
    /// Tra cả hệ, bỏ hồ sơ lưu trữ hoặc đã gộp. Mốc không có vị trí trả notfound.object.
    pub fn ranks_at(&self, context: Uuid, s: Uuid, unit: Bound) -> Result<RanksAt, AppError> {
        let (limit, history) = self.query(context, s, unit, None)?;
        let mut values = HashMap::new();
        for row in history {
            apply(values.entry(row.holder_id).or_default(), row, limit)
        }
        let mut groups: Vec<_> = self
            .levels(s)?
            .into_iter()
            .map(|r| RankGroup {
                rank_id: r.rank_id,
                holders: vec![],
            })
            .collect();
        let mut uncertain = false;
        let mut names = HashMap::new();
        let ids: Vec<_> = values.keys().copied().collect();
        // Cận lô của wiki.v1.profile_get.
        for batch in ids.chunks(500) {
            let cards = self.wiki.profile_get(
                self.tx,
                ProfileGetRequest {
                    ids: batch.to_vec(),
                },
            )?;
            for card in cards.profiles {
                if card.lifecycle != Lifecycle::Active || card.redirected_from.is_some() {
                    continue;
                }
                let Some(value) = values.remove(&card.id) else {
                    continue;
                };
                uncertain |= value.uncertain;
                if let Some(rank) = value.rank_id
                    && let Some(group) = groups.iter_mut().find(|g| g.rank_id == rank)
                {
                    names.insert(card.id, fold_accents(&card.title));
                    group.holders.push(card.id);
                }
            }
        }
        for g in &mut groups {
            g.holders
                .sort_by(|a, b| names[a].cmp(&names[b]).then(a.cmp(b)))
        }
        Ok(RanksAt { groups, uncertain })
    }
}
