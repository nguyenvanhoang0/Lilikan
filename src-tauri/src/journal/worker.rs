//! Luồng nhật ký của một lần mở kho (phiếu P-B12, P-B14, P-B15): nhận tín hiệu theo thứ tự đến, phát hiện ranh
//! giới đồng hồ và ngủ máy chỉ theo nhịp của chính luồng, quy mốc dấu thao tác và chuyển mọi mốc cho bộ ghi phiên
//! N6 theo thứ tự thời gian (17 §6.6 bất biến 8), với giờ lịch lấy từ miền đồng hồ của từng mốc (bất biến 10).

use std::{
    sync::mpsc::{Receiver, RecvTimeoutError, TryRecvError},
    time::Duration,
};

use lilikan_core::{
    common::error::AppError,
    foundation::{
        n1_vault::storage::Vault,
        n6_framework::session_recorder::{
            DEFAULT_ACTIVE_GAP_MS, Edit, Observation, RecordingScope, SessionBoundary,
            SessionRecorder,
        },
    },
};

use super::{Clock, Signal, Timing};

/// Một dấu thao tác đã phân loại: tuổi lúc adapter nhận và giao dịch cho `record_edit`.
pub(crate) struct Mark {
    pub(crate) age_ms: u32,
    pub(crate) edit: Edit,
}

/// Mốc neo của một miền đồng hồ (17 §6.6 bất biến 10): từ mốc đơn điệu `monotonic_ms`, giờ lịch của mọi mốc là
/// `utc_ms` + (đơn điệu của mốc − `monotonic_ms`), độ lệch múi giờ là `tz_offset_min`.
#[derive(Clone, Copy)]
struct Anchor {
    monotonic_ms: i64,
    utc_ms: i64,
    tz_offset_min: i32,
}

impl Anchor {
    fn at(observation: Observation) -> Self {
        Self {
            monotonic_ms: observation.monotonic_ms,
            utc_ms: observation.utc_ms,
            tz_offset_min: observation.tz_offset_min,
        }
    }
}

/// Mốc của một dấu theo đồng hồ của adapter: mốc nhận − `age_ms` theo đồng hồ đơn điệu (MHT-04; Hợp đồng giao
/// tiếp §2 "Một đồng hồ"); mốc sớm hơn mốc đơn điệu đã phát cuối (`floor`) thì kẹp vào mốc đó (17 §6.6 bất biến
/// 8). UTC trả về suy theo miền của mốc nhận; luồng nhật ký thay giờ lịch theo mốc neo của dấu (bất biến 10).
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
    /// Giao dịch kèm mốc đơn điệu thật lúc gõ, trước khi kẹp vào mốc đã phát cuối: ngưỡng ngừng tay lấy theo mốc này
    /// (phiếu P-G98).
    Edit(Edit, i64),
    Activity,
    Tick,
    /// Đổi Doc ở khung chính, kèm phạm vi đang cấp cờ ghi cho Doc mới. Đổi Doc cắt quãng và thiết lập ghi đổi
    /// theo Doc, nên cả hai xếp cùng dấu (làm rõ (c), B14-Q6).
    DocChange(Option<RecordingScope>),
    /// Đổi `journal.enabled` ở một phạm vi, kèm cờ của chính phạm vi đó (phiếu P-F51). Xếp cùng dấu để chữ gõ
    /// trước lúc tắt vẫn vào phiên trước khi phiên khép.
    Setting(RecordingScope, bool),
    /// Ranh giới ngủ máy hoặc đổi đồng hồ tại mốc của quan sát phát hiện, cũng là điểm bắt đầu một mốc neo
    /// (bất biến 8 làm rõ (a), bất biến 10).
    Boundary(SessionBoundary),
}

struct Worker<'a> {
    recorder: SessionRecorder<'a>,
    timing: Timing,
    /// Mốc của nhịp trước (hoặc mốc mở kho khi chưa có nhịp), để so ΔUTC với Δ đơn điệu. Chỉ nhịp thay mốc này:
    /// tín hiệu từ lệnh, kể cả mốc nhận của lô dấu, lấy mốc ở luồng khác và có thể vào kênh sau một nhịp có mốc
    /// muộn hơn (17 §6.6 bất biến 10, R4-01 của #93, phiếu P-B15).
    last: Option<Observation>,
    /// Mốc đơn điệu của nhịp trước, hoặc lúc bắt đầu nhịp (xử lý `Opened`) khi chưa có nhịp: phép thử ngủ đo
    /// giữa hai nhịp liên tiếp, nhịp đầu so với lúc bắt đầu nhịp, không so với mốc mở kho (bất biến 11 (d), C5).
    beat_ms: Option<i64>,
    /// Cờ ghi của tín hiệu gần nhất, dùng cho nhịp quan sát và mốc đóng.
    recording_enabled: bool,
    /// Dấu, hoạt động, nhịp, đổi Doc và ranh giới chưa phát, xếp theo mốc đơn điệu (cùng mốc thì theo thứ tự đến). Dấu
    /// của một lượt lưu đến sau chính lượt lưu đó và sau vài nhịp, mà bộ ghi phải nhận mốc theo thứ tự thời
    /// gian (mốc lùi là đổi đồng hồ). Mỗi mục được giữ tới khi cũ hơn cửa sổ so với quan sát mới nhất, hoặc
    /// tới mở kho hay đóng kho có mốc muộn hơn nó.
    held: Vec<(Observation, Held)>,
    /// Sàn của dấu tới muộn: mốc đơn điệu đã phát cuối.
    floor: Option<i64>,
    /// Mốc neo của các miền đồng hồ còn dùng được, tăng ngặt theo mốc đơn điệu bắt đầu (bất biến 10): chỉ nhịp
    /// của luồng này mở mốc neo, và nhịp được tạo theo thứ tự đơn điệu.
    anchors: Vec<Anchor>,
    /// Ngưỡng ngừng tay (ms) và mốc đơn điệu nó bắt đầu có hiệu lực, tăng theo mốc; phần tử đầu là ngưỡng lúc mở
    /// kho. Mỗi lần tác giả đổi số thêm một phần tử (phiếu P-G98).
    active_gaps: Vec<(i64, i64)>,
}

impl Worker<'_> {
    /// Xử lý một tín hiệu rồi ghi; trả `true` khi đã đóng kho.
    fn step(&mut self, signal: Signal) -> bool {
        if self.handle(signal) {
            return true;
        }
        // Ghi sau mỗi tín hiệu: dấu vết bền luôn mới cho lần phục hồi sau ngắt.
        let _ = self.recorder.flush();
        false
    }

    /// Xử lý một tín hiệu; trả `true` khi đã đóng kho.
    fn handle(&mut self, signal: Signal) -> bool {
        let observed = signal.now();
        match signal {
            Signal::Tick { .. } => self.check_boundary(observed),
            // Mốc mở kho là mốc neo khởi tạo: luồng không tạo nhịp trước `Opened` (bất biến 10, 11 (a)).
            Signal::Opened { .. } if self.last.is_none() => {
                self.active_gaps = vec![(observed.monotonic_ms, observed.active_gap_ms)];
                self.check_boundary(observed);
            }
            _ => {}
        }
        // Mọi tín hiệu lấy giờ lịch từ mốc neo của nó, không từ đồng hồ lúc quan sát (bất biến 10).
        let now = self.calendar(observed);
        match signal {
            Signal::Marks { received, marks } => {
                for mark in marks {
                    self.hold_mark(received, mark);
                }
            }
            Signal::Activity { .. } => {
                self.recording_enabled = now.recording_enabled;
                self.hold(now, Held::Activity);
            }
            Signal::Tick { .. } => self.hold(now, Held::Tick),
            Signal::DocOpened { setting_scope, .. } => {
                self.recording_enabled = now.recording_enabled;
                self.hold(now, Held::DocChange(setting_scope));
            }
            Signal::SettingChanged {
                scope,
                scope_enabled,
                ..
            } => {
                self.recording_enabled = now.recording_enabled;
                self.hold(now, Held::Setting(scope, scope_enabled));
            }
            // Không vào cửa sổ: dấu gõ trước mốc này, kể cả dấu tới muộn, tra được ngưỡng cũ theo mốc của nó.
            Signal::ActiveGapChanged { .. } => {
                let index = self
                    .active_gaps
                    .partition_point(|&(from, _)| from <= now.monotonic_ms);
                self.active_gaps
                    .insert(index, (now.monotonic_ms, now.active_gap_ms));
            }
            // Mở kho và đóng kho (kèm thiết lập ghi lúc mở) đi thẳng: khoảng chưa đo bền ngay (C5, làm rõ (c)).
            Signal::Opened { disabled, .. } => {
                self.release_until(now.monotonic_ms);
                for scope in disabled {
                    let off = Observation {
                        recording_enabled: false,
                        ..now
                    };
                    self.emit_setting(off, scope);
                }
            }
            Signal::Settle { done, .. } => {
                self.release_until(now.monotonic_ms);
                let _ = self.recorder.flush();
                let _ = done.send(());
            }
            Signal::Closed { .. } => {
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
        self.prune_anchors();
        false
    }

    /// Giờ lịch của một mốc theo mốc neo cuối cùng bắt đầu không muộn hơn nó theo đơn điệu (bất biến 10). Mốc sớm
    /// hơn mọi mốc neo còn giữ dùng mốc neo đầu.
    fn calendar(&self, observation: Observation) -> Observation {
        let index = self
            .anchors
            .partition_point(|anchor| anchor.monotonic_ms <= observation.monotonic_ms);
        let Some(anchor) = self
            .anchors
            .get(index.saturating_sub(1))
            .or(self.anchors.first())
        else {
            return observation;
        };
        Observation {
            utc_ms: anchor
                .utc_ms
                .saturating_add(observation.monotonic_ms.saturating_sub(anchor.monotonic_ms)),
            tz_offset_min: anchor.tz_offset_min,
            ..observation
        }
    }

    /// Bỏ mốc neo mà mốc neo kế bắt đầu không muộn hơn mốc đã phát cuối trừ cửa sổ: không mốc nào còn rơi vào
    /// miền của nó, vì dấu tới muộn được kẹp không sớm hơn mốc đã phát cuối (bất biến 10).
    fn prune_anchors(&mut self) {
        let Some(floor) = self.floor else {
            return;
        };
        let stale = floor.saturating_sub(self.timing.window_ms);
        let next_starts = self
            .anchors
            .iter()
            .skip(1)
            .take_while(|anchor| anchor.monotonic_ms <= stale)
            .count();
        self.anchors.drain(..next_starts);
    }

    /// Quy mốc một dấu theo tuổi, lấy giờ lịch từ mốc neo của chính dấu, rồi đưa vào cửa sổ. Dấu rơi trước một
    /// ranh giới thuộc miền đồng hồ trước ranh giới đó (C4b, R2-01, R3-01).
    fn hold_mark(&mut self, received: Observation, mark: Mark) {
        let at = self.calendar(place_mark(received, mark.age_ms, self.floor));
        let typed_ms = place_mark(received, mark.age_ms, None).monotonic_ms;
        self.hold(at, Held::Edit(mark.edit, typed_ms));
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

    fn emit(&mut self, at: Observation, item: Held) {
        self.raise_floor(at);
        match item {
            Held::Edit(edit, typed_ms) => {
                let at = Observation {
                    active_gap_ms: self.active_gap_at(typed_ms),
                    ..at
                };
                self.recorder.record_edit(at, edit);
            }
            Held::Activity => self.recorder.observe_activity(at),
            Held::Tick => self.recorder.tick(at),
            Held::DocChange(scope) => {
                if let Some(scope) = scope {
                    self.recorder.observe_recording_setting(at, scope);
                }
                self.recorder.observe_doc_change(at);
            }
            Held::Setting(scope, enabled) => {
                self.recorder.observe_recording_setting(
                    Observation {
                        recording_enabled: enabled,
                        ..at
                    },
                    scope,
                );
                // Nhịp mang cờ hiệu lực của Doc đang viết: tắt thì phiên khép ngay tại lúc đổi, không chờ rảnh.
                self.recorder.tick(at);
            }
            // Lý do chốt (`sleep` ưu tiên) tách khỏi đổi miền: mốc sau ranh giới đã lấy giờ lịch từ mốc neo mới
            // (bất biến 8 làm rõ (b), bất biến 10).
            Held::Boundary(reason) => self.recorder.close(reason),
        }
    }

    /// Ngưỡng ngừng tay có hiệu lực tại một mốc đơn điệu. Mốc sớm hơn lúc mở kho dùng ngưỡng lúc mở.
    fn active_gap_at(&self, monotonic_ms: i64) -> i64 {
        let index = self
            .active_gaps
            .partition_point(|&(from, _)| from <= monotonic_ms);
        self.active_gaps
            .get(index.saturating_sub(1))
            .map_or(DEFAULT_ACTIVE_GAP_MS, |&(_, gap)| gap)
    }

    fn emit_setting(&mut self, now: Observation, scope: RecordingScope) {
        self.raise_floor(now);
        self.recorder.observe_recording_setting(now, scope);
    }

    fn raise_floor(&mut self, at: Observation) {
        self.floor = Some(
            self.floor
                .map_or(at.monotonic_ms, |floor| floor.max(at.monotonic_ms)),
        );
    }

    /// Ranh giới đồng hồ và ngủ máy (C03-1; quyết định 07/12 sau duyệt vòng 2 #86, C3), chỉ xét ở nhịp của luồng
    /// (17 §6.6 bất biến 10, phiếu P-B15). Luồng tạo một nhịp mỗi `[phien] nhip_quan_sat`, kể cả khi tín hiệu
    /// đến dày (`run`), nên giữa hai nhịp liên tiếp có:
    /// (a) `|ΔUTC − Δđơn điệu|` > `lech_ranh_gioi`: đồng hồ hệ thống đổi, lý do `clock_changed`;
    /// (b) `Δđơn điệu` từ nhịp trước (nhịp đầu: từ lúc bắt đầu nhịp, bất biến 11 (d)) > `nhip_quan_sat +
    /// lech_ranh_gioi`: luồng tick không chạy (ngủ máy hoặc tiến trình bị treo; QPC của Windows chạy cả lúc
    /// ngủ nên (a) không thấy), lý do `sleep`;
    /// (c) chỉ đổi độ lệch múi giờ thì mở neo mới và để nhịp N6 cắt quãng, giữ phiên (P-M29).
    /// Cả hai cùng đúng thì lấy `sleep`: khoảng trống của luồng tick là dấu hiệu trực tiếp, đồng hồ
    /// được đồng bộ lại khi thức là một phần của cùng ranh giới.
    /// Đổi UTC hoặc ngủ máy chốt phiên ở mốc hợp lệ cuối. Khoảng chưa đo không đổi:
    /// N6 vẫn đo nó theo đồng hồ đơn điệu. Ranh giới vào dòng sắp xếp tại mốc đơn điệu của nhịp phát hiện
    /// (bất biến 8, làm rõ (a)): mục đang giữ và dấu tới muộn có mốc sớm hơn được phát trước nó, mục muộn hơn
    /// phát sau, nên không cặp viết tích cực nào nối qua ranh giới. Mỗi ranh giới mở một mốc neo mới tại chính
    /// nhịp phát hiện (bất biến 10); mốc mở kho, hoặc nhịp đầu khi không có mốc mở, mở mốc neo đầu.
    fn check_boundary(&mut self, now: Observation) {
        let Some(previous) = self.last.replace(now) else {
            self.anchors.push(Anchor::at(now));
            return;
        };
        let utc = now.utc_ms.saturating_sub(previous.utc_ms);
        let monotonic = now.monotonic_ms.saturating_sub(previous.monotonic_ms);
        let beat = now
            .monotonic_ms
            .saturating_sub(self.beat_ms.unwrap_or(previous.monotonic_ms));
        self.beat_ms = Some(now.monotonic_ms);
        let boundary = if beat > self.timing.tick_gap_ms() {
            Some(SessionBoundary::Sleep)
        } else if utc.saturating_sub(monotonic).saturating_abs() > self.timing.boundary_ms {
            Some(SessionBoundary::ClockChanged)
        } else {
            None
        };
        if boundary.is_some() || now.tz_offset_min != previous.tz_offset_min {
            self.anchors.push(Anchor::at(now));
        }
        if let Some(reason) = boundary {
            self.hold(now, Held::Boundary(reason));
        }
    }
}

/// Nguồn tín hiệu và thời gian của luồng nhật ký: kênh và đồng hồ thật khi chạy; bộ thử thay bằng lịch điều
/// khiển được để dựng ca luồng bận quá hạn nhịp khi tín hiệu đã nằm sẵn trong kênh (17 §6.6 bất biến 11).
pub(crate) trait Pace {
    /// Mốc đơn điệu hiện tại (ms), cùng đồng hồ với `Observation::monotonic_ms`: hạn nhịp và lúc bắt đầu nhịp so
    /// được với mốc của nhịp (bất biến 11 (d)).
    fn now_ms(&mut self) -> i64;
    /// Tín hiệu kế, chờ tối đa `timeout` (`None`: chờ tới khi có tín hiệu hoặc kênh đóng).
    fn next(&mut self, timeout: Option<Duration>) -> Result<Signal, RecvTimeoutError>;
    /// Tín hiệu đang có sẵn trong kênh, không chờ.
    fn ready(&mut self) -> Result<Signal, TryRecvError>;
    /// Quan sát đồng hồ cho một nhịp.
    fn observe(&mut self, recording_enabled: bool) -> Result<Observation, AppError>;
}

/// Kênh và đồng hồ thật của một lần mở kho.
struct Channel<'a> {
    receiver: &'a Receiver<Signal>,
    clock: Clock,
}

impl Pace for Channel<'_> {
    fn now_ms(&mut self) -> i64 {
        self.clock.monotonic_ms()
    }

    fn next(&mut self, timeout: Option<Duration>) -> Result<Signal, RecvTimeoutError> {
        match timeout {
            Some(timeout) => self.receiver.recv_timeout(timeout),
            None => self
                .receiver
                .recv()
                .map_err(|_| RecvTimeoutError::Disconnected),
        }
    }

    fn ready(&mut self) -> Result<Signal, TryRecvError> {
        self.receiver.try_recv()
    }

    fn observe(&mut self, recording_enabled: bool) -> Result<Observation, AppError> {
        self.clock.observe(recording_enabled)
    }
}

pub(super) fn run(vault: &Vault, receiver: &Receiver<Signal>, clock: Clock, timing: Timing) {
    let mut channel = Channel { receiver, clock };
    run_with(vault, &mut channel, timing);
}

/// Vòng của luồng nhật ký trên một nguồn tín hiệu và thời gian; dừng khi đóng kho hoặc kênh đóng.
pub(crate) fn run_with(vault: &Vault, pace: &mut impl Pace, timing: Timing) {
    let Ok(recorder) = SessionRecorder::open(vault) else {
        return;
    };
    let mut worker = Worker {
        recorder,
        timing,
        last: None,
        beat_ms: None,
        recording_enabled: true,
        held: Vec::new(),
        floor: None,
        anchors: Vec::new(),
        active_gaps: Vec::new(),
    };
    let wait_ms = i64::try_from(timing.wait.as_millis()).unwrap_or(i64::MAX);
    // Hạn của nhịp kế tính từ nhịp trước, không từ tín hiệu cuối: tín hiệu đến dày hơn nhịp (lưu khi gõ liên
    // tục) không được hoãn nhịp, vì chỉ nhịp phát hiện ranh giới và khoảng trống giữa hai nhịp là dấu hiệu ngủ
    // máy. Chưa có hạn nào trước `Opened`: mốc mở kho là mốc neo khởi tạo (17 §6.6 bất biến 11 (a)).
    let mut next_tick: Option<i64> = None;
    loop {
        let received = match next_tick {
            Some(deadline) => match u64::try_from(deadline.saturating_sub(pace.now_ms())) {
                Ok(remaining) if remaining > 0 => pace.next(Some(Duration::from_millis(remaining))),
                _ => Err(RecvTimeoutError::Timeout),
            },
            None => pace.next(None),
        };
        match received {
            Ok(signal) => {
                let opens = matches!(signal, Signal::Opened { .. });
                if worker.step(signal) {
                    return;
                }
                if opens && next_tick.is_none() {
                    let start = pace.now_ms();
                    worker.beat_ms = Some(start);
                    next_tick = start.checked_add(wait_ms);
                }
            }
            Err(RecvTimeoutError::Timeout) => {
                // Nhịp đến hạn: rút hết tín hiệu đang có sẵn trước rồi mới quan sát đồng hồ, để nhịp không phát
                // mục nào và không nâng sàn trước một mục sớm hơn đang chờ, cờ ghi của nhịp là cờ sau các tín hiệu
                // đó, và không có nhịp sau `Closed` (bất biến 11 (b), (c)).
                loop {
                    match pace.ready() {
                        Ok(signal) => {
                            if worker.step(signal) {
                                return;
                            }
                        }
                        Err(TryRecvError::Empty) => break,
                        Err(TryRecvError::Disconnected) => return,
                    }
                }
                next_tick = pace.now_ms().checked_add(wait_ms);
                if let Ok(now) = pace.observe(worker.recording_enabled)
                    && worker.step(Signal::Tick { now })
                {
                    return;
                }
            }
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}
