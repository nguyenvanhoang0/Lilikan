//! Cửa sổ chính nhớ cỡ, chỗ đứng và trạng thái phóng to của lần trước (P-F23).
//!
//! Nhớ theo máy ở `window-state.json` trong vùng dữ liệu cục bộ, vì phải có trước khi mở kho.
//! Đọc, ghi hỏng chỉ làm mất chỗ nhớ: không báo lỗi và không chặn mở hay đóng cửa sổ.

mod placement;
#[cfg(test)]
mod tests;

use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::{Mutex, mpsc},
    thread,
    time::Duration,
};

use lilikan_core::common::{
    clock::{Clock, SystemClock},
    error::AppError,
};
use tauri::{
    AppHandle, LogicalSize, Manager, Monitor, PhysicalPosition, PhysicalSize, RunEvent, Runtime,
    WebviewWindow, WindowEvent,
};

use crate::{default_parameter, window_recovery::MAIN_WINDOW};
use placement::{
    Limits, Observation, Placement, Remembered, Screen, minimum, observe, observe_in_motion, place,
};

const FILE_NAME: &str = "window-state.json";
/// Ngừng đổi cỡ, dời chỗ bao lâu thì ghi (P-F23, mục Hợp đồng).
const SETTLE_DELAY: Duration = Duration::from_millis(500);

/// Gộp một tràng đổi cỡ thành một lượt ghi: mỗi lúc chỉ có một luồng chờ.
#[derive(Default)]
struct Settling {
    due: Duration,
    waiting: bool,
}

impl Settling {
    /// Ghi nhận một lần đổi; trả `true` khi bên gọi phải mở luồng chờ mới.
    fn changed(&mut self, now: Duration) -> bool {
        self.due = now + SETTLE_DELAY;
        !std::mem::replace(&mut self.waiting, true)
    }

    /// Còn phải chờ bao lâu; `None` là đã yên và luồng chờ kết thúc.
    fn remaining(&mut self, now: Duration) -> Option<Duration> {
        let left = self
            .due
            .checked_sub(now)
            .filter(|left| *left > Duration::ZERO);
        self.waiting = left.is_some();
        left
    }
}

/// Điều đang nhớ về cửa sổ chính. Mọi lượt đọc cửa sổ chạy ở luồng giao diện.
pub(crate) struct WindowMemory {
    path: PathBuf,
    limits: Limits,
    clock: SystemClock,
    remembered: Mutex<Option<Remembered>>,
    /// Mức nhỏ nhất đang áp, để chỉ đặt lại khi sang màn hình có mức khác.
    minimum: Mutex<Option<(f64, f64)>>,
    settling: Mutex<Settling>,
    /// Nội dung đã ghi lần cuối; khóa này cũng xếp thứ tự các lượt ghi.
    written: Mutex<Option<Remembered>>,
}

impl WindowMemory {
    /// Đọc điều đã nhớ trong `directory`. Chỉ lỗi `internal.bug` khi tham số mặc định sai.
    pub(crate) fn load(directory: &Path) -> Result<Self, AppError> {
        let path = directory.join(FILE_NAME);
        let remembered = read(&path);
        Ok(Self {
            path,
            limits: limits()?,
            clock: SystemClock::default(),
            remembered: Mutex::new(remembered.clone()),
            minimum: Mutex::default(),
            settling: Mutex::default(),
            written: Mutex::new(remembered),
        })
    }

    fn current(&self) -> Option<Remembered> {
        self.remembered
            .lock()
            .ok()
            .and_then(|remembered| remembered.clone())
    }

    /// Ghi điều đang nhớ nếu khác lần ghi trước.
    fn save(&self) -> io::Result<()> {
        let Ok(mut written) = self.written.lock() else {
            return Ok(());
        };
        // Đọc sau khi giữ khóa ghi: lượt ghi chậm không đè bản cũ lên bản mới hơn.
        let current = self.current();
        if let Some(current) = &current
            && written.as_ref() != Some(current)
        {
            write(&self.path, current)?;
            written.clone_from(&Some(current.clone()));
        }
        Ok(())
    }
}

fn limits() -> Result<Limits, AppError> {
    let pixels = |key| {
        i32::try_from(default_parameter("cua_so", key)?)
            .ok()
            .filter(|value| *value > 0)
            .map(f64::from)
            .ok_or_else(|| {
                AppError::new("internal.bug").with_detail(format!("Invalid size [cua_so] {key}"))
            })
    };
    Ok(Limits {
        first_width: pixels("mo_lan_dau_rong")?,
        first_height: pixels("mo_lan_dau_cao")?,
        min_width: pixels("nho_nhat_rong")?,
        min_height: pixels("nho_nhat_cao")?,
    })
}

fn read(path: &Path) -> Option<Remembered> {
    serde_json::from_slice(&fs::read(path).ok()?)
        .ok()
        .filter(Remembered::is_usable)
}

/// Ghi tệp tạm rồi đổi tên, để lần mở sau không gặp tệp ghi dở.
fn write(path: &Path, remembered: &Remembered) -> io::Result<()> {
    let staging = path.with_extension("json.tmp");
    fs::write(&staging, serde_json::to_vec(remembered)?)?;
    fs::rename(&staging, path)
}

/// Đặt cỡ, chỗ đứng, mức nhỏ nhất và trạng thái phóng to cho cửa sổ còn ẩn. Gọi trước `show()`, ở
/// luồng giao diện. Không có [`WindowMemory`] thì không đổi gì.
pub(crate) fn restore<R: Runtime>(window: &WebviewWindow<R>) {
    let Some(memory) = window.try_state::<WindowMemory>() else {
        return;
    };
    let Some(placement) = place(memory.current().as_ref(), &screens(window), &memory.limits) else {
        return;
    };
    let least = minimum(&placement.screen, &memory.limits);
    apply(window, &placement, least);
    if let Ok(mut minimum) = memory.minimum.lock() {
        *minimum = Some(least);
    }
    if let Ok(mut remembered) = memory.remembered.lock() {
        *remembered = Some(placement.normal);
    }
}

fn apply<R: Runtime>(window: &WebviewWindow<R>, placement: &Placement, least: (f64, f64)) {
    // Đặt mức nhỏ nhất trước: Tauri đặt lại cỡ và bỏ phóng to mỗi lần đổi mức này.
    let _ = window.set_min_size(Some(LogicalSize::new(least.0, least.1)));
    let (x, y) = placement.position();
    let (width, height) = placement.size();
    // Lượt đầu đưa cửa sổ sang đúng màn hình; lượt hai đặt lại theo viền và tỉ lệ của màn hình đó.
    for _ in 0..2 {
        let (frame_x, frame_y) = frame_offset(window).unwrap_or_default();
        let _ = window.set_position(PhysicalPosition::new(x + frame_x, y + frame_y));
        let _ = window.set_size(PhysicalSize::new(width, height));
    }
    if placement.normal.maximized {
        let _ = window.maximize();
    }
}

/// Từ góc vùng vẽ tới góc cửa sổ: Windows tính cả viền bóng trong suốt vào chỗ đứng cửa sổ.
fn frame_offset<R: Runtime>(window: &WebviewWindow<R>) -> Option<(f64, f64)> {
    let outer = window.outer_position().ok()?;
    let inner = window.inner_position().ok()?;
    Some((
        f64::from(outer.x) - f64::from(inner.x),
        f64::from(outer.y) - f64::from(inner.y),
    ))
}

fn screens<R: Runtime>(window: &WebviewWindow<R>) -> Vec<Screen> {
    let primary = window.primary_monitor().ok().flatten();
    let primary = primary.as_ref().map(Monitor::position);
    window
        .available_monitors()
        .unwrap_or_default()
        .iter()
        .map(|monitor| screen(monitor, primary == Some(monitor.position())))
        .collect()
}

fn screen(monitor: &Monitor, primary: bool) -> Screen {
    let area = monitor.work_area();
    Screen {
        name: monitor.name().cloned(),
        scale: monitor.scale_factor(),
        primary,
        x: area.position.x.into(),
        y: area.position.y.into(),
        width: area.size.width.into(),
        height: area.size.height.into(),
    }
}

/// Nhớ trạng thái hiện tại của cửa sổ chính trong bộ nhớ, chưa ghi tệp. Chỉ gọi ở luồng giao diện.
pub(crate) fn remember<R: Runtime>(app: &AppHandle<R>) {
    let (Some(memory), Some(window)) = (
        app.try_state::<WindowMemory>(),
        app.get_webview_window(MAIN_WINDOW),
    ) else {
        return;
    };
    let Some(seen) = observation(&window) else {
        return;
    };
    if let Ok(mut remembered) = memory.remembered.lock() {
        *remembered = observe(remembered.as_ref(), &seen);
    }
    let least = minimum(&seen.screen, &memory.limits);
    if seen.is_normal()
        && memory
            .minimum
            .lock()
            .is_ok_and(|mut minimum| minimum.replace(least) != Some(least))
    {
        let _ = window.set_min_size(Some(LogicalSize::new(least.0, least.1)));
    }
}

/// Như [`remember`], nhưng gọi giữa lúc cửa sổ đang đổi nên không đụng tới cửa sổ.
fn remember_in_motion<R: Runtime>(app: &AppHandle<R>) {
    if let (Some(memory), Some(window)) = (
        app.try_state::<WindowMemory>(),
        app.get_webview_window(MAIN_WINDOW),
    ) && let Some(seen) = observation(&window)
        && let Ok(mut remembered) = memory.remembered.lock()
    {
        *remembered = observe_in_motion(remembered.as_ref(), &seen);
    }
}

fn observation<R: Runtime>(window: &WebviewWindow<R>) -> Option<Observation> {
    let position = window.inner_position().ok()?;
    let size = window.inner_size().ok()?;
    Some(Observation {
        visible: window.is_visible().ok()?,
        minimized: window.is_minimized().ok()?,
        maximized: window.is_maximized().ok()?,
        fullscreen: window.is_fullscreen().ok()?,
        x: position.x.into(),
        y: position.y.into(),
        width: size.width.into(),
        height: size.height.into(),
        screen: screen(&window.current_monitor().ok()??, false),
    })
}

/// Theo dõi cửa sổ chính: ghi khi ngừng đổi và khi nhận yêu cầu đóng. Không giữ sự kiện nào lại.
pub(crate) fn run_event<R: Runtime>(app: &AppHandle<R>, event: &RunEvent) {
    let RunEvent::WindowEvent { label, event, .. } = event else {
        return;
    };
    if label != MAIN_WINDOW {
        return;
    }
    match event {
        WindowEvent::Resized(_) | WindowEvent::Moved(_) => {
            remember_in_motion(app);
            save_when_settled(app);
        }
        WindowEvent::ScaleFactorChanged { .. } => save_when_settled(app),
        // Đường thoát sự cố không qua `RunEvent::Exit`, nên chốt ngay ở đây.
        WindowEvent::CloseRequested { .. } => {
            remember(app);
            if let Some(memory) = app.try_state::<WindowMemory>() {
                let _ = memory.save();
            }
        }
        _ => {}
    }
}

fn save_when_settled<R: Runtime>(app: &AppHandle<R>) {
    let Some(memory) = app.try_state::<WindowMemory>() else {
        return;
    };
    let now = memory.clock.monotonic_elapsed();
    if !memory
        .settling
        .lock()
        .is_ok_and(|mut settling| settling.changed(now))
    {
        return;
    }
    let app = app.clone();
    thread::spawn(move || {
        let memory = app.state::<WindowMemory>();
        while let Some(left) = memory
            .settling
            .lock()
            .ok()
            .and_then(|mut settling| settling.remaining(memory.clock.monotonic_elapsed()))
        {
            thread::sleep(left);
        }
        let (done, seen) = mpsc::channel();
        let handle = app.clone();
        let _ = app.run_on_main_thread(move || {
            remember(&handle);
            let _ = done.send(());
        });
        if seen.recv().is_ok() {
            let _ = memory.save();
        }
    });
}
