//! Theo dõi việc nền qua IPC. Tiến độ đã commit do lõi giữ.

use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{
        Arc, Mutex, MutexGuard,
        atomic::{AtomicBool, Ordering},
    },
};

use lilikan_core::{
    common::{error::AppError, id::OpId},
    foundation::{
        n1_vault::{
            jobs::{JobPhase, JobStatus},
            storage::Vault,
        },
        n5_search::{SearchIndex, cancel_search_rebuild},
    },
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tauri::State;
use uuid::Uuid;

use crate::{state::AppState, vault::restore::RegistryRestore};

#[derive(Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultJobStatusReq {
    job_id: Uuid,
}

#[derive(Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultJobCancelReq {
    job_id: Uuid,
    #[serde(rename = "op_id")]
    _op_id: OpId,
}

#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultJobCancelRes {
    cancelled: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
enum VaultJobPhase {
    Queued,
    Running,
    Done,
    Failed,
    Cancelled,
}

#[derive(Clone, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultJobStatusRes {
    phase: VaultJobPhase,
    item_count: i64,
    receipt: Option<Value>,
    error: Option<AppError>,
}

impl From<JobStatus> for VaultJobStatusRes {
    fn from(status: JobStatus) -> Self {
        Self {
            phase: match status.phase {
                JobPhase::Queued => VaultJobPhase::Queued,
                JobPhase::Running => VaultJobPhase::Running,
                JobPhase::Done => VaultJobPhase::Done,
                JobPhase::Failed => VaultJobPhase::Failed,
                JobPhase::Cancelled => VaultJobPhase::Cancelled,
            },
            item_count: status.item_count,
            receipt: status.receipt,
            error: None,
        }
    }
}

impl VaultJobStatusRes {
    fn running() -> Self {
        Self {
            phase: VaultJobPhase::Running,
            item_count: 0,
            receipt: None,
            error: None,
        }
    }

    fn failed(error: AppError, progress: Option<JobStatus>) -> Self {
        let mut status = progress.map_or_else(Self::running, Into::into);
        status.phase = if error.code == "op.cancelled" {
            VaultJobPhase::Cancelled
        } else {
            VaultJobPhase::Failed
        };
        status.error = Some(error);
        status
    }
}

/// Hai kết cục của hộp chọn cho lệnh tạo việc. Hủy không cấp ID.
#[derive(Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) enum JobSubmission {
    Accepted { job_id: Uuid },
    Cancelled,
}

#[derive(Clone)]
struct Running {
    vault: Option<Vault>,
    cancel: Option<Arc<AtomicBool>>,
}

#[derive(Clone)]
enum Activity {
    Running(Running),
    Finished(VaultJobStatusRes),
    Search(PathBuf),
}

struct Entry {
    request: Value,
    activity: Activity,
    /// Nơi lưu của lượt xuất, để «Mở thư mục» không phải nhận đường dẫn từ giao diện.
    folder: Option<PathBuf>,
}

/// Cờ đang chạy và kết cục IPC chỉ sống trong tiến trình. Kết cục không giữ khóa kho.
#[derive(Clone, Default)]
pub(crate) struct Jobs(Arc<Mutex<HashMap<Uuid, Entry>>>);

impl Jobs {
    fn lock(&self) -> Result<MutexGuard<'_, HashMap<Uuid, Entry>>, AppError> {
        self.0
            .lock()
            .map_err(|_| AppError::new("internal.bug").with_detail("Job table mutex poisoned"))
    }

    /// Dùng lại ID của cùng yêu cầu. Khi chạy lại, thay kết cục IPC cũ bằng lượt hiện tại.
    pub(crate) fn start(
        &self,
        job_id: Uuid,
        request: Value,
        vault: Option<Vault>,
        cancellable: bool,
        prepare: impl FnOnce() -> Result<(), AppError>,
        work: impl FnOnce(&AtomicBool) -> Result<JobStatus, AppError> + Send + 'static,
    ) -> Result<(), AppError> {
        let work = |(), cancel: &AtomicBool| work(cancel);
        self.start_prepared(job_id, request, vault, cancellable, None, prepare, work)
    }

    /// Như `start`, và chuyển mốc đã chốt ở `prepare` sang luồng nền qua bộ nhớ. `folder` là nơi
    /// lưu của lượt xuất.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn start_prepared<T: Send + 'static>(
        &self,
        job_id: Uuid,
        request: Value,
        vault: Option<Vault>,
        cancellable: bool,
        folder: Option<PathBuf>,
        prepare: impl FnOnce() -> Result<T, AppError>,
        work: impl FnOnce(T, &AtomicBool) -> Result<JobStatus, AppError> + Send + 'static,
    ) -> Result<(), AppError> {
        let mut entries = self.lock()?;
        if let Some(entry) = entries.get(&job_id) {
            if entry.request != request {
                return Err(AppError::new("conflict.state").with_detail("Job request has changed"));
            }
            if matches!(entry.activity, Activity::Running(_)) {
                return Ok(());
            }
        }
        let prepared = prepare()?;
        let flag = Arc::new(AtomicBool::new(false));
        entries.insert(
            job_id,
            Entry {
                request,
                activity: Activity::Running(Running {
                    vault: vault.clone(),
                    cancel: cancellable.then(|| flag.clone()),
                }),
                folder,
            },
        );
        drop(entries);

        let jobs = self.clone();
        tauri::async_runtime::spawn_blocking(move || {
            let outcome = match work(prepared, &flag) {
                Ok(status) => status.into(),
                Err(error) => {
                    let progress = vault
                        .as_ref()
                        .and_then(|vault| vault.job_status(job_id).ok());
                    VaultJobStatusRes::failed(error, progress)
                }
            };
            drop(vault);
            if let Ok(mut entries) = jobs.lock()
                && let Some(entry) = entries.get_mut(&job_id)
            {
                entry.activity = Activity::Finished(outcome);
            }
        });
        Ok(())
    }

    /// C13 tự quản lý cờ và kết quả bền. Chỉ ghi nơi đọc việc khi kho mới chưa mở.
    pub(crate) fn track_search(&self, job_id: Uuid, workspace: PathBuf) -> Result<(), AppError> {
        self.lock()?.entry(job_id).or_insert(Entry {
            request: Value::Null,
            activity: Activity::Search(workspace),
            folder: None,
        });
        Ok(())
    }

    pub(crate) fn restore_diagnostic(&self, job_id: Uuid) -> Result<Option<String>, AppError> {
        let Some(Activity::Finished(status)) = self.activity(job_id)? else {
            return Ok(None);
        };
        Ok(status
            .receipt
            .and_then(|receipt| receipt["diagnostic"].as_str().map(str::to_owned)))
    }

    /// Lượt gửi lại của việc chỉ giữ trong bộ nhớ: đã có thì không chạy lần hai (MHT-06).
    /// Cùng ID mà khác yêu cầu trả `conflict.state`.
    pub(crate) fn is_known(&self, job_id: Uuid, request: &Value) -> Result<bool, AppError> {
        match self.lock()?.get(&job_id) {
            Some(entry) if entry.request != *request => {
                Err(AppError::new("conflict.state").with_detail("Job request has changed"))
            }
            entry => Ok(entry.is_some()),
        }
    }

    /// Nơi lưu của lượt xuất đã xong trong tiến trình này; `None` khi không biết ID.
    /// Việc chưa xong hoặc không phải việc xuất trả `conflict.state`.
    pub(crate) fn export_folder(&self, job_id: Uuid) -> Result<Option<PathBuf>, AppError> {
        let entries = self.lock()?;
        let Some(entry) = entries.get(&job_id) else {
            return Ok(None);
        };
        match (&entry.activity, &entry.folder) {
            (Activity::Finished(status), Some(folder)) if status.phase == VaultJobPhase::Done => {
                Ok(Some(folder.clone()))
            }
            _ => Err(AppError::new("conflict.state").with_detail("Job is not a finished export")),
        }
    }

    /// Việc còn chạy trong tiến trình này. Khóa bảng hỏng thì coi như còn chạy, để không ai dọn nhầm.
    pub(crate) fn is_running(&self, job_id: Uuid) -> bool {
        self.lock().map_or(true, |entries| {
            entries
                .get(&job_id)
                .is_some_and(|entry| matches!(entry.activity, Activity::Running(_)))
        })
    }

    fn activity(&self, job_id: Uuid) -> Result<Option<Activity>, AppError> {
        Ok(self
            .lock()?
            .get(&job_id)
            .map(|entry| entry.activity.clone()))
    }

    fn request_cancel(&self, job_id: Uuid, flag: &Arc<AtomicBool>) -> Result<bool, AppError> {
        let entries = self.lock()?;
        let current = entries.get(&job_id).is_some_and(|entry| {
            matches!(&entry.activity, Activity::Running(running)
                if running.cancel.as_ref().is_some_and(|current| Arc::ptr_eq(current, flag)))
        });
        if current {
            flag.store(true, Ordering::Release);
        }
        Ok(current)
    }
}

fn read_core_status(vault: Option<&Vault>, job_id: Uuid) -> Result<JobStatus, AppError> {
    vault
        .ok_or_else(|| AppError::new("notfound.object"))?
        .job_status(job_id)
}

/// Đọc tiến độ đã commit và kết cục IPC của lượt trong tiến trình này.
#[tauri::command(async)]
pub(crate) fn vault_job_status(
    state: State<'_, AppState>,
    req: VaultJobStatusReq,
) -> Result<VaultJobStatusRes, AppError> {
    match state.jobs.activity(req.job_id)? {
        Some(Activity::Finished(status)) => Ok(status),
        Some(Activity::Running(running)) => {
            match read_core_status(running.vault.as_ref(), req.job_id) {
                Ok(status) if status.phase == JobPhase::Running => Ok(status.into()),
                // Kết cục IPC có thể mang cả lỗi mà lõi không lưu. Đợi luồng chốt hai phần cùng nhau.
                Ok(_) => Ok(VaultJobStatusRes::running()),
                Err(error) if error.code == "notfound.object" => Ok(VaultJobStatusRes::running()),
                Err(error) => Err(error),
            }
        }
        Some(Activity::Search(workspace)) => {
            let mut status =
                VaultJobStatusRes::from(Vault::open(workspace)?.job_status(req.job_id)?);
            if status.phase == VaultJobPhase::Cancelled {
                // C13 chỉ báo op.cancelled tại biên lô, không kèm chi tiết hay trường.
                status.error = Some(AppError::new("op.cancelled"));
            }
            Ok(status)
        }
        None => status_from_disk(&state, req.job_id),
    }
}

fn status_from_disk(state: &AppState, job_id: Uuid) -> Result<VaultJobStatusRes, AppError> {
    let registry = RegistryRestore(state.data_directory());
    if let Some(job) = registry.registered_job(job_id)? {
        let receipt = job.vault_folder.map(|folder| {
            json!({
                "vault_id": job.vault_id,
                "vault_folder": folder,
                "later": job.later.receipt(&registry.workspace(job.vault_id)),
                "journal": job.journal,
            })
        });
        return Ok(JobStatus {
            phase: if receipt.is_some() {
                JobPhase::Done
            } else {
                JobPhase::Failed
            },
            item_count: 0,
            receipt,
        }
        .into());
    }
    read_core_status(state.current_vault()?.as_ref(), job_id).map(Into::into)
}

/// Yêu cầu hủy ở biên lô. Việc đã kết thúc giữ nguyên kết cục.
#[tauri::command(async)]
pub(crate) fn vault_job_cancel(
    state: State<'_, AppState>,
    req: VaultJobCancelReq,
) -> Result<VaultJobCancelRes, AppError> {
    let cancelled = match state.jobs.activity(req.job_id)? {
        Some(Activity::Running(running)) => {
            if let Some(flag) = running.cancel {
                let terminal = running
                    .vault
                    .as_ref()
                    .and_then(|vault| vault.job_status(req.job_id).ok())
                    .is_some_and(|status| status.phase == JobPhase::Done);
                !terminal && state.jobs.request_cancel(req.job_id, &flag)?
            } else {
                false
            }
        }
        Some(Activity::Finished(_)) => false,
        Some(Activity::Search(workspace)) => {
            let vault = Vault::open(workspace)?;
            if matches!(
                vault.job_status(req.job_id)?.phase,
                JobPhase::Running | JobPhase::Queued
            ) {
                match SearchIndex::for_vault(&vault) {
                    Ok(index) => cancel_search_rebuild(&index, req.job_id)?,
                    Err(error) if error.code == "conflict.state" => false,
                    Err(error) => return Err(error),
                }
            } else {
                false
            }
        }
        None => {
            status_from_disk(&state, req.job_id)?;
            false
        }
    };
    Ok(VaultJobCancelRes { cancelled })
}
