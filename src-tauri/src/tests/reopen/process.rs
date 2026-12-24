//! Quan sát tiến trình con từ luồng chạy ca, và dọn chúng trước khi dọn thư mục.

use std::{
    cell::{Cell, RefCell},
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::{Child, Command, ExitStatus, Stdio},
    rc::{Rc, Weak},
    time::Duration,
};

use super::{
    clock,
    job::{JOB_DATA, Job},
    wait::{JobProgress, Reading},
};

thread_local! {
    static CASE: RefCell<Weak<Case>> = const { RefCell::new(Weak::new()) };
}

struct Case {
    job: RefCell<Job>,
    children: RefCell<Vec<Rc<RefCell<TrackedChild>>>>,
    reported_failure: Cell<bool>,
    page_error: PathBuf,
}

pub(super) struct TestDirectory {
    // Job phải dừng WebView2 trước khi TempDir xóa hồ sơ trình hiển thị.
    case: Rc<Case>,
    directory: tempfile::TempDir,
}

impl TestDirectory {
    pub(super) fn new(directory: tempfile::TempDir) -> Self {
        let case = Rc::new(Case {
            job: RefCell::new(Job::new(directory.path())),
            children: RefCell::new(Vec::new()),
            reported_failure: Cell::new(false),
            page_error: directory.path().join("a-error"),
        });
        CASE.with(|active| *active.borrow_mut() = Rc::downgrade(&case));
        Self { case, directory }
    }

    pub(super) fn path(&self) -> &Path {
        self.directory.path()
    }
}

impl Drop for TestDirectory {
    fn drop(&mut self) {
        if std::thread::panicking() && !self.case.reported_failure.get() {
            for child in &*self.case.children.borrow() {
                eprintln!("reopen cleanup: {}", child.borrow().reading);
            }
        }
    }
}

pub(super) fn mark_failure_reported() {
    CASE.with(|case| {
        if let Some(case) = case.borrow().upgrade() {
            case.reported_failure.set(true);
        }
    });
}

pub(super) struct Process(Rc<RefCell<TrackedChild>>);

pub(super) struct TrackedChild {
    pub(super) child: Child,
    pub(super) started: Duration,
    prepared_mark: PathBuf,
    ready_mark: PathBuf,
    job_marks: Option<(PathBuf, PathBuf)>,
    allows_successful_exit: bool,
    pub(super) reading: Reading,
}

impl Process {
    pub(super) fn spawn(command: &mut Command, data: &Path, mode: &str, role: &str) -> Self {
        let case = CASE.with(|active| active.borrow().upgrade()).unwrap();
        command.env(JOB_DATA, data);
        let tracked = TrackedChild::spawn(command, data, mode, role);
        let pid = tracked.child.id();
        let process = Self(Rc::new(RefCell::new(tracked)));
        case.children.borrow_mut().push(Rc::clone(&process.0));
        if let Err(error) = case.job.borrow_mut().enroll(pid, || case.child_readings()) {
            case.reported_failure.set(true);
            panic!("job-enrolled-{pid}: {error}");
        }
        process
    }

    pub(super) fn started(&self) -> Duration {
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
    pub(super) fn spawn(command: &mut Command, data: &Path, mode: &str, role: &str) -> Self {
        let stderr = data.join(format!("{role}-stderr"));
        command
            .stdout(Stdio::null())
            .stderr(fs::File::create(&stderr).unwrap());
        let started = clock::now();
        let child = command.spawn().unwrap();
        let (prepared_mark, ready_mark) = match role {
            "job" => (data.join("job-ready"), data.join("job-ready")),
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
        let job_marks =
            (role == "job").then(|| (data.join("job-started"), data.join("job-compiled")));
        let job = job_marks.as_ref().map(|_| JobProgress::default());
        Self {
            child,
            started,
            prepared_mark,
            ready_mark,
            job_marks,
            allows_successful_exit: matches!(role, "b" | "c" | "d"),
            reading: Reading {
                role: role.to_ascii_uppercase(),
                elapsed: Duration::ZERO,
                started_at: started,
                prepared: None,
                prepared_seen: None,
                ready: None,
                ready_signal: None,
                ready_signal_seen: None,
                prepares: matches!(role, "a" | "receiver" | "foreign" | "job"),
                job,
                exit: None,
                stderr: Some(stderr),
            },
        }
    }

    pub(super) fn snapshot(&mut self) -> Reading {
        self.observe();
        self.reading.clone()
    }

    fn observe(&mut self) -> Option<ExitStatus> {
        let prepared = clock::read(&self.prepared_mark);
        let ready_signal = clock::read(&self.ready_mark);
        let age = clock::now().saturating_sub(self.started);
        if self.reading.prepared.is_none()
            && let Some(at) = prepared
        {
            self.reading.prepared = Some(at.saturating_sub(self.started));
            self.reading.prepared_seen = Some(age);
        }
        if self.reading.ready_signal.is_none()
            && let Some(at) = ready_signal
        {
            self.reading.ready_signal = Some(at.saturating_sub(self.started));
            self.reading.ready_signal_seen = Some(age);
        }
        // Trang có thể báo trước prepared. Mốc ready của fixture cần đủ cả hai.
        self.reading.ready = self
            .reading
            .prepared
            .zip(self.reading.ready_signal)
            .map(|(prepared, signal)| prepared.max(signal));
        if let Some((started_mark, compiled_mark)) = &self.job_marks
            && let Some(job) = &mut self.reading.job
        {
            let relative =
                |path: &Path| clock::read(path).map(|at| at.saturating_sub(self.started));
            job.started = job.started.or_else(|| relative(started_mark));
            job.compiled = job.compiled.or_else(|| relative(compiled_mark));
        }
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
                tracked.reading.exit = Some((
                    clock::now().saturating_sub(tracked.started),
                    status.code(),
                    true,
                ));
            }
        }
    }
}

impl Case {
    fn child_readings(&self) -> Vec<Reading> {
        self.children
            .borrow()
            .iter()
            .map(|child| child.borrow_mut().snapshot())
            .collect()
    }
}

/// Công bố lỗi trang một lần bằng tệp tạm cùng thư mục để cha không đọc được tệp rỗng hay dở dang.
pub(super) fn publish_page_error_with(
    path: &Path,
    write: impl FnOnce(&mut fs::File) -> io::Result<()>,
) -> io::Result<()> {
    let parent = path.parent().ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidInput, "page error path has no parent")
    })?;
    let mut temp = tempfile::Builder::new()
        .prefix(".page-err-")
        .suffix(".tmp")
        .tempfile_in(parent)?;
    write(temp.as_file_mut())?;
    temp.as_file_mut().flush()?;
    match temp.persist_noclobber(path) {
        Ok(_file) => Ok(()),
        // Lỗi đầu đã được công bố; lượt đến sau bỏ qua là bình thường.
        Err(error) if error.error.kind() == io::ErrorKind::AlreadyExists => Ok(()),
        Err(error) => Err(error.error),
    }
}

/// Giải mã payload chuỗi JSON như `checkpoint`, giữ nguyên khi không phải chuỗi JSON hợp lệ.
pub(super) fn publish_page_error(path: &Path, payload: &str) -> io::Result<()> {
    let message = serde_json::from_str::<String>(payload).unwrap_or_else(|_| payload.to_owned());
    publish_page_error_with(path, |file| file.write_all(message.as_bytes()))
}

pub(super) fn page_error() -> Option<String> {
    CASE.with(|case| fs::read_to_string(&case.borrow().upgrade()?.page_error).ok())
}

pub(super) fn readings() -> Vec<Reading> {
    CASE.with(|case| {
        let Some(case) = case.borrow().upgrade() else {
            return Vec::new();
        };
        let mut readings = case.child_readings();
        readings.push(case.job.borrow_mut().snapshot());
        readings
    })
}
