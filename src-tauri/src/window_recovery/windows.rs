//! Phục hồi WebView2 trên Windows và màu nền trước khi trang A19 được vẽ.

use lilikan_webview2::{Failure, on_failure};
use tauri::{Theme, WebviewWindowBuilder, webview::Color};

use super::{webview::Action, *};

mod incident;

#[cfg(test)]
pub(crate) use incident::unresponsive_visible;
pub(super) use incident::{cancel_unresponsive, show_unresponsive};

pub(super) fn reload_page<R: Runtime>(window: &WebviewWindow<R>) -> tauri::Result<()> {
    window.reload()
}

pub(super) fn listen<R: Runtime>(app: &AppHandle<R>) {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
        if let Ok(theme) = window.theme() {
            apply_background(&window, theme);
        }
        listen_to(&window);
    }
    let handle = app.clone();
    app.listen("lilikan://incident-open-logs", move |_| {
        incident::open_logs(&handle)
    });
}

// Giá trị `--color-bg` của chủ đề hệ thống ở token Sáng/Tối, dùng trước khi WebView vẽ CSS.
fn theme_background(theme: Theme) -> Color {
    if theme == Theme::Dark {
        Color(25, 35, 31, 255)
    } else {
        Color(243, 245, 242, 255)
    }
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
    pub(crate) trace: NavigationTrace,
}

/// Mốc điều hướng của nhánh đo P-B89. Không gộp vào main.
#[cfg(test)]
#[derive(Clone, Copy)]
pub(crate) enum NavigationMark {
    Attached,
    Called,
    Native(lilikan_webview2::Navigation),
}

#[cfg(test)]
pub(crate) type NavigationTrace = std::sync::Arc<dyn Fn(u32, NavigationMark) + Send + Sync>;

/// Gắn listener vào cửa sổ đang ở trang trống rồi mới điều hướng tới trang thật.
#[cfg(test)]
pub(crate) fn navigate_traced<R: Runtime>(
    window: &WebviewWindow<R>,
    generation: u32,
    trace: &NavigationTrace,
) {
    let (attached, wait) = std::sync::mpsc::channel();
    let native = trace.clone();
    window
        .with_webview(move |view| {
            let marks = native.clone();
            let result = lilikan_webview2::on_navigation(view.controller(), move |event| {
                marks(generation, NavigationMark::Native(event));
            });
            if result.is_ok() {
                native(generation, NavigationMark::Attached);
            }
            let _ = attached.send(());
        })
        .unwrap();
    // Chỉ gọi điều hướng sau khi luồng UI đã gắn xong. Luồng UI kẹt thì ca tự quá hạn và thiếu
    // mốc `navigate_called`, ra «chưa kết luận».
    let _ = wait.recv();
    trace(generation, NavigationMark::Called);
    window
        .navigate("http://tauri.localhost/index.html".parse().unwrap())
        .unwrap();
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
            cancel_unresponsive(app);
            incident::show_dialog(app);
        }
    }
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

/// Nhánh đo P-B89: cửa sổ thay của ca B34 mở trang trống trước để gắn listener.
fn measured_config<R: Runtime>(
    _app: &AppHandle<R>,
    config: tauri::utils::config::WindowConfig,
) -> tauri::utils::config::WindowConfig {
    #[cfg(test)]
    if _app.try_state::<ReplacementControl>().is_some() {
        let mut config = config;
        config.url = tauri::WebviewUrl::External("about:blank".parse().unwrap());
        return config;
    }
    config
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
        let window = app
            .config()
            .app
            .windows
            .iter()
            .find(|window| window.label == MAIN_WINDOW)
            .cloned()
            .map(|config| measured_config(&app, config))
            .and_then(|config| WebviewWindowBuilder::from_config(&app, &config).ok())
            .and_then(|builder| {
                builder
                    .visible(false)
                    .background_color(background(&app))
                    .initialization_script(format!(
                        "globalThis.__LILIKAN_ACTIVATION_GENERATION__ = {generation};"
                    ))
                    .build()
                    .ok()
            });
        #[cfg(test)]
        if let Some(window) = &window
            && let Some(control) = app.try_state::<ReplacementControl>()
        {
            navigate_traced(window, generation, &control.trace);
        }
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
                if let Ok(theme) = window.theme() {
                    apply_background(&window, theme);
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
