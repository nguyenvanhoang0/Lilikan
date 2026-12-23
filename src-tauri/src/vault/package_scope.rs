//! Phạm vi bộ tệp trên IPC, dùng chung cho xem trước và sao lưu.

use lilikan_core::foundation::n1_vault::package::PackageScope;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Giữ cách mã hóa phạm vi của kê khai bộ tệp.
#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(tag = "kind", content = "id", rename_all = "snake_case")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) enum VaultPackageScope {
    Story(Uuid),
    LibraryItem(Uuid),
    Library,
}

impl From<PackageScope> for VaultPackageScope {
    fn from(scope: PackageScope) -> Self {
        match scope {
            PackageScope::Story(id) => Self::Story(id),
            PackageScope::LibraryItem(id) => Self::LibraryItem(id),
            PackageScope::Library => Self::Library,
        }
    }
}

impl From<VaultPackageScope> for PackageScope {
    fn from(scope: VaultPackageScope) -> Self {
        match scope {
            VaultPackageScope::Story(id) => Self::Story(id),
            VaultPackageScope::LibraryItem(id) => Self::LibraryItem(id),
            VaultPackageScope::Library => Self::Library,
        }
    }
}
