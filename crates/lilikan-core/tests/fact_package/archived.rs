//! Nghiệm thu P-G71: Chương, cảnh, Quyển ở Lưu trữ trên Timeline, Wiki và codec thật.
use super::fixture::*;
use lilikan_core::{
    common::id::*,
    foundation::{n1_vault::archive::archive, n2_library::*},
    modules::{
        m02_wiki::WikiReadProvider,
        m04_tl::TimelineReadProvider,
        m07_facts::{Bound::*, *},
    },
};
use serde_json::json;
use uuid::Uuid;

const HEALTH: &str = "suc_khoe";
const WELL: &str = "\"khỏe\"";
const ARM: &str = "\"gãy tay\"";

impl Case {
    fn read(&self, chapter: usize) -> Reading {
        self.facts(self.id.sau, HEALTH, |f| {
            f.read_at(self.at(chapter), Phase::During)
        })
    }
    /// Giá trị tại Chương và các căn cứ không chắc.
    fn told(&self, chapter: usize) -> (Status, Vec<Uuid>) {
        let reading = self.read(chapter);
        (reading.state.status, reading.uncertain_fact_ids)
    }
    /// «khỏe» từ Chương 1, «gãy tay» từ một mốc.
    fn broken_arm(&self, start: Bound) -> Uuid {
        self.from(self.id.sau, HEALTH, WELL, self.at(1));
        self.from(self.id.sau, HEALTH, ARM, start)
    }
    fn open_reviews(&self) -> i64 {
        self.one(
            "SELECT count(*) FROM review_queue WHERE source_part='m07_moc' AND state='open'",
            &[],
        )
    }
    // Chỉ lượt đổi mạch kể mới mở việc vì mâu thuẫn.
    fn open_conflicts(&self, chapters: &[usize]) {
        let change = NarrativeChange {
            op_id: OpId::new(),
            story_id: self.id.story,
            context_id: self.id.ctx,
            now: 5,
            kind: NarrativeKind::Moved(chapters.iter().map(|n| self.id.ch[n - 1]).collect()),
        };
        self.write(|tx| FactsShift(&TimelineReadProvider, &WikiReadProvider).apply(tx, &change));
    }
    fn count(&self, chapters: &[ChapterId]) -> [usize; 2] {
        let count = self.write(|tx| {
            count_chapter_facts(
                tx,
                &TimelineReadProvider,
                &WikiReadProvider,
                self.id.ctx,
                chapters,
            )
        });
        [count.movable, count.only_here]
    }
    fn move_marks(&self, from: usize, to: usize) -> FactsChange {
        let [from, to] = [from, to].map(|n| self.id.ch[n - 1]);
        let (timeline, wiki) = (&TimelineReadProvider, &WikiReadProvider);
        self.write(|tx| {
            move_chapter_facts(tx, timeline, wiki, OpId::new(), self.id.ctx, from, to, 20)
        })
    }
}
fn well() -> (Status, Vec<Uuid>) {
    (Status::Value(json!("khỏe")), vec![])
}
fn arm(uncertain: &[Uuid]) -> (Status, Vec<Uuid>) {
    (Status::Value(json!("gãy tay")), uncertain.to_vec())
}

// Nghiệm thu P-G71: 12, 12b, 12b2
#[test]
fn archiving_a_chapter_keeps_the_story_readable() {
    let c = Case::plain();
    let broken = c.broken_arm(c.at(3));
    let before = c.all();
    c.archive_chapter(3);
    c.recheck();
    for n in [1, 2] {
        assert_eq!(c.told(n), well(), "chapter {n}");
    }
    for n in [4, 10] {
        assert_eq!(c.told(n), arm(&[broken]), "chapter {n}");
    }
    assert_eq!(c.all(), before, "no fact is rewritten");
    assert_eq!(c.open_reviews(), 2);

    c.restore_chapter(3);
    c.recheck();
    assert_eq!(c.told(3), arm(&[]));
    assert_eq!(c.told(4), arm(&[]));
    assert_eq!(c.open_reviews(), 0);

    c.archive_chapter(3);
    c.from(c.id.sau, HEALTH, ARM, c.at(4));
    for n in [4, 10] {
        assert_eq!(c.told(n), arm(&[]), "chapter {n}");
    }
}

// Nghiệm thu P-G71: 12. Lịch sử và việc cần đối chiếu nói cùng điều với tra tại mốc, dù đầu bị cất là
// đầu sớm hơn, đầu muộn hơn hay cả hai.
#[test]
fn a_conflict_stays_marked_after_archiving_a_start() {
    for archived in [&[3][..], &[5], &[3, 5]] {
        let c = Case::plain();
        let broken = c.from(c.id.sau, HEALTH, ARM, c.at(3));
        let healthy = c.span(c.id.sau, HEALTH, WELL, c.at(5), Ongoing);
        let marked = || -> Vec<_> {
            let items = c.history(c.id.sau).into_iter();
            items
                .filter(|item| item.conflicting)
                .map(|item| item.fact_id)
                .collect()
        };
        assert_eq!(marked(), [broken, healthy]);
        c.open_conflicts(&[3, 5]);
        assert_eq!(c.open_reviews(), 2);

        for n in archived {
            c.archive_chapter(*n);
        }
        c.recheck();
        assert_eq!(c.told(7).0, Status::Conflict, "archived {archived:?}");
        let mut found = marked();
        found.sort();
        let mut both = [broken, healthy];
        both.sort();
        assert_eq!(found, both, "archived {archived:?}");
        assert_eq!(c.open_reviews(), 2, "archived {archived:?}");
    }
}

// Nghiệm thu P-G71: 11c khi Chương đầu ở Lưu trữ.
#[test]
fn an_unknown_start_outlasts_an_archived_first_chapter() {
    let c = Case::plain();
    c.from(c.id.sau, HEALTH, WELL, c.at(1));
    c.span(c.id.sau, HEALTH, ARM, Unknown, Ongoing);
    c.archive_chapter(1);
    c.from(c.id.sau, HEALTH, "\"lành\"", c.at(5));
    for n in [2, 4] {
        let status = c.told(n).0;
        assert_eq!(status, Status::Undetermined("uncertain_boundary"));
    }
    assert_eq!(c.told(5).0, Status::Value(json!("lành")));
}

// Nghiệm thu P-G71: 12c
#[test]
fn a_whole_chapter_fact_goes_with_its_chapter() {
    let c = Case::plain();
    c.from(c.id.sau, HEALTH, ARM, c.at(2));
    c.facts(c.id.sau, HEALTH, |f| {
        f.record_here(OpId::new(), WELL, c.id.ch[8], 4)
    });
    assert_eq!(c.told(9), well());
    c.archive_chapter(9);
    assert_eq!(c.told(8), arm(&[]));
    assert_eq!(c.told(10), arm(&[]));
    assert_eq!(c.count(&[c.id.ch[8]]), [0, 1]);
    c.restore_chapter(9);
    assert_eq!(c.told(9), well());
}

// Nghiệm thu P-G71: 12d. Cảnh ở Chương 6 là cảnh duy nhất, nên Chương ấy thành một đơn vị khi cất cảnh.
#[test]
fn a_scene_mark_moves_to_what_is_left() {
    let c = Case::plain();
    let broken = c.broken_arm(Scene(c.id.scene[1]));
    assert_eq!(c.told(6), arm(&[]));
    c.archive_scene(1);
    assert_eq!(c.told(5), well());
    assert_eq!(c.told(6), arm(&[broken]));

    let c = Case::plain();
    let broken = c.broken_arm(Scene(c.id.scene[1]));
    assert_eq!(c.count(&[c.id.ch[5]]), [2, 0]);
    c.archive_chapter(6);
    assert_eq!(c.told(5), well());
    assert_eq!(c.told(7), arm(&[broken]));
    assert_eq!(
        c.count(&[c.id.ch[5]]),
        [2, 0],
        "counted after archiving too"
    );

    // Chuyển mốc sang Chương kế thì hết dấu và hết việc.
    c.recheck();
    assert_eq!(c.open_reviews(), 2);
    assert_eq!(c.move_marks(6, 7).count(), 2);
    assert_eq!(c.told(7), arm(&[]));
    assert_eq!(c.told(6 - 1), well());
    assert_eq!(c.open_reviews(), 0);
}

// Nghiệm thu P-G71: 12e. Chương cuối, và cả Quyển.
#[test]
fn nothing_follows_the_last_chapter() {
    let c = Case::plain();
    c.broken_arm(c.at(10));
    c.archive_chapter(10);
    for n in [1, 9] {
        assert_eq!(c.told(n), well(), "chapter {n}");
    }
    assert_eq!(c.count(&[c.id.ch[9]]), [2, 0]);
    let after = c.facts(c.id.sau, HEALTH, |f| f.state_at(c.at(9), Phase::After));
    assert_eq!(after.status, Status::Empty);

    let c = Case::plain();
    let broken = c.broken_arm(c.at(4));
    let volume = create_volume(&c, &[4, 5]);
    c.write(|tx| archive(tx, &operation(volume.0), &[]));
    assert_eq!(c.told(3), well());
    assert_eq!(c.told(6), arm(&[broken]));
    assert_eq!(c.count(&c.id.ch[3..5]), [2, 0]);
}

fn create_volume(c: &Case, chapters: &[usize]) -> VolumeId {
    let volume = lib_volume_create(
        &c.v,
        LibVolumeCreateReq {
            op_id: OpId::new(),
            story_id: c.id.story,
        },
        3,
    )
    .unwrap()
    .volume_id;
    for n in chapters {
        c.sql(
            "UPDATE chapter_placements SET volume_id=?1 WHERE chapter_id=?2",
            &[&volume.to_bytes(), &c.id.ch[n - 1].to_bytes()],
        );
    }
    volume
}

// Nghiệm thu P-G71: 11 ở trạng thái của quan hệ, dùng chung luật ghi.
#[test]
fn a_relation_value_ends_the_same_way() {
    let c = Case::plain();
    let relation = c.id.mentor[0];
    let open = c.value_span(relation, "\"xa cách\"", c.at(3), Unknown);
    c.value_from(relation, "\"thân thiết\"", c.at(8));
    let end: [u8; 16] = c.one(
        "SELECT end_chapter_id FROM moc_relation_states WHERE state_id=?1",
        &[&bytes(open)],
    );
    assert_eq!(end, c.id.ch[7].to_bytes());
}

// Nghiệm thu P-G71: 15b, 17. Lý do gỡ đi theo sao lưu, dựng kho; gói cũ không có trường thì đọc là không rõ.
#[test]
fn the_reason_for_a_removal_travels_with_the_package() {
    let c = Case::plain();
    let broken = c.broken_arm(c.at(3));
    c.facts(c.id.sau, HEALTH, |f| f.remove_fact(broken, 77));
    assert!(c.read(5).empty_after_remove);
    let restored = c.twin();
    assert_eq!(restored.all(), c.all());
    assert!(restored.read(5).empty_after_remove);
    let record = c
        .records()
        .into_iter()
        .find(|r| r["id"] == json!(broken))
        .unwrap();
    assert_eq!(record["removed_reason_code"], json!("author"));
    assert_eq!(record["codec_version"], json!(1));
}
