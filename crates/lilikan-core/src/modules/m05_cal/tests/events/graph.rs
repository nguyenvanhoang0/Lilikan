//! So phép xét vòng với cách tính vét cạn, và đo danh sách lớn.
use super::*;

/// Bộ sinh số LCG, hạt giống cố định.
fn next(seed: &mut u64, n: usize) -> usize {
    *seed = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    ((*seed >> 33) as usize) % n
}

type Pairs = BTreeMap<(usize, usize), EventOrder>;

/// Vét cạn theo đúng câu của phiếu: gộp nhóm đồng thời, bao đóng «trước» giữa các nhóm.
/// Trả nhóm của từng sự kiện và bao đóng giữa các nhóm.
fn closure(n: usize, pairs: &Pairs) -> (Vec<usize>, Vec<Vec<bool>>) {
    let mut group: Vec<usize> = (0..n).collect();
    for (&(a, b), order) in pairs {
        if *order == Same {
            let (from, to) = (group[a], group[b]);
            for g in group.iter_mut().filter(|g| **g == from) {
                *g = to
            }
        }
    }
    let mut reach = vec![vec![false; n]; n];
    for (&(a, b), order) in pairs {
        match order {
            Before => reach[group[a]][group[b]] = true,
            After => reach[group[b]][group[a]] = true,
            Same => (),
        }
    }
    for k in 0..n {
        for i in 0..n {
            for j in 0..n {
                reach[i][j] |= reach[i][k] && reach[k][j];
            }
        }
    }
    (group, reach)
}
fn acyclic(n: usize, pairs: &Pairs) -> bool {
    let (_, reach) = closure(n, pairs);
    (0..n).all(|i| !reach[i][i])
}

/// Mốc thử: phút nguyên, và độ dài nguyên khi chưa đủ bậc.
type Point = (i32, Option<i32>);

/// Mọi nửa phút mốc có thể là (phiếu P-G84). Đầu và độ dài đều nguyên nên hai khoảng chạm nhau thì
/// có chung ít nhất một nửa phút.
fn halves((start, length): Point) -> Vec<i32> {
    match length {
        None => vec![2 * start],
        Some(length) => (2 * start..2 * (start + length)).collect(),
    }
}
/// Mọi cặp giá trị đều xếp `a` trước `b`.
fn always_before(a: Point, b: Point) -> bool {
    let b = halves(b);
    halves(a).iter().all(|a| b.iter().all(|b| a < b))
}
/// `a` chắc chắn không đứng trước `b`; hai mốc đủ phút bằng nhau cũng tính.
fn never_before(a: Point, b: Point) -> bool {
    always_before(b, a) || (a == b && a.1.is_none())
}
/// Mọi nửa phút sự kiện có thể chạm, từ đầu tới hết giờ cuối.
fn whole((start, end): (Point, Point)) -> Vec<i32> {
    let last = halves(end).pop().unwrap();
    (2 * start.0..=last).collect()
}

/// Danh sách đọc ra phải khớp bao đóng: đúng các cặp trái giờ và đúng «trước truyện».
fn check_list(
    list: &EventList,
    ids: &[Uuid],
    times: &[Option<(Point, Point)>],
    narrator: Point,
    pairs: &Pairs,
) {
    let n = ids.len();
    let (group, reach) = closure(n, pairs);
    let mut expected = vec![];
    for i in 0..n {
        for j in 0..n {
            let (Some(a), Some(b)) = (times[i], times[j]) else {
                continue;
            };
            if reach[group[i]][group[j]] && never_before(a.0, b.0) {
                expected.push((ids[i], ids[j], false));
            }
            let apart = || whole(a).iter().all(|half| !whole(b).contains(half));
            if group[i] == group[j] && ids[i] < ids[j] && apart() {
                expected.push((ids[i], ids[j], true));
            }
        }
    }
    expected.sort();
    let mut found: Vec<_> = list
        .conflicts
        .iter()
        .map(|c| (c.left, c.right, c.order == Same))
        .collect();
    found.sort();
    assert_eq!(found, expected);
    for c in &list.conflicts {
        let path = c.path();
        assert_eq!((path[0], path[path.len() - 1]), (c.left, c.right));
        for step in path.windows(2) {
            let at = |id| ids.iter().position(|i| *i == id).unwrap();
            let (a, b) = (at(step[0]), at(step[1]));
            let forward = matches!(pairs.get(&(a, b)), Some(Before | Same));
            assert!(forward || matches!(pairs.get(&(b, a)), Some(After | Same)));
        }
    }
    let certain = |j: usize| {
        let (start, _) = times[j]?;
        if always_before(start, narrator) {
            return Some(true);
        }
        never_before(start, narrator).then_some(false)
    };
    for event in list.timed.iter().chain(&list.untimed) {
        let i = ids.iter().position(|id| *id == event.event_id).unwrap();
        let expected = certain(i).or_else(|| {
            let near = |j: usize, before: bool| {
                let (from, to) = if before { (i, j) } else { (j, i) };
                group[i] == group[j] || reach[group[from]][group[to]]
            };
            let any = |before: bool| (0..n).any(|j| certain(j) == Some(before) && near(j, before));
            match (any(true), any(false)) {
                (true, false) => Some(true),
                (false, true) => Some(false),
                _ => None,
            }
        });
        assert_eq!(event.before_story, expected);
    }
}

/// Nghiệm thu P-E63: đọc riêng từng cặp khớp danh sách, cặp đồng thời đọc được cả hai chiều.
fn check_pairs(t: &Transaction, c: &Case, list: &EventList, ids: &[Uuid]) -> Result<()> {
    for &left in ids {
        for &right in ids {
            let listed = list.conflicts.iter().find(|c| {
                (c.left, c.right) == (left, right)
                    || (c.order == Same && (c.right, c.left) == (left, right))
            });
            let found = event_conflict(t, c.context, left, right)?;
            assert_eq!(found.as_ref().map(|c| c.order), listed.map(|c| c.order));
            if let (Some(found), Some(listed)) = (found, listed) {
                let path = found.path();
                assert_eq!((path[0], path[path.len() - 1]), (left, right));
                assert_eq!(path.len(), listed.path().len());
            }
        }
    }
    Ok(())
}
/// Mốc ngẫu nhiên, chừng một nửa chưa đủ bậc.
fn point(seed: &mut u64, start: i32) -> Point {
    (
        start,
        (next(seed, 2) == 0).then(|| 2 + next(seed, 3) as i32),
    )
}

// Nghiệm thu P-M90: phép xét vòng và danh sách khớp vét cạn trên 200 đồ thị. Nghiệm thu P-G84: ca 2
// tới 5, giờ và mốc truyện lẫn lộn mức chính xác.
#[test]
fn matches_brute_force() {
    let c = Case::new();
    let mut seed = 90;
    let (mut accepted, mut rejected, mut conflicts) = (0, 0, 0);
    c.write(|t| {
        for _ in 0..200 {
            let n = 3 + next(&mut seed, 4);
            let ids: Vec<Uuid> = (0..n)
                .map(|_| create_event(t, OpId::new(), c.context, "E", None, 5).unwrap())
                .collect();
            let mut pairs = BTreeMap::new();
            for _ in 0..n * 3 {
                let a = next(&mut seed, n);
                let b = (a + 1 + next(&mut seed, n - 1)) % n;
                let choices = [Some(Before), Some(After), Some(Same), Some(Before), None];
                let order = choices[next(&mut seed, choices.len())];
                let mut changed = pairs.clone();
                changed.remove(&(b, a));
                match order {
                    Some(order) => changed.insert((a, b), order),
                    None => changed.remove(&(a, b)),
                };
                let result = set_event_order(t, c.context, ids[a], ids[b], order, 7);
                assert_eq!(result.is_ok(), acyclic(n, &changed), "{changed:?}");
                if result.is_ok() {
                    accepted += 1;
                    pairs = changed;
                } else {
                    rejected += 1;
                    assert!(cycle(result).len() >= 3);
                }
                assert_eq!(count(t, "cal_event_constraints"), pairs.len() as i64);
            }
            let narrator = point(&mut seed, 5);
            let length = |point: Point| point.1.map(f64::from);
            let origins = StoryOrigins {
                narrator: Some(Mark::World(narrator.0.into())),
                narrator_length_min: length(narrator),
                ..Default::default()
            };
            set_story_origins(t, &c.line, c.story, origins, 10)?;
            let mut times = vec![None; n];
            for (i, time) in times.iter_mut().enumerate() {
                if next(&mut seed, 3) > 0 {
                    let minute = next(&mut seed, 10) as i32;
                    let start = point(&mut seed, minute);
                    let end = minute + next(&mut seed, 4) as i32;
                    let end = (next(&mut seed, 3) > 0).then(|| point(&mut seed, end));
                    let time_set = EventTime {
                        start: Mark::World(start.0.into()),
                        start_length_min: length(start),
                        end: end.map(|end| Mark::World(end.0.into())),
                        end_length_min: end.and_then(length),
                    };
                    set_event_time(t, c.context, ids[i], Some(time_set), 6)?;
                    // Chưa có giờ cuối thì giờ đầu cũng là giờ cuối.
                    *time = Some((start, end.unwrap_or(start)));
                }
            }
            let list = list_events(t, c.context)?;
            check_list(&list, &ids, &times, narrator, &pairs);
            conflicts += list.conflicts.len();
            check_pairs(t, &c, &list, &ids)?;
            for id in ids {
                archive_event(t, c.context, id, OpId::new(), 8)?;
            }
            t.execute("DELETE FROM cal_event_constraints", [])?;
        }
        Ok(())
    })
    .unwrap();
    assert!(accepted > 500 && rejected > 200 && conflicts > 200);
}

/// `n` sự kiện, mỗi sự kiện đứng trước hai sự kiện kế, cứ bốn sự kiện có một sự kiện
/// không giờ. `reverse` cho giờ ngược hẳn thứ tự.
pub(super) fn chain(c: &Case, n: usize, reverse: bool) {
    c.write(|t| {
        let mut ids = vec![];
        for i in 0..n {
            let id = create_event(t, OpId::new(), c.context, "E", None, 5)?;
            let minute = if reverse { n - i } else { i };
            if i % 4 != 3 {
                set_event_time(t, c.context, id, Some(span(minute as f64, None)), 6)?;
            }
            ids.push(id);
        }
        for step in [1, 2] {
            for i in 0..n - step {
                t.execute(
                    "INSERT INTO cal_event_constraints(constraint_id,context_id,left_event_id,
                     right_event_id,constraint_code) VALUES(?,?,?,?,'before')",
                    params![
                        Uuid::new_v4().as_bytes(),
                        c.context.to_bytes(),
                        ids[i].as_bytes(),
                        ids[i + step].as_bytes()
                    ],
                )?;
            }
        }
        Ok(())
    })
    .unwrap();
}

// Nghiệm thu P-M90: 21
#[test]
fn statements_do_not_grow() {
    use rusqlite::trace::TraceEventCodes;
    thread_local! {static COUNT:std::cell::Cell<usize>=const{std::cell::Cell::new(0)};}
    let mut counts = vec![];
    for n in [10, 1000] {
        let c = Case::new();
        chain(&c, n, false);
        c.starts_at(n as f64 / 2.);
        let list = c
            .write(|t| {
                COUNT.set(0);
                t.trace_v2(
                    TraceEventCodes::SQLITE_TRACE_STMT,
                    Some(|_| COUNT.set(COUNT.get() + 1)),
                );
                let list = list_events(t, c.context);
                t.trace_v2(TraceEventCodes::empty(), None);
                list
            })
            .unwrap();
        assert_eq!(list.timed.len() + list.untimed.len(), n);
        assert!(list.conflicts.is_empty());
        counts.push(COUNT.get());
    }
    assert!(counts[0] > 0);
    assert_eq!(counts[0], counts[1]);
}

// Nghiệm thu P-M90: 21, xấu nhất trong miền: mọi cặp có giờ đều trái thứ tự
#[test]
fn fully_reversed_list() {
    let c = Case::new();
    chain(&c, 1000, true);
    let list = c.list();
    let timed = list.timed.len();
    assert_eq!(timed, 750);
    assert_eq!(list.conflicts.len(), timed * (timed - 1) / 2);
}

/// Nghiệm thu P-G84: ca 14. In thời gian đọc để ghi vào Bàn giao; CI chỉ kiểm số câu truy vấn.
#[test]
#[ignore = "measurement, run by hand"]
fn measures_a_thousand_events() {
    let c = Case::new();
    chain(&c, 1000, false);
    c.starts_at(500.);
    let mut times: Vec<_> = (0..40)
        .map(|_| {
            let start = std::time::Instant::now();
            c.list();
            start.elapsed()
        })
        .collect();
    times.sort();
    eprintln!(
        "1000 events: median {:?}, fastest {:?}",
        times[20], times[0]
    );
}
