//! N1 · Nối lại và dựng lại bộ tệp khi thư mục của kho bị dời.

mod files;
mod folder;

pub use folder::{RebuildFolderRequest, vault_folder_relink, vault_rebuild_folder};

#[cfg(test)]
mod tests;
