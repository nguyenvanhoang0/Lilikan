//! Môi trường WebView2 chung cho cửa sổ chính, cửa sổ Sự cố và cửa sổ dựng lại (P-G42).

use std::{
    path::{Path, PathBuf},
    sync::mpsc,
    thread,
    time::{Duration, SystemTime},
};

use lilikan_webview2::Environment;
#[cfg(test)]
use lilikan_webview2::ICoreWebView2Environment;
use tauri::{AppHandle, Manager, Runtime, WebviewWindowBuilder};

use crate::{
    default_parameter,
    state::AppState,
    window_recovery::{crash_dumps, incident_window},
};

const SECONDS_PER_DAY: u64 = 24 * 60 * 60;

/// Gắn môi trường không gửi bản chụp lúc sập ra khỏi máy, cùng đúng thư mục dữ liệu `directory`. Không dựng
/// được thì để `wry` tự dựng như trước, để app vẫn mở, và ghi lại một dòng. Trả kèm nơi WebView2 để bản chụp.
pub(in crate::window_recovery) fn attach<'a, R: Runtime, M: Manager<R>>(
    app: &AppHandle<R>,
    builder: WebviewWindowBuilder<'a, R, M>,
    directory: PathBuf,
) -> (WebviewWindowBuilder<'a, R, M>, Option<PathBuf>) {
    let builder = builder.data_directory(directory.clone());
    let environment = create(app, directory);
    if !environment
        .as_ref()
        .is_some_and(Environment::crash_reports_stay_local)
    {
        app.state::<AppState>()
            .report_crash_report_option_rejected();
    }
    match environment {
        Some(environment) => {
            let reports = environment.crash_report_directory().map(Path::to_owned);
            #[cfg(test)]
            let stays_local = environment.crash_reports_stay_local();
            let environment = environment.into_inner();
            #[cfg(test)]
            tests::record(app, &environment, stays_local);
            (builder.with_environment(environment), reports)
        }
        None => (builder, None),
    }
}

// Môi trường chỉ dùng được trên luồng đã dựng nó, nên dựng trên luồng UI dù gọi từ luồng ngoài.
fn create<R: Runtime>(app: &AppHandle<R>, directory: PathBuf) -> Option<Environment> {
    let (sender, receiver) = mpsc::channel();
    app.run_on_main_thread(move || {
        let _ = sender.send(Environment::create(&directory).ok());
    })
    .ok()?;
    receiver.recv().ok().flatten()
}

/// Thư mục dữ liệu WebView2 của cửa sổ chính: theo cấu hình, hoặc nơi Tauri vẫn dùng khi cấu hình để trống.
pub(super) fn main_directory<R: Runtime>(
    app: &AppHandle<R>,
    configured: Option<&PathBuf>,
) -> tauri::Result<PathBuf> {
    match configured.filter(|directory| directory.is_absolute()) {
        Some(directory) => Ok(directory.clone()),
        None => app.path().app_local_data_dir(),
    }
}

/// Lúc mở app, xóa bản chụp quá hạn của cả hai hồ sơ WebView2. Chạy ngoài luồng UI để không làm chậm lúc mở.
pub(super) fn clean_crash_dumps<R: Runtime>(
    app: &AppHandle<R>,
    data_directory: &Path,
    reports: Option<PathBuf>,
) {
    let (Some(reports), Ok(days)) = (reports, default_parameter("chan_doan", "giu_chan_doan"))
    else {
        return;
    };
    let Ok(days) = u64::try_from(days) else {
        return;
    };
    let retention = Duration::from_secs(days.saturating_mul(SECONDS_PER_DAY));
    let incident = reports
        .strip_prefix(data_directory)
        .ok()
        .map(|inside| incident_window::data_directory(app).join(inside));
    thread::spawn(move || {
        let now = SystemTime::now();
        for directory in std::iter::once(reports).chain(incident) {
            crash_dumps::remove_expired(&directory, now, retention);
        }
    });
}

#[cfg(test)]
pub(crate) mod tests {
    use std::{process::Command, sync::Mutex, time::Instant};

    use lilikan_webview2::identity;
    use tauri::webview::Color;

    use super::*;
    use crate::window_recovery::{
        self, MAIN_WINDOW, ReplacementControl, create_main_window, simulate_browser_failure,
        windows::show_unresponsive,
    };

    const CHILD: &str = "window_recovery::windows::environment::tests::g42_window_paths_child";
    const DATA: &str = "LILIKAN_G42_DATA";
    /// Máy CI Windows có lúc dựng một WebView mất hàng chục giây.
    const LIMIT: Duration = Duration::from_secs(120);

    /// Môi trường đã giao cho bộ dựng cửa sổ, theo thứ tự, kèm việc tùy chọn đã được nhận hay chưa.
    #[derive(Default)]
    struct Attached(Mutex<Vec<(usize, bool)>>);

    pub(super) fn record<R: Runtime>(
        app: &AppHandle<R>,
        environment: &ICoreWebView2Environment,
        stays_local: bool,
    ) {
        if let Some(attached) = app.try_state::<Attached>() {
            let entry = (identity(environment), stays_local);
            attached.0.lock().unwrap().push(entry);
        }
    }

    // Cửa sổ đang mở phải dùng đúng môi trường vừa giao, không phải môi trường `wry` tự dựng.
    fn check_window<R: Runtime>(app: &AppHandle<R>, label: &str, count: usize) {
        let (sender, receiver) = mpsc::channel();
        app.get_webview_window(label)
            .unwrap()
            .with_webview(move |view| {
                let _ = sender.send(identity(&view.environment()));
            })
            .unwrap();
        let used = receiver.recv_timeout(LIMIT).unwrap();
        let attached = app.state::<Attached>().0.lock().unwrap().clone();
        assert_eq!(attached.len(), count, "{label}");
        assert_eq!(attached.last(), Some(&(used, true)), "{label}");
    }

    fn check_every_path<R: Runtime>(app: &AppHandle<R>, installed: &mpsc::Receiver<()>) {
        check_window(app, MAIN_WINDOW, 1);
        let incident = "incident-crash-g42";
        let window = incident_window::build(
            app,
            incident,
            "incident=crash&count=2",
            "Lilikan",
            Color(0, 0, 0, 255),
            |_, _, _| {},
        )
        .unwrap();
        check_window(app, incident, 2);
        window.destroy().unwrap();
        let handle = app.clone();
        app.run_on_main_thread(move || simulate_browser_failure(&handle))
            .unwrap();
        installed.recv_timeout(LIMIT).unwrap();
        check_window(app, MAIN_WINDOW, 3);
    }

    // «Thoát Lilikan» ở màn báo của cửa sổ «không phản hồi» phải đóng cửa sổ chính, không phải «Đợi thêm».
    fn check_quit_from_unresponsive<R: Runtime>(app: &AppHandle<R>) {
        let (closing, close_requested) = mpsc::channel();
        app.get_webview_window(MAIN_WINDOW)
            .unwrap()
            .on_window_event(move |event| {
                if matches!(event, tauri::WindowEvent::CloseRequested { .. }) {
                    let _ = closing.send(());
                }
            });
        let (shown, visible) = mpsc::channel();
        let (sender, choices) = mpsc::channel();
        show_unresponsive(
            app,
            1,
            move |show| {
                show();
                let _ = shown.send(());
            },
            move |reload| {
                let _ = sender.send(reload);
            },
        );
        visible.recv_timeout(LIMIT).unwrap();
        let window = app.get_webview_window("incident-unresponsive-1").unwrap();
        // Địa chỉ viết thẳng: trang có thể chưa nạp xong nên chưa có địa chỉ để ghép.
        let quit = "http://tauri.localhost/__lilikan_incident_action__/quit";
        window.navigate(quit.parse().unwrap()).unwrap();
        assert!(!choices.recv_timeout(LIMIT).unwrap());
        close_requested.recv_timeout(LIMIT).unwrap();
    }

    // Nghiệm thu P-G42 ca P1: cửa sổ chính, cửa sổ Sự cố và cửa sổ dựng lại đều dùng môi trường chung.
    #[test]
    fn g42_every_window_path_uses_the_shared_environment() {
        let directory = tempfile::tempdir().unwrap();
        let status = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", CHILD, "--ignored", "--nocapture"])
            .env(DATA, directory.path())
            .status()
            .unwrap();
        assert!(status.success());
    }

    #[test]
    #[ignore = "entry point for the subprocess that opens real windows"]
    fn g42_window_paths_child() {
        let directory = PathBuf::from(std::env::var_os(DATA).unwrap());
        let mut context = tauri::generate_context!();
        context.config_mut().identifier = format!("lilikan.g42.p{}", std::process::id());
        context.config_mut().build.dev_url = None;
        for window in &mut context.config_mut().app.windows {
            window.data_directory = Some(directory.join("main-webview"));
        }
        let (sender, installed) = mpsc::channel();
        let sender = Mutex::new(sender);
        // Tauri chỉ chạy `setup` khi vòng lặp bắt đầu, nên luồng kiểm phải đợi cửa sổ chính.
        let (created, main_created) = mpsc::channel();
        let app = crate::desktop_builder(tauri::Builder::default().any_thread())
            .unwrap()
            .setup(move |app| {
                app.manage(Attached::default());
                app.manage(ReplacementControl {
                    build: Box::new(|| true),
                    installed: Box::new(move || {
                        let _ = sender.lock().unwrap().send(());
                    }),
                    incident: Box::new(|| {}),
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
                create_main_window(app.handle())?;
                created.send(())?;
                Ok(())
            })
            .build(context)
            .unwrap();
        let handle = app.handle().clone();
        thread::spawn(move || {
            let checked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                main_created.recv_timeout(LIMIT).unwrap();
                check_every_path(&handle, &installed);
                // Đứng cuối: cửa sổ chính đóng thì tiến trình tự thoát với mã 0.
                check_quit_from_unresponsive(&handle);
            }));
            std::process::exit(i32::from(checked.is_err()));
        });
        app.run(window_recovery::run_event);
    }
}
