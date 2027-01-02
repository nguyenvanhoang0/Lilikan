//! Các kho đã dựng xong trong sổ của máy, và lượt chọn kho chính (P-G43).

use std::{
    path::{Path, PathBuf},
    sync::Mutex,
};

use lilikan_core::{
    common::{UtcMs, error::AppError, id::OpId},
    foundation::{
        n1_vault::storage::Vault,
        n2_library::{LibShelfListReq, lib_shelf_list},
        n6_framework::configuration::{
            CfgLocalGetReq, CfgLocalSetReq, cfg_local_get, cfg_local_set,
        },
    },
};
use serde::{Deserialize, Serialize};
use tauri::State;
use uuid::Uuid;

use super::{Registry, RegistryEntry, VAULTS_DIRECTORY, machine_settings, registry_key};
use crate::{
    backup::manual::DESTINATION,
    state::{AppState, utc_now_ms},
};

/// Lệnh đọc không có tham số.
#[derive(Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultRegistryListReq {}

/// Kho gốc và giờ của bản sao lưu mà kho này được dựng từ đó.
#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
struct VaultCopyOf {
    source_vault_id: Uuid,
    source_folder: String,
    backup_utc_ms: UtcMs,
}

#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
struct VaultRegistryItem {
    vault_folder: String,
    /// Rỗng khi kho chưa mở lần nào.
    last_opened_utc_ms: Option<UtcMs>,
    folder_exists: bool,
    is_current: bool,
    copy_of: Option<VaultCopyOf>,
    /// Kho chính khi kho này là bản sao hoặc đã bị thay; rỗng khi chính nó là kho chính.
    primary_folder: Option<String>,
    /// Lượt lưu có chữ mới sau cùng; rỗng khi chưa viết gì ở kho này.
    last_written_utc_ms: Option<UtcMs>,
    /// Chỉ có khi hai bản làm việc cùng trỏ một thư mục kho: gửi lại ở `vault_open` để mở đúng bản (P-C47).
    workspace: Option<String>,
    /// Hai số dưới chỉ đọc khi danh sách vừa dựng lại, để tác giả nhận ra kho đang viết.
    last_modified_utc_ms: Option<UtcMs>,
    chapter_count: Option<i64>,
}

/// Kho mở gần nhất đứng trước, kho chưa mở lần nào đứng cuối.
#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultRegistryListRes {
    vaults: Vec<VaultRegistryItem>,
    /// Sổ kho bị mất nên danh sách được dựng lại từ các bản làm việc; tắt khi tác giả chọn một kho (P-C47).
    rebuilt: bool,
    /// Số kho còn trên máy mà lúc này không đọc được nên chưa có trong danh sách (P-C47).
    unreadable_count: usize,
}

/// Lần sửa cuối và số Chương của một kho chưa mở.
fn describe(workspace: PathBuf) -> Result<(Option<UtcMs>, i64), AppError> {
    let vault = Vault::open(workspace)?;
    let mut last_modified = vault.last_modified_utc_ms()?;
    let (mut chapters, mut offset) = (0, 0);
    loop {
        let page = lib_shelf_list(
            &vault,
            LibShelfListReq {
                offset: Some(offset),
                ..LibShelfListReq::default()
            },
        )?;
        for card in &page.stories {
            chapters += card.chapter_count;
            last_modified = last_modified.max(Some(card.last_edited.utc_ms));
        }
        offset += i64::try_from(page.stories.len()).unwrap_or(i64::MAX);
        if page.stories.is_empty() || offset >= page.total_stories {
            return Ok((last_modified, chapters));
        }
    }
}

/// Đọc sổ kho, không mở kho nào và không đọc nội dung của chúng. Trừ khi sổ vừa phải dựng lại.
#[tauri::command(async)]
pub(crate) fn vault_registry_list(
    state: State<'_, AppState>,
    req: VaultRegistryListReq,
) -> Result<VaultRegistryListRes, AppError> {
    let _ = req;
    let current = state.session().ok().and_then(|session| session.vault_id);
    let registry = Registry::peek(state.data_directory())?;
    let mut entries: Vec<_> = registry.file.vaults.iter().collect();
    entries.sort_by_key(|entry| std::cmp::Reverse(entry.open_seq));
    let rebuilt = registry.is_rebuilt();
    let unreadable_count = registry.unreadable.len();
    let workspaces: Vec<_> = entries
        .iter()
        .map(|entry| entry.workspace.clone())
        .collect();
    let shares_folder = |entry: &RegistryEntry| {
        let same = |other: &&RegistryEntry| other.folder == entry.folder;
        registry.file.vaults.iter().filter(same).count() > 1
    };
    let mut vaults: Vec<_> = entries
        .into_iter()
        .map(|entry| VaultRegistryItem {
            vault_folder: entry.folder.clone(),
            last_opened_utc_ms: entry.last_opened_utc_ms,
            folder_exists: false,
            is_current: Some(entry.vault_id) == current,
            copy_of: registry
                .original(entry)
                .map(|(source, backup_utc_ms)| VaultCopyOf {
                    source_vault_id: source.vault_id,
                    source_folder: source.folder.clone(),
                    backup_utc_ms,
                }),
            primary_folder: registry.primary(entry).map(|main| main.folder.clone()),
            last_written_utc_ms: entry.last_written_utc_ms,
            workspace: shares_folder(entry).then(|| entry.workspace.clone()),
            last_modified_utc_ms: None,
            chapter_count: None,
        })
        .collect();
    // Nhả khóa sổ trước khi chạm ổ đĩa: ổ chậm không giữ các lượt mở khác.
    drop(registry);
    for item in &mut vaults {
        item.folder_exists = Path::new(&item.vault_folder).is_dir();
    }
    if rebuilt {
        let root = state.data_directory().join(VAULTS_DIRECTORY);
        for (item, workspace) in vaults.iter_mut().zip(workspaces) {
            // Không đọc được số nào thì kho vẫn có trong danh sách.
            if let Ok((last_modified, chapters)) = describe(root.join(workspace)) {
                item.last_modified_utc_ms = last_modified;
                item.chapter_count = Some(chapters);
            }
        }
    }
    Ok(VaultRegistryListRes {
        vaults,
        rebuilt,
        unreadable_count,
    })
}

/// Giờ viết sau cùng của phiên đang mở: ghi vào sổ ở lượt lưu đầu có chữ mới và lúc đóng kho (P-F88, ca 24).
/// Không lượt lưu nào được chờ hay hỏng vì sổ: sổ bận thì lượt sau ghi.
#[derive(Default)]
pub(crate) struct LastWritten(Mutex<WrittenTimes>);

#[derive(Default)]
struct WrittenTimes {
    saved: Option<UtcMs>,
    recorded: Option<UtcMs>,
}

impl LastWritten {
    pub(crate) fn note(&self, data: &Path, vault_id: Option<Uuid>) {
        let (Ok(now), Ok(mut times)) = (utc_now_ms(), self.0.lock()) else {
            return;
        };
        times.saved = Some(now);
        if times.recorded.is_none() {
            times.record(data, vault_id);
        }
    }

    pub(crate) fn close(&self, data: &Path, vault_id: Option<Uuid>) {
        if let Ok(mut times) = self.0.lock()
            && times.recorded != times.saved
        {
            times.record(data, vault_id);
        }
    }
}

impl WrittenTimes {
    fn record(&mut self, data: &Path, vault_id: Option<Uuid>) {
        let Ok(Some(mut registry)) = Registry::try_peek(data) else {
            return;
        };
        let entry = registry
            .file
            .vaults
            .iter_mut()
            .find(|entry| Some(entry.vault_id) == vault_id);
        if let Some(entry) = entry {
            entry.last_written_utc_ms = self.saved;
            if registry.save().is_err() {
                return;
            }
        }
        self.recorded = self.saved;
    }
}

#[derive(Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultRegistrySetPrimaryReq {
    /// Gửi lại đi tới cùng một trạng thái nên không cần nhớ kết quả cũ (MHT-06).
    op_id: OpId,
    vault_folder: String,
    /// Nơi sao lưu riêng của kho chính cũ: `true` thì chuyển sang kho này và kho cũ thôi ghi vào đó, `false`
    /// thì để nguyên. Bỏ trống mà kho cũ có nơi riêng thì lệnh hỏi lại, chưa đổi gì.
    #[serde(default)]
    #[cfg_attr(test, ts(optional))]
    take_backup_destination: Option<bool>,
}

#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(tag = "status", rename_all = "snake_case")]
pub(crate) enum VaultRegistrySetPrimaryRes {
    Done,
    /// Chưa đổi gì: kho chính cũ đang sao lưu ra nơi riêng này.
    AskBackup {
        destination: String,
    },
}

/// «Dùng kho này làm kho chính»: bỏ dấu của kho này và chuyển dấu sang kho chính cũ, để lần mở app sau vào kho này.
#[tauri::command(async)]
pub(crate) fn vault_registry_set_primary(
    state: State<'_, AppState>,
    req: VaultRegistrySetPrimaryReq,
) -> Result<VaultRegistrySetPrimaryRes, AppError> {
    let data = state.data_directory();
    let mut registry = Registry::lock(data)?;
    let entry = registry
        .find(&registry_key(&req.vault_folder)?)
        .ok_or_else(|| AppError::new("vault.not_found"))?;
    let Some(previous) = registry.primary(&entry).cloned() else {
        return Ok(VaultRegistrySetPrimaryRes::Done);
    };
    let workspace = |entry: &RegistryEntry| data.join(VAULTS_DIRECTORY).join(&entry.workspace);
    // Kho cũ hỏng hay mất bản làm việc không được chặn lượt đổi: lúc đó càng cần kho này.
    let usable = Vault::is_usable(&workspace(&previous), previous.vault_id);
    if usable && req.take_backup_destination != Some(false) {
        let old = Vault::open(workspace(&previous))?;
        let destination = own_destination(&old)?;
        if !destination.is_empty() {
            if req.take_backup_destination.is_none() {
                return Ok(VaultRegistrySetPrimaryRes::AskBackup { destination });
            }
            // Kho này nhận nơi lưu trước, kho cũ bỏ sau: ngắt giữa chừng thì gửi lại làm nốt, không mất nơi lưu.
            let new = Vault::open(workspace(&entry))?;
            set_destination(&new, req.op_id, &destination)?;
            machine_settings::keep_copy(data, Some(entry.vault_id), &new);
            if let Ok(session) = state.session()
                && session.vault_id == Some(entry.vault_id)
            {
                session.automatic.destination_saved(&destination);
            }
            set_destination(&old, req.op_id, "")?;
            machine_settings::keep_copy(data, Some(previous.vault_id), &old);
        }
    }
    for kept in &mut registry.file.vaults {
        if kept.vault_id == entry.vault_id {
            kept.copy_of = None;
            kept.replaced_by = None;
        } else if kept.vault_id == previous.vault_id {
            kept.replaced_by = Some(entry.vault_id);
        }
    }
    registry.save()?;
    Ok(VaultRegistrySetPrimaryRes::Done)
}

fn own_destination(vault: &Vault) -> Result<String, AppError> {
    let value = cfg_local_get(
        vault,
        CfgLocalGetReq {
            key: DESTINATION.into(),
            target: None,
        },
    )?
    .value;
    Ok(value.as_str().unwrap_or_default().to_owned())
}

fn set_destination(vault: &Vault, op_id: OpId, destination: &str) -> Result<(), AppError> {
    let req = CfgLocalSetReq {
        op_id,
        key: DESTINATION.into(),
        target: None,
        value: destination.into(),
    };
    cfg_local_set(vault, req, utc_now_ms()?).map(|_| ())
}
