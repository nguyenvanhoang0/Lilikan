//! N2 sở hữu vị trí của Bản thảo. N3 đọc và ghi qua đây trong giao dịch tạo Doc.

use rusqlite::{Connection, OptionalExtension, Transaction, params};

use super::storage::{require_volume, sort_key_between};
use crate::common::{
    error::{AppError, FieldError},
    id::{ContextId, DocId, StoryId, VolumeId},
};

/// Kiểm Quyển dùng được trong phạm vi của ngữ cảnh trước khi xét mở lại hay ghi.
/// Quyển khác Truyện hoặc ngữ cảnh Thư viện trả `input.invalid` tại `volume_id`.
pub(in crate::foundation) fn require_draft_volume(
    conn: &Connection,
    context: ContextId,
    volume: VolumeId,
) -> Result<StoryId, AppError> {
    let story = conn
        .query_row(
            "SELECT s.scope_id FROM contexts c JOIN scopes s USING (scope_id)
             WHERE c.context_id = ?1 AND s.scope_kind = 'story'",
            [context.to_bytes()],
            |row| row.get(0).map(StoryId::from_bytes),
        )
        .optional()?
        .ok_or_else(|| {
            invalid_volume_field(
                AppError::new("input.invalid").with_detail("A library context has no volume"),
            )
        })?;
    require_volume(conn, story, volume).map_err(|error| {
        if error.code == "input.invalid" {
            invalid_volume_field(error)
        } else {
            error
        }
    })?;
    Ok(story)
}

fn invalid_volume_field(mut error: AppError) -> AppError {
    error.fields = Some(vec![FieldError {
        field: "volume_id".into(),
        reason_key: "invalid".into(),
    }]);
    error
}

/// Đặt Doc ở cuối Truyện, hoặc cuối Quyển đã kiểm bằng `require_draft_volume` trong cùng giao dịch.
/// Trả khóa thứ tự đã ghi.
pub(in crate::foundation) fn place_draft(
    tx: &Transaction<'_>,
    context: ContextId,
    doc: DocId,
    story: StoryId,
    volume: Option<VolumeId>,
) -> Result<String, AppError> {
    let volume = volume.map(|id| id.to_bytes());
    let last: Option<String> = tx.query_row(
        "SELECT MAX(sort_key) FROM doc_placements WHERE scope_id = ?1 AND volume_id IS ?2",
        params![story.to_bytes(), volume],
        |row| row.get(0),
    )?;
    let sort_key = sort_key_between(last.as_deref(), None)?;
    tx.execute(
        "INSERT INTO doc_placements (context_id, doc_id, scope_id, volume_id, sort_key)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            context.to_bytes(),
            doc.to_bytes(),
            story.to_bytes(),
            volume,
            sort_key
        ],
    )?;
    Ok(sort_key)
}

/// Đọc Quyển của vị trí trực tiếp để so lại đích khi gửi lại lượt tạo.
pub(in crate::foundation) fn draft_volume(
    conn: &Connection,
    context: ContextId,
    doc: DocId,
) -> Result<Option<VolumeId>, AppError> {
    Ok(read_placement(conn, context, doc)?.and_then(|(volume, _)| volume))
}

/// Khóa thứ tự của Bản thảo ở đúng chỗ chứa. Doc cũ không có vị trí được xét ở cấp ngữ cảnh.
pub(in crate::foundation) fn draft_sort_key(
    conn: &Connection,
    context: ContextId,
    doc: DocId,
    requested_volume: Option<VolumeId>,
) -> Result<Option<String>, AppError> {
    if conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM chapter_docs WHERE context_id = ?1 AND doc_id = ?2)",
        params![context.to_bytes(), doc.to_bytes()],
        |row| row.get::<_, bool>(0),
    )? {
        return Ok(None);
    }
    let (volume, key) = read_placement(conn, context, doc)?.unwrap_or_default();
    Ok((volume == requested_volume).then_some(key))
}

pub(super) fn read_placement(
    conn: &Connection,
    context: ContextId,
    doc: DocId,
) -> Result<Option<(Option<VolumeId>, String)>, AppError> {
    Ok(conn
        .query_row(
            "SELECT volume_id, sort_key FROM doc_placements WHERE context_id = ?1 AND doc_id = ?2",
            params![context.to_bytes(), doc.to_bytes()],
            |row| {
                Ok((
                    row.get::<_, Option<[u8; 16]>>(0)?.map(VolumeId::from_bytes),
                    row.get(1)?,
                ))
            },
        )
        .optional()?)
}
