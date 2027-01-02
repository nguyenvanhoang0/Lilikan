//! N1 · Nối lại và dựng lại bộ tệp khi thư mục của kho bị dời.

pub(in crate::foundation) mod asset_records;
mod files;
mod folder;
mod journal;
mod payload;
mod replace;
mod restore;
pub(in crate::foundation) mod rows;

pub use folder::{RebuildFolderRequest, vault_folder_relink, vault_rebuild_folder};
pub use journal::JournalRestore;
pub use replace::{carry_journal, is_damaged, move_workspace, recording_from_journal, wait_closed};
pub use restore::{
    RestoreIdentity, RestoreRegistration, RestoreRegistry, RestoreVaultRequest, RestoredVault,
    VerifiedWorkspace, vault_backup_restore,
};

#[cfg(test)]
mod tests;

#[cfg(test)]
pub(crate) use tests::revision_order::{capture_story, restore_package_fixture, write_pruned_pair};
