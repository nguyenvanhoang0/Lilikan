//! Hàng ghi SQLite và vòng đời kết nối khi đổi tệp Index.

use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::sync::mpsc::{self, SendError, Sender, SyncSender};
use std::thread::{self, JoinHandle};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, BufRead, BufReader, Seek, SeekFrom},
    path::{Path, PathBuf},
    sync::{Mutex, PoisonError},
};

use rusqlite::{Connection, MAIN_DB, TransactionBehavior};
use uuid::Uuid;

use super::{DbFile, open_database, open_file};
use crate::{
    common::{clock::Clock, error::AppError},
    foundation::n1_vault::file_errors::with_file_retry,
};

type WriteRequest = SyncSender<(Connection, Sender<Connection>)>;

#[cfg(test)]
thread_local! {
    static ENQUEUE_NOTIFICATION: std::cell::Cell<Option<Sender<()>>> = const { std::cell::Cell::new(None) };
}

/// Báo cho bộ thử khi luồng này đã đưa lượt ghi kế vào hàng và sắp chờ kết nối.
#[cfg(test)]
pub(in crate::foundation) fn notify_on_next_enqueue(notification: Sender<()>) {
    ENQUEUE_NOTIFICATION.set(Some(notification));
}

pub(super) struct Writer {
    file: DbFile,
    worker: Option<(Option<Sender<WriteRequest>>, JoinHandle<()>)>,
}

impl Writer {
    pub(super) fn start(file: DbFile, mut connection: Connection) -> Result<Self, AppError> {
        let (requests, queue) = mpsc::channel::<WriteRequest>();
        let worker = thread::Builder::new()
            .name(file.name().into())
            .spawn(move || {
                super::probe77::record_worker_tid(file);
                while let Ok(request) = queue.recv() {
                    let (release, released) = mpsc::channel();
                    connection = match request.send((connection, release)) {
                        Ok(()) => match released.recv() {
                            Ok(connection) => connection,
                            Err(_) => return,
                        },
                        Err(SendError((connection, _))) => connection,
                    };
                }
                let span = super::probe77::begin_worker_drop();
                drop(connection);
                super::probe77::end_worker_drop(file, span);
            })
            .map_err(|error| {
                AppError::new("internal.bug").with_detail(format!("{}: {error}", file.name()))
            })?;
        Ok(Self {
            file,
            worker: Some((Some(requests), worker)),
        })
    }

    pub(super) fn signal_stop(&mut self) {
        if let Some((requests, _)) = self.worker.as_mut() {
            let prefix = match self.file {
                DbFile::Workspace => "ws_begin",
                DbFile::Journal => "jr_begin",
                DbFile::Index => "ix_begin",
                _ => "other_begin",
            };
            super::probe77::trace(prefix);
            drop(requests.take());
        }
    }

    pub(super) fn run<T>(
        &self,
        operation: impl FnOnce(&mut Connection) -> Result<T, AppError>,
    ) -> Result<T, AppError> {
        let unavailable = || {
            AppError::new("internal.bug")
                .with_detail(format!("{}: writer queue closed", self.file.name()))
        };
        let (requests, _) = self.worker.as_ref().ok_or_else(unavailable)?;
        let requests = requests.as_ref().ok_or_else(unavailable)?;
        let (ready, turn) = mpsc::sync_channel(0);
        requests.send(ready).map_err(|_| unavailable())?;
        #[cfg(test)]
        if let Some(notification) = ENQUEUE_NOTIFICATION.take() {
            let _ = notification.send(());
        }
        let (mut connection, release) = turn.recv().map_err(|_| unavailable())?;

        // Chữ ký của Vault::write cho phép closure và kết quả không Send.
        // Chỉ chuyển kết nối qua kênh. Trả nó sau khi rollback và trước khi tiếp tục panic.
        let result = catch_unwind(AssertUnwindSafe(|| operation(&mut connection)));
        let returned = release.send(connection);
        match result {
            Ok(result) => {
                returned.map_err(|_| unavailable())?;
                result
            }
            Err(panic) => resume_unwind(panic),
        }
    }
}

impl Drop for Writer {
    fn drop(&mut self) {
        if let Some((mut requests, worker)) = self.worker.take() {
            let (begin_lbl, join_lbl) = match self.file {
                DbFile::Workspace => ("ws_begin", "ws_join"),
                DbFile::Journal => ("jr_begin", "jr_join"),
                DbFile::Index => ("ix_begin", "ix_join"),
                _ => ("other_begin", "other_join"),
            };
            if requests.is_some() {
                super::probe77::trace(begin_lbl);
                drop(requests.take());
            }
            // Đóng kết nối trước khi bên gọi dọn tệp, đặc biệt trên Windows.
            let _ = worker.join();
            super::probe77::trace(join_lbl);
            #[cfg(test)]
            super::tests::reopen::writer_joined(self.file);
        }
    }
}

pub(super) struct IndexAccess {
    pub(super) available: bool,
    writer: Mutex<Option<Writer>>,
}

const INDEX_STAGE_PREFIX: &str = ".index-rebuild-";

/// Tệp chỉ mục ứng viên đã đóng SQLite trước khi công bố.
pub(in crate::foundation) struct StagedIndex(PathBuf);

impl Drop for StagedIndex {
    fn drop(&mut self) {
        let _ = discard_index_file(&self.0);
    }
}

impl IndexAccess {
    pub(super) fn new(available: bool) -> Self {
        Self {
            available,
            writer: Mutex::new(None),
        }
    }

    pub(super) fn take_writer(&self) -> Option<Writer> {
        self.writer
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
    }

    pub(super) fn write<T>(
        &self,
        directory: &Path,
        clock: &dyn Clock,
        operation: impl FnOnce(&mut Connection) -> Result<T, AppError>,
    ) -> Result<T, AppError> {
        let mut slot = self.writer.lock().unwrap_or_else(PoisonError::into_inner);
        writable_index_writer(&mut slot, directory, clock)?.run(|conn| {
            conn.pragma_update(None, "query_only", false)?;
            operation(conn)
        })
    }

    pub(super) fn publish(
        &mut self,
        directory: &Path,
        clock: &dyn Clock,
        staged: StagedIndex,
        confirm: impl FnOnce(Option<&Connection>) -> Result<(), AppError>,
    ) -> Result<(), AppError> {
        let path = directory.join(DbFile::Index.name());
        let available = self.available;
        let writer = self
            .writer
            .get_mut()
            .unwrap_or_else(PoisonError::into_inner);
        if available {
            writable_index_writer(writer, directory, clock)?.run(|conn| {
                // Đợi lượt ghi SQLite đã bắt đầu trước khi đối chiếu metadata.
                conn.pragma_update(None, "query_only", false)?;
                let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
                confirm(Some(&tx))?;
                tx.rollback()?;
                checkpoint_index(conn)
            })?;
        } else {
            confirm(None)?;
            require_writable_index_file(&path, clock)?;
        }
        // Nhả cả writer đang nhàn trước khi đổi tên trên Windows.
        drop(writer.take());
        for suffix in ["-wal", "-shm"] {
            with_file_retry(clock, || remove_if_exists(&index_sidecar(&path, suffix)))?;
        }
        with_file_retry(clock, || {
            #[cfg(test)]
            {
                crate::common::file_ops::rename("index.publish", &staged.0, &path)
            }
            #[cfg(not(test))]
            {
                fs::rename(&staged.0, &path)
            }
        })?;
        self.available = true;
        Ok(())
    }
}

fn writable_index_writer<'a>(
    slot: &'a mut Option<Writer>,
    directory: &Path,
    clock: &dyn Clock,
) -> Result<&'a Writer, AppError> {
    require_writable_index_file(&directory.join(DbFile::Index.name()), clock)?;
    if slot.is_none() {
        let conn = open_file(directory, DbFile::Index)?;
        // SQLite có thể hạ quyền khi mở. Giữ ô writer trống để lần thử sau mở lại.
        if conn.is_readonly(MAIN_DB)? {
            return Err(AppError::new("io.permission").with_detail("Index connection is read-only"));
        }
        *slot = Some(Writer::start(DbFile::Index, conn)?);
    }
    slot.as_ref().ok_or_else(|| AppError::new("internal.bug"))
}

fn require_writable_index_file(path: &Path, clock: &dyn Clock) -> Result<(), AppError> {
    // Kết nối SQLite đang mở có thể còn quyền cũ. Kiểm bằng handle mới và đóng trước khi thay tệp.
    with_file_retry(clock, || match OpenOptions::new().write(true).open(path) {
        Ok(file) => {
            drop(file);
            Ok(())
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    })
}

pub(super) fn stage_index<T>(
    directory: &Path,
    clock: &dyn Clock,
    build: impl FnOnce(&mut Connection) -> Result<T, AppError>,
) -> Result<(StagedIndex, T), AppError> {
    let (seed, placeholder) = new_index_stage(directory, clock)?;
    drop(placeholder);
    let schema = open_database(&seed.0, DbFile::Index)?;
    checkpoint_index(&schema)?;
    schema.close().map_err(|(_, error)| error)?;

    // Chỉ sao lược đồ trống. Các lô nội dung ghi thẳng vào tệp ứng viên.
    let (staged, mut target) = new_index_stage(directory, clock)?;
    let mut source = BufReader::new(File::open(&seed.0)?);
    loop {
        let bytes = source.fill_buf()?;
        if bytes.is_empty() {
            break;
        }
        let offset = target.stream_position()?;
        with_file_retry(clock, || {
            target.seek(SeekFrom::Start(offset))?;
            #[cfg(test)]
            {
                crate::common::file_ops::write_all("index.stage_write", &mut target, bytes)
            }
            #[cfg(not(test))]
            {
                std::io::Write::write_all(&mut target, bytes)
            }
        })?;
        let count = bytes.len();
        source.consume(count);
    }
    drop(source);
    drop(target);
    drop(seed);

    let mut conn = open_database(&staged.0, DbFile::Index)?;
    let result = build(&mut conn)?;
    let integrity: String = conn.pragma_query_value(None, "quick_check", |row| row.get(0))?;
    if integrity != "ok" {
        return Err(AppError::new("db.integrity").with_detail(integrity));
    }
    checkpoint_index(&conn)?;
    conn.close().map_err(|(_, error)| error)?;
    with_file_retry(clock, || {
        let file = OpenOptions::new().write(true).open(&staged.0)?;
        #[cfg(test)]
        {
            crate::common::file_ops::sync_all("index.stage_sync", &file)
        }
        #[cfg(not(test))]
        {
            file.sync_all()
        }
    })?;
    Ok((staged, result))
}

fn new_index_stage(directory: &Path, clock: &dyn Clock) -> Result<(StagedIndex, File), AppError> {
    let path = directory.join(format!("{INDEX_STAGE_PREFIX}{}", Uuid::new_v4()));
    let file = with_file_retry(clock, || {
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(test)]
        {
            crate::common::file_ops::open("index.stage_open", &options, &path)
        }
        #[cfg(not(test))]
        {
            options.open(&path)
        }
    })?;
    Ok((StagedIndex(path), file))
}

fn checkpoint_index(conn: &Connection) -> Result<(), AppError> {
    let busy: i32 = conn.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| row.get(0))?;
    if busy != 0 {
        return Err(AppError::new("db.busy").with_detail("Index checkpoint could not drain WAL"));
    }
    Ok(())
}

fn index_sidecar(path: &Path, suffix: &str) -> PathBuf {
    let mut sidecar = path.as_os_str().to_os_string();
    sidecar.push(suffix);
    PathBuf::from(sidecar)
}

fn remove_if_exists(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        result => result,
    }
}

fn discard_index_file(path: &Path) -> io::Result<()> {
    remove_if_exists(&index_sidecar(path, "-wal"))?;
    remove_if_exists(&index_sidecar(path, "-shm"))?;
    remove_if_exists(path)
}

pub(super) fn discard_index_staging(directory: &Path) -> Result<(), AppError> {
    for entry in directory.read_dir()? {
        let path = entry?.path();
        let Some(staged_name) = path
            .file_name()
            .and_then(|name| name.to_str())
            .and_then(|name| name.strip_prefix(INDEX_STAGE_PREFIX))
        else {
            continue;
        };
        let staged = staged_name
            .trim_end_matches("-wal")
            .trim_end_matches("-shm");
        if Uuid::parse_str(staged).is_ok() {
            remove_if_exists(&path)?;
        }
    }
    Ok(())
}
