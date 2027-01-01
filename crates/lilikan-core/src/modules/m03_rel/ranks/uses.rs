//! M3 · Người đang giữ chân một bậc hay một kỹ năng, để báo vì sao không bỏ được.
use super::{
    read::{Positions, moment_order},
    *,
};
use std::collections::hash_map::Entry;

/// Mốc sớm nhất của một người ở một ngữ cảnh, kể cả hồ sơ ở Lưu trữ.
#[derive(Debug, Clone, PartialEq)]
pub struct ProfileUse {
    pub context_id: Uuid,
    pub profile_id: Uuid,
    pub from: Bound,
    /// Chương của mốc; cảnh không xếp được thì trống.
    pub chapter_id: Option<Uuid>,
    /// «Chỉ trong Chương này».
    pub only_here: bool,
    /// Người này chỉ có hàng ghi mất hoặc chưa biết. Với bậc thì luôn sai.
    pub lost: bool,
}
/// Bậc không bỏ được và những người từng giữ nó.
#[derive(Debug, PartialEq)]
pub struct HeldRank {
    pub rank_id: String,
    pub name: String,
    pub uses: Vec<ProfileUse>,
}

impl Ranks<'_, '_> {
    /// Mỗi người ở mỗi ngữ cảnh một hàng, ưu tiên hàng đang có rồi tới mốc sớm nhất.
    /// Mạch kể đọc một lần cho mỗi ngữ cảnh.
    pub(in super::super) fn first_uses(
        &self,
        scope: Uuid,
        rows: Vec<ProfileUse>,
    ) -> Result<Vec<ProfileUse>, AppError> {
        let mut lines: HashMap<Uuid, Positions> = HashMap::new();
        let mut placed = vec![];
        for mut row in rows {
            let line = match lines.entry(row.context_id) {
                Entry::Occupied(line) => line.into_mut(),
                Entry::Vacant(line) => line.insert(self.positions(row.context_id, scope)?),
            };
            row.chapter_id = line.chapter_of(&row.from);
            placed.push((moment_order(&row.from, line.index(&row.from)), row));
        }
        placed.sort_by_key(|(moment, row)| {
            let person = (row.context_id, row.profile_id);
            (person, row.lost, *moment, row.only_here)
        });
        placed.dedup_by_key(|(_, row)| (row.context_id, row.profile_id));
        placed.sort_by_key(|(moment, row)| (row.context_id, *moment, row.profile_id));
        Ok(placed.into_iter().map(|(_, row)| row).collect())
    }
    /// Các bậc mà danh sách `next` bỏ đi nhưng còn người từng giữ, ở mọi ngữ cảnh.
    pub fn held_ranks(&self, s: Uuid, next: &[RankInput]) -> Result<Vec<HeldRank>, AppError> {
        let (scope, _) = self.system(s, false)?;
        let keep: HashSet<_> = next.iter().map(|r| r.rank_id.as_str()).collect();
        let mut stmt = self.tx.prepare(
            "SELECT context_id,holder_id,from_mode,from_chapter_id,from_scene_id,from_world_min,
             only_here FROM rel_rank_holdings WHERE system_id=? AND rank_id=?",
        )?;
        let mut held = vec![];
        for rank in self.levels(s)? {
            if keep.contains(rank.rank_id.as_str()) {
                continue;
            }
            let rows = stmt
                .query_map(params![s.as_bytes(), rank.rank_id], |r| {
                    Ok(ProfileUse {
                        context_id: id(r, 0)?,
                        profile_id: id(r, 1)?,
                        from: read::bound(r, 2)?,
                        chapter_id: None,
                        only_here: r.get(6)?,
                        lost: false,
                    })
                })?
                .collect::<Result<Vec<_>, _>>()?;
            if !rows.is_empty() {
                held.push(HeldRank {
                    rank_id: rank.rank_id,
                    name: rank.name,
                    uses: self.first_uses(scope, rows)?,
                });
            }
        }
        Ok(held)
    }
}
