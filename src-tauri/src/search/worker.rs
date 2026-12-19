//! Đánh thức bộ nhận N5 sau khi mở kho và sau các lượt ghi đã commit.

use std::{
    num::NonZeroU32,
    sync::{
        Arc, Mutex, PoisonError,
        atomic::{AtomicBool, Ordering},
        mpsc::{SyncSender, sync_channel},
    },
    thread::{self, JoinHandle},
};

use lilikan_core::{
    common::error::AppError,
    foundation::{
        n1_vault::storage::Vault,
        n5_search::{SearchIndex, SearchProjectors, run_search_index},
    },
};

use crate::state::utc_now_ms;

/// Bộ nhận sống theo phiên, giữ tối đa một lượt đánh thức đang chờ.
pub(crate) struct SearchWorker {
    wake: Option<SyncSender<Vault>>,
    task: Option<JoinHandle<()>>,
    cancel: Arc<AtomicBool>,
    error: Arc<Mutex<Option<AppError>>>,
}

impl SearchWorker {
    /// Dựng luồng nền. Trả internal.bug nếu hệ điều hành không cấp luồng.
    pub(crate) fn start() -> Result<Self, AppError> {
        // Một lượt chờ đủ để bắt các sự kiện commit sau snapshot của lượt đang chạy.
        let (wake, pending) = sync_channel(1);
        let cancel = Arc::new(AtomicBool::new(false));
        let error = Arc::new(Mutex::new(None));
        let stopped = Arc::clone(&cancel);
        let last_error = Arc::clone(&error);
        let task = thread::Builder::new()
            .name("search-index".into())
            .spawn(move || {
                while let Ok(vault) = pending.recv() {
                    if stopped.load(Ordering::Relaxed) {
                        break;
                    }
                    *last_error.lock().unwrap_or_else(PoisonError::into_inner) = None;
                    let result = catch_up(&vault, &stopped);
                    *last_error.lock().unwrap_or_else(PoisonError::into_inner) = result.err();
                }
            })
            .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?;
        Ok(Self {
            wake: Some(wake),
            task: Some(task),
            cancel,
            error,
        })
    }

    /// Báo có commit mới. Hai lượt báo đang chờ cùng được xử lý bởi một lần bắt kịp.
    pub(crate) fn request(&self, vault: &Vault) {
        if let Some(wake) = &self.wake {
            let _ = wake.try_send(vault.clone());
        }
    }

    /// Lỗi lượt gần nhất, để màn Tìm kiếm hiện lỗi cùng nhóm khi chưa bắt kịp.
    pub(crate) fn error(&self) -> Option<AppError> {
        self.error
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl Drop for SearchWorker {
    fn drop(&mut self) {
        // Phiên đã đóng phải nhả luôn Vault của lượt nền, kể cả khi tác giả
        // mở lại ngay hoặc lần phục hồi tiếp theo cần lấy khóa N1.
        self.cancel.store(true, Ordering::Relaxed);
        drop(self.wake.take());
        if let Some(task) = self.task.take() {
            let _ = task.join();
        }
    }
}

fn catch_up(vault: &Vault, cancel: &AtomicBool) -> Result<(), AppError> {
    let index = match SearchIndex::for_vault(vault) {
        Err(error) if error.code == "conflict.state" => {
            // Bên dựng lại có thể đã chốt sổ bộ chiếu trong khi bộ nhận bắt đầu.
            SearchIndex::bind(vault, SearchProjectors::default())
                .or_else(|_| SearchIndex::for_vault(vault))?
        }
        other => other?,
    };
    // Nhường hàng ghi Workspace giữa các lượt xác nhận con trỏ.
    run_search_index(&index, NonZeroU32::MIN, utc_now_ms()?, cancel)
}
