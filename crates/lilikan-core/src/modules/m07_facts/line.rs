//! Chỗ trong mạch kể của biên mà Chương hay cảnh đang ở Lưu trữ (phiếu P-G71).
use super::*;

/// Chỗ của mục ở Lưu trữ không còn đơn vị nào đứng sau. Mọi mốc tra đều nằm trước nó.
const PAST_END: u64 = i64::MAX as u64;

/// Chỗ của một biên. Mục ở Lưu trữ đứng ngay trước đơn vị kế tiếp còn lại; nhiều mục cùng chỗ thì
/// theo thứ tự cũ của chúng.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Spot {
    index: u64,
    place: usize,
}

impl Spot {
    pub(super) fn live(index: u64) -> Self {
        Self {
            index,
            place: usize::MAX,
        }
    }
}

/// Chương, cảnh ở Lưu trữ còn giữ chỗ.
#[derive(Default)]
pub(super) struct Kept {
    chapters: HashMap<ChapterId, Spot>,
    scenes: HashMap<Uuid, Spot>,
}

impl Kept {
    pub(super) fn spot(&self, bound: Bound) -> Option<Spot> {
        match bound {
            Bound::Chapter(id) => self.chapters.get(&id),
            Bound::Scene(id) => self.scenes.get(&id),
            _ => None,
        }
        .copied()
    }
    pub(super) fn index(&self, bound: Bound) -> Option<u64> {
        self.spot(bound).map(|spot| spot.index)
    }
}

/// Tách dãy kèm Lưu trữ thành đơn vị kể đang dùng và chỗ của mục ở Lưu trữ.
/// Cảnh chưa có bản văn chưa xếp được nên không phải chỗ để dời tới.
pub(super) fn split(places: Vec<UnitPlace>) -> (Vec<NarrativeUnit>, Kept) {
    let live: HashSet<_> = places
        .iter()
        .filter(|place| !place.archived)
        .filter_map(|place| place.unit.chapter_id)
        .collect();
    let mut kept = Kept::default();
    let mut next = PAST_END;
    for (place, item) in places.iter().enumerate().rev() {
        let Some(chapter) = item.unit.chapter_id else {
            continue;
        };
        if !item.archived {
            next = item.unit.index.get();
            continue;
        }
        let spot = Spot { index: next, place };
        if let Some(scene) = item.unit.scene_id {
            kept.scenes.insert(scene, spot);
        }
        // Đi từ cuối về nên chỗ giữ lại là đơn vị đầu của Chương.
        if !live.contains(&chapter) {
            kept.chapters.insert(chapter, spot);
        }
    }
    let units = places.into_iter().filter(|place| !place.archived);
    (units.map(|place| place.unit).collect(), kept)
}
