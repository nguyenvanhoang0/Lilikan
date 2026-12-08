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
struct Floor {
    /// Mốc đơn điệu đã phát cuối; không đặt lại.
    monotonic_ms: Option<i64>,
    /// Mốc UTC đã phát cuối trong miền đồng hồ hiện tại; mọi ranh giới đặt lại (làm rõ (b)).
    utc_ms: Option<i64>,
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
/// cuối (`floor`) thì kẹp vào mốc đó (17 §6.6 bất biến 8). Dấu rơi trước một ranh giới đang giữ lấy UTC theo
/// miền đồng hồ trước ranh giới đó (xem `Worker::hold_mark`); sàn UTC áp lúc phát.
pub(crate) fn place_mark(received: Observation, age_ms: u32, floor: Option<i64>) -> Observation {
    let age = i64::from(age_ms);
    let mut monotonic_ms = received.monotonic_ms.saturating_sub(age);
    if let Some(floor) = floor {
        monotonic_ms = monotonic_ms.max(floor);
    }
    Observation {
        utc_ms: received
            .utc_ms
            .saturating_sub(received.monotonic_ms.saturating_sub(monotonic_ms)),
        monotonic_ms,
        ..received
    }
}

/// Mốc giữ trong cửa sổ `[phien] cua_so_sap_xep`.
enum Held {
    Edit(Edit),
    Activity,
    Tick,
    /// Đổi Doc ở khung chính, kèm phạm vi đang cấp cờ ghi cho Doc mới. Đổi Doc cắt quãng và thiết lập ghi đổi
    /// theo Doc, nên cả hai xếp cùng dấu (làm rõ (c), B14-Q6).
    DocChange(Option<RecordingScope>),
    /// Ranh giới ngủ máy hoặc đổi đồng hồ tại mốc của quan sát phát hiện (làm rõ (a), R2-01); `before` là quan
    /// sát hợp lệ cuối trước ranh giới, để dấu rơi trước ranh giới lấy UTC theo miền đồng hồ cũ.
    Boundary {
        reason: SessionBoundary,
        before: Observation,
    },
}

struct Worker<'a> {
    recorder: SessionRecorder<'a>,
    timing: Timing,
    /// Mốc quan sát trực tiếp trước (mọi tín hiệu và nhịp, dấu tính theo mốc nhận), để so ΔUTC với Δ đơn điệu.
    last: Option<Observation>,
    /// Cờ ghi của tín hiệu gần nhất, dùng cho nhịp quan sát và mốc đóng.
    recording_enabled: bool,
    /// Dấu, hoạt động, nhịp, đổi Doc và ranh giới chưa phát, xếp theo mốc đơn điệu (cùng mốc thì theo thứ tự đến). Dấu
    /// của một lượt lưu đến sau chính lượt lưu đó và sau vài nhịp, mà bộ ghi phải nhận mốc theo thứ tự thời
    /// gian (mốc lùi là đổi đồng hồ). Mỗi mục được giữ tới khi cũ hơn cửa sổ so với quan sát mới nhất, hoặc
    /// tới mở kho hay đóng kho có mốc muộn hơn nó.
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
                    self.hold_mark(received, mark);
                }
            }
            Signal::Activity { now } => {
                self.recording_enabled = now.recording_enabled;
                self.hold(now, Held::Activity);
            }
            Signal::Tick { now } => self.hold(now, Held::Tick),
            Signal::DocOpened { now, setting_scope } => {
                self.recording_enabled = now.recording_enabled;
                self.hold(now, Held::DocChange(setting_scope));
            }
            // Mở kho và đóng kho (kèm thiết lập ghi lúc mở) đi thẳng: khoảng chưa đo bền ngay (C5, làm rõ (c)).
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

    /// Quy mốc một dấu và đưa vào cửa sổ. Dấu rơi trước một ranh giới đang giữ thuộc miền đo trước ranh giới đó:
    /// UTC suy từ quan sát hợp lệ cuối trước ranh giới, không từ mốc nhận ở miền mới (C4b, R2-01).
    fn hold_mark(&mut self, received: Observation, mark: Mark) {
        let mut at = place_mark(received, mark.age_ms, self.floor.monotonic_ms);
        let before = self.held.iter().find_map(|(held, item)| match item {
            Held::Boundary { before, .. } if held.monotonic_ms > at.monotonic_ms => Some(*before),
            _ => None,
        });
        if let Some(before) = before {
            at.utc_ms = before
                .utc_ms
                .saturating_add(at.monotonic_ms.saturating_sub(before.monotonic_ms));
        }
        self.hold(at, Held::Edit(mark.edit));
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
            Held::Boundary { reason, .. } => {
                // Lý do chốt (`sleep` ưu tiên) tách khỏi đổi miền UTC: mọi ranh giới đặt lại sàn UTC (làm rõ (b)).
                self.recorder.close(reason);
                self.floor.monotonic_ms = Some(
                    self.floor
                        .monotonic_ms
                        .map_or(at.monotonic_ms, |floor| floor.max(at.monotonic_ms)),
                );
                self.floor.utc_ms = None;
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
    /// N6 vẫn đo nó theo đồng hồ đơn điệu. Ranh giới vào dòng sắp xếp tại mốc đơn điệu của quan sát phát hiện
    /// (bất biến 8, làm rõ (a)): mục đang giữ và dấu tới muộn có mốc sớm hơn được phát trước nó, mục muộn hơn
    /// phát sau, nên không cặp viết tích cực nào nối qua ranh giới. Khi phát, ranh giới đặt lại sàn UTC.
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
            if let Some(reason) = boundary {
                self.hold(
                    now,
                    Held::Boundary {
                        reason,
                        before: previous,
                    },
                );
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
