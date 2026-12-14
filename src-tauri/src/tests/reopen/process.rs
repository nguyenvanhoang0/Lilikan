//! Quan sát tiến trình con từ luồng chạy ca, và dọn chúng trước khi dọn thư mục.

use std::{
    cell::RefCell,
    fs,
    path::{Path, PathBuf},
    process::{Child, Command, ExitStatus, Stdio},
    rc::{Rc, Weak},
    time::{Duration, Instant},
};

use super::{
    job::{JOB_DATA, Job},
    wait::Reading,
};

thread_local! {
    static CASE: RefCell<Weak<RefCell<Case>>> = const { RefCell::new(Weak::new()) };
}

struct Case {
    job: Job,
    children: Vec<Rc<RefCell<TrackedChild>>>,
    reported_failure: bool,
}

pub(super) struct TestDirectory {
    // Job phải dừng WebView2 trước khi TempDir xóa hồ sơ trình hiển thị.
    case: Rc<RefCell<Case>>,
    directory: tempfile::TempDir,
}

impl TestDirectory {
    pub(super) fn new(directory: tempfile::TempDir) -> Self {
        let case = Rc::new(RefCell::new(Case {
            job: Job::new(directory.path()),
            children: Vec::new(),
            reported_failure: false,
        }));
        CASE.with(|active| *active.borrow_mut() = Rc::downgrade(&case));
        Self { case, directory }
    }

    pub(super) fn path(&self) -> &Path {
        self.directory.path()
    }
}

impl Drop for TestDirectory {
    fn drop(&mut self) {
        if std::thread::panicking() {
            let case = self.case.borrow();
            if !case.reported_failure {
                for child in &case.children {
                    eprintln!("reopen cleanup: {}", child.borrow().reading);
                }
            }
        }
    }
}

pub(super) fn mark_failure_reported() {
    CASE.with(|case| {
        if let Some(case) = case.borrow().upgrade() {
            case.borrow_mut().reported_failure = true;
        }
    });
}

pub(super) struct Process(Rc<RefCell<TrackedChild>>);

struct TrackedChild {
    child: Child,
    started: Instant,
    prepared_mark: PathBuf,
    ready_mark: PathBuf,
    allows_successful_exit: bool,
    reading: Reading,
}

impl Process {
    pub(super) fn spawn(command: &mut Command, data: &Path, mode: &str, role: &str) -> Self {
        let case = CASE.with(|active| active.borrow().upgrade()).unwrap();
        let stderr = data.join(format!("{role}-stderr"));
        command
            .env(JOB_DATA, data)
            .stdout(Stdio::null())
            .stderr(fs::File::create(&stderr).unwrap());
        let started = Instant::now();
        let child = command.spawn().unwrap();
        let pid = child.id();
        let (prepared_mark, ready_mark) = match role {
            "receiver" => (
                data.join("receiver-mutex-held"),
                data.join("receiver-registered"),
            ),
            "foreign" => (data.join("foreign-locked"), data.join("foreign-ready")),
            "a" => (
                data.join("prepared"),
                data.join(if mode == "startup-unready" {
                    "a-activation-ready-released"
                } else {
                    "a-ready"
                }),
            ),
            _ => (
                data.join(format!("{role}-prepared")),
                data.join(format!("{role}-ready")),
            ),
        };
        let process = Self(Rc::new(RefCell::new(TrackedChild {
            child,
            started,
            prepared_mark,
            ready_mark,
            allows_successful_exit: matches!(role, "b" | "c" | "d"),
            reading: Reading {
                role: role.to_ascii_uppercase(),
                elapsed: Duration::ZERO,
                prepared: None,
                ready: None,
                ready_signal: None,
                prepares: matches!(role, "a" | "receiver" | "foreign"),
                exit: None,
                stderr: Some(stderr),
            },
        })));
        let mut case = case.borrow_mut();
        case.children.push(Rc::clone(&process.0));
        case.job.enroll(pid);
        process
    }

    pub(super) fn started(&self) -> Instant {
        self.0.borrow().started
    }

    pub(super) fn allow_successful_exit(&self) {
        self.0.borrow_mut().allows_successful_exit = true;
    }

    pub(super) fn try_wait(&self) -> Option<ExitStatus> {
        self.0.borrow_mut().observe()
    }
}

impl TrackedChild {
    fn observe(&mut self) -> Option<ExitStatus> {
        let age = self.started.elapsed();
        if self.reading.prepared.is_none() && self.prepared_mark.is_file() {
            self.reading.prepared = Some(age);
        }
        if self.reading.ready_signal.is_none() && self.ready_mark.is_file() {
            self.reading.ready_signal = Some(age);
        }
        // Trang có thể báo trước prepared. Mốc ready của fixture cần đủ cả hai.
        self.reading.ready = self
            .reading
            .prepared
            .zip(self.reading.ready_signal)
            .map(|(prepared, signal)| prepared.max(signal));
        self.reading.elapsed = age;
        let status = self.child.try_wait().unwrap();
        if let Some(status) = status {
            self.reading.exit.get_or_insert((
                age,
                status.code(),
                self.allows_successful_exit && status.success(),
            ));
        }
        status
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        let mut tracked = self.0.borrow_mut();
        if tracked.observe().is_none() {
            let _ = tracked.child.kill();
            if let Ok(status) = tracked.child.wait() {
                tracked.reading.exit = Some((tracked.started.elapsed(), status.code(), true));
            }
        }
    }
}

pub(super) fn readings() -> Vec<Reading> {
    CASE.with(|case| {
        let Some(case) = case.borrow().upgrade() else {
            return Vec::new();
        };
        let case = case.borrow();
        case.children
            .iter()
            .map(|child| {
                let mut child = child.borrow_mut();
                child.observe();
                child.reading.clone()
            })
            .collect()
    })
}
