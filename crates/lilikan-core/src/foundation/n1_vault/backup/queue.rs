//! Hàng đợi theo kho và trạng thái của lượt đang chạy.

use std::{
    collections::{BTreeMap, VecDeque},
    path::PathBuf,
    sync::{Condvar, Mutex, MutexGuard, PoisonError},
};

use uuid::Uuid;

use super::{AppError, BackupGeneration, BackupStatus, PackageScope};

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
    pub(super) published: BTreeMap<PathBuf, BackupStatus>,
}

pub(super) struct Turn<'a> {
    queue: &'a Queue,
    scope: PackageScope,
}

impl Queue {
    pub(super) fn wait(&self, scope: PackageScope, publish: bool) -> Turn<'_> {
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
        state.active = Some((scope, publish));
        Turn { queue: self, scope }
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
