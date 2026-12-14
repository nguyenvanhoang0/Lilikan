//! Khóa vòng đời của cây tiến trình thử vào một Windows Job Object.

use std::{
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::Duration,
};

use super::{
    clock,
    process::{TrackedChild, page_error},
    wait::{Failure, LIMIT, Reading, Signal, TICK, wait},
};

pub(super) const JOB_DATA: &str = "LILIKAN_REOPEN_JOB_DATA";

pub(super) struct Job {
    data: PathBuf,
    owner: TrackedChild,
}

impl Job {
    pub(super) fn new(data: &Path) -> Self {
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
        Self::with_command(data, command)
    }

    pub(super) fn with_command(data: &Path, mut command: Command) -> Self {
        let owner = TrackedChild::spawn(command.stdin(Stdio::piped()), data, "", "job");
        let mut job = Self {
            data: data.to_owned(),
            owner,
        };
        if let Err(error) = job.await_marker(job.owner.started, "job-ready", Vec::new) {
            panic!("job-ready: {error}");
        }
        job
    }

    pub(super) fn enroll(
        &mut self,
        pid: u32,
        inspect_children: impl FnMut() -> Vec<Reading>,
    ) -> Result<(), Box<Failure>> {
        let start = clock::now();
        // Nếu pipe đã đóng, vòng chờ thu mã thoát và stderr của chủ Job.
        let stdin = self.owner.child.stdin.as_mut().unwrap();
        let _ = writeln!(stdin, "{pid}");
        self.await_marker(start, &format!("job-enrolled-{pid}"), inspect_children)
    }

    pub(super) fn snapshot(&mut self) -> Reading {
        self.owner.snapshot()
    }

    fn await_marker(
        &mut self,
        start: Duration,
        name: &str,
        mut inspect_children: impl FnMut() -> Vec<Reading>,
    ) -> Result<(), Box<Failure>> {
        let marker = self.data.join(name);
        wait(
            start,
            clock::now,
            thread::sleep,
            || {
                let signal = clock::read(&marker).map_or(Signal::Pending, |at| {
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

pub(super) fn await_enrollment() {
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
