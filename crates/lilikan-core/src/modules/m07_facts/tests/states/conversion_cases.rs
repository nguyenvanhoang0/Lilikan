//! Nghiệm thu P-G79: đổi qua lại «chỉ trong Chương này» và «còn tiếp diễn» sau khi đã ghi.
use super::neighbour_cases::{events, fails, snap};
use super::*;
use crate::common::breakpoint::{is_breakpoint, with_breakpoints};
use std::num::NonZeroUsize;

const DEAD: &str = r#""đã chết""#;
const ALIVE: &str = r#""còn sống""#;
const LOST: &str = r#""mất tích""#;

fn sure(values: [&str; 5]) -> [Status; 5] {
    values.map(|v| if v.is_empty() { Status::Empty } else { val(v) })
}

impl Facts<'_, '_> {
    /// Hiện trạng của một bản ghi, như màn vừa đọc.
    fn seen(&self, id: Uuid) -> FactSnapshot {
        let v = self.view(false).unwrap();
        let fact = self.find(&v, id).unwrap().unwrap();
        snap(&fact.value.to_string(), fact.start, fact.end)
    }
    fn conversion(&self, id: Uuid, start: Bound, end: Bound, extend_previous: bool) -> FactEdit {
        let seen = self.seen(id);
        FactEdit {
            fact_id: id,
            value: seen.value.clone(),
            seen,
            start,
            end,
            with_neighbour: false,
            extend_previous,
        }
    }
    fn convert(&self, edit: &FactEdit) -> FactsChange {
        self.update_fact_with_neighbours(OpId::new(), edit, 6)
            .unwrap()
    }
}

/// Đoạn trống mà xem trước nêu, theo chỉ số đơn vị kể.
fn emptied(preview: &UpdatePreview) -> Vec<(u64, u64)> {
    let spans = preview.emptied.iter();
    spans
        .map(|s| (s.from.index.get(), s.to.index.get()))
        .collect()
}

// Nghiệm thu P-G79: 3
#[test]
fn a_lasting_value_becomes_only_here() {
    check(|tx, f| {
        let x = f.facts(tx);
        let dead = x.mark(DEAD, f.c(2)).fact_id;
        let alive = x.mark(ALIVE, f.c(3)).fact_id;
        assert_eq!(x.chapters(f), sure(["", DEAD, ALIVE, ALIVE, ALIVE]));
        let before = rows(tx);

        let edit = x.conversion(alive, f.c(3), f.c(3), true);
        let preview = x.preview_update(&edit).unwrap();
        assert_eq!(rows(tx), before, "a preview writes nothing");
        assert_eq!(preview.neighbours.len(), 1);
        assert_eq!(preview.neighbours[0].fact_id, dead);
        assert_eq!(preview.neighbours[0].after, snap(DEAD, f.c(2), Ongoing));
        assert!(preview.overlapped.is_empty() && preview.emptied.is_empty());

        let change = x.convert(&edit);
        assert_eq!(change.count(), 2);
        assert_eq!(x.chapters(f), sure(["", DEAD, ALIVE, DEAD, DEAD]));
        assert_eq!(x.conflicts(f), 0);
        f.undo(tx, &change).unwrap();
        assert_eq!(rows(tx), before);

        // Có bản ghi kế thì «đã chết» dừng ở đó.
        x.mark(LOST, f.c(5));
        x.convert(&x.conversion(alive, f.c(3), f.c(3), true));
        assert_eq!(x.chapters(f), sure(["", DEAD, ALIVE, DEAD, LOST]));
        assert_eq!(x.conflicts(f), 0);
    })
}

// Nghiệm thu P-G79: 3, ca kề. Mốc đầu là cảnh, và «chỉ trong» một Chương khác Chương đang có mốc đầu.
#[test]
fn the_old_start_decides_what_runs_on() {
    for (from, to) in [(Ok(2), 2), (Err(2), 2), (Ok(3), 5), (Ok(3), 1)] {
        check(|tx, f| {
            let x = f.facts(tx);
            x.mark(DEAD, f.c(1));
            let from = from.map_or_else(|scene| f.s(scene), |chapter| f.c(chapter));
            let alive = x.mark(ALIVE, from).fact_id;
            let before = rows(tx);
            let change = x.convert(&x.conversion(alive, f.c(to), f.c(to), true));
            let read = std::array::from_fn(|i| if i + 1 == to { ALIVE } else { DEAD });
            assert_eq!(x.chapters(f), sure(read), "only in {to}");
            assert_eq!(x.conflicts(f), 0);
            f.undo(tx, &change).unwrap();
            assert_eq!(rows(tx), before);
        })
    }
}

// Nghiệm thu P-G79: 5
#[test]
fn a_gap_left_by_the_conversion_is_announced() {
    check(|tx, f| {
        let x = f.facts(tx);
        x.mark(DEAD, f.c(2));
        let alive = x.mark(ALIVE, f.c(3)).fact_id;
        x.seed(LOST, f.c(5), f.c(5));
        let before = rows(tx);
        let edit = x.conversion(alive, f.c(3), f.c(3), false);
        let preview = x.preview_update(&edit).unwrap();
        assert!(preview.neighbours.is_empty());
        // Chương 4 là đơn vị 5; Chương 5 còn «mất tích» nên không trống.
        assert_eq!(emptied(&preview), [(5, 5)]);
        assert_eq!(preview.emptied[0].from.chapter_id, Some(f.chapter(4)));
        let change = x.convert(&edit);
        assert_eq!(change.count(), 1);
        assert_eq!(x.chapters(f), sure(["", DEAD, ALIVE, "", LOST]));
        f.undo(tx, &change).unwrap();
        assert_eq!(rows(tx), before);
    })
}

// Nghiệm thu P-G79: 4
#[test]
fn an_only_here_value_becomes_lasting() {
    for next in [false, true] {
        check(|tx, f| {
            let x = f.facts(tx);
            x.mark(DEAD, f.c(2));
            let last = if next {
                x.mark(LOST, f.c(5));
                LOST
            } else {
                ALIVE
            };
            let alive = x.seed(ALIVE, f.c(3), f.c(3));
            let before = rows(tx);
            let edit = x.conversion(alive, f.c(3), Ongoing, false);
            let preview = x.preview_update(&edit).unwrap();
            assert_eq!(preview.neighbours.len(), 1);
            assert_eq!(preview.neighbours[0].after, snap(DEAD, f.c(2), f.c(3)));
            assert!(preview.overlapped.is_empty() && preview.emptied.is_empty());
            let change = x.convert(&edit);
            assert_eq!(x.chapters(f), sure(["", DEAD, ALIVE, ALIVE, last]));
            assert_eq!(x.conflicts(f), 0);

            // Cùng kết quả với «Ghi từ Chương này».
            let converted = x.chapters(f);
            f.undo(tx, &change).unwrap();
            assert_eq!(rows(tx), before);
            x.remove_fact(alive, 7).unwrap();
            x.mark(ALIVE, f.c(3));
            assert_eq!(x.chapters(f), converted);
        })
    }
}

// Nghiệm thu P-G79: 4, ca kề. Đã có bản ghi bắt đầu đúng ở Chương đó: như «Ghi từ Chương này», điều mới
// thay nó, nên nó được gỡ trong cùng lượt và lấy lại được bằng Hoàn tác.
#[test]
fn a_lasting_value_replaces_the_one_with_the_same_start() {
    check(|tx, f| {
        let x = f.facts(tx);
        x.mark(LOST, f.c(1));
        let dead = x.mark(DEAD, f.c(3)).fact_id;
        let alive = x.seed(ALIVE, f.c(3), f.c(3));
        let before = rows(tx);
        let edit = x.conversion(alive, f.c(3), Ongoing, false);
        let preview = x.preview_update(&edit).unwrap();
        assert_eq!(
            preview
                .replaced
                .iter()
                .map(|o| o.fact_id)
                .collect::<Vec<_>>(),
            [dead]
        );
        assert!(preview.overlapped.is_empty());
        let change = x.convert(&edit);
        assert_eq!(x.chapters(f), sure([LOST, LOST, ALIVE, ALIVE, ALIVE]));
        assert_eq!(x.conflicts(f), 0);
        // Không phải tác giả gỡ nên không để lại dấu «trống do gỡ».
        x.update_fact(alive, &x.seen(alive), ALIVE, f.c(3), f.c(4), 7)
            .unwrap();
        assert!(!x.read_at(f.c(4), Phase::During).unwrap().empty_after_remove);
        x.update_fact(alive, &x.seen(alive), ALIVE, f.c(3), Ongoing, 7)
            .unwrap();
        f.undo(tx, &change).unwrap();
        assert_eq!(rows(tx), before);

        // Hai bản ghi cùng bắt đầu ở đó: từ chối như «Ghi từ Chương này», giữ căn cứ.
        x.seed(LOST, f.c(3), Ongoing);
        let before = rows(tx);
        let edit = x.conversion(alive, f.c(3), Ongoing, false);
        fails(x.preview_update(&edit), "input.invalid");
        fails(
            x.update_fact_with_neighbours(OpId::new(), &edit, 8),
            "input.invalid",
        );
        assert_eq!(rows(tx), before);
    })
}

// Nghiệm thu P-G79: 4, ca kề. Chương đang ở Lưu trữ vẫn đổi được, đúng cả sau khi khôi phục.
#[test]
fn an_archived_chapter_can_be_converted() {
    check(|tx, f| {
        let x = f.facts(tx);
        x.mark(DEAD, f.c(1));
        let alive = x.seed(ALIVE, f.c(3), f.c(3));
        recheck_cases::chapter_state(tx, f, 3, "archived");
        let before = rows(tx);
        let change = x.convert(&x.conversion(alive, f.c(3), Ongoing, false));
        assert_eq!(
            [2, 4, 5].map(|n| x.at(f.c(n))),
            [DEAD, ALIVE, ALIVE].map(val)
        );
        assert_eq!(x.conflicts(f), 0);
        recheck_cases::chapter_state(tx, f, 3, "active");
        assert_eq!(x.chapters(f), sure([DEAD, DEAD, ALIVE, ALIVE, ALIVE]));
        f.undo(tx, &change).unwrap();
        assert_eq!(rows(tx), before);
    })
}

// Nghiệm thu P-G79: 6
#[test]
fn a_conversion_moves_one_thing_only() {
    check(|tx, f| {
        f.set_many(tx, true);
        let x = f.health(tx);
        let items = |n| -> Vec<Value> {
            let items = x.read_at(f.c(n), Phase::During).unwrap().items.unwrap();
            items.into_iter().map(|item| item.value).collect()
        };
        let [dead, alive, lost] =
            [DEAD, ALIVE, LOST].map(|v| serde_json::json!(v.trim_matches('"')));
        x.seed(DEAD, f.c(1), f.c(3));
        x.seed(LOST, f.c(2), Ongoing);
        let changed = x.seed(ALIVE, f.c(3), Ongoing);
        let before = rows(tx);
        let change = x.convert(&x.conversion(changed, f.c(3), f.c(3), true));
        assert_eq!(change.count(), 1);
        assert_eq!(items(2), [dead, lost.clone()]);
        assert_eq!(items(3), [lost.clone(), alive.clone()]);
        assert_eq!(items(4), std::slice::from_ref(&lost));

        let back = x.convert(&x.conversion(changed, f.c(3), Ongoing, false));
        assert_eq!(back.count(), 1);
        assert_eq!(items(5), [lost, alive]);
        assert_eq!(rows(tx), before);
        f.undo(tx, &back).unwrap();
        f.undo(tx, &change).unwrap();
        assert_eq!(rows(tx), before);
    })
}

// Nghiệm thu P-G79: 9. Gửi lại cùng `op_id`: một kết quả, kể cả khi dữ liệu đã đổi tiếp.
#[test]
fn a_resent_conversion_returns_the_first_answer() {
    check(|tx, f| {
        let x = f.facts(tx);
        x.mark(DEAD, f.c(1));
        let alive = x.mark(ALIVE, f.c(3)).fact_id;
        let [first, second] = [OpId::new(), OpId::new()];
        let edit = x.conversion(alive, f.c(3), f.c(3), true);
        let change = x.update_fact_with_neighbours(first, &edit, 6).unwrap();
        let back = x.conversion(alive, f.c(3), Ongoing, false);
        let back_change = x.update_fact_with_neighbours(second, &back, 7).unwrap();
        let after = rows(tx);
        for (op, edit, expected) in [(first, &edit, &change), (second, &back, &back_change)] {
            let again = x.update_fact_with_neighbours(op, edit, 8).unwrap();
            assert_eq!(&again, expected);
        }
        let other = FactEdit {
            extend_previous: false,
            ..edit
        };
        fails(
            x.update_fact_with_neighbours(first, &other, 8),
            "conflict.state",
        );
        assert_eq!(rows(tx), after);
        assert_eq!(events(tx), 2);
    })
}

// Nghiệm thu P-G79: 3, «giữa lượt ghi». Kho như chưa làm gì.
#[test]
fn an_interrupted_conversion_leaves_nothing() {
    with_story(|vault, _, f| {
        let (alive, here) = run_write(vault, |tx| {
            let x = f.facts(tx);
            x.mark(DEAD, f.c(1));
            let alive = x.mark(ALIVE, f.c(3)).fact_id;
            Ok((alive, x.seed(LOST, f.c(4), f.c(4))))
        });
        let table = || run_write(vault, |tx| Ok((rows(tx), events(tx))));
        let before = table();
        for (id, chapter, end) in [(alive, 3, f.c(3)), (here, 4, Ongoing)] {
            let first = NonZeroUsize::new(1).unwrap();
            let point = "m7.neighbours.write";
            let (result, _) = with_breakpoints(&[(point, first)], || {
                vault.write(
                    crate::foundation::n1_vault::storage::DbFile::Workspace,
                    |tx| {
                        let x = f.facts(tx);
                        let edit = x.conversion(id, f.c(chapter), end, true);
                        x.update_fact_with_neighbours(OpId::new(), &edit, 6)
                    },
                )
            })
            .unwrap();
            assert!(is_breakpoint(&result.unwrap_err(), point));
            assert_eq!(table(), before);
        }
    })
}
