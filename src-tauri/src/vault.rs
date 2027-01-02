//! Lệnh `vault_*` của N1: mở kho thật và đọc trạng thái kho đang mở.

use std::{
    fs::{self, File, OpenOptions},
    path::{Path, PathBuf, absolute},
};

use fs2::FileExt;
use lilikan_core::{
    common::{
        UtcMs,
        clock::SystemClock,
        error::AppError,
        id::{OpId, StoryId},
    },
    foundation::{
        n1_vault::{
            backup::{FoundBackup, discover_backup},
            opening::{self, VaultStatusSnapshot},
            storage::{Vault, WorkspaceHealth},
        },
        n2_library::{LibStoryGetReq, lib_story_get},
    },
    modules::m02_wiki::catalog::initialize_missing_scopes,
};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Runtime, State};
use uuid::Uuid;

use crate::{
    backup::VaultBackupGeneration,
    module_hooks,
    state::{AppState, utc_now_ms},
};
use first_run::Home;
use registry_file::Recovery;

pub(crate) mod desktop;
mod first_run;
pub(crate) mod known;
pub(crate) mod machine_settings;
pub(crate) mod package_scope;
mod registry_file;
pub(crate) mod relink;
pub(crate) mod replaced;
pub(crate) mod restore;

#[derive(Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultStatusReq {
    path: Option<String>,
}

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultStatusRes {
    folder_exists: bool,
    read_only: bool,
    last_backup_utc_ms: Option<i64>,
}

/// Lệnh đọc không có tham số.
#[derive(Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultLastGetReq {}

/// Đường dẫn kho và tình trạng thư mục được kiểm lúc đọc.
#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
struct VaultLastTarget {
    vault_folder: String,
    folder_exists: bool,
}

impl VaultLastTarget {
    fn inspect(vault_folder: String) -> Self {
        let folder_exists = Path::new(&vault_folder).is_dir();
        Self {
            vault_folder,
            folder_exists,
        }
    }
}

/// Hai nguồn đường dẫn cho màn Chưa mở kho (P-B22).
#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultLastGetRes {
    last_opened: Option<VaultLastTarget>,
    last_attempt: Option<VaultLastTarget>,
}

/// Đọc sổ đăng ký và đích lượt mở mà không chạy phục hồi hoặc ghi sổ (MHT-05).
/// Lần đầu trên máy có thể tạo thư mục dữ liệu và tệp khóa rỗng của sổ.
#[tauri::command(async)]
pub(crate) fn vault_last_get(
    state: State<'_, AppState>,
    req: VaultLastGetReq,
) -> Result<VaultLastGetRes, AppError> {
    let _ = req;
    let last_opened = Registry::peek(state.data_directory())?.most_recent();
    let last_attempt = last_attempt(&state)?;
    Ok(VaultLastGetRes {
        last_opened: last_opened.map(|entry| VaultLastTarget::inspect(entry.folder)),
        last_attempt: last_attempt.map(VaultLastTarget::inspect),
    })
}

fn last_attempt(state: &AppState) -> Result<Option<String>, AppError> {
    Ok(state
        .last_vault_attempt
        .lock()
        .map_err(|_| attempt_lock_error())?
        .clone())
}

fn attempt_lock_error() -> AppError {
    AppError::new("internal.bug").with_detail("Last vault attempt mutex poisoned")
}

fn record_attempt(state: &AppState, folder: &str) -> Result<(), AppError> {
    *state
        .last_vault_attempt
        .lock()
        .map_err(|_| attempt_lock_error())? = Some(folder.to_owned());
    Ok(())
}

/// Số ở Trợ giúp và số ghi vào tệp chẩn đoán là một.
pub(crate) const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Không cần kho đang mở.
#[derive(Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultAppInfoGetReq {}

/// Phiên bản và mã bản dựng để tác giả dán vào báo lỗi (P-F70).
#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultAppInfoGetRes {
    version: String,
    /// Trống khi dựng trên máy người làm: chỉ workflow bộ cài đặt `LILIKAN_BUILD_COMMIT`.
    commit: Option<String>,
}

/// Đọc số đã đóng vào bản dựng nên không lỗi, kể cả khi kho khóa hoặc hỏng.
#[tauri::command]
pub(crate) fn vault_app_info_get(req: VaultAppInfoGetReq) -> Result<VaultAppInfoGetRes, AppError> {
    let VaultAppInfoGetReq {} = req;
    Ok(VaultAppInfoGetRes {
        version: APP_VERSION.to_owned(),
        commit: build_commit(env!("LILIKAN_BUILD_COMMIT")),
    })
}

fn build_commit(variable: &str) -> Option<String> {
    (!variable.is_empty()).then(|| variable.to_owned())
}

/// Yêu cầu mở kho qua IPC: như ca dùng lõi nhưng không có `workspace_directory`, adapter tự điền (B05-Q1).
#[derive(Debug, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultOpenReq {
    /// ID giữ nguyên nếu gửi lại yêu cầu mở.
    op_id: OpId,
    /// Thư mục bộ tệp do tác giả chọn; bỏ trống để mở kho mở thành công gần nhất, lần đầu thì dựng kho mới.
    vault_folder: Option<String>,
    /// Tác giả đã chọn «Tạo kho mới»: chỉ khi đó thư mục chưa có trong sổ mới được dựng kho (P-E71).
    #[serde(default)]
    #[cfg_attr(test, ts(optional, as = "Option<bool>"))]
    create_new: bool,
    /// Bản làm việc lấy từ `vault_registry_list`, khi hai bản cùng trỏ một thư mục kho (P-C47).
    #[serde(default)]
    #[cfg_attr(test, ts(optional))]
    workspace: Option<String>,
}

/// Kết quả mở kho qua IPC (Hợp đồng §2): đã mở, không có kho nào để tự mở, hoặc thư mục chưa phải kho
/// của máy này. `Unknown` chỉ đọc: không ghi sổ, không dựng gì, không đổi lượt mở gần nhất.
#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(tag = "status", rename_all = "snake_case")]
pub(crate) enum VaultOpenRes {
    Opened {
        /// Kho chỉ đọc cũ có thể chưa có dòng thông tin.
        vault_id: Option<Uuid>,
        /// Phiên bản định dạng của bản làm việc.
        format_version: i32,
        /// Khóa đã ghi mà bản lõi này chưa nhận biết.
        unknown_capabilities: Vec<String>,
        /// Trạng thái kho trên máy; đổi tên vì `status` là nhãn kết quả (B05-Q15).
        vault_status: VaultStatusSnapshot,
    },
    Cancelled,
    Unknown {
        vault_folder: String,
        backup: VaultFolderBackup,
    },
}

/// Bản sao lưu nhận ra trong thư mục chưa có trong sổ. Nội dung gói chỉ được kiểm khi phục hồi.
#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(tag = "kind", rename_all = "snake_case")]
pub(crate) enum VaultFolderBackup {
    Library {
        /// Thế hệ mới đứng trước, luôn có ít nhất một.
        generations: Vec<VaultFolderGeneration>,
        /// Có bản mới hơn thế hệ đầu nhưng không đọc được.
        newer_unreadable: bool,
        /// Thư mục còn gói của kho khác, kể cả khi gói đó không đọc được.
        other_vaults: bool,
        /// Kho của gói đã có trên máy này: mở thư mục này thay vì phục hồi.
        registered_folder: Option<String>,
    },
    StoriesOnly,
    Unreadable {
        error: AppError,
    },
    None,
}

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultFolderGeneration {
    #[serde(flatten)]
    generation: VaultBackupGeneration,
    /// Số Truyện đang hoạt động lúc chụp; gói cũ không có.
    story_count: Option<u32>,
}

/// Dò thư mục chưa có trong sổ. Gọi khi đã nhả khóa sổ: ổ chậm không giữ các lượt mở khác.
fn inspect_folder(data: &Path, folder: &str) -> Result<VaultFolderBackup, AppError> {
    let found = discover_backup(Path::new(folder), &SystemClock::default())?;
    let registered_folder = match &found {
        FoundBackup::Library(library) => Registry::peek(data)?
            .file
            .vaults
            .iter()
            .find(|entry| entry.vault_id == library.vault_id)
            .map(|entry| entry.folder.clone()),
        _ => None,
    };
    Ok(folder_backup(found, registered_folder))
}

fn folder_backup(found: FoundBackup, registered_folder: Option<String>) -> VaultFolderBackup {
    let library = match found {
        FoundBackup::Library(library) => library,
        FoundBackup::StoriesOnly => return VaultFolderBackup::StoriesOnly,
        FoundBackup::Unreadable(error) => return VaultFolderBackup::Unreadable { error },
        FoundBackup::None => return VaultFolderBackup::None,
    };
    VaultFolderBackup::Library {
        registered_folder,
        generations: library
            .generations
            .into_iter()
            .map(|found| VaultFolderGeneration {
                generation: VaultBackupGeneration::from(found.generation).with_later(found.later),
                story_count: found.story_count,
            })
            .collect(),
        newer_unreadable: library.newer_unreadable,
        other_vaults: library.other_vaults,
    }
}

impl From<opening::VaultOpenRes> for VaultOpenRes {
    fn from(res: opening::VaultOpenRes) -> Self {
        Self::Opened {
            vault_id: res.vault_id,
            format_version: res.format_version,
            unknown_capabilities: res.unknown_capabilities,
            vault_status: res.status,
        }
    }
}

/// Mở kho. Mỗi kho có bản làm việc riêng ở `<vùng dữ liệu>/vaults/<vault_id>/` (B05-Q1); sổ đăng ký
/// kho ánh xạ thư mục kho sang bản làm việc (MHT-05). Bỏ trống thư mục thì mở kho mở thành công gần
/// nhất, kể cả khi thư mục kho vắng (`folder_exists = false`, P-E76). Máy chưa từng có kho thì dựng kho ở
/// chỗ mặc định, hoặc trả `unknown` khi chỗ đó có bản sao lưu (P-E78); còn lại trả `cancelled`. Lệnh
/// không bao giờ tự bật hộp chọn (P-E71). Thư mục chưa có trong sổ mà không kèm `create_new` thì chỉ dò
/// và trả `unknown`. Lỗi của lõi trả nguyên mã.
#[tauri::command(async)]
pub(crate) fn vault_open<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
    req: VaultOpenReq,
) -> Result<VaultOpenRes, AppError> {
    let res = open_vault(&state, req)?;
    if let Ok(session) = state.session() {
        session.automatic.announce_to(&app);
    }
    Ok(res)
}

/// Thân của `vault_open`, tách ra để bộ thử gọi trực tiếp từ nhiều luồng.
pub(crate) fn open_vault(state: &AppState, req: VaultOpenReq) -> Result<VaultOpenRes, AppError> {
    let data = state.data_directory();
    let Some(folder) = req.vault_folder else {
        return open_at_startup(state, data, req.op_id);
    };
    let key = registry_key(&folder)?;
    let mut registry = lock_to_open(state, data)?;
    let found = match &req.workspace {
        Some(workspace) => registry.find_workspace(&key, workspace),
        None => registry.find(&key),
    };
    if let Some(entry) = found {
        registry.check_not_replacing(entry.vault_id, |id| state.jobs.is_running(id))?;
        // Nhả khóa sổ rồi mới lấy khóa của đúng kho đó.
        drop(registry);
        record_attempt(state, &key)?;
        return open_entry(state, data, &entry, req.op_id);
    }
    if req.workspace.is_some() {
        return Err(AppError::new("vault.not_found").with_detail("Workspace is not registered"));
    }
    if let Some(error) = registry.unfinished_error(&key) {
        record_attempt(state, &key)?;
        return Err(error);
    }
    registry.release_restores(|id| state.jobs.is_running(id))?;
    if registry.file.restores.blocks_folder(&key) {
        record_attempt(state, &key)?;
        return Err(AppError::new("vault.locked").with_detail("Vault restore owns this folder"));
    }
    if !req.create_new {
        drop(registry);
        if !Path::new(&key).is_dir() {
            record_attempt(state, &key)?;
            return Err(AppError::new("vault.not_found").with_detail("Vault folder is missing"));
        }
        return Ok(VaultOpenRes::Unknown {
            backup: inspect_folder(data, &key)?,
            vault_folder: key,
        });
    }
    registry.check_free(Path::new(&key))?;
    record_attempt(state, &key)?;
    // Dựng mới dưới khóa sổ, để hai lượt mở cùng thư mục chỉ dựng một bản làm việc. Mục chốt rồi mới
    // mở như mọi kho đã có; chỉ lượt mở đó tăng `open_seq` (P-B11, bất biến 3).
    let entry = registry.create(key, folder, req.op_id)?;
    drop(registry);
    open_entry(state, data, &entry, req.op_id)
}

/// Mở kho lúc khởi động. Máy chưa từng có kho thì dựng kho đầu tiên ở chỗ mặc định (P-E78).
fn open_at_startup(state: &AppState, data: &Path, op_id: OpId) -> Result<VaultOpenRes, AppError> {
    let mut registry = lock_to_open(state, data)?;
    // Trang giao diện tải lại trong cùng lần chạy thì ở nguyên kho đang mở, kể cả kho bản sao (P-G43).
    let current = state.session().ok().and_then(|session| {
        registry
            .file
            .vaults
            .iter()
            .find(|entry| Some(entry.vault_id) == session.vault_id)
            .cloned()
    });
    let entry = if let Some(entry) = current.or_else(|| registry.startup_entry()) {
        registry.check_not_replacing(entry.vault_id, |id| state.jobs.is_running(id))?;
        entry
    } else {
        // Mất cả sổ lẫn kho đọc được: nói đúng lỗi của bản làm việc để tác giả biết cần phục hồi (P-C47, ca 2).
        if let Some(error) = registry.nothing_readable() {
            return Err(error);
        }
        // Giữ khóa sổ từ lúc xét tới lúc dựng xong, để hai lượt mở đầu tiên chỉ dựng một kho.
        if !registry.never_used()? {
            return Ok(VaultOpenRes::Cancelled);
        }
        match first_run::choose(state.home_folders(), op_id)? {
            None => return Ok(VaultOpenRes::Cancelled),
            Some(Home::HasBackup(folder)) => {
                drop(registry);
                return Ok(VaultOpenRes::Unknown {
                    backup: inspect_folder(data, &folder)?,
                    vault_folder: folder,
                });
            }
            Some(Home::Ready(folder)) => registry.create(registry_key(&folder)?, folder, op_id)?,
        }
    };
    drop(registry);
    // Kho gần nhất không mở được thì trả đúng lỗi: tự sang hộp chọn hay kho khác sẽ giấu mất bản
    // đang viết (P-E76, bất biến 3, 4).
    record_attempt(state, &entry.folder)?;
    open_entry(state, data, &entry, op_id)
}

/// Khóa sổ ở đường mở kho. Sổ không phải bản chính thì để lại một dòng chẩn đoán mỗi lần chạy (P-C47, ca 1).
fn lock_to_open(state: &AppState, data: &Path) -> Result<Registry, AppError> {
    let registry = Registry::lock(data)?;
    if registry.recovery.is_some() {
        state.report_damaged_registry();
    }
    Ok(registry)
}

const VAULTS_DIRECTORY: &str = "vaults";
const STAGING_DIRECTORY: &str = "vaults.staging";
const REGISTRY_FILE: &str = "vaults.json";

/// Bước dựng kho mới, ở đường tạo lẫn đường phục hồi. Bộ thử ngắt lượt mở ngay sau một bước, như
/// tiến trình bị dừng ở đó: lượt bị ngắt trả lỗi mà không dọn gì.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CreateStep {
    /// Đã ghi mục `pending` vào sổ.
    Pending,
    /// Bản làm việc tạm đã dựng và gắn thư mục kho.
    Built,
    /// `vault_id` đã ghi bền vào `pending`, chưa đổi tên.
    VaultIdSaved,
    /// Thư mục tạm đã đổi tên theo `vault_id`, mục chưa chốt.
    Renamed,
    /// Mục đã chốt trong sổ, lượt mở chưa trả kết quả.
    Committed,
    /// Lượt mở đã mở được bản làm việc, chưa giữ phiên.
    WorkspaceOpened,
}

#[cfg(test)]
thread_local! {
    pub(crate) static CRASH_AFTER: std::cell::Cell<Option<CreateStep>> =
        const { std::cell::Cell::new(None) };
}

/// Điểm ngắt chỉ nổ một lần: nổ xong thì xóa, để bộ thử biết lượt đã thực sự đi tới bước đó.
fn checkpoint(step: CreateStep) -> Result<(), AppError> {
    #[cfg(test)]
    if CRASH_AFTER.with(std::cell::Cell::get) == Some(step) {
        CRASH_AFTER.with(|crash| crash.set(None));
        return Err(interruption());
    }
    let _ = step;
    Ok(())
}

#[cfg(test)]
const INTERRUPTION: &str = "Interrupted by test";

#[cfg(test)]
fn interruption() -> AppError {
    AppError::new("internal.bug").with_detail(INTERRUPTION)
}

/// Lỗi do bộ thử ngắt: tiến trình coi như đã dừng, nên lượt gọi không được đi tiếp như với lỗi thật.
fn is_interruption(error: &AppError) -> bool {
    #[cfg(test)]
    return error.detail.as_deref() == Some(INTERRUPTION);
    #[cfg(not(test))]
    {
        let _ = error;
        false
    }
}

/// Mở bản làm việc của một mục trong sổ, giữ làm phiên và ghi lại lần mở thành công. Thư mục kho vắng
/// không chặn: bản làm việc nằm ở vùng dữ liệu của app, `folder_exists` báo cho giao diện (P-E76).
fn open_entry(
    state: &AppState,
    data: &Path,
    entry: &RegistryEntry,
    op_id: OpId,
) -> Result<VaultOpenRes, AppError> {
    let (vault, res) = open_registered(&entry.workspace_directory(data), entry.vault_id, op_id)?;
    checkpoint(CreateStep::WorkspaceOpened)?;
    // Giữ phiên trước rồi mới ghi thứ tự mở (P-B11, bất biến 3): bị ngắt trước khi giữ phiên thì kho
    // mở gần nhất không đổi; bị ngắt sau khi ghi thì coi như kho đã mở.
    state
        .keep_session(res.vault_id, vault.clone())?
        .request_search_update();
    Registry::lock(data)?.record(entry.clone())?;
    machine_settings::keep_copy(data, res.vault_id, &vault);
    fill_wiki_defaults(&vault);
    Ok(res.into())
}

/// Bù trường và mục mặc định của Wiki sau khi việc chính đã xong. Lỗi ở đây không làm hỏng việc
/// chính: phạm vi còn thiếu được bù ở lần mở kho sau.
pub(crate) fn fill_wiki_defaults(vault: &Vault) {
    let _ = utc_now_ms().and_then(|now| initialize_missing_scopes(vault, now));
}

/// Xét lại việc Cần xử lý của các Truyện vừa nhập hoặc vừa bật lại công cụ, sau khi việc chính đã
/// xong. Mỗi Truyện một giao dịch: Truyện lỗi không chặn Truyện sau và không làm hỏng việc chính.
pub(crate) fn recheck_stories(vault: &Vault, stories: &[StoryId]) {
    if vault.is_read_only() {
        return;
    }
    for &story_id in stories {
        let _ = lib_story_get(vault, LibStoryGetReq { story_id })
            .and_then(|story| module_hooks::recheck(vault, story.context_id, utc_now_ms()?));
    }
}

/// Mở bản làm việc của một kho trong sổ. Bản đã mất thì báo ngay, không để lõi dựng kho trống vào chỗ đó. Tệp
/// có thể chỉ đang bị phần mềm khác giữ: phép kiểm chờ nó nhả rồi mở lại một lần (P-G11, ca 2, 6b). Kho trống
/// nằm ở chỗ kho đã mất thì lõi đòi thư mục kho (`input.invalid`): với tác giả đó là kho không đọc được.
fn open_registered(
    workspace: &Path,
    vault_id: Uuid,
    op_id: OpId,
) -> Result<(Vault, opening::VaultOpenRes), AppError> {
    if !Vault::has_workspace(workspace)? {
        return Err(AppError::new("io.unreadable").with_detail("Vault workspace is missing"));
    }
    let failure = match open_workspace(workspace, op_id) {
        Err(error)
            if matches!(
                error.code.as_str(),
                "io.unreadable" | "db.integrity" | "input.invalid"
            ) =>
        {
            error
        }
        result => return result,
    };
    match Vault::check_workspace(workspace, vault_id, &SystemClock::default())? {
        WorkspaceHealth::Sound => open_workspace(workspace, op_id),
        WorkspaceHealth::Damaged if failure.code == "input.invalid" => {
            Err(AppError::new("io.unreadable").with_detail("Workspace does not hold this vault"))
        }
        WorkspaceHealth::Damaged | WorkspaceHealth::Busy => Err(failure),
    }
}

/// Mở bản làm việc đã gắn thư mục kho. Bản chưa gắn (sổ hỏng hoặc thư mục bị xóa) là lỗi của lõi.
fn open_workspace(
    workspace: &Path,
    op_id: OpId,
) -> Result<(Vault, opening::VaultOpenRes), AppError> {
    opening::vault_open(opening::VaultOpenReq {
        op_id,
        workspace_directory: utf8(workspace)?,
        vault_folder: None,
    })
}

/// `vault_id` của bản làm việc tạm nếu nó đã dựng đủ (mở được và đã gắn thư mục kho), rồi đóng lại.
fn built_vault_id(staging: &Path, op_id: OpId) -> Option<Uuid> {
    if !staging.is_dir() {
        return None;
    }
    let (_, res) = open_workspace(staging, op_id).ok()?;
    res.status.vault_folder.as_ref()?;
    res.vault_id
}

fn utf8(path: &Path) -> Result<String, AppError> {
    path.to_str().map(str::to_owned).ok_or_else(|| {
        AppError::new("io.permission").with_detail("Workspace directory is not valid UTF-8")
    })
}

/// Khóa của sổ: đường dẫn tuyệt đối như lõi lưu đích của kho (`absolute`, không giải liên kết).
fn registry_key(folder: &str) -> Result<String, AppError> {
    absolute(folder)?
        .into_os_string()
        .into_string()
        .map_err(|_| AppError::new("input.invalid").with_detail("Vault folder is not valid UTF-8"))
}

/// Một kho trong sổ: thư mục kho, `vault_id`, thư mục bản làm việc (tên dưới `vaults/`), số thứ tự
/// lần mở thành công cuối và giờ UTC của lần đó (chỉ để hiển thị, MHT-04). Kho mới được chốt mà chưa
/// mở thành công lần nào có `open_seq` = 0 và chưa có giờ mở (`null`) (P-B11, bất biến 3).
#[derive(Clone, Debug, Serialize, Deserialize)]
struct RegistryEntry {
    folder: String,
    vault_id: Uuid,
    workspace: String,
    open_seq: u64,
    last_opened_utc_ms: Option<UtcMs>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    copy_of: Option<CopyOf>,
    /// Kho đã thay kho này làm kho chính. Một mục không mang cả hai dấu trỏ về cùng một kho.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    replaced_by: Option<Uuid>,
    /// Lượt lưu có chữ mới sau cùng ở kho này (P-F88, ca 24). Sổ cũ không có.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    last_written_utc_ms: Option<UtcMs>,
}

impl RegistryEntry {
    /// Mục của kho chưa có trong sổ, với bản làm việc ở chỗ theo mã kho.
    fn unlisted(vault_id: Uuid, folder: String) -> Self {
        Self {
            folder,
            vault_id,
            workspace: vault_id.to_string(),
            open_seq: 0,
            last_opened_utc_ms: None,
            copy_of: None,
            replaced_by: None,
            last_written_utc_ms: None,
        }
    }

    fn workspace_directory(&self, data: &Path) -> PathBuf {
        data.join(VAULTS_DIRECTORY).join(&self.workspace)
    }
}

/// Dấu của kho dựng từ bản sao lưu của một kho đang có trên máy (P-G43).
#[derive(Clone, Debug, Serialize, Deserialize)]
struct CopyOf {
    source_vault_id: Uuid,
    backup_utc_ms: UtcMs,
}

/// Ý định dựng kho, ghi trước khi đổi tên thư mục tạm (MHT-05 (a)). `vault_id` có sau khi dựng xong.
#[derive(Clone, Debug, Serialize, Deserialize)]
struct PendingEntry {
    folder: String,
    op_id: OpId,
    staging: String,
    vault_id: Option<Uuid>,
}

#[derive(Default, Serialize, Deserialize)]
struct RegistryFile {
    /// Số thứ tự của lần mở thành công sau cùng; tăng mỗi lần mở (MHT-05 (b)).
    open_seq: u64,
    vaults: Vec<RegistryEntry>,
    pending: Vec<PendingEntry>,
    #[serde(default, skip_serializing_if = "restore::Restores::is_empty")]
    restores: restore::Restores,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    relink: Option<relink::PendingRelink>,
}

/// Sổ đăng ký kho trên máy (MHT-05), đọc và ghi dưới khóa tệp ngắn `vaults.lock` của riêng sổ.
/// Khóa nhả khi giá trị bị hủy. Tên khóa theo mẫu `workspace.sqlite3.lock` của N1.
struct Registry {
    data: PathBuf,
    file: RegistryFile,
    /// Nội dung bản chính đang nằm trên đĩa, để lần thay sổ kế giữ lại làm bản liền trước.
    current: Option<Vec<u8>>,
    /// Có khi sổ này đọc từ bản liền trước hoặc dựng lại từ `vaults/`.
    recovery: Option<Recovery>,
    /// Lỗi của từng bản làm việc còn trong `vaults/` mà chưa vào sổ được.
    unreadable: Vec<AppError>,
    /// Việc dở chưa làm nốt được ở lần khóa này. Việc còn trong sổ nên lần khóa sau thử lại.
    unfinished: Vec<Unfinished>,
    _lock: File,
}

/// Lượt dựng hay phục hồi chưa đưa được kho vào sổ, và lý do.
struct Unfinished {
    folder: String,
    error: AppError,
}

impl Registry {
    /// Lấy khóa sổ, đọc sổ rồi xử lý lượt dựng kho bị ngắt trước đó. Việc dở của một kho không làm nốt được thì
    /// chỉ chặn kho đó (P-C47, bất biến 2).
    fn lock(data: &Path) -> Result<Self, AppError> {
        let mut registry = Self::peek(data)?;
        registry.recover()?;
        registry.recover_restores();
        // Kho nối dở vẫn có trong sổ: lượt mở chính nó sẽ trả lỗi của nó, ở đây không cần nhớ.
        if let Err(error) = registry.recover_relink()
            && is_interruption(&error)
        {
            return Err(error);
        }
        Ok(registry)
    }

    /// Đọc dưới khóa sổ mà không động tới các mục đang dựng hoặc thay tệp sổ.
    /// Khởi tạo tệp khóa khi cần để đường đọc và đường ghi luôn khóa cùng một tệp.
    fn peek(data: &Path) -> Result<Self, AppError> {
        let lock = Self::lock_file(data)?;
        FileExt::lock_exclusive(&lock)?;
        Self::read(data, lock)
    }

    /// Như `peek` nhưng không chờ: rỗng khi lượt khác đang giữ sổ.
    fn try_peek(data: &Path) -> Result<Option<Self>, AppError> {
        let lock = Self::lock_file(data)?;
        match FileExt::try_lock_exclusive(&lock) {
            Ok(()) => Self::read(data, lock).map(Some),
            Err(error) if error.kind() == fs2::lock_contended_error().kind() => Ok(None),
            Err(error) => Err(error.into()),
        }
    }

    fn lock_file(data: &Path) -> Result<File, AppError> {
        fs::create_dir_all(data)?;
        Ok(OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(data.join(VAULTS_DIRECTORY).with_extension("lock"))?)
    }

    /// Đọc sổ khi đã giữ khóa.
    fn read(data: &Path, lock: File) -> Result<Self, AppError> {
        let loaded = registry_file::load(data)?;
        Ok(Self {
            data: data.to_path_buf(),
            file: loaded.file,
            current: loaded.current,
            recovery: loaded.recovery,
            unreadable: loaded.unreadable,
            unfinished: Vec::new(),
            _lock: lock,
        })
    }

    /// Kho ở `folder`. Hai bản làm việc cùng thư mục thì lấy bản mở gần nhất.
    fn find(&self, folder: &str) -> Option<RegistryEntry> {
        self.at_folder(folder)
            .max_by_key(|entry| entry.open_seq)
            .cloned()
    }

    fn find_workspace(&self, folder: &str, workspace: &str) -> Option<RegistryEntry> {
        self.at_folder(folder)
            .find(|entry| entry.workspace == workspace)
            .cloned()
    }

    fn at_folder(&self, folder: &str) -> impl Iterator<Item = &RegistryEntry> {
        self.file.vaults.iter().filter(move |entry| {
            entry.folder == folder
                || self
                    .file
                    .restores
                    .matches_registered(entry.vault_id, &entry.folder, folder)
        })
    }

    fn unfinished_error(&self, folder: &str) -> Option<AppError> {
        self.unfinished
            .iter()
            .find(|unfinished| restore::same_folder(&unfinished.folder, folder))
            .map(|unfinished| unfinished.error.clone())
    }

    /// Danh sách dựng lại từ `vaults/`, chưa kho nào được chọn. Lượt phục hồi có thể đã ghi danh sách đó xuống đĩa:
    /// sổ chưa có lần mở nào mà có nhiều kho, hay còn bản không đọc được, thì vẫn là danh sách ấy.
    fn is_rebuilt(&self) -> bool {
        self.recovery
            .as_ref()
            .is_some_and(|recovery| recovery.rebuilt)
            || self.file.open_seq == 0 && self.file.vaults.len() + self.unreadable.len() > 1
            || self.nothing_readable().is_some()
    }

    fn nothing_readable(&self) -> Option<AppError> {
        self.unreadable
            .first()
            .filter(|_| self.file.vaults.is_empty())
            .cloned()
    }

    /// Mục có `open_seq` lớn nhất trong các kho đã mở thành công ít nhất một lần (`open_seq` > 0).
    /// Kho bản sao và kho cũ chỉ được chọn khi không còn kho nào khác (P-G43, ca 8c).
    fn most_recent(&self) -> Option<RegistryEntry> {
        self.file
            .vaults
            .iter()
            .filter(|entry| entry.open_seq > 0)
            .max_by_key(|entry| (self.primary(entry).is_none(), entry.open_seq))
            .cloned()
    }

    /// Dấu bản sao còn hiệu lực và kho gốc của nó. Kho gốc không còn trong sổ thì hết là bản sao;
    /// thư mục của kho gốc tạm vắng thì vẫn còn.
    fn original(&self, entry: &RegistryEntry) -> Option<(&RegistryEntry, UtcMs)> {
        let copy = entry.copy_of.as_ref()?;
        let source = self
            .file
            .vaults
            .iter()
            .find(|source| source.vault_id == copy.source_vault_id)?;
        Some((source, copy.backup_utc_ms))
    }

    /// Kho chính của một kho bản sao hay kho cũ: đi theo dấu tới kho không còn dấu. Rỗng khi chính nó là kho
    /// chính. Dấu trỏ tới kho không còn trong sổ thì không tính.
    fn primary(&self, entry: &RegistryEntry) -> Option<&RegistryEntry> {
        let next = |entry: &RegistryEntry| {
            let replaced = entry
                .replaced_by
                .and_then(|id| self.file.vaults.iter().find(|entry| entry.vault_id == id));
            replaced.or_else(|| self.original(entry).map(|(source, _)| source))
        };
        let mut found = next(entry)?;
        // Mỗi bước tới một kho khác; giới hạn để sổ bị sửa tay thành vòng không làm treo app.
        for _ in 0..self.file.vaults.len() {
            match next(found) {
                Some(further) => found = further,
                None => break,
            }
        }
        (found.vault_id != entry.vault_id).then_some(found)
    }

    /// Ghi một lần mở thành công: tăng `open_seq`, chỉ thay mục của đúng bản làm việc này (P-C47, ca 2c).
    fn record(&mut self, entry: RegistryEntry) -> Result<(), AppError> {
        self.file.open_seq += 1;
        let entry = self
            .file
            .vaults
            .iter()
            .find(|current| current.workspace == entry.workspace)
            .cloned()
            .unwrap_or(entry);
        let entry = RegistryEntry {
            open_seq: self.file.open_seq,
            last_opened_utc_ms: Some(utc_now_ms()?),
            ..entry
        };
        self.file
            .vaults
            .retain(|kept| kept.workspace != entry.workspace);
        self.file.vaults.push(entry);
        self.save()
    }

    /// Dựng bản làm việc mới: ghi `pending`, dựng ở thư mục tạm `vaults.staging/<op_id>`, rồi hoàn tất
    /// như đường phục hồi (`settle`). Trả mục đã chốt, chưa mở; lỗi dựng trả nguyên mã của lõi.
    fn create(
        &mut self,
        folder: String,
        vault_folder: String,
        op_id: OpId,
    ) -> Result<RegistryEntry, AppError> {
        let staging_name = op_id.0.to_string();
        let staging = self.data.join(STAGING_DIRECTORY).join(&staging_name);
        self.file.pending.push(PendingEntry {
            folder,
            op_id,
            staging: staging_name,
            vault_id: None,
        });
        self.save()?;
        checkpoint(CreateStep::Pending)?;
        fs::create_dir_all(self.data.join(STAGING_DIRECTORY))?;
        #[cfg(test)]
        crate::tests::seed_workspace(&staging, op_id);
        let built = opening::vault_open(opening::VaultOpenReq {
            op_id,
            workspace_directory: utf8(&staging)?,
            vault_folder: Some(vault_folder),
        });
        let vault_id = match built {
            Ok((vault, res)) => {
                drop(vault);
                res.vault_id.ok_or_else(|| {
                    AppError::new("internal.bug").with_detail("New workspace has no vault_id")
                })
            }
            Err(error) => Err(error),
        };
        let vault_id = match vault_id {
            Ok(vault_id) => vault_id,
            Err(error) => {
                // Dựng không xong (thư mục kho sai...): bỏ ý định; dọn được hay không, lần khóa sau xử lý.
                let _ = self.recover();
                return Err(error);
            }
        };
        checkpoint(CreateStep::Built)?;
        // Mục vừa thêm đứng cuối; đứng trước nó chỉ còn lượt dở của kho khác.
        let index = self.file.pending.len().saturating_sub(1);
        self.settle(index, Some(vault_id))?.ok_or_else(|| {
            AppError::new("internal.bug").with_detail("Built workspace was not committed")
        })
    }

    /// Hoàn tất hoặc bỏ các mục `pending` (lượt dựng bị ngắt; lượt đang dựng luôn giữ khóa sổ) và
    /// dọn thư mục tạm không mục nào trỏ tới.
    fn recover(&mut self) -> Result<(), AppError> {
        let staging_root = self.data.join(STAGING_DIRECTORY);
        if self.file.pending.is_empty() && !staging_root.exists() {
            return Ok(());
        }
        let mut index = 0;
        while let Some(pending) = self.file.pending.get(index) {
            let (op_id, folder) = (pending.op_id, pending.folder.clone());
            if let Err(error) = self.settle(index, None) {
                if is_interruption(&error) {
                    return Err(error);
                }
                self.unfinished.push(Unfinished { folder, error });
                // Mục chưa chốt thì còn nguyên chỗ; bỏ qua nó để lần khóa sau thử lại.
                if self
                    .file
                    .pending
                    .get(index)
                    .is_some_and(|kept| kept.op_id == op_id)
                {
                    index += 1;
                }
            }
        }
        // Mọi thư mục tạm không mục nào trỏ tới là rác. Dọn được hay không cũng không chặn lượt mở.
        if let Ok(entries) = fs::read_dir(&staging_root) {
            for entry in entries.flatten() {
                let name = entry.file_name();
                if self
                    .file
                    .pending
                    .iter()
                    .all(|kept| name != kept.staging.as_str())
                {
                    let _ = fs::remove_dir_all(entry.path());
                }
            }
        }
        Ok(())
    }

    /// Đưa mục `pending` thứ `index` tới kết cục, dùng chung cho đường tạo (`built` là `vault_id` vừa dựng)
    /// và đường phục hồi. Mỗi bước là một lần ghi bền, và mọi trạng thái đĩa giữa hai bước đều tiếp tục
    /// được từ `pending` (P-B11, bất biến 1–2):
    /// 1. ghi `vault_id` vào `pending` nếu chưa ghi, trước mọi lần đổi tên;
    /// 2. đổi tên thư mục tạm thành `vaults/<vault_id>` nếu chưa đổi;
    /// 3. bỏ `pending` và công bố mục trong cùng một lần thay sổ.
    ///
    /// Không biết được `vault_id` (bản tạm chưa dựng đủ) thì bỏ mục; thư mục tạm thành rác. Mục chốt
    /// ở đây chưa phải lần mở: `open_seq` giữ 0, chưa có giờ mở, không đổi "mở gần nhất" (bất biến 3).
    fn settle(
        &mut self,
        index: usize,
        built: Option<Uuid>,
    ) -> Result<Option<RegistryEntry>, AppError> {
        let Some(pending) = self.file.pending.get(index).cloned() else {
            return Ok(None);
        };
        let staging = self.data.join(STAGING_DIRECTORY).join(&pending.staging);
        let vault_id = pending
            .vault_id
            .or(built)
            .or_else(|| built_vault_id(&staging, pending.op_id));
        let Some(vault_id) = vault_id else {
            self.file.pending.remove(index);
            self.save()?;
            return Ok(None);
        };
        if pending.vault_id.is_none() {
            self.file.pending[index].vault_id = Some(vault_id);
            self.save()?;
            checkpoint(CreateStep::VaultIdSaved)?;
        }
        let workspace = self.data.join(VAULTS_DIRECTORY).join(vault_id.to_string());
        if staging.is_dir() && !workspace.exists() {
            fs::create_dir_all(self.data.join(VAULTS_DIRECTORY))?;
            fs::rename(&staging, &workspace)?;
            checkpoint(CreateStep::Renamed)?;
        }
        self.file.pending.remove(index);
        if !workspace.is_dir() {
            // Cả thư mục tạm lẫn bản làm việc đều không còn: không có gì để chốt.
            self.save()?;
            return Ok(None);
        }
        let entry = RegistryEntry {
            folder: pending.folder,
            vault_id,
            workspace: vault_id.to_string(),
            open_seq: 0,
            last_opened_utc_ms: None,
            copy_of: None,
            replaced_by: None,
            last_written_utc_ms: None,
        };
        self.file
            .vaults
            .retain(|kept| kept.workspace != entry.workspace);
        self.file.vaults.push(entry.clone());
        self.save()?;
        checkpoint(CreateStep::Committed)?;
        Ok(Some(entry))
    }

    /// Thay sổ bền và giữ bản liền trước (P-C47, ca 1, 3).
    fn save(&mut self) -> Result<(), AppError> {
        let bytes = serde_json::to_vec_pretty(&self.file)
            .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?;
        registry_file::replace(&self.data, self.current.as_deref(), &bytes)?;
        self.current = Some(bytes);
        Ok(())
    }
}

/// Trạng thái kho đang mở. Đường dẫn chỉ định phải trùng đích đã lưu, nếu không trả `vault.not_found`.
#[tauri::command]
pub(crate) fn vault_status(
    state: State<'_, AppState>,
    req: VaultStatusReq,
) -> Result<VaultStatusRes, AppError> {
    let session = state.session()?;
    let status = opening::vault_status(&session.vault, opening::VaultStatusReq { path: req.path })?;
    Ok(VaultStatusRes {
        folder_exists: status.folder_exists,
        read_only: status.read_only,
        last_backup_utc_ms: status.last_backup_utc_ms,
    })
}

#[cfg(test)]
mod app_info_tests {
    use super::build_commit;

    #[test]
    fn a_build_without_a_commit_says_so() {
        assert_eq!(build_commit(""), None);
        assert_eq!(build_commit("a1b2c3d4"), Some("a1b2c3d4".to_owned()));
    }
}
