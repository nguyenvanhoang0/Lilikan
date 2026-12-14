//! Đồng hồ của fixture và bằng chứng tại điểm chờ tín hiệu.

use std::{fmt, fs, path::PathBuf, time::Duration};

pub(super) const TICK: Duration = Duration::from_millis(10);
pub(super) const LIMIT: Duration = Duration::from_secs(15);
const STDERR_LINES: usize = 20;
// Cửa sổ lấy bằng chứng sau hạn, tách khỏi quyết định của lượt chờ.
const LATE_OBSERVATION: Duration = Duration::from_millis(200);

#[derive(Clone, Debug)]
pub(super) struct Reading {
    pub(super) role: String,
    pub(super) elapsed: Duration,
    pub(super) started_at: Duration,
    pub(super) prepared: Option<Duration>,
    pub(super) prepared_seen: Option<Duration>,
    pub(super) ready: Option<Duration>,
    pub(super) ready_signal: Option<Duration>,
    pub(super) ready_signal_seen: Option<Duration>,
    pub(super) prepares: bool,
    pub(super) exit: Option<(Duration, Option<i32>, bool)>,
    pub(super) stderr: Option<PathBuf>,
}

impl Reading {
    fn at_cutoff(&mut self, cutoff: Duration) {
        self.elapsed = cutoff.saturating_sub(self.started_at);
        self.prepared = self.prepared.filter(|at| *at < self.elapsed);
        self.ready_signal = self.ready_signal.filter(|at| *at < self.elapsed);
        self.ready = self.ready.filter(|at| *at < self.elapsed);
        self.prepared_seen = self.prepared.and(self.prepared_seen);
        self.ready_signal_seen = self.ready_signal.and(self.ready_signal_seen);
        self.exit = self.exit.filter(|(at, _, _)| *at <= self.elapsed);
    }
}

impl fmt::Display for Reading {
    fn fmt(&self, log: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mark = |point: Option<Duration>| point.map(|point| point.as_millis());
        let stage = if self.ready.is_some() {
            "ready"
        } else if self.prepared.is_some() {
            "prepared"
        } else {
            "spawned"
        };
        if let Some((at, code, expected)) = self.exit {
            let code = code.map_or_else(|| "unavailable".into(), |code| code.to_string());
            write!(
                log,
                "{} exited({code}) at {} ms, last stage {stage}, expected={expected}",
                self.role,
                at.as_millis()
            )?;
        } else {
            write!(log, "{} alive, last stage {stage}", self.role)?;
        }
        write!(
            log,
            ", elapsed={} ms, spawned=0 ms, prepared={:?} ms, ready={:?} ms, ready_signal={:?} ms",
            self.elapsed.as_millis(),
            mark(self.prepared),
            mark(self.ready),
            mark(self.ready_signal)
        )?;
        write!(
            log,
            ", prepared_seen={:?} ms, ready_signal_seen={:?} ms",
            mark(self.prepared_seen),
            mark(self.ready_signal_seen)
        )?;
        if let Some(path) = &self.stderr {
            let stderr = fs::read(path).unwrap_or_default();
            let stderr = String::from_utf8_lossy(&stderr);
            let lines = stderr.lines().count();
            writeln!(log, "\n{} stderr (last {STDERR_LINES} lines):", self.role)?;
            for line in stderr.lines().skip(lines.saturating_sub(STDERR_LINES)) {
                writeln!(log, "{line}")?;
            }
        }
        Ok(())
    }
}

#[derive(Debug)]
pub(super) struct Failure {
    pub(super) category: &'static str,
    pub(super) elapsed: Duration,
    pub(super) readings: Vec<Reading>,
    observed: Duration,
    page_error: Option<String>,
    late_signal: Option<(Duration, Duration)>,
}

impl fmt::Display for Failure {
    fn fmt(&self, log: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            log,
            "{} after {} ms",
            self.category,
            self.elapsed.as_millis()
        )?;
        if self.observed != self.elapsed {
            write!(log, " (observed at {} ms)", self.observed.as_millis())?;
        }
        if let Some(error) = &self.page_error {
            write!(log, "\nWebView error: {error}")?;
        }
        if let Some((written, seen)) = self.late_signal {
            write!(
                log,
                "\nlate signal written at {} ms, observed at {} ms",
                written.as_millis(),
                seen.as_millis()
            )?;
        }
        for reading in &self.readings {
            write!(log, "\n{reading}")?;
        }
        Ok(())
    }
}

pub(super) enum Signal {
    Pending,
    Seen,
    Written(Duration),
    PageError(String),
}

impl From<bool> for Signal {
    fn from(seen: bool) -> Self {
        if seen { Self::Seen } else { Self::Pending }
    }
}

pub(super) fn wait<S: Into<Signal>>(
    start: Duration,
    now: impl Fn() -> Duration,
    mut pause: impl FnMut(Duration),
    mut probe: impl FnMut() -> S,
    mut inspect: impl FnMut() -> Vec<Reading>,
) -> Result<(), Box<Failure>> {
    let elapsed = || now().saturating_sub(start);
    let mut sample = || {
        let signal = probe().into();
        let seen = elapsed();
        let readings = inspect();
        (signal, seen, readings, elapsed())
    };
    loop {
        // Mốc điều kiện đúng thuộc phép kiểm tín hiệu. Ảnh chụp sau đó chốt trạng thái thoát.
        let (mut signal, mut seen, mut readings, mut observed) = sample();
        let mut early_exit = unexpected_exit(&readings);
        if !early_exit && matches!(signal, Signal::Pending) && seen < LIMIT && observed >= LIMIT {
            // Marker có thể được ghi đúng hạn khi đang lấy ảnh. Đọc lại đúng tín hiệu đang chờ.
            (signal, seen, readings, observed) = sample();
            early_exit = unexpected_exit(&readings);
        }
        let (category, decided, page_error) = if let Signal::PageError(ref error) = signal
            && readings
                .iter()
                .any(|reading| reading.role == "A" && reading.exit.is_none())
        {
            ("a-error", observed, Some(error.clone()))
        } else if early_exit {
            ("thoat_som", observed, None)
        } else if matches!(signal, Signal::Written(at) if at < LIMIT)
            || matches!(signal, Signal::Seen if seen < LIMIT)
        {
            return Ok(());
        } else if observed >= LIMIT {
            for reading in &mut readings {
                reading.at_cutoff(start + LIMIT);
            }
            let slow_start = readings.iter().any(|reading| {
                reading.prepares && reading.exit.is_none() && reading.prepared.is_none()
            });
            (
                if slow_start {
                    "cham_khoi_dong"
                } else {
                    "khong_tin_hieu"
                },
                LIMIT,
                None,
            )
        } else {
            pause(TICK.min(LIMIT - observed));
            continue;
        };
        let late_signal = match signal {
            Signal::Written(at) if at >= LIMIT => Some((at, seen)),
            _ => None,
        };
        return Err(Box::new(Failure {
            category,
            elapsed: decided,
            readings,
            observed,
            page_error,
            late_signal,
        }));
    }
}

fn unexpected_exit(readings: &[Reading]) -> bool {
    readings
        .iter()
        .any(|reading| reading.exit.is_some_and(|(_, _, expected)| !expected))
}

impl Failure {
    /// Chỉ bổ sung mốc muộn. Ảnh chụp và quyết định tại hạn giữ nguyên.
    pub(super) fn observe_late(
        &mut self,
        elapsed: impl Fn() -> Duration,
        mut pause: impl FnMut(Duration),
        mut written: impl FnMut() -> Option<Duration>,
    ) {
        if self.late_signal.is_some()
            || !matches!(self.category, "cham_khoi_dong" | "khong_tin_hieu")
        {
            return;
        }
        loop {
            let marker = written();
            let seen = elapsed();
            if let Some(at) = marker.filter(|at| *at >= LIMIT) {
                self.late_signal = Some((at, seen));
                return;
            }
            let remaining = (LIMIT + LATE_OBSERVATION).saturating_sub(seen);
            if remaining.is_zero() {
                return;
            }
            pause(TICK.min(remaining));
        }
    }
}

#[cfg(test)]
#[path = "wait_tests.rs"]
mod tests;
