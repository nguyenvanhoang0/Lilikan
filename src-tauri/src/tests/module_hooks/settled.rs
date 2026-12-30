//! Nghiệm thu P-G37 qua IPC: việc tác giả đã đánh dấu xong không tự mở lại khi mạch kể đổi.
use super::*;

/// Ngày giả để biết lượt nào ghi lại ngày của việc.
fn age(c: &Case) {
    c.sql("UPDATE review_queue SET created_utc_ms=1");
}
/// Đánh dấu mọi việc đang mở của một mô-đun, trả số việc đã đánh dấu.
fn resolve(c: &Case, part: &str, state: &str) -> usize {
    let open = c.rows(&format!(
        "SELECT lower(hex(item_id)) FROM review_queue WHERE state='open' AND source_part='{part}'"
    ));
    for row in &open {
        let Stored::Text(item) = &row[0] else {
            unreachable!()
        };
        mark(c, item, "open", state);
    }
    open.len()
}
fn mark(c: &Case, item: &str, from: &str, to: &str) {
    c.app.call(
        "lib_review_resolve",
        json!({"op_id":op(),"item_id":Uuid::parse_str(item).unwrap(),
            "expected_state":from,"state":to}),
    );
}
/// Trạng thái và ngày (1 là ngày cũ) của các việc mang một lý do.
fn work(c: &Case, part: &str, reason: &str) -> Vec<(String, bool)> {
    c.rows(&format!(
        "SELECT state, created_utc_ms=1 FROM review_queue WHERE source_part='{part}'
         AND coalesce(json_extract(payload,'$.reason'),json_extract(payload,'$.orphan_code'),
                      json_extract(payload,'$.missing'))='{reason}' ORDER BY dedupe_key"
    ))
    .into_iter()
    .map(|row| match &row[..] {
        [Stored::Text(state), Stored::Integer(old)] => (state.clone(), *old == 1),
        other => panic!("{other:?}"),
    })
    .collect()
}
fn row(state: &str, old: bool) -> Vec<(String, bool)> {
    vec![(state.into(), old)]
}
/// Đổi chỗ Chương 1 và Chương 2, mọi lý do đang có vẫn như cũ.
fn swap(c: &Case, first: usize, second: usize) {
    c.app.call(
        "lib_chapter_move",
        c.move_chapter(c.chapters[second], None, Some(c.chapters[first])),
    );
}

// Ca 1: giờ của cảnh.
#[test]
fn scene_time_work_marked_done_survives_a_move() {
    let c = Case::new();
    assert_eq!(resolve(&c, "m05_cal", "done"), 2);
    swap(&c, 0, 1);
    assert_eq!(c.open_in("m05_cal"), 0);
}

// Ca 1: mệnh đề và dữ kiện.
#[test]
fn turn_work_marked_done_survives_a_move() {
    let c = Case::new();
    c.app.call("lib_volume_delete", c.delete_volume("archive"));
    assert_eq!(resolve(&c, "m06_prop", "done"), 1);
    swap(&c, 0, 1);
    swap(&c, 1, 0);
    assert_eq!(work(&c, "m06_prop", "chapter_archived")[0].0, "done");
}
#[test]
fn fact_work_marked_done_survives_a_move() {
    let c = Case::new();
    c.app.call("lib_volume_delete", c.delete_volume("archive"));
    assert_eq!(resolve(&c, "m07_moc", "done"), 1);
    swap(&c, 0, 1);
    assert_eq!(c.open_in("m07_moc"), 0);
}

// Ca 4: hàng đóng từ trước, không biết ai đóng, đọc như tác giả đóng.
#[test]
fn work_closed_before_this_version_counts_as_closed_by_the_author() {
    let c = Case::new();
    c.app.call("lib_volume_delete", c.delete_volume("archive"));
    c.sql("UPDATE review_queue SET state='done', resolved_utc_ms=7 WHERE state='open'");
    swap(&c, 0, 1);
    assert_eq!(c.open_in("m07_moc"), 0);
}

// Ca 2: lý do khác thì mở lại với ngày mới, đứng đầu danh sách.
#[test]
fn a_new_reason_reopens_with_a_new_date_at_the_top() {
    let c = Case::new();
    c.app.call("lib_volume_delete", c.delete_volume("archive"));
    resolve(&c, "m07_moc", "done");
    // Chương 2 ra sau Chương 4 khi Quyển còn ở Lưu trữ: biên cuối vẫn mất, chưa có gì mới.
    c.app.call(
        "lib_chapter_move",
        c.move_chapter(c.chapters[1], None, None),
    );
    age(&c);
    c.app.call("vault_restore", c.restore(c.volume));
    assert_eq!(work(&c, "m07_moc", "empty_range"), row("open", false));
    let page = c
        .app
        .call("lib_review_list", json!({"state":"open","limit":24}));
    let newest = page["items"][0]["created_utc_ms"].as_i64().unwrap();
    assert!(newest > 1, "{page}");
}

// Ca 3: app tự đóng thì nguyên nhân trở lại là mở lại, ngày mới.
#[test]
fn work_closed_by_the_app_reopens_with_a_new_date() {
    let c = Case::new();
    c.app.call("lib_volume_delete", c.delete_volume("archive"));
    c.app.call("vault_restore", c.restore(c.volume));
    assert_eq!((c.open_in("m06_prop"), c.open_in("m07_moc")), (0, 0));
    age(&c);
    c.app.call("lib_volume_delete", c.delete_volume("archive"));
    assert_eq!(work(&c, "m06_prop", "chapter_archived"), row("open", false));
    assert_eq!(work(&c, "m07_moc", "boundary_missing"), row("open", false));
}

// Ca 3b: nguyên nhân đã hết thì dấu của tác giả cũng hết, ở cả mệnh đề và dữ kiện.
#[test]
fn a_cause_that_went_away_and_came_back_is_new_work() {
    for state in ["done", "dismissed"] {
        let c = Case::new();
        c.app.call("lib_volume_delete", c.delete_volume("archive"));
        resolve(&c, "m06_prop", state);
        resolve(&c, "m07_moc", state);
        c.app.call("vault_restore", c.restore(c.volume));
        age(&c);
        c.app.call("lib_volume_delete", c.delete_volume("archive"));
        assert_eq!(work(&c, "m06_prop", "chapter_archived"), row("open", false));
        assert_eq!(work(&c, "m07_moc", "boundary_missing"), row("open", false));
    }
}

// Ca 3b: giờ của cảnh. Cảnh ra trước cảnh đầu tiên có giờ thì hết bị nhắc.
#[test]
fn scene_time_work_is_new_after_its_cause_went_away() {
    for state in ["done", "dismissed"] {
        let c = Case::new();
        assert_eq!(resolve(&c, "m05_cal", state), 2);
        let there = c.move_chapter(c.chapters[2], None, Some(c.chapters[1]));
        c.app.call("lib_chapter_move", there);
        assert_eq!(c.open_in("m05_cal"), 0);
        age(&c);
        let back = c.move_chapter(c.chapters[2], Some(c.volume), Some(c.chapters[3]));
        c.app.call("lib_chapter_move", back);
        assert_eq!(work(&c, "m05_cal", "start"), row("open", false), "{state}");
        assert_eq!(work(&c, "m05_cal", "end"), row("open", false), "{state}");
    }
}

// Ca 3c: hoàn tác lượt đánh dấu giữ ngày cũ, và việc đang mở không còn dấu ai đóng.
#[test]
fn undoing_a_mark_keeps_the_date() {
    let c = Case::new();
    c.app.call("lib_volume_delete", c.delete_volume("archive"));
    let item = "SELECT lower(hex(item_id)) FROM review_queue WHERE source_part='m07_moc'";
    let Stored::Text(item) = c.rows(item).remove(0).remove(0) else {
        unreachable!()
    };
    age(&c);
    mark(&c, &item, "open", "done");
    mark(&c, &item, "done", "open");
    assert_eq!(work(&c, "m07_moc", "boundary_missing"), row("open", true));
    // Đánh dấu lại rồi đổi chỗ: vẫn là việc cũ của tác giả.
    mark(&c, &item, "open", "dismissed");
    swap(&c, 0, 1);
    assert_eq!(
        work(&c, "m07_moc", "boundary_missing"),
        row("dismissed", true)
    );
}
