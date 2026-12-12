//! Điều phối lượt giữ trong tiến trình theo đường dẫn kho đã chuẩn hóa.

use std::{
    collections::{BTreeSet, HashMap},
    path::PathBuf,
    sync::{Arc, Mutex, OnceLock, Weak},
};

use uuid::Uuid;

use super::Vault;
use crate::common::error::AppError;

type Holds = Mutex<HashMap<Uuid, Option<BTreeSet<String>>>>;

fn registry(vault: &Vault) -> Arc<Holds> {
    static REGISTRIES: OnceLock<Mutex<HashMap<PathBuf, Weak<Holds>>>> = OnceLock::new();
    let mut registries = REGISTRIES
        .get_or_init(Mutex::default)
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    registries.retain(|_, holds| holds.strong_count() > 0);
    let key = vault.directory();
    if let Some(holds) = registries.get(key).and_then(Weak::upgrade) {
        return holds;
    }
    let holds = Arc::new(Mutex::default());
    registries.insert(key.to_path_buf(), Arc::downgrade(&holds));
    holds
}

fn lock(holds: &Holds) -> std::sync::MutexGuard<'_, HashMap<Uuid, Option<BTreeSet<String>>>> {
    holds
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

pub(super) struct AssetHold {
    id: Uuid,
    holds: Arc<Holds>,
}

impl AssetHold {
    pub(super) fn begin(vault: &Vault) -> Self {
        let holds = registry(vault);
        let id = Uuid::new_v4();
        // Chặn việc xóa trong lúc chưa biết những hash thuộc snapshot.
        lock(&holds).insert(id, None);
        Self { id, holds }
    }

    pub(super) fn protect(&self, hashes: impl IntoIterator<Item = String>) {
        lock(&self.holds).insert(self.id, Some(hashes.into_iter().collect()));
    }
}

impl Drop for AssetHold {
    fn drop(&mut self) {
        lock(&self.holds).remove(&self.id);
    }
}

/// Cấp lượt dọn cho đúng một hash. Trong closure, kiểm lại tham chiếu bền rồi mới xóa.
/// Trả `Ok(None)` khi snapshot chưa chốt tập hash hoặc đang giữ hash. Lỗi của lượt dọn được giữ nguyên.
pub fn with_unheld_asset<T>(
    vault: &Vault,
    hash: &str,
    cleanup: impl FnOnce() -> Result<T, AppError>,
) -> Result<Option<T>, AppError> {
    let registry = registry(vault);
    let holds = lock(&registry);
    if holds
        .values()
        .any(|set| set.as_ref().is_none_or(|set| set.contains(hash)))
    {
        return Ok(None);
    }
    cleanup().map(Some)
}

#[cfg(test)]
pub(super) fn active_holds(vault: &Vault) -> usize {
    lock(&registry(vault)).len()
}
