//! Nối bộ ghi phiên N6 vào luồng viết thật (17 §6.6, phiếu P-B12). Bộ ghi chạy ở luồng riêng của
//! mỗi lần mở kho, vì nó mượn `Vault` suốt vòng đời; lệnh chỉ gửi tín hiệu và không chờ ghi.
//! Nhật ký không chặn luồng viết: lỗi đọc cờ, mở hay ghi nhật ký đều bị bỏ qua, lô lỗi được bộ ghi
//! giữ để lần ghi sau thử lại. Hành trình viết (M8) không được đọc ở đây, nên tắt M8 vẫn ghi.
//! Quyết định 07/12 (duyệt #86 C1): chưa có tín hiệu thao tác của editor, nên chỉ ghi phiên sử dụng
//! và khoảng chưa đo; quãng, cụm gõ và dòng đếm là việc của P-B14.

use std::{
    sync::{
        Mutex,
        mpsc::{self, Receiver, RecvTimeoutError, Sender},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

use chrono::{Local, Offset};
use lilikan_core::{
    common::{error::AppError, id::OpId},
    foundation::{
        n1_vault::storage::Vault,
        n2_library::{LibShelfListReq, LibStoryGetReq, lib_shelf_list, lib_story_get},
        n3_editor::{DocTarget, Editor},
        n6_framework::{
            configuration::{
                CfgLocalGetReq, Effective, LocalSettingSource, ScopeSource, ScopeTarget,
                cfg_local_get,
            },
            session_recorder::{Observation, RecordingScope, SessionBoundary, SessionRecorder},
        },
    },
};
use serde_json::Value;

use crate::{default_parameter, state::utc_now_ms};

// Khóa thiết lập ghi nhật ký theo `danh_muc_ma.toml` (`journal.enabled`, chủ n6).
const RECORDING_SETTING: &str = "journal.enabled";

/// Tín hiệu gửi cho luồng nhật ký, mỗi tín hiệu một mốc quan sát.
pub(crate) enum Signal {
    /// Mốc mở kho, kèm các phạm vi đang tắt ghi (17 §6.6 bất biến 3; duyệt #86 C2).
    Opened {
        now: Observation,
        disabled: Vec<RecordingScope>,
    },
    /// Khung chính mở hoặc đổi sang một Doc, kèm phạm vi đang cấp cờ ghi cho Doc đó.
    DocOpened {
        now: Observation,
        setting_scope: Option<RecordingScope>,
    },
    /// Hoạt động có ích: một lần lưu đã tạo revision mới.
    Activity { now: Observation },
    /// Nhịp quan sát `[phien] nhip_quan_sat`, để nhận rảnh, tắt ghi, đổi đồng hồ và ngủ máy.
    Tick { now: Observation },
    /// Đóng kho: khép phiên và khoảng chưa đo tại mốc này rồi dừng luồng.
    Closed { now: Observation },
}

impl Signal {
    fn now(&self) -> Observation {
        match self {
            Self::Opened { now, .. }
            | Self::DocOpened { now, .. }
            | Self::Activity { now }
            | Self::Tick { now }
            | Self::Closed { now } => *now,
        }
    }
}

/// Nhịp quan sát và ngưỡng lệch đồng hồ của bộ ghi, theo `[phien]` của `tham_so_mac_dinh.toml`.
#[derive(Clone, Copy)]
pub(crate) struct Timing {
    pub(crate) tick: Duration,
    pub(crate) boundary_ms: i64,
    /// Thời gian luồng chờ tín hiệu trước khi tự tạo tick; bằng `tick`, trừ bộ thử cần chặn tick thật.
    pub(crate) wait: Duration,
}

impl Timing {
    /// Đọc `nhip_quan_sat` và `lech_ranh_gioi` (giây). Sai khóa trả `internal.bug`.
    pub(crate) fn from_defaults() -> Result<Self, AppError> {
        let seconds = |key| {
            default_parameter("phien", key).and_then(|value| {
                u64::try_from(value).map_err(|error| {
                    AppError::new("internal.bug").with_detail(format!("[phien] {key}: {error}"))
                })
            })
        };
        let tick = seconds("nhip_quan_sat")?;
        let boundary = seconds("lech_ranh_gioi")?;
        Ok(Self {
            tick: Duration::from_secs(tick),
            wait: Duration::from_secs(tick),
            boundary_ms: i64::try_from(boundary.saturating_mul(1000)).unwrap_or(i64::MAX),
        })
    }

    /// `nhip_quan_sat + lech_ranh_gioi` (ms): Δ đơn điệu giữa hai mốc vượt mức này là khoảng trống
    /// của luồng tick.
    fn tick_gap_ms(self) -> i64 {
        i64::try_from(self.tick.as_millis())
            .unwrap_or(i64::MAX)
            .saturating_add(self.boundary_ms)
    }
}

/// Bộ ghi phiên của một lần mở kho. Đóng bằng `close`; bỏ đi mà không đóng thì lần mở sau khép
/// phần còn mở theo dấu vết bền cuối (17 §6.6, bất biến 5).
pub(crate) struct Journal {
    clock: Clock,
    sender: Mutex<Option<Sender<Signal>>>,
    worker: Mutex<Option<JoinHandle<()>>>,
    /// `op_id` của lần lưu cuối đã báo hoạt động, theo từng Doc (duyệt vòng 2 #86 C5). Gửi lại cùng
    /// `op_id` chỉ đến trước mọi mutation khác lên cùng đích (MHT-06), nên giữ một mã mỗi đích là đủ.
    reported: Mutex<Vec<(DocTarget, OpId)>>,
}

impl Journal {
    /// Mở bộ ghi ở luồng riêng và báo mốc mở kho cùng các phạm vi đang tắt ghi. Kho chỉ đọc không
    /// ghi nhật ký.
    pub(crate) fn start(
        editor: &Editor,
        vault: &Vault,
        clock: Clock,
        timing: Timing,
    ) -> Option<Self> {
        if vault.is_read_only() {
            return None;
        }
        let owned = vault.clone();
        let (sender, receiver) = mpsc::channel();
        let worker = thread::Builder::new()
            .name("journal".into())
            .spawn(move || run(&owned, &receiver, clock, timing))
            .ok()?;
        let journal = Self {
            clock,
            sender: Mutex::new(Some(sender)),
            worker: Mutex::new(Some(worker)),
            reported: Mutex::new(Vec::new()),
        };
        if let Ok(now) = clock.observe(true) {
            let disabled = disabled_scopes(editor, vault).unwrap_or_default();
            journal.send(Signal::Opened { now, disabled });
        }
        Some(journal)
    }

    /// Báo khung chính đã mở Doc: đổi Doc (C03-2), và trạng thái cờ của phạm vi cấp cờ để phạm vi
    /// đang tắt có khoảng chưa đo.
    pub(crate) fn doc_opened(&self, editor: &Editor, vault: &Vault, target: DocTarget) {
        if let Ok((recording_enabled, setting_scope)) = recording_setting(editor, vault, target)
            && let Ok(now) = self.clock.observe(recording_enabled)
        {
            self.send(Signal::DocOpened { now, setting_scope });
        }
    }

    /// Báo một lần lưu đã tạo revision mới: hoạt động có ích của phiên sử dụng. Lượt gửi lại cùng
    /// `op_id` (MHT-06) không phải hoạt động mới: mốc hoạt động vẫn là của lượt đã báo.
    pub(crate) fn activity(&self, editor: &Editor, vault: &Vault, target: DocTarget, op_id: OpId) {
        if !self.first_report(target, op_id) {
            return;
        }
        if let Ok((recording_enabled, _)) = recording_setting(editor, vault, target)
            && let Ok(now) = self.clock.observe(recording_enabled)
        {
            self.send(Signal::Activity { now });
        }
    }

    /// Ghi nhận `op_id` cho đích; trả `false` khi `op_id` này đã được báo. Kiểm và ghi trong cùng một
    /// lần giữ khóa, để hai lượt đồng thời của cùng `op_id` chỉ báo một lần.
    fn first_report(&self, target: DocTarget, op_id: OpId) -> bool {
        let Ok(mut reported) = self.reported.lock() else {
            return true;
        };
        match reported.iter_mut().find(|(doc, _)| *doc == target) {
            Some((_, last)) if *last == op_id => false,
            Some((_, last)) => {
                *last = op_id;
                true
            }
            None => {
                reported.push((target, op_id));
                true
            }
        }
    }

    /// Gửi một tín hiệu; luồng đã dừng thì bỏ qua.
    pub(crate) fn send(&self, signal: Signal) {
        if let Ok(sender) = self.sender.lock()
            && let Some(sender) = sender.as_ref()
        {
            let _ = sender.send(signal);
        }
    }

    /// Khép phiên và khoảng chưa đo tại mốc đóng, ghi lô cuối và chờ luồng dừng. Không lấy được mốc
    /// đóng thì vẫn đóng kênh để luồng dừng.
    pub(crate) fn close(&self) {
        if let Ok(now) = self.clock.observe(true) {
            self.send(Signal::Closed { now });
        }
        self.stop();
    }

    fn stop(&self) {
        if let Ok(mut sender) = self.sender.lock() {
            sender.take();
        }
        if let Ok(mut worker) = self.worker.lock()
            && let Some(worker) = worker.take()
        {
            let _ = worker.join();
        }
    }
}

impl Drop for Journal {
    /// Bỏ bộ ghi mà không đóng (đường thoát bất thường, bộ thử): đóng kênh rồi chờ luồng dừng, để
    /// bản `Vault` của luồng được trả trước khi kho được mở lại. Phần còn mở được khép ở lần mở sau.
    fn drop(&mut self) {
        self.stop();
    }
}

struct Worker<'a> {
    recorder: SessionRecorder<'a>,
    timing: Timing,
    /// Mốc quan sát trước, để so ΔUTC với Δ đơn điệu.
    last: Option<Observation>,
    /// Cờ ghi của tín hiệu gần nhất, dùng cho nhịp quan sát và mốc đóng.
    recording_enabled: bool,
}

impl Worker<'_> {
    /// Xử lý một tín hiệu; trả `true` khi đã đóng kho.
    fn handle(&mut self, signal: Signal) -> bool {
        let now = signal.now();
        self.check_boundary(now);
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
                self.recording_enabled = now.recording_enabled;
                if let Some(scope) = setting_scope {
                    self.recorder.observe_recording_setting(now, scope);
                }
                self.recorder.observe_doc_change(now);
            }
            Signal::Activity { now } => {
                self.recording_enabled = now.recording_enabled;
                self.recorder.observe_activity(now);
            }
            Signal::Tick { now } => self.recorder.tick(now),
            Signal::Closed { now } => {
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
        false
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
    /// N6 vẫn đo nó theo đồng hồ đơn điệu.
    fn check_boundary(&mut self, now: Observation) {
        if let Some(previous) = self.last.replace(now) {
            let utc = now.utc_ms.saturating_sub(previous.utc_ms);
            let monotonic = now.monotonic_ms.saturating_sub(previous.monotonic_ms);
            if monotonic > self.timing.tick_gap_ms() {
                self.recorder.close(SessionBoundary::Sleep);
            } else if utc.saturating_sub(monotonic).saturating_abs() > self.timing.boundary_ms {
                self.recorder.close(SessionBoundary::ClockChanged);
            }
        }
    }
}

fn run(vault: &Vault, receiver: &Receiver<Signal>, clock: Clock, timing: Timing) {
    let Ok(recorder) = SessionRecorder::open(vault) else {
        return;
    };
    let mut worker = Worker {
        recorder,
        timing,
        last: None,
        recording_enabled: true,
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

fn enabled(effective: &Effective<Value>) -> Result<bool, AppError> {
    effective.value.as_bool().ok_or_else(|| {
        AppError::new("internal.bug").with_detail("journal.enabled is not a boolean")
    })
}

fn read_setting(vault: &Vault, target: Option<ScopeTarget>) -> Result<Effective<Value>, AppError> {
    cfg_local_get(
        vault,
        CfgLocalGetReq {
            key: RECORDING_SETTING.into(),
            target,
        },
    )
}

/// Các phạm vi đang tắt ghi theo N6: Thư viện nếu giá trị chung tắt, và mọi Truyện, Quyển có lựa
/// chọn riêng là tắt (17 §6.6, quyết định 06/12). Phạm vi chỉ kế thừa giá trị tắt đã nằm trong
/// khoảng của Thư viện.
fn disabled_scopes(editor: &Editor, vault: &Vault) -> Result<Vec<RecordingScope>, AppError> {
    let mut scopes = Vec::new();
    if !enabled(&read_setting(vault, None)?)?
        && let Some(library) = editor.library_scope()?
    {
        scopes.push(RecordingScope::Library(library));
    }
    let explicitly_off = |target, level| -> Result<bool, AppError> {
        let effective = read_setting(vault, Some(target))?;
        Ok(effective.source == ScopeSource::Local(level) && !enabled(&effective)?)
    };
    let mut offset = 0;
    loop {
        let page = lib_shelf_list(
            vault,
            LibShelfListReq {
                offset: Some(offset),
                ..LibShelfListReq::default()
            },
        )?;
        if page.stories.is_empty() {
            break;
        }
        offset += i64::try_from(page.stories.len()).unwrap_or(i64::MAX);
        for story in page.stories {
            let story_id = story.story_id;
            if explicitly_off(ScopeTarget::Story(story_id), LocalSettingSource::Story)? {
                scopes.push(RecordingScope::Story(story_id));
            }
            for volume in lib_story_get(vault, LibStoryGetReq { story_id })?.volumes {
                let volume_id = volume.volume_id;
                if explicitly_off(ScopeTarget::Volume(volume_id), LocalSettingSource::Volume)? {
                    scopes.push(RecordingScope::Volume(volume_id));
                }
            }
        }
        if offset >= page.total_stories {
            break;
        }
    }
    Ok(scopes)
}

/// Giá trị `journal.enabled` hiệu lực tại Doc (Quyển, rồi Truyện, rồi Thư viện, rồi mặc định) và
/// phạm vi đang cấp giá trị đó, theo N6 (17 §6.6, quyết định 06/12).
fn recording_setting(
    editor: &Editor,
    vault: &Vault,
    target: DocTarget,
) -> Result<(bool, Option<RecordingScope>), AppError> {
    let scope = editor.doc_scope(target)?;
    let setting_target = scope
        .volume_id
        .map(ScopeTarget::Volume)
        .or(scope.story_id.map(ScopeTarget::Story))
        .or(scope.library_id.map(ScopeTarget::Library));
    let effective = read_setting(vault, setting_target)?;
    let setting_scope = match effective.source {
        ScopeSource::Local(LocalSettingSource::Volume) => {
            scope.volume_id.map(RecordingScope::Volume)
        }
        ScopeSource::Local(LocalSettingSource::Story) => scope.story_id.map(RecordingScope::Story),
        ScopeSource::Local(LocalSettingSource::Library | LocalSettingSource::Default) => {
            scope.library_id.map(RecordingScope::Library)
        }
        _ => None,
    };
    Ok((enabled(&effective)?, setting_scope))
}

/// Đồng hồ của các tín hiệu trong một tiến trình: mốc UTC, độ lệch múi giờ lúc ghi và đồng hồ đơn
/// điệu chung một gốc (MHT-04).
#[derive(Clone, Copy)]
pub(crate) struct Clock {
    origin: Instant,
}

impl Clock {
    pub(crate) fn new() -> Self {
        Self {
            origin: Instant::now(),
        }
    }

    pub(crate) fn observe(&self, recording_enabled: bool) -> Result<Observation, AppError> {
        let monotonic_ms = i64::try_from(self.origin.elapsed().as_millis())
            .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?;
        Ok(Observation {
            utc_ms: utc_now_ms()?,
            tz_offset_min: Local::now().offset().fix().local_minus_utc() / 60,
            monotonic_ms,
            recording_enabled,
        })
    }
}
