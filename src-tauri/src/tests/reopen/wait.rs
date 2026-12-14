//! Đồng hồ của fixture và bằng chứng tại điểm chờ tín hiệu.

use std::{fmt, fs, path::PathBuf, time::Duration};

pub(super) const TICK: Duration = Duration::from_millis(10);
pub(super) const LIMIT: Duration = Duration::from_secs(15);
const STDERR_LINES: usize = 20;

#[derive(Clone, Debug)]
pub(super) struct Reading {
    pub(super) role: String,
    pub(super) elapsed: Duration,
    pub(super) prepared: Option<Duration>,
    pub(super) ready: Option<Duration>,
    pub(super) ready_signal: Option<Duration>,
    pub(super) prepares: bool,
    pub(super) exit: Option<(Duration, Option<i32>, bool)>,
    pub(super) stderr: Option<PathBuf>,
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
}

impl fmt::Display for Failure {
    fn fmt(&self, log: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            log,
            "{} after {} ms",
            self.category,
            self.elapsed.as_millis()
        )?;
        for reading in &self.readings {
            write!(log, "\n{reading}")?;
        }
        Ok(())
    }
}

pub(super) fn wait(
    elapsed: impl Fn() -> Duration,
    mut pause: impl FnMut(Duration),
    mut ready: impl FnMut() -> bool,
    mut inspect: impl FnMut() -> Vec<Reading>,
) -> Result<(), Failure> {
    loop {
        let readings = inspect();
        let waited = elapsed();
        let early_exit = readings
            .iter()
            .any(|reading| reading.exit.is_some_and(|(_, _, expected)| !expected));
        let category = if early_exit {
            "thoat_som"
        } else if waited >= LIMIT {
            let overrun = waited - LIMIT;
            let slow_start = readings.iter().any(|reading| {
                let cutoff = reading.elapsed.saturating_sub(overrun);
                reading.prepares
                    && reading.exit.is_none()
                    && reading.prepared.is_none_or(|prepared| prepared >= cutoff)
            });
            if slow_start {
                "cham_khoi_dong"
            } else {
                "khong_tin_hieu"
            }
        } else {
            let signalled = ready();
            let observed_at = elapsed();
            if observed_at < LIMIT {
                if signalled {
                    return Ok(());
                }
                pause(TICK.min(LIMIT - observed_at));
            }
            continue;
        };
        return Err(Failure {
            category,
            elapsed: waited,
            readings,
        });
    }
}

#[cfg(test)]
#[path = "wait_tests.rs"]
mod tests;
