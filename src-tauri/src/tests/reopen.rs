//! P-B17: tiến trình Tauri thật, WebView2 thật và dữ liệu chẩn đoán trên thư mục thử riêng.

use std::{
    borrow::Cow,
    fs,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{Mutex, MutexGuard},
    thread,
    time::{Duration, Instant},
};

use lilikan_core::foundation::n1_vault::storage::{DbFile, open_machine_file};
use tauri::{
    Assets, Listener, WebviewUrl, WebviewWindowBuilder, Wry,
    utils::assets::{AssetKey, AssetsIter, CspHash},
};
use uuid::Uuid;

use crate::{desktop_builder, setup_desktop, window_recovery};

const ENV_DATA: &str = "LILIKAN_TEST_B17_DATA";
const ENV_MODE: &str = "LILIKAN_TEST_B17_MODE";
const ENV_ROLE: &str = "LILIKAN_TEST_B17_ROLE";
const TICK: Duration = Duration::from_millis(10);
const LIMIT: Duration = Duration::from_secs(15);
static DESKTOP: Mutex<()> = Mutex::new(());

struct FixtureAssets;

impl Assets<Wry> for FixtureAssets {
    fn get(&self, key: &AssetKey) -> Option<Cow<'_, [u8]>> {
        (key.as_ref() == "/index.html")
            .then_some(Cow::Borrowed(include_bytes!("reopen.html").as_slice()))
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
    let directory = PathBuf::from(std::env::var_os(ENV_DATA).unwrap());
    let mode = std::env::var(ENV_MODE).unwrap();
    let role = std::env::var(ENV_ROLE).unwrap();
    let mut context = tauri::generate_context!();
    context.config_mut().identifier = format!(
        "io.github.nguyenvanhoang0.lilikan.b17.{}",
        directory.file_name().unwrap().to_string_lossy()
    );
    context.config_mut().build.dev_url = None;
    context.config_mut().app.windows.clear();
    context.set_assets(Box::new(FixtureAssets));
    let app = desktop_builder(tauri::Builder::default().any_thread())
        .setup(move |app| {
            let started = Instant::now();
            let vault = directory.join("vault");
            let flags = directory.clone();
            let a = role == "a";
            let mode_for_page = serde_json::to_string(&mode).unwrap();
            let webview_data = flags.join(format!("{role}-webview"));
            fs::create_dir(&webview_data).unwrap();
            let stage = flags.join(format!("{role}-stage"));
            fs::write(&stage, "building the WebView").unwrap();
            let error = flags.join(format!("{role}-error"));
            app.listen("b17-test://error", move |event| {
                fs::write(&error, event.payload()).unwrap();
            });
            let markers = flags.clone();
            app.listen("b17-test://checkpoint", move |event| {
                let name: String = serde_json::from_str(event.payload()).unwrap();
                fs::write(markers.join(format!("{role}-{name}")), []).unwrap();
            });
            let window = WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
                .title("Lilikan B17")
                .data_directory(webview_data)
                .initialization_script(format!("globalThis.testMode = {mode_for_page};"))
                .maximized(a && mode == "maximized")
                .build()?;
            fs::write(&stage, "WebView built").unwrap();
            setup_desktop(
                app,
                directory,
                Box::new(move || Some(vault.clone())),
                started,
            )?;
            fs::write(&stage, "adapter ready").unwrap();
            if a {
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
                    wait_for("A opens the vault", || flags.join("a-ready").is_file());
                    let prepare = window.clone();
                    let prepared = flags.clone();
                    let cover_for_setup = cover.clone();
                    handle
                        .run_on_main_thread(move || {
                            if mode == "maximized" {
                                prepare.minimize().unwrap();
                            }
                            if let Some(cover) = cover_for_setup {
                                cover.show().unwrap();
                                cover.set_focus().unwrap();
                                if mode == "closing" {
                                    prepare.close().unwrap();
                                }
                            }
                            fs::write(prepared.join("prepared"), []).unwrap();
                        })
                        .unwrap();
                    loop {
                        if flags.join("check-window").is_file() {
                            let window = window.clone();
                            let flags = flags.clone();
                            handle
                                .run_on_main_thread(move || {
                                    fs::write(
                                        flags.join("window-state"),
                                        format!(
                                            "{} {} {}",
                                            window.is_focused().unwrap(),
                                            window.is_minimized().unwrap(),
                                            window.is_maximized().unwrap()
                                        ),
                                    )
                                    .unwrap();
                                })
                                .unwrap();
                        }
                        if flags.join("release-session-end").is_file() {
                            if let Some(cover) = &cover {
                                cover.destroy().unwrap();
                            }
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

struct Process(Child);

impl Drop for Process {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn launch(data: &Path, mode: &str, role: &str) -> Process {
    Process(
        Command::new(std::env::current_exe().unwrap())
            .args(["--ignored", "--exact", "tests::reopen::b17_desktop_child"])
            .env(ENV_DATA, data)
            .env(ENV_MODE, mode)
            .env(ENV_ROLE, role)
            .stdin(Stdio::null())
            .spawn()
            .unwrap(),
    )
}

fn wait_for(message: &str, mut ready: impl FnMut() -> bool) {
    let start = Instant::now();
    while !ready() {
        assert!(start.elapsed() < LIMIT, "{message}");
        thread::sleep(TICK);
    }
}

fn started(mode: &str) -> (MutexGuard<'static, ()>, tempfile::TempDir, Process) {
    let desktop = DESKTOP.lock().unwrap_or_else(|error| error.into_inner());
    let dir = tempfile::Builder::new()
        .prefix(&format!("b17-{}-", Uuid::new_v4()))
        .tempdir()
        .unwrap();
    fs::create_dir(dir.path().join("vault")).unwrap();
    let primary = launch(dir.path(), mode, "a");
    wait_for("A completed setup", || {
        if let Ok(error) = fs::read_to_string(dir.path().join("a-error")) {
            panic!("test WebView error: {error}");
        }
        dir.path().join("prepared").is_file()
    });
    (desktop, dir, primary)
}

fn diagnostics(data: &Path) -> (i64, i64) {
    open_machine_file(data, DbFile::Diagnostics)
        .and_then(|db| {
            db.query_row(
                "SELECT count(*), count(outcome) FROM diag_runs",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .map_err(Into::into)
        })
        .unwrap()
}

fn expect_secondary_exit(process: &mut Process, data: &Path, role: &str) {
    wait_for("secondary exits before starting its own WebView", || {
        assert!(!data.join(format!("{role}-ready")).is_file());
        process.0.try_wait().unwrap().is_some()
    });
    assert!(process.0.try_wait().unwrap().unwrap().success());
}

// Nghiệm thu P-B17, ca 1: A đã mở kho và dòng của A chưa có kết cục.
#[test]
fn b17_second_launch_does_not_start_a_recorder() {
    let (_desktop, data, _a) = started("foreground");
    wait_for("A committed an open diagnostics run", || {
        diagnostics(data.path()) == (1, 0)
    });
    let mut b = launch(data.path(), "foreground", "b");
    wait_for(
        "B exits or its old recorder changes the diagnostics rows",
        || b.0.try_wait().unwrap().is_some() || diagnostics(data.path()) != (1, 0),
    );
    assert_eq!(diagnostics(data.path()), (1, 0));
    expect_secondary_exit(&mut b, data.path(), "b");
}

// Nghiệm thu P-B17, ca 2: khôi phục cửa sổ phóng to từ thanh tác vụ.
#[test]
fn b17_reopens_the_minimized_maximized_window() {
    let (_desktop, data, _a) = started("maximized");
    let mut b = launch(data.path(), "maximized", "b");
    fs::write(data.path().join("check-window"), []).unwrap();
    wait_for("A is restored and still maximized", || {
        fs::read_to_string(data.path().join("window-state"))
            .is_ok_and(|state| state.ends_with("false true"))
    });
    expect_secondary_exit(&mut b, data.path(), "b");
}

// Nghiệm thu P-B17, ca 3: đóng đang chờ kết quả, tiến trình thứ hai chỉ kích hoạt cửa sổ.
#[test]
fn b17_second_launch_does_not_cancel_the_acknowledged_close() {
    let (_desktop, data, mut a) = started("closing");
    wait_for(
        "the WebView acknowledged close and is waiting on session_end",
        || data.path().join("a-session-end-pending").is_file(),
    );
    let closing = Instant::now();
    thread::sleep(Duration::from_secs(2));
    let mut b = launch(data.path(), "closing", "b");
    thread::sleep(Duration::from_secs(5).saturating_sub(closing.elapsed()));
    assert!(a.0.try_wait().unwrap().is_none());
    assert!(data.path().join("a-activation").is_file());
    fs::write(data.path().join("release-session-end"), []).unwrap();
    expect_secondary_exit(&mut b, data.path(), "b");
    wait_for("A exits after its acknowledged close finishes", || {
        a.0.try_wait().unwrap().is_some()
    });
}

// Nghiệm thu P-B17, ca 4: tiến trình B thật; A gửi câu hỏi tới trang giữ phản hồi.
#[test]
fn b17_second_launch_queries_a_webview_that_holds_its_reply() {
    let (_desktop, data, _a) = started("unresponsive");
    let mut b = launch(data.path(), "unresponsive", "b");
    wait_for(
        "A pinged the WebView while the native loop was alive",
        || data.path().join("a-activation").is_file(),
    );
    expect_secondary_exit(&mut b, data.path(), "b");
}

// Nghiệm thu P-B17, ca 6: hai tiến trình gửi tín hiệu tới cùng cửa sổ.
#[test]
fn b17_two_quick_launches_only_activate_the_primary() {
    let (_desktop, data, _a) = started("quick");
    let mut b = launch(data.path(), "quick", "b");
    thread::sleep(Duration::from_millis(200));
    let mut c = launch(data.path(), "quick", "c");
    expect_secondary_exit(&mut b, data.path(), "b");
    expect_secondary_exit(&mut c, data.path(), "c");
    assert_eq!(diagnostics(data.path()), (1, 0));
}
