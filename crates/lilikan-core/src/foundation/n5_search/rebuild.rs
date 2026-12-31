//! Dựng chỉ mục từ một snapshot và công bố theo thế hệ.
use std::{
    num::NonZeroU32,
    sync::{
        Arc, Mutex, MutexGuard, PoisonError,
        atomic::{AtomicBool, Ordering},
    },
    thread,
};

use rusqlite::{Connection, params};
use uuid::Uuid;

use crate::{
    common::{UtcMs, breakpoint::breakpoint, error::AppError},
    foundation::n1_vault::{
        core_events::{advance_event_consumer, complete_event_consumer_rebuild},
        jobs::JobRequest,
        storage::{DbFile, Vault},
    },
};

use super::{
    SearchIndex,
    analyzer::ANALYZER_VERSION,
    index::{CONSUMER, consumer_state, event_head, read_index_meta, sources_changed, vault_id},
};

const JOB_KIND: &str = "search_index_rebuild";

pub(super) struct RebuildTask {
    id: Uuid,
    cancel: AtomicBool,
}

#[derive(Default)]
pub(super) struct ActiveRebuild(Mutex<Option<Arc<RebuildTask>>>);

impl ActiveRebuild {
    fn lock(&self) -> MutexGuard<'_, Option<Arc<RebuildTask>>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn current(&self) -> Option<Arc<RebuildTask>> {
        self.lock().clone()
    }

    pub(super) fn queue(&self, vault: &Vault) -> Result<(Arc<RebuildTask>, bool), AppError> {
        let mut active = self.lock();
        if let Some(task) = active.as_ref() {
            return Ok((Arc::clone(task), false));
        }
        let id = vault
            .unfinished_vault_job(JOB_KIND)?
            .unwrap_or_else(Uuid::new_v4);
        vault.enqueue_job(JobRequest {
            job_id: id,
            job_kind: JOB_KIND,
            scope_id: None,
            format_code: None,
        })?;
        let task = Arc::new(RebuildTask {
            id,
            cancel: AtomicBool::new(false),
        });
        *active = Some(Arc::clone(&task));
        Ok((task, true))
    }

    fn release(&self, task: &Arc<RebuildTask>) {
        let mut active = self.lock();
        if active
            .as_ref()
            .is_some_and(|current| Arc::ptr_eq(task, current))
        {
            *active = None;
        }
    }
}

struct RebuildClaim<'a>(&'a ActiveRebuild, &'a Arc<RebuildTask>);

impl Drop for RebuildClaim<'_> {
    fn drop(&mut self) {
        self.0.release(self.1);
    }
}

pub(super) fn rebuild_is_active(vault: &Vault) -> Result<bool, AppError> {
    if vault.search_state().get().is_none() {
        return Ok(false);
    }
    Ok(SearchIndex::for_vault(vault)?
        .state()?
        .rebuild
        .current()
        .is_some())
}

/// Nhận hoặc dùng lại việc dựng của kho và chạy trong nền. Đọc tiến độ bằng `Vault::job_status`.
/// Kho chưa có ID hoặc bên nhận đang tạm dừng trả `conflict.state`.
pub fn start_search_rebuild(
    index: &SearchIndex,
    limit: NonZeroU32,
    now: UtcMs,
) -> Result<Uuid, AppError> {
    let vault = index.vault();
    vault.read(DbFile::Workspace, |conn| {
        if vault_id(conn)?.is_none()
            || consumer_state(conn)?.is_some_and(|(state, _)| state == "paused")
        {
            return Err(AppError::new("conflict.state").with_detail("Search rebuild unavailable"));
        }
        Ok(())
    })?;
    let state = index.state()?;
    let (task, queued) = state.rebuild.queue(vault)?;
    if queued {
        let worker = SearchIndex::for_vault(vault)?;
        let active = Arc::clone(&task);
        let spawn = thread::Builder::new().name(JOB_KIND.into()).spawn(move || {
            let search = worker.state()?;
            let cancel = Arc::new(AtomicBool::new(false));
            {
                let _lock = search.update.lock().unwrap_or_else(PoisonError::into_inner);
                drive(&worker, &active, limit, now, &cancel)?;
            }
            // Lượt dựng đã nhả quyền giữ việc và khóa. Bộ chạy lấy khóa theo từng lô.
            super::run_search_index(&worker, limit, now, &cancel)
        });
        if let Err(error) = spawn {
            state.rebuild.release(&task);
            return Err(AppError::new("internal.bug").with_detail(error.to_string()));
        }
    }
    Ok(task.id)
}

/// Khởi động dựng sau khi bản làm việc đã đăng ký. Trả None nếu Index hợp lệ, đủ nguồn đã chốt và có
/// mốc do chính kho này cấp; Index chỉ lùi sau con trỏ thì lượt bắt kịp thường lo.
/// Kho chưa có ID trả `conflict.state`.
pub fn start_search_after_restore(
    index: &SearchIndex,
    limit: NonZeroU32,
    now: UtcMs,
) -> Result<Option<Uuid>, AppError> {
    let vault = index.vault();
    let (id, head) = vault.read(DbFile::Workspace, |conn| {
        Ok((vault_id(conn)?, event_head(conn)?))
    })?;
    let id =
        id.ok_or_else(|| AppError::new("conflict.state").with_detail("Missing vault identity"))?;
    if let Some(meta) = vault.read_index(read_index_meta)?.flatten()
        && meta.matches(id)
        && meta.indexed_seq.is_some_and(|seq| seq <= head)
        && !sources_changed(vault, &meta)?
    {
        return Ok(None);
    }
    start_search_rebuild(index, limit, now).map(Some)
}

/// Yêu cầu dừng ở biên lô. Trả false nếu ID đã xong hoặc không thuộc lượt dựng của kho.
pub fn cancel_search_rebuild(index: &SearchIndex, job_id: Uuid) -> Result<bool, AppError> {
    let Some(task) = index
        .state()?
        .rebuild
        .current()
        .filter(|task| task.id == job_id)
    else {
        return Ok(false);
    };
    task.cancel.store(true, Ordering::Relaxed);
    Ok(true)
}

pub(super) fn drive(
    index: &SearchIndex,
    task: &Arc<RebuildTask>,
    limit: NonZeroU32,
    now: UtcMs,
    runner_cancel: &AtomicBool,
) -> Result<(), AppError> {
    let state = index.state()?;
    if !state
        .rebuild
        .current()
        .is_some_and(|current| Arc::ptr_eq(&current, task))
    {
        return Ok(());
    }
    let _claim = RebuildClaim(&state.rebuild, task);
    let check_cancel = || {
        if runner_cancel.load(Ordering::Relaxed) || task.cancel.load(Ordering::Relaxed) {
            return Err(AppError::new("op.cancelled"));
        }
        Ok(())
    };
    index.vault().run_job_with_progress(task.id, |report| {
        rebuild(index, limit, now, report, check_cancel)
    })?;
    Ok(())
}

fn rebuild(
    index: &SearchIndex,
    limit: NonZeroU32,
    now: UtcMs,
    report: &mut dyn FnMut(i64) -> Result<(), AppError>,
    check_cancel: impl Fn() -> Result<(), AppError>,
) -> Result<(), AppError> {
    check_cancel()?;
    let vault = index.vault();
    let projectors = &index.state()?.projectors;
    let previous = vault.read_index(read_index_meta)?.flatten();
    let ((staged, id, seq, generation, consumer), snapshot) = vault.read_event_snapshot(|source| {
        let id = vault_id(source)?.ok_or_else(|| {
            AppError::new("conflict.state").with_detail("Missing vault identity")
        })?;
        let consumer = consumer_state(source)?;
        if consumer.as_ref().is_some_and(|(state, _)| state == "paused") {
            return Err(AppError::new("conflict.state").with_detail("Search paused"));
        }
        let seq = event_head(source)?;
        let generation = previous.as_ref().map_or(0, |meta| meta.generation)
            .checked_add(1).ok_or_else(|| {
                AppError::new("db.integrity").with_detail("Search generation overflow")
            })?;
        let (staged, ()) = vault.stage_index(|staged| {
            projectors.write_snapshot(source, staged, generation, limit, report, &check_cancel)?;
            check_cancel()?;
            staged.execute(
                "INSERT INTO search_meta (singleton, vault_id, generation, analyzer_version, built_utc_ms, projected_sources, indexed_seq)
                 VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6)",
                params![id, generation, ANALYZER_VERSION, now, projectors.source_set(), seq],
            )?;
            Ok(())
        })?;
        Ok((staged, id, seq, generation, consumer))
    })?;
    check_cancel()?;
    let confirm_workspace = |conn: &Connection| {
        if vault_id(conn)? != Some(id) || consumer_state(conn)? != consumer {
            return Err(AppError::new("conflict.state").with_detail("Search snapshot changed"));
        }
        Ok(())
    };
    vault.read(DbFile::Workspace, confirm_workspace)?;
    breakpoint!("search.before_index_publish", {
        // Tiến trình con của bộ thử sẽ thoát khi ứng viên còn trên đĩa.
        std::mem::forget(staged);
    });
    vault.publish_index(staged, |conn| {
        let current = conn.map(read_index_meta).transpose()?.flatten();
        if current != previous {
            return Err(AppError::new("conflict.state").with_detail("Search generation changed"));
        }
        Ok(())
    })?;
    breakpoint!("search.after_index_commit");
    vault.write(DbFile::Workspace, |workspace| {
        confirm_workspace(workspace)?;
        let current = vault.read_index(read_index_meta)?.flatten();
        if !current.is_some_and(|meta| {
            meta.matches(id) && meta.generation == generation && meta.indexed_seq == Some(seq)
        }) {
            return Err(AppError::new("conflict.state").with_detail("Search generation changed"));
        }
        match &consumer {
            Some((state, last_seq)) if state == "running" => {
                advance_event_consumer(workspace, CONSUMER, *last_seq, seq, now)
            }
            _ => complete_event_consumer_rebuild(workspace, CONSUMER, snapshot, now),
        }
    })
}
