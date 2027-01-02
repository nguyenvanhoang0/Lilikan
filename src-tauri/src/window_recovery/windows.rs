//! Phục hồi WebView2 trên Windows và màu nền trước khi trang A19 được vẽ.

use std::sync::mpsc;

use lilikan_webview2::{Failure, on_failure};
use native_windows_gui as nwg;
use tauri::{Theme, Url, WebviewUrl, WebviewWindowBuilder, webview::Color};

use super::{incident_window::is_app_page, theme, webview::Action, *};

mod environment;
mod incident;
#[cfg(test)]
mod stuck_page_tests;

pub(super) use environment::attach as attach_environment;
#[cfg(test)]
pub(crate) use incident::unresponsive_visible;
pub(super) use incident::{cancel_unresponsive, show_unresponsive};

/// Chờ đọc địa chỉ của trang đang treo trước khi bỏ cửa sổ (P-G51, mục Hợp đồng).
const ADDRESS_LIMIT: Duration = Duration::from_secs(1);

fn reload_page<R: Runtime>(window: &WebviewWindow<R>) -> tauri::Result<()> {
    window.reload()
}

pub(super) fn listen<R: Runtime>(app: &AppHandle<R>) {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
        watch(&window);
    }
    let handle = app.clone();
    app.listen("lilikan://incident-open-logs", move |_| {
        incident::open_logs(&handle)
    });
}

fn watch<R: Runtime>(window: &WebviewWindow<R>) {
    if let Ok(theme) = window.theme() {
        apply_background(window, theme);
    }
    listen_to(window);
    watch_session(window);
}

// NWG cho nghe tin của cửa sổ mà không cần `unsafe`. Trả `None` để tin đi tiếp tới Tauri như cũ.
fn watch_session<R: Runtime>(window: &WebviewWindow<R>) {
    // NWG giữ các mã tới 0xFFFF cho riêng nó.
    const HANDLER: usize = 0x1_0000;
    let Ok(hwnd) = window.hwnd() else {
        return;
    };
    let app = window.app_handle().clone();
    let handle = nwg::ControlHandle::Hwnd(hwnd.0.cast());
    let _ = nwg::bind_raw_event_handler(&handle, HANDLER, move |_, message, wparam, _| {
        session_message(&app, message, wparam);
        None
    });
}

// Mọi lối dựng cửa sổ chính đi qua đây để có cùng thư mục dữ liệu và cùng môi trường WebView2.
fn main_window<'a, R: Runtime>(
    app: &'a AppHandle<R>,
    page: Option<Url>,
    clean: bool,
) -> tauri::Result<WebviewWindowBuilder<'a, R, AppHandle<R>>> {
    let mut config = main_config(app)?.clone();
    if let Some(page) = page {
        config.url = WebviewUrl::External(page);
    }
    let directory = environment::main_directory(app, config.data_directory.as_ref())?;
    let builder = WebviewWindowBuilder::from_config(app, &config)?;
    let (builder, reports) = environment::attach(app, builder, directory.clone());
    if clean {
        environment::clean_crash_dumps(app, &directory, reports);
    }
    Ok(builder)
}

/// Dựng cửa sổ chính lúc mở app và dọn bản chụp lúc sập đã quá hạn.
pub(super) fn create<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    let window = main_window(app, None, true)?.build()?;
    watch(&window);
    resume_activation(app);
    Ok(())
}

// Giá trị `--color-bg` của chủ đề hệ thống ở token Sáng/Tối, dùng trước khi WebView vẽ CSS.
fn theme_background(system: Theme) -> Color {
    let code = if system == Theme::Dark {
        "dark"
    } else {
        "sang"
    };
    opaque(theme::background(code).unwrap_or_default())
}

fn opaque((red, green, blue): (u8, u8, u8)) -> Color {
    Color(red, green, blue, 255)
}

// Cửa sổ Sự cố theo chủ đề của kho đang mở; không đọc được thì theo Windows (P-F28).
fn dress_incident<R: Runtime>(app: &AppHandle<R>, query: &str) -> (String, Color) {
    let code = app.state::<AppState>().chosen_theme();
    let (query, color) = theme::dress(query, code.as_deref());
    (query, color.map_or_else(|| background(app), opaque))
}

fn background<R: Runtime>(app: &AppHandle<R>) -> Color {
    let theme = app
        .state::<WindowRecovery>()
        .lifecycle
        .lock()
        .ok()
        .and_then(|state| state.system_theme);
    theme_background(theme.unwrap_or(Theme::Light))
}

fn apply_background<R: Runtime>(window: &WebviewWindow<R>, theme: Theme) {
    if let Ok(mut state) = window
        .app_handle()
        .state::<WindowRecovery>()
        .lifecycle
        .lock()
    {
        state.system_theme = Some(theme);
    }
    let _ = window.set_background_color(Some(theme_background(theme)));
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
    match failure {
        Failure::Browser => recover_webview(app, true, perform),
        Failure::Renderer => recover_webview(app, false, perform),
        Failure::Unresponsive => webview_unresponsive(app, perform),
    }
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

pub(super) fn perform<R: Runtime>(app: &AppHandle<R>, action: Action) {
    match action {
        Action::Reload(_) | Action::Recreate(_) => {
            let Some(window) = app.get_webview_window(MAIN_WINDOW) else {
                recreate(app);
                return;
            };
            if matches!(action, Action::Reload(_)) {
                if reload_page(&window).is_err() {
                    replacement_failed(app);
                }
            } else if app
                .state::<WindowRecovery>()
                .lifecycle
                .lock()
                .is_ok_and(|state| state.webview.keeps_page())
            {
                replace_at_same_page(app, window);
            } else {
                make_way(app, &window);
            }
        }
        Action::Dialog => {
            if let Ok(mut state) = app.state::<WindowRecovery>().lifecycle.lock() {
                state.activation.clear();
            }
            cancel_unresponsive(app);
            incident::show_dialog(app);
        }
    }
}

// Bỏ cửa sổ cũ; sự kiện `Destroyed` của nó gọi `recreate`.
fn make_way<R: Runtime>(app: &AppHandle<R>, window: &WebviewWindow<R>) {
    // Cửa sổ thay thế đứng đúng chỗ cửa sổ này, đang thu nhỏ thì cũng thu nhỏ.
    crate::window_state::remember(app);
    if let Ok(mut state) = app.state::<WindowRecovery>().lifecycle.lock() {
        state.webview.minimized = window.is_minimized().unwrap_or(false);
    }
    if window.destroy().is_err() {
        replacement_failed(app);
    }
}

// Địa chỉ do tiến trình trình duyệt giữ nên đọc được cả khi trang treo. Đọc ngoài lượt này để có hạn chờ.
fn replace_at_same_page<R: Runtime>(app: &AppHandle<R>, window: WebviewWindow<R>) {
    let app = app.clone();
    thread::spawn(move || {
        let (sender, address) = mpsc::channel();
        let source = window.clone();
        let _ = app.run_on_main_thread(move || {
            let _ = sender.send(source.url());
        });
        let page = address
            .recv_timeout(ADDRESS_LIMIT)
            .ok()
            .and_then(Result::ok)
            .filter(|url| is_app_page(&app, url));
        let handle = app.clone();
        let _ = app.run_on_main_thread(move || {
            let replacing =
                handle
                    .state::<WindowRecovery>()
                    .lifecycle
                    .lock()
                    .is_ok_and(|mut state| {
                        state.webview.page = page;
                        !state.exiting
                    });
            if replacing {
                make_way(&handle, &window);
            }
        });
    });
}

pub(super) fn run_event<R: Runtime>(app: &AppHandle<R>, event: RunEvent) {
    match event {
        RunEvent::WindowEvent {
            label,
            event: WindowEvent::ThemeChanged(theme),
            ..
        } if label == MAIN_WINDOW => {
            if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
                apply_background(&window, theme);
            }
        }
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
    let (generation, page) = {
        let recovery = app.state::<WindowRecovery>();
        let Ok(mut state) = recovery.lifecycle.lock() else {
            return;
        };
        // READY của trang cũ, kể cả đã xếp hàng ở Rust, không áp dụng cho cửa sổ mới.
        state.activation_generation = state.activation_generation.wrapping_add(1);
        state.activation_ready = false;
        state.activation.detach_window();
        (state.activation_generation, state.webview.page.clone())
    };
    cancel_unresponsive(app);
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
        let window = main_window(&app, page, false)
            .and_then(|builder| {
                builder
                    .visible(false)
                    .background_color(background(&app))
                    .initialization_script(format!(
                        "globalThis.__LILIKAN_ACTIVATION_GENERATION__ = {generation};"
                    ))
                    .build()
            })
            .ok();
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
                let minimized =
                    handle
                        .state::<WindowRecovery>()
                        .lifecycle
                        .lock()
                        .is_ok_and(|mut state| {
                            state.webview.replacement_finished(true);
                            std::mem::take(&mut state.webview.minimized)
                        });
                watch(&window);
                crate::window_state::restore(&window);
                let _ = window.show();
                if minimized {
                    // Sau `show()`: cửa sổ vốn phóng to mà thu nhỏ trước thì `show()` phóng to nó lại.
                    let _ = window.minimize();
                }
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
