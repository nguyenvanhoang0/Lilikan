//! Bộ ghi chẩn đoán tùy chọn của N6, tách khỏi giao dịch nghiệp vụ.

use std::num::NonZeroUsize;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, SyncSender};
use std::thread::{self, JoinHandle};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::common::{error::AppError, id::OpId};

mod storage;

#[cfg(test)]
mod tests;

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
    #[derive(Clone, Copy, Debug, Deserialize, Serialize)]
    RunOutcome {
        Clean => "clean",
        Crash => "crash",
        ForcedClose => "forced_close",
        Unknown => "unknown",
    }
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

/// Báo mốc sẵn sàng hoặc kết quả đã phân loại của một lượt Viết tiếp.
#[derive(Debug, Deserialize, Serialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum DiagObservation {
    Ready { mark: ReadyMark },
    Resume { result: ResumeResult },
}

/// Yêu cầu cfg_diag_mark. Mỗi lượt Viết tiếp dùng một op_id ngẫu nhiên riêng, giữ nguyên khi gửi lại.
/// Chỉ nhận mã quan sát; đích và nội dung nghiệp vụ nằm ở luồng gọi.
#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export)]
pub struct DiagMarkReq {
    pub op_id: OpId,
    pub observation: DiagObservation,
}

/// Kết quả nhận yêu cầu báo mốc. Mẫu đã nhận có thể chưa ghi xuống đĩa.
#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export)]
pub struct DiagMarkRes {
    pub accepted: bool,
}

#[derive(Clone, Copy)]
struct Stamp {
    utc_ms: i64,
    elapsed_ms: i64,
}

impl Stamp {
    fn now(start: Instant) -> Self {
        let utc_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |duration| millis(duration.as_millis()));
        Self {
            utc_ms,
            elapsed_ms: millis(start.elapsed().as_millis()),
        }
    }
}

fn millis(value: u128) -> i64 {
    i64::try_from(value).unwrap_or(i64::MAX)
}

enum Event {
    Ready(ReadyMark, Stamp),
    Resume(OpId, ResumeResult, Stamp),
    Finished(RunOutcome),
}

/// Bộ ghi dùng chung cho tiến trình. Lệnh báo mốc chỉ đẩy vào hàng đợi bộ nhớ.
pub struct Recorder {
    start: Instant,
    marks: [AtomicBool; 3],
    finished: AtomicBool,
    missing: Arc<AtomicBool>,
    sender: Option<SyncSender<Event>>,
    worker: Option<JoinHandle<()>>,
}

impl Recorder {
    /// Mở bộ ghi một lần tại tiến trình chính, trước khi tạo cửa sổ.
    /// Nếu tắt ghi nhận hoặc mở kho thất bại, luồng nghiệp vụ vẫn tiếp tục.
    pub fn start(
        directory: &Path,
        enabled: bool,
        kind: RunKind,
        app_version: &'static str,
        queue_capacity: NonZeroUsize,
    ) -> Option<Self> {
        if STARTED.swap(true, Ordering::Relaxed) {
            return None;
        }
        Some(Self::open(
            directory,
            enabled,
            kind,
            app_version,
            queue_capacity,
        ))
    }

    fn open(
        directory: &Path,
        enabled: bool,
        kind: RunKind,
        app_version: &'static str,
        queue_capacity: NonZeroUsize,
    ) -> Self {
        let start = Instant::now();
        let started = Stamp::now(start);
        let missing = Arc::new(AtomicBool::new(false));
        let mut recorder = Self {
            start,
            marks: Default::default(),
            finished: AtomicBool::new(false),
            missing: Arc::clone(&missing),
            sender: None,
            worker: None,
        };
        if enabled {
            let directory = directory.to_path_buf();
            let (sender, receiver) = mpsc::sync_channel(queue_capacity.get());
            if let Ok(worker) = thread::Builder::new().spawn(move || {
                if storage::record(
                    &directory,
                    kind,
                    app_version,
                    started,
                    receiver,
                    &missing,
                    queue_capacity,
                )
                .is_err()
                {
                    missing.store(true, Ordering::Relaxed);
                }
            }) {
                recorder.sender = Some(sender);
                recorder.worker = Some(worker);
            } else {
                recorder.missing.store(true, Ordering::Relaxed);
            }
        }
        recorder
    }

    /// Xử lý cfg_diag_mark. Bỏ mẫu nếu hàng đợi đầy hoặc kho đã ngừng, không trả lỗi kho qua IPC.
    pub fn cfg_diag_mark(&self, req: DiagMarkReq) -> Result<DiagMarkRes, AppError> {
        let Some(sender) = &self.sender else {
            return Ok(DiagMarkRes { accepted: false });
        };
        let stamp = Stamp::now(self.start);
        let event = match req.observation {
            DiagObservation::Ready { mark } => {
                if self.marks[mark as usize].swap(true, Ordering::Relaxed) {
                    return Ok(DiagMarkRes {
                        accepted: !self.missing.load(Ordering::Relaxed),
                    });
                }
                Event::Ready(mark, stamp)
            }
            DiagObservation::Resume { result } => Event::Resume(req.op_id, result, stamp),
        };
        let accepted = self.enqueue(sender, event);
        Ok(DiagMarkRes { accepted })
    }

    /// Chốt kết cục đã quan sát, tối đa một lần.
    pub fn finish(&self, outcome: RunOutcome) {
        if let Some(sender) = &self.sender
            && !self.finished.swap(true, Ordering::Relaxed)
        {
            self.enqueue(sender, Event::Finished(outcome));
        }
    }

    fn enqueue(&self, sender: &SyncSender<Event>, event: Event) -> bool {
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
