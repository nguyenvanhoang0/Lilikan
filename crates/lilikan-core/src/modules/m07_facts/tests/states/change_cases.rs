//! Nghiệm thu P-K06: sửa một bản ghi và hoàn tác đúng một lượt ghi.
use super::*;
use crate::contracts::profile_merge::{ProfileMerge, ProfileMergeHook};
use rusqlite::types::Value as Cell;

const RIVER: &str = r#""Nhà ven sông""#;
const MARKET: &str = r#""Chợ Đêm""#;
const FLOATING: &str = r#""Chợ Nổi""#;

fn snap(value: &str, start: Bound, end: Bound) -> FactSnapshot {
    FactSnapshot {
        value: value.into(),
        start,
        end,
    }
}
fn state_conflict<T: std::fmt::Debug>(result: Result<T, AppError>) {
    assert_eq!(result.unwrap_err().code, "conflict.state");
}
fn row(tx: &Transaction, id: Uuid) -> Vec<Cell> {
    let key = Cell::Blob(id.as_bytes().to_vec());
    rows(tx).into_iter().find(|r| r[0] == key).unwrap()
}
fn reviews(tx: &Transaction) -> Vec<(String, String)> {
    tx.prepare("SELECT state, json_extract(payload,'$.reason') FROM review_queue WHERE source_part='m07_moc'")
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

impl Facts<'_, '_> {
    fn from(&self, value: &str, start: Bound) -> FactChange {
        self.record_from(OpId::new(), value, start, 5).unwrap()
    }
    // Màn giữ thay đổi dưới dạng JSON nên mọi ca đều đi qua JSON.
    fn undo(&self, change: &FactChange) -> Result<(), AppError> {
        let json = serde_json::to_string(change).unwrap();
        let read: FactChange = serde_json::from_str(&json).unwrap();
        assert_eq!(&read, change);
        self.undo_record(&read, 9)
    }
    fn at_chapters(&self, f: &Fixture) -> [Status; 5] {
        std::array::from_fn(|i| self.at(f.c(i + 1)))
    }
}

// Chạy rồi bỏ mọi thay đổi, để thử nhiều nhánh từ cùng một trạng thái.
fn trial(tx: &Transaction, run: impl FnOnce()) {
    tx.execute_batch("SAVEPOINT trial").unwrap();
    run();
    tx.execute_batch("ROLLBACK TO trial; RELEASE trial")
        .unwrap();
}

// Nghiệm thu P-K06: 1. Chương 4, 5 đóng vai Chương 12, 13.
#[test]
fn undo_extends_the_previous_fact_and_update_touches_one_row() {
    check(|tx, f| {
        let x = f.facts(tx);
        let river = x.from(RIVER, f.c(1)).fact_id;
        let before = rows(tx);
        let change = x.from(MARKET, f.c(4));
        let split = [RIVER, RIVER, RIVER, MARKET, MARKET].map(val);
        assert_eq!(x.at_chapters(f), split);
        x.undo(&change).unwrap();
        assert_eq!(x.at_chapters(f), [RIVER; 5].map(val));
        assert_eq!(live_rows(tx), before);
        // Hàng mới chỉ bị đánh dấu gỡ.
        assert_eq!(
            removal(&row(tx, change.fact_id)),
            [&Cell::Integer(9), &Cell::Text("undo".into())]
        );

        let market = x.from(MARKET, f.c(4)).fact_id;
        let [river_row, market_row] = [river, market].map(|id| row(tx, id));
        let seen = snap(MARKET, f.c(4), Ongoing);
        let change = x
            .update_fact(market, &seen, FLOATING, f.c(5), Ongoing, 6)
            .unwrap();
        assert_eq!(change.fact_id, market);
        assert_eq!(
            change.rows,
            [RowChange {
                fact_id: market,
                before: Some(seen),
                after: snap(FLOATING, f.c(5), Ongoing),
            }]
        );
        let [a, b, c] = [val(RIVER), val(RIVER), val(RIVER)];
        assert_eq!(x.at_chapters(f), [a, b, c, Status::Empty, val(FLOATING)]);
        assert_eq!(row(tx, river), river_row);
        // Chỉ giá trị (cột 5) và Chương đầu (cột 7) đổi; giờ tạo, căn cứ giữ nguyên.
        let changed: Vec<_> = row(tx, market)
            .into_iter()
            .zip(market_row)
            .enumerate()
            .filter_map(|(i, (new, old))| (new != old).then_some(i))
            .collect();
        assert_eq!(changed, [5, 7]);
    })
}

// Nghiệm thu P-K06: 2, 3, 4. Hoàn tác trả nguyên từng cột của mọi hàng đã đụng.
#[test]
fn undo_restores_every_touched_row() {
    check(|tx, f| {
        let x = f.facts(tx);
        // Giữ nguyên cả cách viết JSON cũ.
        let spaced = r#"{ "v": "buôn ghe", "t": "text" }"#;
        type Seeds = Vec<(&'static str, Bound, Bound)>;
        let cases: [(Seeds, Bound, usize, Status); 4] = [
            // Giữa hai bản ghi.
            (
                vec![(A, f.c(1), f.c(4)), (B, f.c(4), Ongoing)],
                f.c(3),
                2,
                val(MARKET),
            ),
            // Trùng đầu.
            (vec![(spaced, f.c(3), Ongoing)], f.c(3), 1, val(MARKET)),
            // Hai bản ghi cùng phủ mốc, cuối khác nhau.
            (
                vec![(A, f.c(1), Ongoing), (B, f.s(1), f.c(5))],
                f.c(3),
                3,
                val(MARKET),
            ),
            // Vừa trùng đầu vừa cắt.
            (
                vec![(A, f.c(1), f.c(5)), (B, f.c(3), f.c(4))],
                f.c(3),
                2,
                val(MARKET),
            ),
        ];
        for (seeds, at, touched, now) in cases {
            trial(tx, || {
                for (value, start, end) in &seeds {
                    x.seed(value, *start, *end);
                }
                let before = rows(tx);
                let change = x.from(MARKET, at);
                assert_eq!(x.at(at), now);
                assert_eq!(change.rows.len(), touched);
                x.undo(&change).unwrap();
                assert_eq!(live_rows(tx), before);
            })
        }
    })
}

// Nghiệm thu P-K06: 5
#[test]
fn undo_refuses_after_a_later_edit() {
    check(|tx, f| {
        let x = f.facts(tx);
        let river = x.from(RIVER, f.c(1)).fact_id;
        let change = x.from(MARKET, f.c(4));
        let market = change.fact_id;
        let refused = |edit: &dyn Fn()| {
            trial(tx, || {
                edit();
                let before = rows(tx);
                state_conflict(x.undo(&change));
                assert_eq!(rows(tx), before);
            })
        };
        let edit = |id, seen: FactSnapshot, value: &str, start, end| {
            let changed = x.update_fact(id, &seen, value, start, end, 6).unwrap();
            assert_eq!(changed.rows.len(), 1);
        };
        let new = || snap(MARKET, f.c(4), Ongoing);
        let cut = || snap(RIVER, f.c(1), f.c(4));
        refused(&|| x.remove_fact(market, 6).unwrap());
        refused(&|| x.remove_fact(river, 6).unwrap());
        refused(&|| edit(market, new(), FLOATING, f.c(4), Ongoing));
        refused(&|| edit(market, new(), MARKET, f.c(5), Ongoing));
        refused(&|| edit(market, new(), MARKET, f.c(4), f.c(5)));
        refused(&|| edit(river, cut(), A, f.c(1), f.c(4)));
        // Một hàng đã về như cũ, hàng kia chưa.
        refused(&|| edit(river, cut(), RIVER, f.c(1), Ongoing));
        refused(&|| {
            x.from(A, f.c(5));
        });
        // Sửa rồi trả lại đúng như lúc vừa ghi thì hoàn tác được.
        trial(tx, || {
            x.remove_fact(market, 6).unwrap();
            x.restore_fact(market, 7).unwrap();
            x.undo(&change).unwrap();
            assert_eq!(x.at(f.c(5)), val(RIVER));
        });
    })
}

// Nghiệm thu P-K06: 6
#[test]
fn repeated_undo_writes_once() {
    check(|tx, f| {
        let x = f.facts(tx);
        let alone = x.from(RIVER, f.c(1));
        trial(tx, || {
            // Giờ gỡ của tác giả giữ nguyên, không bị lượt hoàn tác ghi lại.
            x.remove_fact(alone.fact_id, 6).unwrap();
            let before = rows(tx);
            x.undo(&alone).unwrap();
            assert_eq!(rows(tx), before);
        });
        trial(tx, || {
            // Sửa rồi mới gỡ thì không còn là hàng của lượt ghi.
            let seen = snap(RIVER, f.c(1), Ongoing);
            x.update_fact(alone.fact_id, &seen, A, f.c(1), Ongoing, 6)
                .unwrap();
            x.remove_fact(alone.fact_id, 7).unwrap();
            state_conflict(x.undo(&alone));
        });
        let change = x.from(MARKET, f.c(4));
        x.undo(&change).unwrap();
        let before = rows(tx);
        x.undo_record(&change, 10).unwrap();
        assert_eq!(rows(tx), before);
        // Trùng đầu: không hàng nào bị gỡ.
        let change = x.from(A, f.c(1));
        for _ in 0..2 {
            x.undo(&change).unwrap();
            assert_eq!(rows(tx), before);
        }
    })
}

// Nghiệm thu P-K06: 7
#[test]
fn update_rejects_bad_input() {
    check(|tx, f| {
        let x = f.facts(tx);
        let seen = snap(A, f.c(3), f.c(4));
        let id = x.seed(A, f.c(3), f.c(4));
        let before = rows(tx);
        let update =
            |value: &str, start, end| x.update_fact(id, &seen, value, start, end, 6).unwrap_err();
        for (start, end) in [
            (f.c(3), f.c(3)),
            (f.c(4), f.c(4)),
            (f.c(5), f.c(4)),
            (f.c(3), f.c(1)),
        ] {
            assert_eq!(update(A, start, end), invalid("end", "end_not_after_start"));
        }
        for value in ["{", "[]", r#"{"t":"number","v":"2"}"#] {
            assert_eq!(update(value, f.c(3), f.c(4)), invalid("value", "invalid"));
        }
        let lost = Chapter(ChapterId::new());
        assert_eq!(update(A, lost, f.c(4)), missing());
        assert_eq!(update(A, f.c(3), lost), missing());
        assert_eq!(update(A, Ongoing, f.c(4)), invalid("start", "invalid"));
        assert_eq!(
            update(A, f.c(3), World),
            invalid("end", "mode_not_supported")
        );
        assert_eq!(rows(tx), before);
        x.update_fact(id, &seen, A, Unknown, Unknown, 6).unwrap();
        assert_eq!(x.at(f.c(3)), Status::Undetermined("uncertain_boundary"));
    })
}

// Nghiệm thu P-K06: 8
#[test]
fn update_over_another_fact_needs_review() {
    check(|tx, f| {
        let x = f.facts(tx);
        let river = x.seed(RIVER, f.c(1), f.c(4));
        let market = x.seed(MARKET, f.c(4), Ongoing);
        let before = row(tx, river);
        let seen = snap(MARKET, f.c(4), Ongoing);
        x.update_fact(market, &seen, MARKET, f.c(3), Ongoing, 6)
            .unwrap();
        assert_eq!(x.at(f.c(3)), Status::Conflict);
        assert_eq!(x.at(f.c(4)), val(MARKET));
        assert_eq!(row(tx, river), before);
    })
}

// Nghiệm thu P-K06: 9, 19 và Bất biến 5
#[test]
fn update_checks_what_the_author_saw() {
    check(|tx, f| {
        let x = f.facts(tx);
        let id = x.seed(r#"{"t":"text","v":"buôn ghe"}"#, f.c(3), f.c(5));
        let before = rows(tx);
        let update = |seen: &FactSnapshot| x.update_fact(id, seen, FLOATING, f.c(4), f.c(5), 6);
        for seen in [
            snap(A, f.c(3), f.c(5)),
            snap(r#"{"t":"text","v":"buôn ghe"}"#, f.c(1), f.c(5)),
            snap(r#"{"t":"text","v":"buôn ghe"}"#, f.c(3), Ongoing),
            snap("{", f.c(3), f.c(5)),
        ] {
            assert_eq!(update(&seen).unwrap_err().code, "conflict.stale");
        }
        assert_eq!(rows(tx), before);
        // Cùng giá trị nhưng khác thứ tự khóa vẫn là đã xem đúng.
        let seen = snap(r#"{"v":"buôn ghe","t":"text"}"#, f.c(3), f.c(5));
        let change = update(&seen).unwrap();
        let after = rows(tx);
        assert_ne!(after, before);
        // Gửi lại: đã đúng giá trị và biên mới.
        let again = update(&seen).unwrap();
        assert_eq!((again.fact_id, again.rows), (id, vec![]));
        assert_eq!(rows(tx), after);
        for _ in 0..2 {
            x.undo(&change).unwrap();
            assert_eq!(rows(tx), before);
        }
        x.remove_fact(id, 7).unwrap();
        state_conflict(update(&seen));
        state_conflict(x.undo(&change));
    })
}

// Nghiệm thu P-K06: 10
#[test]
fn undo_follows_ids_after_a_move() {
    with_story(|vault, story, f| {
        let (before, change) = run_write(vault, |tx| {
            let x = f.facts(tx);
            x.from(RIVER, f.c(1));
            Ok((rows(tx), x.from(MARKET, f.c(4))))
        });
        let req = LibChapterMoveReq {
            op_id: OpId::new(),
            story_id: story,
            context_id: Some(f.context),
            chapter_id: f.chapters[3],
            volume_id: None,
            before_chapter_id: Some(f.chapters[1]),
        };
        lib_chapter_move(vault, req, 6).unwrap();
        run_write(vault, |tx| {
            let x = f.facts(tx);
            assert_eq!(x.at(f.c(3)), val(MARKET));
            x.undo(&change).unwrap();
            assert_eq!(live_rows(tx), before);
            assert_eq!(x.at_chapters(f), [RIVER; 5].map(val));
            Ok(())
        })
    })
}

// Nghiệm thu P-K06: 11. `old` gộp vào `profile` bằng điểm nối thật của M7.
#[test]
fn undo_checks_the_profile_after_a_merge() {
    // (hồ sơ ghi là bên bị gộp, giá trị và đầu bản ghi của bên kia, hoàn tác được)
    for (from_source, value, start, allowed) in [
        (true, MARKET, 4, false),
        (true, B, 1, false),
        (false, MARKET, 4, true),
        (false, A, 5, false),
    ] {
        with_story(|vault, story, f| {
            f.apart = true;
            run_write(vault, |tx| {
                let mut x = f.facts(tx);
                let mut other = f.facts(tx);
                let writer = if from_source { &mut x } else { &mut other };
                writer.profile_id = f.old;
                other.seed(value, f.c(start), Ongoing);
                let change = x.from(MARKET, f.c(4));
                assert_eq!(change.profile_id, x.profile_id);
                let op = ProfileMerge {
                    op_id: OpId::new(),
                    scope_id: story.0,
                    source: f.old,
                    destination: f.profile,
                    now: 6,
                };
                FactsMerge(f, f).merge(tx, &op).unwrap();
                f.apart = false;
                let mut x = f.facts(tx);
                if from_source {
                    x.profile_id = f.old;
                }
                let before = rows(tx);
                if allowed {
                    x.undo(&change).unwrap();
                    assert_eq!(
                        removal(&row(tx, change.fact_id)),
                        [&Cell::Integer(9), &Cell::Text("undo".into())]
                    );
                } else {
                    state_conflict(x.undo(&change));
                    assert_eq!(rows(tx), before);
                }
                Ok(())
            })
        })
    }
}

// Nghiệm thu P-K06: 11, ca kề. Khác thuộc tính hoặc nhánh thì không hoàn tác.
#[test]
fn undo_stays_in_its_own_scope() {
    check(|tx, f| {
        let mut x = f.facts(tx);
        let change = x.from(RIVER, f.c(1));
        let before = rows(tx);
        let other = FactChange {
            context_id: ContextId::new(),
            ..change.clone()
        };
        state_conflict(x.undo(&other));
        x.attribute_code = "other";
        state_conflict(x.undo(&change));
        assert_eq!(rows(tx), before);
    })
}

// Nghiệm thu P-K06: 12
#[test]
fn changes_need_the_feature() {
    check(|tx, f| {
        let x = f.facts(tx);
        let change = x.from(RIVER, f.c(1));
        tx.execute(
            "UPDATE feature_overrides SET enabled=0 WHERE feature_key='wiki.time'",
            [],
        )
        .unwrap();
        let before = rows(tx);
        let off = AppError::new("module.off").with_detail("wiki.time");
        let seen = snap(RIVER, f.c(1), Ongoing);
        assert_eq!(x.undo(&change).unwrap_err(), off);
        assert_eq!(
            x.update_fact(change.fact_id, &seen, A, f.c(1), Ongoing, 6)
                .unwrap_err(),
            off
        );
        assert_eq!(rows(tx), before);
    })
}

// Nghiệm thu P-K06: 13. Dời Chương 3 ra sau Chương 5 để khoảng [3, 4) bị đảo.
#[test]
fn changes_settle_only_open_reviews() {
    with_story(|vault, story, f| {
        let id = run_write(vault, |tx| {
            let x = f.facts(tx);
            x.seed(B, f.c(1), f.c(3));
            Ok(x.seed(A, f.c(3), f.c(4)))
        });
        let req = LibChapterMoveReq {
            op_id: OpId::new(),
            story_id: story,
            context_id: Some(f.context),
            chapter_id: f.chapters[2],
            volume_id: None,
            before_chapter_id: None,
        };
        lib_chapter_move_with_hooks(vault, req, 6, &[&FactsShift(f, f)]).unwrap();
        run_write(vault, |tx| {
            let x = f.facts(tx);
            let job = |state: &str, reason: &str| vec![(state.to_string(), reason.to_string())];
            let seen = snap(A, f.c(3), f.c(4));
            assert_eq!(reviews(tx), job("open", "empty_range"));
            trial(tx, || {
                let change = x.update_fact(id, &seen, A, f.c(3), Ongoing, 7).unwrap();
                assert_eq!(reviews(tx), job("done", "empty_range"));
                // Hoàn tác đưa lý do trở lại nhưng việc đã đóng không mở lại.
                x.undo(&change).unwrap();
                assert_eq!(reviews(tx), job("done", "empty_range"));
            });
            // Sửa thành chồng lên bản ghi B: việc đang có đổi lý do, B không có việc mới.
            let change = x.update_fact(id, &seen, A, f.c(1), f.c(4), 7).unwrap();
            assert_eq!(x.at(f.c(1)), Status::Conflict);
            assert_eq!(reviews(tx), job("open", "conflict"));
            x.undo(&change).unwrap();
            assert_eq!(reviews(tx), job("open", "empty_range"));
            Ok(())
        })
    })
}

// Nghiệm thu P-K06: 14
#[test]
fn replayed_records_write_once() {
    check(|tx, f| {
        let x = f.facts(tx);
        let [span, from] = [OpId::new(), OpId::new()];
        let river = r#"{"t":"text","v":"Nhà ven sông"}"#;
        let first = x.record_span(span, river, f.c(1), f.c(3), 1).unwrap();
        assert_eq!(first.fact_id, span.0);
        let second = x.record_from(from, MARKET, f.c(3), 2).unwrap();
        assert_eq!(second.fact_id, from.0);
        // Lượt sau cắt bản ghi: gửi lại lượt trước vẫn nhận ra và không cắt lại.
        x.from(A, f.c(5));
        x.seed(B, f.s(2), f.c(4));
        let before = rows(tx);
        let river = r#"{"v":"Nhà ven sông","t":"text"}"#;
        for (id, again) in [
            (span, x.record_span(span, river, f.c(1), f.c(3), 7)),
            (from, x.record_from(from, MARKET, f.c(3), 7)),
        ] {
            let again = again.unwrap();
            assert_eq!((again.fact_id, again.rows), (id.0, vec![]));
        }
        assert_eq!(rows(tx), before);
        let mut other = f.facts(tx);
        other.attribute_code = "other";
        for different in [
            x.record_span(span, A, f.c(1), f.c(3), 7),
            x.record_span(span, river, f.s(1), f.c(3), 7),
            x.record_span(span, river, f.c(1), f.c(4), 7),
            x.record_from(from, A, f.c(3), 7),
            x.record_from(from, MARKET, f.c(4), 7),
            other.record_span(span, river, f.c(1), f.c(3), 7),
            other.record_from(from, MARKET, f.c(3), 7),
        ] {
            state_conflict(different);
        }
        assert_eq!(rows(tx), before);
        x.remove_fact(span.0, 8).unwrap();
        state_conflict(x.record_span(span, river, f.c(1), f.c(3), 9));
    })
}

// Nghiệm thu P-K06: 14, ca kề. Mốc đã mất sau lượt đầu thì gửi lại vẫn nhận ra.
#[test]
fn replay_survives_a_lost_boundary() {
    check(|tx, f| {
        let op = OpId::new();
        f.facts(tx).record_from(op, A, f.s(2), 1).unwrap();
        f.deleted = true;
        let again = f.facts(tx).record_from(op, A, f.s(2), 2).unwrap();
        assert_eq!((again.fact_id, again.rows), (op.0, vec![]));
    })
}

// Nghiệm thu P-K06: 15
#[test]
fn same_start_and_value_still_cuts_others() {
    check(|tx, f| {
        let x = f.facts(tx);
        let river = x.seed(RIVER, f.c(1), Ongoing);
        let market = x.seed(r#"{"t":"text","v":"Chợ Đêm"}"#, f.c(4), Ongoing);
        let start = rows(tx);
        assert_eq!(x.at(f.c(4)), Status::Conflict);
        let same = r#"{ "v": "Chợ Đêm", "t": "text" }"#;
        let change = x.from(same, f.c(4));
        assert_eq!(change.fact_id, market);
        assert_eq!(
            change.rows.iter().map(|r| r.fact_id).collect::<Vec<_>>(),
            [river]
        );
        assert_eq!(x.at(f.c(4)), val(same));
        let before = rows(tx);
        let again = x.from(same, f.c(4));
        assert_eq!((again.fact_id, again.rows), (market, vec![]));
        assert_eq!(rows(tx), before);
        x.undo(&change).unwrap();
        assert_eq!(rows(tx), start);
    })
}

// Nghiệm thu P-K06: 16
#[test]
fn restoring_after_undo_needs_review() {
    check(|tx, f| {
        let x = f.facts(tx);
        x.from(RIVER, f.c(1));
        let change = x.from(MARKET, f.c(4));
        x.undo(&change).unwrap();
        x.restore_fact(change.fact_id, 10).unwrap();
        assert_eq!(x.at(f.c(3)), val(RIVER));
        assert_eq!(x.at(f.c(4)), Status::Conflict);
    })
}

// Nghiệm thu P-K06: 17. Chương 4 vào Lưu trữ thật nên chỉ còn giữ chỗ (P-G71).
#[test]
fn undo_returns_to_an_archived_chapter() {
    with_story(|vault, story, f| {
        let (id, before) = run_write(vault, |tx| {
            let id = f.facts(tx).seed(A, f.c(1), f.c(4));
            Ok((id, rows(tx)))
        });
        let req = LifecycleReq {
            op_id: OpId::new(),
            story_id: story,
            context_id: None,
            id: f.chapters[3],
        };
        archive_chapter(vault, req, 6, &[]).unwrap();
        run_write(vault, |tx| {
            let x = f.facts(tx);
            let ended = [val(A), val(A), val(A), Status::Empty];
            let read = || [1, 2, 3, 5].map(|n| x.at(f.c(n)));
            assert_eq!(read(), ended);
            let seen = snap(A, f.c(1), f.c(4));
            let change = x.update_fact(id, &seen, A, f.c(1), Ongoing, 7).unwrap();
            assert_eq!(x.at(f.c(5)), val(A));
            x.undo(&change).unwrap();
            assert_eq!(rows(tx), before);
            assert_eq!(read(), ended);
            Ok(())
        })
    })
}

// Nghiệm thu P-K06: 18
#[test]
fn update_checks_only_changed_bounds() {
    check(|tx, f| {
        let id = f.facts(tx).seed(A, f.s(2), f.c(4));
        f.deleted = true;
        let x = f.facts(tx);
        let seen = snap(A, f.s(2), f.c(4));
        trial(tx, || {
            x.update_fact(id, &seen, B, f.s(2), f.c(4), 6).unwrap();
            assert_eq!(x.at(f.c(3)), Status::Undetermined("boundary_missing"));
            x.update_fact(id, &snap(B, f.s(2), f.c(4)), B, f.c(3), f.c(4), 7)
                .unwrap();
            assert_eq!(x.at(f.c(3)), val(B));
        });
        trial(tx, || {
            // Mất biên cuối: sửa giá trị, rồi dời biên đầu.
            let open = x.seed(A, f.c(1), f.s(2));
            x.update_fact(open, &snap(A, f.c(1), f.s(2)), B, f.c(1), f.s(2), 6)
                .unwrap();
            x.update_fact(open, &snap(B, f.c(1), f.s(2)), B, f.s(1), f.s(2), 7)
                .unwrap();
        });
        // Biên mới vẫn phải có trong mạch dù biên kia đã mất.
        let lost = Chapter(ChapterId::new());
        assert_eq!(
            x.update_fact(id, &seen, A, f.s(2), lost, 6).unwrap_err(),
            missing()
        );
        x.update_fact(id, &seen, A, f.s(2), f.c(5), 6).unwrap();
    })
}

// Nghiệm thu P-K06: 20
#[test]
fn update_does_not_reach_other_facts() {
    check(|tx, f| {
        let x = f.facts(tx);
        let mut other_attribute = f.facts(tx);
        other_attribute.attribute_code = "other";
        let mut other_profile = f.facts(tx);
        other_profile.profile_id = f.old;
        let ids = [
            other_attribute.seed(A, f.c(1), Ongoing),
            other_profile.seed(A, f.c(1), Ongoing),
            Uuid::new_v4(),
        ];
        let before = rows(tx);
        let seen = snap(A, f.c(1), Ongoing);
        for id in ids {
            // Gửi đúng hiện trạng cũng không được coi là thành công.
            for value in [A, B] {
                assert_eq!(
                    x.update_fact(id, &seen, value, f.c(1), Ongoing, 6)
                        .unwrap_err(),
                    missing()
                );
            }
        }
        assert_eq!(rows(tx), before);
    })
}
