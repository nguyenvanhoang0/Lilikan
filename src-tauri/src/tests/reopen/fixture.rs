//! P-B17: tiến trình Tauri thật, WebView2 thật và dữ liệu chẩn đoán trên thư mục thử riêng.

use std::{
    borrow::Cow,
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{Mutex, MutexGuard},
    thread,
    time::{Duration, Instant},
};

use rusqlite::{Connection, OpenFlags};
use tauri::{
    Assets, Listener, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder, Wry,
    utils::assets::{AssetKey, AssetsIter, CspHash},
    webview::PageLoadEvent,
};
use uuid::Uuid;

use super::{
    clock,
    job::await_enrollment,
    navigation, page_error,
    process::{self, TestDirectory, mark_failure_reported, readings},
    replacement_fixture, stack,
    wait::{
        Failure, LATE_OBSERVATION, LIMIT, RUNNER_LATE_OBSERVATION, Reading, Signal, TICK,
        WINDOWS_WEBVIEW_STARTUP_LIMIT, measure_startup, trace_startup, wait, wait_with_limit,
    },
};

pub(super) use super::process::Process;
use crate::{
    desktop_builder, setup_desktop,
    window_recovery::{self, ActivationControl},
};

const ENV_DATA: &str = "LILIKAN_TEST_B17_DATA";
const ENV_MODE: &str = "LILIKAN_TEST_B17_MODE";
const ENV_ROLE: &str = "LILIKAN_TEST_B17_ROLE";
const HOLD_STAGE: &str = "LILIKAN_TEST_B52_HOLD_STAGE";
pub(super) static DESKTOP: Mutex<()> = Mutex::new(());

fn hold_stage(data: &Path, stage: &str) {
    if std::env::var(HOLD_STAGE).as_deref() == Ok(stage) {
        if stage == "foreign-locked" {
            clock::publish(&data.join("foreign-hold-entered"));
        }
        fs::write(data.join("b52-stage-held"), stage).unwrap();
        loop {
            thread::park();
        }
    }
}

/// Trang của bộ thử. Thư mục chỉ có ở A, nơi ghi mốc WebView2 xin trang.
struct FixtureAssets(Option<PathBuf>);

impl Assets<Wry> for FixtureAssets {
    fn get(&self, key: &AssetKey) -> Option<Cow<'_, [u8]>> {
        if key.as_ref() == "/index.html"
            && let Some(data) = &self.0
        {
            navigation::record(
                data,
                replacement_fixture::current_generation(data),
                clock::now(),
                navigation::Event::PageRequested,
            );
        }
        (key.as_ref() == "/index.html")
            .then_some(Cow::Borrowed(include_bytes!("page.html").as_slice()))
    }

    fn iter(&self) -> Box<AssetsIter<'_>> {
        Box::new(std::iter::empty())
    }

    fn csp_hashes(&self, _: &AssetKey) -> Box<dyn Iterator<Item = CspHash<'_>> + '_> {
        Box::new(std::iter::empty())
    }
}

#[test]
#[ignore = "entry point for subprocess testing a second Lilikan launch"]
fn b17_desktop_child() {
    await_enrollment();
    let directory = PathBuf::from(std::env::var_os(ENV_DATA).unwrap());
    let mode = std::env::var(ENV_MODE).unwrap();
    let role = std::env::var(ENV_ROLE).unwrap();
    if super::process_test::run_cleanup_child(&directory, &mode) {
        return;
    }
    if mode == "foreign-holder" {
        clock::publish(&directory.join("foreign-setup-entered"));
        let holder = crate::tests::Harness::with_picker(&directory, Some(directory.join("vault")));
        clock::publish(&directory.join("foreign-vault-open-started"));
        let opened = holder.open_vault();
        clock::publish(&directory.join("foreign-vault-open-replied"));
        assert_eq!(opened["status"], "opened");
        hold_stage(&directory, "foreign-locked");
        clock::publish(&directory.join("foreign-locked"));
        // Tiến trình trợ giúp giữ kho nhưng không tạo ứng dụng Tauri thật.
        loop {
            thread::park();
        }
    }
    hold_stage(&directory, "webview");
    let mut context = tauri::generate_context!();
    context.config_mut().identifier = app_identifier(&directory);
    context.config_mut().build.dev_url = None;
    if replacement_fixture::is_case(&mode) {
        for window in &mut context.config_mut().app.windows {
            window.create = false;
            window.data_directory = Some(directory.join(format!("{role}-replacement-data")));
        }
    } else {
        context.config_mut().app.windows.clear();
    }
    context.set_assets(Box::new(FixtureAssets(
        (role == "a").then(|| directory.clone()),
    )));
    let before_plugin = directory.join(format!("{role}-before-single-instance"));
    let replacement_build = directory.join("replacement-build-started");
    let replacement_page = directory.join("a-replacement-page-load-finished");
    let page_marks = directory.clone();
    let builder = tauri::Builder::default().any_thread().plugin(
        tauri::plugin::Builder::<Wry>::new("b17-before-single-instance")
            .setup(move |_, _| {
                fs::write(&before_plugin, [])?;
                Ok(())
            })
            .on_page_load(move |webview, payload| {
                if webview.label() == "main"
                    && payload.event() == PageLoadEvent::Finished
                    && payload.url().scheme() != "about"
                    && replacement_build.is_file()
                    && !replacement_page.is_file()
                {
                    clock::publish(&replacement_page);
                    navigation::record(
                        &page_marks,
                        replacement_fixture::REPLACEMENT_GENERATION,
                        clock::now(),
                        navigation::Event::TauriFinished,
                    );
                }
            })
            .build(),
    );
    let app = desktop_builder(builder)
        .unwrap()
        .setup(move |app| {
            clock::publish(&directory.join(format!("{role}-setup-entered")));
            let started = Instant::now();
            let vault = directory.join("vault");
            let flags = directory.clone();
            let a = role == "a";
            let mode_for_page = serde_json::to_string(&mode).unwrap();
            let replacement = replacement_fixture::is_case(&mode);
            let measure_initial_startup = a && replacement && measure_startup();
            let webview_data = flags.join(format!("{role}-webview"));
            let webview_requested = flags.join(format!("{role}-webview-requested"));
            let webview_built = flags.join(format!("{role}-webview-built"));
            let page_load = flags.join(format!("{role}-page-load-finished"));
            let initial_marks = flags.clone();
            let adapter_ready = flags.join(format!("{role}-adapter-ready"));
            fs::create_dir(&webview_data).unwrap();
            let stage = flags.join(format!("{role}-stage"));
            fs::write(&stage, "building the WebView").unwrap();
            let errors = flags.clone();
            let error_role = role.clone();
            app.listen("b17-test://error", move |event| {
                page_error::publish(&errors, &error_role, &page_error::message(event.payload()));
            });
            let markers = flags.clone();
            app.listen("b17-test://checkpoint", move |event| {
                let current = replacement_fixture::current_generation(&markers);
                let Some(name) = navigation::accept_checkpoint(event.payload(), current) else {
                    clock::publish(&markers.join(format!("{role}-stale-checkpoint")));
                    return;
                };
                // Trang ban đầu và trang thay dùng hai tên mốc cho cùng một ý: trang đã chạy.
                if role == "a" && (name == "webview-loaded" || name == "replacement-page-ready") {
                    navigation::record(
                        &markers,
                        current,
                        clock::now(),
                        navigation::Event::PageReady,
                    );
                }
                if name == "replacement-page-ready" && role == "a" {
                    clock::publish(&markers.join("a-replacement-scenario-ready"));
                }
                let name = format!("{role}-{name}");
                hold_stage(&markers, &name);
                clock::publish(&markers.join(name));
            });
            if a && mode == "closing" {
                for (event, marker) in [
                    ("lilikan://close-acknowledged", "a-close-ack-received"),
                    ("lilikan://close-finished", "a-close-finished-received"),
                ] {
                    let marker = flags.join(marker);
                    app.listen(event, move |_| clock::publish(&marker));
                }
            }
            let startup = mode.starts_with("startup-");
            let window_delay = match mode.as_str() {
                "startup-window-in-time" => Some(2_000),
                "startup-window-after-deadline" => Some(3_100),
                _ => None,
            };
            let forwarded = flags.clone();
            let mut activation = ActivationControl::new(
                startup
                    || replacement
                    || matches!(
                        mode.as_str(),
                        "unresponsive"
                            | "quick"
                            | "closing"
                            | "presenter-order"
                            | "presenter-visible"
                    ),
            )
            .with_forwarded(move |receipt| {
                let marker = if receipt == 1 && forwarded.join("withhold-forwarded-1").is_file() {
                    "forwarded-1-withheld".to_owned()
                } else {
                    format!("forwarded-{receipt}")
                };
                fs::write(forwarded.join(marker), []).unwrap();
            });
            if startup || replacement || mode == "unresponsive" {
                activation = activation.with_manual_clock();
            }
            if window_delay.is_some() {
                // Chạy ngay tác vụ native của lần mở khi chưa có cửa sổ chính.
                activation = activation.with_reordered_delivery(|_, post| post());
            }
            if mode == "unresponsive" {
                let gate = flags.clone();
                activation = activation.with_reordered_delivery(move |receipt, post| {
                    if receipt == 1 {
                        let gate = gate.clone();
                        fs::write(gate.join("first-post-held"), []).unwrap();
                        thread::spawn(move || {
                            wait_for("release the first native task", || {
                                gate.join("release-first-post").is_file()
                            });
                            post();
                        });
                    } else {
                        post();
                    }
                });
            }
            if mode == "presenter-order" {
                let gate = flags.clone();
                let processed = flags.clone();
                activation = activation.with_deferred_dialog(
                    move |post| {
                        let gate = gate.clone();
                        fs::write(gate.join("presentation-held"), []).unwrap();
                        thread::spawn(move || {
                            wait_for("release the queued presentation", || {
                                gate.join("release-presentation").is_file()
                            });
                            post();
                        });
                    },
                    move || fs::write(processed.join("presentation-processed"), []).unwrap(),
                );
            }
            if startup
                || matches!(
                    mode.as_str(),
                    "unresponsive" | "closing" | "presenter-order"
                )
            {
                let dialog_flags = flags.clone();
                activation = activation.with_dialog(move |reply| {
                    let flags = dialog_flags.clone();
                    let shown = flags.join("incident-open");
                    assert!(!shown.exists(), "only one incident dialog can be open");
                    fs::write(&shown, []).unwrap();
                    thread::spawn(move || {
                        let mut reload = false;
                        wait_for("the test answers the incident dialog", || {
                            reload = fs::remove_file(flags.join("choose-reload")).is_ok();
                            reload || fs::remove_file(flags.join("choose-wait")).is_ok()
                        });
                        fs::remove_file(shown).unwrap();
                        reply(reload);
                    });
                });
            }
            if replacement {
                activation = replacement_fixture::control(activation, &flags, &mode);
                app.manage(replacement_fixture::replacement_control(&flags, &mode));
            }
            app.manage(activation);
            if let Some(delay) = window_delay {
                assert!(app.get_webview_window("main").is_none());
                window_recovery::activate_existing(app.handle());
                assert!(flags.join("forwarded-1").is_file());
                assert!(
                    !app.state::<ActivationControl>()
                        .advance(app.handle(), Duration::from_millis(delay))
                );
            }
            clock::publish(&webview_requested);
            // Nhánh đo P-B89: A mở trang trống trước để gắn listener rồi mới điều hướng.
            let url = if a {
                WebviewUrl::External("about:blank".parse().unwrap())
            } else {
                WebviewUrl::default()
            };
            let trace = replacement_fixture::navigation_trace(&flags);
            let window = WebviewWindowBuilder::new(app, "main", url)
                .title("Lilikan B17")
                .data_directory(webview_data)
                .initialization_script(format!(
                    "globalThis.testMode = {mode_for_page}; globalThis.measureInitialStartup = {measure_initial_startup};"
                ))
                .on_page_load(move |_, payload| {
                    if payload.event() == PageLoadEvent::Finished
                        && payload.url().scheme() != "about"
                        && !page_load.is_file()
                    {
                        clock::publish(&page_load);
                        if a {
                            navigation::record(
                                &initial_marks,
                                0,
                                clock::now(),
                                navigation::Event::TauriFinished,
                            );
                        }
                    }
                })
                .maximized(a && mode == "maximized")
                .fullscreen(a && mode == "foreground")
                .build()?;
            clock::publish(&webview_built);
            if a {
                window_recovery::navigate_traced(&window, 0, &trace);
            }
            fs::write(&stage, "WebView built").unwrap();
            setup_desktop(
                app,
                directory,
                Box::new(move || Some(vault.clone())),
                Box::new(|| None),
                Box::new(|| None),
                started,
            )?;
            clock::publish(&adapter_ready);
            fs::write(&stage, "adapter ready").unwrap();
            if a && replacement {
                replacement_fixture::serve(app.handle(), flags);
            } else if a {
                let cover = matches!(mode.as_str(), "foreground" | "closing")
                    .then(|| {
                        WebviewWindowBuilder::new(
                            app,
                            "test-cover",
                            WebviewUrl::External("about:blank".parse().unwrap()),
                        )
                        .visible(false)
                        .title("B17 test foreground")
                        .build()
                    })
                    .transpose()?;
                let handle = app.handle().clone();
                thread::spawn(move || {
                    report_wait(
                        "A opens the vault",
                        await_startup_marker(
                            &flags.join("a-ready"),
                            clock::now(),
                            WINDOWS_WEBVIEW_STARTUP_LIMIT,
                            clock::now,
                            thread::sleep,
                            readings,
                        ),
                    );
                    let prepare = window.clone();
                    let prepared = flags.clone();
                    let cover_for_setup = cover.clone();
                    handle
                        .run_on_main_thread(move || {
                            clock::publish(&prepared.join("a-prepare-entered"));
                            if mode == "maximized" {
                                fs::write(prepared.join("maximized-bounds"), bounds(&prepare))
                                    .unwrap();
                                prepare.minimize().unwrap();
                            }
                            if mode == "unresponsive" {
                                window_recovery::simulate_renderer_failure(prepare.app_handle());
                            }
                            if let Some(cover) = cover_for_setup {
                                cover.show().unwrap();
                                cover.set_focus().unwrap();
                                if mode == "closing" {
                                    prepare.close().unwrap();
                                }
                            }
                            clock::publish(&prepared.join("prepared"));
                        })
                        .unwrap();
                    loop {
                        if fs::remove_file(flags.join("release-activation-ready")).is_ok() {
                            window.eval("globalThis.releaseActivationReady()").unwrap();
                        }
                        if fs::remove_file(flags.join("release-activation-ack")).is_ok() {
                            window.eval("globalThis.releaseActivationAck()").unwrap();
                        }
                        if fs::remove_file(flags.join("close-for-test")).is_ok() {
                            window.close().unwrap();
                        }
                        if flags.join("verify-close-ack").is_file()
                            && ActivationControl::close_acknowledged(&handle)
                        {
                            fs::rename(
                                flags.join("verify-close-ack"),
                                flags.join("close-acknowledged-native"),
                            )
                            .unwrap();
                        }
                        if fs::remove_file(flags.join("inspect-unresponsive")).is_ok() {
                            let flags = flags.clone();
                            let app = handle.clone();
                            handle
                                .run_on_main_thread(move || {
                                    fs::write(
                                        flags.join("unresponsive-visible"),
                                        window_recovery::unresponsive_visible(&app).to_string(),
                                    )
                                    .unwrap();
                                })
                                .unwrap();
                        }
                        if fs::remove_file(flags.join("check-window")).is_ok() {
                            let window = window.clone();
                            let flags = flags.clone();
                            let observed = handle.clone();
                            handle
                                .run_on_main_thread(move || {
                                    let control = observed.state::<ActivationControl>();
                                    let focus = control.focus();
                                    fs::write(
                                        flags.join("activation-timers"),
                                        control.timer_count().to_string(),
                                    )
                                    .unwrap();
                                    fs::write(
                                        flags.join("window-state"),
                                        format!(
                                            "{} {} {} {}",
                                            focus.is_some_and(|result| result.focused),
                                            focus.is_some_and(|result| result.attention),
                                            window.is_minimized().unwrap(),
                                            window.is_maximized().unwrap()
                                        ),
                                    )
                                    .unwrap();
                                    fs::write(flags.join("bounds"), bounds(&window)).unwrap();
                                    fs::write(
                                        flags.join("fullscreen"),
                                        window.is_fullscreen().unwrap().to_string(),
                                    )
                                    .unwrap();
                                })
                                .unwrap();
                        }
                        if let Ok(elapsed) = fs::read_to_string(flags.join("advance"))
                            && let Ok(millis) = elapsed.parse()
                        {
                            fs::remove_file(flags.join("advance")).unwrap();
                            let observed = handle.clone();
                            let flags = flags.clone();
                            handle
                                .run_on_main_thread(move || {
                                    let shown = observed
                                        .state::<ActivationControl>()
                                        .advance(&observed, Duration::from_millis(millis));
                                    fs::write(flags.join("deadline-checked"), shown.to_string())
                                        .unwrap();
                                })
                                .unwrap();
                        }
                        let check_idle = flags.join("check-idle");
                        if check_idle.is_file() && ActivationControl::idle(&handle) {
                            fs::remove_file(check_idle).unwrap();
                        }
                        if flags.join("release-session-end").is_file() {
                            if let Some(cover) = &cover {
                                cover.destroy().unwrap();
                            }
                            clock::publish(&flags.join("a-session-end-eval-requested"));
                            window.eval("globalThis.releaseSessionEnd?.()").unwrap();
                            break;
                        }
                        thread::sleep(TICK);
                    }
                });
            }
            Ok(())
        })
        .build(context)
        .unwrap();
    app.run(window_recovery::run_event);
}

pub(super) fn app_identifier(data: &Path) -> String {
    format!(
        "io.github.nguyenvanhoang0.lilikan.b17.{}",
        data.file_name().unwrap().to_string_lossy()
    )
}

fn bounds(window: &WebviewWindow) -> String {
    format!(
        "{:?} {:?}",
        window.outer_position().unwrap(),
        window.outer_size().unwrap()
    )
}

pub(super) fn desktop_command(data: &Path, mode: &str, role: &str) -> Command {
    let mut command = Command::new(std::env::current_exe().unwrap());
    command
        .args([
            "--ignored",
            "--exact",
            "--nocapture",
            "tests::reopen::fixture::b17_desktop_child",
        ])
        .env(ENV_DATA, data)
        .env(ENV_MODE, mode)
        .env(ENV_ROLE, role)
        .stdin(Stdio::null());
    command
}

pub(super) fn launch(data: &Path, mode: &str, role: &str) -> Process {
    Process::spawn(&mut desktop_command(data, mode, role), data, mode, role)
}

pub(super) fn wait_for(message: &str, ready: impl FnMut() -> bool) {
    report_wait(message, await_condition(clock::now(), ready));
}

fn await_condition(start: Duration, mut ready: impl FnMut() -> bool) -> Result<(), Box<Failure>> {
    wait(
        start,
        clock::now,
        thread::sleep,
        || {
            let signal = ready().into();
            process::page_error().map_or(signal, Signal::PageError)
        },
        readings,
    )
}

pub(super) fn wait_for_phase(
    data: &Path,
    phase: &str,
    target: &str,
    markers: &[&str],
    mut ready: impl FnMut() -> bool,
) {
    let start = clock::now();
    let mut seen = None;
    let result = await_condition(start, || {
        let ready = ready();
        if ready && seen.is_none() {
            seen = Some(clock::now().as_micros());
        }
        ready
    });
    if measure_startup() || result.is_err() {
        let markers_us: serde_json::Map<_, _> = markers
            .iter()
            .map(|&marker| {
                (
                    marker.to_owned(),
                    serde_json::json!(clock::read(&data.join(marker)).map(|at| at.as_micros())),
                )
            })
            .collect();
        let trace = serde_json::json!({
            "test": thread::current().name(),
            "phase": phase,
            "target": target,
            "classification": result.as_ref().err().map_or("on_time", |error| error.category),
            "wait_started_us": start.as_micros(),
            "wait_limit_us": LIMIT.as_micros(),
            "target_observed_us": seen,
            "markers_us": markers_us,
        });
        writeln!(io::stderr().lock(), "B52_PHASE {trace}").unwrap();
    }
    if let Err(error) = &result
        && error.timed_out()
        && let Some(pid) = process::running_pid("A")
    {
        // Lấy trước khi `report_wait` làm đỏ ca, vì khi đó A và các tiến trình con bị dọn.
        capture_timeout(pid, start);
    }
    report_wait(target, result);
}

/// Bằng chứng của A đã quá hạn: tiến trình con WebView2, rồi ngăn xếp nếu máy có debugger.
fn capture_timeout(pid: u32, started: Duration) {
    if measure_startup() {
        stack::report_webview_processes(pid);
    }
    if let Some(debugger) = std::env::var_os(stack::DEBUGGER) {
        stack::begin(debugger, pid, started).join().unwrap();
    }
}

fn report_wait(message: &str, result: Result<(), Box<Failure>>) {
    if let Err(error) = result {
        mark_failure_reported();
        panic!("{message}: {error}");
    }
}

pub(super) fn wait_for_vault_stage(data: &Path, marker: &str) {
    let limit = if marker == "a-vault-locked" {
        WINDOWS_WEBVIEW_STARTUP_LIMIT
    } else {
        LIMIT
    };
    let result = await_vault_stage(data, marker, limit, clock::now, thread::sleep);
    if marker == "foreign-locked" {
        report_startup("foreign-holder", marker, "FOREIGN", limit, &result);
    } else {
        report_startup("locked-vault", marker, "A", limit, &result);
    }
    report_wait(marker, result);
}

fn await_vault_stage(
    data: &Path,
    marker: &str,
    limit: Duration,
    now: impl Fn() -> Duration,
    pause: impl FnMut(Duration),
) -> Result<(), Box<Failure>> {
    await_startup_marker(&data.join(marker), now(), limit, now, pause, readings)
}

pub(super) fn test_directory() -> (MutexGuard<'static, ()>, TestDirectory) {
    let desktop = DESKTOP.lock().unwrap_or_else(|error| error.into_inner());
    let dir = tempfile::Builder::new()
        .prefix(&format!("b17-{}-", Uuid::new_v4()))
        .tempdir()
        .unwrap();
    fs::create_dir(dir.path().join("vault")).unwrap();
    (desktop, TestDirectory::new(dir))
}

pub(super) fn started(
    mode: &str,
    limit: Duration,
) -> (MutexGuard<'static, ()>, TestDirectory, Process) {
    let (desktop, dir) = test_directory();
    let primary = launch(dir.path(), mode, "a");
    let result = await_prepared(dir.path(), &primary, limit, clock::now, thread::sleep);
    report_startup(mode, "prepared", "A", limit, &result);
    report_wait("A waiting for prepared", result);
    (desktop, dir, primary)
}

fn await_prepared(
    data: &Path,
    primary: &Process,
    limit: Duration,
    now: impl Fn() -> Duration,
    pause: impl FnMut(Duration),
) -> Result<(), Box<Failure>> {
    let started = primary.started();
    let result = await_startup_marker(&data.join("prepared"), started, limit, now, pause, readings);
    // Chỉ lấy ngăn xếp khi ca đã quá hạn thật và A vẫn chưa tới mốc: CDB đóng băng mọi luồng
    // của A nên gắn trong lúc còn chờ có thể tự làm ca quá hạn.
    if result.is_err()
        && clock::now() >= started + limit
        && !data.join("prepared").is_file()
        && primary.try_wait().is_none()
    {
        capture_timeout(primary.id(), started);
    }
    if measure_startup() || result.is_err() {
        let cutoff = started + limit;
        navigation::report(&mut io::stderr().lock(), data, 0, cutoff, clock::now()).unwrap();
    }
    result
}

fn await_startup_marker(
    marker: &Path,
    start: Duration,
    limit: Duration,
    now: impl Fn() -> Duration,
    mut pause: impl FnMut(Duration),
    inspect: impl FnMut() -> Vec<Reading>,
) -> Result<(), Box<Failure>> {
    let written = || clock::read(marker).map(|mark| mark.saturating_sub(start));
    wait_with_limit(
        start,
        limit,
        &now,
        &mut pause,
        || {
            let signal = written().map_or(Signal::Unwritten, Signal::Written);
            process::page_error().map_or(signal, Signal::PageError)
        },
        inspect,
    )
    .map_err(|mut error| {
        let observation = if measure_startup() {
            RUNNER_LATE_OBSERVATION
        } else {
            LATE_OBSERVATION
        };
        error.observe_late(
            || now().saturating_sub(start),
            &mut pause,
            written,
            observation,
        );
        error
    })
}

fn report_startup(
    mode: &str,
    marker: &str,
    role: &str,
    limit: Duration,
    result: &Result<(), Box<Failure>>,
) {
    if measure_startup()
        && let Some(reading) = readings().into_iter().find(|reading| reading.role == role)
    {
        trace_startup(
            mode,
            marker,
            limit,
            result.as_ref().err().map(Box::as_ref),
            &reading,
        );
    }
}

#[path = "startup_test.rs"]
mod startup_test;

pub(super) fn diagnostics(data: &Path) -> (i64, Option<String>) {
    // Đọc kết cục của đúng dòng đầu. Bộ quan sát không tham gia ghi hay chạy migration.
    let db = Connection::open_with_flags(
        data.join("diagnostics.sqlite3"),
        OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap();
    db.busy_timeout(LIMIT).unwrap();
    db.query_row(
        "SELECT count(*), (SELECT outcome FROM diag_runs ORDER BY rowid LIMIT 1) FROM diag_runs",
        [],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )
    .unwrap()
}

pub(super) fn expect_secondary_exit(process: &Process, data: &Path, role: &str) {
    wait_for("secondary exits before starting its own WebView", || {
        process.try_wait().is_some()
    });
    assert!(!data.join(format!("{role}-ready")).is_file());
    assert!(process.try_wait().unwrap().success());
}

pub(super) fn expect_foreground_or_attention(data: &Path) -> String {
    fs::write(data.join("check-window"), []).unwrap();
    wait_for(
        "activation focused A or requested taskbar attention",
        || {
            fs::read_to_string(data.join("window-state")).is_ok_and(|state| {
                state.starts_with("true false ") || state.starts_with("false true ")
            })
        },
    );
    fs::read_to_string(data.join("window-state")).unwrap()
}
