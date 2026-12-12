//! N1 chụp một mốc Chương và xuất Markdown theo lô một tệp (P-A19).

mod files;
mod markdown;
mod snapshot;

use std::{num::NonZeroU32, path::PathBuf, sync::atomic::AtomicBool};

use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use self::{
    files::{output_directory, publish, verify_file},
    markdown::to_markdown,
    snapshot::{Item, Manifest, Selection, invalid_snapshot, release_content},
};
use super::{
    jobs::{JobBatch, JobRequest, JobStatus},
    storage::{DbFile, Vault},
};
use crate::common::{
    error::AppError,
    id::{ChapterId, ContextId, StoryId, VolumeId},
};

/// Phạm vi xuất trong một Truyện ở nhánh được yêu cầu.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub enum ExportScope {
    /// Một Chương.
    Chapter(ChapterId),
    /// Các Chương của một Quyển.
    Volume(VolumeId),
    /// Mọi Chương của Truyện trong phạm vi đã chọn.
    Story,
}

/// Ý định xuất. Giữ `job_id` cho cùng yêu cầu để tiếp tục sau khi bị ngắt.
pub struct MarkdownExportRequest {
    pub job_id: Uuid,
    pub story_id: StoryId,
    pub context_id: Option<ContextId>,
    pub scope: ExportScope,
    pub include_archived: bool,
    pub directory: PathBuf,
}

impl Vault {
    /// Chốt vị trí, Doc, ngôn ngữ và revision trước khi ghi tệp. Trả ID việc đã lưu.
    /// Đích hoặc dữ liệu sai trả lỗi theo danh mục; tái dùng ID khác yêu cầu trả `conflict.state`.
    pub fn enqueue_markdown_export(&self, req: MarkdownExportRequest) -> Result<Uuid, AppError> {
        let selection = Selection {
            directory: output_directory(&req.directory)?,
            story_id: req.story_id,
            context_id: req.context_id,
            scope: req.scope,
            include_archived: req.include_archived,
        };
        let snapshot = self.read(DbFile::Workspace, |conn| {
            Manifest::capture(conn, req.job_id, selection)
        })?;
        self.enqueue_job(JobRequest {
            job_id: req.job_id,
            job_kind: "vault_export",
            scope_id: Some(req.story_id.0),
            format_code: Some("md"),
        })?;
        if let Some(snapshot) = snapshot {
            self.write(DbFile::Workspace, |tx| snapshot.save(tx, req.job_id))?;
        }
        Ok(req.job_id)
    }

    /// Tiếp tục chính mốc đã chốt, công bố từng tệp và ghi tiến độ theo lô.
    /// Hủy ở biên lô trả `op.cancelled`. Tệp đích khác nội dung trả `conflict.state`.
    pub fn run_markdown_export(
        &self,
        job_id: Uuid,
        cancel: &AtomicBool,
    ) -> Result<JobStatus, AppError> {
        let manifest = self.read(DbFile::Workspace, |conn| {
            Manifest::load(conn, job_id)?.ok_or_else(|| {
                AppError::new("notfound.object").with_detail("Unknown Markdown export job")
            })
        })?;
        let mut checked = false;
        let status = self.run_job(job_id, cancel, |tx, index| {
            if !checked {
                verify_completed(tx, job_id, &manifest, index, true)?;
                checked = true;
            }
            if index == manifest.item_count {
                return Ok(JobBatch::Done {
                    item_count: 0,
                    receipt: None,
                });
            }
            let item = Item::load(tx, job_id, index)?;
            let content = item.content.ok_or_else(invalid_snapshot)?;
            let bytes = to_markdown(&item.title, content)?;
            let hash = publish(
                &manifest.selection.directory,
                &item.file_name,
                job_id,
                bytes.as_bytes(),
                None,
            )?;
            Item::record_publication(tx, job_id, index, &hash)?;
            #[cfg(test)]
            if crate::common::breakpoint::hit("markdown_export.cancel_at_boundary").is_err() {
                cancel.store(true, std::sync::atomic::Ordering::Relaxed);
            }
            if index + 1 == manifest.item_count {
                release_content(tx, job_id)?;
                Ok(JobBatch::Done {
                    item_count: 1,
                    receipt: None,
                })
            } else {
                Ok(JobBatch::More(NonZeroU32::MIN))
            }
        })?;
        if !checked {
            self.read(DbFile::Workspace, |conn| {
                verify_completed(conn, job_id, &manifest, status.item_count, false)
            })?;
        }
        Ok(status)
    }
}

fn verify_completed(
    conn: &Connection,
    job_id: Uuid,
    manifest: &Manifest,
    count: i64,
    republish_missing: bool,
) -> Result<(), AppError> {
    if !(0..=manifest.item_count).contains(&count) {
        return Err(invalid_snapshot());
    }
    for index in 0..count {
        let item = Item::load(conn, job_id, index)?;
        let directory = &manifest.selection.directory;
        let path = directory.join(&item.file_name);
        let hash = item.sha256.ok_or_else(invalid_snapshot)?;
        if verify_file(&path, &hash)? {
            continue;
        }
        if !republish_missing {
            return Err(AppError::new("io.unreadable").with_detail(format!(
                "Published export file is missing: {}",
                path.display()
            )));
        }
        let content = item.content.ok_or_else(invalid_snapshot)?;
        let bytes = to_markdown(&item.title, content)?;
        publish(
            directory,
            &item.file_name,
            job_id,
            bytes.as_bytes(),
            Some(&hash),
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
