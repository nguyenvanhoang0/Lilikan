//! Phép tính thuần cho cỡ và chỗ đứng của cửa sổ chính (P-F23). Không gọi Tauri nên thử được ở mọi hệ.

use serde::{Deserialize, Serialize};

/// Cao dải khung và rộng một nút khung theo A19, px lô-gic. Ba nút ở mép phải không dùng để kéo.
const TITLE_BAR_HEIGHT: f64 = 36.0;
const TITLE_BUTTON_WIDTH: f64 = 46.0;
const TITLE_BUTTONS: f64 = 3.0;

/// Cỡ lần đầu và cỡ nhỏ nhất, px lô-gic, lấy từ nhóm `[cua_so]` của tham số mặc định.
pub(super) struct Limits {
    pub(super) first_width: f64,
    pub(super) first_height: f64,
    pub(super) min_width: f64,
    pub(super) min_height: f64,
}

/// Một màn hình đang có. Tọa độ và cỡ là vùng làm việc (không tính thanh tác vụ), px vật lý.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Screen {
    pub(super) name: Option<String>,
    pub(super) scale: f64,
    pub(super) primary: bool,
    pub(super) x: f64,
    pub(super) y: f64,
    pub(super) width: f64,
    pub(super) height: f64,
}

impl Screen {
    fn logical_width(&self) -> f64 {
        self.width / self.scale
    }

    fn logical_height(&self) -> f64 {
        self.height / self.scale
    }
}

/// Nội dung `window-state.json`: cỡ thường gần nhất và chỗ đứng, px lô-gic, tính từ góc trên trái
/// vùng làm việc của màn hình `monitor`. Chỗ đứng là góc vùng vẽ, không tính viền bóng của Windows.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct Remembered {
    pub(super) x: f64,
    pub(super) y: f64,
    pub(super) width: f64,
    pub(super) height: f64,
    pub(super) scale: f64,
    pub(super) monitor: Option<String>,
    pub(super) maximized: bool,
}

impl Remembered {
    /// Tệp đọc được nhưng mang số vô nghĩa thì coi như hỏng.
    pub(super) fn is_usable(&self) -> bool {
        [self.x, self.y, self.width, self.height, self.scale]
            .iter()
            .all(|value| value.is_finite())
            && self.width > 0.0
            && self.height > 0.0
            && self.scale > 0.0
    }
}

/// Chỗ đứng đã hợp lệ với các màn hình đang có.
#[derive(Debug)]
pub(super) struct Placement {
    pub(super) normal: Remembered,
    pub(super) screen: Screen,
}

impl Placement {
    /// Góc trên trái vùng vẽ, px vật lý.
    pub(super) fn position(&self) -> (f64, f64) {
        (
            (self.screen.x + self.normal.x * self.screen.scale).round(),
            (self.screen.y + self.normal.y * self.screen.scale).round(),
        )
    }

    /// Cỡ vùng vẽ, px vật lý.
    pub(super) fn size(&self) -> (f64, f64) {
        (
            (self.normal.width * self.screen.scale).round(),
            (self.normal.height * self.screen.scale).round(),
        )
    }
}

/// Mức nhỏ nhất trên một màn hình, px lô-gic: không đòi quá vùng làm việc của nó.
pub(super) fn minimum(screen: &Screen, limits: &Limits) -> (f64, f64) {
    (
        limits.min_width.min(screen.logical_width()),
        limits.min_height.min(screen.logical_height()),
    )
}

/// Chọn cỡ và chỗ đứng để mở cửa sổ. Không nhớ gì thì theo cỡ lần đầu. `None` khi không biết màn hình nào.
pub(super) fn place(
    saved: Option<&Remembered>,
    screens: &[Screen],
    limits: &Limits,
) -> Option<Placement> {
    let primary = screens
        .iter()
        .find(|screen| screen.primary)
        .or_else(|| screens.first())?;
    let Some(saved) = saved.filter(|saved| saved.is_usable()) else {
        return Some(first_placement(primary, limits));
    };
    let home = screens
        .iter()
        .find(|screen| screen.name.is_some() && screen.name == saved.monitor);
    let screen = home.unwrap_or(primary);
    let (area_width, area_height) = (screen.logical_width(), screen.logical_height());
    let (min_width, min_height) = minimum(screen, limits);
    let mut placement = Placement {
        normal: Remembered {
            width: saved.width.max(min_width).min(area_width),
            height: saved.height.max(min_height).min(area_height),
            scale: screen.scale,
            monitor: screen.name.clone(),
            ..saved.clone()
        },
        screen: screen.clone(),
    };
    let unchanged = home.is_some_and(|screen| screen.scale == saved.scale)
        && placement.normal.width == saved.width
        && placement.normal.height == saved.height;
    // Cửa sổ tác giả cố ý để lấn mép vẫn đứng nguyên, miễn còn nắm được dải tiêu đề.
    if !(unchanged && title_reachable(&placement, screens)) {
        let normal = &mut placement.normal;
        normal.x = normal.x.min(area_width - normal.width).max(0.0);
        normal.y = normal.y.min(area_height - normal.height).max(0.0);
    }
    Some(placement)
}

fn first_placement(screen: &Screen, limits: &Limits) -> Placement {
    let (area_width, area_height) = (screen.logical_width(), screen.logical_height());
    let width = limits.first_width.min(area_width);
    let height = limits.first_height.min(area_height);
    Placement {
        normal: Remembered {
            x: (area_width - width) / 2.0,
            y: (area_height - height) / 2.0,
            width,
            height,
            scale: screen.scale,
            monitor: screen.name.clone(),
            maximized: width < limits.first_width || height < limits.first_height,
        },
        screen: screen.clone(),
    }
}

/// Phần kéo được của dải tiêu đề còn ít nhất một ô nút nằm trong vùng làm việc của một màn hình.
fn title_reachable(placement: &Placement, screens: &[Screen]) -> bool {
    let scale = placement.screen.scale;
    let (left, top) = placement.position();
    let right = left + placement.size().0 - TITLE_BUTTONS * TITLE_BUTTON_WIDTH * scale;
    let bottom = top + TITLE_BAR_HEIGHT * scale;
    screens.iter().any(|screen| {
        let visible = right.min(screen.x + screen.width) - left.max(screen.x);
        visible >= TITLE_BUTTON_WIDTH * scale
            && top >= screen.y
            && bottom <= screen.y + screen.height
    })
}

/// Trạng thái cửa sổ đọc được ở một thời điểm. Tọa độ và cỡ vùng vẽ là px vật lý.
pub(super) struct Observation {
    pub(super) visible: bool,
    pub(super) minimized: bool,
    pub(super) maximized: bool,
    pub(super) fullscreen: bool,
    pub(super) x: f64,
    pub(super) y: f64,
    pub(super) width: f64,
    pub(super) height: f64,
    pub(super) screen: Screen,
}

impl Observation {
    /// Cửa sổ đang ở cỡ thường và thấy được; chỉ khi đó cỡ và chỗ đứng mới đáng nhớ.
    pub(super) fn is_normal(&self) -> bool {
        let screen = &self.screen;
        self.visible
            && !self.minimized
            && !self.maximized
            && !self.fullscreen
            && self.width > 0.0
            && self.height > 0.0
            // Windows đẩy cửa sổ thu nhỏ tới tọa độ âm lớn, ngoài mọi màn hình.
            && self.x < screen.x + screen.width
            && self.x + self.width > screen.x
            && self.y < screen.y + screen.height
            && self.y + self.height > screen.y
    }

    /// Vùng vẽ phủ kín vùng làm việc. Thanh tác vụ tự ẩn thì Windows chừa lại 1 px.
    fn fills_work_area(&self) -> bool {
        self.width >= self.screen.width - 1.0 && self.height >= self.screen.height - 1.0
    }
}

/// Điều cần nhớ ngay lúc cửa sổ đang đổi, để đổi cỡ rồi phóng to hay thu nhỏ liền tay vẫn giữ cỡ vừa đổi.
/// Windows báo dời chỗ trước khi báo đã phóng to: lúc đó cửa sổ còn mang cờ cỡ thường nhưng đã phủ kín
/// vùng làm việc, nên bỏ qua và để lượt đọc khi đã yên quyết định.
pub(super) fn observe_in_motion(
    previous: Option<&Remembered>,
    seen: &Observation,
) -> Option<Remembered> {
    if seen.is_normal() && seen.fills_work_area() {
        return previous.cloned();
    }
    observe(previous, seen)
}

/// Điều cần nhớ sau khi thấy `seen`. Thu nhỏ, ẩn, toàn màn hình giữ nguyên điều đã nhớ; phóng to chỉ
/// đổi cờ và màn hình, để Thu gọn ở lần mở sau vẫn ra cỡ thường gần nhất.
pub(super) fn observe(previous: Option<&Remembered>, seen: &Observation) -> Option<Remembered> {
    let screen = &seen.screen;
    if seen.is_normal() {
        return Some(Remembered {
            x: (seen.x - screen.x) / screen.scale,
            y: (seen.y - screen.y) / screen.scale,
            width: seen.width / screen.scale,
            height: seen.height / screen.scale,
            scale: screen.scale,
            monitor: screen.name.clone(),
            maximized: false,
        });
    }
    let previous = previous?.clone();
    if seen.visible && seen.maximized && !seen.minimized && !seen.fullscreen {
        return Some(Remembered {
            scale: screen.scale,
            monitor: screen.name.clone(),
            maximized: true,
            ..previous
        });
    }
    Some(previous)
}
