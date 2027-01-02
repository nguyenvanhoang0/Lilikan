//! N2 · Nhập bản thảo từ tệp rời thành Chương, Quyển, bản thảo (phiếu P-G35).
//!
//! Đọc tệp, áp phần chỉnh của tác giả và nén nội dung đều chạy ngoài giao dịch; ghi vào kho trong
//! đúng một giao dịch, nên lượt nhập hoặc đủ mọi Chương hoặc chưa có gì.

mod discard;
mod plan;
mod preview;
mod write;

#[cfg(test)]
mod tests;

pub use discard::{
    VaultFileImportDiscardReq, VaultFileImportDiscardRes, vault_file_import_discard,
};
pub use preview::{
    FileImportChapter, FileImportJump, FileImportLoss, FileImportNumbers, FileImportOption,
    FileImportPreview, FileImportPreviewReq, FileImportQuoteStyle, vault_file_import_preview,
};

use std::{
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use self::plan::Batch;
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{OpId, StoryId, VolumeId},
    },
    foundation::n1_vault::{
        jobs::{JobPhase, JobRequest, JobStatus},
        manuscript::{ChapterKind, SplitBy, SplitChapter},
        storage::Vault,
    },
};

/// Tên việc nền, trùng tên lệnh khởi tạo.
const JOB_KIND: &str = "vault_file_import";

/// Một tệp nguồn. `sha256` là dấu băm bản xem trước đã trả.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FileImportSource {
    pub path: String,
    pub sha256: String,
}

/// Cách tách tệp thành Chương.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "by", rename_all = "snake_case")]
#[ts(export)]
pub enum FileImportSplit {
    /// Mỗi đề mục cấp này là một Chương, đề mục cấp cao hơn là Quyển.
    Heading {
        level: u8,
    },
    /// Mỗi dòng «Chương N» là một Chương.
    ChapterLine,
    /// Mỗi dòng ngắn bắt đầu bằng chữ này là một Chương.
    LinePrefix {
        prefix: String,
    },
    PageBreak,
    /// Mỗi tệp một Chương.
    Whole,
}

impl From<FileImportSplit> for SplitBy {
    fn from(split: FileImportSplit) -> Self {
        match split {
            FileImportSplit::Heading { level } => Self::Heading(level),
            FileImportSplit::ChapterLine => Self::ChapterLine,
            FileImportSplit::LinePrefix { prefix } => Self::LinePrefix(prefix),
            FileImportSplit::PageBreak => Self::PageBreak,
            FileImportSplit::Whole => Self::Whole,
        }
    }
}

impl From<SplitBy> for FileImportSplit {
    fn from(by: SplitBy) -> Self {
        match by {
            SplitBy::Heading(level) => Self::Heading { level },
            SplitBy::ChapterLine => Self::ChapterLine,
            SplitBy::LinePrefix(prefix) => Self::LinePrefix { prefix },
            SplitBy::PageBreak => Self::PageBreak,
            SplitBy::Whole => Self::Whole,
        }
    }
}

/// Một mục của bản xem trước vào Truyện thành gì.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum FileImportKind {
    Main,
    /// Ngoại truyện; chưa có loại riêng (P-F13) nên ghi thành Chương thường.
    Side,
    /// Phụ lục; cũng ghi thành Chương thường.
    Appendix,
    /// «Mở đầu», «Vĩ thanh»: có chỗ trong thứ tự kể, không mang số.
    Unnumbered,
    /// Bản thảo, không thuộc Chương nào. Mặc định của «Phần đầu».
    Draft,
}

impl FileImportKind {
    fn of(chapter: &SplitChapter) -> Self {
        match chapter.kind {
            _ if chapter.front_matter => Self::Draft,
            _ if chapter.unnumbered => Self::Unnumbered,
            ChapterKind::Main => Self::Main,
            ChapterKind::Side => Self::Side,
            ChapterKind::Appendix => Self::Appendix,
        }
    }
}

/// Phần tác giả chỉnh ở một mục; trường trống là giữ như bản xem trước.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FileImportEdit {
    /// Vị trí trong `chapters` của bản xem trước.
    pub chapter: u32,
    pub title: Option<String>,
    pub kind: Option<FileImportKind>,
    pub selected: Option<bool>,
    /// Gộp vào mục ngay trước theo thứ tự đã xếp, dòng tên của mục này thành đoạn chữ. Mục trước đã bỏ chọn, hay ở
    /// Quyển khác, thì `input.invalid`.
    pub merge_into_previous: bool,
}

/// Nơi nhận các Chương.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum FileImportDestination {
    /// Tên trống thì lấy tên tệp khi nhập một tệp; ngôn ngữ trống thì theo mặc định Thư viện.
    NewStory {
        title: Option<String>,
        language_tag: Option<String>,
        /// Số của Chương đầu tiên, 0 đến 99.999; trống thì là 1.
        #[ts(type = "number | null")]
        first_chapter_no: Option<i64>,
        /// Trống thì theo kiểu ngoặc của máy, như Truyện mới tạo tay.
        quote_style: Option<FileImportQuoteStyle>,
    },
    /// Một Quyển mới ở cuối. Tệp tự có Quyển thì các Quyển của tệp đứng vào đó, không dùng `title`.
    NewVolume {
        story_id: StoryId,
        title: Option<String>,
    },
    /// Cuối một Quyển đang có.
    Volume {
        story_id: StoryId,
        volume_id: VolumeId,
    },
    /// Cuối Truyện, ngoài Quyển.
    StoryEnd { story_id: StoryId },
}

impl FileImportDestination {
    fn story_id(&self) -> Option<StoryId> {
        match self {
            Self::NewStory { .. } => None,
            Self::NewVolume { story_id, .. }
            | Self::Volume { story_id, .. }
            | Self::StoryEnd { story_id } => Some(*story_id),
        }
    }

    /// Hai đích này không chứa được Quyển của tệp.
    fn takes_volumes(&self) -> bool {
        matches!(self, Self::NewStory { .. } | Self::NewVolume { .. })
    }
}

/// Yêu cầu nhập, đúng theo bản xem trước tác giả đã bấm.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VaultFileImportReq {
    /// Cũng là ID việc nền và ID lượt nhập.
    pub op_id: OpId,
    pub files: Vec<FileImportSource>,
    pub split: FileImportSplit,
    pub drop_blank_paragraphs: bool,
    /// Bỏ cấp Quyển của tệp.
    pub skip_volumes: bool,
    pub edits: Vec<FileImportEdit>,
    /// Thứ tự tác giả xếp lại: đủ mọi vị trí trong `chapters`, mỗi vị trí một lần. Trống là giữ thứ
    /// tự của bản xem trước. Còn cấp Quyển thì mục chỉ đổi chỗ trong Quyển của nó.
    #[serde(default)]
    pub order: Vec<u32>,
    /// Tên Quyển tác giả sửa, đúng thứ tự `volumes`; `null` là giữ tên trong tệp. Trống là không sửa.
    #[serde(default)]
    pub volume_titles: Vec<Option<String>>,
    pub destination: FileImportDestination,
}

/// Nhập bản thảo đã xem trước. Gửi lại cùng `op_id` sau khi xong trả lại biên nhận cũ
/// `{ story_id, volume_ids, first_chapter_id }`.
///
/// Lỗi: tệp đã đổi từ lúc xem trước thì `conflict.stale`; phần chỉnh sai thì `input.invalid`; đích ở
/// Lưu trữ thì `notfound.archived`; hủy thì `op.cancelled`; lỗi đọc tệp như
/// [`read_manuscript_file`](crate::foundation::n1_vault::manuscript::read_manuscript_file).
/// Mọi lỗi đều để kho như trước.
pub fn vault_file_import(
    vault: &Vault,
    request: &VaultFileImportReq,
    cancel: &AtomicBool,
    now: UtcMs,
) -> Result<JobStatus, AppError> {
    let job_id = request.op_id.0;
    match vault.job_status(job_id) {
        Ok(status) if status.phase == JobPhase::Done => return Ok(status),
        Ok(_) => {}
        Err(error) if error.code == "notfound.object" => {}
        Err(error) => return Err(error),
    }
    write::check_destination(vault, &request.destination)?;
    let paths: Vec<&Path> = request
        .files
        .iter()
        .map(|file| Path::new(&file.path))
        .collect();
    let batch = Batch::read(&paths, cancel)?;
    if !request
        .files
        .iter()
        .map(|file| &file.sha256)
        .eq(&batch.hashes)
    {
        return Err(AppError::new("conflict.stale").with_detail("Source file has changed"));
    }
    let prepared = batch.prepare(request, cancel)?;
    vault.enqueue_job(JobRequest {
        job_id,
        job_kind: JOB_KIND,
        scope_id: None,
        format_code: Some(prepared.source_kind),
    })?;
    vault.run_job(job_id, cancel, |tx, _| {
        write::write(tx, request, &prepared, cancel, now)
    })
}

fn check_cancel(cancel: &AtomicBool) -> Result<(), AppError> {
    if cancel.load(Ordering::Relaxed) {
        return Err(AppError::new("op.cancelled"));
    }
    Ok(())
}
