//! Hàng đợi theo kho và trạng thái của lượt đang chạy.

use std::{
    collections::{BTreeMap, VecDeque},
    path::{Path, PathBuf},
    sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError, RwLock},
};

use uuid::Uuid;

use super::{AppError, BackupGeneration, PackageScope};

#[derive(Default)]
pub(super) struct Queue {
    pub(super) state: Mutex<QueueState>,
    changed: Condvar,
}

#[derive(Default)]
pub(super) struct QueueState {
    pub(super) waiting: VecDeque<Uuid>,
    pub(super) active: Option<(PackageScope, bool)>,
    pub(super) failed: Vec<PackageScope>,
    publications: BTreeMap<PathBuf, Arc<RwLock<()>>>,
}

pub(super) struct Turn<'a> {
    queue: &'a Queue,
    scope: PackageScope,
}

impl Queue {
    /// Khóa giữa lượt đọc danh sách và lượt đổi chỉ dấu, dọn bản của cùng phạm vi.
    pub(super) fn publication(&self, root: &Path) -> Arc<RwLock<()>> {
        // Đường dẫn đã phân giải chứa ID kho và phạm vi. Mỗi đích có quyền riêng.
        lock(&self.state)
            .publications
            .entry(root.to_path_buf())
            .or_default()
            .clone()
    }

    /// Chờ tới lượt chụp.
    pub(super) fn wait(&self, scope: PackageScope) -> Turn<'_> {
        let token = Uuid::new_v4();
        let mut state = lock(&self.state);
        state.waiting.push_back(token);
        let mut state = self
            .changed
            .wait_while(state, |state| {
                state.active.is_some() || state.waiting.front() != Some(&token)
            })
            .unwrap_or_else(PoisonError::into_inner);
        state.waiting.pop_front();
        state.active = Some((scope, true));
        // Lượt đọc còn chờ không phải đợi lượt chụp này: báo để nó đọc kết quả đã chốt.
        self.changed.notify_all();
        Turn { queue: self, scope }
    }

    /// Chờ tới lượt đọc. Trả rỗng khi một lượt chụp đang giữ hàng, vì lượt đó có thể dài hàng chục giây.
    pub(super) fn wait_to_read(&self, scope: PackageScope) -> Option<Turn<'_>> {
        let token = Uuid::new_v4();
        let mut state = lock(&self.state);
        state.waiting.push_back(token);
        let mut state = self
            .changed
            .wait_while(state, |state| match state.active {
                Some((_, publishing)) => !publishing,
                None => state.waiting.front() != Some(&token),
            })
            .unwrap_or_else(PoisonError::into_inner);
        state.waiting.retain(|waiting| *waiting != token);
        if state.active.is_some() {
            return None;
        }
        state.active = Some((scope, false));
        Some(Turn { queue: self, scope })
    }
}

impl Turn<'_> {
    pub(super) fn record(&self, result: &Result<BackupGeneration, AppError>) {
        let mut state = lock(&self.queue.state);
        state.failed.retain(|scope| *scope != self.scope);
        if result
            .as_ref()
            .is_err_and(|error| error.code != "op.cancelled")
        {
            state.failed.push(self.scope);
        }
    }
}

impl Drop for Turn<'_> {
    fn drop(&mut self) {
        lock(&self.queue.state).active = None;
        self.queue.changed.notify_all();
    }
}

pub(super) fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
