//! Vòng đời chỉ mục tìm của một phiên kho (P-G26): nơi nhận báo commit duy nhất, tạo lại luồng khi
//! thiếu, và nhớ lần kẹt gần nhất. Không lỗi nào ở đây được chặn mở, viết, lưu hay đóng kho.

use std::{
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    time::{Duration, Instant},
};

#[cfg(test)]
use std::sync::atomic::AtomicBool;

use lilikan_core::foundation::{
    n1_vault::storage::Vault, n6_framework::diagnostics::SearchIndexReporter,
};

use super::worker::SearchWorker;

type CommitObserver = Arc<dyn Fn(&Vault) + Send + Sync>;

/// Tình trạng của lượt chỉ mục gần nhất. Lõi không biết có luồng hay không, nên adapter giữ.
pub(super) struct Health {
    stall: Mutex<Stall>,
    reporter: SearchIndexReporter,
}

/// Một lần kẹt kéo dài từ lượt lỗi đầu tới lượt bắt kịp kế tiếp.
#[derive(Default)]
struct Stall {
    /// Mã của lượt lỗi gần nhất; rỗng khi không kẹt.
    code: Option<String>,
    /// Không có luồng nào sẽ nhận tín hiệu kế.
    without_thread: bool,
    /// Lần kẹt này đã dùng lượt thử lại do tác giả tìm.
    retried: bool,
}

impl Health {
    /// Lỗi liền nhau cùng mã chỉ để lại một dòng chẩn đoán.
    pub(super) fn failed(&self, code: &str) {
        let mut stall = self.lock();
        if stall.code.as_deref() != Some(code) {
            self.reporter.failed(code);
            stall.code = Some(code.to_owned());
        }
    }

    pub(super) fn caught_up(&self) {
        *self.lock() = Stall::default();
    }

    pub(super) fn close_slow(&self, elapsed: Duration) {
        self.reporter.close_slow(elapsed);
    }

    fn lock(&self) -> MutexGuard<'_, Stall> {
        self.stall.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

struct Slot {
    worker: Option<SearchWorker>,
    /// Phiên đã đóng: báo commit đến muộn không được tạo luồng mới.
    closed: bool,
}

struct Shared {
    slot: Mutex<Slot>,
    health: Arc<Health>,
    #[cfg(test)]
    refuse_thread: Arc<AtomicBool>,
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, Slot> {
        self.slot.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Tạo luồng nếu thiếu. Chỉ chạm bộ nhớ và hệ điều hành, nên gọi được từ nơi nhận báo commit.
    fn ensure_worker(&self, slot: &mut Slot, vault: &Vault) {
        if slot.closed || slot.worker.is_some() {
            return;
        }
        let started = SearchWorker::start(
            vault,
            self.health.clone(),
            #[cfg(test)]
            &self.refuse_thread,
        );
        self.health.lock().without_thread = started.is_err();
        match started {
            Ok(worker) => slot.worker = Some(worker),
            Err(error) => self.health.failed(&error.code),
        }
    }

    fn request(&self, vault: &Vault) {
        let mut slot = self.lock();
        self.ensure_worker(&mut slot, vault);
        if let Some(worker) = &slot.worker {
            worker.request(vault);
        }
    }
}

pub(crate) struct Indexing {
    shared: Arc<Shared>,
    /// Kho chỉ giữ tham chiếu yếu tới ô nhận duy nhất này; phiên giữ nó kể cả khi chưa có luồng.
    _observer: CommitObserver,
}

impl Indexing {
    /// Gắn nguồn tìm và nơi nhận báo commit trước khi phiên được công bố cho các lệnh IPC.
    pub(crate) fn start(
        vault: &Vault,
        reporter: SearchIndexReporter,
        #[cfg(test)] refuse_thread: Arc<AtomicBool>,
    ) -> Self {
        let shared = Arc::new(Shared {
            slot: Mutex::new(Slot {
                worker: None,
                closed: false,
            }),
            health: Arc::new(Health {
                stall: Mutex::default(),
                reporter,
            }),
            #[cfg(test)]
            refuse_thread,
        });
        shared.ensure_worker(&mut shared.lock(), vault);
        let woken = shared.clone();
        let observer: CommitObserver = Arc::new(move |vault| woken.request(vault));
        vault.observe_workspace_commits(&observer);
        Self {
            shared,
            _observer: observer,
        }
    }

    pub(crate) fn request(&self, vault: &Vault) {
        self.shared.request(vault);
    }

    /// Tác giả tìm khi đang kẹt thì thử lại một lần cho cả lần kẹt đó.
    pub(crate) fn retry_once(&self, vault: &Vault) {
        let retry = {
            let mut stall = self.shared.health.lock();
            stall.code.is_some() && !std::mem::replace(&mut stall.retried, true)
        };
        if retry {
            self.shared.request(vault);
        }
    }

    /// Kẹt khi lượt gần nhất lỗi mà chỉ mục còn thiếu, hoặc khi không có luồng cho chữ sắp lưu.
    /// `updating` phải đọc trước: luồng báo bắt kịp ngay sau khi con trỏ tới đầu sự kiện.
    pub(crate) fn is_stalled(&self, updating: bool) -> bool {
        let stall = self.shared.health.lock();
        stall.code.is_some() && (updating || stall.without_thread)
    }

    /// Ngắt đường đánh thức và hủy lượt đang chạy. Bên gọi chờ luồng bằng `SearchWorker::close`.
    pub(crate) fn begin_close(&self) -> Option<(SearchWorker, Instant)> {
        let mut worker = {
            let mut slot = self.shared.lock();
            slot.closed = true;
            slot.worker.take()
        }?;
        let start = worker.begin_close();
        Some((worker, start))
    }

    #[cfg(test)]
    pub(crate) fn with_worker<T>(&self, read: impl FnOnce(&mut SearchWorker) -> T) -> Option<T> {
        self.shared.lock().worker.as_mut().map(read)
    }
}
