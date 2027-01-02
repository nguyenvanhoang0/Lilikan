//! Nghiệm thu P-G71: gỡ, sửa, chuyển mốc thì bản ghi kề bên không bị bỏ quên.
//! Ch 1 đến 5 của bộ thử đóng vai các Chương của Bảng ca; Ch 2 có hai cảnh.
use super::*;
use crate::common::breakpoint::{is_breakpoint, with_breakpoints};
use std::num::NonZeroUsize;

const WELL: &str = r#""khỏe""#;
const ARM: &str = r#""gãy tay""#;
const HEALED: &str = r#""lành""#;
const MISSING: &str = r#""mất tích""#;
const HURT: &str = r#""bị thương""#;
const HOME: &str = r#""đã về làng""#;

fn sure(values: [&str; 5]) -> [Status; 5] {
    values.map(|v| if v.is_empty() { Status::Empty } else { val(v) })
}
fn unsure() -> Status {
    Status::Undetermined("uncertain_boundary")
}
pub(super) fn snap(value: &str, start: Bound, end: Bound) -> FactSnapshot {
    FactSnapshot {
        value: value.into(),
        start,
        end,
    }
}
pub(super) fn fails<T: std::fmt::Debug>(result: Result<T, AppError>, code: &str) {
    assert_eq!(result.unwrap_err().code, code);
}
pub(super) fn events(tx: &Transaction) -> i64 {
    tx.query_row(
        "SELECT count(*) FROM core_events WHERE event_kind='moc.fact_changed'",
        [],
        |r| r.get(0),
    )
    .unwrap()
}

impl Facts<'_, '_> {
    pub(super) fn chapters(&self, f: &Fixture) -> [Status; 5] {
        std::array::from_fn(|i| self.at(f.c(i + 1)))
    }
    pub(super) fn conflicts(&self, f: &Fixture) -> usize {
        history(self.tx, f, f, f.context, self.profile_id, None, false)
            .unwrap()
            .iter()
            .filter(|item| item.conflicting)
            .count()
    }
    pub(super) fn mark(&self, value: &str, start: Bound) -> FactChange {
        self.record_from(OpId::new(), value, start, 5).unwrap()
    }
    // Sửa đầu của một bản ghi còn tiếp diễn.
    pub(super) fn start_edit(
        &self,
        id: Uuid,
        value: &str,
        from: Bound,
        to: Bound,
        along: bool,
    ) -> FactEdit {
        FactEdit {
            fact_id: id,
            seen: snap(value, from, Ongoing),
            value: value.into(),
            start: to,
            end: Ongoing,
            with_neighbour: along,
            extend_previous: false,
        }
    }
    fn edit(&self, edit: &FactEdit) -> FactsChange {
        self.update_fact_with_neighbours(OpId::new(), edit, 6)
            .unwrap()
    }
    fn drop_fact(&self, id: Uuid, extend: bool) -> FactsChange {
        self.remove_fact_with_neighbours(OpId::new(), id, extend, 6)
            .unwrap()
    }
    fn marks(&self, b: Bound) -> (bool, Option<Value>) {
        let reading = self.read_at(b, Phase::During).unwrap();
        (reading.empty_after_remove, reading.base)
    }
}
impl Fixture {
    // Màn giữ thay đổi dưới dạng JSON nên Hoàn tác luôn đi qua JSON.
    pub(super) fn undo(&self, tx: &Transaction, change: &FactsChange) -> Result<(), AppError> {
        let text = serde_json::to_string(change).unwrap();
        let read: FactsChange = serde_json::from_str(&text).unwrap();
        assert_eq!(&read, change);
        undo_facts(tx, self, self, &read, 9)
    }
    fn move_marks(&self, tx: &Transaction, from: usize, to: usize) -> FactsChange {
        self.try_move(tx, OpId::new(), from, to).unwrap()
    }
    fn try_move(
        &self,
        tx: &Transaction,
        op: OpId,
        from: usize,
        to: usize,
    ) -> Result<FactsChange, AppError> {
        let [from, to] = [from, to].map(|n| self.chapters[n - 1]);
        move_chapter_facts(tx, self, self, op, self.context, from, to, 6)
    }
    fn count(&self, tx: &Transaction, chapters: &[ChapterId]) -> [usize; 2] {
        let found = count_chapter_facts(tx, self, self, self.context, chapters).unwrap();
        [found.movable, found.only_here]
    }
}

// Nghiệm thu P-G71: 11
#[test]
fn a_new_value_ends_the_one_that_was_open() {
    check(|tx, f| {
        let x = f.facts(tx);
        let missing = x.seed(MISSING, f.c(2), Unknown);
        let before = live_rows(tx);
        let change = x.mark(HOME, f.c(5));
        assert_eq!(
            x.chapters(f),
            sure(["", MISSING, MISSING, MISSING, HOME]),
            "every chapter in between is certain"
        );
        let ended = &change.rows[0];
        assert_eq!(ended.fact_id, missing);
        assert_eq!(ended.before, Some(snap(MISSING, f.c(2), Unknown)));
        assert_eq!(ended.after, snap(MISSING, f.c(2), f.c(5)));
        x.undo_record(&change, 7).unwrap();
        assert_eq!(live_rows(tx), before);
    })
}

// Nghiệm thu P-G71: 11b. Bản ghi «chỉ trong Chương này» ở giữa không phải chỗ kết thúc.
#[test]
fn an_open_value_ends_at_the_next_certain_start() {
    check(|tx, f| {
        let x = f.facts(tx);
        let missing = x.seed(MISSING, f.c(1), Unknown);
        x.seed(HOME, f.c(2), f.c(2));
        x.seed(HURT, f.c(3), f.c(4));
        let change = x.mark(HOME, f.c(5));
        assert_eq!(change.rows[0].fact_id, missing);
        assert_eq!(change.rows[0].after.end, f.c(3));
        assert_eq!(x.chapters(f), sure([MISSING, HOME, HURT, "", HOME]));
        assert_eq!(x.conflicts(f), 0);
    })
}

// Nghiệm thu P-G71: 11c. Chỉ đặt chỗ kết thúc, đầu vẫn chưa rõ.
#[test]
fn an_unknown_start_stays_unknown() {
    for end in [Unknown, Ongoing] {
        check(|tx, f| {
            let x = f.facts(tx);
            x.seed(MISSING, Unknown, end);
            let change = x.mark(HOME, f.c(4));
            assert_eq!(change.rows[0].after, snap(MISSING, Unknown, f.c(4)));
            let [one, two, three, four, five] = x.chapters(f);
            assert_eq!([one, two, three], [unsure(), unsure(), unsure()]);
            assert_eq!([four, five], [HOME; 2].map(val));
        });
        check(|tx, f| {
            let x = f.facts(tx);
            x.seed(MISSING, Unknown, end);
            x.seed(HURT, f.c(3), f.c(4));
            let change = x.mark(HOME, f.c(5));
            assert_eq!(change.rows[0].after.end, f.c(3));
            assert_eq!(x.at(f.c(2)), unsure());
            assert_eq!(x.at(f.c(3)), val(HURT));
        });
    }
}

// Nghiệm thu P-G71: 11c. Đầu chắc chắn sớm nhất ở ngay đầu mạch kể: kết thúc ở đó thì «mất tích» không
// còn phủ Chương nào, nên nó hết ở mốc vừa ghi.
#[test]
fn an_unknown_start_is_never_cut_to_nothing() {
    for end in [Unknown, Ongoing] {
        check(|tx, f| {
            let x = f.facts(tx);
            x.seed(WELL, f.c(1), Ongoing);
            let missing = x.seed(MISSING, Unknown, end);
            let before = live_rows(tx);
            let change = x.mark(HOME, f.c(5));
            let ended = change.rows.iter().find(|row| row.fact_id == missing);
            assert_eq!(ended.unwrap().after, snap(MISSING, Unknown, f.c(5)));
            let [until @ .., home] = x.chapters(f);
            assert_eq!(until, [(); 4].map(|()| unsure()));
            assert_eq!(home, val(HOME));
            x.undo_record(&change, 7).unwrap();
            assert_eq!(live_rows(tx), before);
        })
    }
}

// Nghiệm thu P-G71: 13
#[test]
fn the_previous_fact_follows_a_moved_start() {
    check(|tx, f| {
        let x = f.facts(tx);
        x.mark(WELL, f.c(1));
        let arm = x.mark(ARM, f.c(4)).fact_id;
        let before = rows(tx);

        let alone = x.edit(&x.start_edit(arm, ARM, f.c(4), f.c(3), false));
        assert_eq!(alone.count(), 1);
        assert_eq!(x.at(f.c(3)), Status::Conflict, "without the option");
        f.undo(tx, &alone).unwrap();
        assert_eq!(rows(tx), before);

        // Về trước: cắt. Về sau: kéo dài.
        for (to, expected) in [
            (3, [WELL, WELL, ARM, ARM, ARM]),
            (5, [WELL, WELL, WELL, WELL, ARM]),
        ] {
            let change = x.edit(&x.start_edit(arm, ARM, f.c(4), f.c(to), true));
            assert_eq!(change.count(), 2);
            assert_eq!(x.chapters(f), sure(expected));
            assert_eq!(x.conflicts(f), 0);
            f.undo(tx, &change).unwrap();
            assert_eq!(rows(tx), before);
            // Hoàn tác lần nữa là thành công, không ghi.
            f.undo(tx, &change).unwrap();
            assert_eq!(rows(tx), before);
        }
    })
}

// Nghiệm thu P-G71: 13, ca kề. Kéo dài dừng ở bản ghi đứng giữa; có bản ghi khác cùng đầu cũ thì thôi;
// bản ghi trước còn để ngỏ thì hết ở đầu mới.
#[test]
fn the_previous_fact_never_runs_over_another() {
    check(|tx, f| {
        let x = f.facts(tx);
        x.seed(WELL, f.c(1), f.c(3));
        let arm = x.seed(ARM, f.c(3), Ongoing);
        let between = x.seed(HURT, f.c(4), f.c(5));
        let edit = x.start_edit(arm, ARM, f.c(3), f.c(5), true);
        let change = x.edit(&edit);
        assert_eq!(x.chapters(f), sure([WELL, WELL, WELL, HURT, ARM]));
        f.undo(tx, &change).unwrap();

        x.remove_fact(between, 7).unwrap();
        let twin = x.seed(HEALED, f.c(3), f.c(4));
        assert_eq!(x.edit(&edit).count(), 1);
        assert_eq!(x.at(f.c(3)), val(HEALED));
        x.remove_fact(twin, 7).unwrap();
    });
    check(|tx, f| {
        let x = f.facts(tx);
        x.seed(MISSING, f.c(1), Unknown);
        let home = x.seed(HOME, f.c(5), Ongoing);
        x.edit(&x.start_edit(home, HOME, f.c(5), f.c(4), true));
        assert_eq!(x.chapters(f), sure([MISSING, MISSING, MISSING, HOME, HOME]));
    });
}

// Nghiệm thu P-G71: 14
#[test]
fn passing_a_whole_fact_only_reports_it() {
    check(|tx, f| {
        let x = f.facts(tx);
        let well = x.seed(WELL, f.c(1), f.c(3));
        let arm = x.seed(ARM, f.c(3), f.c(4));
        let healed = x.seed(HEALED, f.c(4), Ongoing);
        let before = rows(tx);
        let edit = x.start_edit(healed, HEALED, f.c(4), f.c(2), true);
        let preview = x.preview_update(&edit).unwrap();
        assert_eq!(rows(tx), before, "a preview writes nothing");
        assert_eq!(preview.neighbours.len(), 1);
        assert_eq!(preview.neighbours[0].fact_id, well);
        assert_eq!(preview.neighbours[0].after.end, f.c(2));
        let passed: Vec<_> = preview.overlapped.iter().map(|o| o.fact_id).collect();
        assert_eq!(passed, [arm]);
        assert_eq!(preview.overlapped[0].value, serde_json::json!("gãy tay"));

        let change = x.edit(&edit);
        assert_eq!(change.groups[0].rows[0].row, preview.neighbours[0]);
        assert_eq!(live_rows(tx).len(), 3, "nothing is removed on its own");
        assert_eq!(x.at(f.c(1)), val(WELL));
        assert_eq!(x.at(f.c(2)), val(HEALED));
        assert_eq!(x.at(f.c(3)), Status::Conflict);

        // Không dời kèm thì bản ghi trước cũng bị chồng.
        f.undo(tx, &change).unwrap();
        let alone = x.start_edit(healed, HEALED, f.c(4), f.c(2), false);
        let preview = x.preview_update(&alone).unwrap();
        assert!(preview.neighbours.is_empty());
        let mut expected = [well, arm];
        expected.sort();
        let passed: Vec<_> = preview.overlapped.iter().map(|o| o.fact_id).collect();
        assert_eq!(passed, expected);
    })
}

// Nghiệm thu P-G71: 15
#[test]
fn removing_lets_the_previous_fact_run_on() {
    check(|tx, f| {
        let x = f.facts(tx);
        x.mark(ARM, f.c(1));
        let healed = x.mark(HEALED, f.c(3)).fact_id;
        x.seed(WELL, f.c(4), f.c(4));
        let before = rows(tx);
        let change = x.drop_fact(healed, true);
        assert_eq!(change.count(), 2);
        assert!(change.groups[0].rows[1].removed);
        assert_eq!(x.chapters(f), sure([ARM, ARM, ARM, WELL, ARM]));
        f.undo(tx, &change).unwrap();
        assert_eq!(rows(tx), before);

        // Bản ghi khác cùng bắt đầu ở đó thì không kéo dài đè lên nó.
        let twin = x.seed(MISSING, f.c(3), f.c(5));
        let change = x.drop_fact(healed, true);
        assert_eq!(change.count(), 1);
        assert_eq!(x.chapters(f)[..3], sure([ARM, ARM, MISSING, "", ""])[..3]);
        f.undo(tx, &change).unwrap();
        x.remove_fact(twin, 7).unwrap();

        // Có bản ghi kế thì dừng ở đó.
        x.mark(HURT, f.c(5));
        x.drop_fact(healed, true);
        assert_eq!(x.chapters(f), sure([ARM, ARM, ARM, WELL, HURT]));
    })
}

// Nghiệm thu P-G71: 15b, 15c, qua cả kiểu trả của `moc.v1`.
#[test]
fn a_gap_left_by_removal_is_told_apart() {
    check(|tx, f| {
        f.set_base(tx, "nghe", WELL);
        let x = f.facts(tx);
        x.mark(ARM, f.c(2));
        let healed = x.mark(HEALED, f.c(4)).fact_id;
        let change = x.drop_fact(healed, false);
        let base = Some(serde_json::json!("khỏe"));
        assert_eq!(x.chapters(f), sure(["", ARM, ARM, "", ""]));
        assert_eq!(x.marks(f.c(1)), (false, base.clone()));
        assert_eq!(x.marks(f.c(4)), (true, None));
        let published = serde_json::to_value(f.published(tx, "nghe", f.chapter(4))).unwrap();
        assert_eq!(
            published,
            serde_json::json!({"status": "empty", "value": null, "reason": null,
                               "fact_ids": [], "empty_after_remove": true})
        );

        // Ghi điều khác phủ chỗ đó thì hết cờ, gỡ tiếp thì cờ còn.
        let hurt = x.mark(HURT, f.c(4)).fact_id;
        assert_eq!(x.marks(f.c(4)), (false, None));
        x.remove_fact(hurt, 8).unwrap();
        assert_eq!(x.marks(f.c(4)), (true, None));
        assert_eq!(x.marks(f.c(5)), (true, None));

        // Lấy lại hàng đã gỡ cũng là hết trống.
        f.undo(tx, &change).unwrap();
        assert_eq!(x.at(f.c(5)), val(HEALED));
    })
}

// Nghiệm thu P-G71: 15d, 15e, 15f
#[test]
fn other_gaps_still_show_the_base() {
    check(|tx, f| {
        f.set_base(tx, "nghe", WELL);
        let x = f.facts(tx);
        let base = (false, Some(serde_json::json!("khỏe")));
        // 15d: hoàn tác không phải gỡ, kể cả khi trước đó còn bản ghi khác.
        x.seed(HURT, f.c(1), f.c(2));
        let arm = x.mark(ARM, f.c(4));
        x.undo_record(&arm, 7).unwrap();
        assert_eq!(x.marks(f.c(4)), base);
        // 15e: gỡ trước phiếu này thì không rõ vì sao.
        let old = x.mark(ARM, f.c(4)).fact_id;
        x.remove_fact(old, 7).unwrap();
        assert_eq!(x.marks(f.c(4)), (true, None));
        tx.execute("UPDATE moc_fact_states SET removed_reason_code=NULL", [])
            .unwrap();
        assert_eq!(x.marks(f.c(4)), base);
    });
    check(|tx, f| {
        // 15f: trước chỗ trống không có bản ghi nào; bản ghi sau chỗ trống không tính.
        f.set_base(tx, "nghe", WELL);
        let x = f.facts(tx);
        let base = (false, Some(serde_json::json!("khỏe")));
        x.seed(HURT, f.c(5), Ongoing);
        let arm = x.seed(ARM, f.c(3), f.c(5));
        x.remove_fact(arm, 7).unwrap();
        assert_eq!(x.marks(f.c(3)), base);
        // Bản ghi trọn một Chương đứng ngoài chuỗi nên cũng không tính.
        x.seed(HEALED, f.c(1), f.c(1));
        assert_eq!(x.marks(f.c(3)), base);
        // Bản ghi đã gỡ chỉ có thể phủ thì không đủ để nói.
        x.seed(HEALED, f.c(1), f.c(2));
        assert_eq!(x.marks(f.c(3)), (true, None));
        tx.execute(
            "UPDATE moc_fact_states SET start_mode='unknown',start_chapter_id=NULL WHERE fact_id=?",
            [arm.as_bytes()],
        )
        .unwrap();
        assert_eq!(x.marks(f.c(3)), base);
    })
}

// Nghiệm thu P-G71: 16. Hai hồ sơ, hai trường, mốc trỏ Chương và trỏ cảnh.
#[test]
fn moving_marks_takes_every_kind_but_only_here() {
    check(|tx, f| {
        f.apart = true;
        let x = f.facts(tx);
        let mut other = f.facts(tx);
        (other.profile_id, other.attribute_code) = (f.old, "health");
        let ended = x.seed(WELL, f.c(1), f.s(2));
        let started = x.seed(ARM, f.s(2), Ongoing);
        let here = x.seed(HURT, f.c(2), f.c(2));
        let removed = x.seed(HURT, f.c(2), Ongoing);
        x.remove_fact(removed, 3).unwrap();
        let far = other.seed(MISSING, f.c(2), Unknown);
        let apart = other.seed(HOME, f.c(4), Ongoing);
        let before = rows(tx);
        assert_eq!(f.count(tx, &[f.chapters[1]]), [3, 1]);
        assert_eq!(f.count(tx, &[f.chapters[0], f.chapters[1]]), [3, 1]);

        let change = f.move_marks(tx, 2, 3);
        assert_eq!(change.count(), 3);
        assert_eq!(change.groups.len(), 2);
        let bounds = |id: Uuid| {
            let of = |x: &Facts, id| {
                let v = x.view(false).unwrap();
                x.find(&v, id).unwrap().map(|fact| (fact.start, fact.end))
            };
            of(&x, id).or_else(|| of(&other, id)).unwrap()
        };
        assert_eq!(bounds(ended), (f.c(1), f.c(3)));
        assert_eq!(bounds(started), (f.c(3), Ongoing));
        assert_eq!(bounds(far), (f.c(3), Unknown));
        assert_eq!(bounds(here), (f.c(2), f.c(2)));
        assert_eq!(bounds(removed), (f.c(2), Ongoing));
        assert_eq!(bounds(apart), (f.c(4), Ongoing));
        assert_eq!(f.count(tx, &[f.chapters[1]]), [0, 1]);

        f.undo(tx, &change).unwrap();
        assert_eq!(rows(tx), before);
    })
}

// Nghiệm thu P-G71: 16b
#[test]
fn a_move_never_makes_a_whole_chapter_fact() {
    check(|tx, f| {
        let x = f.facts(tx);
        x.mark(WELL, f.c(1));
        let arm = x.mark(ARM, f.c(3)).fact_id;
        x.mark(HEALED, f.c(4));
        let before = rows(tx);
        let change = f.move_marks(tx, 3, 4);
        let gone: Vec<_> = change.groups[0]
            .rows
            .iter()
            .filter(|row| row.removed)
            .map(|row| row.row.fact_id)
            .collect();
        assert_eq!(gone, [arm]);
        assert_eq!(change.count(), 2);
        assert_eq!(x.chapters(f), sure([WELL, WELL, WELL, HEALED, HEALED]));
        // Lấy lại riêng hàng đã gỡ thì ra đúng khoảng cũ, không phải «trọn Chương 4».
        x.restore_fact(arm, 7).unwrap();
        assert_eq!(x.at(f.c(4)), val(HEALED));
        x.remove_fact(arm, 7).unwrap();
        f.undo(tx, &change).unwrap();
        assert_eq!(rows(tx), before);

        // Chuyển qua hẳn chỗ kết thúc: khoảng không phủ đâu nữa nên cũng được gỡ và nêu ra.
        let change = f.move_marks(tx, 3, 5);
        assert!(change.groups[0].rows.iter().any(|row| row.removed));
        f.undo(tx, &change).unwrap();
        assert_eq!(rows(tx), before);
    })
}

// Nghiệm thu P-G71: 16. Hồ sơ đã gộp đi để lại bản ghi trùng không hiện ở đâu: không đếm, không đụng.
#[test]
fn a_merged_profile_keeps_its_hidden_copies() {
    check(|tx, f| {
        let mut source = f.facts(tx);
        source.profile_id = f.old;
        source.seed(ARM, f.c(3), Ongoing);
        assert_eq!(f.count(tx, &[f.chapters[2]]), [0, 0]);
        assert_eq!(f.move_marks(tx, 3, 4).count(), 0);
        f.apart = true;
        assert_eq!(f.count(tx, &[f.chapters[2]]), [1, 0]);
    })
}

// Nghiệm thu P-G71: 16, đầu vào sai và tính năng tắt.
#[test]
fn a_move_needs_two_real_chapters() {
    check(|tx, f| {
        f.facts(tx).seed(ARM, f.c(3), Ongoing);
        fails(f.try_move(tx, OpId::new(), 3, 3), "input.invalid");
        recheck_cases::chapter_state(tx, f, 4, "archived");
        fails(f.try_move(tx, OpId::new(), 3, 4), "notfound.object");
        let unknown = ChapterId::new();
        for (from, to) in [(unknown, f.chapters[2]), (f.chapters[2], unknown)] {
            let op = OpId::new();
            fails(
                move_chapter_facts(tx, f, f, op, f.context, from, to, 6),
                "notfound.object",
            );
        }
        f.off = true;
        fails(f.try_move(tx, OpId::new(), 3, 5), "module.off");
        assert_eq!(events(tx), 0);
    })
}

// Nghiệm thu P-G71: 17. Cùng `op_id`: một kết quả, kể cả khi dữ liệu đã đổi tiếp; khác nội dung thì từ chối.
#[test]
fn a_resent_operation_returns_the_first_answer() {
    check(|tx, f| {
        let x = f.facts(tx);
        x.mark(WELL, f.c(1));
        let arm = x.mark(ARM, f.c(3)).fact_id;
        let [a, b, c] = std::array::from_fn(|_| OpId::new());

        let edit = x.start_edit(arm, ARM, f.c(3), f.c(4), true);
        let first = x.update_fact_with_neighbours(a, &edit, 6).unwrap();
        let after = rows(tx);
        assert_eq!(x.update_fact_with_neighbours(a, &edit, 7).unwrap(), first);
        let other = x.start_edit(arm, ARM, f.c(3), f.c(5), true);
        fails(
            x.update_fact_with_neighbours(a, &other, 7),
            "conflict.state",
        );
        fails(
            x.remove_fact_with_neighbours(a, arm, true, 7),
            "conflict.state",
        );
        assert_eq!(rows(tx), after);

        let moved = f.try_move(tx, b, 4, 5).unwrap();
        let after = rows(tx);
        assert_eq!(f.try_move(tx, b, 4, 5).unwrap(), moved);
        fails(f.try_move(tx, b, 4, 3), "conflict.state");
        assert_eq!(rows(tx), after);

        let gone = x.remove_fact_with_neighbours(c, arm, true, 8).unwrap();
        let after = rows(tx);
        let again = x.remove_fact_with_neighbours(c, arm, true, 9).unwrap();
        assert_eq!(again, gone);
        assert_eq!(rows(tx), after);
        // Đã gỡ từ trước: thành công, không có gì để hoàn tác.
        assert_eq!(x.drop_fact(arm, true).count(), 0);
        assert_eq!(events(tx), 3);

        // Hoàn tác không theo thứ tự thì bị từ chối và không ghi gì.
        fails(f.undo(tx, &first), "conflict.state");
        assert_eq!(rows(tx), after);
        for change in [&gone, &moved, &first] {
            f.undo(tx, change).unwrap();
        }
        assert_eq!(x.chapters(f), sure([WELL, WELL, ARM, ARM, ARM]));
    })
}

// Nghiệm thu P-G71: 17. Ngắt ở hàng thứ hai của mỗi lượt thì kho như chưa làm gì.
#[test]
fn an_interrupted_write_leaves_nothing() {
    with_story(|vault, _, f| {
        let arm = run_write(vault, |tx| {
            let x = f.facts(tx);
            x.seed(HURT, f.c(1), f.c(3));
            x.seed(WELL, f.c(1), f.c(3));
            Ok(x.seed(ARM, f.c(3), Ongoing))
        });
        let table = || run_write(vault, |tx| Ok((rows(tx), events(tx))));
        let before = table();
        let stop = |point, run: &dyn Fn(&Transaction) -> Result<FactsChange, AppError>| {
            let second = NonZeroUsize::new(2).unwrap();
            let (result, _) = with_breakpoints(&[(point, second)], || {
                vault.write(
                    crate::foundation::n1_vault::storage::DbFile::Workspace,
                    |tx| run(tx),
                )
            })
            .unwrap();
            assert!(is_breakpoint(&result.unwrap_err(), point));
        };
        const WRITE: &str = "m7.neighbours.write";
        stop(WRITE, &|tx| {
            let x = f.facts(tx);
            let edit = x.start_edit(arm, ARM, f.c(3), f.c(4), true);
            x.update_fact_with_neighbours(OpId::new(), &edit, 6)
        });
        stop(WRITE, &|tx| {
            f.facts(tx)
                .remove_fact_with_neighbours(OpId::new(), arm, true, 6)
        });
        stop(WRITE, &|tx| f.try_move(tx, OpId::new(), 3, 4));
        assert_eq!(table(), before);

        let change = run_write(vault, |tx| Ok(f.move_marks(tx, 3, 4)));
        let moved = table();
        stop("m7.neighbours.undo", &|tx| {
            undo_facts(tx, f, f, &change, 9).map(|()| change.clone())
        });
        assert_eq!(table(), moved);
    })
}

// Nghiệm thu P-G71: 13, 15 ở trường nhiều điều. Các điều chạy song song nên không kéo theo nhau.
#[test]
fn parallel_things_never_pull_each_other() {
    check(|tx, f| {
        f.set_many(tx, true);
        f.set_base(tx, "health", WELL);
        let x = f.health(tx);
        let arm = x.seed(ARM, f.c(1), f.c(3));
        let hurt = x.seed(HURT, f.c(3), Ongoing);
        let edit = x.start_edit(hurt, HURT, f.c(3), f.c(2), true);
        let preview = x.preview_update(&edit).unwrap();
        assert!(preview.neighbours.is_empty() && preview.overlapped.is_empty());
        assert_eq!(x.edit(&edit).count(), 1);
        assert_eq!(x.drop_fact(hurt, true).count(), 1);
        assert_eq!(x.at(f.c(4)), Status::Empty);
        // Giá trị chung của hồ sơ không phải điều đã gỡ nên vẫn được trả.
        assert_eq!(x.marks(f.c(4)), (true, Some(serde_json::json!("khỏe"))));
        assert_ne!(arm, hurt);
    })
}

// Nghiệm thu P-G71: 12, 12b qua đường ghi. Ghi lại từ Chương kế thì bản ghi của Chương đã cất hết ở đó.
#[test]
fn recording_after_an_archived_start_replaces_it() {
    check(|tx, f| {
        let x = f.facts(tx);
        x.mark(WELL, f.c(1));
        let arm = x.mark(ARM, f.c(3)).fact_id;
        recheck_cases::chapter_state(tx, f, 3, "archived");
        let uncertain = |b| x.read_at(b, Phase::During).unwrap().uncertain_fact_ids;
        assert_eq!(uncertain(f.c(4)), [arm]);
        let change = x.mark(ARM, f.c(4));
        assert_ne!(change.fact_id, arm);
        assert_eq!(change.rows[0].after, snap(ARM, f.c(3), f.c(4)));
        assert_eq!(x.at(f.c(4)), val(ARM));
        assert!(uncertain(f.c(4)).is_empty() && uncertain(f.c(5)).is_empty());
        assert_eq!(x.conflicts(f), 0);
        recheck_cases::chapter_state(tx, f, 3, "active");
        assert_eq!(x.chapters(f), sure([WELL, WELL, ARM, ARM, ARM]));

        // Ghi từ trước chỗ đó thì khoảng mới dừng ở đầu của bản ghi đã cất, không đè lên nó.
        x.undo_record(&change, 7).unwrap();
        recheck_cases::chapter_state(tx, f, 3, "archived");
        let change = x.mark(HURT, f.c(2));
        assert_eq!(change.rows[1].after, snap(HURT, f.c(2), f.c(3)));
        assert_eq!(x.at(f.c(4)), val(ARM));
        assert_eq!(x.conflicts(f), 0);
    })
}

// Nghiệm thu P-G71: 12. Hai Chương liền nhau cùng ở Lưu trữ vẫn theo thứ tự cũ.
#[test]
fn archived_neighbours_keep_their_order() {
    check(|tx, f| {
        let x = f.facts(tx);
        x.mark(WELL, f.c(1));
        let arm = x.mark(ARM, f.c(3)).fact_id;
        let healed = x.mark(HEALED, f.c(4)).fact_id;
        for n in [3, 4] {
            recheck_cases::chapter_state(tx, f, n, "archived");
        }
        assert_eq!(x.at(f.c(2)), val(WELL));
        let reading = x.read_at(f.c(5), Phase::During).unwrap();
        assert_eq!(reading.state.status, val(HEALED));
        assert_eq!(reading.uncertain_fact_ids, [healed]);
        assert_eq!(x.conflicts(f), 0);
        // Gỡ «gãy tay» có kéo dài: «khỏe» chạy tới Chương 4 đã cất, không chạy qua nó.
        let change = x.drop_fact(arm, true);
        assert_eq!(
            change.groups[0].rows[0].row.after,
            snap(WELL, f.c(1), f.c(4))
        );
        assert_eq!(x.at(f.c(5)), val(HEALED));
    })
}
