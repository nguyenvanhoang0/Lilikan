//! Luồng nhật ký của một lần mở kho (phiếu P-B12, P-B14): nhận tín hiệu theo thứ tự đến, phát hiện ranh giới
//! đồng hồ và ngủ máy, quy mốc dấu thao tác và chuyển mọi mốc cho bộ ghi phiên N6 theo thứ tự thời gian
//! (17 §6.6 bất biến 8).

use std::sync::mpsc::{Receiver, RecvTimeoutError};

use lilikan_core::foundation::{
    n1_vault::storage::Vault,
    n6_framework::session_recorder::{
        Edit, Observation, RecordingScope, SessionBoundary, SessionRecorder,
    },
};

use super::{Clock, Signal, Timing};

/// Một dấu thao tác đã phân loại: tuổi lúc adapter nhận và giao dịch cho `record_edit`.
pub(crate) struct Mark {
    pub(crate) age_ms: u32,
    pub(crate) edit: Edit,
}

/// Mốc đã phát cuối cho bộ ghi, làm sàn cho dấu tới muộn (17 §6.6 bất biến 8).
#[derive(Clone, Copy, Default)]
pub(crate) struct Floor {
    /// Mốc đơn điệu đã phát cuối; không đặt lại.
    pub(crate) monotonic_ms: Option<i64>,
    /// Mốc UTC đã phát cuối trong miền đồng hồ hiện tại; ranh giới `clock_changed` đặt lại.
    pub(crate) utc_ms: Option<i64>,
}

impl Floor {
    fn raise(&mut self, now: Observation) {
        self.monotonic_ms = Some(
            self.monotonic_ms
                .map_or(now.monotonic_ms, |floor| floor.max(now.monotonic_ms)),
        );
        self.utc_ms = Some(
            self.utc_ms
                .map_or(now.utc_ms, |floor| floor.max(now.utc_ms)),
        );
    }
}

/// Mốc của một dấu theo đồng hồ của adapter: mốc nhận − `age_ms` theo đồng hồ đơn điệu, UTC suy từ đó trong
/// miền đồng hồ của mốc nhận (MHT-04; Hợp đồng giao tiếp §2 "Một đồng hồ"). Mốc sớm hơn mốc đơn điệu đã phát
/// cuối thì kẹp vào mốc đó; UTC không lùi dưới sàn UTC của miền đồng hồ hiện tại (17 §6.6 bất biến 8).
pub(crate) fn place_mark(received: Observation, age_ms: u32, floor: Floor) -> Observation {
    let age = i64::from(age_ms);
    let mut monotonic_ms = received.monotonic_ms.saturating_sub(age);
    if let Some(floor) = floor.monotonic_ms {
        monotonic_ms = monotonic_ms.max(floor);
    }
    let mut utc_ms = received
        .utc_ms
        .saturating_sub(received.monotonic_ms.saturating_sub(monotonic_ms));
    if let Some(floor) = floor.utc_ms {
        utc_ms = utc_ms.max(floor);
    }
    Observation {
        utc_ms,
        monotonic_ms,
        ..received
    }
}

/// Mốc giữ trong cửa sổ `[phien] cua_so_sap_xep`.
enum Held {
    Edit(Edit),
    Activity,
    Tick,
    /// Đổi Doc ở khung chính, kèm phạm vi đang cấp cờ ghi đang bật. Đổi Doc cắt quãng nên phải xếp cùng dấu.
    DocChange(Option<RecordingScope>),
}

struct Worker<'a> {
    recorder: SessionRecorder<'a>,
    timing: Timing,
    /// Mốc quan sát trực tiếp trước (mọi tín hiệu và nhịp, dấu tính theo mốc nhận), để so ΔUTC với Δ đơn điệu.
    last: Option<Observation>,
    /// Cờ ghi của tín hiệu gần nhất, dùng cho nhịp quan sát và mốc đóng.
    recording_enabled: bool,
    /// Dấu, hoạt động, nhịp và đổi Doc chưa phát, xếp theo mốc đơn điệu (cùng mốc thì theo thứ tự đến). Dấu
    /// của một lượt lưu đến sau chính lượt lưu đó và sau vài nhịp, mà bộ ghi phải nhận mốc theo thứ tự thời
    /// gian (mốc lùi là đổi đồng hồ). Mỗi mục được giữ tới khi cũ hơn cửa sổ so với quan sát mới nhất, hoặc
    /// tới tín hiệu vòng đời, ranh giới hay đóng kho có mốc muộn hơn nó.
    held: Vec<(Observation, Held)>,
    /// Sàn của dấu tới muộn: mốc đã phát cuối.
    floor: Floor,
}

impl Worker<'_> {
    /// Xử lý một tín hiệu; trả `true` khi đã đóng kho.
    fn handle(&mut self, signal: Signal) -> bool {
        let now = signal.now();
        self.check_boundary(now);
        match signal {
            Signal::Marks { received, marks } => {
                for mark in marks {
                    let at = place_mark(received, mark.age_ms, self.floor);
                    self.hold(at, Held::Edit(mark.edit));
                }
            }
            Signal::Activity { now } => {
                self.recording_enabled = now.recording_enabled;
                self.hold(now, Held::Activity);
            }
            Signal::Tick { now } => self.hold(now, Held::Tick),
            Signal::DocOpened { now, setting_scope } => {
                self.recording_enabled = now.recording_enabled;
                match setting_scope {
                    // Tắt ghi là tín hiệu vòng đời: khoảng chưa đo phải bền ngay (bất biến 8; duyệt #93 C5).
                    Some(scope) if !now.recording_enabled => {
                        self.release_until(now.monotonic_ms);
                        self.emit_setting(now, scope);
                        self.hold(now, Held::DocChange(None));
                    }
                    scope => self.hold(now, Held::DocChange(scope)),
                }
            }
            Signal::Opened { now, disabled } => {
                self.release_until(now.monotonic_ms);
                for scope in disabled {
                    let off = Observation {
                        recording_enabled: false,
                        ..now
                    };
                    self.emit_setting(off, scope);
                }
            }
            Signal::Closed { now } => {
                self.release_until(i64::MAX);
                // Thứ tự đóng kho theo Bàn giao P-C03: `tick` tại mốc đóng, `close`, rồi `flush`.
                self.recorder.tick(Observation {
                    recording_enabled: self.recording_enabled,
                    ..now
                });
                self.recorder.close(SessionBoundary::Closed);
                let _ = self.recorder.flush();
                return true;
            }
        }
        self.release_until(now.monotonic_ms.saturating_sub(self.timing.window_ms));
        false
    }

    /// Thêm một mục vào cửa sổ, sau mọi mục có mốc đơn điệu không muộn hơn nó.
    fn hold(&mut self, at: Observation, item: Held) {
        let index = self
            .held
            .partition_point(|(held, _)| held.monotonic_ms <= at.monotonic_ms);
        self.held.insert(index, (at, item));
    }

    /// Phát cho bộ ghi, theo mốc, các mục giữ có mốc đơn điệu không muộn hơn `monotonic_ms`.
    fn release_until(&mut self, monotonic_ms: i64) {
        let due = self
            .held
            .partition_point(|(held, _)| held.monotonic_ms <= monotonic_ms);
        for (at, item) in self.held.drain(..due).collect::<Vec<_>>() {
            self.emit(at, item);
        }
    }

    fn emit(&mut self, mut at: Observation, item: Held) {
        match item {
            Held::Edit(edit) => {
                // Mốc suy từ tuổi không lùi dưới sàn UTC của miền đồng hồ hiện tại.
                if let Some(floor) = self.floor.utc_ms {
                    at.utc_ms = at.utc_ms.max(floor);
                }
                self.floor.raise(at);
                self.recorder.record_edit(at, edit);
            }
            Held::Activity => {
                self.floor.raise(at);
                self.recorder.observe_activity(at);
            }
            Held::Tick => {
                self.floor.raise(at);
                self.recorder.tick(at);
            }
            Held::DocChange(scope) => {
                if let Some(scope) = scope {
                    self.emit_setting(at, scope);
                }
                self.floor.raise(at);
                self.recorder.observe_doc_change(at);
            }
        }
    }

    fn emit_setting(&mut self, now: Observation, scope: RecordingScope) {
        self.floor.raise(now);
        self.recorder.observe_recording_setting(now, scope);
    }

    /// Ranh giới đồng hồ và ngủ máy (C03-1; quyết định 07/12 sau duyệt vòng 2 #86, C3).
    /// Luồng nhật ký tạo một mốc quan sát ít nhất mỗi `[phien] nhip_quan_sat` (tick khi không có tín
    /// hiệu), nên giữa hai mốc liên tiếp, nhịp hay tín hiệu, có:
    /// (a) `|ΔUTC − Δđơn điệu|` > `lech_ranh_gioi`: đồng hồ hệ thống đổi, lý do `clock_changed`;
    /// (b) `Δđơn điệu` > `nhip_quan_sat + lech_ranh_gioi`: luồng tick không chạy (ngủ máy hoặc tiến
    /// trình bị treo; QPC của Windows chạy cả lúc ngủ nên (a) không thấy), lý do `sleep`.
    /// Cả hai cùng đúng thì lấy `sleep`: khoảng trống của luồng tick là dấu hiệu trực tiếp, đồng hồ
    /// được đồng bộ lại khi thức là một phần của cùng ranh giới.
    /// Chốt phiên ở mốc quan sát hợp lệ cuối; hoạt động sau mở phiên mới. Khoảng chưa đo không đổi:
    /// N6 vẫn đo nó theo đồng hồ đơn điệu. Mọi mục đang giữ đều trước ranh giới nên được phát trước;
    /// `clock_changed` đặt lại sàn UTC để mốc sau ranh giới theo miền đồng hồ mới (bất biến 8).
    fn check_boundary(&mut self, now: Observation) {
        if let Some(previous) = self.last.replace(now) {
            let utc = now.utc_ms.saturating_sub(previous.utc_ms);
            let monotonic = now.monotonic_ms.saturating_sub(previous.monotonic_ms);
            let boundary = if monotonic > self.timing.tick_gap_ms() {
                Some(SessionBoundary::Sleep)
            } else if utc.saturating_sub(monotonic).saturating_abs() > self.timing.boundary_ms {
                Some(SessionBoundary::ClockChanged)
            } else {
                None
            };
            if let Some(boundary) = boundary {
                self.release_until(i64::MAX);
                self.recorder.close(boundary);
                if matches!(boundary, SessionBoundary::ClockChanged) {
                    self.floor.utc_ms = None;
                }
            }
        }
    }
}

pub(super) fn run(vault: &Vault, receiver: &Receiver<Signal>, clock: Clock, timing: Timing) {
    let Ok(recorder) = SessionRecorder::open(vault) else {
        return;
    };
    let mut worker = Worker {
        recorder,
        timing,
        last: None,
        recording_enabled: true,
        held: Vec::new(),
        floor: Floor::default(),
    };
    loop {
        let signal = match receiver.recv_timeout(timing.wait) {
            Ok(signal) => signal,
            Err(RecvTimeoutError::Timeout) => match clock.observe(worker.recording_enabled) {
                Ok(now) => Signal::Tick { now },
                Err(_) => continue,
            },
            Err(RecvTimeoutError::Disconnected) => return,
        };
        if worker.handle(signal) {
            return;
        }
        // Ghi sau mỗi tín hiệu: dấu vết bền luôn mới cho lần phục hồi sau ngắt.
        let _ = worker.recorder.flush();
    }
}
