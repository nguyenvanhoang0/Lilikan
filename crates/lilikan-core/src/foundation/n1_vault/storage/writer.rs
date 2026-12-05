//! Hàng cấp lượt dùng kết nối ghi cho một tệp SQLite.

use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::sync::mpsc::{self, SendError, Sender, SyncSender};
use std::thread::{self, JoinHandle};

use rusqlite::Connection;

use super::DbFile;
use crate::common::error::AppError;

type WriteRequest = SyncSender<(Connection, Sender<Connection>)>;

pub(super) struct Writer {
    file: DbFile,
    worker: Option<(Sender<WriteRequest>, JoinHandle<()>)>,
}

impl Writer {
    pub(super) fn start(file: DbFile, mut connection: Connection) -> Result<Self, AppError> {
        let (requests, queue) = mpsc::channel::<WriteRequest>();
        let worker = thread::Builder::new()
            .name(file.name().into())
            .spawn(move || {
                while let Ok(request) = queue.recv() {
                    let (release, released) = mpsc::channel();
                    connection = match request.send((connection, release)) {
                        Ok(()) => match released.recv() {
                            Ok(connection) => connection,
                            Err(_) => break,
                        },
                        Err(SendError((connection, _))) => connection,
                    };
                }
            })
            .map_err(|error| {
                AppError::new("internal.bug").with_detail(format!("{}: {error}", file.name()))
            })?;
        Ok(Self {
            file,
            worker: Some((requests, worker)),
        })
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
        let (ready, turn) = mpsc::sync_channel(0);
        requests.send(ready).map_err(|_| unavailable())?;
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
        if let Some((requests, worker)) = self.worker.take() {
            // Đóng kết nối trước khi bên gọi dọn tệp, đặc biệt trên Windows.
            drop(requests);
            let _ = worker.join();
        }
    }
}
