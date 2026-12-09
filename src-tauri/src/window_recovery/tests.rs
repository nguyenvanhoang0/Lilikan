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
    state.acknowledge(request.id, ms(3000));
    assert!(state.expire(request.id, ms(3000)));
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
fn b16_a_third_renderer_failure_shows_the_dialog_and_retry_reloads_once() {
    let mut state = Lifecycle::default();
    assert_eq!(state.webview_failed(false, 2), Some(Action::Reload(1)));
    assert_eq!(state.webview_failed(false, 2), Some(Action::Reload(2)));
    assert_eq!(state.webview_failed(false, 2), Some(Action::Dialog));
    assert!(state.webview.keep_alive());
    assert_eq!(state.webview_failed(false, 2), None);
    assert_eq!(state.webview.retry(), Action::Reload(4));
    assert_eq!(state.webview_failed(false, 2), Some(Action::Dialog));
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
