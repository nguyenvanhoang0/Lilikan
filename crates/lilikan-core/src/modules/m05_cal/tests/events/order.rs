//! Thứ tự trước, sau, đồng thời và danh sách đọc ra.
use super::*;

fn brief(list: &EventList) -> Vec<(Uuid, Uuid, EventOrder)> {
    let mut all: Vec<_> = list
        .conflicts
        .iter()
        .map(|c| match c.order {
            Same if c.right < c.left => (c.right, c.left, c.order),
            _ => (c.left, c.right, c.order),
        })
        .collect();
    all.sort_by_key(|c| (c.0, c.1));
    all
}
const EDGES: &str = "cal_event_constraints";

// Nghiệm thu P-M90: 8
#[test]
fn before_cycle() {
    let c = Case::new();
    let [a, b, d] = c.events(["A", "B", "C"]);
    c.order(a, Before, b).unwrap();
    c.order(b, Before, d).unwrap();
    let e = c.order(d, Before, a).unwrap_err();
    assert_eq!(e.fields.as_ref().unwrap()[0].field, "right_event_id");
    assert_eq!(cycle(Err(e)), sorted([a, b, d]));
    assert_eq!(cycle(c.order(a, After, d)), sorted([a, b, d]));
    assert_eq!(c.count(EDGES), 2);
    c.order(a, Before, d).unwrap();
}

// Nghiệm thu P-M90: 9
#[test]
fn same_time_cycle() {
    let c = Case::new();
    let [a, b, d] = c.events(["A", "B", "C"]);
    c.order(a, Same, b).unwrap();
    c.order(b, Same, d).unwrap();
    assert_eq!(cycle(c.order(a, Before, d)), sorted([a, b, d]));
    assert_eq!(cycle(c.order(a, After, d)), sorted([a, b, d]));
    // Vòng chỉ gồm «đồng thời» không phải là vòng.
    c.order(d, Same, a).unwrap();
    assert_eq!(c.count(EDGES), 3);
    // Đồng thời khép vòng khi đã có đường «trước» giữa hai bên, theo cả hai hướng.
    let [x, y, z] = c.events(["X", "Y", "Z"]);
    c.order(x, Before, y).unwrap();
    c.order(y, Same, z).unwrap();
    assert_eq!(cycle(c.order(x, Same, z)), sorted([x, y, z]));
    assert_eq!(cycle(c.order(z, Same, x)), sorted([x, y, z]));
}

// Nghiệm thu P-M90: 10
#[test]
fn one_row_per_pair() {
    let c = Case::new();
    let [a, b, d] = c.events(["A", "B", "C"]);
    c.order(b, After, a).unwrap();
    c.order(a, Before, b).unwrap();
    assert_eq!(c.count(EDGES), 1);
    c.order(a, Same, d).unwrap();
    c.order(d, Same, a).unwrap();
    assert_eq!(c.count(EDGES), 2);
    let stored = |code: &str| {
        c.write(|t| {
            Ok(t.query_row(
                "SELECT left_event_id,right_event_id FROM cal_event_constraints
                 WHERE constraint_code=?",
                [code],
                |r| Ok((uuid(r, 0)?, uuid(r, 1)?)),
            )?)
        })
        .unwrap()
    };
    assert_eq!(stored("before"), (a, b));
    assert_eq!(stored("same_time"), (a.min(d), a.max(d)));
    let mut relations = c.one(a).relations;
    relations.sort_by_key(|r| r.0 == Same);
    assert_eq!(relations, [(Before, b), (Same, d)]);
    assert_eq!(c.one(b).relations, [(After, a)]);
    // Thứ tự không phát sự kiện giờ.
    assert_eq!(c.count(TIME_EVENTS), 0);
}

// Nghiệm thu P-M90: 11
#[test]
fn replaces_pair() {
    let c = Case::new();
    let [a, b, d] = c.events(["A", "B", "C"]);
    for order in [Before, Same, Before, After, Same, After] {
        c.order(a, order, b).unwrap();
        assert_eq!(c.one(a).relations, [(order, b)]);
        assert_eq!(c.count(EDGES), 1);
    }
    // Đang «A sau B». Thay cặp mà vòng đi qua sự kiện thứ ba thì vẫn bị từ chối.
    c.order(b, Before, d).unwrap();
    c.order(d, Before, a).unwrap();
    assert_eq!(cycle(c.order(a, Before, b)), sorted([a, b, d]));
    assert_eq!(cycle(c.order(a, Same, b)), sorted([a, b, d]));
    assert_eq!(c.one(a).relations.len(), 2);
    c.order(d, None, a).unwrap();
    c.order(a, Before, b).unwrap();
    for order in [Some(Before), Some(After), Some(Same), None] {
        assert_eq!(
            reason(c.order(a, order, a)),
            field("right_event_id", "self_reference")
        );
    }
    c.order(a, None, b).unwrap();
    c.order(a, None, b).unwrap();
    assert!(c.one(a).relations.is_empty());
    assert_eq!(code(c.order(a, Before, Uuid::new_v4())), "notfound.object");
}

// Nghiệm thu P-M90: 12
#[test]
fn time_against_order() {
    let c = Case::new();
    let [a, b, p, x, q] = c.events(["A", "B", "P", "X", "Q"]);
    c.at(a, 20., None);
    c.at(b, 10., None);
    c.order(a, Before, b).unwrap();
    c.at(p, 40., None);
    c.at(q, 30., None);
    c.order(p, Before, x).unwrap();
    c.order(x, Before, q).unwrap();
    let list = c.list();
    let mut expected = vec![(a, b, Before), (p, q, Before)];
    expected.sort_by_key(|c| (c.0, c.1));
    assert_eq!(brief(&list), expected);
    let path = |left| {
        let found = list.conflicts.iter().find(|c| c.left == left).unwrap();
        found.path()
    };
    assert_eq!(path(a), [a, b]);
    assert_eq!(path(p), [p, x, q]);
}

// Nghiệm thu P-M90: 13
#[test]
fn before_compares_starts() {
    let c = Case::new();
    let [a, b] = c.events(["A", "B"]);
    c.order(a, Before, b).unwrap();
    c.at(a, 0., Some(100.));
    c.at(b, 50., None);
    assert_eq!(brief(&c.list()), []);
    c.at(b, 0., None);
    assert_eq!(brief(&c.list()), [(a, b, Before)]);
}

// Nghiệm thu P-M90: 14
#[test]
fn same_time_touches() {
    let c = Case::new();
    let [a, b] = c.events(["A", "B"]);
    c.order(a, Same, b).unwrap();
    for (left, right, clash) in [
        ((0., Some(10.)), (11., Some(12.)), true),
        ((11., Some(12.)), (0., Some(10.)), true),
        ((0., Some(10.)), (10., Some(12.)), false),
        ((0., Some(10.)), (5., None), false),
        ((0., None), (0., None), false),
        ((0., None), (1., None), true),
    ] {
        c.at(a, left.0, left.1);
        c.at(b, right.0, right.1);
        assert_eq!(c.list().conflicts.len(), usize::from(clash));
    }
}

// Nghiệm thu P-M90: 19
#[test]
fn sorted_list() {
    let c = Case::new();
    let [late, none, early, middle] = c.events(["Muộn", "Trống", "Sớm", "Giữa"]);
    for (id, start) in [(late, 9.), (early, -3.), (middle, 0.5)] {
        c.at(id, start, None)
    }
    c.order(none, After, early).unwrap();
    let list = c.list();
    let ids = |events: &[ListedEvent]| events.iter().map(|e| e.event_id).collect::<Vec<_>>();
    assert_eq!(ids(&list.timed), [early, middle, late]);
    assert_eq!(ids(&list.untimed), [none]);
    assert_eq!(list.untimed[0].relations, [(After, early)]);
    assert_eq!(list.untimed[0].start_world_min, None);
    // Chưa đặt mốc truyện bắt đầu thì mọi sự kiện đều chưa biết.
    let mut all = list.timed.iter().chain(&list.untimed);
    assert!(all.all(|e| e.before_story.is_none()));
}

// Nghiệm thu P-M90: 22
#[test]
fn before_story() {
    let c = Case::new();
    let [dyke, flood, same, after, unknown, far, both] = c.events([
        "Vỡ đê",
        "Lũ về",
        "Cùng lúc",
        "Sau lũ",
        "Sau đê",
        "Trước xa",
        "Trái nhau",
    ]);
    c.at(dyke, 0., None);
    c.at(flood, 100., None);
    c.starts_at(90.);
    c.order(same, Same, dyke).unwrap();
    c.order(after, After, flood).unwrap();
    c.order(unknown, After, dyke).unwrap();
    c.order(far, Before, same).unwrap();
    let get = |id| c.one(id).before_story;
    assert_eq!(get(dyke), Some(true));
    assert_eq!(get(flood), Some(false));
    assert_eq!(get(same), Some(true));
    assert_eq!(get(after), Some(false));
    assert_eq!(get(unknown), None);
    // Bắc cầu qua «Cùng lúc».
    assert_eq!(get(far), Some(true));
    // Sau Lũ về mà lại trước Vỡ đê: hai luật cùng đúng nên trống.
    c.order(both, After, flood).unwrap();
    assert_eq!(get(both), Some(false));
    c.order(both, Before, dyke).unwrap();
    assert_eq!(get(both), None);
    c.order(both, None, dyke).unwrap();
    // Đúng phút của mốc thì không phải là trước truyện.
    c.starts_at(0.);
    assert_eq!(get(dyke), Some(false));
    assert_eq!(get(same), Some(false));
}

// Nghiệm thu P-M90: 23
#[test]
fn through_same_and_archived() {
    let c = Case::new();
    let [a, x, b] = c.events(["A", "X", "B"]);
    c.at(a, 0., None);
    c.at(b, 10., None);
    c.starts_at(5.);
    c.order(a, Same, x).unwrap();
    c.order(x, Same, b).unwrap();
    let list = c.list();
    assert_eq!(brief(&list), [(a.min(b), a.max(b), Same)]);
    let mut path = list.conflicts[0].path();
    if path[0] == b {
        path.reverse();
    }
    assert_eq!(path, [a, x, b]);
    // X có giờ, chạm cả hai bên, thì A và B vẫn trái nhau.
    c.at(x, 0., Some(10.));
    assert_eq!(brief(&c.list()).len(), 1);
    c.archive(x);
    assert_eq!(brief(&c.list()), []);
    // Đường qua sự kiện ở Lưu trữ cũng không cho biết «trước truyện».
    let [y, z] = c.events(["Y", "Z"]);
    c.order(y, Before, z).unwrap();
    c.order(z, Before, a).unwrap();
    assert_eq!(c.one(y).before_story, Some(true));
    c.archive(z);
    assert_eq!(c.one(y).before_story, None);
}
