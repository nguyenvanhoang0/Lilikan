//! Bảng ca của P-B89, bằng mốc dựng sẵn.

use std::time::Duration;

use super::{Event, Mark, Verdict, accept_checkpoint, classify, classify_at, record, report};

const CUTOFF: Duration = Duration::from_secs(15);
const REPLACEMENT: u32 = 1;

fn marks(generation: u32, events: &[(u64, Event)]) -> Vec<Mark> {
    events
        .iter()
        .map(|&(at_ms, event)| Mark {
            generation,
            at_us: at_ms * 1_000,
            event,
        })
        .collect()
}

fn verdict(events: &[(u64, Event)]) -> Verdict {
    classify(&marks(REPLACEMENT, events), REPLACEMENT, CUTOFF)
}

const ATTACHED: (u64, Event) = (100, Event::ListenerAttached);
const CALLED: (u64, Event) = (110, Event::NavigateCalled);
const STARTED: (u64, Event) = (120, Event::Starting { id: 7 });
const DONE: Event = Event::Completed {
    id: 7,
    success: true,
    status: 0,
};

fn is_inconclusive(verdict: Verdict) -> bool {
    matches!(verdict, Verdict::Inconclusive { .. })
}

// Nghiệm thu P-B89, ca 1: listener có trước lệnh điều hướng thì vắng mốc bắt đầu là bằng chứng.
#[test]
fn b89_01_navigation_that_never_starts() {
    assert_eq!(verdict(&[ATTACHED, CALLED]), Verdict::NotStarted);
    // Trang trống dựng trước tải xong rồi mới gọi điều hướng: mốc của nó không thay trang thật.
    let blank = Event::Completed {
        id: 6,
        success: true,
        status: 0,
    };
    assert_eq!(
        verdict(&[ATTACHED, (105, blank), CALLED]),
        Verdict::NotStarted
    );
}

// Nghiệm thu P-B89, ca 2: báo kèm mốc cuối.
#[test]
fn b89_02_navigation_that_never_completes() {
    let last = marks(REPLACEMENT, &[STARTED])[0];
    assert_eq!(
        verdict(&[ATTACHED, CALLED, STARTED]),
        Verdict::Hung { last }
    );
    // Kết thúc của lượt điều hướng khác (trang trống) không khép lượt này.
    let other = Event::Completed {
        id: 6,
        success: false,
        status: 9,
    };
    assert!(matches!(
        verdict(&[ATTACHED, CALLED, STARTED, (130, other)]),
        Verdict::Hung { .. }
    ));
    // Kết thúc ghi sau hạn không đổi kết luận tại hạn.
    assert!(matches!(
        verdict(&[ATTACHED, CALLED, STARTED, (15_000, DONE)]),
        Verdict::Hung { .. }
    ));
}

// Nghiệm thu P-B89, ca 3.
#[test]
fn b89_03_completion_without_tauri_finished() {
    let events = [ATTACHED, CALLED, STARTED, (300, DONE)];
    assert_eq!(verdict(&events), Verdict::MissingFinished);
}

// Nghiệm thu P-B89, ca 4: Tauri vẫn báo `Finished` khi điều hướng lỗi.
#[test]
fn b89_04_failed_navigation_is_not_loaded() {
    let failed = Event::Completed {
        id: 7,
        success: false,
        status: 13,
    };
    let events = [
        ATTACHED,
        CALLED,
        STARTED,
        (300, failed),
        (301, Event::TauriFinished),
    ];
    assert_eq!(verdict(&events), Verdict::Failed { status: 13 });
}

// Nghiệm thu P-B89, ca 5: mốc đến muộn của trang cũ không tính cho cửa sổ thay.
#[test]
fn b89_05_old_page_marks_do_not_count_for_the_replacement() {
    let mut all = marks(
        0,
        &[
            STARTED,
            (400, DONE),
            (401, Event::TauriFinished),
            (402, Event::PageReady),
        ],
    );
    all.extend(marks(REPLACEMENT, &[ATTACHED, CALLED]));
    assert_eq!(classify(&all, REPLACEMENT, CUTOFF), Verdict::NotStarted);
    assert_eq!(classify(&all, 0, CUTOFF), Verdict::Loaded);

    let old = r#"{"name":"replacement-page-ready","generation":0}"#;
    let current = r#"{"name":"replacement-page-ready","generation":1}"#;
    assert_eq!(accept_checkpoint(old, REPLACEMENT), None);
    assert_eq!(
        accept_checkpoint(current, REPLACEMENT).as_deref(),
        Some("replacement-page-ready")
    );
    // Hồi quy: ca cũ gửi tên trần.
    assert_eq!(
        accept_checkpoint(r#""ready""#, REPLACEMENT).as_deref(),
        Some("ready")
    );
}

// Nghiệm thu P-B89, ca 6: vắng mốc bắt đầu mà listener muộn, trùng lúc, hoặc thiếu một trong hai mốc.
#[test]
fn b89_06_late_listener_is_inconclusive() {
    let cases: [&[(u64, Event)]; 5] = [
        &[],
        &[ATTACHED],
        &[CALLED],
        &[(110, Event::ListenerAttached), CALLED],
        &[(500, Event::ListenerAttached), CALLED],
    ];
    for events in cases {
        assert!(is_inconclusive(verdict(events)), "{events:?}");
    }
}

// Mốc mâu thuẫn thì không chọn bên nào (phieu-viec.md, Đáp án độc lập với điều cần kiểm).
#[test]
fn b89_contradictory_marks_are_inconclusive() {
    let cases: [&[(u64, Event)]; 3] = [
        &[ATTACHED, CALLED, (300, DONE)],
        &[ATTACHED, CALLED, (300, Event::PageReady)],
        &[ATTACHED, CALLED, STARTED, (300, Event::TauriFinished)],
    ];
    for events in cases {
        assert!(is_inconclusive(verdict(events)), "{events:?}");
    }
}

#[test]
fn b89_loaded_page_must_also_answer() {
    let mut events = vec![
        ATTACHED,
        CALLED,
        STARTED,
        (300, DONE),
        (301, Event::TauriFinished),
    ];
    assert_eq!(verdict(&events), Verdict::PageSilent);
    events.push((320, Event::PageReady));
    assert_eq!(verdict(&events), Verdict::Loaded);
}

// Lượt chờ đã đạt trong khi trang đang tải lại: chưa tới hạn thì không gọi là treo.
#[test]
fn b89_unfinished_navigation_before_the_deadline_is_pending() {
    let marks = marks(REPLACEMENT, &[ATTACHED, CALLED, STARTED]);
    let before = CUTOFF - Duration::from_millis(1);
    assert_eq!(
        classify_at(&marks, REPLACEMENT, CUTOFF, before),
        Verdict::Pending
    );
    assert!(matches!(
        classify_at(&marks, REPLACEMENT, CUTOFF, CUTOFF),
        Verdict::Hung { .. }
    ));
}

// Mốc cuối cho biết lượt treo trước hay sau lúc WebView2 xin trang từ app.
#[test]
fn b89_hung_navigation_names_the_page_request() {
    let requested = (140, Event::PageRequested);
    assert_eq!(
        verdict(&[ATTACHED, CALLED, STARTED, requested]),
        Verdict::Hung {
            last: marks(REPLACEMENT, &[requested])[0]
        }
    );
}

#[test]
fn b89_report_reads_back_recorded_marks() {
    let data = tempfile::tempdir().unwrap();
    for mark in marks(
        REPLACEMENT,
        &[
            ATTACHED,
            CALLED,
            STARTED,
            (300, DONE),
            (301, Event::TauriFinished),
        ],
    ) {
        let at = Duration::from_micros(mark.at_us);
        record(data.path(), mark.generation, at, mark.event);
    }
    let mut output = Vec::new();
    report(&mut output, data.path(), REPLACEMENT, CUTOFF, CUTOFF).unwrap();
    let output = String::from_utf8(output).unwrap();
    let trace: serde_json::Value =
        serde_json::from_str(output.strip_prefix("B89_NAVIGATION ").unwrap()).unwrap();
    assert_eq!(trace["result"]["verdict"], "page_silent", "{trace}");
    assert_eq!(trace["marks"].as_array().unwrap().len(), 5, "{trace}");
}
