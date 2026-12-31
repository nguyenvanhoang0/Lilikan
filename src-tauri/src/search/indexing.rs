//! Vòng đời chỉ mục tìm của một phiên kho (P-G26): nơi nhận báo commit duy nhất, tạo lại luồng khi
//! thiếu, và nhớ lần kẹt gần nhất. Không lỗi nào ở đây được chặn mở, viết, lưu hay đóng kho.

use std::{
    collections::HashSet,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    time::{Duration, Instant},
};

#[cfg(test)]
use std::sync::atomic::AtomicBool;

use lilikan_core::foundation::{
    n1_vault::storage::Vault, n6_framework::diagnostics::SearchIndexReporter,
};

use super::worker::SearchWorker;
use crate::default_parameter;

type CommitObserver = Arc<dyn Fn(&Vault) + Send + Sync>;

/// Tình trạng của lượt chỉ mục gần nhất. Lõi không biết có luồng hay không, nên adapter giữ.
pub(super) struct Health {
    stall: Mutex<Stall>,
    /// Lần thử lại gần nhất do một câu tìm; giữ qua các lần kẹt để khoảng cách luôn đủ.
    last_retry: Mutex<Option<Instant>>,
    reporter: SearchIndexReporter,
}

/// Một lần kẹt kéo dài từ lượt lỗi đầu tới lượt bắt kịp kế tiếp.
#[derive(Default)]
struct Stall {
    /// Mã của lượt lỗi gần nhất; rỗng khi không kẹt.
    code: Option<String>,
    /// Không có luồng nào sẽ nhận tín hiệu kế.
    without_thread: bool,
    /// Các câu tìm đã dùng lượt thử lại của mình. Chỉ ở bộ nhớ, không vào nhật ký.
    retried: HashSet<String>,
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

    fn lock_last_retry(&self) -> MutexGuard<'_, Option<Instant>> {
        self.last_retry
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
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
    /// Khoảng cách tối thiểu giữa hai lần thử lại do tìm (`[tim] thu_lai_chi_muc_ket`).
    retry_gap: Option<Duration>,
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
                last_retry: Mutex::default(),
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
            retry_gap: default_parameter("tim", "thu_lai_chi_muc_ket")
                .ok()
                .and_then(|millis| u64::try_from(millis).ok())
                .map(Duration::from_millis),
            _observer: observer,
        }
    }

    pub(crate) fn request(&self, vault: &Vault) {
        self.shared.request(vault);
    }

    /// Đang kẹt thì mỗi câu tìm mới thử lại một lần, cách lần thử trước ít nhất `retry_gap`. Câu đến
    /// quá sớm chưa mất lượt. Nhờ vậy người chỉ đọc và tìm không phải mở lại app khi lỗi đã hết.
    pub(crate) fn retry_for(&self, vault: &Vault, query: &str) {
        let query = query.trim();
        let Some(gap) = self.retry_gap.filter(|_| !query.is_empty()) else {
            return;
        };
        let health = &self.shared.health;
        {
            let mut stall = health.lock();
            let mut last = health.lock_last_retry();
            if stall.code.is_none()
                || last.is_some_and(|last| last.elapsed() < gap)
                || !stall.retried.insert(query.to_owned())
            {
                return;
            }
            *last = Some(Instant::now());
        }
        self.shared.request(vault);
    }

    #[cfg(test)]
    pub(crate) fn age_retry(&self, by: Duration) {
        let mut last = self.shared.health.lock_last_retry();
        *last = last.map(|last| last.checked_sub(by).unwrap());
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
