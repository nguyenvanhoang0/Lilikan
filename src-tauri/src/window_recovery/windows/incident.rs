//! Trình bày cửa sổ sự cố A19 (2c, 3a) và hộp thoại Windows dự phòng.

use std::{
    cell::{OnceCell, RefCell},
    process::Command,
    rc::Rc,
    thread,
};

use native_windows_gui as nwg;
use rfd::{MessageButtons, MessageDialog, MessageDialogResult, MessageLevel};
use serde::Deserialize;
use tauri::{AppHandle, Manager, Runtime};

use super::{dress_incident, perform};
use crate::{
    state::AppState,
    window_recovery::{
        MAIN_WINDOW, WindowRecovery,
        incident_window::{self, Choice},
        quit_after_crash, retry_webview,
    },
};

#[cfg(test)]
use super::ReplacementControl;

const UNRESPONSIVE_PREFIX: &str = "incident-unresponsive-";
const VI: &str = include_str!("../../../../app/src/lib/i18n/vi.json");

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
    #[serde(rename = "incident.ui_crash_repeated.detail")]
    detail: String,
    #[serde(rename = "incident.window.title")]
    window_title: String,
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
    #[serde(rename = "incident.window.title")]
    window_title: String,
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

/// Dựng cửa sổ ngoài luồng UI, rồi kiểm lại lượt thăm dò ngay trước khi hiện.
pub(in crate::window_recovery) fn show_unresponsive<R: Runtime>(
    app: &AppHandle<R>,
    id: u32,
    before_show: impl Fn(&mut dyn FnMut()) + Send + 'static,
    on_choice: impl Fn(bool) + Clone + Send + Sync + 'static,
) {
    let Ok(text) = serde_json::from_str::<UnresponsiveText>(VI) else {
        on_choice(false);
        return;
    };
    let app = app.clone();
    thread::spawn(move || {
        let notify = on_choice.clone();
        let label = format!("{UNRESPONSIVE_PREFIX}{id}");
        let (query, background) = dress_incident(&app, "incident=unresponsive");
        let window = incident_window::build(
            &app,
            &label,
            &query,
            &text.window_title,
            background,
            move |app, label, choice| {
                if choice != Choice::Logs
                    && let Some(window) = app.get_webview_window(label)
                    && window.is_visible().unwrap_or(false)
                {
                    let _ = window.destroy();
                    notify(choice == Choice::Reload);
                    // «Thoát Lilikan» ở màn báo của `index.html` (P-G42): đóng như nút Đóng của cửa sổ chính,
                    // nên trang còn trả lời thì kịp lưu, trang im thì đóng dự phòng (P-B16).
                    if choice == Choice::Quit
                        && let Some(main) = app.get_webview_window(MAIN_WINDOW)
                    {
                        let _ = main.close();
                    }
                }
            },
        );
        let handle = app.clone();
        let _ = app.run_on_main_thread(move || {
            if let Ok(window) = window {
                let mut shown = false;
                let mut wanted = false;
                before_show(&mut || {
                    wanted = true;
                    shown = incident_window::present(&window).is_ok();
                });
                if shown {
                    return;
                }
                let _ = window.destroy();
                if !wanted {
                    return;
                }
            }
            show_native_unresponsive(&handle, id, before_show, on_choice);
        });
    });
}

// Hộp native giữ đường dự phòng P-B17 khi WebView2 không thể mở cửa sổ mới.
fn show_native_unresponsive<R: Runtime>(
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

pub(in crate::window_recovery) fn cancel_unresponsive<R: Runtime>(app: &AppHandle<R>) {
    for (label, window) in app.webview_windows() {
        if label.starts_with(UNRESPONSIVE_PREFIX) {
            let _ = window.destroy();
        }
    }
    if let Some(dialog) = UNRESPONSIVE.with(|active| active.borrow_mut().take()) {
        dialog.window.set_visible(false);
    }
}

#[cfg(test)]
pub(crate) fn unresponsive_visible<R: Runtime>(app: &AppHandle<R>) -> bool {
    if app.webview_windows().iter().any(|(label, window)| {
        label.starts_with(UNRESPONSIVE_PREFIX) && window.is_visible().unwrap_or(false)
    }) {
        return true;
    }
    let active = UNRESPONSIVE.with(|active| active.borrow().as_ref().cloned());
    active.is_some_and(|dialog| dialog.window.visible())
}

// Chỉ mở thư mục phần chẩn đoán, không mở gốc nơi có bản làm việc của mọi kho (P-F28).
pub(super) fn open_logs<R: Runtime>(app: &AppHandle<R>) {
    if let Ok(directory) = app.state::<AppState>().report_directory() {
        let _ = Command::new("explorer.exe").arg(directory).spawn();
    }
}

pub(super) fn show_dialog<R: Runtime>(app: &AppHandle<R>) {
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
        let label = format!("incident-crash-{count}");
        let (query, background) = dress_incident(&app, &format!("incident=crash&count={count}"));
        let window = incident_window::build(
            &app,
            &label,
            &query,
            &text.window_title,
            background,
            choose_after_crash,
        );
        let handle = app.clone();
        let _ = app.run_on_main_thread(move || {
            if let Ok(window) = window {
                if handle
                    .state::<WindowRecovery>()
                    .lifecycle
                    .lock()
                    .is_ok_and(|state| state.exiting)
                {
                    let _ = window.destroy();
                    return;
                }
                if incident_window::present(&window).is_ok() {
                    return;
                }
                let _ = window.destroy();
            }
            show_native_crash(handle, text, count);
        });
    });
}

fn choose_after_crash<R: Runtime>(app: &AppHandle<R>, label: &str, choice: Choice) {
    let Some(window) = app.get_webview_window(label) else {
        return;
    };
    if !window.is_visible().unwrap_or(false) {
        return;
    }
    match choice {
        Choice::Logs => open_logs(app),
        Choice::Reload | Choice::Close | Choice::Quit => {
            let _ = window.hide();
            let _ = window.destroy();
            if choice == Choice::Reload {
                retry_webview(app, perform);
            } else {
                quit_after_crash(app);
            }
        }
        Choice::Wait => {}
    }
}

fn show_native_crash<R: Runtime>(app: AppHandle<R>, text: IncidentText, count: u32) {
    thread::spawn(move || {
        let body = text.body.replace("{count}", &count.to_string());
        let retry = loop {
            let result = MessageDialog::new()
                .set_title(&text.title)
                .set_description(format!("{body}\n\n{}", text.detail))
                .set_level(MessageLevel::Error)
                .set_buttons(MessageButtons::YesNoCancelCustom(
                    text.quit.clone(),
                    text.retry.clone(),
                    text.logs.clone(),
                ))
                .show();
            match result {
                MessageDialogResult::Custom(button) if button == text.logs => {
                    open_logs(&app);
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
