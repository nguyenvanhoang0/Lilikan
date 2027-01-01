//! Nghiệm thu P-G51: trang chạy vòng lặp vô hạn thật trên WebView2, không dùng sự kiện giả.
//!
//! Mỗi ca chạy trong tiến trình riêng: vòng lặp Tauri và bộ ghi chẩn đoán chỉ mở được một lần mỗi tiến trình.

use std::{
    borrow::Cow,
    io::{self, Write},
    path::PathBuf,
    process::Command,
    sync::{Mutex, mpsc},
    thread,
    time::{Duration, Instant},
};

use tauri::{
    Assets, Listener, Manager, Wry,
    utils::assets::{AssetKey, AssetsIter, CspHash},
};

use super::{reload_page, simulate_browser_failure};
use crate::window_recovery::{self, MAIN_WINDOW, create_main_window};

const CHILD: &str = "window_recovery::windows::stuck_page_tests::g51_stuck_page_child";
const DATA: &str = "LILIKAN_G51_DATA";
const CASE: &str = "LILIKAN_G51_CASE";
const PAGE: &str = "g51-test://page";
const ALIVE: &str = "g51-test://alive";
/// Máy CI Windows có lúc dựng một WebView mất hàng chục giây.
const LIMIT: Duration = Duration::from_secs(120);
/// Chờ `Reload()` cứu trang. Đường dựng lại cửa sổ chỉ mất vài giây trên cùng máy.
const RELOAD_LIMIT: Duration = Duration::from_secs(30);
/// Trang rảnh trả lời trong vài mili giây, nên im chừng này là đang kẹt thật.
const SILENCE: Duration = Duration::from_secs(2);
const ROUTE: &str = "#/story/g51";

/// Trang của bộ thử thay cho `app/dist`, mà job Tauri để trống.
struct Page;

impl Assets<Wry> for Page {
    fn get(&self, key: &AssetKey) -> Option<Cow<'_, [u8]>> {
        (key.as_ref() == "/index.html")
            .then_some(Cow::Borrowed(include_bytes!("stuck_page.html").as_slice()))
    }

    fn iter(&self) -> Box<AssetsIter<'_>> {
        Box::new(std::iter::empty())
    }

    fn csp_hashes(&self, _: &AssetKey) -> Box<dyn Iterator<Item = CspHash<'_>> + '_> {
        Box::new(std::iter::empty())
    }
}

/// Điều trang báo mỗi lần dựng xong hoặc đổi tuyến.
#[derive(Debug, serde::Deserialize)]
struct Report {
    hash: String,
    reloaded: u32,
}

struct Desk {
    app: tauri::AppHandle,
    pages: mpsc::Receiver<Report>,
    alive: mpsc::Receiver<()>,
}

impl Desk {
    fn eval(&self, script: &str) {
        let window = self.app.get_webview_window(MAIN_WINDOW).unwrap();
        window.eval(script).unwrap();
    }

    fn next_page(&self) -> Report {
        self.pages.recv_timeout(LIMIT).unwrap()
    }

    fn open_route(&self) {
        assert_eq!(self.next_page().hash, "");
        self.eval(&format!("location.hash = '{ROUTE}'"));
        assert_eq!(self.next_page().hash, ROUTE);
    }

    /// Cho trang vào vòng lặp vô hạn rồi chứng minh nó đã thôi trả lời.
    fn hang(&self) {
        let ask = "window.sayAlive()";
        self.eval(ask);
        self.alive.recv_timeout(LIMIT).unwrap();
        self.eval("for (;;) {}");
        self.eval(ask);
        assert!(
            self.alive.recv_timeout(SILENCE).is_err(),
            "the page must be stuck"
        );
    }

    fn on_main(&self, task: impl FnOnce(&tauri::AppHandle) + Send + 'static) {
        let app = self.app.clone();
        self.app.run_on_main_thread(move || task(&app)).unwrap();
    }

    fn measure(&self, name: &str, outcome: &str, started: Instant) {
        let elapsed = started.elapsed().as_millis();
        writeln!(
            io::stderr().lock(),
            "G51_MEASURE {name} outcome={outcome} elapsed_ms={elapsed}"
        )
        .unwrap();
    }
}

fn run_case(case: &str) {
    let directory = tempfile::tempdir().unwrap();
    let status = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", CHILD, "--ignored", "--nocapture"])
        .env(DATA, directory.path())
        .env(CASE, case)
        .status()
        .unwrap();
    assert!(status.success(), "{case}");
}

// Ca 1: số đo quyết định cách cứu.
#[test]
fn g51_measures_whether_reload_rescues_a_stuck_page() {
    run_case("reload");
}

#[test]
fn g51_measures_whether_a_new_window_rescues_a_stuck_page() {
    run_case("recreate");
}

fn check(case: &str, desk: &Desk) {
    desk.open_route();
    desk.hang();
    match case {
        "reload" => {
            let started = Instant::now();
            desk.on_main(|app| {
                reload_page(&app.get_webview_window(MAIN_WINDOW).unwrap()).unwrap();
            });
            let page = desk.pages.recv_timeout(RELOAD_LIMIT);
            let outcome = if page.is_ok() { "recovered" } else { "stuck" };
            desk.measure("reload", outcome, started);
            let recovery = desk.app.state::<window_recovery::WindowRecovery>();
            let reported = recovery.lifecycle.lock().unwrap().hang.is_open();
            desk.measure("unresponsive-event", &reported.to_string(), started);
        }
        "recreate" => {
            let started = Instant::now();
            let (sender, address) = mpsc::channel();
            desk.on_main(move |app| {
                let window = app.get_webview_window(MAIN_WINDOW).unwrap();
                let _ = sender.send(window.url().map(|url| url.to_string()));
            });
            let address = address.recv_timeout(LIMIT).unwrap().unwrap();
            desk.measure("url", &address, started);
            assert!(address.ends_with(ROUTE), "{address}");
            let started = Instant::now();
            desk.on_main(simulate_browser_failure);
            assert_eq!(desk.next_page().reloaded, 1);
            desk.measure("recreate", "recovered", started);
        }
        case => panic!("unknown case {case}"),
    }
}

#[test]
#[ignore = "entry point for the subprocess that hangs a real page"]
fn g51_stuck_page_child() {
    let directory = PathBuf::from(std::env::var_os(DATA).unwrap());
    let case = std::env::var(CASE).unwrap();
    let mut context = tauri::generate_context!();
    context.config_mut().identifier = format!("lilikan.g51.p{}", std::process::id());
    context.config_mut().build.dev_url = None;
    for window in &mut context.config_mut().app.windows {
        window.data_directory = Some(directory.join("main-webview"));
    }
    context.set_assets(Box::new(Page));
    let (reported, pages) = mpsc::channel();
    let (answered, alive) = mpsc::channel();
    // Tauri chỉ chạy `setup` khi vòng lặp bắt đầu, nên luồng kiểm phải đợi cửa sổ chính.
    let (created, main_created) = mpsc::channel();
    let app = crate::desktop_builder(tauri::Builder::default().any_thread())
        .unwrap()
        .setup(move |app| {
            let reported = Mutex::new(reported);
            app.listen(PAGE, move |event| {
                let report = serde_json::from_str(event.payload()).unwrap();
                let _ = reported.lock().unwrap().send(report);
            });
            let answered = Mutex::new(answered);
            app.listen(ALIVE, move |_| {
                let _ = answered.lock().unwrap().send(());
            });
            crate::setup_desktop(
                app,
                directory.join("data"),
                crate::state::HomeFolders::default(),
                Box::new(|| None),
                Box::new(|| None),
                Box::new(|| None),
                Instant::now(),
            )?;
            create_main_window(app.handle())?;
            created.send(())?;
            Ok(())
        })
        .build(context)
        .unwrap();
    let desk = Desk {
        app: app.handle().clone(),
        pages,
        alive,
    };
    thread::spawn(move || {
        let checked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            main_created.recv_timeout(LIMIT).unwrap();
            check(&case, &desk);
        }));
        std::process::exit(i32::from(checked.is_err()));
    });
    app.run(window_recovery::run_event);
}
