//! Nghiệm thu P-M63: gỡ là đánh dấu, lấy lại trả đúng hàng cũ.
use super::*;
use rusqlite::types::Value as Cell;

const RIVER: &str = r#""Nhà ven sông""#;
const MARKET: &str = r#""Chợ Đêm""#;
const PIER: &str = r#""Bến Gió""#;

fn read(tx: &Transaction, f: &Fixture, include_removed: bool) -> Vec<HistoryItem> {
    history(tx, f, f, f.context, f.profile, None, include_removed).unwrap()
}

// Ảnh cả bảng, chỉ một hàng thêm giờ gỡ và lý do «tác giả gỡ».
fn with_removed(before: &[Vec<Cell>], id: Uuid, at: Cell) -> Vec<Vec<Cell>> {
    let mut rows = before.to_vec();
    let row = rows
        .iter_mut()
        .find(|row| row[0] == Cell::Blob(id.as_bytes().to_vec()))
        .unwrap();
    let [.., time, reason] = row.as_mut_slice() else {
        unreachable!()
    };
    (*time, *reason) = (at, Cell::Text("author".into()));
    rows
}

// Chương 4 của bộ thử đóng vai Chương 12 trong Mục tiêu của phiếu.
fn home(f: &Fixture, x: &Facts) -> [Uuid; 2] {
    [(RIVER, 1), (MARKET, 4)].map(|(value, n)| {
        x.record_from(OpId::new(), value, f.c(n), 1)
            .unwrap()
            .fact_id
    })
}

// Nghiệm thu P-M63: 1. Đóng và mở lại kho giữa hai bước.
#[test]
fn removed_fact_survives_reopen_and_returns_unchanged() {
    let (dir, vault, _, f) = story_fixture();
    let (before, market) = run_write(&vault, |tx| {
        let x = f.facts(tx);
        let [_, market] = home(&f, &x);
        let before = rows(tx);
        x.remove_fact(market, 7).unwrap();
        Ok((before, market))
    });
    drop(vault);
    run_write(&dir.open(), |tx| {
        let x = f.facts(tx);
        assert_eq!(rows(tx), with_removed(&before, market, Cell::Integer(7)));
        assert_eq!(x.at(f.c(3)), val(RIVER));
        // Gỡ không kéo dài bản ghi trước.
        assert_eq!(x.at(f.c(4)), Status::Empty);
        x.restore_fact(market, 9).unwrap();
        assert_eq!(rows(tx), before);
        assert_eq!(x.at(f.c(4)), val(MARKET));
        Ok(())
    });
}

// Nghiệm thu P-M63: 2. Bản ghi đã gỡ không gây trùng đầu; lấy lại không tự chọn thay tác giả.
#[test]
fn restoring_over_a_newer_value_needs_review() {
    check(|tx, f| {
        let x = f.facts(tx);
        let [_, market] = home(f, &x);
        x.remove_fact(market, 2).unwrap();
        let pier = x.record_from(OpId::new(), PIER, f.c(4), 3).unwrap().fact_id;
        assert_ne!(pier, market);
        assert_eq!(x.at(f.c(4)), val(PIER));
        x.restore_fact(market, 4).unwrap();
        assert_eq!(x.at(f.c(4)), Status::Conflict);
        let items = read(tx, f, false);
        assert_eq!(items.len(), 3);
        for item in &items {
            assert_eq!(item.conflicting, [market, pier].contains(&item.fact_id));
        }
        let before = rows(tx);
        assert_eq!(
            x.record_from(OpId::new(), A, f.c(4), 5).unwrap_err(),
            invalid("start", "invalid")
        );
        assert_eq!(rows(tx), before);
        x.remove_fact(market, 6).unwrap();
        assert_eq!(
            x.record_from(OpId::new(), A, f.c(4), 7).unwrap().fact_id,
            pier
        );
        assert_eq!(x.at(f.c(4)), val(A));
    })
}

// Nghiệm thu P-M63: 2, ca kề. Bản ghi đã gỡ không bị cắt khi ghi mốc nằm trong khoảng của nó.
#[test]
fn recording_never_cuts_a_removed_fact() {
    check(|tx, f| {
        let x = f.facts(tx);
        let river = x
            .record_from(OpId::new(), RIVER, f.c(1), 1)
            .unwrap()
            .fact_id;
        let before = rows(tx);
        x.remove_fact(river, 2).unwrap();
        let market = x
            .record_from(OpId::new(), MARKET, f.c(4), 3)
            .unwrap()
            .fact_id;
        x.restore_fact(river, 4).unwrap();
        x.remove_fact(market, 5).unwrap();
        assert_eq!(live_rows(tx), before);
    })
}

// Nghiệm thu P-M63: 3. Khoảng mới không dừng ở đầu của bản ghi đã gỡ.
#[test]
fn next_span_ignores_a_removed_start() {
    check(|tx, f| {
        let x = f.facts(tx);
        let [_, market] = home(f, &x);
        x.remove_fact(market, 2).unwrap();
        let sister = x
            .record_from(OpId::new(), r#""Nhà chị Tư""#, f.c(3), 3)
            .unwrap()
            .fact_id;
        let items = read(tx, f, false);
        let item = items.iter().find(|i| i.fact_id == sister).unwrap();
        assert_eq!(item.end, Ongoing);
        assert_eq!(x.at(f.c(5)), val(r#""Nhà chị Tư""#));
    })
}

// Nghiệm thu P-M63: 4. Gửi lại giữ giờ gỡ của lần đầu.
#[test]
fn repeated_calls_write_once() {
    check(|tx, f| {
        let x = f.facts(tx);
        let [_, market] = home(f, &x);
        let before = rows(tx);
        x.restore_fact(market, 2).unwrap();
        assert_eq!(rows(tx), before);
        let removed = with_removed(&before, market, Cell::Integer(3));
        for now in [3, 4] {
            x.remove_fact(market, now).unwrap();
            assert_eq!(rows(tx), removed);
        }
        for now in [5, 6] {
            x.restore_fact(market, now).unwrap();
            assert_eq!(rows(tx), before);
        }
    })
}

// Nghiệm thu P-M63: 5. Dòng đã gỡ đứng đúng chỗ, không tính vào Cần đối chiếu của dòng nào.
#[test]
fn history_shows_removed_facts_only_on_request() {
    check(|tx, f| {
        let x = f.facts(tx);
        let [river, market] = home(f, &x);
        // Khoảng thứ ba phủ cả hai để dòng đã gỡ có cớ bị đánh dấu nhầm.
        let pier = x
            .record_span(OpId::new(), PIER, f.c(4), Ongoing, 1)
            .unwrap()
            .fact_id;
        assert!(read(tx, f, false)[1].conflicting);
        x.remove_fact(pier, 6).unwrap();
        x.remove_fact(market, 7).unwrap();
        x.restore_fact(pier, 8).unwrap();
        let shown = |include| {
            read(tx, f, include)
                .iter()
                .map(|i| (i.fact_id, i.removed_utc_ms, i.conflicting))
                .collect::<Vec<_>>()
        };
        let mut last = [(market, Some(7), false), (pier, None, false)];
        last.sort_by_key(|(id, _, _)| *id);
        assert_eq!(shown(true), [(river, None, false), last[0], last[1]]);
        assert_eq!(shown(false), [(river, None, false), (pier, None, false)]);
        x.remove_fact(pier, 9).unwrap();
        assert_eq!(shown(false), [(river, None, false)]);
        x.remove_fact(river, 10).unwrap();
        assert_eq!(shown(false), []);
        assert_eq!(shown(true)[0], (river, Some(10), false));
    })
}

// Nghiệm thu P-M63: 6
#[test]
fn removing_one_side_settles_a_conflict() {
    check(|tx, f| {
        let x = f.facts(tx);
        let a = x.seed(A, f.c(1), Ongoing);
        let b = x.seed(B, f.c(1), Ongoing);
        for (removed, kept, value) in [(a, b, B), (b, a, A)] {
            assert_eq!(x.at(f.c(1)), Status::Conflict);
            x.remove_fact(removed, 2).unwrap();
            assert_eq!(
                x.state_at(f.c(1), Phase::During).unwrap(),
                StateAt {
                    status: val(value),
                    fact_ids: vec![kept]
                }
            );
            x.restore_fact(removed, 3).unwrap();
        }
    })
}

// Nghiệm thu P-M63: 7. Bản ghi của nơi khác, đang dùng hay đã gỡ, đều không chạm được.
#[test]
fn foreign_facts_are_not_found() {
    check(|tx, f| {
        let x = f.facts(tx);
        let mut other_attribute = f.facts(tx);
        other_attribute.attribute_code = "other";
        let mut other_profile = f.facts(tx);
        other_profile.profile_id = f.old;
        let ids = [
            other_attribute.seed(A, f.c(1), Ongoing),
            other_attribute.seed(B, f.c(1), Ongoing),
            other_profile.seed(A, f.c(1), Ongoing),
            Uuid::new_v4(),
        ];
        other_attribute.remove_fact(ids[1], 2).unwrap();
        let before = rows(tx);
        for id in ids {
            for result in [x.remove_fact(id, 3), x.restore_fact(id, 3)] {
                assert_eq!(result.unwrap_err(), missing());
            }
        }
        assert_eq!(rows(tx), before);
    })
}

// Nghiệm thu P-M63: 8. Đọc lịch sử khi tắt theo P-M58.
#[test]
fn removal_needs_the_feature() {
    check(|tx, f| {
        let x = f.facts(tx);
        let [river, market] = home(f, &x);
        x.remove_fact(market, 2).unwrap();
        tx.execute(
            "UPDATE feature_overrides SET enabled=0 WHERE feature_key='wiki.time'",
            [],
        )
        .unwrap();
        let before = rows(tx);
        let off = || AppError::new("module.off").with_detail("wiki.time");
        assert_eq!(x.remove_fact(river, 3).unwrap_err(), off());
        assert_eq!(x.restore_fact(market, 3).unwrap_err(), off());
        assert_eq!(
            history(tx, f, f, f.context, f.profile, None, true).unwrap_err(),
            off()
        );
        assert_eq!(rows(tx), before);
    })
}
