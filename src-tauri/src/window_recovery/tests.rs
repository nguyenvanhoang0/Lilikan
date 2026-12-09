use super::{webview::Action, *};

fn ms(value: u64) -> Duration {
    Duration::from_millis(value)
}

#[test]
fn b16_expires_the_first_close_request_only_at_the_deadline() {
    // Ca 2, 4: yêu cầu thứ hai dùng hạn của lượt đầu; báo nhận đúng hạn không cứu lượt cũ.
    let mut state = Lifecycle::default();
    let request = state.request_close(ms(0), ms(3000)).unwrap();
    assert!(state.request_close(ms(1000), ms(3000)).is_none());
    assert!(!state.expire(request.id, ms(2999)));
    assert!(!state.exiting);
    state.acknowledge(request.id, ms(3000));
    assert!(state.expire(request.id, ms(3000)));
    assert!(state.exiting);
    assert!(!state.expire(request.id, ms(3001)));
}

#[test]
fn b16_acknowledgement_keeps_the_window_through_a_slow_save() {
    for received in [40, 2999] {
        let mut state = Lifecycle::default();
        let first = state.request_close(ms(0), ms(3000)).unwrap();
        state.acknowledge(first.id, ms(received));
        assert!(!state.expire(first.id, ms(3000)));
        assert!(!state.expire(first.id, ms(8000)));

        state.cancel(first.id);
        let second = state.request_close(ms(8000), ms(3000)).unwrap();
        state.acknowledge(first.id, ms(8010));
        state.cancel(first.id);
        assert!(state.expire(second.id, ms(11000)));
    }
}

#[test]
fn b16_a_new_close_after_acknowledgement_gets_its_own_deadline() {
    // Ca 12: lượt đã nhận có thể vẫn đang lưu khi tác giả bấm Alt+F4 lần nữa.
    for responds in [false, true] {
        let mut state = Lifecycle::default();
        let first = state.request_close(ms(0), ms(3000)).unwrap();
        state.acknowledge(first.id, ms(40));
        assert!(!state.expire(first.id, ms(3000)));

        let second = state.request_close(ms(8000), ms(3000)).unwrap();
        assert_ne!(second.id, first.id);
        state.acknowledge(first.id, ms(8001));
        state.cancel(first.id);
        assert!(state.request_close(ms(9000), ms(3000)).is_none());
        assert!(!state.expire(second.id, ms(10999)));
        if responds {
            state.acknowledge(second.id, ms(10999));
        }
        assert_eq!(state.expire(second.id, ms(11000)), !responds);
    }
}

#[test]
fn b16_only_the_adapter_can_exit_during_the_outcome_wait() {
    // Ca 13: cả báo nhận thành công muộn lẫn xác nhận bỏ phần đệm đều mất quyền đóng.
    let mut state = Lifecycle::default();
    let close = state.request_close(ms(0), ms(3000)).unwrap();
    assert!(state.expire(close.id, ms(3000)));
    state.acknowledge(close.id, ms(3100));
    for discard in [false, true] {
        assert!(!state.finish(CloseResult {
            id: close.id,
            discard
        }));
    }
    assert!(state.request_close(ms(3200), ms(3000)).is_none());
    assert!(state.exiting);
}

#[test]
fn b16_a_cancelled_close_allows_confirmed_discard_on_the_same_attempt() {
    let mut state = Lifecycle::default();
    let close = state.request_close(ms(0), ms(3000)).unwrap();
    state.acknowledge(close.id, ms(40));
    state.cancel(close.id);
    state.acknowledge(close.id, ms(50));
    assert!(!state.finish(CloseResult {
        id: close.id,
        discard: false
    }));
    assert!(state.finish(CloseResult {
        id: close.id,
        discard: true
    }));
    assert!(state.request_close(ms(80), ms(3000)).is_none());
}

#[test]
fn b16_a_third_renderer_failure_shows_the_dialog_and_retry_reloads_once() {
    let mut state = Lifecycle::default();
    assert_eq!(state.webview_failed(false, 2), Some(Action::Reload(1)));
    assert_eq!(state.webview_failed(false, 2), Some(Action::Reload(2)));
    assert_eq!(state.webview_failed(false, 2), Some(Action::Dialog));
    assert!(state.webview.keep_alive());
    assert_eq!(state.webview_failed(false, 2), None);
    assert_eq!(state.webview.retry(), Action::Reload(3));
    assert_eq!(state.webview_failed(false, 2), Some(Action::Dialog));
}

#[test]
fn b16_two_failed_replacements_use_the_two_automatic_attempts() {
    let mut state = Lifecycle::default();
    assert_eq!(state.webview_failed(true, 2), Some(Action::Recreate(1)));
    state.webview.replacement_finished(false);
    assert_eq!(state.webview_failed(true, 2), Some(Action::Recreate(2)));
    state.webview.replacement_finished(false);
    assert_eq!(state.webview_failed(true, 2), Some(Action::Dialog));
    assert_eq!(state.webview_failed(true, 2), None);
    assert_eq!(state.webview.retry(), Action::Recreate(3));
}

#[test]
fn b16_can_close_while_browser_replacement_waits() {
    // Ca 9: khi trang đã báo nhận rồi sập, lần đóng kế có hạn riêng.
    let mut state = Lifecycle::default();
    let old = state.request_close(ms(0), ms(3000)).unwrap();
    state.acknowledge(old.id, ms(40));
    assert_eq!(state.webview_failed(true, 2), Some(Action::Recreate(1)));
    let new = state.request_close(ms(100), ms(3000)).unwrap();
    assert!(!state.expire(old.id, ms(3000)));
    assert!(!state.expire(new.id, ms(3099)));
    assert!(state.expire(new.id, ms(3100)));
    state.webview.replacement_finished(true);
    assert_eq!(state.webview_failed(false, 2), None);
}
