//! Truyện nhiều sự kiện: kết quả đúng ở cỡ nhỏ, và bộ đo ở cỡ 10.000 (P-K17).
//!
//! ```sh
//! cargo test --release -p lilikan-core --test calendar_package measures -- --ignored --nocapture --test-threads=1
//! ```
use super::*;
use std::time::Instant;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Shape {
    /// Không sự kiện nào có mốc.
    Bare,
    /// Sự kiện nào cũng có đầu và cuối.
    Timed,
    /// Như `Timed`, cộng cặp thứ tự giữa mỗi hai sự kiện liền nhau.
    Chained,
}

/// Truyện có `n` sự kiện. Ghi trong một giao dịch vì mỗi giao dịch là một lượt đồng bộ đĩa.
fn story_of(n: usize, shape: Shape) -> (Machine, TimelineKey, Vec<Uuid>) {
    let (m, key) = Machine::new();
    let events = m.run(|tx| {
        let mut events = vec![];
        for i in 0..n {
            let event = create_event(tx, OpId::new(), m.ctx, &format!("S{i}"), None, 4)?;
            if shape != Shape::Bare {
                let start = i as f64;
                let time = EventTime {
                    start: Mark::World(start),
                    start_length_min: None,
                    end_length_min: None,
                    end: Some(Mark::World(start + 0.5)),
                };
                set_event_time(tx, m.ctx, event, Some(time), 6)?;
            }
            events.push(event);
        }
        if shape == Shape::Chained {
            // `set_event_order` dò vòng cho từng cặp, quá chậm để dựng dữ liệu đo.
            let mut insert = tx.prepare(
                "INSERT INTO cal_event_constraints(constraint_id,context_id,left_event_id,
                 right_event_id,constraint_code) VALUES(?,?,?,?,'before')",
            )?;
            for pair in events.windows(2) {
                insert.execute(params![
                    Uuid::new_v4().as_bytes(),
                    m.ctx.to_bytes(),
                    pair[0].as_bytes(),
                    pair[1].as_bytes()
                ])?;
            }
        }
        Ok(events)
    });
    (m, key, events)
}

/// Đổi tên và dời giờ mọi sự kiện, rồi lấy bản gói cho tất cả ở máy kia.
fn take_all(source: &Machine, target: &Machine, events: &[Uuid]) -> [f64; 2] {
    source.exec(
        "UPDATE cal_events SET title=title||' mới';
         UPDATE cal_world_points SET world_min=world_min+1000",
    );
    let start = Instant::now();
    let package = source.pack();
    let packed = start.elapsed().as_secs_f64();
    let decisions: Vec<_> = events.iter().map(|event| (*event, Take)).collect();
    let start = Instant::now();
    target.import(&package, &decisions);
    let taken = start.elapsed().as_secs_f64();
    assert_eq!(payload(&target.pack()), payload(&package));
    [packed, taken]
}

// Nghiệm thu P-K17: ca 5, lấy bản gói cho mọi sự kiện thì hai máy ra cùng gói từng byte, không
// còn mốc cũ và không có cặp thứ tự thừa.
#[test]
fn taking_every_event_matches_the_package() {
    for shape in [Shape::Bare, Shape::Timed, Shape::Chained] {
        let (source, _, events) = story_of(12, shape);
        let target = source.twin();
        take_all(&source, &target, &events);
        assert_eq!(target.rows(), source.rows(), "{shape:?}");
    }
}

// Nghiệm thu P-K17: ca 5, lấy bản gói cho một sự kiện không đụng mốc và cặp của sự kiện bên cạnh.
#[test]
fn taking_one_event_leaves_its_neighbours() {
    let (source, _, events) = story_of(3, Shape::Chained);
    let target = source.twin();
    let before = target.rows();
    source.event_at(events[1], 70., None);
    target.import(&source.pack(), &[(events[1], Take)]);
    let after = target.rows();
    let kept = |table: &str| {
        let rows = before[table].iter().filter(|r| after[table].contains(r));
        rows.count()
    };
    // Sự kiện giữa mất hai mốc cũ, thêm một mốc mới.
    assert_eq!(after["cal_world_points"].len(), 5);
    assert_eq!(kept("cal_world_points"), 4);
    assert_eq!(after["cal_event_placements"].len(), 3);
    assert_eq!(kept("cal_event_placements"), 2);
    assert_eq!(
        after["cal_event_constraints"],
        before["cal_event_constraints"]
    );
}

fn measure(n: usize, shape: Shape) {
    let (source, _, events) = story_of(n, shape);
    let target = source.twin();
    let [packed, taken] = take_all(&source, &target, &events);
    eprintln!("{n} {shape:?}: capture {packed:.2} s, take {taken:.2} s");
}

// Nghiệm thu P-K17: ca 1, 2, 3. Bộ đo in số giây để ghi vào Bàn giao; CI chỉ kiểm kế hoạch truy
// vấn (`package/tests.rs`).
#[test]
#[ignore = "measurement, run by hand"]
fn measures_growth() {
    measure(2_000, Shape::Timed);
    measure(4_000, Shape::Timed);
}

#[test]
#[ignore = "measurement, run by hand"]
fn measures_ten_thousand_bare() {
    measure(10_000, Shape::Bare);
}

#[test]
#[ignore = "measurement, run by hand"]
fn measures_ten_thousand_timed() {
    measure(10_000, Shape::Timed);
}

#[test]
#[ignore = "measurement, run by hand"]
fn measures_ten_thousand_chained() {
    measure(10_000, Shape::Chained);
}

// Miền của phiếu còn 3.000 cảnh: mỗi cảnh có giờ và kể một sự kiện, lấy bản gói cho cả hai.
#[test]
#[ignore = "measurement, run by hand"]
fn measures_three_thousand_scenes() {
    let (source, key, events) = story_of(10_000, Shape::Timed);
    let scenes: Vec<_> = (0..3_000).map(|_| source.scene(key, "C")).collect();
    let set_times = |shift: usize| {
        for (i, scene) in scenes.iter().enumerate() {
            source.at(*scene, json!(["w", i + shift]));
        }
    };
    set_times(0);
    source.run(|tx| {
        for (event, scene) in events.iter().zip(&scenes) {
            link_event_scene(tx, &TimelineReadProvider, source.ctx, *event, *scene)?;
        }
        Ok(())
    });
    let target = source.twin();
    set_times(1);
    let both: Vec<_> = events.iter().chain(&scenes).copied().collect();
    let [packed, taken] = take_all(&source, &target, &both);
    eprintln!("3000 scenes: capture {packed:.2} s, take {taken:.2} s");
}
