//! Luồng nhật ký của một lần mở kho (phiếu P-B12, P-B14): nhận tín hiệu theo thứ tự đến, phát hiện ranh giới
//! đồng hồ và ngủ máy, quy mốc dấu thao tác và chuyển mọi mốc cho bộ ghi phiên N6 theo thứ tự thời gian.

use std::{
    collections::VecDeque,
    sync::mpsc::{Receiver, RecvTimeoutError},
};

use lilikan_core::foundation::{
    n1_vault::storage::Vault,
    n6_framework::session_recorder::{Edit, Observation, SessionBoundary, SessionRecorder},
};

use super::{Clock, Signal, Timing};

/// Một dấu thao tác đã phân loại: tuổi lúc adapter nhận và giao dịch cho `record_edit`.
pub(crate) struct Mark {
    pub(crate) age_ms: u32,
    pub(crate) edit: Edit,
}

/// Mốc của một dấu theo đồng hồ của adapter: mốc nhận − `age_ms`, cả UTC lẫn đơn điệu (MHT-04), kẹp không
/// sớm hơn `floor` (quan sát cuối bộ ghi đã nhận, hoặc dấu trước trong cùng lượt) để giữ thứ tự gửi
/// (Hợp đồng giao tiếp §2, `cfg_activity_mark`).
pub(crate) fn place_mark(
    received: Observation,
    age_ms: u32,
    floor: Option<Observation>,
) -> Observation {
    let age = i64::from(age_ms);
    let mut at = Observation {
        utc_ms: received.utc_ms.saturating_sub(age),
        monotonic_ms: received.monotonic_ms.saturating_sub(age),
        ..received
    };
    if let Some(floor) = floor {
        at.utc_ms = at.utc_ms.max(floor.utc_ms);
        at.monotonic_ms = at.monotonic_ms.max(floor.monotonic_ms);
    }
    at
}

struct Worker<'a> {
    recorder: SessionRecorder<'a>,
    timing: Timing,
    /// Mốc quan sát trực tiếp trước (tín hiệu và nhịp, không tính dấu), để so ΔUTC với Δ đơn điệu.
    last: Option<Observation>,
    /// Cờ ghi của tín hiệu gần nhất, dùng cho nhịp quan sát và mốc đóng.
    recording_enabled: bool,
    /// Mốc không phải dấu (mở kho, mở Doc, lưu, nhịp) chưa chuyển cho bộ ghi, theo thứ tự đến. Dấu của một
    /// lượt lưu đến sau chính lượt lưu đó và có thể sau vài nhịp quan sát, mà bộ ghi phải nhận mốc theo thứ
    /// tự thời gian (mốc lùi là đổi đồng hồ, 17 §6.6). Giữ mỗi mốc tới khi có dấu muộn hơn nó, hoặc khi nó
    /// cũ hơn `Timing::hold_ms`, hoặc khi đóng kho hay gặp ranh giới, nên dấu mang đúng mốc theo tuổi;
    /// chỉ dấu cũ hơn hạn đó mới bị kẹp (Hợp đồng giao tiếp §2).
    held: VecDeque<Signal>,
    /// Quan sát cuối đã chuyển cho bộ ghi; dấu không sớm hơn mốc này.
    fed: Option<Observation>,
}

impl Worker<'_> {
    /// Xử lý một tín hiệu; trả `true` khi đã đóng kho.
    fn handle(&mut self, signal: Signal) -> bool {
        match signal {
            Signal::Marks { received, marks } => {
                for mark in marks {
                    let now = place_mark(received, mark.age_ms, self.fed);
                    self.release(|held| held.monotonic_ms <= now.monotonic_ms);
                    self.fed = Some(now);
                    self.recorder.record_edit(now, mark.edit);
                }
                self.release_due(received);
                false
            }
            Signal::Closed { now } => {
                self.check_boundary(now);
                self.release(|_| true);
                // Thứ tự đóng kho theo Bàn giao P-C03: `tick` tại mốc đóng, `close`, rồi `flush`.
                self.recorder.tick(Observation {
                    recording_enabled: self.recording_enabled,
                    ..now
                });
                self.recorder.close(SessionBoundary::Closed);
                let _ = self.recorder.flush();
                true
            }
            signal => {
                let now = signal.now();
                self.check_boundary(now);
                if matches!(signal, Signal::DocOpened { .. } | Signal::Activity { .. }) {
                    self.recording_enabled = now.recording_enabled;
                }
                self.held.push_back(signal);
                self.release_due(now);
                false
            }
        }
    }

    /// Chuyển cho bộ ghi các mốc đang giữ đã cũ hơn `hold_ms` so với `now`.
    fn release_due(&mut self, now: Observation) {
        let due = now.monotonic_ms.saturating_sub(self.timing.hold_ms);
        self.release(|held| held.monotonic_ms <= due);
    }

    /// Chuyển cho bộ ghi, theo thứ tự đến, các mốc đang giữ ở đầu hàng thỏa `ready`.
    fn release(&mut self, ready: impl Fn(Observation) -> bool) {
        while self.held.front().is_some_and(|held| ready(held.now())) {
            if let Some(signal) = self.held.pop_front() {
                self.feed(signal);
            }
        }
    }

    fn feed(&mut self, signal: Signal) {
        let now = signal.now();
        self.fed = Some(self.fed.map_or(now, |fed| Observation {
            utc_ms: fed.utc_ms.max(now.utc_ms),
            monotonic_ms: fed.monotonic_ms.max(now.monotonic_ms),
            ..now
        }));
        match signal {
            Signal::Opened { now, disabled } => {
                for scope in disabled {
                    let off = Observation {
                        recording_enabled: false,
                        ..now
                    };
                    self.recorder.observe_recording_setting(off, scope);
                }
            }
            Signal::DocOpened { now, setting_scope } => {
                if let Some(scope) = setting_scope {
                    self.recorder.observe_recording_setting(now, scope);
                }
                self.recorder.observe_doc_change(now);
            }
            Signal::Activity { now } => self.recorder.observe_activity(now),
            Signal::Tick { now } => self.recorder.tick(now),
            // Dấu và đóng kho không vào hàng giữ.
            Signal::Marks { .. } | Signal::Closed { .. } => {}
        }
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
    /// N6 vẫn đo nó theo đồng hồ đơn điệu. Mọi mốc đang giữ đều trước ranh giới nên được chuyển trước.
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
                self.release(|_| true);
                self.recorder.close(boundary);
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
        held: VecDeque::new(),
        fed: None,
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
