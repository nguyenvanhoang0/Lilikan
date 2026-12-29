//! Sao lưu tự động khi rời Studio và tạo bù sau khi mở kho (17 §7.3, P-B61).
//! Giao diện chỉ báo thời điểm; phạm vi, thứ tự, lượt hủy và lỗi đã gặp giữ ở đây theo phiên kho.

use std::{
    collections::{HashMap, VecDeque},
    path::Path,
    sync::{
        Arc, Mutex, MutexGuard, PoisonError,
        atomic::{AtomicBool, Ordering},
    },
};

use lilikan_core::{
    common::{clock::SystemClock, error::AppError, id::OpId},
    foundation::{
        n1_vault::{
            backup::{Backup, BackupPolicy},
            opening::{self, VaultStatusReq},
            package::{PackageCodec, PackageScope},
            storage::Vault,
        },
        n3_editor::{DocTarget, Editor},
    },
};
use serde::{Deserialize, Serialize};
use tauri::State;
use uuid::Uuid;

use super::manual::{saved_destination, with_backup_request, with_extra_codec};
use crate::state::{AppState, Session};

/// Hai lúc giao diện báo. Tập này là hợp đồng của lệnh.
#[derive(Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) enum VaultBackupTrigger {
    LeftStudio,
    Opened,
}

#[derive(Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultBackupAutoReq {
    op_id: OpId,
    trigger: VaultBackupTrigger,
}

#[derive(Clone, Copy, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultBackupAutoRes {
    /// Kho có nội dung để sao lưu nhưng tác giả chưa chọn nơi lưu.
    no_destination: bool,
}

/// Lỗi của một lượt tự động, giữ tới khi phạm vi sao lưu được hoặc nơi lưu đổi.
struct Failure {
    scope: PackageScope,
    destination: String,
    code: String,
}

#[derive(Default)]
struct Progress {
    /// Doc đã ghi bền mà chưa có lượt nào nhận. Chỉ quên khi lượt phủ nó đã vào `waiting`.
    written: Vec<DocTarget>,
    /// Đã nhận lượt tạo bù của phiên kho này.
    caught_up: bool,
    waiting: VecDeque<(PackageScope, BackupPolicy)>,
    working: bool,
    failures: Vec<Failure>,
}

#[derive(Default)]
struct Shared {
    /// Lượt lưu cũng lấy khóa này nên chỉ giữ trong bộ nhớ, không đọc kho khi đang giữ.
    progress: Mutex<Progress>,
    /// Kết quả theo `op_id`. Giữ suốt lượt tính để hai lần gửi trùng nhau chỉ tính một lần.
    answered: Mutex<HashMap<OpId, (VaultBackupTrigger, VaultBackupAutoRes)>>,
    cancel: AtomicBool,
}

/// Phần sao lưu tự động của một phiên kho. Luồng nền không giữ `Session`, chỉ giữ kho trong lúc chạy.
#[derive(Clone, Default)]
pub(crate) struct AutomaticBackup(Arc<Shared>);

impl AutomaticBackup {
    /// Ghi nhận Doc vừa lưu bền. Phạm vi suy khi rời Studio, vì Doc có thể được dời trước lúc đó.
    pub(crate) fn note_saved(&self, target: DocTarget) {
        let mut progress = lock(&self.0.progress);
        if !progress.written.contains(&target) {
            progress.written.push(target);
        }
    }

    /// Doc vừa dời sang ngữ cảnh khác: đích cũ không còn chủ, để nguyên thì bị xếp nhầm là mục Thư viện (P-B60).
    pub(crate) fn note_moved(&self, from: DocTarget, to: DocTarget) {
        let mut progress = lock(&self.0.progress);
        let count = progress.written.len();
        progress.written.retain(|target| *target != from);
        if progress.written.len() != count && !progress.written.contains(&to) {
            progress.written.push(to);
        }
    }

    /// Phiên kho kết thúc: lượt đang chạy dừng ở biên kế, phần còn lại bỏ. Không chờ.
    pub(crate) fn cancel(&self) {
        self.0.cancel.store(true, Ordering::Release);
        lock(&self.0.progress).waiting.clear();
    }

    /// Doc đã nhớ cho lượt sao lưu lúc rời Studio.
    #[cfg(test)]
    pub(crate) fn pending_targets(&self) -> Vec<DocTarget> {
        lock(&self.0.progress).written.clone()
    }

    #[cfg(test)]
    pub(crate) fn forget_targets(&self) {
        lock(&self.0.progress).written.clear();
    }

    /// Luồng nền đã dừng. Có thể còn phạm vi chờ thư mục kho hoặc nơi lưu trở lại.
    #[cfg(test)]
    pub(crate) fn is_idle(&self) -> bool {
        !lock(&self.0.progress).working
    }

    /// Một lượt của phạm vi đã thành công, tay hay tự động.
    pub(super) fn clear_failure(&self, scope: PackageScope) {
        lock(&self.0.progress)
            .failures
            .retain(|failure| !shown_on(scope, failure.scope));
    }

    /// Nơi lưu vừa được ghi: lỗi ở nơi khác không còn đúng.
    pub(crate) fn destination_saved(&self, destination: &str) {
        lock(&self.0.progress)
            .failures
            .retain(|failure| failure.destination == destination);
    }

    pub(super) fn has_failed(&self, scope: PackageScope, destination: &str) -> bool {
        lock(&self.0.progress)
            .failures
            .iter()
            .any(|failure| shown_on(scope, failure.scope) && failure.destination == destination)
    }

    /// Nơi lưu đang hỏng đúng theo lỗi mà một lượt tự động đã gặp.
    pub(super) fn has_failed_with(&self, destination: &str, code: &str) -> bool {
        lock(&self.0.progress)
            .failures
            .iter()
            .any(|failure| failure.destination == destination && failure.code == code)
    }

    /// Xếp phạm vi và cho biết cần mở luồng nền. Phạm vi vừa viết đi trước phần tạo bù còn chờ.
    fn enqueue(&self, scopes: Vec<PackageScope>, policy: BackupPolicy) -> bool {
        let mut progress = lock(&self.0.progress);
        if matches!(policy, BackupPolicy::SessionEnd) {
            progress
                .waiting
                .retain(|(scope, _)| !scopes.contains(scope));
            for scope in scopes.into_iter().rev() {
                progress.waiting.push_front((scope, policy));
            }
        } else {
            for scope in scopes {
                if !progress.waiting.iter().any(|(queued, _)| *queued == scope) {
                    progress.waiting.push_back((scope, policy));
                }
            }
        }
        if progress.working || progress.waiting.is_empty() {
            return false;
        }
        progress.working = true;
        true
    }

    fn next(&self) -> Option<(PackageScope, BackupPolicy)> {
        let mut progress = lock(&self.0.progress);
        let next = if self.0.cancel.load(Ordering::Acquire) {
            None
        } else {
            progress.waiting.pop_front()
        };
        progress.working = next.is_some();
        next
    }

    /// Thư mục kho hoặc nơi lưu không còn: trả phạm vi về đầu hàng và dừng luồng nền. Lần báo sau chạy tiếp.
    fn pause(&self, scope: PackageScope, policy: BackupPolicy) {
        let mut progress = lock(&self.0.progress);
        progress.working = false;
        if !self.0.cancel.load(Ordering::Acquire)
            && !progress.waiting.iter().any(|(queued, _)| *queued == scope)
        {
            progress.waiting.push_front((scope, policy));
        }
    }

    /// Mỗi lúc chỉ gửi một phạm vi vào hàng của lõi, nên lượt tay chờ nhiều nhất một phạm vi.
    fn work(&self, vault: &Vault, codec: Option<&dyn PackageCodec>) {
        while let Some((scope, policy)) = self.next() {
            // Nơi lưu và thư mục kho có thể đổi giữa hai phạm vi.
            let Ok(Some(destination)) = saved_destination(vault) else {
                return self.pause(scope, policy);
            };
            if !folder_available(vault).unwrap_or(false) {
                return self.pause(scope, policy);
            }
            match self.back_up(vault, codec, &destination, scope, policy) {
                Ok(()) => self.clear_failure(scope),
                Err(error) if error.code == "op.cancelled" => {}
                Err(error) => {
                    let mut progress = lock(&self.0.progress);
                    progress.failures.retain(|failure| failure.scope != scope);
                    progress.failures.push(Failure {
                        scope,
                        destination,
                        code: error.code.to_string(),
                    });
                }
            }
        }
    }

    fn back_up(
        &self,
        vault: &Vault,
        codec: Option<&dyn PackageCodec>,
        destination: &str,
        scope: PackageScope,
        policy: BackupPolicy,
    ) -> Result<(), AppError> {
        let clock = SystemClock::default();
        let backup = Backup::new(vault, &clock);
        let (codecs, _) = super::package_codecs()?;
        let codecs = with_extra_codec(codecs, codec)?;
        with_backup_request(Path::new(destination), scope, policy, |request| {
            backup.run(Uuid::new_v4(), request, &codecs, &self.0.cancel)
        })?;
        Ok(())
    }

    fn take_written(&self, editor: &Editor) -> Result<Vec<PackageScope>, AppError> {
        let written = std::mem::take(&mut lock(&self.0.progress).written);
        let mut scopes = Vec::new();
        for target in &written {
            match editor.doc_scope(*target) {
                Ok(scope) => {
                    let scope = scope
                        .story_id
                        .map_or(PackageScope::LibraryItem(target.doc_id.0), |story| {
                            PackageScope::Story(story.0)
                        });
                    if !scopes.contains(&scope) {
                        scopes.push(scope);
                    }
                }
                // Doc đã bị xóa sau khi lưu thì không còn phạm vi để sao lưu.
                Err(error) if error.code.starts_with("notfound.") => {}
                Err(error) => {
                    lock(&self.0.progress).written.extend(written);
                    return Err(error);
                }
            }
        }
        Ok(scopes)
    }

    /// Lượt tạo bù nhận mọi phạm vi, gồm cả tập vừa viết. Quên tập trước khi đọc kho: Doc lưu xen giữa
    /// được ghi nhận lại, không bị sót.
    fn take_all(
        &self,
        candidates: impl FnOnce() -> Result<Vec<PackageScope>, AppError>,
    ) -> Result<Vec<PackageScope>, AppError> {
        let written = std::mem::take(&mut lock(&self.0.progress).written);
        let scopes = candidates();
        let mut progress = lock(&self.0.progress);
        if scopes.is_ok() {
            progress.caught_up = true;
        } else {
            progress.written.extend(written);
        }
        scopes
    }

    fn accept(
        &self,
        session: &Session,
        trigger: VaultBackupTrigger,
        spawn: impl FnOnce(),
    ) -> Result<VaultBackupAutoRes, AppError> {
        let vault = &session.vault;
        let mut res = VaultBackupAutoRes {
            no_destination: false,
        };
        if vault.is_read_only() {
            return Ok(res);
        }
        let clock = SystemClock::default();
        let candidates = || Backup::new(vault, &clock).automatic_scopes();
        if saved_destination(vault)?.is_none() {
            res.no_destination = !candidates()?.is_empty();
            return Ok(res);
        }
        if !folder_available(vault)? {
            return Ok(res);
        }
        let start = match trigger {
            VaultBackupTrigger::LeftStudio => {
                let scopes = self.take_written(&session.editor)?;
                self.enqueue(scopes, BackupPolicy::SessionEnd)
            }
            VaultBackupTrigger::Opened => {
                let scopes = if lock(&self.0.progress).caught_up {
                    Vec::new()
                } else {
                    self.take_all(candidates)?
                };
                // Đã tạo bù thì không thêm phạm vi, chỉ chạy tiếp phần đang chờ thư mục kho.
                self.enqueue(scopes, BackupPolicy::CatchUp)
            }
        };
        if start {
            spawn();
        }
        Ok(res)
    }
}

/// Lỗi của phạm vi `failed` có hiện ở dòng `listed` của thẻ sao lưu không. Thẻ không có dòng riêng cho bản
/// thảo độc lập nên lỗi của nó hiện ở dòng Toàn Thư viện; lượt Toàn Thư viện cũng sao lưu nó.
fn shown_on(listed: PackageScope, failed: PackageScope) -> bool {
    listed == failed
        || (listed == PackageScope::Library && matches!(failed, PackageScope::LibraryItem(_)))
}

/// Thư mục kho còn truy cập được. Mất thư mục thì sao lưu tạm dừng (MHT-05).
fn folder_available(vault: &Vault) -> Result<bool, AppError> {
    Ok(opening::vault_status(vault, VaultStatusReq::default())?.folder_exists)
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Nhận thời điểm do giao diện báo, xếp việc sao lưu nền rồi trả ngay. Lỗi của lượt nền chỉ hiện qua
/// `vault_backup_list`.
#[tauri::command(async)]
pub(crate) fn vault_backup_auto(
    state: State<'_, AppState>,
    req: VaultBackupAutoReq,
) -> Result<VaultBackupAutoRes, AppError> {
    let session = state.session()?;
    let automatic = &session.automatic;
    let mut answered = lock(&automatic.0.answered);
    if let Some((trigger, res)) = answered.get(&req.op_id) {
        if *trigger != req.trigger {
            return Err(AppError::new("conflict.state").with_detail("Backup trigger has changed"));
        }
        return Ok(*res);
    }
    let codec = state.extra_codec();
    let res = automatic.accept(&session, req.trigger, || {
        let (automatic, vault) = (automatic.clone(), session.vault.clone());
        tauri::async_runtime::spawn_blocking(move || automatic.work(&vault, codec.as_deref()));
    })?;
    answered.insert(req.op_id, (req.trigger, res));
    Ok(res)
}
