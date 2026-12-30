//! Cầu IPC A16. Bên lõi giữ hàng đợi, chụp dữ liệu và xác thực thế hệ đã công bố.

use std::path::{Path, PathBuf};

use chrono::{Local, Offset};
use lilikan_core::foundation::n6_framework::configuration::{
    CfgLocalGetReq, CfgLocalSetReq, cfg_local_get, cfg_local_set,
};
use lilikan_core::{
    common::{clock::SystemClock, error::AppError, id::OpId},
    foundation::n1_vault::{
        backup::{
            Backup, BackupCoverage, BackupGeneration, BackupPolicy, BackupRequest, BackupState,
            DependencyStamp,
        },
        package::{CodecRegistry, PackageCodec, PackageScope},
    },
    modules::m02_wiki::shared_wiki_stamp,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use tauri::{AppHandle, Runtime, State};
use uuid::Uuid;

use super::automatic::{folder_available, notify_changed};
use crate::{
    import_export::choose_path, jobs::JobSubmission, state::AppState,
    vault::package_scope::VaultPackageScope,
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
            // Trước mọi bước vào hàng của lõi, để lượt tự chụp Toàn Thư viện đang chạy dừng ngay.
            let _turn = automatic.begin_manual();
            let clock = SystemClock::default();
            let backup = Backup::new(&vault, &clock);
            let (codecs, _) = super::package_codecs()?;
            let codecs = with_extra_codec(codecs, codec.as_deref())?;
            let scope = PackageScope::from(req.scope);
            let result =
                with_backup_request(&destination, scope, manual_policy(scope), |request| {
                    if picked {
                        // A16 kiểm cả đường dẫn đã phân giải trước khi N6 ghi đích mới.
                        backup.status(request, &codecs)?;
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
                    }
                    backup.run(job_id, request, &codecs, cancel)
                });
            // Chỉ nhớ lỗi ở nơi lưu đang dùng, để nơi khác mà tác giả đang thử vẫn được kiểm như trước.
            if let Ok(Some(saved)) = saved_destination(&vault)
                && Path::new(&saved) == destination
            {
                if result.is_ok() {
                    automatic.manual_succeeded();
                }
                automatic.settle(scope, &saved, &result);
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
    journal_included: bool,
}

impl From<BackupGeneration> for VaultBackupGeneration {
    fn from(generation: BackupGeneration) -> Self {
        Self {
            id: generation.id,
            directory: generation.directory,
            commit_seq: generation.commit_seq,
            published_utc_ms: generation.published_utc_ms,
            journal_included: generation.journal_included,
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
    destination: Option<String>,
    state: VaultBackupState,
    generations: Vec<VaultBackupGeneration>,
    coverage: Option<VaultBackupCoverage>,
    failure: Option<VaultBackupFailure>,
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

/// Đọc trạng thái và độ phủ đã xác thực của đúng phạm vi và đích bên gọi gửi.
#[tauri::command(async)]
pub(crate) fn vault_backup_list(
    state: State<'_, AppState>,
    req: VaultBackupListReq,
) -> Result<VaultBackupListRes, AppError> {
    let session = state.session()?;
    let saved = saved_destination(&session.vault)?;
    let Some(destination) = req.destination.as_ref().or(saved.as_ref()) else {
        return Ok(VaultBackupListRes {
            destination: None,
            state: VaultBackupState::Pending,
            generations: Vec::new(),
            coverage: None,
            failure: None,
        });
    };
    if destination.is_empty() {
        return Err(AppError::new("input.invalid").with_detail("Empty backup destination"));
    }
    let clock = SystemClock::default();
    let backup = Backup::new(&session.vault, &clock);
    let (codecs, _) = super::package_codecs()?;
    let codec = state.extra_codec();
    let codecs = with_extra_codec(codecs, codec.as_deref())?;
    let scope = PackageScope::from(req.scope);
    let status = with_backup_request(
        Path::new(destination),
        scope,
        manual_policy(scope),
        |request| backup.status(request, &codecs),
    );
    // Đọc sau `status`: lệnh đó có thể đã chờ lượt vừa xóa hoặc vừa ghi lỗi.
    let failed = session.automatic.has_failed(scope, destination);
    let failure = match &saved {
        Some(saved) if folder_available(&session.vault)? => {
            session.automatic.first_failure(&backup, saved)?
        }
        _ => None,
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
            return Ok(VaultBackupListRes {
                destination: saved,
                state: if failed {
                    VaultBackupState::Failed
                } else {
                    VaultBackupState::Pending
                },
                generations: Vec::new(),
                coverage: None,
                failure,
            });
        }
        status => status?,
    };
    Ok(VaultBackupListRes {
        destination: saved,
        // Hàng đợi của lõi quên lỗi khi không còn ai giữ nó, nên lỗi của lượt tự động lấy từ phiên kho.
        state: if failed && status.state != BackupState::Running {
            VaultBackupState::Failed
        } else {
            status.state.into()
        },
        generations: status.generations.into_iter().map(Into::into).collect(),
        coverage: status.coverage.map(Into::into),
        failure,
    })
}

pub(crate) const DESTINATION: &str = "backup.destination";

pub(super) fn saved_destination(
    vault: &lilikan_core::foundation::n1_vault::storage::Vault,
) -> Result<Option<String>, AppError> {
    let setting = cfg_local_get(
        vault,
        CfgLocalGetReq {
            key: DESTINATION.into(),
            target: None,
        },
    )?;
    let path = setting.value.as_str().ok_or_else(|| {
        AppError::new("internal.bug").with_detail("Invalid backup destination setting")
    })?;
    Ok((!path.is_empty()).then(|| path.to_owned()))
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
    action(&BackupRequest {
        destination,
        scope,
        policy,
        policy_version: 1,
        config_version: 1,
        tz_offset_min: Local::now().offset().fix().local_minus_utc() / 60,
        shared_dependencies: Some(read_stamp),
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
