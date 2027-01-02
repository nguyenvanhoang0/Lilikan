//! Bộ ghi chẩn đoán tùy chọn của N6, tách khỏi giao dịch nghiệp vụ.

use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Weak};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crossbeam_channel::{Sender, bounded};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::common::{
    error::{AppError, ERROR_CODES},
    id::OpId,
};

mod storage;

#[cfg(test)]
mod tests;

#[cfg(test)]
mod recovery_tests;

static STARTED: AtomicBool = AtomicBool::new(false);

macro_rules! codes {
    ($(#[$meta:meta])* $name:ident { $($(#[$variant_meta:meta])* $variant:ident => $code:literal),+ $(,)? }) => {
        $(#[$meta])*
        pub enum $name {
            $($(#[$variant_meta])* #[serde(rename = $code)] $variant),+
        }
        impl $name {
            fn code(self) -> &'static str {
                match self {
                    $(Self::$variant => $code),+
                }
            }
            #[cfg(test)]
            const CODES: &'static [&'static str] = &[$($code),+];
        }
    };
}

codes! {
    /// Loại khởi chạy do tiến trình chính xác định.
    #[derive(Clone, Copy, Debug, Deserialize, Serialize)]
    RunKind {
        Cold => "cold",
        Warm => "warm",
        AfterSleep => "after_sleep",
    }
}

codes! {
    /// Kết cục chỉ ghi khi có tín hiệu đáng tin cậy.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
    #[ts(export)]
    RunOutcome {
        Clean => "clean",
        Crash => "crash",
        ForcedClose => "forced_close",
        Unknown => "unknown",
    }
}

/// Thư mục con chỉ chứa phần chẩn đoán trong vùng dữ liệu của ứng dụng. Tách khỏi bản làm việc của các kho để
/// nút «Mở thư mục báo lỗi» không đưa tác giả tới đó (P-F28). Tệp cũ ở gốc để yên.
pub fn report_directory(data_directory: &Path) -> PathBuf {
    data_directory.join("diagnostics")
}

/// Đọc kết cục lần chạy mới nhất trước khi bộ ghi bắt đầu lượt hiện tại (P-B16).
/// `None` khi chưa có lượt. Dòng chưa có kết cục tương ứng với `unknown` của P-C10.
pub fn previous_run_outcome(directory: &Path) -> Result<Option<RunOutcome>, AppError> {
    storage::previous_run_outcome(directory)
}

/// Một lần lưu, sao lưu, phục hồi không xong, hay giao diện phải mở lại, mà máy này đã ghi. Chỉ có mã và giờ,
/// không có tên, chữ của truyện hay đường dẫn, để tác giả gửi đi được (P-F88, ca 20; P-U02).
#[derive(Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct DiagFailureLine {
    pub kind: SampleKind,
    /// Mã ở `loi.toml`; loại `ui_recovery` thì là mã `ui_recovery_result` ở `danh_muc_ma.toml`.
    pub code: String,
    /// Từ lúc bắt đầu tới lúc hết hoặc tới lượt lỗi cuối; `ui_recovery` không đo nên là 0.
    #[ts(type = "number")]
    pub duration_ms: i64,
    #[ts(type = "number")]
    pub recorded_utc_ms: i64,
}

/// Các dòng lỗi còn trong hạn giữ `giu_chan_doan`, cũ trước. Chỉ đọc, và không cần kho nào đang mở. Rỗng khi máy
/// chưa ghi dòng nào.
pub fn failure_lines(directory: &Path) -> Result<Vec<DiagFailureLine>, AppError> {
    storage::failure_lines(directory, utc_now_ms())
}

/// Một lượt mở app không đóng êm (P-U02). Chỉ biết giờ bắt đầu, không biết app tắt lúc nào.
#[derive(Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct DiagRunLine {
    pub outcome: RunOutcome,
    #[ts(type = "number")]
    pub started_utc_ms: i64,
}

/// Các lượt mở không đóng êm còn trong hạn giữ `giu_chan_doan`, cũ trước. Lượt đang chạy
/// chưa có kết cục nên không kể.
pub fn abnormal_runs(directory: &Path) -> Result<Vec<DiagRunLine>, AppError> {
    storage::abnormal_runs(directory, utc_now_ms())
}

codes! {
    /// Các mốc HP-01, dùng chung cho mọi cửa sổ trong tiến trình.
    #[derive(Clone, Copy, Debug, Deserialize, Serialize, TS)]
    #[ts(export)]
    ReadyMark {
        FirstWindow => "first_window",
        LibraryReady => "library_ready",
        ResumeEditable => "resume_editable",
    }
}

codes! {
    /// Kết quả SD-02 đã đối chiếu tại luồng Viết tiếp.
    #[derive(Clone, Copy, Debug, Deserialize, Serialize, TS)]
    #[ts(export)]
    ResumeResult {
        MissingContext => "missing_context",
        FallbackDoc => "fallback_doc",
        OpenFailed => "open_failed",
        WrongDoc => "wrong_doc",
        RightDocNoAnchor => "right_doc_no_anchor",
        RightDocDefaultPosition => "right_doc_default_position",
        RightDocWrongPosition => "right_doc_wrong_position",
        RightDocRightPosition => "right_doc_right_position",
    }
}

codes! {
    /// Đường mở của lượt Viết tiếp đã được bên gọi phân loại.
    #[derive(Clone, Copy, Debug, Deserialize, Serialize, TS)]
    ResumeEntry {
        Automatic => "automatic",
        Manual => "manual",
    }
}

codes! {
    /// Loại của mẫu chỉ gồm một mã, một khoảng thời gian và mốc lịch (P-G26, P-G41). Thêm loại mới thì
    /// thêm khóa `<loại>_kind` ở `danh_muc_ma.toml [diagnostics]`.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
    #[ts(export)]
    SampleKind {
        SearchIndex => "search_index",
        /// Đợt lỗi lưu của một bài đã qua: khoảng thời gian từ lượt lỗi đầu tới lượt lưu được.
        SaveRecovered => "save_recovered",
        /// Đợt lỗi lưu chưa qua khi đóng kho: khoảng thời gian từ lượt lỗi đầu tới lượt lỗi cuối.
        SaveUnrecovered => "save_unrecovered",
        BackupFailed => "backup_failed",
        RestoreFailed => "restore_failed",
        /// Giao diện phải tự mở lại; không có khoảng thời gian (P-G42).
        UiRecovery => "ui_recovery",
        /// Mốc cũ hỏng mà lượt mở Viết tiếp đã bỏ qua (P-G40).
        DamagedRevision => "damaged_revision",
    }
}

codes! {
    /// Lý do giao diện phải mở lại hoặc phải hiện màn báo (P-G42).
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
    UiRecovery {
        /// Trang không dựng được và đang hiện màn báo.
        StartupFailed => "startup_failed",
        /// Trang treo quá hạn nên adapter tự tải lại.
        UnresponsiveReload => "unresponsive_reload",
        /// Tiến trình của trang sập nên trang được mở lại (P-U02).
        CrashReload => "crash_reload",
    }
}

/// Mã `loi.toml` khi WebView2 của máy không nhận tùy chọn giữ bản chụp lúc sập ở lại máy (P-G42).
const CRASH_REPORT_OPTION_REJECTED: &str = "contract.version";

/// Bản tóm tắt SD-02 sau khi bên gọi ghép các mốc của một lượt Viết tiếp.
#[derive(Debug, Deserialize, Serialize, TS)]
pub struct ResumeSample {
    #[ts(inline)]
    pub entry: ResumeEntry,
    pub requested_utc_ms: i64,
    pub editable_ms: Option<i64>,
    pub first_useful_ms: Option<i64>,
    pub result: ResumeResult,
}

/// Báo mốc sẵn sàng hoặc kết quả đã phân loại của một lượt Viết tiếp.
#[derive(Debug, Deserialize, Serialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum DiagObservation {
    Ready {
        mark: ReadyMark,
    },
    Resume {
        #[serde(flatten)]
        sample: ResumeSample,
    },
    /// Phần khởi động của trang không dựng được giao diện (P-G42).
    StartupFailed,
}

/// Yêu cầu cfg_diag_mark. Mỗi lượt Viết tiếp dùng một op_id ngẫu nhiên riêng, giữ nguyên khi gửi lại.
/// SD-02 nhận mốc yêu cầu UTC và thời lượng đơn điệu từ yêu cầu tới mỗi mốc.
/// Đích và nội dung nghiệp vụ nằm ở luồng gọi.
#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export)]
pub struct CfgDiagMarkReq {
    pub op_id: OpId,
    pub observation: DiagObservation,
}

/// accepted cho biết yêu cầu này đã vào hàng đợi, chưa bảo đảm ghi xuống đĩa.
#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export)]
pub struct CfgDiagMarkRes {
    pub accepted: bool,
}

#[derive(Clone, Copy)]
struct Stamp {
    utc_ms: i64,
    elapsed_ms: i64,
}

impl Stamp {
    fn now(start: Instant) -> Self {
        Self {
            utc_ms: utc_now_ms(),
            elapsed_ms: millis(start.elapsed().as_millis()),
        }
    }
}

fn utc_now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| millis(duration.as_millis()))
}

fn millis(value: u128) -> i64 {
    i64::try_from(value).unwrap_or(i64::MAX)
}

struct RunStart {
    kind: RunKind,
    app_version: &'static str,
    started: Stamp,
}

enum Event {
    Ready(ReadyMark, Stamp),
    Resume(OpId, ResumeSample),
    Coded(CodedSample),
    Finished(RunOutcome, Option<Sender<()>>),
}

/// Mẫu chỉ có mã trong danh mục, thời lượng và mốc lịch.
struct CodedSample {
    id: OpId,
    kind: SampleKind,
    code: &'static str,
    value_ms: Option<i64>,
    utc_ms: i64,
}

/// Mã kết quả khi luồng chỉ mục đóng quá hạn (danh_muc_ma.toml `[diagnostics]`).
const SEARCH_CLOSE_SLOW: &str = "close_slow";

/// Mã của `loi.toml` ứng với `code`. Mã lạ thành `internal.bug` để chữ ngoài danh mục không bao giờ
/// vào nhật ký.
fn known_code(code: &str) -> &'static str {
    ERROR_CODES
        .iter()
        .find(|(known, _)| *known == code)
        .map_or("internal.bug", |(known, _)| known)
}

/// Tay cầm chung để adapter và việc nền báo lỗi (P-G41). Chỉ giữ tham chiếu yếu tới hàng đợi, nên
/// một phiên kho còn sống không làm `Recorder::shutdown` phải chờ. Không có bộ ghi, bộ ghi đã đóng,
/// đã tắt ghi hoặc hàng đợi đầy thì bỏ mẫu mà không bật cờ thiếu ghi nhận của HP-01.
#[derive(Clone, Default)]
pub struct SampleReporter {
    sender: Weak<Sender<Event>>,
    enabled: Arc<AtomicBool>,
}

impl SampleReporter {
    /// Ghi một lỗi kéo dài từ `started` tới `ended`; dòng mang giờ của `ended`, kể cả khi báo muộn hơn.
    /// Không chờ. Tác giả tự hủy (`op.cancelled`) không phải lỗi nên không ghi.
    pub fn failed(&self, kind: SampleKind, code: &str, started: Instant, ended: Instant) {
        if code == "op.cancelled" {
            return;
        }
        let elapsed = millis(ended.saturating_duration_since(started).as_millis());
        let utc_ms = utc_now_ms().saturating_sub(millis(ended.elapsed().as_millis()));
        self.send(kind, known_code(code), Some(elapsed), utc_ms);
    }

    /// Ghi một lượt giao diện phải mở lại (P-G42, P-U02).
    pub fn ui_recovery(&self, reason: UiRecovery) {
        self.send(SampleKind::UiRecovery, reason.code(), None, utc_now_ms());
    }

    /// Ghi rằng WebView2 của máy không nhận tùy chọn giữ bản chụp lúc sập ở lại máy (P-G42).
    pub fn crash_report_option_rejected(&self) {
        self.send(
            SampleKind::UiRecovery,
            CRASH_REPORT_OPTION_REJECTED,
            None,
            utc_now_ms(),
        );
    }

    fn send(&self, kind: SampleKind, code: &'static str, value_ms: Option<i64>, utc_ms: i64) {
        if self.enabled.load(Ordering::Relaxed)
            && let Some(sender) = self.sender.upgrade()
        {
            let _ = sender.try_send(Event::Coded(CodedSample {
                id: OpId::new(),
                kind,
                code,
                value_ms,
                utc_ms,
            }));
        }
    }
}

/// Tay cầm để việc nền của chỉ mục tìm báo lỗi (P-G26).
#[derive(Clone, Default)]
pub struct SearchIndexReporter(SampleReporter);

impl SearchIndexReporter {
    /// Ghi một lượt chỉ mục lỗi theo mã của `loi.toml`.
    pub fn failed(&self, code: &str) {
        self.send(known_code(code), None);
    }

    /// Ghi lượt đóng luồng chỉ mục quá hạn, kèm thời gian từ lúc hủy tới lúc luồng nhả kho.
    pub fn close_slow(&self, elapsed: Duration) {
        self.send(SEARCH_CLOSE_SLOW, Some(millis(elapsed.as_millis())));
    }

    fn send(&self, code: &'static str, value_ms: Option<i64>) {
        self.0
            .send(SampleKind::SearchIndex, code, value_ms, utc_now_ms());
    }
}

/// Điểm đồng bộ của luồng ghi để ca tích hợp giữ hàng đợi hoặc giao dịch thật.
#[doc(hidden)]
pub enum RecorderCheckpoint {
    BeforeReceive,
    /// Đã lấy sự kiện đầu của lô khỏi hàng đợi, chưa dọn WAL.
    BatchReceived,
    /// Đã dọn WAL, sắp gọi `BEGIN IMMEDIATE` của lô.
    BeforeBegin,
    BeforeOutcomeCommit,
}

/// Bộ ghi dùng chung cho tiến trình. Lệnh báo mốc chỉ đẩy vào hàng đợi bộ nhớ.
pub struct Recorder {
    start: Instant,
    enabled: Arc<AtomicBool>,
    marks: [AtomicBool; 3],
    finished: AtomicBool,
    missing: Arc<AtomicBool>,
    // Chỉ `Recorder` giữ tham chiếu mạnh lâu dài; các tay cầm giữ tham chiếu yếu.
    sender: Option<Arc<Sender<Event>>>,
    worker: Option<JoinHandle<()>>,
}

impl Recorder {
    /// Mở bộ ghi một lần tại tiến trình chính, với mốc đơn điệu do adapter cấp.
    /// Nếu tắt ghi nhận hoặc mở kho thất bại, luồng nghiệp vụ vẫn tiếp tục.
    pub fn start(
        directory: &Path,
        start: Instant,
        enabled: bool,
        kind: RunKind,
        app_version: &'static str,
        queue_capacity: NonZeroUsize,
    ) -> Option<Self> {
        Self::start_with_checkpoints(
            directory,
            start,
            enabled,
            kind,
            app_version,
            queue_capacity,
            |_| {},
        )
    }

    /// Dùng cùng luồng ghi như `start`, với các điểm đồng bộ cho ca tích hợp adapter.
    #[doc(hidden)]
    pub fn start_with_checkpoints(
        directory: &Path,
        start: Instant,
        enabled: bool,
        kind: RunKind,
        app_version: &'static str,
        queue_capacity: NonZeroUsize,
        observe: impl FnMut(RecorderCheckpoint) + Send + 'static,
    ) -> Option<Self> {
        if STARTED.swap(true, Ordering::Relaxed) {
            return None;
        }
        Some(Self::open(
            directory,
            start,
            enabled,
            kind,
            app_version,
            queue_capacity,
            observe,
        ))
    }

    fn open(
        directory: &Path,
        start: Instant,
        enabled: bool,
        kind: RunKind,
        app_version: &'static str,
        queue_capacity: NonZeroUsize,
        observe: impl FnMut(RecorderCheckpoint) + Send + 'static,
    ) -> Self {
        Self::open_with_start(
            directory,
            start,
            enabled,
            RunStart {
                kind,
                app_version,
                started: Stamp::now(start),
            },
            queue_capacity,
            observe,
        )
    }

    fn open_with_start(
        directory: &Path,
        start: Instant,
        enabled: bool,
        run: RunStart,
        queue_capacity: NonZeroUsize,
        observe: impl FnMut(RecorderCheckpoint) + Send + 'static,
    ) -> Self {
        let missing = Arc::new(AtomicBool::new(false));
        let mut recorder = Self {
            start,
            enabled: Arc::new(AtomicBool::new(enabled)),
            marks: Default::default(),
            finished: AtomicBool::new(false),
            missing: Arc::clone(&missing),
            sender: None,
            worker: None,
        };
        let directory = directory.to_path_buf();
        let (sender, receiver) = bounded(queue_capacity.get());
        if let Ok(worker) = thread::Builder::new().spawn(move || {
            if storage::record(
                &directory,
                run,
                enabled,
                receiver,
                &missing,
                queue_capacity,
                observe,
            )
            .is_err()
            {
                missing.store(true, Ordering::Relaxed);
            }
        }) {
            recorder.sender = Some(Arc::new(sender));
            recorder.worker = Some(worker);
        } else {
            recorder.missing.store(true, Ordering::Relaxed);
        }
        recorder
    }

    /// Đổi tùy chọn cho yêu cầu mới; các mẫu đã nhận vẫn được ghi.
    pub fn set_enabled(&self, enabled: bool) {
        self.enabled.store(enabled, Ordering::Relaxed);
    }

    /// Cấp tay cầm báo lỗi; giữ được qua lúc bộ ghi đóng.
    pub fn sample_reporter(&self) -> SampleReporter {
        SampleReporter {
            sender: self.sender.as_ref().map(Arc::downgrade).unwrap_or_default(),
            enabled: Arc::clone(&self.enabled),
        }
    }

    /// Cấp tay cầm báo lỗi chỉ mục tìm; giữ được qua lúc bộ ghi đóng.
    pub fn search_index_reporter(&self) -> SearchIndexReporter {
        SearchIndexReporter(self.sample_reporter())
    }

    /// Ghi mã lỗi của một mốc cũ hỏng mà lượt mở đã bỏ qua (P-G40).
    pub fn damaged_revision(&self, code: &str) {
        self.sample_reporter().send(
            SampleKind::DamagedRevision,
            known_code(code),
            None,
            utc_now_ms(),
        );
    }

    /// Xử lý cfg_diag_mark. Từ chối thời lượng âm trước khi đưa vào hàng đợi.
    /// Bỏ mẫu nếu hàng đợi đầy hoặc kho đã ngừng, không trả lỗi kho qua IPC.
    pub fn cfg_diag_mark(&self, req: CfgDiagMarkReq) -> Result<CfgDiagMarkRes, AppError> {
        let Some(sender) = self
            .sender
            .as_ref()
            .filter(|_| self.enabled.load(Ordering::Relaxed))
        else {
            return Ok(CfgDiagMarkRes { accepted: false });
        };
        let event = match req.observation {
            DiagObservation::Ready { mark } => {
                if self.marks[mark as usize].swap(true, Ordering::Relaxed) {
                    return Ok(CfgDiagMarkRes { accepted: false });
                }
                Event::Ready(mark, Stamp::now(self.start))
            }
            DiagObservation::Resume { sample } => {
                if [sample.editable_ms, sample.first_useful_ms]
                    .into_iter()
                    .flatten()
                    .any(|duration| duration < 0)
                {
                    return Ok(CfgDiagMarkRes { accepted: false });
                }
                Event::Resume(req.op_id, sample)
            }
            DiagObservation::StartupFailed => {
                // Mất mẫu này không làm thiếu số đo mở app, nên không bật cờ của HP-01.
                let event = Event::Coded(CodedSample {
                    id: req.op_id,
                    kind: SampleKind::UiRecovery,
                    code: UiRecovery::StartupFailed.code(),
                    value_ms: None,
                    utc_ms: utc_now_ms(),
                });
                let accepted = sender.try_send(event).is_ok();
                return Ok(CfgDiagMarkRes { accepted });
            }
        };
        let accepted = self.enqueue(sender, event);
        Ok(CfgDiagMarkRes { accepted })
    }

    /// Chốt kết cục đã quan sát, tối đa một lần.
    pub fn finish(&self, outcome: RunOutcome) {
        if let Some(sender) = &self.sender
            && self.enabled.load(Ordering::Relaxed)
            && !self.finished.swap(true, Ordering::Relaxed)
        {
            self.enqueue(sender, Event::Finished(outcome, None));
        }
    }

    /// Ghi kết cục trong một hạn chung cho cả hàng đợi và xác nhận sau commit (P-B16).
    /// Chỉ gọi khi thoát dự phòng, sau sập hoặc khi Windows sắp tắt (P-U02). Trả `false` khi hết hạn hoặc không có bộ ghi.
    pub fn finish_before(&self, outcome: RunOutcome, deadline: Instant) -> bool {
        let Some(sender) = self.sender.as_ref() else {
            return false;
        };
        if !self.enabled.load(Ordering::Relaxed) || self.finished.swap(true, Ordering::Relaxed) {
            return false;
        }
        let (receipt, completion) = bounded(1);
        let confirmed = Instant::now() < deadline
            && sender
                .send_deadline(Event::Finished(outcome, Some(receipt)), deadline)
                .is_ok()
            && completion.recv_deadline(deadline).is_ok();
        if !confirmed {
            self.missing.store(true, Ordering::Relaxed);
        }
        confirmed
    }

    fn enqueue(&self, sender: &Sender<Event>, event: Event) -> bool {
        if sender.try_send(event).is_ok() {
            return true;
        }
        self.missing.store(true, Ordering::Relaxed);
        false
    }

    /// Cho biết tiến trình đã gặp khoảng thiếu ghi nhận.
    pub fn has_missing_observations(&self) -> bool {
        self.missing.load(Ordering::Relaxed)
    }

    /// Chờ lô cuối khi tiến trình đóng. Chỉ gọi ngoài luồng viết.
    pub fn shutdown(mut self) {
        self.sender.take();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}
