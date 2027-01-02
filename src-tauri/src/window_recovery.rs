//! Cổng đóng cửa sổ phía adapter (P-B16). Đồng hồ chỉ giới hạn thời gian chờ báo nhận.

use std::{
    sync::Mutex,
    thread,
    time::{Duration, Instant},
};

use lilikan_core::{
    common::{
        clock::{Clock, SystemClock},
        error::AppError,
    },
    foundation::n6_framework::diagnostics::RunOutcome,
};
use tauri::{
    AppHandle, Emitter, EventTarget, Listener, Manager, RunEvent, Runtime, WebviewWindow,
    WindowEvent, utils::config::WindowConfig,
};

use crate::{default_parameter, state::AppState};

#[cfg(any(test, windows))]
mod activation;
#[cfg(any(test, windows))]
mod crash_dumps;
#[cfg(any(test, windows))]
mod hang;
#[cfg(windows)]
mod incident_window;
#[cfg(test)]
mod tests;
#[cfg(any(test, windows))]
mod theme;
#[cfg(any(test, windows))]
pub(crate) mod webview;
#[cfg(windows)]
mod windows;

#[cfg(all(test, windows))]
pub(crate) use activation::ActivationControl;
#[cfg(windows)]
pub(crate) use activation::{
    activate_existing, listen as listen_for_activation, resume_activation,
};
#[cfg(any(test, windows))]
pub(crate) use hang::webview_unresponsive;
#[cfg(all(test, windows))]
pub(crate) use windows::{
    ReplacementControl, simulate_browser_failure, simulate_renderer_failure, unresponsive_visible,
};

pub(crate) const MAIN_WINDOW: &str = "main";
const CLOSE_REQUESTED: &str = "lilikan://close-requested";
const CLOSE_ACKNOWLEDGED: &str = "lilikan://close-acknowledged";
const CLOSE_CANCELLED: &str = "lilikan://close-cancelled";
const CLOSE_FINISHED: &str = "lilikan://close-finished";

#[cfg(test)]
pub(crate) enum CloseCheckpoint {
    HideCalled,
    RecorderConfirmed,
    RecorderReturned,
    DestroyEntered,
    DestroyReturned,
    BeforeExit,
}

#[cfg(test)]
type CloseObserver = Box<dyn Fn(CloseCheckpoint, Instant) + Send + Sync>;

#[derive(Clone, Copy, PartialEq, Eq)]
enum ClosePhase {
    Waiting,
    Acknowledged,
    Cancelled,
    Finished,
}

#[derive(Clone, Copy)]
struct CloseAttempt {
    id: u32,
    deadline: Duration,
    phase: ClosePhase,
}

#[derive(serde::Deserialize)]
struct CloseResult {
    id: u32,
    discard: bool,
}

#[derive(Default)]
struct Lifecycle {
    next_close: u32,
    close: Option<CloseAttempt>,
    exiting: bool,
    /// Windows đã báo sắp tắt máy, khởi động lại hay đăng xuất (P-U02).
    #[cfg(any(test, windows))]
    session_ending: bool,
    reloaded: u32,
    #[cfg(any(test, windows))]
    webview: webview::WebviewRecovery,
    #[cfg(any(test, windows))]
    activation: activation::Activation,
    #[cfg(any(test, windows))]
    hang: hang::Hang,
    #[cfg(windows)]
    activation_generation: u32,
    #[cfg(windows)]
    activation_ready: bool,
    #[cfg(windows)]
    system_theme: Option<tauri::Theme>,
}

impl Lifecycle {
    fn request_close(&mut self, now: Duration, timeout: Duration) -> Option<CloseAttempt> {
        if self.exiting
            || self.close.is_some_and(|attempt| {
                matches!(attempt.phase, ClosePhase::Waiting | ClosePhase::Finished)
            })
        {
            return None;
        }
        self.next_close = self.next_close.wrapping_add(1);
        let attempt = CloseAttempt {
            id: self.next_close,
            deadline: now + timeout,
            phase: ClosePhase::Waiting,
        };
        self.close = Some(attempt);
        Some(attempt)
    }

    fn acknowledge(&mut self, id: u32, now: Duration) -> bool {
        if let Some(attempt) = self.close.as_mut()
            && attempt.id == id
            && attempt.phase == ClosePhase::Waiting
            && now < attempt.deadline
            && !self.exiting
        {
            attempt.phase = ClosePhase::Acknowledged;
            #[cfg(any(test, windows))]
            self.activation.clear();
            return true;
        }
        false
    }

    #[cfg(any(test, windows))]
    fn can_probe_on_activation(&self) -> bool {
        !self.exiting
            && (self.webview.replacing || !self.webview.keep_alive())
            && !self.close.is_some_and(|attempt| {
                matches!(
                    attempt.phase,
                    ClosePhase::Acknowledged | ClosePhase::Finished
                )
            })
    }

    fn cancel(&mut self, id: u32) {
        if let Some(attempt) = self.close.as_mut()
            && attempt.id == id
            && attempt.phase == ClosePhase::Acknowledged
        {
            attempt.phase = ClosePhase::Cancelled;
        }
    }

    fn finish(&mut self, result: CloseResult) -> bool {
        if self.exiting {
            return false;
        }
        let Some(attempt) = self
            .close
            .as_mut()
            .filter(|attempt| attempt.id == result.id)
        else {
            return false;
        };
        // Hộp đã mở có thể cho bỏ phần chưa lưu sau khi cổng kết phiên trả từ chối.
        if attempt.phase == ClosePhase::Acknowledged
            || (result.discard && attempt.phase == ClosePhase::Cancelled)
        {
            attempt.phase = ClosePhase::Finished;
            return true;
        }
        false
    }

    fn expire(&mut self, id: u32, now: Duration) -> bool {
        if !self.exiting
            && self.close.is_some_and(|attempt| {
                attempt.id == id && attempt.phase == ClosePhase::Waiting && now >= attempt.deadline
            })
        {
            self.exiting = true;
            return true;
        }
        false
    }

    #[cfg(any(test, windows))]
    fn webview_failed(&mut self, browser_exited: bool, limit: u32) -> Option<webview::Action> {
        if self.exiting {
            return None;
        }
        self.forget_page();
        self.webview.failed(browser_exited, limit)
    }

    /// Trang treo thật, không phải chỉ bận (P-G42 đã hỏi đủ hai lượt).
    #[cfg(any(test, windows))]
    fn page_hung(&mut self, limit: u32) -> Option<webview::Action> {
        if self.exiting {
            return None;
        }
        self.forget_page();
        self.webview.hung(limit)
    }

    // Trang cũ không còn trả lời được: lượt đóng nó đang giữ và câu hỏi đang chờ hết hiệu lực.
    #[cfg(any(test, windows))]
    fn forget_page(&mut self) {
        if self.close.is_some_and(|close| {
            matches!(
                close.phase,
                ClosePhase::Acknowledged | ClosePhase::Cancelled
            )
        }) {
            self.close = None;
        }
        self.hang.close();
    }
}

pub(crate) struct WindowRecovery {
    lifecycle: Mutex<Lifecycle>,
    clock: SystemClock,
    acknowledgement_timeout: Duration,
    outcome_timeout: Duration,
    #[cfg(any(test, windows))]
    activation_timeout: Duration,
    #[cfg(any(test, windows))]
    hang_limit: Duration,
    #[cfg(any(test, windows))]
    automatic_reloads: u32,
    #[cfg(test)]
    observe_close: Option<CloseObserver>,
}

impl WindowRecovery {
    pub(crate) fn from_defaults() -> Result<Self, AppError> {
        let timeout = |section, key| {
            u64::try_from(default_parameter(section, key)?)
                .ok()
                .filter(|value| *value > 0)
                .map(Duration::from_millis)
                .ok_or_else(|| {
                    AppError::new("internal.bug")
                        .with_detail(format!("Invalid timeout [{section}] {key}"))
                })
        };
        Ok(Self {
            lifecycle: Mutex::default(),
            clock: SystemClock::default(),
            acknowledgement_timeout: timeout("cua_so", "xac_nhan_dong_toi_da")?,
            outcome_timeout: timeout("chan_doan", "cho_ghi_ket_cuc_toi_da")?,
            #[cfg(any(test, windows))]
            activation_timeout: timeout("cua_so", "hoi_giao_dien_toi_da")?,
            #[cfg(any(test, windows))]
            hang_limit: timeout("cua_so", "giao_dien_treo_toi_da")?,
            #[cfg(any(test, windows))]
            automatic_reloads: u32::try_from(default_parameter(
                "cua_so",
                "tai_lai_giao_dien_toi_da",
            )?)
            .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?,
            #[cfg(test)]
            observe_close: None,
        })
    }

    pub(crate) fn reloaded(&self) -> u32 {
        self.lifecycle.lock().map_or(0, |state| state.reloaded)
    }

    /// Hạn ngắn để bộ thử đi hết một đợt treo.
    #[cfg(test)]
    pub(crate) fn with_hang_limits(mut self, limit: Duration, grace: Duration) -> Self {
        self.hang_limit = limit;
        self.activation_timeout = grace;
        self
    }

    #[cfg(test)]
    pub(crate) fn with_close_observer(
        mut self,
        observe: impl Fn(CloseCheckpoint, Instant) + Send + Sync + 'static,
    ) -> Self {
        self.observe_close = Some(Box::new(observe));
        self
    }
}

#[cfg(any(test, windows))]
pub(crate) fn recover_webview<R: Runtime>(
    app: &AppHandle<R>,
    browser_exited: bool,
    perform: impl FnOnce(&AppHandle<R>, webview::Action),
) {
    let recovery = app.state::<WindowRecovery>();
    let action = recovery
        .lifecycle
        .lock()
        .ok()
        .and_then(|mut state| state.webview_failed(browser_exited, recovery.automatic_reloads));
    if let Some(action) = action {
        perform_webview_action(app, action, perform);
    }
}

/// Báo cửa sổ thay đã cài xong, cho bộ thử không dựng WebView2.
#[cfg(test)]
pub(crate) fn finish_replacement<R: Runtime>(app: &AppHandle<R>) {
    let recovery = app.state::<WindowRecovery>();
    let mut state = recovery.lifecycle.lock().unwrap();
    state.webview.replacement_finished(true);
}

/// Báo không dựng được cửa sổ thay, cho bộ thử không dựng WebView2.
#[cfg(test)]
pub(crate) fn fail_replacement<R: Runtime>(app: &AppHandle<R>) {
    let recovery = app.state::<WindowRecovery>();
    let mut state = recovery.lifecycle.lock().unwrap();
    state.webview.replacement_finished(false);
}

/// Tác giả bấm «Mở lại giao diện» ở hộp «không phản hồi», cho bộ thử không dựng hộp.
#[cfg(test)]
pub(crate) fn reload_from_dialog<R: Runtime>(
    app: &AppHandle<R>,
    answered: bool,
    perform: impl FnOnce(&AppHandle<R>, webview::Action),
) {
    let recovery = app.state::<WindowRecovery>();
    let action = recovery
        .lifecycle
        .lock()
        .unwrap()
        .choose_reload_for_test(answered);
    perform_webview_action(app, action.unwrap(), perform);
}

#[cfg(any(test, windows))]
pub(crate) fn retry_webview<R: Runtime>(
    app: &AppHandle<R>,
    perform: impl FnOnce(&AppHandle<R>, webview::Action),
) {
    let recovery = app.state::<WindowRecovery>();
    let action = recovery
        .lifecycle
        .lock()
        .ok()
        .filter(|state| !state.exiting)
        .map(|mut state| state.webview.retry());
    if let Some(action) = action {
        perform_webview_action(app, action, perform);
    }
}

#[cfg(any(test, windows))]
fn perform_webview_action<R: Runtime>(
    app: &AppHandle<R>,
    action: webview::Action,
    perform: impl FnOnce(&AppHandle<R>, webview::Action),
) {
    let recovery = app.state::<WindowRecovery>();
    let mut recovered = None;
    if !recovery.lifecycle.lock().is_ok_and(|mut state| {
        if state.exiting {
            return false;
        }
        if let webview::Action::Reload(count) | webview::Action::Recreate(count) = action {
            state.reloaded = count;
            // Windows đang tắt thì trang mất theo, không phải lần sập hay treo.
            recovered = state
                .webview
                .take_unreported()
                .filter(|_| !state.session_ending);
        }
        true
    }) {
        return;
    }
    perform(app, action);
    // Ghi sau, để dòng báo lỗi không làm chậm việc mở lại (P-U02).
    if let Some(reason) = recovered {
        app.state::<AppState>().report_ui_recovery(reason);
    }
}

// Cấu hình Tauri giữ tiêu đề, viền và bóng; `create: false` để adapter tự dựng (P-G42).
fn main_config<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<&WindowConfig> {
    app.config()
        .app
        .windows
        .iter()
        .find(|window| window.label == MAIN_WINDOW)
        .ok_or(tauri::Error::WindowNotFound)
}

/// Dựng cửa sổ chính. Gọi sau `setup_desktop`, khi đã có thư mục dữ liệu và chỗ ghi chẩn đoán.
pub(crate) fn create_main_window<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    #[cfg(windows)]
    windows::create(app)?;
    #[cfg(not(windows))]
    tauri::WebviewWindowBuilder::from_config(app, main_config(app)?)?.build()?;
    Ok(())
}

pub(crate) fn listen<R: Runtime>(app: &AppHandle<R>) {
    let handle = app.clone();
    app.listen(CLOSE_ACKNOWLEDGED, move |event| {
        let received_at = handle.state::<WindowRecovery>().clock.monotonic_elapsed();
        let Ok(id) = serde_json::from_str(event.payload()) else {
            return;
        };
        let app = handle.clone();
        let acknowledge = move || {
            let recovery = app.state::<WindowRecovery>();
            let accepted = recovery
                .lifecycle
                .lock()
                .is_ok_and(|mut lifecycle| lifecycle.acknowledge(id, received_at));
            #[cfg(windows)]
            if accepted {
                windows::cancel_unresponsive(&app);
            }
            #[cfg(not(windows))]
            let _ = accepted;
        };
        #[cfg(windows)]
        let _ = handle.run_on_main_thread(acknowledge);
        #[cfg(not(windows))]
        acknowledge();
    });

    let handle = app.clone();
    app.listen(CLOSE_CANCELLED, move |event| {
        let Ok(id) = serde_json::from_str(event.payload()) else {
            return;
        };
        let app = handle.clone();
        let cancel = move || {
            let recovery = app.state::<WindowRecovery>();
            if let Ok(mut lifecycle) = recovery.lifecycle.lock() {
                lifecycle.cancel(id);
            }
        };
        #[cfg(windows)]
        let _ = handle.run_on_main_thread(cancel);
        #[cfg(not(windows))]
        cancel();
    });

    let handle = app.clone();
    app.listen(CLOSE_FINISHED, move |event| {
        let Ok(result) = serde_json::from_str(event.payload()) else {
            return;
        };
        let app = handle.clone();
        let _ = handle.run_on_main_thread(move || {
            let recovery = app.state::<WindowRecovery>();
            if recovery
                .lifecycle
                .lock()
                .is_ok_and(|mut state| state.finish(result))
                && let Some(window) = app.get_webview_window(MAIN_WINDOW)
            {
                let _ = window.destroy();
            }
        });
    });

    #[cfg(any(test, windows))]
    hang::listen(app);
    #[cfg(windows)]
    windows::listen(app);
}

fn request_close<R: Runtime>(window: WebviewWindow<R>) {
    let app = window.app_handle().clone();
    let recovery = app.state::<WindowRecovery>();
    let Some(attempt) = recovery.lifecycle.lock().ok().and_then(|mut state| {
        state.request_close(
            recovery.clock.monotonic_elapsed(),
            recovery.acknowledgement_timeout,
        )
    }) else {
        return;
    };

    let handle = app.clone();
    thread::spawn(move || {
        let recovery = handle.state::<WindowRecovery>();
        thread::sleep(
            attempt
                .deadline
                .saturating_sub(recovery.clock.monotonic_elapsed()),
        );
        let app = handle.clone();
        let _ =
            handle.run_on_main_thread(move || {
                let recovery = app.state::<WindowRecovery>();
                if recovery.lifecycle.lock().is_ok_and(|mut state| {
                    state.expire(attempt.id, recovery.clock.monotonic_elapsed())
                }) {
                    // WebView2 có thể đã thay cửa sổ trong lúc chờ báo nhận.
                    let current_window = app.get_webview_window(MAIN_WINDOW);
                    exit_after_incident(app, current_window, RunOutcome::ForcedClose);
                }
            });
    });

    let _ = window.emit_to(
        EventTarget::window(window.label()),
        CLOSE_REQUESTED,
        attempt.id,
    );
}

fn exit_after_incident<R: Runtime>(
    app: AppHandle<R>,
    window: Option<WebviewWindow<R>>,
    outcome: RunOutcome,
) {
    if let Some(window) = &window {
        let _ = window.hide();
    }
    let hidden_at = Instant::now();
    let recovery = app.state::<WindowRecovery>();
    let deadline = hidden_at + recovery.outcome_timeout;
    #[cfg(test)]
    if window.is_some()
        && let Some(observe) = &recovery.observe_close
    {
        observe(CloseCheckpoint::HideCalled, hidden_at);
    }
    thread::spawn(move || {
        app.state::<AppState>().finish_incident(
            outcome,
            deadline,
            #[cfg(test)]
            |confirmed| {
                if confirmed && let Some(observe) = &app.state::<WindowRecovery>().observe_close {
                    observe(CloseCheckpoint::RecorderConfirmed, Instant::now());
                }
            },
        );
        #[cfg(test)]
        if let Some(observe) = &app.state::<WindowRecovery>().observe_close {
            observe(CloseCheckpoint::RecorderReturned, Instant::now());
        }
        if let Some(window) = window {
            #[cfg(test)]
            if let Some(observe) = &app.state::<WindowRecovery>().observe_close {
                observe(CloseCheckpoint::DestroyEntered, Instant::now());
            }
            let _ = window.destroy();
            #[cfg(test)]
            if let Some(observe) = &app.state::<WindowRecovery>().observe_close {
                observe(CloseCheckpoint::DestroyReturned, Instant::now());
            }
        }
        // Cửa sổ đã ẩn. Không chờ vòng sự kiện xử lý thêm sau hạn để nhả khóa kho.
        #[cfg(test)]
        if let Some(observe) = &app.state::<WindowRecovery>().observe_close {
            observe(CloseCheckpoint::BeforeExit, Instant::now());
        }
        std::process::exit(0);
    });
}

#[cfg(any(test, windows))]
pub(crate) fn quit_after_crash<R: Runtime>(app: &AppHandle<R>) {
    let recovery = app.state::<WindowRecovery>();
    if recovery.lifecycle.lock().is_ok_and(|mut state| {
        if state.exiting {
            return false;
        }
        state.exiting = true;
        true
    }) {
        exit_after_incident(
            app.clone(),
            app.get_webview_window(MAIN_WINDOW),
            RunOutcome::Crash,
        );
    }
}

/// `WM_QUERYENDSESSION`: Windows hỏi mọi cửa sổ trước khi tắt máy, khởi động lại hay đăng xuất.
#[cfg(any(test, windows))]
pub(crate) const SESSION_QUERIED: u32 = 0x0011;
/// `WM_ENDSESSION`: `wParam` khác 0 là sẽ tắt, bằng 0 là lượt tắt đã bị hủy.
#[cfg(any(test, windows))]
pub(crate) const SESSION_ENDED: u32 = 0x0016;

/// Tin về phiên Windows của cửa sổ chính. Xử lý xong tin «sẽ tắt», Windows được quyền tắt app bất cứ lúc nào, nên kết
/// cục phải xuống đĩa ngay trong lượt này (P-U02, ca 3b).
#[cfg(any(test, windows))]
pub(crate) fn session_message<R: Runtime>(app: &AppHandle<R>, message: u32, wparam: usize) {
    let ending = match message {
        SESSION_QUERIED => true,
        SESSION_ENDED => wparam != 0,
        _ => return,
    };
    let running = app
        .state::<WindowRecovery>()
        .lifecycle
        .lock()
        .is_ok_and(|mut state| {
            state.session_ending = ending;
            !state.exiting
        });
    if message == SESSION_ENDED && ending && running {
        record_session_end(app);
    }
}

// Cửa sổ ẩn của Tauri có thể nhận tin «sẽ tắt» trước cửa sổ chính và chạy `RunEvent::Exit` luôn.
#[cfg(any(test, windows))]
pub(crate) fn session_is_ending<R: Runtime>(app: &AppHandle<R>) -> bool {
    app.state::<WindowRecovery>()
        .lifecycle
        .lock()
        .is_ok_and(|state| state.session_ending)
}

#[cfg(any(test, windows))]
fn record_session_end<R: Runtime>(app: &AppHandle<R>) {
    let deadline = Instant::now() + app.state::<WindowRecovery>().outcome_timeout;
    app.state::<AppState>().record_session_end(deadline);
}

pub(crate) fn run_event<R: Runtime>(app: &AppHandle<R>, event: RunEvent) {
    match event {
        RunEvent::WindowEvent {
            label,
            event: WindowEvent::CloseRequested { api, .. },
            ..
        } if label == MAIN_WINDOW => {
            api.prevent_close();
            if let Some(window) = app.get_webview_window(&label) {
                request_close(window);
            }
        }
        RunEvent::ExitRequested { api, .. }
            if app
                .state::<WindowRecovery>()
                .lifecycle
                .lock()
                .is_ok_and(|state| state.exiting) =>
        {
            api.prevent_exit();
        }
        RunEvent::Exit => {
            let recovery = app.state::<WindowRecovery>();
            if recovery.lifecycle.lock().is_ok_and(|state| !state.exiting) {
                #[cfg(any(test, windows))]
                if session_is_ending(app) {
                    record_session_end(app);
                }
                let state = app.state::<AppState>();
                state.close_vault();
                state.finish_recorder();
            }
        }
        #[cfg(windows)]
        event => windows::run_event(app, event),
        #[cfg(not(windows))]
        _ => {}
    }
}
