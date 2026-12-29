//! Điều khiển các điểm ngắt của fixture P-B34 trên vòng lặp Windows.

use std::{
    fs::{self, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::Duration,
};

use tauri::{AppHandle, Emitter, Manager};

use super::{
    clock,
    fixture::{wait_for, wait_for_phase},
    navigation,
};
use crate::window_recovery::{self, ActivationControl, ReplacementControl};

pub(super) fn is_case(mode: &str) -> bool {
    mode.starts_with("replacement-")
}

pub(super) fn mark(data: &Path, name: &str) {
    fs::write(data.join(name), []).unwrap();
}

pub(super) fn await_mark(data: &Path, name: &str) {
    wait_for(name, || data.join(name).is_file());
}

/// Bộ thử chỉ làm hỏng cửa sổ chính một lần nên cửa sổ thay cài được luôn mang thế hệ 1.
pub(super) const REPLACEMENT_GENERATION: u32 = 1;

/// Thế hệ cửa sổ hiện hành. Adapter tăng thế hệ ngay trước khi gọi `ReplacementControl::build`.
pub(super) fn current_generation(data: &Path) -> u32 {
    if data.join("replacement-held").is_file() {
        REPLACEMENT_GENERATION
    } else {
        0
    }
}

pub(super) fn await_replacement(data: &Path) {
    // In cả khi lượt chờ làm đỏ ca, để lượt xanh và lượt đỏ có cùng bảng mốc.
    let mut report = NavigationReport {
        data,
        wait_started: clock::now(),
    };
    for target in ["replacement-installed", "a-replacement-page-ready"] {
        // Mỗi mốc có lượt chờ 15 giây riêng, kết luận theo hạn của lượt đang chờ.
        report.wait_started = clock::now();
        wait_for_phase(
            data,
            "replacement-page",
            target,
            &[
                "release-replacement",
                "replacement-build-started",
                "replacement-installed",
                "a-replacement-page-load-finished",
                "a-replacement-scenario-ready",
                "a-replacement-page-ready",
            ],
            || data.join(target).is_file(),
        );
    }
}

struct NavigationReport<'a> {
    data: &'a Path,
    wait_started: Duration,
}

impl Drop for NavigationReport<'_> {
    fn drop(&mut self) {
        if thread::panicking() || super::wait::measure_startup() {
            let cutoff = self.wait_started + super::wait::LIMIT;
            let _ = navigation::report(
                &mut io::stderr().lock(),
                self.data,
                REPLACEMENT_GENERATION,
                cutoff,
                clock::now(),
            );
        }
    }
}

pub(super) fn navigation_trace(data: &Path) -> window_recovery::NavigationTrace {
    use lilikan_webview2::Navigation;
    use window_recovery::NavigationMark;

    let data = data.to_owned();
    std::sync::Arc::new(move |generation, mark| {
        let at = clock::now();
        let event = match mark {
            NavigationMark::Attached => navigation::Event::ListenerAttached,
            NavigationMark::Called => navigation::Event::NavigateCalled,
            NavigationMark::Native(Navigation::Starting { id }) => {
                navigation::Event::Starting { id }
            }
            NavigationMark::Native(Navigation::Completed {
                id,
                success,
                status,
            }) => navigation::Event::Completed {
                id,
                success,
                status,
            },
        };
        navigation::record(&data, generation, at, event);
    })
}

pub(super) fn replacement_control(data: &Path, mode: &str) -> ReplacementControl {
    let (build, installed, incident) = (data.to_owned(), data.to_owned(), data.to_owned());
    let fail = mode == "replacement-fails";
    ReplacementControl {
        build: Box::new(move || {
            mark(&build, "replacement-held");
            await_mark(&build, "release-replacement");
            if !fail {
                clock::publish(&build.join("replacement-build-started"));
            }
            !fail
        }),
        installed: Box::new(move || clock::publish(&installed.join("replacement-installed"))),
        incident: Box::new(move || mark(&incident, "crash-dialog")),
        trace: navigation_trace(data),
    }
}

pub(super) fn control(activation: ActivationControl, data: &Path, mode: &str) -> ActivationControl {
    let mut activation = activation.with_dialog({
        let data = data.to_owned();
        move |_| {
            let mut file = OpenOptions::new()
                .create(true)
                .append(true)
                .open(data.join("activation-dialogs"))
                .unwrap();
            writeln!(file, "shown").unwrap();
        }
    });
    if mode == "replacement-reordered" {
        let data = data.to_owned();
        activation = activation.with_reordered_delivery(move |receipt, post| {
            if receipt == 1 {
                let data = data.clone();
                mark(&data, "first-task-held");
                thread::spawn(move || {
                    await_mark(&data, "release-first-task");
                    post();
                });
            } else {
                post();
            }
        });
    }
    if mode == "replacement-stale-ready" {
        let (held, processed) = (data.to_owned(), data.to_owned());
        let first = AtomicBool::new(true);
        activation = activation.with_deferred_ready(
            move |post| {
                if first.swap(false, Ordering::Relaxed) {
                    let held = held.clone();
                    mark(&held, "old-ready-held");
                    thread::spawn(move || {
                        await_mark(&held, "release-old-ready");
                        post();
                    });
                } else {
                    post();
                }
            },
            move || mark(&processed, "ready-processed"),
        );
    }
    if mode == "replacement-presenter" {
        let (held, processed) = (data.to_owned(), data.to_owned());
        activation = activation.with_deferred_dialog(
            move |post| {
                let held = held.clone();
                mark(&held, "presentation-held");
                thread::spawn(move || {
                    await_mark(&held, "release-presentation");
                    post();
                });
            },
            move || mark(&processed, "presentation-processed"),
        );
    }
    activation
}

pub(super) fn serve(app: &AppHandle, data: PathBuf) {
    let app = app.clone();
    thread::spawn(move || {
        await_mark(&data, "a-ready");
        if super::wait::measure_startup() {
            clock::publish(&data.join("a-prepare-entered"));
        }
        clock::publish(&data.join("prepared"));
        loop {
            let request = data.join("replacement-request");
            if let Ok(action) = fs::read_to_string(&request) {
                fs::remove_file(request).unwrap();
                let (handle, data) = (app.clone(), data.clone());
                app.run_on_main_thread(move || {
                    let control = handle.state::<ActivationControl>();
                    let window = handle.get_webview_window("main");
                    let result = match action.as_str() {
                        "crash" => {
                            window_recovery::simulate_browser_failure(&handle);
                            String::new()
                        }
                        "ready" => {
                            window
                                .unwrap()
                                .eval("globalThis.releaseActivationReady()")
                                .unwrap();
                            String::new()
                        }
                        "late-old-ready" => {
                            // Mô phỏng IPC của trang đầu chỉ đến adapter sau khi đã cài cửa sổ thay.
                            handle
                                .emit("lilikan://window-activation-ready", 0_u32)
                                .unwrap();
                            String::new()
                        }
                        "late-old-page" => {
                            // Mốc của trang đầu tới Rust sau khi cửa sổ của nó đã bị hủy.
                            let mark = serde_json::json!({
                                "name": "replacement-page-ready",
                                "generation": 0,
                            });
                            handle.emit("b17-test://checkpoint", mark).unwrap();
                            String::new()
                        }
                        "ack" => {
                            window
                                .unwrap()
                                .eval("globalThis.releaseActivationAck()")
                                .unwrap();
                            String::new()
                        }
                        "close" => {
                            window.unwrap().close().unwrap();
                            String::new()
                        }
                        "resume" => {
                            // Chỉ dùng khi tách riêng ca READY hoặc ACK khỏi lỗi thiếu mốc dựng lại.
                            window_recovery::resume_activation(&handle);
                            String::new()
                        }
                        "inspect" => format!(
                            "{} {} {} {} {} {} {}",
                            window.is_some(),
                            control
                                .focus()
                                .is_some_and(|focus| focus.focused || focus.attention),
                            ActivationControl::idle(&handle),
                            control.timer_count(),
                            control.observed_pings(),
                            control.observed_reloads(),
                            ActivationControl::close_acknowledged(&handle),
                        ),
                        millis => control
                            .advance(&handle, Duration::from_millis(millis.parse().unwrap()))
                            .to_string(),
                    };
                    fs::write(data.join("replacement-response.tmp"), result).unwrap();
                    fs::rename(
                        data.join("replacement-response.tmp"),
                        data.join("replacement-response"),
                    )
                    .unwrap();
                })
                .unwrap();
            }
            thread::sleep(Duration::from_millis(10));
        }
    });
}

pub(super) fn request(data: &Path, action: &str) -> String {
    let response = data.join("replacement-response");
    fs::write(data.join("replacement-request.tmp"), action).unwrap();
    fs::rename(
        data.join("replacement-request.tmp"),
        data.join("replacement-request"),
    )
    .unwrap();
    wait_for(action, || response.is_file());
    let result = fs::read_to_string(&response).unwrap();
    fs::remove_file(response).unwrap();
    result
}
