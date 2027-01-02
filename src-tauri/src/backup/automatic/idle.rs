//! Hẹn giờ sao lưu khi tác giả ngừng gõ mà vẫn ở trang viết (17 §7.3, P-E97), hoặc ngừng ghi mà vẫn ở Hành
//! trình viết (P-G65).
//! Một luồng của phiên kho ngủ tới hạn trên khóa `progress`; lượt sao lưu chạy ở luồng nền như khi rời Studio.

use std::{
    sync::{Arc, Mutex, PoisonError, Weak},
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

use lilikan_core::{
    common::{clock::SystemClock, error::AppError},
    foundation::{
        n1_vault::{
            backup::{Backup, BackupPolicy},
            package::PackageScope,
            storage::Vault,
        },
        n3_editor::DocTarget,
    },
};
use tauri::{AppHandle, Runtime};

use super::{AutomaticBackup, Claim, lock, notify_changed, unique_scopes, usable_destination};
use crate::{
    default_parameter,
    state::{ExtraCodec, Session},
};

#[derive(Default)]
pub(super) struct IdleTurn {
    /// Lượt lưu bền sau cùng có chữ mới, hoặc lượt ghi sau cùng ở Hành trình viết. Rỗng khi lần ngừng đó đã
    /// có một lượt sao lưu nhận.
    pub(super) last_saved: Option<Instant>,
    /// Lượt lưu gần nhất lỗi: bản trong kho thiếu chữ đang hiện, nên chờ tới khi lưu được.
    save_failing: bool,
    /// Phần đổi của các phạm vi đã xếp, giữ tới khi phạm vi đó chạy xong.
    claimed: Vec<(PackageScope, Claim)>,
    /// Bộ thử cho đồng hồ chạy trước thay vì chờ thật.
    #[cfg(test)]
    ahead: Duration,
}

impl IdleTurn {
    fn now(&self) -> Instant {
        let now = Instant::now();
        #[cfg(test)]
        let now = now + self.ahead;
        now
    }

    pub(super) fn restart(&mut self) {
        self.last_saved = Some(self.now());
    }

    /// Phạm vi đang chạy giữ nguyên: chỉ đổi đích sẽ trả về nếu lượt đó lỗi.
    pub(super) fn moved(&mut self, from: DocTarget, to: DocTarget) {
        for (_, claim) in &mut self.claimed {
            if let Claim::Doc(target) = claim
                && *target == from
            {
                *target = to;
            }
        }
    }

    pub(super) fn claim(&mut self, scope: PackageScope, claim: Claim) {
        self.claimed.push((scope, claim));
    }

    pub(super) fn release(&mut self, scope: PackageScope) -> Vec<Claim> {
        self.claimed
            .extract_if(.., |(claimed, _)| *claimed == scope)
            .map(|(_, claim)| claim)
            .collect()
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Step {
    Run,
    /// Rỗng: chưa có gì để hẹn, chờ lượt lưu kế.
    Wait(Option<Duration>),
}

/// `unsaved`: lượt lưu gần nhất lỗi. `pending`: còn Doc vừa viết, điều vừa ghi ở nhật ký hay phần vừa đổi chưa có
/// lượt sao lưu nào nhận.
/// Máy ngủ thì đồng hồ có thể chạy tiếp hoặc đứng yên tùy hệ điều hành; cả hai đều ra một lượt trong vòng
/// `limit` sau khi dậy (ca 7).
fn next_step(
    last_saved: Option<Instant>,
    now: Instant,
    unsaved: bool,
    pending: bool,
    limit: Duration,
) -> Step {
    let Some(last_saved) = last_saved.filter(|_| pending && !unsaved) else {
        return Step::Wait(None);
    };
    let left = limit.saturating_sub(now.saturating_duration_since(last_saved));
    if left.is_zero() {
        Step::Run
    } else {
        Step::Wait(Some(left))
    }
}

fn idle_limit() -> Result<Duration, AppError> {
    let minutes = u64::try_from(default_parameter("goi", "sao_luu_khi_ngung")?)
        .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?;
    Ok(Duration::from_secs(minutes * 60))
}

type ChangeObserver = Arc<dyn Fn(&Vault) + Send + Sync>;

/// Luồng hẹn giờ của một phiên kho. Bỏ đi thì luồng tự dừng; `join` chờ nó dừng hẳn.
pub(crate) struct IdleWatch {
    automatic: AutomaticBackup,
    /// Kho chỉ giữ tham chiếu yếu tới nơi nghe lượt ghi này.
    _changes: ChangeObserver,
    task: Mutex<Option<JoinHandle<()>>>,
}

impl IdleWatch {
    /// Gọi sau `AutomaticBackup::cancel`. Luồng không đọc kho nên dừng ngay, không giữ cửa sổ.
    pub(crate) fn join(&self) {
        let task = self
            .task
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        if let Some(task) = task {
            let _ = task.join();
        }
    }
}

impl Drop for IdleWatch {
    /// Không chờ: phiên có thể được bỏ ở chính luồng hẹn giờ.
    fn drop(&mut self) {
        self.automatic.cancel();
    }
}

impl AutomaticBackup {
    /// Không tạo được luồng thì chỉ mất lượt ngừng gõ; mở kho và lượt lúc rời Studio vẫn như thường.
    pub(crate) fn watch_idle(
        &self,
        session: Weak<Session>,
        vault: &Vault,
        codec: ExtraCodec,
    ) -> Option<IdleWatch> {
        let limit = idle_limit().ok()?;
        let automatic = self.clone();
        let task = thread::Builder::new()
            .name("idle-backup".into())
            .spawn(move || {
                while let Some(starts) = automatic.wait_until_idle(limit) {
                    let Some(session) = session.upgrade() else {
                        return;
                    };
                    let (automatic, codec) = (automatic.clone(), codec.clone());
                    // Đọc kho ở luồng nền: đóng kho không phải chờ một nơi lưu trả lời chậm.
                    tauri::async_runtime::spawn_blocking(move || {
                        let queued = automatic.accept_idle(&session).unwrap_or(false);
                        let vault = session.vault.clone();
                        drop(session);
                        if starts || queued {
                            automatic.work(
                                &vault,
                                codec.as_deref(),
                                BackupPolicy::SessionEnd,
                                &|| automatic.announce(),
                            );
                        }
                    });
                }
            })
            .ok()?;
        let noted = self.clone();
        let changes: ChangeObserver = Arc::new(move |_| noted.note_changed());
        vault.observe_content_commits(&changes);
        Some(IdleWatch {
            automatic: self.clone(),
            _changes: changes,
            task: Mutex::new(Some(task)),
        })
    }

    /// Ngủ tới khi tới hạn; rỗng khi phiên kho đã kết thúc. Trả về lượt này có phải tự mở việc nền không:
    /// nhận vai đó ngay trong khóa để lần báo xen giữa không mở việc thứ hai.
    fn wait_until_idle(&self, limit: Duration) -> Option<bool> {
        let mut progress = lock(&self.0.progress);
        loop {
            if self.0.cancel.load(std::sync::atomic::Ordering::Acquire) {
                return None;
            }
            let idle = &progress.idle;
            let pending = progress.has_pending();
            progress = match next_step(
                idle.last_saved,
                idle.now(),
                idle.save_failing,
                pending,
                limit,
            ) {
                Step::Run => {
                    progress.idle.last_saved = None;
                    return Some(!std::mem::replace(&mut progress.working, true));
                }
                Step::Wait(None) => self
                    .0
                    .idle_changed
                    .wait(progress)
                    .unwrap_or_else(PoisonError::into_inner),
                Step::Wait(Some(left)) => {
                    self.0
                        .idle_changed
                        .wait_timeout(progress, left)
                        .unwrap_or_else(PoisonError::into_inner)
                        .0
                }
            };
        }
    }

    /// Xếp phần vừa viết và vừa đổi. Chưa có nơi lưu hoặc thư mục kho đang mất thì để nguyên, không tính là lỗi.
    fn accept_idle(&self, session: &Session) -> Result<bool, AppError> {
        if usable_destination(&session.vault)?.is_none() {
            return Ok(false);
        }
        let changed = self.take_changes();
        let library = changed.everything;
        let found = self
            .existing_scopes(&session.vault, library)
            .and_then(|existing| Ok((self.take_written(&session.editor)?, existing)));
        let (written, existing) = match found {
            Ok(found) => found,
            Err(error) => {
                self.put_changes_back(changed);
                return Err(error);
            }
        };
        let mut scopes = unique_scopes(&written);
        let changed = changed.into_scopes(&existing);
        for scope in &changed {
            if !scopes.contains(scope) {
                scopes.push(*scope);
            }
        }
        {
            let mut progress = lock(&self.0.progress);
            progress.library.asked |= library;
            if scopes.is_empty() && !progress.library.asked {
                return Ok(false);
            }
            for (scope, target) in written {
                progress.idle.claim(scope, Claim::Doc(target));
            }
            for scope in changed {
                progress.idle.claim(scope, Claim::Changed);
            }
        }
        Ok(self.enqueue(scopes, BackupPolicy::SessionEnd))
    }

    fn existing_scopes(&self, vault: &Vault, every: bool) -> Result<Vec<PackageScope>, AppError> {
        if every {
            Backup::new(vault, &SystemClock::default()).automatic_scopes()
        } else {
            Ok(Vec::new())
        }
    }

    /// Kết quả của mọi lượt lưu Doc. Lưu lại được thì tính giờ từ lượt đó, không chạy bù ngay lúc đang gõ.
    pub(crate) fn note_save_result(&self, saved: bool) {
        let mut progress = lock(&self.0.progress);
        let was_failing = std::mem::replace(&mut progress.idle.save_failing, !saved);
        if saved && was_failing {
            if progress.idle.last_saved.is_some() {
                progress.idle.restart();
            }
            self.0.idle_changed.notify_all();
        }
    }

    /// Nối sự kiện cho giao diện. Giữ theo phiên kho, vì tay cầm của app giữ ngược lại trạng thái này.
    pub(crate) fn announce_to<R: Runtime>(&self, app: &AppHandle<R>) {
        let app = app.clone();
        let _ = self.0.announce.set(Box::new(move || notify_changed(&app)));
    }

    fn announce(&self) {
        if let Some(announce) = self.0.announce.get() {
            announce();
        }
    }

    /// Cho đồng hồ của hẹn giờ chạy trước `by`.
    #[cfg(test)]
    pub(crate) fn advance_idle(&self, by: Duration) {
        lock(&self.0.progress).idle.ahead += by;
        self.0.idle_changed.notify_all();
    }

    /// Hẹn giờ đã xét xong giờ hiện tại và không còn việc nền nào.
    #[cfg(test)]
    pub(crate) fn has_settled(&self) -> bool {
        let limit = idle_limit().unwrap();
        let progress = lock(&self.0.progress);
        let idle = &progress.idle;
        let pending = progress.has_pending();
        !progress.working
            && next_step(
                idle.last_saved,
                idle.now(),
                idle.save_failing,
                pending,
                limit,
            ) != Step::Run
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIMIT: Duration = Duration::from_secs(600);

    fn minutes(count: u64) -> Duration {
        Duration::from_secs(count * 60)
    }

    #[test]
    fn the_limit_comes_from_the_catalog() {
        assert_eq!(idle_limit().unwrap(), LIMIT);
    }

    #[test]
    fn a_turn_runs_ten_minutes_after_the_last_save() {
        // Ca 1, 2.
        let saved = Instant::now();
        let step = |after| next_step(Some(saved), saved + after, false, true, LIMIT);
        assert_eq!(step(minutes(9)), Step::Wait(Some(minutes(1))));
        assert_eq!(step(minutes(10)), Step::Run);
    }

    #[test]
    fn waking_from_sleep_runs_within_ten_minutes_on_either_kind_of_clock() {
        // Ca 7: ngủ lúc mới ngừng 3 phút, dậy sau 8 giờ.
        let saved = Instant::now();
        let step = |after| next_step(Some(saved), saved + after, false, true, LIMIT);
        assert_eq!(step(minutes(3 + 8 * 60)), Step::Run);
        assert_eq!(step(minutes(3)), Step::Wait(Some(minutes(7))));
    }

    #[test]
    fn nothing_is_scheduled_without_unsaved_work_or_while_saving_fails() {
        // Ca 3, 4, 8.
        let saved = Instant::now();
        let later = saved + minutes(180);
        for (last_saved, failing, pending) in [
            (None, false, true),
            (Some(saved), false, false),
            (Some(saved), true, true),
        ] {
            let step = next_step(last_saved, later, failing, pending, LIMIT);
            assert_eq!(step, Step::Wait(None));
        }
    }
}
