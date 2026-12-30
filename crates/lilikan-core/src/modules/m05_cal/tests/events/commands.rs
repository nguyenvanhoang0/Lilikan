//! Nghiệm thu P-E63: cỡ danh sách lớn, danh sách Lưu trữ, đọc riêng một cặp trái giờ.
use super::*;
use crate::modules::m05_cal::commands::{
    CalEventConflictGetReq, CalEventListReq, CalEventListRes, CalEventOrder,
    cal_event_conflict_get, cal_event_list,
};

fn list(c: &Case, archived: bool) -> CalEventListRes {
    let req = CalEventListReq {
        context_id: c.context,
        archived,
    };
    cal_event_list(c.vault(), req).unwrap()
}

// Nghiệm thu P-E63: 1.000 sự kiện ngược hẳn thứ tự, gói tin chỉ mang 200 cặp kèm tổng số
#[test]
fn a_reversed_list_stays_small() {
    let c = Case::new();
    graph::chain(&c, 1000, true);
    let res = list(&c, false);
    assert_eq!((res.timed.len(), res.untimed.len()), (750, 250));
    assert_eq!(res.total_conflicts, 280_875);
    assert_eq!(res.conflicts.len(), 200);
    let size = serde_json::to_string(&res).unwrap().len();
    // Đo được 470.322 byte; mang đủ 280.875 cặp thì gói tin hơn 30 MB.
    assert!(size < 500_000, "{size}");

    // Mọi cặp trong gói tin đọc riêng được, đường đi nối đúng hai đầu.
    for pair in res.conflicts.iter().step_by(50) {
        let req = CalEventConflictGetReq {
            context_id: c.context,
            left_event_id: pair.left_event_id,
            right_event_id: pair.right_event_id,
        };
        let found = cal_event_conflict_get(c.vault(), req)
            .unwrap()
            .conflict
            .unwrap();
        assert!(matches!(found.order, CalEventOrder::Before));
        assert_eq!(found.path.first(), Some(&pair.left_event_id));
        assert_eq!(found.path.last(), Some(&pair.right_event_id));
    }
}

// Nghiệm thu P-E63: danh sách Lưu trữ có giờ và cảnh kể, không tính quan hệ và cặp trái giờ
#[test]
fn the_archive_has_no_conflicts() {
    let mut c = Case::new();
    let [a, b, kept] = c.events(["A", "B", "C"]);
    c.at(a, 9., None);
    c.at(b, 1., Some(2.));
    c.order(a, Before, b).unwrap();
    let scene = c.scene();
    c.link(a, scene).unwrap();
    assert_eq!(list(&c, false).total_conflicts, 1);
    c.archive(a);
    c.archive(b);
    let res = list(&c, true);
    let ids: Vec<_> = res.timed.iter().map(|e| e.event_id).collect();
    assert_eq!(ids, [b, a]);
    assert!(res.timed.iter().all(|e| e.relations.is_empty()));
    assert_eq!(res.timed[1].told_in, [scene]);
    assert!(res.untimed.is_empty() && res.conflicts.is_empty());
    assert_eq!(res.total_conflicts, 0);
    let res = list(&c, false);
    assert!(res.timed.is_empty());
    assert_eq!(res.untimed[0].event_id, kept);
    c.write(|t| {
        assert!(event_conflict(t, c.context, a, b)?.is_none());
        Ok(())
    })
    .unwrap();
}
