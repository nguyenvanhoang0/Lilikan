//! Nghiệm thu P-G79: giá trị chung của hồ sơ ở trường nhiều điều, tra tới hết Chương, và ghi trùng một
//! điều có biên ở Lưu trữ. Ch 2 có hai cảnh, đóng vai Chương 12 của Bảng ca.
use super::neighbour_cases::fails;
use super::*;

const LETTER: &str = r#""lá thư""#;
const SWORD: &str = r#""kiếm gỗ""#;
const WHOLE: &str = r#""đủ ngón""#;
const CUT: &str = r#""cụt hai ngón""#;
const BARE: &str = r#""cụt ba ngón""#;

impl Facts<'_, '_> {
    fn shown(&self, b: Bound) -> (Vec<Value>, Option<Value>) {
        let reading = self.read_at(b, Phase::During).unwrap();
        let items = reading.items.unwrap();
        (items.into_iter().map(|i| i.value).collect(), reading.base)
    }
}

// Nghiệm thu P-G79: 1, 2
#[test]
fn what_the_profile_already_lists_never_disappears() {
    check(|tx, f| {
        f.set_many(tx, true);
        f.set_base(tx, "health", r#""con dao, đèn bão""#);
        let x = f.health(tx);
        let base = Some(serde_json::json!("con dao, đèn bão"));
        let letter = x.mark(LETTER, f.c(3)).fact_id;
        for n in 1..=5 {
            let items = if n < 3 {
                vec![]
            } else {
                vec!["lá thư".into()]
            };
            assert_eq!(x.shown(f.c(n)), (items, base.clone()), "chapter {n}");
        }
        let published = f.published(tx, "health", f.chapter(5));
        assert_eq!(published.value, "lá thư");
        assert_eq!(published.base, base);

        // 2: mọi điều đã hết, rồi chỗ trống do gỡ.
        let seen = FactSnapshot {
            value: LETTER.into(),
            start: f.c(3),
            end: Ongoing,
        };
        x.update_fact(letter, &seen, LETTER, f.c(3), f.c(4), 6)
            .unwrap();
        assert_eq!(x.shown(f.c(5)), (vec![], base.clone()));
        let later = x.mark(SWORD, f.c(5)).fact_id;
        x.remove_fact(later, 7).unwrap();
        let reading = x.read_at(f.c(5), Phase::During).unwrap();
        assert!(reading.empty_after_remove);
        assert_eq!(reading.base, base);
    })
}

// Nghiệm thu P-G79: 11, và luật ở biên đầu đã cất.
#[test]
fn a_thing_ending_in_an_archived_chapter_still_counts() {
    check(|tx, f| {
        f.set_many(tx, true);
        let x = f.health(tx);
        let sword = x.seed(SWORD, f.c(1), f.c(3));
        let refused = || {
            for result in [
                x.record_from(OpId::new(), SWORD, f.c(1), 6),
                x.record_span(OpId::new(), SWORD, f.c(2), f.c(4), 6),
                x.record_here(OpId::new(), SWORD, f.chapter(2), 6),
            ] {
                let error = result.unwrap_err();
                assert_eq!(error.code, "conflict.state");
                assert_eq!(error.detail, Some(sword.to_string()));
            }
        };
        refused();
        recheck_cases::chapter_state(tx, f, 3, "archived");
        refused();
        // Chỗ kết thúc không thuộc khoảng: từ Chương kế còn lại thì ghi được.
        x.record_from(OpId::new(), SWORD, f.c(4), 6).unwrap();
    })
}

// Nghiệm thu P-G79: 11b
#[test]
fn a_thing_starting_in_an_archived_chapter_can_be_recorded_again() {
    check(|tx, f| {
        f.set_many(tx, true);
        let x = f.health(tx);
        let first = x.mark(SWORD, f.c(3)).fact_id;
        recheck_cases::chapter_state(tx, f, 3, "archived");
        let again = x.mark(SWORD, f.c(4)).fact_id;
        recheck_cases::chapter_state(tx, f, 3, "active");
        assert_eq!(x.shown(f.c(4)).0, [serde_json::json!("kiếm gỗ")]);
        let listed = history(tx, f, f, f.context, f.profile, Some("health"), false).unwrap();
        assert_eq!(listed.len(), 2);
        for (id, left) in [(first, 1), (again, 0)] {
            x.remove_fact_with_neighbours(OpId::new(), id, true, 7)
                .unwrap();
            assert_eq!(x.shown(f.c(5)).0.len(), left);
        }
    })
}

// Nghiệm thu P-G79: 12
#[test]
fn a_chapter_is_read_to_its_end() {
    check(|tx, f| {
        let x = f.facts(tx);
        x.mark(WHOLE, f.c(1));
        x.mark(CUT, f.s(2));
        for (unit, expected) in [
            (f.c(1), WHOLE),
            (f.s(1), WHOLE),
            (f.s(2), CUT),
            (f.c(2), CUT),
            (f.c(3), CUT),
        ] {
            assert_eq!(x.at(unit), val(expected), "{unit:?}");
        }
        assert_eq!(f.published(tx, "nghe", f.chapter(2)).value, "cụt hai ngón");
    })
}

// Nghiệm thu P-G79: 12b
#[test]
fn every_phase_of_a_chapter_covers_all_its_scenes() {
    check(|tx, f| {
        let x = f.facts(tx);
        x.mark(WHOLE, f.c(1));
        x.mark(CUT, f.s(1));
        x.mark(BARE, f.s(2));
        x.mark(A, f.c(3));
        let at = |b, phase| x.state_at(b, phase).unwrap().status;
        let phases = [Phase::Before, Phase::During, Phase::After];
        assert_eq!(phases.map(|p| at(f.c(2), p)), [WHOLE, BARE, A].map(val));
        // Trước, sau một Chương là tại Chương kề nó.
        assert_eq!(at(f.c(2), Phase::Before), x.at(f.c(1)));
        assert_eq!(at(f.c(3), Phase::Before), x.at(f.c(2)));
        // Cảnh vẫn là đúng một đơn vị.
        assert_eq!(phases.map(|p| at(f.s(1), p)), [WHOLE, CUT, BARE].map(val));
        assert_eq!(phases.map(|p| at(f.s(2), p)), [CUT, BARE, A].map(val));
    })
}

// Nghiệm thu P-G79: 12. Ghi vẫn tính từ đầu Chương.
#[test]
fn recording_from_a_chapter_still_starts_at_its_first_scene() {
    check(|tx, f| {
        let x = f.facts(tx);
        x.mark(CUT, f.c(2));
        assert_eq!(x.at(f.s(1)), val(CUT));
        assert_eq!(x.at(f.c(1)), Status::Empty);
        fails(
            x.record_span(OpId::new(), BARE, f.s(2), f.c(2), 6),
            "input.invalid",
        );
    })
}

// Nghiệm thu P-G79: 12, ca kề. Luật «cuối chưa rõ chỉ chắc ở đơn vị đầu» (P-M47 Bất biến 3) giữ nguyên, nên
// tra hết một Chương nhiều cảnh thì đã qua chỗ chắc chắn.
#[test]
fn an_open_end_is_only_certain_at_its_first_scene() {
    check(|tx, f| {
        let x = f.facts(tx);
        x.seed(CUT, f.c(2), Unknown);
        let unsure = Status::Undetermined("uncertain_boundary");
        assert_eq!(x.at(f.s(1)), val(CUT));
        assert_eq!(x.at(f.c(2)), unsure);
        assert_eq!(x.at(f.c(3)), unsure);
    })
}
