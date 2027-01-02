//! Nghiệm thu P-G51: trang chạy vòng lặp vô hạn thật trên WebView2, không dùng sự kiện giả.
//!
//! Mỗi ca chạy trong tiến trình riêng: vòng lặp Tauri và bộ ghi chẩn đoán chỉ mở được một lần mỗi tiến trình.

use std::{
    borrow::Cow,
    io::{self, Write},
    path::PathBuf,
    process::Command,
    sync::{Mutex, PoisonError, mpsc},
    thread,
    time::{Duration, Instant},
};

use tauri::{
    Assets, Listener, Manager, Wry,
    utils::assets::{AssetKey, AssetsIter, CspHash},
};

use rusqlite::Connection;

use super::{failed, perform, reload_page, unresponsive_visible};
use crate::{
    window_recovery::{
        self, MAIN_WINDOW, WindowRecovery, activate_existing, create_main_window,
        perform_webview_action,
    },
    window_state::{self, WindowMemory},
};
use lilikan_webview2::Failure;

const CHILD: &str = "window_recovery::windows::stuck_page_tests::g51_stuck_page_child";
const DATA: &str = "LILIKAN_G51_DATA";
const CASE: &str = "LILIKAN_G51_CASE";
const PAGE: &str = "g51-test://page";
const DOC: &str = "g51-test://doc";
const ALIVE: &str = "g51-test://alive";
/// Máy CI Windows có lúc dựng một WebView mất hàng chục giây.
const LIMIT: Duration = Duration::from_secs(120);
/// Chờ `Reload()` cứu trang. Đường dựng lại cửa sổ chỉ mất vài giây trên cùng máy.
const RELOAD_LIMIT: Duration = Duration::from_secs(30);
/// Trang rảnh trả lời trong vài mili giây, nên im chừng này là đang kẹt thật.
const SILENCE: Duration = Duration::from_secs(2);
const ASK: &str = "window.sayAlive()";
const ROUTE: &str = "#/story/g51";
/// Nút của cửa sổ Sự cố đi qua đường điều hướng nội bộ.
const ACTION: &str = "http://tauri.localhost/__lilikan_incident_action__/";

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
    /// Thế hệ cửa sổ: còn 0 là cửa sổ ban đầu chỉ được tải lại.
    generation: u32,
}

struct Desk {
    app: tauri::AppHandle,
    pages: mpsc::Receiver<Report>,
    alive: mpsc::Receiver<()>,
    docs: mpsc::Receiver<serde_json::Value>,
    directory: PathBuf,
}

impl Desk {
    fn main_window(&self) -> tauri::WebviewWindow {
        self.app.get_webview_window(MAIN_WINDOW).unwrap()
    }

    fn eval(&self, script: &str) {
        self.main_window().eval(script).unwrap();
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
        self.check_answers();
        self.eval("for (;;) {}");
        self.eval(ASK);
        assert!(
            self.alive.recv_timeout(SILENCE).is_err(),
            "the page must be stuck"
        );
    }

    fn check_answers(&self) {
        self.eval(ASK);
        self.alive.recv_timeout(LIMIT).unwrap();
    }

    /// Bấm một nút ở cửa sổ Sự cố đang hiện.
    fn choose(&self, label: &str, choice: &str) {
        let mut found = None;
        wait_for("the incident window is shown", || {
            found = self
                .app
                .webview_windows()
                .into_iter()
                .find(|(name, window)| {
                    name.starts_with(label) && window.is_visible().unwrap_or(false)
                });
            found.is_some()
        });
        let (_, window) = found.unwrap();
        let address = format!("{ACTION}{choice}");
        window.navigate(address.parse().unwrap()).unwrap();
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

/// Mỗi trang kẹt chiếm trọn một nhân. Năm trang cùng lúc làm máy CI 4 nhân nghẽn, số đo và hạn chờ sai hết.
static ONE_STUCK_PAGE: Mutex<()> = Mutex::new(());

fn run_case(case: &str) {
    let _turn = ONE_STUCK_PAGE
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    let directory = tempfile::tempdir().unwrap();
    let status = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", CHILD, "--ignored", "--nocapture"])
        .env(DATA, directory.path())
        .env(CASE, case)
        .status()
        .unwrap();
    assert!(status.success(), "{case}");
}

// Ca 1: số đo quyết định cách cứu. Chỉ ghi số đo, vì WebView2 của máy chạy đổi theo bản Windows.
#[test]
fn g51_1_measures_whether_reload_rescues_a_stuck_page() {
    run_case("reload");
}

// Ca 2: câu hỏi thật, hạn thật của P-G42, tới cửa sổ mới ở đúng trang và đúng chỗ.
#[test]
fn g51_2_a_stuck_page_comes_back_by_itself() {
    run_case("automatic");
}

// Ca 3: hộp thật của P-B17 khi trang treo thật.
#[test]
fn g51_3_the_dialog_button_rescues_a_stuck_page() {
    run_case("button");
}

// Ca 3, bất biến 1: trang chỉ bận lâu rồi hồi lại lúc hộp còn mở thì không bị hủy, chữ vừa gõ kịp lưu.
#[test]
fn g51_3_the_dialog_button_reloads_a_page_that_has_recovered() {
    run_case("recovered");
}

// Ca 4: treo lại ngay sau mỗi lần dựng.
#[test]
fn g51_4_a_page_that_keeps_hanging_ends_at_the_incident_window() {
    run_case("repeated");
}

// Ca 5: lượt lưu còn đang ghi khi trang treo và cửa sổ bị thay.
#[test]
fn g51_5_a_save_in_progress_survives_the_replacement() {
    run_case("saving");
}

fn check(case: &str, desk: &Desk) {
    desk.open_route();
    match case {
        "reload" => check_reload(desk),
        "automatic" => check_automatic(desk),
        "button" => check_button(desk),
        "recovered" => check_recovered(desk),
        "repeated" => check_repeated(desk),
        "saving" => check_saving(desk),
        case => panic!("unknown case {case}"),
    }
}

fn check_reload(desk: &Desk) {
    desk.hang();
    let started = Instant::now();
    desk.on_main(|app| reload_page(&app.get_webview_window(MAIN_WINDOW).unwrap()).unwrap());
    let page = desk.pages.recv_timeout(RELOAD_LIMIT);
    let outcome = if page.is_ok() { "recovered" } else { "stuck" };
    desk.measure("reload", outcome, started);
    let recovery = desk.app.state::<WindowRecovery>();
    let reported = recovery.lifecycle.lock().unwrap().hang.is_open();
    desk.measure("unresponsive-event", &reported.to_string(), started);
}

fn check_automatic(desk: &Desk) {
    let window = desk.main_window();
    window
        .set_position(tauri::PhysicalPosition::new(30, 20))
        .unwrap();
    window.set_size(tauri::PhysicalSize::new(900, 620)).unwrap();
    let before = bounds(&window);
    desk.hang();
    let started = Instant::now();
    desk.on_main(|app| failed(app, Failure::Unresponsive));
    let page = desk.next_page();
    desk.measure("automatic", "recovered", started);
    assert_eq!((page.hash.as_str(), page.reloaded), (ROUTE, 1));
    let recovery = desk.app.state::<WindowRecovery>();
    let limit = recovery.hang_limit + recovery.activation_timeout;
    assert!(started.elapsed() >= limit, "a busy page must get its time");
    desk.check_answers();
    wait_for("the new window is where the old one was", || {
        let window = desk.main_window();
        window.is_visible().unwrap() && bounds(&window) == before
    });
}

fn bounds(window: &tauri::WebviewWindow) -> String {
    format!(
        "{:?} {:?}",
        window.outer_position().unwrap(),
        window.outer_size().unwrap()
    )
}

fn open_dialog(desk: &Desk) {
    activate_existing(&desk.app);
    wait_for("the dialog opens", || {
        let (sender, visible) = mpsc::channel();
        desk.on_main(move |app| {
            let _ = sender.send(unresponsive_visible(app));
        });
        visible.recv_timeout(LIMIT).unwrap()
    });
}

fn check_button(desk: &Desk) {
    desk.hang();
    open_dialog(desk);
    let started = Instant::now();
    desk.choose("incident-unresponsive-", "reload");
    let page = desk.next_page();
    desk.measure("button", "recovered", started);
    assert_eq!((page.hash.as_str(), page.reloaded), (ROUTE, 0));
    desk.check_answers();
}

fn check_recovered(desk: &Desk) {
    desk.check_answers();
    // Bận quá hạn 3 giây của hộp, rồi trả lời muộn.
    desk.eval("for (const end = Date.now() + 8000; Date.now() < end; ) {}");
    open_dialog(desk);
    desk.check_answers();
    wait_for("the late answer reaches the adapter", || {
        let recovery = desk.app.state::<WindowRecovery>();
        let state = recovery.lifecycle.lock().unwrap();
        state.activation.page_recovered()
    });
    desk.eval("window.keepTyping()");
    desk.choose("incident-unresponsive-", "reload");
    let page = desk.next_page();
    assert_eq!((page.hash.as_str(), page.reloaded), (ROUTE, 0));
    assert_eq!(page.generation, 0, "the window must not be replaced");
    let flushed = desk.docs.recv_timeout(LIMIT).unwrap();
    assert_eq!(flushed, "pagehide");
}

fn check_repeated(desk: &Desk) {
    for attempt in [1, 2] {
        desk.hang();
        let started = Instant::now();
        desk.on_main(rescue);
        let page = desk.next_page();
        desk.measure("repeated", "recovered", started);
        assert_eq!((page.hash.as_str(), page.reloaded), (ROUTE, attempt));
        assert_eq!(page.generation, attempt);
        if attempt == 1 {
            // Lượt sau treo khi cửa sổ đang thu nhỏ: cửa sổ thay không được bật lên.
            desk.main_window().minimize().unwrap();
        }
    }
    wait_for("the replacement stays minimized", || {
        desk.main_window().is_minimized().unwrap()
    });
    desk.hang();
    desk.on_main(rescue);
    let started = Instant::now();
    desk.choose("incident-crash-", "retry");
    let page = desk.next_page();
    desk.measure("incident-button", "recovered", started);
    // Trang đầu là Thư viện, không phải địa chỉ vừa gây treo.
    assert_eq!((page.hash.as_str(), page.reloaded), ("", 3));
    desk.check_answers();
}

fn check_saving(desk: &Desk) {
    let vault = desk.directory.join("vault");
    std::fs::create_dir(&vault).unwrap();
    desk.eval(&format!(
        "window.prepareDoc({})",
        serde_json::to_string(&vault).unwrap()
    ));
    let doc = desk.docs.recv_timeout(LIMIT).unwrap();
    // Giữ khóa ghi của kho: lượt lưu đã vào lõi nhưng chưa ghi được.
    let workspaces = std::fs::read_dir(desk.directory.join("data/vaults")).unwrap();
    let workspace = workspaces
        .map(|entry| entry.unwrap().path().join("workspace.sqlite3"))
        .find(|path| path.is_file())
        .unwrap();
    let lock = Connection::open(workspace).unwrap();
    lock.busy_timeout(LIMIT).unwrap();
    lock.execute_batch("BEGIN IMMEDIATE").unwrap();
    desk.eval("window.saveThenHang('Chữ đang ghi dở')");
    wait_for("the save is waiting inside the core", || {
        let (sender, free) = mpsc::channel();
        desk.on_main(move |_| {
            let _ = sender.send(());
        });
        free.recv_timeout(Duration::from_millis(300)).is_err()
    });
    desk.on_main(rescue);
    lock.execute_batch("ROLLBACK").unwrap();
    assert_eq!(desk.next_page().reloaded, 1);
    desk.eval(&format!("window.readDoc({doc})"));
    let saved = desk.docs.recv_timeout(LIMIT).unwrap();
    assert_eq!(saved, "Chữ đang ghi dở");
}

// Như `hang.rs` khi đã hỏi đủ hai lượt, để các ca lặp không phải chờ đủ hạn mỗi lần.
fn rescue(app: &tauri::AppHandle) {
    let recovery = app.state::<WindowRecovery>();
    let action = recovery
        .lifecycle
        .lock()
        .unwrap()
        .page_hung(recovery.automatic_reloads)
        .unwrap();
    perform_webview_action(app, action, perform);
}

fn wait_for(message: &str, mut ready: impl FnMut() -> bool) {
    let started = Instant::now();
    while !ready() {
        assert!(started.elapsed() < LIMIT, "{message}");
        thread::sleep(Duration::from_millis(20));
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
    let (sent, docs) = mpsc::channel();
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
            let sent = Mutex::new(sent);
            app.listen(DOC, move |event| {
                let doc = serde_json::from_str(event.payload()).unwrap();
                let _ = sent.lock().unwrap().send(doc);
            });
            crate::setup_desktop(
                app,
                directory.join("data"),
                crate::state::HomeFolders::default(),
                crate::Pickers {
                    folder: Box::new(|| None),
                    zip: Box::new(|| None),
                    image: Box::new(|| None),
                    save: Box::new(|_| None),
                    manuscripts: Box::new(|| None),
                },
                Instant::now(),
            )?;
            app.manage(WindowMemory::load(&directory)?);
            create_main_window(app.handle())?;
            let window = app.get_webview_window(MAIN_WINDOW).unwrap();
            window_state::restore(&window);
            window.show()?;
            created.send(())?;
            Ok(())
        })
        .build(context)
        .unwrap();
    let desk = Desk {
        app: app.handle().clone(),
        pages,
        alive,
        docs,
        directory: PathBuf::from(std::env::var_os(DATA).unwrap()),
    };
    thread::spawn(move || {
        let checked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            main_created.recv_timeout(LIMIT).unwrap();
            check(&case, &desk);
        }));
        std::process::exit(i32::from(checked.is_err()));
    });
    app.run(|app, event| {
        window_state::run_event(app, &event);
        window_recovery::run_event(app, event);
    });
}
