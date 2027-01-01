//! WebView riêng của màn sự cố A19. Chỉ nhận thao tác từ trang cục bộ của chính cửa sổ.

use std::path::PathBuf;

use tauri::{
    AppHandle, Manager, Runtime, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent,
};

use super::windows;
use crate::state::AppState;

const ACTION_PATH: &str = "/__lilikan_incident_action__/";
// A19 §2c, §3a: rộng 520 px. Chiều cao chừa chỗ xuống dòng khi hệ thống tăng cỡ chữ.
const WIDTH: f64 = 520.0;
const HEIGHT: f64 = 240.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Choice {
    Close,
    Logs,
    Reload,
    Quit,
    Wait,
}

impl Choice {
    fn from_path(path: &str) -> Option<Self> {
        Some(match path.strip_prefix(ACTION_PATH)? {
            "close" => Self::Close,
            "logs" => Self::Logs,
            "reload" | "retry" => Self::Reload,
            "quit" => Self::Quit,
            "wait" => Self::Wait,
            _ => return None,
        })
    }
}

/// Hồ sơ riêng để cửa sổ sự cố không dùng tiến trình WebView2 đang kẹt của cửa sổ chính.
pub(super) fn data_directory<R: Runtime>(app: &AppHandle<R>) -> PathBuf {
    app.state::<AppState>()
        .data_directory()
        .join("incident-webview")
}

/// Địa chỉ thuộc giao diện của app, kể cả khi chạy từ mã nguồn.
pub(super) fn is_app_page<R: Runtime>(app: &AppHandle<R>, url: &tauri::Url) -> bool {
    let dev_url = app.config().build.dev_url.as_ref();
    dev_url.is_some_and(|dev| dev.origin() == url.origin())
        || matches!(
            (url.scheme(), url.host_str()),
            ("http", Some("tauri.localhost")) | ("tauri", Some("localhost"))
        )
}

// Gọi từ luồng ngoài: tạo controller WebView2 chờ vòng thông điệp native.
pub(super) fn build<R: Runtime>(
    app: &AppHandle<R>,
    label: &str,
    query: &str,
    title: &str,
    background: tauri::webview::Color,
    choose: impl Fn(&AppHandle<R>, &str, Choice) + Send + Sync + 'static,
) -> tauri::Result<WebviewWindow<R>> {
    let choice = std::sync::Arc::new(choose);
    let handle = app.clone();
    let name = label.to_owned();
    let path = format!("index.html?{query}");
    let builder = WebviewWindowBuilder::new(app, label, WebviewUrl::App(path.into()))
        .title(title)
        .inner_size(WIDTH, HEIGHT)
        .center()
        .decorations(false)
        .resizable(false)
        .visible(false)
        .focused(false)
        .background_color(background)
        .on_navigation({
            let choice = choice.clone();
            move |url| {
                if !is_app_page(&handle, url) {
                    return false;
                }
                if let Some(action) = Choice::from_path(url.path()) {
                    let choice = choice.clone();
                    let app = handle.clone();
                    let name = name.clone();
                    enqueue(app, move |app| choice(app, &name, action));
                    false
                } else {
                    url.path() == "/index.html"
                }
            }
        });
    let (builder, _) = windows::attach_environment(app, builder, data_directory(app));
    let window = builder.build()?;
    let handle = app.clone();
    let name = label.to_owned();
    window.on_window_event(move |event| {
        if let WindowEvent::CloseRequested { api, .. } = event {
            api.prevent_close();
            let choice = choice.clone();
            let name = name.clone();
            enqueue(handle.clone(), move |app| choice(app, &name, Choice::Close));
        }
    });
    Ok(window)
}

// Một thao tác có thể hủy WebView; chạy sau khi callback điều hướng hoặc đóng trả về.
fn enqueue<R: Runtime>(app: AppHandle<R>, action: impl FnOnce(&AppHandle<R>) + Send + 'static) {
    tauri::async_runtime::spawn(async move {
        let handle = app.clone();
        let _ = app.run_on_main_thread(move || action(&handle));
    });
}

pub(super) fn present<R: Runtime>(window: &WebviewWindow<R>) -> tauri::Result<()> {
    window.show()?;
    // Windows có thể từ chối đưa cửa sổ lên trước; cửa sổ vẫn dùng được.
    let _ = window.set_focus();
    Ok(())
}
