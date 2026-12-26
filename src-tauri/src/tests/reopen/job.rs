//! Khóa vòng đời của cây tiến trình thử vào một Windows Job Object.

use std::{
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::Duration,
};

use super::{
    clock,
    process::{TrackedChild, page_error},
    wait::{
        Failure, JobTrial, LIMIT, RUNNER_LATE_OBSERVATION, Reading, Signal, TICK, measure_startup,
        trace_startup, wait_until,
    },
};

pub(in crate::tests) const JOB_DATA: &str = "LILIKAN_REOPEN_JOB_DATA";
static JOB_STARTED_IN_THIS_PROCESS: AtomicBool = AtomicBool::new(false);

pub(in crate::tests) struct Job {
    data: PathBuf,
    owner: TrackedChild,
}

impl Job {
    pub(super) fn new(data: &Path) -> Self {
        let trial = measure_startup().then(|| JobTrial {
            limit: LIMIT,
            cold: !JOB_STARTED_IN_THIS_PROCESS.swap(true, Ordering::Relaxed),
        });
        Self::start(data, Self::command(data), trial)
    }

    fn command(data: &Path) -> Command {
        // Bộ thử Rust cấm unsafe. Tiến trình giữ Job chỉ nhận PID của chính fixture qua stdin.
        let mut command = Command::new("powershell.exe");
        command
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                &clock::with_marker_writer(include_str!("job.ps1")),
            ])
            .env(JOB_DATA, data)
            .env("LILIKAN_REOPEN_JOB_LIMIT", LIMIT.as_millis().to_string())
            .env("LILIKAN_REOPEN_JOB_POLL", TICK.as_millis().to_string());
        command
    }

    pub(in crate::tests) fn warm_up(data: &Path, deadline: Duration) -> Self {
        let mut job = Self::spawn(data, Self::command(data));
        let start = job.owner.started;
        let outcome = job.await_marker(
            start,
            deadline,
            &data.join("job-ready"),
            clock::now,
            thread::sleep,
            Vec::new,
        );
        let mut reading = job.snapshot();
        reading.job.as_mut().unwrap().trial = Some(JobTrial {
            limit: deadline.saturating_sub(start),
            cold: true,
        });
        trace_startup(
            "warmup-job-owner",
            "job-ready",
            deadline.saturating_sub(start),
            outcome.as_ref().err().map(Box::as_ref),
            &reading,
        );
        if let Err(error) = outcome {
            panic!("Windows Tauri warm-up failed waiting for job-ready: {error}");
        }
        job
    }

    pub(super) fn with_command(data: &Path, command: Command) -> Self {
        Self::start(data, command, None)
    }

    fn start(data: &Path, command: Command, trial: Option<JobTrial>) -> Self {
        let mut job = Self::spawn(data, command);
        let result = job.await_ready(clock::now, thread::sleep);
        let measured = trial.map(|trial| {
            let mut reading = job.snapshot();
            reading.job.as_mut().unwrap().trial = Some(trial);
            trace_startup(
                "job-owner",
                "job-ready",
                trial.limit,
                result.as_ref().err().map(Box::as_ref),
                &reading,
            );
            reading
        });
        if let Err(error) = result {
            if !error.timed_out() {
                panic!("job-ready: {error}");
            }
            let after_wait = measured.unwrap_or_else(|| job.snapshot());
            let progress = after_wait.job.unwrap_or_default();
            let ms = |mark: Option<Duration>| mark.map(|at| at.as_millis());
            panic!(
                "job-ready: {error}\nJOB after diagnostic wait: job-started={:?} ms, job-compiled={:?} ms, job-ready={:?} ms",
                ms(progress.started),
                ms(progress.compiled),
                ms(after_wait.prepared)
            );
        }
        job
    }

    fn spawn(data: &Path, mut command: Command) -> Self {
        let owner = TrackedChild::spawn(command.stdin(Stdio::piped()), data, "", "job");
        Self {
            data: data.to_owned(),
            owner,
        }
    }

    fn await_ready(
        &mut self,
        now: impl Fn() -> Duration,
        mut pause: impl FnMut(Duration),
    ) -> Result<(), Box<Failure>> {
        let start = self.owner.started;
        let marker = self.data.join("job-ready");
        self.await_marker(start, start + LIMIT, &marker, &now, &mut pause, Vec::new)
            .map_err(|mut error| {
                error.observe_late(
                    || now().saturating_sub(start),
                    &mut pause,
                    || clock::read(&marker).map(|at| at.saturating_sub(start)),
                    RUNNER_LATE_OBSERVATION,
                );
                error
            })
    }

    pub(super) fn enroll(
        &mut self,
        pid: u32,
        inspect_children: impl FnMut() -> Vec<Reading>,
    ) -> Result<(), Box<Failure>> {
        self.enroll_before(pid, None, inspect_children)
    }

    pub(in crate::tests) fn enroll_before(
        &mut self,
        pid: u32,
        deadline: Option<Duration>,
        inspect_children: impl FnMut() -> Vec<Reading>,
    ) -> Result<(), Box<Failure>> {
        let start = clock::now();
        // Nếu pipe đã đóng, vòng chờ thu mã thoát và stderr của chủ Job.
        let stdin = self.owner.child.stdin.as_mut().unwrap();
        let _ = writeln!(stdin, "{pid}");
        let marker = self.data.join(format!("job-enrolled-{pid}"));
        self.await_marker(
            start,
            deadline.map_or(start + LIMIT, |deadline| deadline.min(start + LIMIT)),
            &marker,
            clock::now,
            thread::sleep,
            inspect_children,
        )
    }

    pub(super) fn snapshot(&mut self) -> Reading {
        self.owner.snapshot()
    }

    fn await_marker(
        &mut self,
        start: Duration,
        deadline: Duration,
        marker: &Path,
        now: impl Fn() -> Duration,
        pause: impl FnMut(Duration),
        mut inspect_children: impl FnMut() -> Vec<Reading>,
    ) -> Result<(), Box<Failure>> {
        wait_until(
            start,
            deadline,
            now,
            pause,
            || {
                let signal = clock::read(marker).map_or(Signal::Unwritten, |at| {
                    Signal::Written(at.saturating_sub(start))
                });
                page_error().map_or(signal, Signal::PageError)
            },
            || {
                let mut readings = inspect_children();
                for reading in &mut readings {
                    reading.prepares = false;
                }
                readings.push(self.snapshot());
                readings
            },
        )
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        // EOF kích hoạt dọn Job. Nếu chủ Job treo, hệ điều hành dọn khi handle đóng.
        drop(self.owner.child.stdin.take());
        let start = clock::now();
        loop {
            if let Ok(Some(status)) = self.owner.child.try_wait() {
                assert!(
                    status.success() || thread::panicking(),
                    "job cleanup failed: {status}"
                );
                return;
            }
            if clock::now().saturating_sub(start) >= LIMIT {
                let _ = self.owner.child.kill();
                let _ = self.owner.child.wait();
                assert!(thread::panicking(), "job cleanup exceeded its deadline");
                return;
            }
            thread::sleep(TICK);
        }
    }
}

pub(in crate::tests) fn await_enrollment() {
    if let Some(data) = std::env::var_os(JOB_DATA) {
        let marker = PathBuf::from(data).join(format!("job-enrolled-{}", std::process::id()));
        let start = clock::now();
        while !marker.is_file() {
            assert!(
                clock::now().saturating_sub(start) < LIMIT,
                "the job owner did not enroll this process"
            );
            thread::sleep(TICK);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::Cell, fs, time::Duration};

    use super::{Job, LIMIT, RUNNER_LATE_OBSERVATION};
    use crate::tests::reopen::fixture::desktop_command;

    // Nghiệm thu P-B37, ca 13: JOB còn sống, mới tới giai đoạn started ở hạn.
    #[test]
    fn job_wait_reports_the_cutoff_stage_and_a_separate_late_marker() {
        for late in [None, Some(Duration::from_millis(16_200))] {
            let directory = tempfile::tempdir().unwrap();
            let data = directory.path();
            let command = desktop_command(data, "job-wait-eof", "job");
            let mut job = Job::spawn(data, command);
            let start = job.owner.started;
            let time = Cell::new(Duration::ZERO);
            let started = Duration::from_millis(1_800);
            let failure = job
                .await_ready(
                    || start + time.get(),
                    |delay| {
                        let before = time.get();
                        let after = before + delay;
                        time.set(after);
                        let write = |name: &str, at: Duration| {
                            fs::write(data.join(name), (start + at).as_nanos().to_string())
                                .unwrap();
                        };
                        if before < started && started <= after {
                            write("job-started", started);
                        }
                        if let Some(ready) = late
                            && before < ready
                            && ready <= after
                        {
                            write("job-ready", ready);
                        }
                    },
                )
                .unwrap_err();
            assert_eq!(failure.category, "cham_khoi_dong");
            assert_eq!(failure.elapsed, LIMIT);
            let log = failure.to_string();
            assert!(log.contains("JOB alive, last stage started"), "{log}");
            assert!(log.contains("job-started=Some(1800) ms"), "{log}");
            assert!(log.contains("job-compiled=None ms"), "{log}");
            if let Some(late) = late {
                assert!(
                    log.contains(&format!("late signal written at {} ms", late.as_millis())),
                    "{log}"
                );
            } else {
                assert_eq!(time.get(), LIMIT + RUNNER_LATE_OBSERVATION);
            }
        }
    }
}
