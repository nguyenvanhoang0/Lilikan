//! Kiểu của ca dùng liên kết nguồn M10.

use serde::{Deserialize, Deserializer, Serialize};
use uuid::Uuid;

use crate::common::id::{ContextId, DocId};

/// Nguồn ngoài do tác giả ghi lại để tham chiếu.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ExternalSource {
    pub label: String,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "read_url"
    )]
    pub url: Option<String>,
}

fn read_url<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<String>, D::Error> {
    String::deserialize(deserializer).map(Some)
}

/// Mốc bất biến trong kho hoặc thông tin một nguồn ngoài.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SourceReference {
    Revision { doc_id: DocId, revision_id: Uuid },
    External(ExternalSource),
}

/// Yêu cầu gắn nguồn lần đầu hoặc thay nguồn hiện hành có xác nhận.
#[derive(Debug)]
pub struct SetSourceReq {
    pub context_id: ContextId,
    pub translated_doc_id: DocId,
    pub translated_version_id: Uuid,
    pub source: SourceReference,
    pub confirmed: bool,
}

/// Trạng thái tính tại thời điểm đọc, dựa trên mốc đã liên kết.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceStatus {
    Current,
    NeedsReview,
    SourceMissing,
}

/// Phiên bản chứa revision nguồn, kèm số và tên tại thời điểm đọc.
#[derive(Debug, PartialEq, Eq)]
pub struct SourceVersion {
    pub version_id: Uuid,
    pub version_no: i64,
    pub label: Option<String>,
}

/// Nguồn hiệu lực trong ngữ cảnh đang đọc. Nguồn ngoài để trống phiên bản nguồn và trạng thái.
#[derive(Debug, PartialEq, Eq)]
pub struct ActiveSource {
    pub source_binding_id: Uuid,
    pub reference: SourceReference,
    pub version: Option<SourceVersion>,
    pub status: Option<SourceStatus>,
}

/// Một phiên bản của Doc dịch, kể cả khi chưa được gắn nguồn.
#[derive(Debug, PartialEq, Eq)]
pub struct VersionSource {
    pub translated_version_id: Uuid,
    pub source: Option<ActiveSource>,
}

impl SourceReference {
    pub(super) fn read(
        row: &rusqlite::Row<'_>,
        start: usize,
    ) -> Result<Self, crate::common::error::AppError> {
        use crate::common::error::AppError;

        match (
            row.get(start)?,
            row.get(start + 1)?,
            row.get::<_, Option<String>>(start + 2)?,
        ) {
            (Some(doc_id), Some(revision_id), None) => Ok(Self::Revision {
                doc_id: DocId::from_bytes(doc_id),
                revision_id: Uuid::from_bytes(revision_id),
            }),
            (None, None, Some(json)) => serde_json::from_str(&json)
                .map(Self::External)
                .map_err(|error| AppError::new("db.integrity").with_detail(error.to_string())),
            _ => {
                Err(AppError::new("db.integrity").with_detail("Invalid stored translation source"))
            }
        }
    }
}
