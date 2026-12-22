//! N2 quản lý Bản thảo theo ngữ cảnh và vị trí, không sao chép nội dung Doc.
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ChapterId, ContextId, DocId, OpId, StoryId, VolumeId},
    },
    foundation::n1_vault::storage::{DbFile, Vault},
};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Phân trang trong đúng một cấp chứa Bản thảo.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibDraftListReq {
    pub context_id: ContextId,
    pub volume_id: Option<VolumeId>,
    pub offset: Option<i64>,
    pub limit: Option<i64>,
}

/// Dòng xem trước từ revision đang làm việc.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Draft {
    pub doc_id: DocId,
    pub title: String,
    pub first_line: String,
    pub updated_utc_ms: UtcMs,
}

/// Tổng số tính trước khi phân trang.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibDraftListRes {
    pub drafts: Vec<Draft>,
    pub total: i64,
}

/// Đích Chương trong ngữ cảnh chính của Truyện đang giữ Doc.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibDraftToChapterReq {
    pub op_id: OpId,
    pub context_id: ContextId,
    pub doc_id: DocId,
    pub volume_id: Option<VolumeId>,
    pub after_chapter_id: Option<ChapterId>,
}

/// Chương dùng lại Doc gốc và nhận ID của lượt tạo.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibDraftToChapterRes {
    pub chapter_id: ChapterId,
}
