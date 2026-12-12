//! Điều phối lượt giữ blob và ảnh trong tiến trình theo đường dẫn kho đã chuẩn hóa.

use std::{
    collections::{BTreeSet, HashMap},
    path::PathBuf,
    sync::{Arc, Mutex, OnceLock, Weak},
};

use uuid::Uuid;

use super::Vault;
use crate::common::error::AppError;

type Active = HashMap<Uuid, Option<Protected>>;
type Holds = Mutex<Active>;

struct Protected {
    assets: BTreeSet<String>,
    content: BTreeSet<String>,
}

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

fn lock(holds: &Holds) -> std::sync::MutexGuard<'_, Active> {
    holds
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

pub(super) struct CaptureHold {
    id: Uuid,
    holds: Arc<Holds>,
}

impl CaptureHold {
    pub(super) fn begin(vault: &Vault) -> Self {
        let holds = registry(vault);
        let id = Uuid::new_v4();
        // Chặn việc xóa trong lúc chưa biết những hash thuộc snapshot.
        lock(&holds).insert(id, None);
        Self { id, holds }
    }

    pub(super) fn protect(
        &self,
        hashes: impl IntoIterator<Item = String>,
        content_keys: impl IntoIterator<Item = String>,
    ) {
        let protected = Protected {
            assets: hashes.into_iter().collect(),
            content: content_keys.into_iter().collect(),
        };
        lock(&self.holds).insert(self.id, Some(protected));
    }
}

impl Drop for CaptureHold {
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
        .any(|set| set.as_ref().is_none_or(|set| set.assets.contains(hash)))
    {
        return Ok(None);
    }
    cleanup().map(Some)
}

/// Cấp quyền kiểm và dọn blob qua một closure. Giữ khóa qua commit của giao dịch
/// dọn, nên bên gọi phải bọc cả `Vault::write` và chỉ xóa khóa được hàm kiểm cho phép.
pub fn with_content_cleanup<T>(
    vault: &Vault,
    cleanup: impl FnOnce(&dyn Fn(&str) -> bool) -> Result<T, AppError>,
) -> Result<T, AppError> {
    let registry = registry(vault);
    let holds = lock(&registry);
    cleanup(&|key| {
        holds.values().all(|hold| {
            hold.as_ref()
                .is_some_and(|protected| !protected.content.contains(key))
        })
    })
}

#[cfg(test)]
pub(super) fn active_holds(vault: &Vault) -> usize {
    lock(&registry(vault)).len()
}
