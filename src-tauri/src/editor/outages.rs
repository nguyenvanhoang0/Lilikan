//! Đợt lỗi lưu của từng bài (P-G41). Nhịp thử lại nằm ở giao diện, adapter chỉ thấy từng lượt lưu, nên
//! gom ở bộ nhớ: lượt lỗi đầu mở đợt, lượt lưu được hoặc lúc đóng kho khép đợt và để lại một dòng.

use std::{
    sync::{Mutex, MutexGuard, PoisonError, TryLockError},
    time::{Duration, Instant},
};

use lilikan_core::{
    common::error::AppError,
    foundation::{
        n3_editor::DocTarget,
        n6_framework::diagnostics::{SampleKind, SampleReporter},
    },
};

/// Mã của lượt lưu quá hạn mà lõi không trả lỗi nào.
const TIMEOUT: &str = "op.timeout";

struct Outage {
    target: DocTarget,
    /// Mã của lượt lỗi đầu tiên.
    code: String,
    first: Instant,
    last: Instant,
}

#[derive(Default)]
struct Attempts {
    /// Bài và giờ bắt đầu của các lượt chưa trả kết quả.
    running: Vec<(DocTarget, Instant)>,
    outages: Vec<Outage>,
    /// Kho đã đóng và đã ghi xong: lượt treo trả về muộn không thêm dòng thứ hai.
    closed: bool,
}

impl Attempts {
    fn position(&self, target: DocTarget) -> Option<usize> {
        self.outages
            .iter()
            .position(|outage| outage.target == target)
    }

    /// Mở đợt, hoặc kéo dài đợt đang mở của bài mà vẫn giữ mã đầu.
    fn fail(&mut self, target: DocTarget, code: &str, first: Instant, last: Instant) {
        match self.position(target) {
            Some(index) => self.outages[index].last = last,
            None => self.outages.push(Outage {
                target,
                code: code.to_owned(),
                first,
                last,
            }),
        }
    }
}

/// Các lượt lưu của một phiên kho. Khóa chỉ giữ trong lúc sửa danh sách, không giữ khi đang lưu.
pub(crate) struct SaveOutages {
    attempts: Mutex<Attempts>,
    reporter: SampleReporter,
    /// Quá hạn này thì màn đã báo chưa lưu được, dù lõi vẫn ghi xong. Rỗng thì không xét.
    limit: Option<Duration>,
}

impl SaveOutages {
    pub(crate) fn new(reporter: SampleReporter, limit: Option<Duration>) -> Self {
        Self {
            attempts: Mutex::default(),
            reporter,
            limit,
        }
    }

    /// Chạy một lượt lưu của `target` và ghi nhận kết quả. Kết quả trả về nguyên vẹn.
    pub(crate) fn observe<T>(
        &self,
        target: DocTarget,
        save: impl FnOnce() -> Result<T, AppError>,
    ) -> Result<T, AppError> {
        let started = Instant::now();
        self.lock().running.push((target, started));
        let saved = save();
        self.record(target, started, saved.as_ref().err());
        saved
    }

    /// Lượt lưu cuối của bài bị lỗi, hoặc còn lượt chưa trả kết quả.
    pub(super) fn is_unsaved(&self, target: DocTarget) -> bool {
        let attempts = self.lock();
        attempts.position(target).is_some()
            || (attempts.running.iter()).any(|(running, _)| *running == target)
    }

    fn record(&self, target: DocTarget, started: Instant, error: Option<&AppError>) {
        let ended = Instant::now();
        let mut attempts = self.lock();
        if attempts.closed {
            return;
        }
        if let Some(index) = attempts
            .running
            .iter()
            .position(|attempt| *attempt == (target, started))
        {
            attempts.running.swap_remove(index);
        }
        if let Some(error) = error {
            attempts.fail(target, &error.code, ended, ended);
        } else if let Some(index) = attempts.position(target) {
            let outage = attempts.outages.swap_remove(index);
            self.recovered(&outage.code, outage.first, ended);
        } else if self.is_late(started, ended) {
            self.recovered(TIMEOUT, started, ended);
        }
    }

    fn is_late(&self, started: Instant, now: Instant) -> bool {
        self.limit
            .is_some_and(|limit| now.saturating_duration_since(started) > limit)
    }

    fn recovered(&self, code: &str, first: Instant, ended: Instant) {
        self.reporter
            .failed(SampleKind::SaveRecovered, code, first, ended);
    }

    fn lock(&self) -> MutexGuard<'_, Attempts> {
        self.attempts.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Đóng kho: khép mọi đợt còn mở thành «chưa qua», tính tới lượt lỗi cuối. Lượt chưa trả kết quả mà
    /// đã quá hạn cũng là lỗi, tính tới lúc đóng.
    pub(crate) fn close(&self) {
        self.unrecovered(&mut self.lock());
    }

    /// Như `close` cho đường đóng dự phòng, nơi không được chờ: danh sách đang bị giữ thì bỏ.
    pub(crate) fn try_close(&self) {
        match self.attempts.try_lock() {
            Ok(mut attempts) => self.unrecovered(&mut attempts),
            Err(TryLockError::Poisoned(attempts)) => self.unrecovered(&mut attempts.into_inner()),
            Err(TryLockError::WouldBlock) => {}
        }
    }

    fn unrecovered(&self, attempts: &mut Attempts) {
        attempts.closed = true;
        let now = Instant::now();
        for (target, started) in std::mem::take(&mut attempts.running) {
            if self.is_late(started, now) {
                attempts.fail(target, TIMEOUT, started, now);
            }
        }
        for outage in attempts.outages.drain(..) {
            self.reporter.failed(
                SampleKind::SaveUnrecovered,
                &outage.code,
                outage.first,
                outage.last,
            );
        }
    }

    /// Dời lượt lỗi đầu của mọi đợt, và lúc bắt đầu của mọi lượt chưa trả kết quả, về trước, thay cho việc chờ thật
    /// trong bộ thử. Lượt đang chạy đã dời thì chỉ được trả kết quả sau khi kho đóng.
    #[cfg(test)]
    pub(crate) fn age(&self, by: Duration) {
        let mut attempts = self.lock();
        for outage in &mut attempts.outages {
            outage.first = outage.first.checked_sub(by).unwrap();
        }
        for (_, started) in &mut attempts.running {
            *started = started.checked_sub(by).unwrap();
        }
    }

    /// Số lượt lưu đã bắt đầu mà chưa trả kết quả.
    #[cfg(test)]
    pub(crate) fn running(&self) -> usize {
        self.lock().running.len()
    }

    /// Giữ danh sách trong lúc `body` chạy, như một lượt lưu đang ghi nhận.
    #[cfg(test)]
    pub(crate) fn while_held<T>(&self, body: impl FnOnce() -> T) -> T {
        let _held = self.lock();
        body()
    }
}
