//! Cầu IPC A16. Bên lõi giữ hàng đợi, chụp dữ liệu và xác thực thế hệ đã công bố.

use std::{
    path::{Component, Path, PathBuf, Prefix},
    time::Instant,
};

use chrono::{Local, Offset};
use lilikan_core::foundation::n6_framework::{
    configuration::{CfgLocalGetReq, CfgLocalSetReq, cfg_local_get, cfg_local_set},
    session_recorder::{last_recorded_utc_ms, writing_stamp},
};
use lilikan_core::{
    common::{clock::SystemClock, error::AppError, id::OpId},
    foundation::n1_vault::{
        backup::{
            Backup, BackupCoverage, BackupGeneration, BackupPolicy, BackupRequest, BackupState,
            DependencyStamp, GenerationJournal, JournalMark, JournalMarkReader, LaterWriting,
            UnreadableGeneration, UnreadableReason, check_location, later_writing,
        },
        opening::{self, VaultStatusReq, VaultStatusRes},
        package::{CodecRegistry, PackageCodec, PackageScope},
        storage::Vault,
    },
    modules::{
        m02_wiki::shared_wiki_stamp,
        m08_journey::{journey_stamp, last_journey_write_utc_ms},
    },
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use tauri::{AppHandle, Runtime, State};
use uuid::Uuid;

use super::automatic::notify_changed;
use crate::{
    import_export::choose_path,
    jobs::JobSubmission,
    state::AppState,
    vault::{machine_settings, package_scope::VaultPackageScope, restore::same_folder},
};

#[derive(Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultBackupNowReq {
    op_id: OpId,
    #[serde(default)]
    destination: Option<String>,
    scope: VaultPackageScope,
}

#[derive(Serialize)]
#[serde(transparent)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultBackupNowRes(JobSubmission);

/// Nhận việc sao lưu theo phạm vi và trả ID. Lõi chốt biên nhận và đọc cờ hủy.
#[tauri::command(async)]
pub(crate) fn vault_backup_now<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
    req: VaultBackupNowReq,
) -> Result<VaultBackupNowRes, AppError> {
    let session = state.session();
    let saved = if req.destination.is_none() {
        session
            .as_ref()
            .ok()
            .map(|session| saved_destination(&session.vault))
            .transpose()?
            .flatten()
    } else {
        None
    };
    let requested = req.destination.or(saved);
    let picked = requested.is_none();
    let Some(destination) = choose_path(requested, || state.pick_folder())? else {
        return Ok(VaultBackupNowRes(JobSubmission::Cancelled));
    };
    let session = session?;
    let vault = session.vault.clone();
    let job_id = req.op_id.0;
    let identity = json!(["vault_backup_now", session.vault_id, destination, req.scope]);
    let codec = state.extra_codec();
    let automatic = session.automatic.clone();
    let vault_id = session.vault_id;
    let data = state.data_directory().clone();
    state.jobs.start(
        job_id,
        identity,
        Some(vault.clone()),
        true,
        || {
            if session.vault.is_read_only() {
                return Err(AppError::new("vault.read_only"));
            }
            Ok(())
        },
        move |cancel| {
            let started = Instant::now();
            // Trước mọi bước vào hàng của lõi, để lượt tự chụp Toàn Thư viện đang chạy dừng ngay.
            let _turn = automatic.begin_manual();
            let clock = SystemClock::default();
            let backup = Backup::new(&vault, &clock);
            let (codecs, _) = super::package_codecs()?;
            let codecs = with_extra_codec(codecs, codec.as_deref())?;
            let scope = PackageScope::from(req.scope);
            automatic.settle_journal(scope);
            let result =
                with_backup_request(&destination, scope, manual_policy(scope), |request| {
                    refuse_missing_vault_folder(&vault, &destination)?;
                    if picked {
                        // A16 kiểm cả đường dẫn đã phân giải trước khi N6 ghi đích mới.
                        backup.status(request)?;
                        let path = destination.to_str().ok_or_else(|| {
                            AppError::new("input.invalid").with_detail("Invalid backup path")
                        })?;
                        cfg_local_set(
                            &vault,
                            CfgLocalSetReq {
                                op_id: req.op_id,
                                key: DESTINATION.into(),
                                target: None,
                                value: json!(path),
                            },
                            crate::state::utc_now_ms()?,
                        )?;
                        automatic.destination_saved(path);
                        machine_settings::keep_copy(&data, vault_id, &vault);
                    }
                    backup.run(job_id, request, &codecs, cancel)
                });
            let active = active_destination(&vault).unwrap_or_default();
            let current = active
                .path
                .as_deref()
                .filter(|saved| Path::new(saved) == destination);
            // Thư mục kho mất giữa lượt là tạm dừng, không phải lỗi của nơi lưu (P-E75).
            let paused = result.is_err() && current.is_some() && active.is_paused();
            if let Err(error) = &result
                && !paused
            {
                automatic.report_failure(started, error);
            }
            // Chỉ nhớ lỗi ở nơi lưu đang dùng, để nơi khác mà tác giả đang thử vẫn được kiểm như trước.
            if let Some(saved) = current
                && !paused
            {
                if result.is_ok() {
                    automatic.manual_succeeded();
                }
                automatic.settle(scope, saved, &result);
            }
            notify_changed(&app);
            result?;
            vault.job_status(job_id)
        },
    )?;
    Ok(VaultBackupNowRes(JobSubmission::Accepted { job_id }))
}

#[derive(Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultBackupListReq {
    #[serde(default)]
    destination: Option<String>,
    scope: VaultPackageScope,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
enum VaultBackupState {
    UpToDate,
    Pending,
    Running,
    Failed,
}

impl From<BackupState> for VaultBackupState {
    fn from(state: BackupState) -> Self {
        match state {
            BackupState::UpToDate => Self::UpToDate,
            BackupState::Pending => Self::Pending,
            BackupState::Running => Self::Running,
            BackupState::Failed => Self::Failed,
        }
    }
}

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultBackupGeneration {
    id: Uuid,
    directory: PathBuf,
    commit_seq: i64,
    published_utc_ms: i64,
    journal: VaultBackupJournal,
    /// Phần viết sao lưu sau thế hệ Toàn Thư viện này (P-G72); vắng khi không có.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    later: Option<VaultLaterWriting>,
    /// Lượt sao lưu gần nhất đã đọc kiểm đủ bản này. Sai thì mới chỉ đọc kê khai (P-G59).
    checked: bool,
}

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultLaterWriting {
    stories: u32,
    /// Bản thảo rời ở Thư viện.
    library_items: u32,
    /// Giờ công bố của gói chụp sau cùng.
    latest_utc_ms: i64,
}

impl VaultBackupGeneration {
    pub(crate) fn with_later(self, later: Option<LaterWriting>) -> Self {
        Self {
            later: later.map(|later| VaultLaterWriting {
                stories: later.stories,
                library_items: later.library_items,
                latest_utc_ms: later.latest_utc_ms,
            }),
            ..self
        }
    }
}

/// Bản có ở nơi lưu mà không dùng được, theo kê khai hoặc theo lần kiểm gần nhất (P-G59).
#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(super) struct VaultBackupUnreadable {
    /// Số thế hệ, lấy từ tên thư mục.
    number: u64,
    /// Trống khi cả kê khai cũng không đọc được.
    published_utc_ms: Option<i64>,
    reason: VaultBackupUnreadableReason,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
enum VaultBackupUnreadableReason {
    /// Chưa đọc được nên chưa biết còn tốt hay không.
    ReadFailed,
    /// Đọc được mà nội dung sai.
    Invalid,
}

impl From<UnreadableGeneration> for VaultBackupUnreadable {
    fn from(generation: UnreadableGeneration) -> Self {
        Self {
            number: generation.number,
            published_utc_ms: generation.published_utc_ms,
            reason: match generation.reason {
                UnreadableReason::ReadFailed => VaultBackupUnreadableReason::ReadFailed,
                UnreadableReason::Invalid => VaultBackupUnreadableReason::Invalid,
            },
        }
    }
}

/// Tình trạng nhật ký viết trong bản sao lưu lúc đọc (P-G65).
#[derive(Debug, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) enum VaultBackupJournal {
    NotIncluded,
    Present {
        /// Giờ ghi cuối của nhật ký; bản cũ không ghi thì là giờ công bố.
        through_utc_ms: i64,
    },
    /// Tệp nhật ký không còn.
    Missing,
    Damaged,
}

impl From<GenerationJournal> for VaultBackupJournal {
    fn from(journal: GenerationJournal) -> Self {
        match journal {
            GenerationJournal::NotIncluded => Self::NotIncluded,
            GenerationJournal::Present { through_utc_ms } => Self::Present { through_utc_ms },
            GenerationJournal::Missing => Self::Missing,
            GenerationJournal::Damaged => Self::Damaged,
        }
    }
}

impl From<BackupGeneration> for VaultBackupGeneration {
    fn from(generation: BackupGeneration) -> Self {
        Self {
            id: generation.id,
            directory: generation.directory,
            commit_seq: generation.commit_seq,
            published_utc_ms: generation.published_utc_ms,
            journal: generation.journal.into(),
            later: None,
            checked: generation.checked,
        }
    }
}

#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
struct VaultBackupCoverage {
    generation_id: Uuid,
    source_vault_id: Uuid,
    scope: VaultPackageScope,
    commit_seq: i64,
    shared_deps_stamp: Option<String>,
    policy_version: u32,
}

impl From<BackupCoverage> for VaultBackupCoverage {
    fn from(coverage: BackupCoverage) -> Self {
        Self {
            generation_id: coverage.generation_id,
            source_vault_id: coverage.source_vault_id,
            scope: coverage.scope.into(),
            commit_seq: coverage.commit_seq,
            shared_deps_stamp: coverage.shared_deps_stamp,
            policy_version: coverage.policy_version,
        }
    }
}

#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultBackupListRes {
    /// Nơi lưu đang dùng: nơi tác giả chọn, không thì thư mục kho. Trống khi không có nơi nào dùng được.
    destination: Option<String>,
    /// Tác giả chưa chọn nơi lưu riêng nên nơi lưu theo thư mục kho.
    follows_vault: bool,
    /// Nơi lưu cùng ổ với vùng dữ liệu của Lilikan. Trống khi không so được.
    same_drive: Option<bool>,
    unavailable: Option<VaultBackupUnavailable>,
    /// Vì sao chính thư mục kho không làm nơi lưu được, tính cả khi tác giả đang dùng nơi khác.
    vault_folder_unavailable: Option<VaultBackupUnavailable>,
    state: VaultBackupState,
    generations: Vec<VaultBackupGeneration>,
    /// Bản của chính phạm vi được hỏi, không có trong `generations`.
    unreadable: Vec<VaultBackupUnreadable>,
    coverage: Option<VaultBackupCoverage>,
    failure: Option<VaultBackupFailure>,
}

/// Vì sao thư mục kho chưa làm nơi lưu được.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(super) enum VaultBackupUnavailable {
    /// Ở trong OneDrive hoặc Dropbox (MHT-09).
    Synced,
    /// Kho không ghi thư mục nào.
    NoFolder,
    /// Thư mục đang mất: sao lưu tạm dừng tới khi nối lại (MHT-05).
    Missing,
    /// Không phải ổ cục bộ.
    NotLocal,
}

/// Lỗi đầu tiên còn đúng ở nơi lưu đang dùng, của phạm vi nào cũng tính. Thư mục kho đang mất thì trống,
/// vì lúc đó sao lưu tạm dừng chứ không lỗi.
#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
struct VaultBackupFailure {
    scope: VaultPackageScope,
    /// Trống khi là Toàn Thư viện hoặc phạm vi chưa đặt tên.
    title: String,
    error: AppError,
}

/// Đọc trạng thái và độ phủ của đúng phạm vi, ở đích bên gọi gửi hoặc ở nơi lưu đang dùng. Chỉ đọc kê khai:
/// không ghi, không dọn, không đọc kiểm nội dung gói (P-G59).
/// Không gửi đích mà nơi lưu đang dùng đọc lỗi thì trả `failed` kèm lý do, để bên gọi vẫn biết nơi lưu.
#[tauri::command(async)]
pub(crate) fn vault_backup_list(
    state: State<'_, AppState>,
    req: VaultBackupListReq,
) -> Result<VaultBackupListRes, AppError> {
    let session = state.session()?;
    let active = active_destination(&session.vault)?;
    let same_drive = active
        .path
        .as_ref()
        .and_then(|path| same_drive(Path::new(path), state.data_directory()));
    let listed = |state, failure| VaultBackupListRes {
        destination: active.path.clone(),
        follows_vault: active.follows_vault,
        same_drive,
        unavailable: active.unavailable,
        vault_folder_unavailable: active.vault_folder_unavailable,
        state,
        generations: Vec::new(),
        unreadable: Vec::new(),
        coverage: None,
        failure,
    };
    let current = active.path.as_ref().filter(|_| !active.is_paused());
    // Bên gọi gửi đúng nơi đang tạm dừng thì cũng như không gửi: không đọc thư mục đang mất.
    let requested = req
        .destination
        .as_ref()
        .filter(|path| !active.is_paused() || active.path.as_ref() != Some(*path));
    let Some(destination) = requested.or(current) else {
        return Ok(listed(VaultBackupState::Pending, None));
    };
    if destination.is_empty() {
        return Err(AppError::new("input.invalid").with_detail("Empty backup destination"));
    }
    let clock = SystemClock::default();
    let backup = Backup::new(&session.vault, &clock);
    let scope = PackageScope::from(req.scope);
    let status = with_backup_request(
        Path::new(destination),
        scope,
        manual_policy(scope),
        |request| backup.status(request),
    );
    // Đọc sau `status`: lệnh đó có thể đã chờ lượt vừa xóa hoặc vừa ghi lỗi.
    let failed = session.automatic.has_failed(scope, destination);
    let failure = match current {
        Some(current) => session.automatic.first_failure(&backup, current, scope)?,
        None => None,
    }
    .map(|(scope, title, error)| VaultBackupFailure {
        scope: scope.into(),
        title,
        error,
    });
    let status = match status {
        // Đã có lượt lỗi ở nơi lưu này: báo ở thẻ sao lưu, không trả thành lỗi của lệnh. Lỗi nay có thể khác
        // lỗi đã nhớ (đầy đĩa rồi mới rút ổ).
        Err(_) if session.automatic.has_failed_at(destination) => {
            let state = if failed {
                VaultBackupState::Failed
            } else {
                VaultBackupState::Pending
            };
            return Ok(listed(state, failure));
        }
        Err(error) if req.destination.is_none() && is_destination_error(&error) => {
            let unread = VaultBackupFailure {
                scope: scope.into(),
                title: backup.scope_title(scope)?,
                error,
            };
            return Ok(listed(VaultBackupState::Failed, Some(unread)));
        }
        status => status?,
    };
    // Không dò được các Truyện thì danh sách bản sao lưu vẫn phải hiện.
    let later = if scope == PackageScope::Library {
        later_writing(&status.generations, &clock).unwrap_or_default()
    } else {
        Vec::new()
    };
    Ok(VaultBackupListRes {
        // Hàng đợi của lõi quên lỗi khi không còn ai giữ nó, nên lỗi của lượt tự động lấy từ phiên kho.
        state: if failed && status.state != BackupState::Running {
            VaultBackupState::Failed
        } else {
            status.state.into()
        },
        generations: status
            .generations
            .into_iter()
            .zip(later.into_iter().chain(std::iter::repeat(None)))
            .map(|(generation, later)| VaultBackupGeneration::from(generation).with_later(later))
            .collect(),
        unreadable: status.unreadable.into_iter().map(Into::into).collect(),
        coverage: status.coverage.map(Into::into),
        ..listed(VaultBackupState::Pending, failure)
    })
}

/// Lỗi khi đọc nơi lưu, khác lỗi của kho hay của phạm vi được hỏi.
fn is_destination_error(error: &AppError) -> bool {
    error.code.starts_with("io.") || error.code == "op.timeout"
}

pub(crate) const DESTINATION: &str = "backup.destination";

/// Nơi lưu đang dùng, tính lúc cần nên đi theo thư mục kho khi thư mục đổi chỗ (P-E75).
#[derive(Default)]
pub(super) struct ActiveDestination {
    pub(super) path: Option<String>,
    follows_vault: bool,
    unavailable: Option<VaultBackupUnavailable>,
    /// Lý do của chính thư mục kho, tính cả khi đang dùng nơi khác.
    vault_folder_unavailable: Option<VaultBackupUnavailable>,
}

impl ActiveDestination {
    /// Nơi lưu là thư mục kho và thư mục đó đang mất.
    pub(super) fn is_paused(&self) -> bool {
        self.unavailable == Some(VaultBackupUnavailable::Missing)
    }
}

/// Nơi lưu là thư mục kho mà thư mục đó đang mất. Đường dẫn vẫn có thể mở được: ở đó nay là bộ tệp của kho
/// khác (P-E90, ca 9).
fn is_missing_vault_folder(status: &VaultStatusRes, destination: &Path) -> bool {
    !status.folder_exists
        && status
            .vault_folder
            .as_ref()
            .is_some_and(|folder| same_folder(folder, destination))
}

/// Bên gọi gửi thẳng đường dẫn thì vẫn không ghi vào thư mục mang bộ tệp của kho khác (P-E90, bất biến 3).
fn refuse_missing_vault_folder(vault: &Vault, destination: &Path) -> Result<(), AppError> {
    let status = opening::vault_status(vault, VaultStatusReq::default())?;
    if is_missing_vault_folder(&status, destination) {
        return Err(AppError::new("conflict.state").with_detail("Vault folder is missing"));
    }
    Ok(())
}

pub(super) fn active_destination(vault: &Vault) -> Result<ActiveDestination, AppError> {
    let setting = cfg_local_get(
        vault,
        CfgLocalGetReq {
            key: DESTINATION.into(),
            target: None,
        },
    )?;
    let chosen = setting.value.as_str().ok_or_else(|| {
        AppError::new("internal.bug").with_detail("Invalid backup destination setting")
    })?;
    let status = opening::vault_status(vault, VaultStatusReq::default())?;
    let vault_folder_unavailable = vault_folder_problem(&status);
    if !chosen.is_empty() {
        return Ok(ActiveDestination {
            path: Some(chosen.to_owned()),
            follows_vault: false,
            // Tác giả tự chọn đúng thư mục kho: mất thì cũng tạm dừng như khi nơi lưu theo thư mục kho.
            unavailable: is_missing_vault_folder(&status, Path::new(chosen))
                .then_some(VaultBackupUnavailable::Missing),
            vault_folder_unavailable,
        });
    }
    let follows_vault = matches!(
        vault_folder_unavailable,
        None | Some(VaultBackupUnavailable::Missing)
    );
    Ok(ActiveDestination {
        path: status.vault_folder.filter(|_| follows_vault),
        follows_vault,
        unavailable: vault_folder_unavailable,
        vault_folder_unavailable,
    })
}

/// Vì sao thư mục kho không làm nơi lưu được, theo trạng thái kho vừa đọc.
fn vault_folder_problem(status: &VaultStatusRes) -> Option<VaultBackupUnavailable> {
    match &status.vault_folder {
        None => Some(VaultBackupUnavailable::NoFolder),
        // Xét trước nơi đồng bộ: thư mục đang mất thì chỉ tạm dừng, không nhắc chọn nơi khác.
        Some(_) if !status.folder_exists => Some(VaultBackupUnavailable::Missing),
        Some(folder) => check_location(Path::new(folder)).err().map(|error| {
            let synced = error.fields.is_some_and(|fields| {
                fields
                    .iter()
                    .any(|field| field.reason_key == "synced_destination")
            });
            if synced {
                VaultBackupUnavailable::Synced
            } else {
                VaultBackupUnavailable::NotLocal
            }
        }),
    }
}

/// Nơi tác giả đã chọn, không thì thư mục kho khi thư mục đó dùng làm nơi lưu được.
pub(super) fn saved_destination(vault: &Vault) -> Result<Option<String>, AppError> {
    Ok(active_destination(vault)?.path)
}

/// So ký tự ổ sau khi phân giải đường dẫn. Trống khi một bên không có ký tự ổ, như trên Linux.
/// Hai phân vùng của một đĩa vẫn là hai ổ, ngoài miền của P-E75.
pub(crate) fn same_drive(left: &Path, right: &Path) -> Option<bool> {
    let drive = |path: &Path| {
        let resolved = path.canonicalize().ok()?;
        match resolved.components().next()? {
            Component::Prefix(prefix) => match prefix.kind() {
                Prefix::Disk(letter) | Prefix::VerbatimDisk(letter) => {
                    Some(letter.to_ascii_uppercase())
                }
                _ => None,
            },
            _ => None,
        }
    };
    Some(drive(left)? == drive(right)?)
}

/// Dùng chung chính sách và dấu phụ thuộc cho lượt chụp và lượt đọc độ phủ.
pub(super) fn with_backup_request<T>(
    destination: &Path,
    scope: PackageScope,
    policy: BackupPolicy,
    action: impl FnOnce(&BackupRequest<'_>) -> Result<T, AppError>,
) -> Result<T, AppError> {
    // Dấu tính tại giao dịch A16 cấp cho lần chụp hoặc kiểm độ phủ của Truyện.
    let read_stamp: &DependencyStamp<'_> = &|tx| match scope {
        PackageScope::Story(id) => shared_wiki_stamp(tx, id),
        PackageScope::LibraryItem(_) | PackageScope::Library => Ok(None),
    };
    let journal_mark: &JournalMarkReader<'_> = &|conn| {
        Ok(JournalMark {
            through_utc_ms: last_recorded_utc_ms(conn)?.max(last_journey_write_utc_ms(conn)?),
            stamp: format!("{}:{}", writing_stamp(conn)?, journey_stamp(conn)?),
        })
    };
    action(&BackupRequest {
        destination,
        scope,
        policy,
        policy_version: 1,
        config_version: 1,
        tz_offset_min: Local::now().offset().fix().local_minus_utc() / 60,
        shared_dependencies: Some(read_stamp),
        journal_mark: Some(journal_mark),
    })
}

fn manual_policy(scope: PackageScope) -> BackupPolicy {
    if scope == PackageScope::Library {
        BackupPolicy::FullLibrary
    } else {
        BackupPolicy::Manual
    }
}

pub(super) fn with_extra_codec<'a>(
    mut codecs: CodecRegistry<'a>,
    codec: Option<&'a dyn PackageCodec>,
) -> Result<CodecRegistry<'a>, AppError> {
    if let Some(codec) = codec {
        codecs.register(codec)?;
    }
    Ok(codecs)
}
