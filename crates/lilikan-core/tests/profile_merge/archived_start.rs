//! Nghiệm thu P-G79 ca 10: gộp hai hồ sơ khi mốc đầu của một bên ở Chương đã cất. Timeline thật, vì chỉ
//! nó biết chỗ của Chương trong Lưu trữ.
use super::*;
use facts::{FactsMerge, FactsShift};

const WELL: &str = r#""khỏe""#;
const ARM: &str = r#""gãy tay""#;
const MERGE: &[&dyn ProfileMergeHook] = &[
    &RelationMerge(&WikiReadProvider),
    &FactsMerge(&TimelineReadProvider, &WikiReadProvider),
];

impl Case {
    fn real<T>(&self, p: usize, run: impl FnOnce(Facts) -> T) -> T {
        self.v
            .write(DbFile::Workspace, |tx| {
                Ok(run(Facts {
                    tx,
                    timeline: &TimelineReadProvider,
                    wiki: &WikiReadProvider,
                    context_id: self.c,
                    profile_id: self.p[p],
                    attribute_code: "job",
                }))
            })
            .unwrap()
    }
    fn record(&self, p: usize, n: usize, value: &str) -> Uuid {
        let start = facts::Bound::Chapter(self.ch[n]);
        self.real(p, |x| x.record_from(OpId::new(), value, start, 4))
            .unwrap()
            .fact_id
    }
    /// Giá trị ở Chương 1, 2, 4, 5: mọi Chương quanh Chương 3.
    fn around(&self, p: usize) -> [Status; 4] {
        [1, 2, 4, 5].map(|n| {
            let unit = facts::Bound::Chapter(self.ch[n]);
            self.real(p, |x| x.state_at(unit, Phase::During))
                .unwrap()
                .status
        })
    }
    fn conflicts(&self, p: usize) -> usize {
        self.v
            .write(DbFile::Workspace, |tx| {
                let (timeline, wiki) = (&TimelineReadProvider, &WikiReadProvider);
                facts::history(tx, timeline, wiki, self.c, self.p[p], None, false)
            })
            .unwrap()
            .iter()
            .filter(|item| item.conflicting)
            .count()
    }
    fn shelve(&self, n: usize, on: bool) {
        let req = LifecycleReq {
            op_id: OpId::new(),
            story_id: self.s,
            context_id: None,
            id: self.ch[n],
        };
        let hook = FactsShift(&TimelineReadProvider, &WikiReadProvider);
        if on {
            archive_chapter(&self.v, req, 6, &[&hook])
        } else {
            restore_chapter(&self.v, req, false, 7, &[&hook])
        }
        .unwrap()
    }
}

#[test]
fn a_start_in_an_archived_chapter_still_ends_the_other_side() {
    for (well, arm) in [(1, 0), (0, 1)] {
        let f = Case::new();
        let long = f.record(well, 1, WELL);
        f.record(arm, 3, ARM);
        f.shelve(3, true);
        let merge = merge_profiles_with_hooks(&f.v, OpId::new(), f.p[0], f.p[1], 5, MERGE)
            .unwrap()
            .merge_id;
        let expected = [WELL, WELL, ARM, ARM].map(|v| Status::Value(json!(v.trim_matches('"'))));
        assert_eq!(f.around(1), expected);
        assert_eq!(f.conflicts(1), 0);
        f.row(long, 1, Some(3));
        f.shelve(3, false);
        assert_eq!(f.around(1), expected);
        assert_eq!(f.conflicts(1), 0);
        undo_merge_with_hooks(&f.v, merge, 8, MERGE).unwrap();
        f.row(long, well, None);
    }
}

// Ca kề của ca 10: cùng một điều, một bên từ Chương đã cất, một bên từ Chương kế. Hai mốc khác nhau nên
// không phải bản trùng, khôi phục Chương thì không mất phần ở Chương đó.
#[test]
fn the_next_chapter_is_not_the_archived_one() {
    let f = Case::new();
    let early = f.record(0, 3, ARM);
    let late = f.record(1, 4, ARM);
    f.shelve(3, true);
    merge_profiles_with_hooks(&f.v, OpId::new(), f.p[0], f.p[1], 5, MERGE).unwrap();
    f.row(early, 1, Some(4));
    f.row(late, 1, None);
    f.shelve(3, false);
    let unit = facts::Bound::Chapter(f.ch[3]);
    let state = f.real(1, |x| x.state_at(unit, Phase::During)).unwrap();
    assert_eq!(state.status, Status::Value(json!("gãy tay")));
    assert_eq!(f.conflicts(1), 0);
}
