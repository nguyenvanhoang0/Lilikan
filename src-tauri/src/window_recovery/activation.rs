//! Đưa cửa sổ hiện có lên trước và hỏi WebView còn phản hồi (P-B17).

use std::time::{Duration, Instant};

#[derive(Clone, Copy)]
struct Probe {
    id: u32,
    deadline: Instant,
}

#[derive(Default)]
enum Phase {
    #[default]
    Idle,
    Waiting(Probe),
    Dialog(u32),
}

#[derive(Default)]
pub(super) struct Activation {
    next_id: u32,
    phase: Phase,
}

impl Activation {
    fn start(&mut self, received_at: Instant, timeout: Duration) -> Option<Probe> {
        // Giữ hạn của lượt đầu khi nhiều lần mở chồng lúc chờ hoặc lúc hộp đang hiện.
        if !matches!(self.phase, Phase::Idle) {
            return None;
        }
        self.next_id = self.next_id.wrapping_add(1);
        let probe = Probe {
            id: self.next_id,
            deadline: received_at + timeout,
        };
        self.phase = Phase::Waiting(probe);
        Some(probe)
    }

    fn acknowledge(&mut self, id: u32, now: Instant) {
        if matches!(self.phase, Phase::Waiting(probe) if probe.id == id && now < probe.deadline) {
            self.phase = Phase::Idle;
        }
    }

    fn expire(&mut self, id: u32, now: Instant) -> bool {
        if matches!(self.phase, Phase::Waiting(probe) if probe.id == id && now >= probe.deadline) {
            self.phase = Phase::Dialog(id);
            return true;
        }
        false
    }

    fn dismiss(&mut self, id: u32) -> bool {
        if matches!(self.phase, Phase::Dialog(current) if current == id) {
            self.phase = Phase::Idle;
            return true;
        }
        false
    }
}

#[cfg(windows)]
mod desktop {
    use std::thread;

    use tauri::{
        AppHandle, Emitter, EventTarget, Listener, Manager, Runtime, UserAttentionType,
        WebviewWindow,
    };

    use super::*;
    use crate::window_recovery::{MAIN_WINDOW, WindowRecovery, windows};

    const QUERY: &str = "lilikan://window-activation";
    const ACKNOWLEDGEMENT: &str = "lilikan://window-activation-acknowledged";

    /// Nhận tín hiệu từ lần mở thứ hai. Trả callback trước khi thao tác với cửa sổ cũ.
    pub(crate) fn activate_existing<R: Runtime>(app: &AppHandle<R>) {
        let received_at = Instant::now();
        let handle = app.clone();
        tauri::async_runtime::spawn(async move {
            let app = handle.clone();
            let _ = handle.run_on_main_thread(move || activate(&app, received_at));
        });
    }

    pub(in crate::window_recovery) fn listen<R: Runtime>(app: &AppHandle<R>) {
        let app = app.clone();
        let handle = app.clone();
        app.listen(ACKNOWLEDGEMENT, move |event| {
            let now = Instant::now();
            let recovery = handle.state::<WindowRecovery>();
            if let Ok(id) = serde_json::from_str(event.payload())
                && let Ok(mut state) = recovery.lifecycle.lock()
            {
                state.activation.acknowledge(id, now);
            }
        });
    }

    fn activate<R: Runtime>(app: &AppHandle<R>, received_at: Instant) {
        let (Some(recovery), Some(window)) = (
            app.try_state::<WindowRecovery>(),
            app.get_webview_window(MAIN_WINDOW),
        ) else {
            return;
        };
        let probe = {
            let Ok(mut state) = recovery.lifecycle.lock() else {
                return;
            };
            if state.exiting {
                return;
            }
            state
                .activation
                .start(received_at, recovery.activation_timeout)
        };

        bring_forward(&window);
        if let Some(probe) = probe {
            // Đăng hạn trước khi gửi câu hỏi để kể cả WebView không nhận được vẫn có hộp sự cố.
            schedule(app.clone(), probe);
            let _ = window.emit_to(EventTarget::window(MAIN_WINDOW), QUERY, probe.id);
        }
    }

    fn bring_forward<R: Runtime>(window: &WebviewWindow<R>) {
        if window.is_minimized().unwrap_or(false) {
            // Windows giữ kích thước, vị trí và trạng thái phóng to khi khôi phục.
            let _ = window.unminimize();
        } else if !window.is_visible().unwrap_or(true) {
            let _ = window.show();
        }
        let _ = window.set_focus();
        let focused = window.is_focused().unwrap_or(false);
        let attention = !focused
            && window
                .request_user_attention(Some(UserAttentionType::Informational))
                .is_ok();
        #[cfg(test)]
        if let Some(control) = window.try_state::<ActivationControl>() {
            *control.focus.lock().unwrap() = Some(FocusOutcome { focused, attention });
        }
        #[cfg(not(test))]
        let _ = attention;
    }

    fn schedule<R: Runtime>(app: AppHandle<R>, probe: Probe) {
        #[cfg(test)]
        if let Some(control) = app.try_state::<ActivationControl>()
            && control.manual_timer
        {
            *control.timer.lock().unwrap() = Some(probe);
            return;
        }
        thread::spawn(move || {
            thread::sleep(probe.deadline.saturating_duration_since(Instant::now()));
            let handle = app.clone();
            let _ = app.run_on_main_thread(move || {
                check_deadline(&handle, probe, Instant::now());
            });
        });
    }

    fn check_deadline<R: Runtime>(app: &AppHandle<R>, probe: Probe, now: Instant) -> bool {
        let recovery = app.state::<WindowRecovery>();
        let count = recovery.lifecycle.lock().ok().and_then(|mut state| {
            (!state.exiting && state.activation.expire(probe.id, now)).then_some(state.reloaded)
        });
        if let Some(count) = count {
            let handle = app.clone();
            let on_choice = move |reload| {
                let app = handle.clone();
                let _ = handle.run_on_main_thread(move || dismiss(&app, probe.id, count, reload));
            };
            #[cfg(test)]
            if let Some(control) = app.try_state::<ActivationControl>()
                && let Some(show_dialog) = &control.show_dialog
            {
                show_dialog(Box::new(on_choice));
                return true;
            }
            windows::show_unresponsive(on_choice);
            return true;
        }
        false
    }

    fn dismiss<R: Runtime>(app: &AppHandle<R>, id: u32, count: u32, reload: bool) {
        let recovery = app.state::<WindowRecovery>();
        let should_reload = recovery.lifecycle.lock().is_ok_and(|mut state| {
            state.activation.dismiss(id)
                && reload
                && !state.exiting
                && !state.webview.keep_alive()
                && state.reloaded == count
        });
        if should_reload && let Some(window) = app.get_webview_window(MAIN_WINDOW) {
            // Đây là yêu cầu của tác giả, không tiêu lượt tự tải lại do sập.
            let _ = windows::reload_page(&window);
        }
    }

    #[cfg(test)]
    #[derive(Clone, Copy)]
    pub(crate) struct FocusOutcome {
        pub(crate) focused: bool,
        pub(crate) attention: bool,
    }

    #[cfg(test)]
    type DialogReply = Box<dyn FnOnce(bool) + Send>;

    #[cfg(test)]
    type ShowDialog = Box<dyn Fn(DialogReply) + Send + Sync>;

    #[cfg(test)]
    #[derive(Default)]
    pub(crate) struct ActivationControl {
        manual_timer: bool,
        timer: std::sync::Mutex<Option<Probe>>,
        focus: std::sync::Mutex<Option<FocusOutcome>>,
        show_dialog: Option<ShowDialog>,
    }

    #[cfg(test)]
    impl ActivationControl {
        pub(crate) fn new(manual_timer: bool) -> Self {
            Self {
                manual_timer,
                ..Self::default()
            }
        }

        pub(crate) fn with_dialog(
            mut self,
            show_dialog: impl Fn(DialogReply) + Send + Sync + 'static,
        ) -> Self {
            self.show_dialog = Some(Box::new(show_dialog));
            self
        }

        pub(crate) fn focus(&self) -> Option<FocusOutcome> {
            *self.focus.lock().unwrap()
        }

        pub(crate) fn idle<R: Runtime>(app: &AppHandle<R>) -> bool {
            matches!(
                app.state::<WindowRecovery>()
                    .lifecycle
                    .lock()
                    .unwrap()
                    .activation
                    .phase,
                Phase::Idle
            )
        }

        pub(crate) fn advance<R: Runtime>(&self, app: &AppHandle<R>, elapsed: Duration) -> bool {
            let probe = self
                .timer
                .lock()
                .unwrap()
                .expect("expected the actual launch probe");
            let received_at = probe.deadline - app.state::<WindowRecovery>().activation_timeout;
            check_deadline(app, probe, received_at + elapsed)
        }
    }
}

#[cfg(all(test, windows))]
pub(crate) use desktop::ActivationControl;
#[cfg(windows)]
pub(crate) use desktop::activate_existing;
#[cfg(windows)]
pub(super) use desktop::listen;

#[cfg(test)]
mod tests {
    use super::*;

    fn timeout() -> Duration {
        Duration::from_millis(
            crate::default_parameter("cua_so", "hoi_giao_dien_toi_da")
                .unwrap()
                .try_into()
                .unwrap(),
        )
    }

    // Nghiệm thu P-B17, ca 4: cùng một hạn, đúng hai phía của biên và bỏ phản hồi trễ.
    #[test]
    fn b17_coalesces_until_the_first_probe_expires() {
        let start = Instant::now();
        let mut activation = Activation::default();
        let probe = activation.start(start, timeout()).unwrap();
        let before = probe.deadline - Duration::from_millis(1);
        assert!(
            activation
                .start(start + Duration::from_millis(200), timeout())
                .is_none()
        );
        assert!(!activation.expire(probe.id, before));
        activation.acknowledge(probe.id, probe.deadline);
        assert!(activation.expire(probe.id, probe.deadline));
        assert!(!activation.expire(probe.id, probe.deadline));
        assert!(activation.start(probe.deadline, timeout()).is_none());
        assert!(activation.dismiss(probe.id));
        assert!(activation.start(probe.deadline, timeout()).is_some());
    }

    // Nghiệm thu P-B17, ca 6: phản hồi cũ không trả lời câu hỏi của lượt mới.
    #[test]
    fn b17_acknowledges_two_healthy_launches_without_a_dialog() {
        let start = Instant::now();
        let mut activation = Activation::default();
        let first = activation.start(start, timeout()).unwrap();
        activation.acknowledge(first.id, start);
        let later = start + Duration::from_millis(200);
        let second = activation.start(later, timeout()).unwrap();
        activation.acknowledge(first.id, later);
        assert!(activation.start(later, timeout()).is_none());
        activation.acknowledge(second.id, later);
        assert!(!activation.expire(first.id, first.deadline));
        assert!(!activation.expire(second.id, second.deadline));
    }
}
