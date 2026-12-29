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
        mpsc::{self, Receiver},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

#[cfg(test)]
#[derive(Default)]
pub(crate) struct Probe {
    pub(crate) attempted: std::sync::atomic::AtomicUsize,
    pub(crate) sent: std::sync::atomic::AtomicUsize,
    pub(crate) completed: std::sync::atomic::AtomicUsize,
}

type Wake = Arc<dyn Fn(&Vault) + Send + Sync>;

pub(crate) struct SearchWorker {
    #[cfg(test)]
    pub(crate) probe: Arc<Probe>,
    wake: Option<Wake>,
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
    pub(crate) fn start(vault: &Vault) -> Result<Self, AppError> {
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
        // Chỉ ở nhánh đo: đổi cỡ lô để so 200, 100 và 50.
        let limit = std::env::var("B54_LIMIT")
            .ok()
            .and_then(|value| value.parse().ok())
            .or(u32::try_from(default_parameter("tim", "lo_cap_nhat_chi_muc")?).ok())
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
        #[cfg(test)]
        let diagnostic = Arc::new(std::sync::OnceLock::new());
        #[cfg(test)]
        let recorded = diagnostic.clone();
        #[cfg(test)]
        let probe = Arc::new(Probe::default());
        #[cfg(test)]
        let observed = probe.clone();
        let task = thread::Builder::new()
            .name("search-index".into())
            .spawn(move || {
                while let Ok(vault) = pending.recv() {
                    if stopped.load(Ordering::Acquire) {
                        break;
                    }
                    lilikan_core::b54_trace::mark("wake");
                    let result = catch_up(&vault, &stopped, limit);
                    lilikan_core::b54_trace::mark("catch_up_end");
                    drop(vault);
                    lilikan_core::b54_trace::mark("vault_released");
                    if let Err(error) = result
                        && error.code != "op.cancelled"
                    {
                        // Chỉ ghi mã lỗi, tránh đưa văn bản hoặc đường dẫn kho vào nhật ký.
                        let line = format!("Search index update failed: {}", error.code);
                        let _ = writeln!(std::io::stderr().lock(), "{line}");
                        #[cfg(test)]
                        let _ = recorded.set(line);
                    }
                    #[cfg(test)]
                    observed.completed.fetch_add(1, Ordering::Release);
                }
                drop(pending);
                lilikan_core::b54_trace::mark("worker_done");
                let _ = done.send(Instant::now());
            })
            .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?;
        let closing = cancel.clone();
        #[cfg(test)]
        let counts = probe.clone();
        let notify: Wake = Arc::new(move |vault| {
            #[cfg(test)]
            counts.attempted.fetch_add(1, Ordering::Release);
            if !closing.load(Ordering::Acquire) && wake.try_send(vault.clone()).is_ok() {
                #[cfg(test)]
                counts.sent.fetch_add(1, Ordering::Release);
            }
        });
        vault.observe_workspace_commits(&notify);
        Ok(Self {
            #[cfg(test)]
            probe,
            wake: Some(notify),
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

    pub(crate) fn request(&self, vault: &Vault) {
        if let Some(wake) = &self.wake {
            wake(vault);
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
    pub(crate) fn begin_close(&mut self) -> Instant {
        let start = Instant::now();
        lilikan_core::b54_trace::mark("begin_close");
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
        lilikan_core::b54_trace::mark("journal_closed");
        // Phiên vừa đóng xong nhật ký. Ghi mốc này riêng với lúc join và nhả khóa N1.
        #[cfg(test)]
        if let Some(notify) = &self.closing {
            let _ = notify.send(Instant::now());
        }
        // Nếu nhật ký khép muộn, dùng mốc worker đã nhả kho để tránh báo chậm nhầm.
        let slow = match self
            .finished
            .recv_timeout(self.timeout.saturating_sub(start.elapsed()))
        {
            Ok(end) => end.duration_since(start) >= self.timeout,
            Err(mpsc::RecvTimeoutError::Timeout) => true,
            Err(mpsc::RecvTimeoutError::Disconnected) => false,
        };
        if slow {
            let _ = writeln!(std::io::stderr().lock(), "Search worker close slow");
        }
        let _ = task.join();
        lilikan_core::b54_trace::mark("worker_joined");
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
