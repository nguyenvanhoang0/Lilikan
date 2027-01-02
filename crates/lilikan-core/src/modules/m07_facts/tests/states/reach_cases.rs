//! Nghiệm thu P-G79: giá trị chung của hồ sơ ở trường nhiều điều, tra tới hết Chương, và ghi trùng một
//! điều có biên ở Lưu trữ. Ch 2 có hai cảnh, đóng vai Chương 12 của Bảng ca.
use super::neighbour_cases::fails;
use super::*;
use crate::contracts::facts::v1::{FactsProvider, QueryMode, StatesQueryRequest};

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

impl Fixture {
    /// Ch 2 có ba cảnh. Trả cảnh thứ ba.
    fn with_third_scene(&mut self, tx: &Transaction) -> Bound {
        let scene = Uuid::new_v4();
        let owner = readable_story(tx, self.context, None).unwrap();
        create_object(tx, scene, "tl_scene", Some(Uuid::from_bytes(owner)), 1).unwrap();
        self.third = Some(scene);
        Scene(scene)
    }
}

const UNSURE: Status = Status::Undetermined("uncertain_boundary");

// Nghiệm thu P-G79: 12c. Tra tại mốc, lưới, tìm theo khoảng và Lịch sử cùng một luật.
#[test]
fn an_open_end_is_certain_through_the_chapter_it_starts_in() {
    check(|tx, f| {
        let third = f.with_third_scene(tx);
        let x = f.facts(tx);
        let id = x.seed(CUT, f.c(2), Unknown);
        for unit in [f.c(2), f.s(1), f.s(2), third] {
            assert_eq!(x.at(unit), val(CUT), "{unit:?}");
        }
        assert_eq!(x.at(f.c(1)), Status::Empty);
        for n in [3, 5] {
            assert_eq!(x.at(f.c(n)), UNSURE, "chapter {n}");
        }
        let after = x.state_at(f.c(2), Phase::After).unwrap();
        assert_eq!(after.status, UNSURE);

        // «Chưa rõ đến đâu» đọc ở biên cuối của chính bản ghi làm căn cứ.
        let read = f.published(tx, "nghe", f.chapter(2));
        assert_eq!(
            (read.value, read.fact_ids),
            ("cụt hai ngón".into(), vec![id])
        );
        let listed = history(tx, f, f, f.context, f.profile, Some("nghe"), false).unwrap();
        assert_eq!((listed[0].fact_id, listed[0].end), (id, Unknown));

        let request = GridRequest {
            context_id: f.context,
            profile_ids: &[f.profile],
            attribute_code: "nghe",
            from: f.chapter(1),
            to: f.chapter(5),
        };
        let grid = read_grid(tx, f, f, request).unwrap();
        let bands = grid.rows[0].bands.iter();
        let bands: Vec<_> = bands
            .map(|b| (b.from, b.to, &b.reading.state.status))
            .collect();
        let (here, later) = (val(CUT), UNSURE);
        assert_eq!(
            bands,
            [(1, 1, &Status::Empty), (2, 4, &here), (5, 7, &later)]
        );

        let query = StatesQueryRequest {
            context_id: f.context,
            attribute_code: "nghe".into(),
            value: None,
            from_chapter_id: Some(f.chapter(1)),
            from_scene_id: None,
            to_chapter_id: Some(f.chapter(5)),
            to_scene_id: None,
            mode: QueryMode::Sometime,
        };
        let found = f.moc().states_query(tx, query).unwrap();
        let hits = found.hits.iter().map(|h| (h.from_index, h.to_index));
        assert_eq!(hits.collect::<Vec<_>>(), [(2, 4)]);
        assert_eq!(found.unresolved, [f.profile]);
    })
}

// Nghiệm thu P-G79: 12c. Biên đầu theo cảnh thì chỉ chắc ở cảnh đó (P-M47 Bất biến 3).
#[test]
fn an_open_end_from_a_scene_is_certain_there_only() {
    check(|tx, f| {
        let x = f.facts(tx);
        let first = x.seed(CUT, f.s(1), Unknown);
        assert_eq!(x.at(f.s(1)), val(CUT));
        for unit in [f.s(2), f.c(2), f.c(3)] {
            assert_eq!(x.at(unit), UNSURE, "{unit:?}");
        }
        x.remove_fact(first, 6).unwrap();
        x.seed(CUT, f.s(2), Unknown);
        assert_eq!(x.at(f.s(1)), Status::Empty);
        assert_eq!(x.at(f.c(2)), val(CUT));
        assert_eq!(x.at(f.c(3)), UNSURE);
    })
}

// Nghiệm thu P-G79: 12c, ca kề. Chương của biên đầu đã cất: chỗ chắc chắn vẫn chỉ là đơn vị kế tiếp.
#[test]
fn an_open_end_from_an_archived_chapter_is_certain_at_the_next_unit() {
    check(|tx, f| {
        let x = f.facts(tx);
        let id = x.seed(CUT, f.c(1), Unknown);
        recheck_cases::chapter_state(tx, f, 1, "archived");
        let reading = x.read_at(f.s(1), Phase::During).unwrap();
        assert_eq!(reading.state.status, val(CUT));
        assert_eq!(reading.uncertain_fact_ids, [id]);
        assert_eq!(x.at(f.c(2)), UNSURE);
    })
}

// Nghiệm thu P-G79: 12c, ca kề. Ghi tiếp ở giữa Chương đó: điều để ngỏ vẫn hết ở đầu chắc chắn kế tiếp
// (P-G71 ca 11), không chạy đè lên bản ghi đứng giữa.
#[test]
fn recording_inside_the_chapter_still_ends_the_open_one() {
    check(|tx, f| {
        let third = f.with_third_scene(tx);
        let x = f.facts(tx);
        let open = x.seed(CUT, f.c(2), Unknown);
        let between = x.seed(WHOLE, f.s(2), third);
        let change = x.mark(BARE, third);
        assert_eq!(change.rows[0].fact_id, open);
        assert_eq!(change.rows[0].after.end, f.s(2));
        let read = [f.s(1), f.s(2), third].map(|unit| x.at(unit));
        assert_eq!(read, [CUT, WHOLE, BARE].map(val));

        x.undo_record(&change, 7).unwrap();
        x.remove_fact(between, 7).unwrap();
        let change = x.mark(BARE, third);
        assert_eq!(change.rows[0].after.end, third);
        let read = [f.s(1), f.s(2), third].map(|unit| x.at(unit));
        assert_eq!(read, [CUT, CUT, BARE].map(val));
    })
}

// Nghiệm thu P-G79: 12c, ca kề. Hai điều cùng chắc ở cảnh hai: tra, Lịch sử và xem trước cùng nêu.
#[test]
fn values_meeting_inside_the_chapter_are_reported_everywhere() {
    check(|tx, f| {
        let x = f.facts(tx);
        x.seed(CUT, f.c(2), Unknown);
        let other = x.seed(BARE, f.s(2), Ongoing);
        assert_eq!(x.at(f.s(1)), val(CUT));
        assert_eq!(x.at(f.c(2)), Status::Conflict);
        let listed = history(tx, f, f, f.context, f.profile, Some("nghe"), false).unwrap();
        assert!(listed.iter().all(|item| item.conflicting));
        let edit = FactEdit {
            value: WHOLE.into(),
            ..x.start_edit(other, BARE, f.s(2), f.s(2), false)
        };
        let preview = x.preview_update(&edit).unwrap();
        assert_eq!(preview.overlapped.len(), 1);
    });
    check(|tx, f| {
        f.set_many(tx, true);
        let x = f.health(tx);
        let sword = x.seed(SWORD, f.c(2), Unknown);
        let error = x.record_from(OpId::new(), SWORD, f.s(2), 6).unwrap_err();
        assert_eq!(error.code, "conflict.state");
        assert_eq!(error.detail, Some(sword.to_string()));
        x.record_from(OpId::new(), SWORD, f.c(3), 6).unwrap();
    })
}
