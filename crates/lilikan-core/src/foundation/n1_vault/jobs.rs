//! N1 giữ việc và lần thử. Tiến độ chỉ đi cùng lô đã commit (17 §6.4).

use std::num::NonZeroU32;
use std::sync::atomic::{AtomicBool, Ordering};

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde_json::Value;
use uuid::Uuid;

use super::storage::{DbFile, Vault};
use crate::common::{UtcMs, error::AppError};

/// Yêu cầu đã được ca dùng xác định. Bên gọi giữ cùng ID khi gửi lại cùng yêu cầu.
pub struct JobRequest<'a> {
    pub job_id: Uuid,
    pub job_kind: &'a str,
    pub scope_id: Option<Uuid>,
    pub format_code: Option<&'a str>,
}

/// Các pha có trong DDL của `op_jobs`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JobPhase {
    Queued,
    Running,
    Done,
    Failed,
    Cancelled,
}

impl JobPhase {
    fn from_code(code: &str) -> Result<Self, AppError> {
        match code {
            "queued" => Ok(Self::Queued),
            "running" => Ok(Self::Running),
            "done" => Ok(Self::Done),
            "failed" => Ok(Self::Failed),
            "cancelled" => Ok(Self::Cancelled),
            _ => {
                Err(AppError::new("db.integrity").with_detail(format!("Unknown job phase: {code}")))
            }
        }
    }

    fn code(self) -> &'static str {
        match self {
            Self::Queued => "queued",
            Self::Running => "running",
            Self::Done => "done",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
        }
    }
}

/// Tiến độ đã lưu. Số mục là vị trí bắt đầu lô tiếp theo.
#[derive(Debug, PartialEq, Eq)]
pub struct JobStatus {
    pub phase: JobPhase,
    pub item_count: i64,
    pub receipt: Option<Value>,
}

/// Kết quả lô do ca dùng cung cấp trong cùng giao dịch với thay đổi của lô.
pub enum JobBatch {
    More(NonZeroU32),
    Done {
        item_count: u32,
        receipt: Option<Value>,
    },
}

/// Ghi biên nhận của công việc ngoài giao dịch trong cùng lần chốt kết cục.
pub(in crate::foundation) enum JobCompletion<'a> {
    ProgressOnly,
    Write(Box<CompletionWriter<'a>>),
}

type CompletionWriter<'a> = dyn FnOnce(&Transaction<'_>) -> Result<(), AppError> + 'a;

impl From<()> for JobCompletion<'_> {
    fn from((): ()) -> Self {
        Self::ProgressOnly
    }
}

impl Vault {
    /// Đưa yêu cầu vào hàng đợi. Cùng ID và metadata trả tiến độ cũ.
    /// Cùng ID với metadata khác trả `conflict.state`; lỗi SQLite trả `db.*`.
    pub fn enqueue_job(&self, request: JobRequest<'_>) -> Result<JobStatus, AppError> {
        self.write(DbFile::Workspace, |tx| {
            let JobRequest {
                job_id,
                job_kind,
                scope_id,
                format_code,
            } = request;
            let scope = scope_id.as_ref().map(Uuid::as_bytes);
            tx.execute(
                "INSERT INTO op_jobs
                    (job_id, job_kind, scope_id, format_code, item_count, requested_utc_ms)
                 VALUES (?1, ?2, ?3, ?4, 0, ?5)
                 ON CONFLICT (job_id) DO NOTHING",
                params![
                    job_id.as_bytes(),
                    job_kind,
                    scope,
                    format_code,
                    self.utc_now_ms()?
                ],
            )?;
            let same_request: bool = tx.query_row(
                "SELECT job_kind = ?2 AND scope_id IS ?3 AND format_code IS ?4
                 FROM op_jobs WHERE job_id = ?1",
                params![job_id.as_bytes(), job_kind, scope, format_code],
                |row| row.get(0),
            )?;
            if !same_request {
                return Err(AppError::new("conflict.state")
                    .with_detail("Job ID belongs to another request"));
            }
            read_status(tx, job_id)
        })
    }

    /// Đọc tiến độ đã commit. ID chưa đăng ký trả `notfound.object`.
    pub fn job_status(&self, job_id: Uuid) -> Result<JobStatus, AppError> {
        self.read(DbFile::Workspace, |conn| read_status(conn, job_id))
    }

    /// Chạy từ lô đầu chưa commit. Bên gọi ghi thay đổi của lô trong giao dịch được cấp.
    /// Việc đã xong trả lại biên nhận. ID chưa đăng ký trả `notfound.object`,
    /// lượt chạy chồng trả `conflict.state`. Lỗi ca dùng làm rollback lô hiện tại,
    /// tham chiếu treo trong lô cũng vậy và trả `io.unreadable`.
    /// Cờ hủy của lượt chạy được đọc trước mỗi lô; dừng với `op.cancelled`.
    pub fn run_job(
        &self,
        job_id: Uuid,
        cancel: &AtomicBool,
        mut run_batch: impl FnMut(&Transaction<'_>, i64) -> Result<JobBatch, AppError>,
    ) -> Result<JobStatus, AppError> {
        let _claim = self.claim_job(job_id)?;
        let (mut status, attempt_id) = self.begin_job_attempt(job_id, false)?;
        let Some(attempt_id) = attempt_id else {
            return Ok(status);
        };

        loop {
            let result = self.write_batch(|tx| {
                if cancel.load(Ordering::Relaxed) {
                    return Err(AppError::new("op.cancelled"));
                }
                let (phase, item_count, receipt) = match run_batch(tx, status.item_count)? {
                    JobBatch::More(count) => (JobPhase::Running, count.get(), None),
                    JobBatch::Done {
                        item_count,
                        receipt,
                    } => (JobPhase::Done, item_count, receipt),
                };
                let item_count = status
                    .item_count
                    .checked_add(i64::from(item_count))
                    .ok_or_else(|| {
                        AppError::new("internal.bug").with_detail("Job item count overflow")
                    })?;
                tx.execute(
                    "UPDATE op_jobs SET item_count = ?2, receipt = ?3 WHERE job_id = ?1",
                    params![
                        job_id.as_bytes(),
                        item_count,
                        receipt.as_ref().map(Value::to_string)
                    ],
                )?;
                if phase == JobPhase::Done {
                    finish_attempt(tx, job_id, attempt_id, phase, None, self.utc_now_ms()?)?;
                }
                Ok(JobStatus {
                    phase,
                    item_count,
                    receipt,
                })
            });
            match result {
                Ok(next) if next.phase == JobPhase::Done => return Ok(next),
                Ok(next) => status = next,
                Err(error) => {
                    let phase = if error.code == "op.cancelled" {
                        JobPhase::Cancelled
                    } else {
                        JobPhase::Failed
                    };
                    self.write(DbFile::Workspace, |tx| {
                        finish_attempt(
                            tx,
                            job_id,
                            attempt_id,
                            phase,
                            Some(&error.code),
                            self.utc_now_ms()?,
                        )
                    })?;
                    return Err(error);
                }
            }
        }
    }

    /// Tìm việc theo kho đã có nhưng chưa xong để thử lại từ nguồn.
    pub(in crate::foundation) fn unfinished_vault_job(
        &self,
        job_kind: &str,
    ) -> Result<Option<Uuid>, AppError> {
        self.read(DbFile::Workspace, |conn| {
            Ok(conn
                .query_row(
                    "SELECT job_id FROM op_jobs
                 WHERE job_kind = ?1 AND scope_id IS NULL AND phase <> 'done'
                 ORDER BY requested_utc_ms DESC, job_id DESC LIMIT 1",
                    [job_kind],
                    |row| row.get(0).map(Uuid::from_bytes),
                )
                .optional()?)
        })
    }

    /// Chạy việc từ đầu ngoài giao dịch của hàng ghi, như dựng chỉ mục hoặc sao lưu.
    /// Mỗi dấu tiến độ và biên nhận cùng kết cục dùng giao dịch ngắn riêng.
    /// Trả mã của ca dùng khi lỗi, và giữ biên nhận của việc đã xong.
    pub(in crate::foundation) fn run_job_with_progress<'a, T: Into<JobCompletion<'a>>>(
        &self,
        job_id: Uuid,
        work: impl FnOnce(&mut dyn FnMut(i64) -> Result<(), AppError>) -> Result<T, AppError>,
    ) -> Result<JobStatus, AppError> {
        let _claim = self.claim_job(job_id)?;
        let (status, attempt_id) = self.begin_job_attempt(job_id, true)?;
        let Some(attempt_id) = attempt_id else {
            return Ok(status);
        };
        let result = work(&mut |items| {
            self.write(DbFile::Workspace, |tx| {
                tx.execute(
                    "UPDATE op_jobs SET item_count = ?2 WHERE job_id = ?1",
                    params![job_id.as_bytes(), items],
                )?;
                Ok(())
            })
        })
        .and_then(|completion| {
            self.write(DbFile::Workspace, |tx| {
                if let JobCompletion::Write(commit) = completion.into() {
                    commit(tx)?;
                }
                finish_attempt(
                    tx,
                    job_id,
                    attempt_id,
                    JobPhase::Done,
                    None,
                    self.utc_now_ms()?,
                )?;
                read_status(tx, job_id)
            })
        });
        if let Err(error) = &result {
            let phase = if error.code == "op.cancelled" {
                JobPhase::Cancelled
            } else {
                JobPhase::Failed
            };
            // Lỗi kết cục thứ hai không che lỗi ghi dữ liệu hoặc I/O ban đầu.
            let _ = self.write(DbFile::Workspace, |tx| {
                finish_attempt(
                    tx,
                    job_id,
                    attempt_id,
                    phase,
                    Some(&error.code),
                    self.utc_now_ms()?,
                )
            });
        }
        result
    }

    fn begin_job_attempt(
        &self,
        job_id: Uuid,
        restart: bool,
    ) -> Result<(JobStatus, Option<Uuid>), AppError> {
        let queued = self.utc_now_ms()?;
        self.write(DbFile::Workspace, |tx| {
            let status = read_status(tx, job_id)?;
            if status.phase == JobPhase::Done {
                return Ok((status, None));
            }

            let attempt_id = Uuid::new_v4();
            tx.execute(
                "INSERT INTO op_attempts (attempt_id, job_id, queued_utc_ms, started_utc_ms)
                 VALUES (?1, ?2, ?3, ?4)",
                params![
                    attempt_id.as_bytes(),
                    job_id.as_bytes(),
                    queued,
                    self.utc_now_ms()?
                ],
            )?;
            tx.execute(
                "UPDATE op_jobs SET phase = 'running', final_result = NULL,
                    item_count = CASE WHEN ?2 THEN 0 ELSE item_count END,
                    receipt = CASE WHEN ?2 THEN NULL ELSE receipt END
                 WHERE job_id = ?1",
                params![job_id.as_bytes(), restart],
            )?;
            Ok((read_status(tx, job_id)?, Some(attempt_id)))
        })
    }
}

fn read_status(conn: &Connection, job_id: Uuid) -> Result<JobStatus, AppError> {
    let (phase, item_count, receipt): (String, i64, Option<String>) = conn
        .query_row(
            "SELECT phase, COALESCE(item_count, 0), receipt FROM op_jobs WHERE job_id = ?1",
            [job_id.as_bytes()],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()?
        .ok_or_else(|| AppError::new("notfound.object").with_detail("Unknown job ID"))?;
    let receipt = receipt
        .as_deref()
        .map(serde_json::from_str)
        .transpose()
        .map_err(|error| AppError::new("db.integrity").with_detail(error.to_string()))?;
    Ok(JobStatus {
        phase: JobPhase::from_code(&phase)?,
        item_count,
        receipt,
    })
}

fn finish_attempt(
    tx: &Transaction<'_>,
    job_id: Uuid,
    attempt_id: Uuid,
    phase: JobPhase,
    error_code: Option<&str>,
    ended_utc_ms: UtcMs,
) -> Result<(), AppError> {
    let result = phase.code();
    tx.execute(
        "UPDATE op_attempts SET ended_utc_ms = ?2, result = ?3, error_code = ?4 WHERE attempt_id = ?1",
        params![attempt_id.as_bytes(), ended_utc_ms, result, error_code],
    )?;
    tx.execute(
        "UPDATE op_jobs SET phase = ?2, final_result = ?2 WHERE job_id = ?1",
        params![job_id.as_bytes(), result],
    )?;
    Ok(())
}
