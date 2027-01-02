//! Đưa cửa sổ hiện có lên trước và hỏi WebView còn phản hồi (P-B17).

use std::{
    sync::Mutex,
    time::{Duration, Instant},
};

use super::webview;

// Tin hỏi và tin trả lời dùng chung với `hang.rs`.
pub(super) const QUERY: &str = "lilikan://window-activation";
pub(super) const ACKNOWLEDGEMENT: &str = "lilikan://window-activation-acknowledged";
pub(super) const READY: &str = "lilikan://window-activation-ready";

#[derive(Clone, Copy)]
struct Probe {
    id: u32,
    deadline: Instant,
}

#[derive(Default)]
enum Phase {
    #[default]
    Idle,
    Waiting {
        probe: Probe,
        armed: bool,
        sent: bool,
    },
    /// Hộp đang mở; `answered` là trang đã trả lời muộn câu hỏi của chính lượt này.
    Dialog { id: u32, answered: bool },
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
        Some(self.hold_until(received_at + timeout))
    }

    fn hold_until(&mut self, deadline: Instant) -> Probe {
        let probe = Probe {
            id: self.next_id(),
            deadline,
        };
        self.phase = Phase::Waiting {
            probe,
            armed: false,
            sent: false,
        };
        probe
    }

    /// Mã cho mọi câu hỏi gửi tới trang, để câu trả lời của lượt này không khép lượt khác.
    pub(super) fn next_id(&mut self) -> u32 {
        self.next_id = self.next_id.wrapping_add(1);
        self.next_id
    }

    pub(super) fn dialog_open(&self) -> bool {
        matches!(self.phase, Phase::Dialog { .. })
    }

    pub(super) fn page_recovered(&self) -> bool {
        matches!(self.phase, Phase::Dialog { answered: true, .. })
    }

    #[cfg(test)]
    pub(super) fn show_dialog_for_test(&mut self, now: Instant, timeout: Duration) {
        let probe = self.start(now, timeout).unwrap();
        assert!(self.expire(probe.id, probe.deadline));
    }

    pub(super) fn detach_window(&mut self) {
        match self.phase {
            Phase::Waiting {
                probe, armed: true, ..
            } => {
                // Bộ hẹn và ACK của cửa sổ cũ hết hiệu lực, nhưng hạn của lượt mở còn nguyên.
                self.hold_until(probe.deadline);
            }
            Phase::Dialog { .. } => self.clear(),
            _ => {}
        }
    }

    fn arm_pending(&mut self) -> Option<Probe> {
        let Phase::Waiting { probe, armed, .. } = &mut self.phase else {
            return None;
        };
        if *armed {
            return None;
        }
        *armed = true;
        Some(*probe)
    }

    fn send_pending(&mut self, now: Instant) -> Option<Probe> {
        let Phase::Waiting {
            probe,
            armed: true,
            sent,
        } = &mut self.phase
        else {
            return None;
        };
        if *sent || now >= probe.deadline {
            return None;
        }
        *sent = true;
        Some(*probe)
    }

    pub(super) fn clear(&mut self) {
        self.phase = Phase::Idle;
    }

    fn acknowledge(&mut self, id: u32, now: Instant) {
        if matches!(self.phase, Phase::Waiting { probe, sent: true, .. } if probe.id == id && now < probe.deadline)
        {
            self.clear();
        } else if let Phase::Dialog {
            id: current,
            answered,
        } = &mut self.phase
            && *current == id
        {
            // Hộp vẫn mở để tác giả chọn, nhưng trang đã sống lại.
            *answered = true;
        }
    }

    fn expire(&mut self, id: u32, now: Instant) -> bool {
        if matches!(self.phase, Phase::Waiting { probe, .. } if probe.id == id && now >= probe.deadline)
        {
            self.phase = Phase::Dialog {
                id,
                answered: false,
            };
            return true;
        }
        false
    }

    fn dismiss(&mut self, id: u32) -> bool {
        if self.is_showing(id) {
            self.clear();
            return true;
        }
        false
    }

    fn is_showing(&self, id: u32) -> bool {
        matches!(self.phase, Phase::Dialog { id: current, .. } if current == id)
    }
}

impl super::Lifecycle {
    fn begin_activation_dialog(&mut self, id: u32, now: Instant) -> Option<u32> {
        (self.can_probe_on_activation()
            && !self.webview.replacing
            && self.activation.expire(id, now))
        .then_some(self.reloaded)
    }

    /// Tác giả bấm «Mở lại giao diện»; `answered` là trang đã trả lời khi hộp còn mở.
    #[cfg(test)]
    pub(super) fn choose_reload_for_test(&mut self, answered: bool) -> Option<webview::Action> {
        let now = Instant::now();
        self.activation.show_dialog_for_test(now, Duration::ZERO);
        let id = self.activation.next_id;
        if answered {
            self.activation.acknowledge(id, now);
        }
        self.replace_after_activation(id, self.reloaded, true)
    }

    /// Việc làm sau khi tác giả đáp hộp. «Mở lại giao diện» không tiêu lượt tự mở lại do sập.
    fn replace_after_activation(
        &mut self,
        id: u32,
        count: u32,
        reload: bool,
    ) -> Option<webview::Action> {
        let answered = self.activation.page_recovered();
        let wanted = self.activation.dismiss(id)
            && reload
            && self.can_probe_on_activation()
            && !self.webview.keep_alive()
            && self.reloaded == count;
        wanted.then(|| {
            self.hang.close();
            self.webview.note_hang();
            if answered {
                // Trang sống thì tải lại như P-B17, để nó kịp lưu chữ vừa gõ trước khi mất.
                webview::Action::Reload(self.reloaded)
            } else {
                self.webview.replace_on_request()
            }
        })
    }
}

// ACK và điểm gọi hiện hộp dùng cùng vòng lặp UI. Có thể dựng cửa sổ ẩn trước bước này.
fn present_if_current(lifecycle: &Mutex<super::Lifecycle>, id: u32, show: impl FnOnce()) {
    if lifecycle.lock().is_ok_and(|state| {
        state.can_probe_on_activation()
            && !state.webview.replacing
            && state.activation.is_showing(id)
    }) {
        show();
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
    use crate::window_recovery::{MAIN_WINDOW, WindowRecovery, perform_webview_action, windows};

    /// Nhận tín hiệu từ lần mở thứ hai. Trả callback trước khi thao tác với cửa sổ cũ.
    pub(crate) fn activate_existing<R: Runtime>(app: &AppHandle<R>) {
        let Some(recovery) = app.try_state::<WindowRecovery>() else {
            return;
        };
        let received_at = now(app);
        #[cfg(test)]
        let control = app.try_state::<ActivationControl>();
        #[cfg(test)]
        let (receipt, received_at) = control
            .as_ref()
            .map_or((0, received_at), |control| control.receive(received_at));
        // Giữ lượt đầu tại điểm nhận. Tác vụ gửi lên vòng native có thể chạy đảo thứ tự.
        if let Ok(mut state) = recovery.lifecycle.lock()
            && state.can_probe_on_activation()
        {
            state
                .activation
                .start(received_at, recovery.activation_timeout);
        }
        let handle = app.clone();
        let post = move || {
            let app = handle.clone();
            let _ = handle.run_on_main_thread(move || {
                activate(&app, true);
                #[cfg(test)]
                if let Some(control) = app.try_state::<ActivationControl>()
                    && let Some(forwarded) = &control.forwarded
                {
                    forwarded(receipt);
                }
            });
        };
        #[cfg(test)]
        if let Some(control) = control.as_ref()
            && let Some(reorder) = &control.reorder
        {
            (reorder.post)(receipt, Box::new(post));
            return;
        }
        tauri::async_runtime::spawn(async move { post() });
    }

    pub(crate) fn listen<R: Runtime>(app: &AppHandle<R>) {
        let handle = app.clone();
        app.listen(READY, move |event| {
            let Ok(generation) = serde_json::from_str(event.payload()) else {
                return;
            };
            #[cfg(test)]
            if let Some(control) = handle.try_state::<ActivationControl>()
                && let Some(defer) = &control.defer_ready
            {
                let app = handle.clone();
                defer(Box::new(move || post_ready(&app, generation)));
                return;
            }
            post_ready(&handle, generation);
        });
        let app = app.clone();
        let handle = app.clone();
        app.listen(ACKNOWLEDGEMENT, move |event| {
            let now = now(&handle);
            let recovery = handle.state::<WindowRecovery>();
            if let Ok(id) = serde_json::from_str(event.payload())
                && let Ok(mut state) = recovery.lifecycle.lock()
            {
                state.activation.acknowledge(id, now);
            }
        });
    }

    fn post_ready<R: Runtime>(app: &AppHandle<R>, generation: u32) {
        let handle = app.clone();
        let _ = app.run_on_main_thread(move || {
            apply_ready(&handle, generation);
            #[cfg(test)]
            if let Some(control) = handle.try_state::<ActivationControl>()
                && let Some(processed) = &control.ready_processed
            {
                processed();
            }
        });
    }

    fn apply_ready<R: Runtime>(app: &AppHandle<R>, generation: u32) {
        let recovery = app.state::<WindowRecovery>();
        let Ok(mut state) = recovery.lifecycle.lock() else {
            return;
        };
        if state.activation_generation != generation || state.exiting {
            return;
        }
        state.activation_ready = true;
        drop(state);
        if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
            emit_query(&window, false);
        }
    }

    /// Cửa sổ native đã cài xong, lúc khởi động hoặc sau khi dựng lại.
    pub(crate) fn resume_activation<R: Runtime>(app: &AppHandle<R>) {
        activate(app, false);
    }

    fn activate<R: Runtime>(app: &AppHandle<R>, from_launch: bool) {
        let (Some(recovery), Some(window)) = (
            app.try_state::<WindowRecovery>(),
            app.get_webview_window(MAIN_WINDOW),
        ) else {
            return;
        };
        let timer = {
            let Ok(mut state) = recovery.lifecycle.lock() else {
                return;
            };
            if state.exiting || state.webview.replacing {
                return;
            }
            state.activation.arm_pending()
        };
        if !from_launch && timer.is_none() {
            return;
        }

        bring_forward(&window);
        if let Some(probe) = timer {
            // Hạn bắt đầu từ lúc nhận lần mở đầu và không phụ thuộc READY.
            schedule(app.clone(), probe);
        }
        emit_query(&window, from_launch);
    }

    fn emit_query<R: Runtime>(window: &WebviewWindow<R>, allow_focus_only: bool) {
        let app = window.app_handle();
        let recovery = app.state::<WindowRecovery>();
        let query = {
            let Ok(mut state) = recovery.lifecycle.lock() else {
                return;
            };
            if state.exiting || state.webview.replacing || !state.activation_ready {
                return;
            }
            state
                .activation
                .send_pending(now(app))
                .map(|probe| probe.id)
        };
        #[cfg(test)]
        if query.is_some()
            && let Some(control) = app.try_state::<ActivationControl>()
        {
            control
                .pings
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
        // Payload rỗng chỉ chuyển focus, kể cả về hộp xác nhận đóng đã có.
        if query.is_some() || allow_focus_only {
            let _ = window.emit_to(EventTarget::window(MAIN_WINDOW), QUERY, query);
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
        let current = now(&app);
        if current >= probe.deadline {
            check_deadline(&app, probe, current);
            return;
        }
        #[cfg(test)]
        if let Some(control) = app.try_state::<ActivationControl>()
            && control.manual_timer
        {
            control.timers.lock().unwrap().push(probe);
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

    fn now<R: Runtime>(app: &AppHandle<R>) -> Instant {
        #[cfg(test)]
        if let Some(control) = app.try_state::<ActivationControl>()
            && let Some(clock) = &control.clock
        {
            return *clock.current.lock().unwrap();
        }
        #[cfg(not(test))]
        let _ = app;
        Instant::now()
    }

    fn check_deadline<R: Runtime>(app: &AppHandle<R>, probe: Probe, now: Instant) -> bool {
        let recovery = app.state::<WindowRecovery>();
        let Some(count) = recovery
            .lifecycle
            .lock()
            .ok()
            .and_then(|mut state| state.begin_activation_dialog(probe.id, now))
        else {
            return false;
        };
        let handle = app.clone();
        let present = move || {
            let app = handle.clone();
            let _ = handle.run_on_main_thread(move || {
                present_unresponsive(&app, probe.id, count);
                #[cfg(test)]
                if let Some(control) = app.try_state::<ActivationControl>()
                    && let Some(processed) = &control.dialog_processed
                {
                    processed();
                }
            });
        };
        #[cfg(test)]
        if let Some(control) = app.try_state::<ActivationControl>()
            && let Some(defer) = &control.defer_dialog
        {
            defer(Box::new(present));
            return true;
        }
        tauri::async_runtime::spawn(async move { present() });
        true
    }

    fn present_unresponsive<R: Runtime>(app: &AppHandle<R>, id: u32, count: u32) {
        #[cfg(test)]
        let recovery = app.state::<WindowRecovery>();
        let handle = app.clone();
        let on_choice = move |reload| {
            let app = handle.clone();
            let _ = handle.run_on_main_thread(move || dismiss(&app, id, count, reload));
        };
        #[cfg(test)]
        if let Some(control) = app.try_state::<ActivationControl>()
            && let Some(show_dialog) = &control.show_dialog
        {
            present_if_current(&recovery.lifecycle, id, || show_dialog(Box::new(on_choice)));
            return;
        }
        let handle = app.clone();
        windows::show_unresponsive(
            app,
            id,
            move |show| present_if_current(&handle.state::<WindowRecovery>().lifecycle, id, show),
            on_choice,
        );
    }

    fn dismiss<R: Runtime>(app: &AppHandle<R>, id: u32, count: u32, reload: bool) {
        let recovery = app.state::<WindowRecovery>();
        let action = recovery
            .lifecycle
            .lock()
            .ok()
            .and_then(|mut state| state.replace_after_activation(id, count, reload));
        if let Some(action) = action {
            #[cfg(test)]
            if let Some(control) = app.try_state::<ActivationControl>() {
                control
                    .reloads
                    .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }
            perform_webview_action(app, action, windows::perform);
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
    type PostActivation = Box<dyn FnOnce() + Send>;

    #[cfg(test)]
    struct ReorderActivation {
        first: Instant,
        post: Box<dyn Fn(usize, PostActivation) + Send + Sync>,
    }

    #[cfg(test)]
    struct ActivationClock {
        start: Instant,
        current: Mutex<Instant>,
    }

    #[cfg(test)]
    #[derive(Default)]
    pub(crate) struct ActivationControl {
        manual_timer: bool,
        timers: Mutex<Vec<Probe>>,
        clock: Option<ActivationClock>,
        focus: std::sync::Mutex<Option<FocusOutcome>>,
        show_dialog: Option<ShowDialog>,
        defer_dialog: Option<Box<dyn Fn(PostActivation) + Send + Sync>>,
        dialog_processed: Option<Box<dyn Fn() + Send + Sync>>,
        defer_ready: Option<Box<dyn Fn(PostActivation) + Send + Sync>>,
        ready_processed: Option<Box<dyn Fn() + Send + Sync>>,
        pings: std::sync::atomic::AtomicUsize,
        reloads: std::sync::atomic::AtomicUsize,
        received: std::sync::atomic::AtomicUsize,
        forwarded: Option<Box<dyn Fn(usize) + Send + Sync>>,
        reorder: Option<ReorderActivation>,
    }

    #[cfg(test)]
    impl ActivationControl {
        pub(crate) fn new(manual_timer: bool) -> Self {
            Self {
                manual_timer,
                ..Self::default()
            }
        }

        pub(crate) fn with_manual_clock(mut self) -> Self {
            let start = Instant::now();
            self.clock = Some(ActivationClock {
                start,
                current: Mutex::new(start),
            });
            self
        }

        pub(crate) fn with_dialog(
            mut self,
            show_dialog: impl Fn(DialogReply) + Send + Sync + 'static,
        ) -> Self {
            self.show_dialog = Some(Box::new(show_dialog));
            self
        }

        pub(crate) fn with_deferred_dialog(
            mut self,
            defer: impl Fn(PostActivation) + Send + Sync + 'static,
            processed: impl Fn() + Send + Sync + 'static,
        ) -> Self {
            self.defer_dialog = Some(Box::new(defer));
            self.dialog_processed = Some(Box::new(processed));
            self
        }

        pub(crate) fn with_deferred_ready(
            mut self,
            defer: impl Fn(PostActivation) + Send + Sync + 'static,
            processed: impl Fn() + Send + Sync + 'static,
        ) -> Self {
            self.defer_ready = Some(Box::new(defer));
            self.ready_processed = Some(Box::new(processed));
            self
        }

        pub(crate) fn observed_pings(&self) -> usize {
            self.pings.load(std::sync::atomic::Ordering::Relaxed)
        }

        pub(crate) fn observed_reloads(&self) -> usize {
            self.reloads.load(std::sync::atomic::Ordering::Relaxed)
        }

        pub(crate) fn close_acknowledged<R: Runtime>(app: &AppHandle<R>) -> bool {
            app.state::<WindowRecovery>()
                .lifecycle
                .lock()
                .unwrap()
                .close
                .is_some_and(|close| {
                    matches!(
                        close.phase,
                        crate::window_recovery::ClosePhase::Acknowledged
                    )
                })
        }

        pub(crate) fn focus(&self) -> Option<FocusOutcome> {
            *self.focus.lock().unwrap()
        }

        pub(crate) fn timer_count(&self) -> usize {
            self.timers.lock().unwrap().len()
        }

        pub(crate) fn with_forwarded(
            mut self,
            observe: impl Fn(usize) + Send + Sync + 'static,
        ) -> Self {
            self.forwarded = Some(Box::new(observe));
            self
        }

        pub(crate) fn with_reordered_delivery(
            mut self,
            post: impl Fn(usize, PostActivation) + Send + Sync + 'static,
        ) -> Self {
            self.reorder = Some(ReorderActivation {
                first: self
                    .clock
                    .as_ref()
                    .map_or_else(Instant::now, |clock| clock.start),
                post: Box::new(post),
            });
            self
        }

        fn receive(&self, observed: Instant) -> (usize, Instant) {
            let receipt = self
                .received
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed)
                + 1;
            let received_at = match (&self.reorder, receipt) {
                (Some(reorder), 1) => reorder.first,
                (Some(reorder), 2) => reorder.first + Duration::from_millis(200),
                _ => observed,
            };
            (receipt, received_at)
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
            let probe = self.timers.lock().unwrap().last().copied();
            let received_at = self
                .reorder
                .as_ref()
                .filter(|_| self.received.load(std::sync::atomic::Ordering::Relaxed) <= 2)
                .map(|reorder| reorder.first)
                .or_else(|| {
                    probe.map(|probe| {
                        probe.deadline - app.state::<WindowRecovery>().activation_timeout
                    })
                })
                .or_else(|| self.clock.as_ref().map(|clock| clock.start));
            let Some(received_at) = received_at else {
                return false;
            };
            let now = received_at + elapsed;
            if let Some(clock) = &self.clock {
                *clock.current.lock().unwrap() = now;
            }
            probe.is_some_and(|probe| check_deadline(app, probe, now))
        }
    }
}

#[cfg(all(test, windows))]
pub(crate) use desktop::ActivationControl;
#[cfg(windows)]
pub(crate) use desktop::{activate_existing, listen, resume_activation};

#[cfg(test)]
mod tests {
    use super::*;

    // Nghiệm thu P-B34: nếu cửa sổ cũ đã được ping, giữ hạn và cấp ID mới cho cửa sổ thay.
    #[test]
    fn replacement_preserves_the_deadline_and_rejects_the_old_ack() {
        let received = Instant::now();
        let mut activation = Activation::default();
        let old = activation.start(received, timeout()).unwrap();
        activation.arm_pending().unwrap();
        assert_eq!(activation.send_pending(received).unwrap().id, old.id);

        activation.detach_window();
        let current = activation.arm_pending().unwrap();
        assert_ne!(current.id, old.id);
        assert_eq!(current.deadline, old.deadline);
        assert_eq!(activation.send_pending(received).unwrap().id, current.id);

        activation.acknowledge(old.id, received);
        assert!(!activation.expire(old.id, old.deadline));
        assert!(activation.expire(current.id, old.deadline));
    }

    fn timeout() -> Duration {
        Duration::from_millis(
            crate::default_parameter("cua_so", "hoi_giao_dien_toi_da")
                .unwrap()
                .try_into()
                .unwrap(),
        )
    }

    #[test]
    fn b17_close_ack_precedes_queued_presentation() {
        use super::super::Lifecycle;

        for (acknowledged, expected) in [(true, 0), (false, 1)] {
            let mut state = Lifecycle::default();
            let start = Instant::now();
            let probe = state.activation.start(start, timeout()).unwrap();
            state.activation.arm_pending().unwrap();
            state.activation.send_pending(start).unwrap();
            assert_eq!(
                state.begin_activation_dialog(probe.id, probe.deadline),
                Some(0)
            );
            let close = state.request_close(timeout(), timeout()).unwrap();
            if acknowledged {
                assert!(state.acknowledge(close.id, timeout() + Duration::from_millis(1)));
            }
            let lifecycle = Mutex::new(state);
            let mut shown = 0;
            present_if_current(&lifecycle, probe.id, || shown += 1);
            assert_eq!(shown, expected);
        }
    }

    // Nghiệm thu P-B17, ca 4: B đến trước nhưng C chạy trên vòng native trước.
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
        let dispatched_at = start + Duration::from_millis(200);
        assert_eq!(activation.arm_pending().unwrap().id, probe.id);
        assert!(activation.arm_pending().is_none());
        let sent_by_c = activation.send_pending(dispatched_at).unwrap();
        assert_eq!(sent_by_c.id, probe.id);
        assert_eq!(sent_by_c.deadline, start + timeout());
        assert!(activation.send_pending(dispatched_at).is_none());
        assert!(!activation.expire(probe.id, before));
        activation.acknowledge(probe.id, probe.deadline);
        assert!(activation.expire(probe.id, probe.deadline));
        assert!(!activation.expire(probe.id, probe.deadline));
        assert!(activation.start(probe.deadline, timeout()).is_none());
        assert!(activation.dismiss(probe.id));
        assert!(activation.start(probe.deadline, timeout()).is_some());
    }

    #[test]
    fn b17_unready_webview_expires_at_the_first_receipt_deadline() {
        use super::super::Lifecycle;

        let mut state = Lifecycle::default();
        let start = Instant::now();
        let first = state.activation.start(start, timeout()).unwrap();
        assert!(
            state
                .activation
                .start(start + Duration::from_millis(200), timeout())
                .is_none()
        );
        assert_eq!(
            state.activation.arm_pending().unwrap().deadline,
            first.deadline
        );
        assert!(state.activation.arm_pending().is_none());
        let before = first.deadline - Duration::from_millis(1);
        state.activation.acknowledge(first.id, before);
        assert_eq!(state.begin_activation_dialog(first.id, before), None);
        assert!(state.activation.send_pending(first.deadline).is_none());
        assert_eq!(
            state.begin_activation_dialog(first.id, first.deadline),
            Some(0)
        );
        assert!(state.activation.send_pending(first.deadline).is_none());
        assert_eq!(
            state.begin_activation_dialog(first.id, first.deadline),
            None
        );
    }

    // Nghiệm thu P-B17, ca 6: phản hồi cũ không trả lời câu hỏi của lượt mới.
    #[test]
    fn b17_acknowledges_two_healthy_launches_without_a_dialog() {
        let start = Instant::now();
        let mut activation = Activation::default();
        let first = activation.start(start, timeout()).unwrap();
        activation.arm_pending().unwrap();
        activation.send_pending(start).unwrap();
        activation.acknowledge(first.id, start);
        let later = start + Duration::from_millis(200);
        let second = activation.start(later, timeout()).unwrap();
        activation.arm_pending().unwrap();
        activation.send_pending(later).unwrap();
        activation.acknowledge(first.id, later);
        assert!(activation.start(later, timeout()).is_none());
        activation.acknowledge(second.id, later);
        assert!(!activation.expire(first.id, first.deadline));
        assert!(!activation.expire(second.id, second.deadline));
    }

    // Nghiệm thu P-G51 ca 3: nút của hộp thay cửa sổ, bật cờ đang thay và không tiêu lượt tự mở lại.
    #[test]
    fn g51_the_dialog_button_replaces_the_window_without_counting() {
        use super::super::Lifecycle;

        let ask = |state: &mut Lifecycle, choice| {
            let start = Instant::now();
            let probe = state.activation.start(start, timeout()).unwrap();
            let count = state
                .begin_activation_dialog(probe.id, probe.deadline)
                .unwrap();
            state.replace_after_activation(probe.id, count, choice)
        };
        let mut state = Lifecycle::default();
        assert_eq!(ask(&mut state, false), None);
        assert!(!state.webview.keep_alive());

        assert_eq!(ask(&mut state, true), Some(webview::Action::Recreate(0)));
        assert!(state.webview.keep_alive());
        assert!(state.webview.keeps_page());
        assert_eq!(state.webview_failed(false, 2), None);
        state.webview.replacement_finished(true);
        assert_eq!(
            state.webview_failed(false, 2),
            Some(webview::Action::Reload(1))
        );
    }

    // Bất biến 1 của P-G51: trang trả lời muộn khi hộp còn mở thì nút tải lại, không hủy cửa sổ.
    #[test]
    fn g51_the_dialog_button_reloads_a_page_that_has_recovered() {
        use super::super::Lifecycle;

        for (answer, expected) in [
            (0, webview::Action::Reload(0)),
            // Câu trả lời của lượt khác không chứng tỏ gì về lượt này.
            (1, webview::Action::Recreate(0)),
        ] {
            let mut state = Lifecycle::default();
            let start = Instant::now();
            let probe = state.activation.start(start, timeout()).unwrap();
            state.activation.arm_pending().unwrap();
            state.activation.send_pending(start).unwrap();
            let count = state
                .begin_activation_dialog(probe.id, probe.deadline)
                .unwrap();
            state
                .activation
                .acknowledge(probe.id + answer, probe.deadline + timeout());
            assert!(state.activation.is_showing(probe.id));
            assert_eq!(
                state.replace_after_activation(probe.id, count, true),
                Some(expected)
            );
        }
    }

    // Nghiệm thu P-B17, ca 3: đóng đã nhận vô hiệu hóa hạn và kết quả hộp cũ.
    #[test]
    fn b17_acknowledged_close_invalidates_queued_incidents_and_choices() {
        use super::super::Lifecycle;

        for dialog_already_requested in [false, true] {
            let mut state = Lifecycle::default();
            let start = Instant::now();
            let probe = state.activation.start(start, timeout()).unwrap();
            state.activation.arm_pending().unwrap();
            if dialog_already_requested {
                assert_eq!(
                    state.begin_activation_dialog(probe.id, probe.deadline),
                    Some(0)
                );
                assert!(state.activation.is_showing(probe.id));
            }
            let close = state.request_close(Duration::ZERO, timeout()).unwrap();
            state.acknowledge(close.id, Duration::ZERO);
            assert!(!state.can_probe_on_activation());
            assert_eq!(
                state.begin_activation_dialog(probe.id, probe.deadline),
                None
            );
            assert!(!state.activation.is_showing(probe.id));
            assert!(state.replace_after_activation(probe.id, 0, true).is_none());

            state.cancel(close.id);
            assert!(state.can_probe_on_activation());
            assert!(state.replace_after_activation(probe.id, 0, true).is_none());
            assert!(state.activation.start(probe.deadline, timeout()).is_some());
        }
    }
}
