//! Đường WebView2 sập và hộp thoại native Windows của A19, hình 2c (P-B16).

use std::{
    cell::{OnceCell, RefCell},
    process::Command,
    rc::Rc,
};

use lilikan_webview2::{Failure, on_failure};
use native_windows_gui as nwg;
use rfd::{MessageButtons, MessageDialog, MessageDialogResult, MessageLevel};
use serde::Deserialize;
use tauri::WebviewWindowBuilder;

use super::{webview::Action, *};

const VI: &str = include_str!("../../../app/src/lib/i18n/vi.json");

#[derive(Deserialize)]
struct IncidentText {
    #[serde(rename = "incident.ui_crash_repeated.title")]
    title: String,
    #[serde(rename = "incident.ui_crash_repeated.body")]
    body: String,
    #[serde(rename = "incident.ui_crash_repeated.quit")]
    quit: String,
    #[serde(rename = "incident.ui_crash_repeated.retry")]
    retry: String,
    #[serde(rename = "incident.ui_crash_repeated.logs")]
    logs: String,
}

#[derive(Deserialize)]
struct UnresponsiveText {
    #[serde(rename = "incident.ui_not_responding.title")]
    title: String,
    #[serde(rename = "incident.ui_not_responding.body")]
    body: String,
    #[serde(rename = "incident.ui_not_responding.wait")]
    wait: String,
    #[serde(rename = "incident.ui_not_responding.reload")]
    reload: String,
}

type IncidentChoice = Box<dyn FnOnce(bool)>;

struct UnresponsiveDialog {
    id: u32,
    events: nwg::EventHandler,
    choice: RefCell<Option<IncidentChoice>>,
    wait: nwg::Button,
    reload: nwg::Button,
    _body: nwg::Label,
    window: nwg::Window,
}

impl Drop for UnresponsiveDialog {
    fn drop(&mut self) {
        nwg::unbind_event_handler(&self.events);
    }
}

thread_local! {
    static NATIVE_CONTROLS: OnceCell<bool> = const { OnceCell::new() };
    static UNRESPONSIVE: RefCell<Option<Rc<UnresponsiveDialog>>> = const { RefCell::new(None) };
}

/// Dựng hộp ẩn trên luồng UI. Chỉ lời gọi hiện hộp được đặt sau kiểm tra trạng thái cuối.
pub(super) fn show_unresponsive<R: Runtime>(
    app: &AppHandle<R>,
    id: u32,
    before_show: impl FnOnce(&mut dyn FnMut()),
    on_choice: impl FnOnce(bool) + 'static,
) {
    let Some(dialog) = prepare_unresponsive(app, id) else {
        on_choice(false);
        return;
    };
    *dialog.choice.borrow_mut() = Some(Box::new(on_choice));
    let mut show = || {
        let previous = UNRESPONSIVE.with(|active| active.replace(Some(dialog.clone())));
        if let Some(previous) = previous {
            previous.window.set_visible(false);
        }
        dialog.window.set_visible(true);
        if dialog.window.visible() {
            dialog.wait.set_focus();
        }
    };
    before_show(&mut show);
}

fn prepare_unresponsive<R: Runtime>(app: &AppHandle<R>, id: u32) -> Option<Rc<UnresponsiveDialog>> {
    if !NATIVE_CONTROLS.with(|ready| *ready.get_or_init(|| nwg::init().is_ok())) {
        return None;
    }
    let text: UnresponsiveText = serde_json::from_str(VI).ok()?;
    let mut window = nwg::Window::default();
    nwg::Window::builder()
        .title(&text.title)
        .flags(nwg::WindowFlags::WINDOW)
        .size((520, 170))
        .center(true)
        .build(&mut window)
        .ok()?;
    let mut body = nwg::Label::default();
    nwg::Label::builder()
        .text(&text.body)
        .position((20, 20))
        .size((464, 48))
        .parent(&window)
        .build(&mut body)
        .ok()?;
    let mut reload = nwg::Button::default();
    nwg::Button::builder()
        .text(&text.reload)
        .position((228, 78))
        .size((142, 32))
        .parent(&window)
        .build(&mut reload)
        .ok()?;
    let mut wait = nwg::Button::default();
    nwg::Button::builder()
        .text(&text.wait)
        .position((382, 78))
        .size((110, 32))
        .parent(&window)
        .build(&mut wait)
        .ok()?;

    let reload_handle = reload.handle;
    let wait_handle = wait.handle;
    let app = app.clone();
    let events = nwg::full_bind_event_handler(&window.handle, move |event, data, handle| {
        let reload = match (event, data) {
            (nwg::Event::OnWindowClose, nwg::EventData::OnWindowClose(close)) => {
                close.close(false);
                false
            }
            (nwg::Event::OnKeyPress, key) => match key.on_key() {
                0x1B => false,                   // Escape
                0x0D => handle == reload_handle, // Enter mặc định về Đợi thêm.
                0x09 => {
                    // Hai nút nằm trong vòng Tab riêng của hộp modeless.
                    let active = UNRESPONSIVE.with(|active| active.borrow().as_ref().cloned());
                    if let Some(dialog) = active.filter(|dialog| dialog.id == id) {
                        if handle == wait_handle {
                            dialog.reload.set_focus();
                        } else {
                            dialog.wait.set_focus();
                        }
                    }
                    return;
                }
                _ => return,
            },
            (nwg::Event::OnButtonClick, _) if handle == reload_handle || handle == wait_handle => {
                handle == reload_handle
            }
            _ => return,
        };
        // Để callback của NWG trả về trước khi tháo handler và hủy cửa sổ.
        let app = app.clone();
        tauri::async_runtime::spawn(async move {
            let _ = app.run_on_main_thread(move || finish_unresponsive(id, reload));
        });
    });
    Some(Rc::new(UnresponsiveDialog {
        id,
        events,
        choice: RefCell::new(None),
        wait,
        reload,
        _body: body,
        window,
    }))
}

fn finish_unresponsive(id: u32, reload: bool) {
    let active = UNRESPONSIVE.with(|active| active.borrow_mut().take_if(|dialog| dialog.id == id));
    if let Some(dialog) = active {
        dialog.window.set_visible(false);
        let choice = dialog.choice.borrow_mut().take();
        drop(dialog);
        if let Some(choice) = choice {
            choice(reload);
        }
    }
}

pub(super) fn cancel_unresponsive() {
    if let Some(dialog) = UNRESPONSIVE.with(|active| active.borrow_mut().take()) {
        dialog.window.set_visible(false);
    }
}

#[cfg(test)]
pub(crate) fn unresponsive_visible() -> bool {
    let active = UNRESPONSIVE.with(|active| active.borrow().as_ref().cloned());
    active.is_some_and(|dialog| dialog.window.visible())
}

pub(super) fn reload_page<R: Runtime>(window: &WebviewWindow<R>) -> tauri::Result<()> {
    window.reload()
}

pub(super) fn listen<R: Runtime>(app: &AppHandle<R>) {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
        listen_to(&window);
    }
}

fn listen_to<R: Runtime>(window: &WebviewWindow<R>) {
    let app = window.app_handle().clone();
    let _ = window.with_webview(move |view| {
        let _ = on_failure(view.controller(), move |failure| {
            // WebView2 không cho mở controller mới từ bên trong callback COM.
            let app = app.clone();
            thread::spawn(move || {
                let handle = app.clone();
                let _ = app.run_on_main_thread(move || failed(&handle, failure));
            });
        });
    });
}

fn failed<R: Runtime>(app: &AppHandle<R>, failure: Failure) {
    recover_webview(app, matches!(failure, Failure::Browser), perform);
}

#[cfg(test)]
pub(crate) fn simulate_renderer_failure<R: Runtime>(app: &AppHandle<R>) {
    failed(app, Failure::Renderer);
}

#[cfg(test)]
pub(crate) struct ReplacementControl {
    pub(crate) build: Box<dyn Fn() -> bool + Send + Sync>,
    pub(crate) installed: Box<dyn Fn() + Send + Sync>,
    pub(crate) incident: Box<dyn Fn() + Send + Sync>,
}

#[cfg(test)]
pub(crate) fn simulate_browser_failure<R: Runtime>(app: &AppHandle<R>) {
    failed(app, Failure::Browser);
}

fn perform<R: Runtime>(app: &AppHandle<R>, action: Action) {
    match action {
        Action::Reload(_) | Action::Recreate(_) => {
            if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
                let result = if matches!(action, Action::Recreate(_)) {
                    window.destroy()
                } else {
                    reload_page(&window)
                };
                if result.is_err() {
                    replacement_failed(app);
                }
            } else {
                recreate(app);
            }
        }
        Action::Dialog => {
            if let Ok(mut state) = app.state::<WindowRecovery>().lifecycle.lock() {
                state.activation.clear();
            }
            cancel_unresponsive();
            show_dialog(app);
        }
    }
}

pub(super) fn run_event<R: Runtime>(app: &AppHandle<R>, event: RunEvent) {
    match event {
        RunEvent::Exit => cancel_unresponsive(),
        RunEvent::WindowEvent {
            label,
            event: WindowEvent::Destroyed,
            ..
        } if label == MAIN_WINDOW => {
            if app
                .state::<WindowRecovery>()
                .lifecycle
                .lock()
                .is_ok_and(|state| state.webview.replacing && !state.exiting)
            {
                recreate(app);
            }
        }
        RunEvent::ExitRequested { api, .. }
            if app
                .state::<WindowRecovery>()
                .lifecycle
                .lock()
                .is_ok_and(|state| state.webview.keep_alive() && !state.exiting) =>
        {
            api.prevent_exit();
        }
        _ => {}
    }
}

fn recreate<R: Runtime>(app: &AppHandle<R>) {
    let generation = {
        let recovery = app.state::<WindowRecovery>();
        let Ok(mut state) = recovery.lifecycle.lock() else {
            return;
        };
        // READY của trang cũ, kể cả đã xếp hàng ở Rust, không áp dụng cho cửa sổ mới.
        state.activation_generation = state.activation_generation.wrapping_add(1);
        state.activation_ready = false;
        state.activation.detach_window();
        state.activation_generation
    };
    cancel_unresponsive();
    // Tauri phải chờ WebView2 dựng controller. Khởi tạo từ luồng ngoài để luồng UI
    // còn xử lý sự kiện đóng và các thông điệp của WebView2 trong lúc chờ.
    let app = app.clone();
    thread::spawn(move || {
        #[cfg(test)]
        if let Some(control) = app.try_state::<ReplacementControl>()
            && !(control.build)()
        {
            let handle = app.clone();
            let _ = app.run_on_main_thread(move || replacement_failed(&handle));
            return;
        }
        let window = app
            .config()
            .app
            .windows
            .iter()
            .find(|window| window.label == MAIN_WINDOW)
            .and_then(|config| WebviewWindowBuilder::from_config(&app, config).ok())
            .and_then(|builder| {
                builder
                    .visible(false)
                    .initialization_script(format!(
                        "globalThis.__LILIKAN_ACTIVATION_GENERATION__ = {generation};"
                    ))
                    .build()
                    .ok()
            });
        let handle = app.clone();
        let _ = app.run_on_main_thread(move || {
            let running = handle
                .state::<WindowRecovery>()
                .lifecycle
                .lock()
                .is_ok_and(|state| !state.exiting);
            if !running {
                return;
            }
            if let Some(window) = window {
                if let Ok(mut state) = handle.state::<WindowRecovery>().lifecycle.lock() {
                    state.webview.replacement_finished(true);
                }
                listen_to(&window);
                let _ = window.show();
                resume_activation(&handle);
                #[cfg(test)]
                if let Some(control) = handle.try_state::<ReplacementControl>() {
                    (control.installed)();
                }
            } else {
                replacement_failed(&handle);
            }
        });
    });
}

fn replacement_failed<R: Runtime>(app: &AppHandle<R>) {
    if let Ok(mut state) = app.state::<WindowRecovery>().lifecycle.lock() {
        state.webview.replacement_finished(false);
    }
    failed(app, Failure::Browser);
}

fn show_dialog<R: Runtime>(app: &AppHandle<R>) {
    #[cfg(test)]
    if let Some(control) = app.try_state::<ReplacementControl>() {
        (control.incident)();
        return;
    }
    let Ok(text) = serde_json::from_str::<IncidentText>(VI) else {
        quit_after_crash(app);
        return;
    };
    let count = app.state::<WindowRecovery>().reloaded();
    let app = app.clone();
    thread::spawn(move || {
        let retry = loop {
            let result = MessageDialog::new()
                .set_title(&text.title)
                .set_description(text.body.replace("{count}", &count.to_string()))
                .set_level(MessageLevel::Error)
                .set_buttons(MessageButtons::YesNoCancelCustom(
                    text.quit.clone(),
                    text.retry.clone(),
                    text.logs.clone(),
                ))
                .show();
            match result {
                MessageDialogResult::Custom(button) if button == text.logs => {
                    let directory = app.state::<AppState>();
                    let _ = Command::new("explorer.exe")
                        .arg(directory.data_directory())
                        .spawn();
                }
                MessageDialogResult::Custom(button) if button == text.retry => break true,
                _ => break false,
            }
        };
        let handle = app.clone();
        let _ = app.run_on_main_thread(move || {
            if retry {
                retry_webview(&handle, perform);
            } else {
                quit_after_crash(&handle);
            }
        });
    });
}
