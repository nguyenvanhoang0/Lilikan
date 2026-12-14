//! Khóa vòng đời của cây tiến trình thử vào một Windows Job Object.

use std::{
    io::Write,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    thread,
    time::Instant,
};

use super::wait::{LIMIT, TICK};

pub(super) const JOB_DATA: &str = "LILIKAN_REOPEN_JOB_DATA";

pub(super) struct Job {
    data: PathBuf,
    owner: Child,
}

impl Job {
    pub(super) fn new(data: &Path) -> Self {
        // Bộ thử Rust cấm unsafe. Tiến trình giữ Job chỉ nhận PID của chính fixture qua stdin.
        let owner = Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                include_str!("job.ps1"),
            ])
            .env(JOB_DATA, data)
            .env("LILIKAN_REOPEN_JOB_LIMIT", LIMIT.as_millis().to_string())
            .env("LILIKAN_REOPEN_JOB_POLL", TICK.as_millis().to_string())
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        let mut job = Self {
            data: data.to_owned(),
            owner,
        };
        job.await_marker("job-ready");
        job
    }

    pub(super) fn enroll(&mut self, pid: u32) {
        writeln!(self.owner.stdin.as_mut().unwrap(), "{pid}").unwrap();
        self.await_marker(&format!("job-enrolled-{pid}"));
    }

    fn await_marker(&mut self, name: &str) {
        let marker = self.data.join(name);
        let start = Instant::now();
        while !marker.is_file() {
            if let Some(status) = self.owner.try_wait().unwrap() {
                panic!("job owner exited {status} before {name}");
            }
            assert!(start.elapsed() < LIMIT, "job owner did not write {name}");
            thread::sleep(TICK);
        }
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        // EOF kích hoạt dọn Job. Nếu chủ Job treo, hệ điều hành dọn khi handle đóng.
        drop(self.owner.stdin.take());
        let start = Instant::now();
        loop {
            if let Ok(Some(status)) = self.owner.try_wait() {
                assert!(
                    status.success() || thread::panicking(),
                    "job cleanup failed: {status}"
                );
                return;
            }
            if start.elapsed() >= LIMIT {
                let _ = self.owner.kill();
                let _ = self.owner.wait();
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
        let start = Instant::now();
        while !marker.is_file() {
            assert!(
                start.elapsed() < LIMIT,
                "the job owner did not enroll this process"
            );
            thread::sleep(TICK);
        }
    }
}
