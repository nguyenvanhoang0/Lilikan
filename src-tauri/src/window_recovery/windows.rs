//! Đường WebView2 sập và hộp thoại native Windows của A19, hình 2c (P-B16).

use std::process::Command;

use lilikan_webview2::{Failure, on_failure};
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
    let recovery = app.state::<WindowRecovery>();
    let action = recovery.lifecycle.lock().ok().and_then(|mut state| {
        state.webview_failed(
            matches!(failure, Failure::Browser),
            recovery.automatic_reloads,
        )
    });
    if let Some(action) = action {
        perform(app, action);
    }
}

fn perform<R: Runtime>(app: &AppHandle<R>, action: Action) {
    match action {
        Action::Reload(count) | Action::Recreate(count) => {
            let recovery = app.state::<WindowRecovery>();
            if let Ok(mut state) = recovery.lifecycle.lock() {
                if state.exiting {
                    return;
                }
                state.reloaded = count;
            }
            if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
                let result = if matches!(action, Action::Recreate(_)) {
                    window.destroy()
                } else {
                    window.reload()
                };
                if result.is_err() {
                    replacement_failed(app);
                }
            } else {
                recreate(app);
            }
        }
        Action::Dialog => show_dialog(app),
    }
}

pub(super) fn run_event<R: Runtime>(app: &AppHandle<R>, event: RunEvent) {
    match event {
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
    // Tauri phải chờ WebView2 dựng controller. Khởi tạo từ luồng ngoài để luồng UI
    // còn xử lý sự kiện đóng và các thông điệp của WebView2 trong lúc chờ.
    let app = app.clone();
    thread::spawn(move || {
        let window = app
            .config()
            .app
            .windows
            .iter()
            .find(|window| window.label == MAIN_WINDOW)
            .and_then(|config| WebviewWindowBuilder::from_config(&app, config).ok())
            .and_then(|builder| builder.visible(false).build().ok());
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
    let Ok(text) = serde_json::from_str::<IncidentText>(VI) else {
        quit(app);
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
                let recovery = handle.state::<WindowRecovery>();
                let action = recovery
                    .lifecycle
                    .lock()
                    .ok()
                    .filter(|state| !state.exiting)
                    .map(|mut state| state.webview.retry());
                if let Some(action) = action {
                    perform(&handle, action);
                }
            } else {
                quit(&handle);
            }
        });
    });
}

fn quit<R: Runtime>(app: &AppHandle<R>) {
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
