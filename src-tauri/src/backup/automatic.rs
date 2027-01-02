//! Sao lưu tự động khi rời Studio hay Hành trình viết, khi ngừng gõ và tạo bù sau khi mở kho (17 §7.3, P-B61,
//! P-E97, P-G65).
//! Giao diện chỉ báo lúc mở và lúc rời; phạm vi, thứ tự, lượt hủy và lỗi đã gặp giữ ở đây theo phiên kho.

mod changes;
pub(crate) mod idle;

use std::{
    cell::Cell,
    collections::{HashMap, VecDeque},
    path::Path,
    sync::{
        Arc, Condvar, Mutex, MutexGuard, OnceLock, PoisonError,
        atomic::{AtomicBool, Ordering},
    },
    time::Instant,
};

use lilikan_core::{
    common::{
        clock::SystemClock,
        error::AppError,
        id::{OpId, StoryId},
    },
    foundation::{
        n1_vault::{
            backup::{Backup, BackupOutcome, BackupPolicy},
            package::{PackageCodec, PackageScope},
            storage::Vault,
        },
        n3_editor::{DocTarget, Editor},
        n6_framework::diagnostics::{SampleKind, SampleReporter},
    },
};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Runtime, State};
use uuid::Uuid;

use self::{
    changes::{Changes, Pending},
    idle::IdleTurn,
};
use super::manual::{active_destination, with_backup_request, with_extra_codec};
use crate::{
    journal::JournalSettler,
    state::{AppState, Session},
};

/// Những lúc giao diện báo. Tập này là hợp đồng của lệnh.
#[derive(Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) enum VaultBackupTrigger {
    LeftStudio,
    /// Rời Hành trình viết (P-G65).
    LeftJourney,
    Opened,
    /// Vừa vào một màn. Chỉ nhớ phạm vi cho lần ngừng kế, không chạy sao lưu (P-C47).
    ScreenChanged,
}

/// Truyện của màn vừa vào.
#[derive(Clone, Copy, PartialEq, Eq, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultBackupScreen {
    story_id: StoryId,
}

#[derive(Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultBackupAutoReq {
    op_id: OpId,
    trigger: VaultBackupTrigger,
    /// Chỉ đọc ở `screen_changed`; rỗng là màn chung: Thư viện, Ý tưởng, Lưu trữ.
    #[serde(default)]
    #[cfg_attr(test, ts(optional))]
    scope: Option<VaultBackupScreen>,
}

/// Điều giao diện đã báo ở một `op_id`.
type Report = (VaultBackupTrigger, Option<VaultBackupScreen>);

#[derive(Clone, Copy, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultBackupAutoRes {
    /// Kho có nội dung để sao lưu nhưng không có nơi lưu nào dùng được, kể cả thư mục kho.
    no_destination: bool,
}

/// Lỗi của lượt gần nhất, giữ tới khi phạm vi sao lưu được, không còn, hoặc nơi lưu đổi.
struct Failure {
    scope: PackageScope,
    destination: String,
    error: AppError,
}

#[derive(Default)]
struct Progress {
    /// Doc đã ghi bền mà chưa có lượt nào nhận. Chỉ quên khi lượt phủ nó đã vào `waiting`.
    written: Vec<DocTarget>,
    /// Mục tiêu, cột mốc hay ghi chú đã ghi mà chưa có lượt nào nhận (P-G65).
    journal_written: bool,
    /// Phần đổi mà không lệnh nào nói là của Doc nào: Wiki, Timeline, ý tưởng… (P-C47).
    changes: Changes,
    /// Đã nhận lượt tạo bù của phiên kho này.
    caught_up: bool,
    waiting: VecDeque<(PackageScope, BackupPolicy)>,
    working: bool,
    /// Lượt gần nhất dừng vì thiếu thư mục kho hay nơi lưu. Lượt chạy được kế tiếp phải báo, dù không có bản mới.
    paused: bool,
    failures: Vec<Failure>,
    library: LibraryTurn,
    idle: IdleTurn,
}

/// Tập vừa viết đã được một lượt nhận, kèm lần ngừng gõ đang chờ của nó.
struct Taken {
    written: Vec<DocTarget>,
    journal_written: bool,
    last_saved: Option<Instant>,
}

/// Điều phải nhớ lại nếu phạm vi vừa xếp không sao lưu được.
#[derive(Clone, Copy)]
enum Claim {
    Doc(DocTarget),
    Changed,
}

impl Progress {
    fn remember(&mut self, target: DocTarget) {
        if !self.written.contains(&target) {
            self.written.push(target);
        }
    }

    fn has_pending(&self) -> bool {
        !self.written.is_empty() || self.journal_written || !self.changes.is_empty()
    }

    /// Còn phần đổi chưa xếp thì giữ hẹn giờ: rời Studio hay Hành trình viết không nhận phần đó.
    fn take(&mut self) -> Taken {
        let last_saved = self.idle.last_saved;
        if self.changes.is_empty() {
            self.idle.last_saved = None;
        }
        Taken {
            written: std::mem::take(&mut self.written),
            journal_written: std::mem::take(&mut self.journal_written),
            last_saved,
        }
    }

    /// Lượt sắp chạy các phạm vi này cũng phủ phần đổi đã ghi nhận của chúng.
    fn claim_changes(&mut self, scopes: &[PackageScope]) {
        for scope in self.changes.take_in(scopes) {
            self.idle.claim(scope, Claim::Changed);
        }
        if !self.has_pending() {
            self.idle.last_saved = None;
        }
    }

    /// Doc lưu xen giữa đã được ghi nhận lại nên không thêm lần hai, và giờ của nó mới hơn nên được giữ.
    fn put_back(&mut self, taken: Taken) {
        for target in taken.written {
            self.remember(target);
        }
        self.journal_written |= taken.journal_written;
        self.idle.last_saved = self.idle.last_saved.or(taken.last_saved);
    }

    /// Phạm vi do lượt ngừng gõ xếp vào đã chạy xong. Lỗi thì phần đó vẫn chưa sao lưu, nên trả về tập vừa viết
    /// để lần rời Studio hay lần ngừng gõ kế nhận; không đặt lại giờ để hẹn giờ không tự chạy mãi (ca 8b).
    fn release_claimed(&mut self, scope: PackageScope, error: Option<&AppError>) {
        for claim in self.idle.release(scope) {
            match claim {
                Claim::Doc(target) if error.is_some() => self.remember(target),
                Claim::Changed if error.is_some_and(|error| !is_gone(error)) => {
                    self.changes.add(scope);
                }
                Claim::Doc(_) | Claim::Changed => {}
            }
        }
    }
}

/// Lượt Toàn Thư viện không vào `waiting`: luồng nền hỏi nhịp khi hàng đã hết việc (P-A92).
#[derive(Default)]
struct LibraryTurn {
    running: bool,
    /// Nhật ký hay phần chung của Thư viện đổi sau khi lượt đang chạy đã xét, nên phải hỏi nhịp lại một lần.
    asked: bool,
    /// Số lượt tay đang chờ hoặc đang chạy. Còn lượt tay thì không bắt đầu lượt tự chụp Thư viện.
    manual: usize,
    /// Nơi lưu và dấu nhật ký đã chụp chỉ để so mà không ra gói mới. Doc lưu bền hay nhật ký đổi sau đó mới
    /// cho so lại trong phiên này.
    compared_at: Option<(String, Option<String>)>,
    /// Nơi lưu mà lượt gần nhất đã lỗi. Không tự thử lại ở đó cho tới khi một lượt tay thành công.
    failed_at: Option<String>,
}

thread_local! {
    static DOC_SAVE: Cell<bool> = const { Cell::new(false) };
}

#[derive(Default)]
struct Shared {
    /// Rỗng khi phiên kho không có bộ ghi.
    journal: Option<JournalSettler>,
    /// Lượt lưu cũng lấy khóa này nên chỉ giữ trong bộ nhớ, không đọc kho khi đang giữ.
    progress: Mutex<Progress>,
    /// Kết quả theo `op_id`. Giữ suốt lượt tính để hai lần gửi trùng nhau chỉ tính một lần.
    answered: Mutex<HashMap<OpId, (Report, VaultBackupAutoRes)>>,
    cancel: AtomicBool,
    /// Dừng riêng lượt Toàn Thư viện. Chỉ đổi khi giữ `progress`, để không mất lệnh dừng gửi đúng lúc bắt đầu.
    cancel_library: AtomicBool,
    /// Đánh thức luồng hẹn giờ khi `progress.idle` đổi hoặc khi phiên kho kết thúc.
    idle_changed: Condvar,
    /// Báo giao diện sau lượt không do lệnh nào gọi. Rỗng thì lượt vẫn chạy, chỉ không báo.
    announce: OnceLock<Box<dyn Fn() + Send + Sync>>,
    reporter: SampleReporter,
}

/// Lượt sao lưu tay đang chờ hoặc đang chạy.
pub(super) struct ManualTurn(AutomaticBackup);

impl Drop for ManualTurn {
    fn drop(&mut self) {
        lock(&self.0.0.progress).library.manual -= 1;
    }
}

/// Phần sao lưu tự động của một phiên kho. Luồng nền không giữ `Session`, chỉ giữ kho trong lúc chạy.
#[derive(Clone, Default)]
pub(crate) struct AutomaticBackup(Arc<Shared>);

impl AutomaticBackup {
    pub(crate) fn new(reporter: SampleReporter, journal: Option<JournalSettler>) -> Self {
        Self(Arc::new(Shared {
            journal,
            reporter,
            ..Shared::default()
        }))
    }

    /// Để lại một dòng chẩn đoán cho lượt vừa lỗi, tay hay tự động (P-G41).
    pub(super) fn report_failure(&self, started: Instant, error: &AppError) {
        self.0.reporter.failed(
            SampleKind::BackupFailed,
            &error.code,
            started,
            Instant::now(),
        );
    }

    /// Ghi nhận Doc vừa có thay đổi đã lưu bền. Phạm vi suy khi sao lưu, vì Doc có thể được dời trước lúc đó.
    pub(crate) fn note_saved(&self, target: DocTarget) {
        let mut progress = lock(&self.0.progress);
        progress.library.compared_at = None;
        progress.remember(target);
        progress.idle.restart();
        self.0.idle_changed.notify_all();
    }

    /// Lưu bản văn: `note_saved`, `note_session_end` báo đúng Doc nên tín hiệu ghi của lượt này không tính. Lượt khép
    /// phiên không có chữ mới vẫn ghi vào kho, và không được hẹn giờ hay so lại Toàn Thư viện (P-E97).
    /// Kho báo lượt ghi ngay trên luồng đã ghi nên dấu này chỉ cần theo luồng.
    pub(crate) fn during_doc_save<T>(save: impl FnOnce() -> T) -> T {
        struct Reset;
        impl Drop for Reset {
            fn drop(&mut self) {
                DOC_SAVE.set(false);
            }
        }
        DOC_SAVE.set(true);
        let _reset = Reset;
        save()
    }

    /// Một lượt ghi vừa đổi nội dung kho, không rõ phần nào. Chạy trên luồng ghi nên chỉ nhớ và đánh thức.
    fn note_changed(&self) {
        if DOC_SAVE.get() {
            return;
        }
        let mut progress = lock(&self.0.progress);
        progress.library.compared_at = None;
        progress.changes.note();
        progress.idle.restart();
        self.0.idle_changed.notify_all();
    }

    /// Vừa ghi một điều ở Hành trình viết. Không xét sao lưu ngay: chờ rời màn hoặc lượt ngừng tay.
    pub(crate) fn note_journal_saved(&self) {
        let mut progress = lock(&self.0.progress);
        progress.journal_written = true;
        progress.idle.restart();
        self.0.idle_changed.notify_all();
    }

    /// Chờ bộ ghi ghi bền trước khi đọc nhật ký vào gói. Chỉ gói Toàn Thư viện kèm nhật ký.
    pub(super) fn settle_journal(&self, scope: PackageScope) {
        if scope == PackageScope::Library
            && let Some(journal) = &self.0.journal
        {
            journal.settle();
        }
    }

    /// Lượt khép phiên không ra chữ mới: Truyện vẫn được xét khi rời Studio, nhưng dấu đã so của Toàn Thư viện
    /// còn đúng và hẹn giờ ngừng gõ không tính lại.
    pub(crate) fn note_session_end(&self, target: DocTarget) {
        lock(&self.0.progress).remember(target);
    }

    /// Doc vừa dời sang ngữ cảnh khác: đích cũ không còn chủ, để nguyên thì bị xếp nhầm là mục Thư viện (P-B60).
    pub(crate) fn note_moved(&self, from: DocTarget, to: DocTarget) {
        let mut progress = lock(&self.0.progress);
        // Bản thảo đã thuộc Truyện: phạm vi riêng của nó không còn lượt nào để xóa lỗi.
        progress
            .failures
            .retain(|failure| failure.scope != PackageScope::LibraryItem(from.doc_id.0));
        let count = progress.written.len();
        progress.written.retain(|target| *target != from);
        if progress.written.len() != count && !progress.written.contains(&to) {
            progress.written.push(to);
        }
        progress.idle.moved(from, to);
    }

    /// Phiên kho kết thúc: lượt đang chạy dừng ở biên kế, phần còn lại bỏ. Không chờ.
    pub(crate) fn cancel(&self) {
        let mut progress = lock(&self.0.progress);
        self.0.cancel.store(true, Ordering::Release);
        self.0.cancel_library.store(true, Ordering::Release);
        progress.waiting.clear();
        self.0.idle_changed.notify_all();
    }

    /// Lượt tay sắp vào hàng của lõi: lượt tự chụp Toàn Thư viện dài nên phải nhường, lần báo sau làm lại.
    pub(super) fn begin_manual(&self) -> ManualTurn {
        let mut progress = lock(&self.0.progress);
        progress.library.manual += 1;
        if progress.library.running {
            self.0.cancel_library.store(true, Ordering::Release);
        }
        drop(progress);
        ManualTurn(self.clone())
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

    #[cfg(test)]
    pub(crate) fn manual_is_waiting(&self) -> bool {
        lock(&self.0.progress).library.manual > 0
    }

    /// Lượt tay thành công: nơi lưu dùng được, nên Toàn Thư viện được tự thử lại.
    pub(super) fn manual_succeeded(&self) {
        lock(&self.0.progress).library.failed_at = None;
    }

    /// Ghi kết quả một lượt, tay hay tự động. Lượt bị hủy không đổi điều đã biết về phạm vi.
    /// Trả về việc lỗi đang báo có đổi không.
    pub(crate) fn settle<T>(
        &self,
        scope: PackageScope,
        destination: &str,
        result: &Result<T, AppError>,
    ) -> bool {
        let mut progress = lock(&self.0.progress);
        let count = progress.failures.len();
        match result {
            Ok(_) => {
                progress
                    .failures
                    .retain(|failure| !shown_on(scope, failure.scope));
                progress.failures.len() != count
            }
            Err(error) if error.code == "op.cancelled" => false,
            Err(error) => {
                let known = progress.failures.iter().any(|failure| {
                    failure.scope == scope
                        && failure.destination == destination
                        && failure.error == *error
                });
                if known {
                    return false;
                }
                progress.failures.retain(|failure| failure.scope != scope);
                let gone = is_gone(error);
                if !gone {
                    progress.failures.push(Failure {
                        scope,
                        destination: destination.to_owned(),
                        error: error.clone(),
                    });
                }
                !gone || progress.failures.len() != count
            }
        }
    }

    /// Lỗi đầu tiên ở nơi lưu đang dùng, kèm tên hiện tại của phạm vi. Phạm vi không còn thì bỏ lỗi của nó:
    /// lượt đang chạy lúc bản thảo dời đi có thể ghi lỗi sau `note_moved`.
    /// Dòng Toàn Thư viện cũng hiện lỗi của bản thảo độc lập, nên hỏi dòng đó thì lỗi của chính nó đi trước.
    pub(super) fn first_failure(
        &self,
        backup: &Backup<'_>,
        destination: &str,
        listed: PackageScope,
    ) -> Result<Option<(PackageScope, String, AppError)>, AppError> {
        loop {
            let first = {
                let progress = lock(&self.0.progress);
                let mut here = progress
                    .failures
                    .iter()
                    .filter(|failure| failure.destination == destination);
                here.next()
                    .map(|first| {
                        if listed != first.scope && shown_on(listed, first.scope) {
                            here.find(|failure| failure.scope == listed)
                                .unwrap_or(first)
                        } else {
                            first
                        }
                    })
                    .map(|failure| (failure.scope, failure.error.clone()))
            };
            let Some((scope, error)) = first else {
                return Ok(None);
            };
            match backup.scope_title(scope) {
                Ok(title) => return Ok(Some((scope, title, error))),
                Err(gone) if gone.code.starts_with("notfound.") => lock(&self.0.progress)
                    .failures
                    .retain(|failure| failure.scope != scope),
                Err(error) => return Err(error),
            }
        }
    }

    /// Kho vừa nối sang thư mục khác: như lúc vừa mở, lần báo `opened` kế tiếp tạo bù mọi phạm vi (P-E90).
    pub(super) fn folder_connected(&self) {
        let mut progress = lock(&self.0.progress);
        progress.caught_up = false;
        progress.library.compared_at = None;
        progress.library.failed_at = None;
    }

    /// Nơi lưu vừa được ghi: lỗi ở nơi khác không còn đúng.
    pub(crate) fn destination_saved(&self, destination: &str) {
        let mut progress = lock(&self.0.progress);
        progress
            .failures
            .retain(|failure| failure.destination == destination);
        if progress.library.failed_at.as_deref() != Some(destination) {
            progress.library.failed_at = None;
        }
    }

    pub(super) fn has_failed(&self, scope: PackageScope, destination: &str) -> bool {
        lock(&self.0.progress)
            .failures
            .iter()
            .any(|failure| shown_on(scope, failure.scope) && failure.destination == destination)
    }

    /// Đã có lượt lỗi ở nơi lưu này, của phạm vi nào cũng tính.
    pub(super) fn has_failed_at(&self, destination: &str) -> bool {
        lock(&self.0.progress)
            .failures
            .iter()
            .any(|failure| failure.destination == destination)
    }

    /// Xếp phạm vi và cho biết cần mở luồng nền. Phạm vi vừa viết đi trước phần tạo bù còn chờ.
    /// Hàng rỗng vẫn mở luồng, vì chỉ luồng nền mới hỏi nhịp của Toàn Thư viện.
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
        !std::mem::replace(&mut progress.working, true)
    }

    fn next(&self) -> Option<(PackageScope, BackupPolicy)> {
        let mut progress = lock(&self.0.progress);
        if self.0.cancel.load(Ordering::Acquire) {
            return None;
        }
        let next = progress.waiting.pop_front();
        if next.is_none() {
            progress.library.asked = false;
        }
        next
    }

    /// Dừng luồng nền nếu hàng vẫn rỗng. Phạm vi xếp vào trong lúc hỏi nhịp không có luồng nào khác nhận.
    fn stop(&self) -> bool {
        let mut progress = lock(&self.0.progress);
        progress.working = !self.0.cancel.load(Ordering::Acquire)
            && (!progress.waiting.is_empty() || progress.library.asked);
        !progress.working
    }

    /// Thư mục kho hoặc nơi lưu không còn: trả phạm vi về đầu hàng và dừng luồng nền. Lần báo sau chạy tiếp.
    fn pause(&self, scope: PackageScope, policy: BackupPolicy) {
        let mut progress = lock(&self.0.progress);
        progress.working = false;
        progress.paused = true;
        if !self.0.cancel.load(Ordering::Acquire)
            && !progress.waiting.iter().any(|(queued, _)| *queued == scope)
        {
            progress.waiting.push_front((scope, policy));
        }
    }

    /// Mỗi lúc chỉ gửi một phạm vi vào hàng của lõi, nên lượt tay chờ nhiều nhất một phạm vi.
    /// Gọi `notify` sau mỗi phạm vi có gì khác để hiện: bản mới, lỗi, tạm dừng hay ghi chú về bản cũ (P-G59).
    fn work(
        &self,
        vault: &Vault,
        codec: Option<&dyn PackageCodec>,
        reported: BackupPolicy,
        notify: &dyn Fn(),
    ) {
        loop {
            let Some((scope, policy)) = self.next() else {
                self.back_up_library(vault, codec, reported, notify);
                if self.stop() {
                    return;
                }
                continue;
            };
            // Nơi lưu và thư mục kho có thể đổi giữa hai phạm vi.
            let Ok(Some(destination)) = usable_destination(vault) else {
                self.pause(scope, policy);
                // Thanh trạng thái cần biết là vừa tạm dừng (P-E90).
                return notify();
            };
            let started = Instant::now();
            let result = self.back_up(vault, codec, &destination, scope, policy, &self.0.cancel);
            // Nơi lưu là thư mục kho và vừa mất giữa lượt: phạm vi chờ thư mục trở lại, không tính là lỗi.
            if result.is_err() && is_paused(vault) {
                return self.pause(scope, policy);
            }
            if self.finish_turn(started, scope, &destination, &result) {
                notify();
            }
        }
    }

    /// Hàng đã hết việc: tạo gói Toàn Thư viện nếu tới nhịp. Nhịp đọc từ đĩa nên hỏi ngoài khóa `progress`.
    fn back_up_library(
        &self,
        vault: &Vault,
        codec: Option<&dyn PackageCodec>,
        policy: BackupPolicy,
        notify: &dyn Fn(),
    ) {
        const SCOPE: PackageScope = PackageScope::Library;
        let Ok(Some(destination)) = usable_destination(vault) else {
            return;
        };
        {
            let progress = lock(&self.0.progress);
            let here = Some(destination.as_str());
            if progress.library.failed_at.as_deref() == here {
                return;
            }
        }
        let started = Instant::now();
        let clock = SystemClock::default();
        let backup = Backup::new(vault, &clock);
        // Đọc dấu nhật ký trước khi chụp: điều ghi xen giữa làm dấu khác đi nên lần báo sau so lại.
        let due = backup
            .library_is_due(Path::new(&destination))
            .and_then(|due| {
                if !due {
                    return Ok(None);
                }
                self.settle_journal(SCOPE);
                let stamp = with_backup_request(Path::new(&destination), SCOPE, policy, |req| {
                    backup.journal_stamp(req)
                })?;
                Ok(Some((destination.clone(), stamp)))
            });
        let result = match due {
            Ok(None) => return,
            Ok(Some(compared)) => {
                if !self.begin_library(compared) {
                    return;
                }
                let cancel = &self.0.cancel_library;
                let result = self.back_up(vault, codec, &destination, SCOPE, policy, cancel);
                self.end_library(result.as_ref().is_ok_and(|outcome| !outcome.created));
                result
            }
            // Truyện vừa lỗi ở chính nơi lưu này: thẻ đã báo, lần báo sau hỏi lại.
            Err(_) if self.has_failed_at(&destination) => return,
            Err(error) => Err(error),
        };
        if result.is_err() && is_paused(vault) {
            return;
        }
        if result
            .as_ref()
            .is_err_and(|error| error.code != "op.cancelled")
        {
            lock(&self.0.progress).library.failed_at = Some(destination.clone());
        }
        if self.finish_turn(started, SCOPE, &destination, &result) {
            notify();
        }
    }

    /// Chốt một lượt tự động: nhớ kết quả cho thẻ sao lưu và để lại dòng chẩn đoán nếu lỗi. Trả về việc thẻ sao
    /// lưu có gì khác để hiện không.
    fn finish_turn(
        &self,
        started: Instant,
        scope: PackageScope,
        destination: &str,
        result: &Result<BackupOutcome, AppError>,
    ) -> bool {
        if let Err(error) = result
            && !is_gone(error)
        {
            self.report_failure(started, error);
        }
        let failure_changed = self.settle(scope, destination, result);
        let mut progress = lock(&self.0.progress);
        progress.release_claimed(scope, result.as_ref().err());
        let resumed = std::mem::take(&mut progress.paused);
        drop(progress);
        failure_changed
            || resumed
            || result
                .as_ref()
                .is_ok_and(|outcome| outcome.created || outcome.problems_changed)
    }

    /// Không bắt đầu khi phiên kho đã kết thúc, có lượt tay đang chờ, hoặc đã so đúng nội dung này rồi.
    fn begin_library(&self, compared: (String, Option<String>)) -> bool {
        let mut progress = lock(&self.0.progress);
        if self.0.cancel.load(Ordering::Acquire)
            || progress.library.manual > 0
            || progress.library.compared_at.as_ref() == Some(&compared)
        {
            return false;
        }
        progress.library.running = true;
        // Đặt trước khi chụp: Doc lưu xen giữa sẽ xóa dấu này, không bị kết quả của lượt đang chạy che mất.
        progress.library.compared_at = Some(compared);
        true
    }

    /// `reused`: lượt chụp chỉ để so, dùng lại gói cũ.
    fn end_library(&self, reused: bool) {
        let mut progress = lock(&self.0.progress);
        progress.library.running = false;
        if !reused {
            progress.library.compared_at = None;
        }
        let closed = self.0.cancel.load(Ordering::Acquire);
        self.0.cancel_library.store(closed, Ordering::Release);
    }

    fn back_up(
        &self,
        vault: &Vault,
        codec: Option<&dyn PackageCodec>,
        destination: &str,
        scope: PackageScope,
        policy: BackupPolicy,
        cancel: &AtomicBool,
    ) -> Result<BackupOutcome, AppError> {
        let job_id = Uuid::new_v4();
        let clock = SystemClock::default();
        let backup = Backup::new(vault, &clock);
        let (codecs, _) = super::package_codecs()?;
        let codecs = with_extra_codec(codecs, codec)?;
        with_backup_request(Path::new(destination), scope, policy, |request| {
            backup.run_with_outcome(job_id, request, &codecs, cancel)
        })
    }

    /// Nhận tập vừa viết và suy phạm vi hiện tại của từng Doc. Điều vừa ghi ở nhật ký không có phạm vi riêng:
    /// chỉ hẹn luồng nền hỏi lại nhịp của Toàn Thư viện. Lần ngừng gõ đang chờ coi như đã được lượt này phủ.
    fn take_written(&self, editor: &Editor) -> Result<Vec<(PackageScope, DocTarget)>, AppError> {
        let taken = lock(&self.0.progress).take();
        let mut found = Vec::new();
        for target in &taken.written {
            match editor.doc_scope(*target) {
                Ok(scope) => {
                    let scope = scope
                        .story_id
                        .map_or(PackageScope::LibraryItem(target.doc_id.0), |story| {
                            PackageScope::Story(story.0)
                        });
                    found.push((scope, *target));
                }
                // Doc đã bị xóa sau khi lưu thì không còn phạm vi để sao lưu.
                Err(error) if error.code.starts_with("notfound.") => {}
                Err(error) => {
                    self.put_back(taken);
                    return Err(error);
                }
            }
        }
        if taken.journal_written {
            lock(&self.0.progress).library.asked = true;
        }
        Ok(found)
    }

    fn put_back(&self, taken: Taken) {
        lock(&self.0.progress).put_back(taken);
        self.0.idle_changed.notify_all();
    }

    fn take_changes(&self) -> Pending {
        lock(&self.0.progress).changes.take()
    }

    fn put_changes_back(&self, pending: Pending) {
        lock(&self.0.progress).changes.put_back(pending);
    }

    /// Lượt tạo bù nhận mọi phạm vi, gồm cả tập vừa viết và phần vừa đổi. Quên tập trước khi đọc kho: lượt ghi
    /// xen giữa được ghi nhận lại, không bị sót.
    fn take_all(
        &self,
        candidates: impl FnOnce() -> Result<Vec<PackageScope>, AppError>,
    ) -> Result<Vec<PackageScope>, AppError> {
        let changed = self.take_changes();
        let taken = lock(&self.0.progress).take();
        match candidates() {
            Ok(scopes) => {
                let mut progress = lock(&self.0.progress);
                progress.caught_up = true;
                progress.library.asked |= taken.journal_written || changed.everything;
                for scope in changed.into_scopes(&scopes) {
                    progress.idle.claim(scope, Claim::Changed);
                }
                Ok(scopes)
            }
            Err(error) => {
                self.put_changes_back(changed);
                self.put_back(taken);
                Err(error)
            }
        }
    }

    fn accept(
        &self,
        session: &Session,
        (trigger, screen): Report,
        spawn: impl FnOnce(BackupPolicy),
    ) -> Result<VaultBackupAutoRes, AppError> {
        let vault = &session.vault;
        let mut res = VaultBackupAutoRes {
            no_destination: false,
        };
        if vault.is_read_only() {
            return Ok(res);
        }
        if matches!(trigger, VaultBackupTrigger::ScreenChanged) {
            let story = screen.map(|screen| screen.story_id.0);
            lock(&self.0.progress).changes.enter(story);
            return Ok(res);
        }
        let clock = SystemClock::default();
        let candidates = || Backup::new(vault, &clock).automatic_scopes();
        let active = active_destination(vault)?;
        if active.path.is_none() {
            res.no_destination = !candidates()?.is_empty();
            return Ok(res);
        }
        if active.is_paused() {
            return Ok(res);
        }
        let left = matches!(
            trigger,
            VaultBackupTrigger::LeftStudio | VaultBackupTrigger::LeftJourney
        );
        let (scopes, policy) = if left {
            let scopes = unique_scopes(&self.take_written(&session.editor)?);
            lock(&self.0.progress).claim_changes(&scopes);
            (scopes, BackupPolicy::SessionEnd)
        } else {
            let scopes = if lock(&self.0.progress).caught_up {
                Vec::new()
            } else {
                self.take_all(candidates)?
            };
            // Đã tạo bù thì không thêm phạm vi, chỉ chạy tiếp phần đang chờ thư mục kho.
            (scopes, BackupPolicy::CatchUp)
        };
        if self.enqueue(scopes, policy) {
            spawn(policy);
        }
        Ok(res)
    }
}

/// Mỗi phạm vi một lần, theo thứ tự được viết.
fn unique_scopes(written: &[(PackageScope, DocTarget)]) -> Vec<PackageScope> {
    let mut scopes = Vec::new();
    for (scope, _) in written {
        if !scopes.contains(scope) {
            scopes.push(*scope);
        }
    }
    scopes
}

/// Phạm vi đã xóa hoặc đã dời thì không còn gì để sao lưu.
fn is_gone(error: &AppError) -> bool {
    error.code.starts_with("notfound.")
}

/// Lỗi của phạm vi `failed` có hiện ở dòng `listed` của thẻ sao lưu không. Thẻ không có dòng riêng cho bản
/// thảo độc lập nên lỗi của nó hiện ở dòng Toàn Thư viện; lượt Toàn Thư viện cũng sao lưu nó.
fn shown_on(listed: PackageScope, failed: PackageScope) -> bool {
    listed == failed
        || (listed == PackageScope::Library && matches!(failed, PackageScope::LibraryItem(_)))
}

/// Nơi lưu đang dùng, trống khi chưa có hoặc khi đang tạm dừng. Mất thư mục kho chỉ tạm dừng khi nơi lưu
/// đi theo thư mục đó; nơi lưu riêng ở ổ khác vẫn chạy (P-E90, ca 8b).
fn usable_destination(vault: &Vault) -> Result<Option<String>, AppError> {
    let active = active_destination(vault)?;
    Ok(if active.is_paused() {
        None
    } else {
        active.path
    })
}

fn is_paused(vault: &Vault) -> bool {
    active_destination(vault).is_ok_and(|active| active.is_paused())
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Báo giao diện đọc lại `vault_backup_list`: sau mỗi lượt tay, và sau lượt tự động có gì khác để hiện. Không
/// kèm dữ liệu.
pub(super) fn notify_changed<R: Runtime>(app: &AppHandle<R>) {
    // Cửa sổ có thể đã đóng; lần mở sau tự đọc.
    let _ = app.emit("lilikan://backup-changed", ());
}

/// Nhận thời điểm do giao diện báo, xếp việc sao lưu nền rồi trả ngay. Lỗi của lượt nền chỉ hiện qua
/// `vault_backup_list`.
#[tauri::command(async)]
pub(crate) fn vault_backup_auto<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
    req: VaultBackupAutoReq,
) -> Result<VaultBackupAutoRes, AppError> {
    let session = state.session()?;
    let automatic = &session.automatic;
    let mut answered = lock(&automatic.0.answered);
    let report = (req.trigger, req.scope);
    if let Some((answered, res)) = answered.get(&req.op_id) {
        if *answered != report {
            return Err(AppError::new("conflict.state").with_detail("Backup trigger has changed"));
        }
        return Ok(*res);
    }
    let codec = state.extra_codec();
    let res = automatic.accept(&session, report, |reported| {
        let (automatic, vault) = (automatic.clone(), session.vault.clone());
        tauri::async_runtime::spawn_blocking(move || {
            automatic.work(&vault, codec.as_deref(), reported, &|| notify_changed(&app));
        });
    })?;
    answered.insert(req.op_id, (report, res));
    Ok(res)
}
