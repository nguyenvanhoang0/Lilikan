//! Đồng hồ của fixture và bằng chứng tại điểm chờ tín hiệu.

use std::{fmt, fs, path::PathBuf, time::Duration};

pub(in crate::tests) const TICK: Duration = Duration::from_millis(10);
pub(in crate::tests) const LIMIT: Duration = Duration::from_secs(15);
pub(in crate::tests) const WINDOWS_WEBVIEW_STARTUP_LIMIT: Duration = Duration::from_secs(25);
const STDERR_LINES: usize = 20;
// Cửa sổ lấy bằng chứng sau hạn, tách khỏi quyết định của lượt chờ.
pub(in crate::tests) const LATE_OBSERVATION: Duration = Duration::from_millis(200);
#[cfg(windows)]
pub(in crate::tests) const RUNNER_LATE_OBSERVATION: Duration = Duration::from_secs(5);

#[derive(Clone, Copy, Debug, Default)]
pub(in crate::tests) struct JobProgress {
    pub(in crate::tests) started: Option<Duration>,
    pub(in crate::tests) compiled: Option<Duration>,
    #[cfg(windows)]
    pub(in crate::tests) trial: Option<JobTrial>,
}

#[cfg(windows)]
#[derive(Clone, Copy, Debug)]
pub(in crate::tests) struct JobTrial {
    pub(in crate::tests) limit: Duration,
    pub(in crate::tests) cold: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub(in crate::tests) struct Startup {
    pub(in crate::tests) job_enrolled: Option<Duration>,
    pub(in crate::tests) fixture_entered: Option<Duration>,
    pub(in crate::tests) webview_requested: Option<Duration>,
    pub(in crate::tests) webview_built: Option<Duration>,
    pub(in crate::tests) webview_failed: Option<Duration>,
    pub(in crate::tests) webview_loaded: Option<Duration>,
    pub(in crate::tests) page_load_finished: Option<Duration>,
    pub(in crate::tests) adapter_ready: Option<Duration>,
    pub(in crate::tests) ipc_ready: Option<Duration>,
    pub(in crate::tests) vault_open_started: Option<Duration>,
    pub(in crate::tests) vault_open_replied: Option<Duration>,
    pub(in crate::tests) prepare_entered: Option<Duration>,
    pub(in crate::tests) page_status_read: Option<Duration>,
}

impl Startup {
    fn at_cutoff(&mut self, elapsed: Duration) {
        for mark in [
            &mut self.job_enrolled,
            &mut self.fixture_entered,
            &mut self.webview_requested,
            &mut self.webview_built,
            &mut self.webview_failed,
            &mut self.webview_loaded,
            &mut self.page_load_finished,
            &mut self.adapter_ready,
            &mut self.ipc_ready,
            &mut self.vault_open_started,
            &mut self.vault_open_replied,
            &mut self.prepare_entered,
            &mut self.page_status_read,
        ] {
            *mark = mark.filter(|at| *at < elapsed);
        }
    }

    fn stage(&self) -> Option<&'static str> {
        [
            (self.webview_loaded, "webview_loaded"),
            (self.webview_failed, "webview_failed"),
            (self.webview_built, "webview_built"),
            (self.webview_requested, "webview_requested"),
            (self.fixture_entered, "fixture_entered"),
            (self.job_enrolled, "enrolled"),
        ]
        .into_iter()
        .find_map(|(at, stage)| at.map(|_| stage))
    }
}

#[derive(Clone, Debug)]
pub(in crate::tests) struct Reading {
    pub(in crate::tests) role: String,
    pub(in crate::tests) elapsed: Duration,
    pub(in crate::tests) started_at: Duration,
    pub(in crate::tests) prepared: Option<Duration>,
    pub(in crate::tests) prepared_seen: Option<Duration>,
    pub(in crate::tests) ready: Option<Duration>,
    pub(in crate::tests) ready_signal: Option<Duration>,
    pub(in crate::tests) ready_signal_seen: Option<Duration>,
    pub(in crate::tests) prepares: bool,
    pub(in crate::tests) job: Option<JobProgress>,
    pub(in crate::tests) startup: Startup,
    pub(in crate::tests) exit: Option<(Duration, Option<i32>, bool)>,
    pub(in crate::tests) stderr: Option<PathBuf>,
}

impl Reading {
    fn at_cutoff(&mut self, cutoff: Duration) {
        self.elapsed = cutoff.saturating_sub(self.started_at);
        self.prepared = self.prepared.filter(|at| *at < self.elapsed);
        self.ready_signal = self.ready_signal.filter(|at| *at < self.elapsed);
        self.ready = self.ready.filter(|at| *at < self.elapsed);
        self.prepared_seen = self.prepared.and(self.prepared_seen);
        self.ready_signal_seen = self.ready_signal.and(self.ready_signal_seen);
        self.startup.at_cutoff(self.elapsed);
        if let Some(job) = &mut self.job {
            job.started = job.started.filter(|at| *at < self.elapsed);
            job.compiled = job.compiled.filter(|at| *at < self.elapsed);
        }
        self.exit = self.exit.filter(|(at, _, _)| *at <= self.elapsed);
    }
}

impl fmt::Display for Reading {
    fn fmt(&self, log: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mark = |point: Option<Duration>| point.map(|point| point.as_millis());
        let stage = if self.ready.is_some() {
            "ready"
        } else if self.job.is_some_and(|job| job.compiled.is_some()) {
            "compiled"
        } else if self.job.is_some_and(|job| job.started.is_some()) {
            "started"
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
        if let Some(job) = self.job {
            write!(
                log,
                ", job-started={:?} ms, job-compiled={:?} ms",
                mark(job.started),
                mark(job.compiled)
            )?;
        }
        // P-B37 dùng last stage cho trạng thái fixture. Các mốc bên trong
        // startup vẫn hữu ích khi fixture chưa prepared hoặc đã thoát.
        if let Some(startup_stage) = self.startup.stage() {
            write!(log, ", startup stage {startup_stage}")?;
        }
        write!(
            log,
            ", job_enrolled={:?} ms, fixture_entered={:?} ms, webview_requested={:?} ms, webview_built={:?} ms, webview_failed={:?} ms, webview_loaded={:?} ms, page_status_read={:?} ms",
            mark(self.startup.job_enrolled),
            mark(self.startup.fixture_entered),
            mark(self.startup.webview_requested),
            mark(self.startup.webview_built),
            mark(self.startup.webview_failed),
            mark(self.startup.webview_loaded),
            mark(self.startup.page_status_read),
        )?;
        if self.startup.webview_built.is_some() || self.role == "FOREIGN" {
            write!(
                log,
                ", page_load_finished={:?} ms, adapter_ready={:?} ms, ipc_ready={:?} ms, vault_open_started={:?} ms, vault_open_replied={:?} ms, prepare_entered={:?} ms",
                mark(self.startup.page_load_finished),
                mark(self.startup.adapter_ready),
                mark(self.startup.ipc_ready),
                mark(self.startup.vault_open_started),
                mark(self.startup.vault_open_replied),
                mark(self.startup.prepare_entered),
            )?;
        }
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
pub(in crate::tests) struct Failure {
    pub(in crate::tests) category: &'static str,
    pub(in crate::tests) elapsed: Duration,
    pub(in crate::tests) readings: Vec<Reading>,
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

pub(in crate::tests) enum Signal {
    Pending,
    Seen,
    Unwritten,
    Written(Duration),
    PageError(String),
}

impl From<bool> for Signal {
    fn from(seen: bool) -> Self {
        if seen { Self::Seen } else { Self::Pending }
    }
}

pub(in crate::tests) fn wait<S: Into<Signal>>(
    start: Duration,
    now: impl Fn() -> Duration,
    pause: impl FnMut(Duration),
    probe: impl FnMut() -> S,
    inspect: impl FnMut() -> Vec<Reading>,
) -> Result<(), Box<Failure>> {
    wait_with_limit(start, LIMIT, now, pause, probe, inspect)
}

pub(in crate::tests) fn wait_with_limit<S: Into<Signal>>(
    start: Duration,
    limit: Duration,
    now: impl Fn() -> Duration,
    mut pause: impl FnMut(Duration),
    mut probe: impl FnMut() -> S,
    mut inspect: impl FnMut() -> Vec<Reading>,
) -> Result<(), Box<Failure>> {
    let elapsed = || now().saturating_sub(start);
    let mut sample = || {
        let began = elapsed();
        let signal = probe().into();
        let seen = elapsed();
        let readings = inspect();
        (began, signal, seen, readings, elapsed())
    };
    loop {
        let (began, mut signal, mut seen, mut readings, mut observed) = sample();
        let mut early_exit = unexpected_exit(&readings);
        // Luồng có thể bị tạm dừng trong khi đọc hoặc chụp trạng thái tiến trình.
        // Marker vắng hoặc muộn cần một lần đọc bắt đầu từ hạn trở đi.
        let needs_cutoff_read = match &signal {
            Signal::Unwritten => began < limit,
            Signal::Written(at) => began < limit && *at >= limit,
            Signal::Pending => seen < limit,
            Signal::Seen | Signal::PageError(_) => false,
        };
        if !early_exit && needs_cutoff_read && observed >= limit {
            (_, signal, seen, readings, observed) = sample();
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
        } else if matches!(signal, Signal::Written(at) if at < limit)
            || matches!(signal, Signal::Seen if seen < limit)
        {
            return Ok(());
        } else if observed >= limit {
            for reading in &mut readings {
                reading.at_cutoff(start + limit);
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
                limit,
                None,
            )
        } else {
            pause(TICK.min(limit - observed));
            continue;
        };
        let late_signal = match signal {
            Signal::Written(at) if at >= limit => Some((at, seen)),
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

pub(in crate::tests) fn wait_until<S: Into<Signal>>(
    start: Duration,
    deadline: Duration,
    now: impl Fn() -> Duration,
    pause: impl FnMut(Duration),
    probe: impl FnMut() -> S,
    inspect: impl FnMut() -> Vec<Reading>,
) -> Result<(), Box<Failure>> {
    wait_with_limit(
        start,
        deadline.saturating_sub(start),
        now,
        pause,
        probe,
        inspect,
    )
}

fn unexpected_exit(readings: &[Reading]) -> bool {
    readings
        .iter()
        .any(|reading| reading.exit.is_some_and(|(_, _, expected)| !expected))
}

impl Failure {
    #[cfg(windows)]
    pub(in crate::tests) fn timed_out(&self) -> bool {
        matches!(self.category, "cham_khoi_dong" | "khong_tin_hieu")
    }

    /// Chỉ bổ sung mốc muộn. Ảnh chụp và quyết định tại hạn giữ nguyên.
    pub(in crate::tests) fn observe_late(
        &mut self,
        elapsed: impl Fn() -> Duration,
        mut pause: impl FnMut(Duration),
        mut written: impl FnMut() -> Option<Duration>,
        window: Duration,
    ) {
        if self.late_signal.is_some()
            || !matches!(self.category, "cham_khoi_dong" | "khong_tin_hieu")
        {
            return;
        }
        let cutoff = self.elapsed;
        let end = cutoff + window;
        loop {
            let marker = written();
            let seen = elapsed();
            if let Some(at) = marker.filter(|at| (cutoff..=end).contains(at)) {
                self.late_signal = Some((at, seen));
                return;
            }
            let remaining = end.saturating_sub(seen);
            if remaining.is_zero() {
                return;
            }
            pause(TICK.min(remaining));
        }
    }
}

#[cfg(windows)]
pub(in crate::tests) fn trace_startup(
    mode: &str,
    target: &str,
    limit: Duration,
    failure: Option<&Failure>,
    reading: &Reading,
) {
    use std::io::{self, Write};

    let us = |mark: Option<Duration>| mark.map(|at| at.as_micros());
    let startup = &reading.startup;
    let late = failure.and_then(|failure| failure.late_signal);
    let at_cutoff = failure
        .filter(|failure| failure.timed_out())
        .and_then(|failure| failure.readings.iter().find(|at| at.role == reading.role))
        .map(|at| {
            serde_json::json!({
                "adapter_ready_us": us(at.startup.adapter_ready),
                "page_load_finished_us": us(at.startup.page_load_finished),
                "ipc_ready_us": us(at.startup.ipc_ready),
            "vault_open_started_us": us(at.startup.vault_open_started),
            "vault_open_replied_us": us(at.startup.vault_open_replied),
                "ready_signal_us": us(at.ready_signal),
            "prepare_entered_us": us(at.startup.prepare_entered),
                "prepared_us": us(at.prepared),
            })
        });
    let job_started = reading.job.and_then(|job| job.started);
    let trial = reading.job.and_then(|job| job.trial);
    let webview_error = startup.webview_failed.and_then(|_| {
        let stderr = fs::read_to_string(reading.stderr.as_ref()?).ok()?;
        stderr.lines().find_map(|line| {
            line.strip_prefix("close-busy WebView creation failed: ")
                .map(str::to_owned)
        })
    });
    let trace = serde_json::json!({
        "test": std::thread::current().name(),
        "mode": mode,
        "target": target,
        "wait_limit_us": limit.as_micros(),
        "role": reading.role,
        "classification": failure.map_or("on_time", |failure| failure.category),
        "at_cutoff": at_cutoff,
        "job_enrolled_us": us(startup.job_enrolled),
        "job_started_us": us(job_started),
        "job_compiled_us": us(reading.job.and_then(|job| job.compiled)),
        "job_ready_limit_us": us(trial.map(|trial| trial.limit)),
        "job_run": trial.map(|trial| if trial.cold { "cold" } else { "warm" }),
        "job_started_after_baseline": job_started.map(|started| started >= LIMIT),
        "fixture_entered_us": us(startup.fixture_entered),
        "webview_requested_us": us(startup.webview_requested),
        "webview_built_us": us(startup.webview_built),
        "webview_failed_us": us(startup.webview_failed),
        "webview_error": webview_error,
        "webview_loaded_us": us(startup.webview_loaded),
        "page_load_finished_us": us(startup.page_load_finished),
        "adapter_ready_us": us(startup.adapter_ready),
        "ipc_ready_us": us(startup.ipc_ready),
        "vault_open_started_us": us(startup.vault_open_started),
        "vault_open_replied_us": us(startup.vault_open_replied),
        "prepare_entered_us": us(startup.prepare_entered),
        "page_status_read_us": us(startup.page_status_read),
        "prepared_us": us(reading.prepared),
        "prepared_seen_us": us(reading.prepared_seen),
        "ready_signal_us": us(reading.ready_signal),
        "ready_signal_seen_us": us(reading.ready_signal_seen),
        "elapsed_us": reading.elapsed.as_micros(),
        "late_written_us": us(late.map(|(written, _)| written)),
        "late_seen_us": us(late.map(|(_, seen)| seen)),
    });
    writeln!(io::stderr().lock(), "B52_STARTUP {trace}").unwrap();
}

#[cfg(windows)]
pub(in crate::tests) fn measure_startup() -> bool {
    std::env::var_os("LILIKAN_MEASURE_TAURI").is_some()
}

#[cfg(test)]
#[path = "wait_tests.rs"]
mod tests;
