//! Một luồng nhận tín hiệu sau commit của phiên, nghỉ mà không giữ kho.

use crate::{default_parameter, state::utc_now_ms};
use lilikan_core::{
    common::error::AppError,
    foundation::{
        n1_vault::storage::Vault,
        n5_search::{SearchIndex, SearchProjectors, run_search_index},
    },
    modules::{m01_idea::IdeaSearchProjector, m02_wiki::search::WikiSearchProjector},
};
use std::{
    io::Write,
    num::NonZeroU32,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, SyncSender},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

use super::indexing::Health;

#[cfg(test)]
#[derive(Default)]
pub(crate) struct Probe {
    pub(crate) attempted: std::sync::atomic::AtomicUsize,
    pub(crate) sent: std::sync::atomic::AtomicUsize,
    pub(crate) completed: std::sync::atomic::AtomicUsize,
}

pub(crate) struct SearchWorker {
    #[cfg(test)]
    pub(crate) probe: Arc<Probe>,
    wake: Option<SyncSender<Vault>>,
    health: Arc<Health>,
    task: Option<JoinHandle<()>>,
    cancel: Arc<AtomicBool>,
    finished: Receiver<Instant>,
    timeout: Duration,
    #[cfg(test)]
    closing: Option<mpsc::Sender<Instant>>,
    #[cfg(test)]
    diagnostic: Arc<std::sync::OnceLock<String>>,
}

impl SearchWorker {
    /// Không gắn nơi nhận báo commit: `Indexing` giữ ô duy nhất đó của kho.
    pub(super) fn start(
        vault: &Vault,
        health: Arc<Health>,
        #[cfg(test)] refuse_thread: &AtomicBool,
    ) -> Result<Self, AppError> {
        // N5 chốt sổ theo kho. Gắn đủ nguồn trước khi công bố phiên cho các lệnh IPC.
        match SearchIndex::for_vault(vault) {
            Err(error) if error.code == "conflict.state" => {
                let mut sources = SearchProjectors::default();
                sources.register(IdeaSearchProjector)?;
                sources.register(WikiSearchProjector)?;
                SearchIndex::bind(vault, sources).or_else(|_| SearchIndex::for_vault(vault))?;
            }
            other => {
                other?;
            }
        }
        let limit = u32::try_from(default_parameter("tim", "lo_cap_nhat_chi_muc")?)
            .ok()
            .and_then(NonZeroU32::new)
            .ok_or_else(|| AppError::new("internal.bug"))?;
        let timeout = Duration::from_millis(
            default_parameter("tim", "cho_dong_worker_tim")?
                .try_into()
                .map_err(|_| AppError::new("internal.bug"))?,
        );
        // Một tín hiệu chờ là đủ vì N5 tự chạy tới đầu sự kiện.
        let (wake, pending) = mpsc::sync_channel(1);
        let (done, finished) = mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        let stopped = cancel.clone();
        let outcome = health.clone();
        #[cfg(test)]
        let diagnostic = Arc::new(std::sync::OnceLock::new());
        #[cfg(test)]
        let recorded = diagnostic.clone();
        #[cfg(test)]
        let probe = Arc::new(Probe::default());
        #[cfg(test)]
        let observed = probe.clone();
        let builder = thread::Builder::new().name("search-index".into());
        // Ngăn xếp lớn hơn không gian địa chỉ: hệ điều hành trả lỗi thật ở `spawn`.
        #[cfg(test)]
        let builder = if refuse_thread.load(Ordering::Acquire) {
            builder.stack_size(1 << 60)
        } else {
            builder
        };
        let task = builder
            .spawn(move || {
                while let Ok(vault) = pending.recv() {
                    if stopped.load(Ordering::Acquire) {
                        break;
                    }
                    let result = catch_up(&vault, &stopped, limit);
                    drop(vault);
                    match result {
                        Ok(()) => outcome.caught_up(),
                        Err(error) if error.code == "op.cancelled" => {}
                        Err(error) => {
                            // Chỉ ghi mã lỗi, tránh đưa văn bản hoặc đường dẫn kho vào nhật ký.
                            outcome.failed(&error.code);
                            let line = format!("Search index update failed: {}", error.code);
                            let _ = writeln!(std::io::stderr().lock(), "{line}");
                            #[cfg(test)]
                            let _ = recorded.set(line);
                        }
                    }
                    #[cfg(test)]
                    observed.completed.fetch_add(1, Ordering::Release);
                }
                drop(pending);
                let _ = done.send(Instant::now());
            })
            .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?;
        Ok(Self {
            #[cfg(test)]
            probe,
            wake: Some(wake),
            health,
            task: Some(task),
            cancel,
            finished,
            timeout,
            #[cfg(test)]
            closing: None,
            #[cfg(test)]
            diagnostic,
        })
    }

    /// Đánh thức luồng mà không chờ. Đã có tín hiệu đang đợi thì lượt đó gồm cả commit này.
    pub(super) fn request(&self, vault: &Vault) {
        #[cfg(test)]
        self.probe.attempted.fetch_add(1, Ordering::Release);
        if let Some(wake) = &self.wake
            && wake.try_send(vault.clone()).is_ok()
        {
            #[cfg(test)]
            self.probe.sent.fetch_add(1, Ordering::Release);
        }
    }

    #[cfg(test)]
    pub(crate) fn diagnostic(&self) -> Option<String> {
        self.diagnostic.get().cloned()
    }

    #[cfg(test)]
    pub(crate) fn cancellation(&self) -> Arc<AtomicBool> {
        self.cancel.clone()
    }

    #[cfg(test)]
    pub(crate) fn observe_close(&mut self) -> Receiver<Instant> {
        let (notify, observed) = mpsc::channel();
        self.closing = Some(notify);
        observed
    }

    /// Hủy ngay để nhật ký có thể khép phiên trong lúc lô Index dừng.
    pub(super) fn begin_close(&mut self) -> Instant {
        let start = Instant::now();
        self.cancel.store(true, Ordering::Release);
        drop(self.wake.take());
        #[cfg(test)]
        if let Some(notify) = &self.closing {
            let _ = notify.send(start);
        }
        start
    }

    pub(crate) fn close(&mut self, start: Instant) {
        let Some(task) = self.task.take() else { return };
        // Phiên vừa đóng xong nhật ký. Ghi mốc này riêng với lúc join và nhả khóa N1.
        #[cfg(test)]
        if let Some(notify) = &self.closing {
            let _ = notify.send(Instant::now());
        }
        // Nếu nhật ký khép muộn, dùng mốc worker đã nhả kho để tránh báo chậm nhầm.
        let waited = self
            .finished
            .recv_timeout(self.timeout.saturating_sub(start.elapsed()));
        let slow = match waited {
            Ok(end) => end.duration_since(start) >= self.timeout,
            Err(mpsc::RecvTimeoutError::Timeout) => true,
            Err(mpsc::RecvTimeoutError::Disconnected) => false,
        };
        if slow {
            let _ = writeln!(std::io::stderr().lock(), "Search worker close slow");
        }
        let _ = task.join();
        if slow {
            // Quá hạn thì mốc nhả kho chỉ có sau khi luồng dừng.
            let end = waited
                .or_else(|_| self.finished.try_recv())
                .unwrap_or_else(|_| Instant::now());
            self.health.close_slow(end.duration_since(start));
        }
        #[cfg(test)]
        if let Some(notify) = self.closing.take() {
            let _ = notify.send(Instant::now());
        }
    }
}

impl Drop for SearchWorker {
    fn drop(&mut self) {
        if self.task.is_some() {
            let start = self.begin_close();
            self.close(start);
        }
    }
}

fn catch_up(vault: &Vault, cancel: &AtomicBool, limit: NonZeroU32) -> Result<(), AppError> {
    let index = SearchIndex::for_vault(vault)?;
    // Nhường hàng ghi Workspace giữa các lượt xác nhận con trỏ.
    run_search_index(&index, limit, utc_now_ms()?, cancel)
}
