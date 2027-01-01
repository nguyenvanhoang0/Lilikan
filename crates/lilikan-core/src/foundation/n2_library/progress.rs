//! N2 giữ các xác nhận tiến độ theo Chương, ngôn ngữ và revision trong work_progress.

use rusqlite::{Connection, OptionalExtension, Params, Transaction, params};
use uuid::Uuid;

use crate::{
    common::{
        UtcMs,
        error::{AppError, FieldError},
        id::{ChapterId, ContextId, DocId},
        language::{primary_sql, same_language},
    },
    foundation::n4_versions::find_visible_revision,
};

/// Dữ liệu xác nhận một mốc. Doc và revision đi cùng nhau; chỉ Dự kiến và Đang viết được bỏ cả hai.
pub struct ConfirmProgress<'a> {
    pub progress_id: Option<Uuid>,
    pub context_id: ContextId,
    pub chapter_id: ChapterId,
    pub language_tag: &'a str,
    pub stage_code: &'a str,
    pub doc_id: Option<DocId>,
    pub revision_id: Option<Uuid>,
    pub now: UtcMs,
}

/// Mốc hiện hành cùng revision được xác nhận vào thời điểm ghi nhận.
#[derive(Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, ts_rs::TS)]
#[ts(export)]
pub struct ProgressRow {
    pub progress_id: Uuid,
    pub stage_code: String,
    pub doc_id: Option<DocId>,
    pub revision_id: Option<Uuid>,
    pub confirmed_utc_ms: UtcMs,
    /// Ngôn ngữ lúc ghi mốc. Khác ngôn ngữ của Chương khi Doc đã đổi ngôn ngữ sau đó.
    pub language_tag: String,
    /// Giờ lưu của bản mà mốc gắn vào. Trống khi mốc không gắn bản nào hoặc bản đó không còn.
    pub revision_saved_utc_ms: Option<UtcMs>,
}

/// Biểu thức SQL cho ngôn ngữ mà mốc đang thuộc về. Mốc đi theo Doc của nó khi Doc đổi ngôn ngữ (P-G24),
/// còn `work_progress.language_tag` giữ ngôn ngữ lúc ghi. Dự kiến, Đang viết không gắn Doc: còn Doc của
/// Chương mang ngôn ngữ lúc ghi thì theo ngôn ngữ đó, không thì theo Doc chính, vì Doc đó đã đổi.
/// `mark` là bí danh cố định của `work_progress` trong câu lệnh.
pub(crate) fn mark_language_sql(mark: &str) -> String {
    format!(
        "coalesce((SELECT language_tag FROM docs WHERE doc_id = {mark}.doc_id), {}, {mark}.language_tag)",
        main_language_unless_sql(mark, &format!("{mark}.language_tag"))
    )
}

/// Biểu thức SQL cho ngôn ngữ của Doc chính trong Chương của `row`, trống khi có Doc của Chương mang ngôn
/// ngữ `tag`. `row` là bí danh của bảng có `context_id`, `chapter_id`.
pub(crate) fn main_language_unless_sql(row: &str, tag: &str) -> String {
    format!(
        "(SELECT d.language_tag FROM chapter_docs cd JOIN docs d ON d.doc_id = cd.doc_id
          WHERE cd.context_id = {row}.context_id AND cd.chapter_id = {row}.chapter_id
            AND cd.role_code = 'main'
            AND NOT EXISTS (
                SELECT 1 FROM chapter_docs same JOIN docs sd ON sd.doc_id = same.doc_id
                WHERE same.context_id = {row}.context_id AND same.chapter_id = {row}.chapter_id
                  AND {} = {})
          ORDER BY cd.position, cd.doc_id LIMIT 1)",
        primary_sql("sd.language_tag"),
        primary_sql(tag)
    )
}

/// Xác nhận mốc trong giao dịch của bên gọi và giữ hàng cũ trong lịch sử.
/// Chương ngoài ngữ cảnh trả `notfound.object`; trường sai trả `input.invalid`.
pub fn confirm_progress(
    tx: &Transaction<'_>,
    request: &ConfirmProgress<'_>,
) -> Result<Uuid, AppError> {
    confirm_in_batch(tx, request, None)
}

/// Như [`confirm_progress`], kèm mã lượt khi nhãn thuộc một lượt nhiều Chương.
pub(super) fn confirm_in_batch(
    tx: &Transaction<'_>,
    request: &ConfirmProgress<'_>,
    batch_id: Option<Uuid>,
) -> Result<Uuid, AppError> {
    require_chapter(tx, request.context_id, request.chapter_id)?;
    validate_confirmation(tx, request)?;

    // Bên gọi có thể xử lý lỗi và vẫn commit việc khác, nên hai lượt ghi phải cùng thành công.
    tx.execute_batch("SAVEPOINT n2_confirm_progress")?;
    let progress_id = request.progress_id.unwrap_or_else(Uuid::new_v4);
    let result = replace_progress(tx, request, progress_id, batch_id).and_then(|()| {
        tx.execute_batch("RELEASE n2_confirm_progress")?;
        Ok(progress_id)
    });
    if result.is_err() && !tx.is_autocommit() {
        tx.execute_batch("ROLLBACK TO n2_confirm_progress; RELEASE n2_confirm_progress")?;
    }
    result
}

/// Thu hồi hàng trong giao dịch của bên gọi và giữ nguyên lịch sử.
/// ID không có trả `notfound.object`; hàng đã thu hồi trả `conflict.state`.
pub fn revoke_progress(
    tx: &Transaction<'_>,
    progress_id: Uuid,
    now: UtcMs,
) -> Result<(), AppError> {
    let updated = tx.execute(
        "UPDATE work_progress SET revoked_utc_ms = ?2
         WHERE progress_id = ?1 AND revoked_utc_ms IS NULL",
        params![progress_id.as_bytes(), now],
    )?;
    if updated == 1 {
        return Ok(());
    }

    let exists: bool = tx.query_row(
        "SELECT EXISTS (SELECT 1 FROM work_progress WHERE progress_id = ?1)",
        [progress_id.as_bytes()],
        |row| row.get(0),
    )?;
    Err(AppError::new(if exists {
        "conflict.state"
    } else {
        "notfound.object"
    }))
}

/// Mốc mà lần xác nhận này đã thay, trống khi nó không thay mốc nào.
///
/// Hàng bị thay mang giờ thu hồi bằng giờ xác nhận mới. Gói xếp hàng theo ID nên sau phục hồi hay nhập,
/// `rowid` không còn là thứ tự ghi: xét giờ xác nhận trước, trùng giờ hoặc đồng hồ lùi mới xét `rowid`.
pub(crate) fn replaced_progress(
    conn: &Connection,
    progress_id: Uuid,
) -> Result<Option<Uuid>, AppError> {
    Ok(conn
        .query_row(
            // So cả ngôn ngữ lúc ghi: hàng cũ không gắn Doc có thể đã tách khỏi Doc của hàng mới sau khi đổi ngôn ngữ.
            &format!(
                "SELECT old.progress_id FROM work_progress new JOIN work_progress old
                   ON old.context_id = new.context_id AND old.chapter_id = new.chapter_id
                  AND old.stage_code = new.stage_code
                  AND old.revoked_utc_ms = new.confirmed_utc_ms
                  AND (old.confirmed_utc_ms < new.confirmed_utc_ms OR old.rowid < new.rowid)
                  AND ({} = {} OR {} = {})
                 WHERE new.progress_id = ?1 AND old.progress_id <> new.progress_id
                 ORDER BY old.confirmed_utc_ms > new.confirmed_utc_ms,
                          old.confirmed_utc_ms DESC, old.rowid DESC LIMIT 1",
                primary_sql(&mark_language_sql("old")),
                primary_sql(&mark_language_sql("new")),
                primary_sql("old.language_tag"),
                primary_sql("new.language_tag"),
            ),
            [progress_id.as_bytes()],
            |row| row.get(0).map(Uuid::from_bytes),
        )
        .optional()?)
}

/// Hoàn tác một lần xác nhận trong giao dịch của bên gọi: thu hồi nó và trả hiệu lực cho đúng
/// hàng nó đã thay, giữ ID, bản và giờ cũ. Không có hàng bị thay thì chỉ thu hồi.
/// ID không có trả `notfound.object`; lần xác nhận đã thu hồi hoặc đã bị thay trả `conflict.state`.
pub fn undo_progress(tx: &Transaction<'_>, progress_id: Uuid, now: UtcMs) -> Result<(), AppError> {
    let in_effect: bool = tx
        .query_row(
            "SELECT revoked_utc_ms IS NULL FROM work_progress WHERE progress_id = ?1",
            [progress_id.as_bytes()],
            |row| row.get(0),
        )
        .optional()?
        .ok_or_else(|| AppError::new("notfound.object"))?;
    if !in_effect {
        return Err(AppError::new("conflict.state"));
    }
    let replaced = replaced_progress(tx, progress_id)?;
    // Một câu lệnh cho cả hai hàng: bên gọi có thể xử lý lỗi và vẫn commit việc khác.
    tx.execute(
        "UPDATE work_progress SET revoked_utc_ms = CASE WHEN progress_id = ?1 THEN ?3 END
         WHERE progress_id IN (?1, ?2)",
        params![progress_id.as_bytes(), replaced.map(Uuid::into_bytes), now],
    )?;
    Ok(())
}

/// Đọc tối đa một mốc chưa thu hồi cho mỗi trạng thái, sắp theo mã trạng thái. Mốc gắn Doc tính theo
/// ngôn ngữ hiện tại của Doc; biến thể vùng là cùng ngôn ngữ.
/// Chương ngoài ngữ cảnh trả `notfound.object`. Revision lấy từ lần xác nhận.
pub fn current_progress(
    conn: &Connection,
    context_id: ContextId,
    chapter_id: ChapterId,
    language_tag: &str,
) -> Result<Vec<ProgressRow>, AppError> {
    require_chapter(conn, context_id, chapter_id)?;
    let rows = read_current(
        conn,
        &format!(
            "AND chapter_id = ?2 AND {} = {}",
            primary_sql(&mark_language_sql("mark")),
            primary_sql("?3")
        ),
        params![context_id.to_bytes(), chapter_id.to_bytes(), language_tag],
    )?;
    Ok(rows.into_iter().map(|row| row.progress).collect())
}

/// Mốc hiện hành kèm Chương và ngôn ngữ nó đang thuộc về, khác `progress.language_tag` là lúc ghi.
pub(super) struct CurrentStage {
    pub(super) chapter_id: ChapterId,
    pub(super) language_tag: String,
    pub(super) progress: ProgressRow,
}

/// Đọc mốc hiện hành của mọi Chương trong ngữ cảnh, mọi ngôn ngữ, bằng một câu lệnh.
pub(super) fn context_progress(
    conn: &Connection,
    context_id: ContextId,
) -> Result<Vec<CurrentStage>, AppError> {
    read_current(conn, "", [context_id.to_bytes()])
}

/// Một quy tắc chọn mốc hiện hành cho đọc lẻ và đọc cả ngữ cảnh. Tham số ?1 là ngữ cảnh.
fn read_current(
    conn: &Connection,
    filter: &str,
    params: impl Params,
) -> Result<Vec<CurrentStage>, AppError> {
    let language = mark_language_sql("mark");
    let primary = primary_sql(&language);
    let mut statement = conn.prepare(&format!(
        "SELECT stage.progress_id, stage.stage_code, stage.doc_id, stage.revision_id,
                stage.confirmed_utc_ms, stage.chapter_id, stage.current_tag, saved.saved_utc_ms,
                stage.language_tag
         FROM (
             SELECT progress_id, stage_code, doc_id, revision_id, confirmed_utc_ms,
                    chapter_id, language_tag, {language} AS current_tag,
                    ROW_NUMBER() OVER (
                        PARTITION BY chapter_id, {primary}, stage_code
                        ORDER BY confirmed_utc_ms DESC, progress_id DESC
                    ) AS stage_rank
             FROM work_progress mark
             WHERE context_id = ?1 AND revoked_utc_ms IS NULL {filter}
         ) stage
         LEFT JOIN doc_revisions saved
           ON saved.doc_id = stage.doc_id AND saved.revision_id = stage.revision_id
         WHERE stage.stage_rank = 1 ORDER BY stage.stage_code"
    ))?;
    let rows = statement.query_map(params, |row| {
        Ok(CurrentStage {
            progress: ProgressRow {
                progress_id: Uuid::from_bytes(row.get(0)?),
                stage_code: row.get(1)?,
                doc_id: row.get::<_, Option<[u8; 16]>>(2)?.map(DocId::from_bytes),
                revision_id: row.get::<_, Option<[u8; 16]>>(3)?.map(Uuid::from_bytes),
                confirmed_utc_ms: row.get(4)?,
                language_tag: row.get(8)?,
                revision_saved_utc_ms: row.get(7)?,
            },
            chapter_id: ChapterId::from_bytes(row.get(5)?),
            language_tag: row.get(6)?,
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

fn require_chapter(
    conn: &Connection,
    context_id: ContextId,
    chapter_id: ChapterId,
) -> Result<(), AppError> {
    let exists: bool = conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM chapter_placements WHERE context_id = ?1 AND chapter_id = ?2)",
        params![context_id.to_bytes(), chapter_id.to_bytes()],
        |row| row.get(0),
    )?;
    if !exists {
        return Err(AppError::new("notfound.object"));
    }
    Ok(())
}

fn validate_confirmation(conn: &Connection, request: &ConfirmProgress<'_>) -> Result<(), AppError> {
    let requires_revision = match request.stage_code {
        "planned" | "writing" => false,
        "draft_done" | "edited" | "ready" | "published" => true,
        _ => return Err(invalid("stage_code", "Unknown progress stage")),
    };
    let (doc_id, revision_id) = match (request.doc_id, request.revision_id) {
        (Some(doc_id), Some(revision_id)) => (doc_id, revision_id),
        (None, None) if !requires_revision => return Ok(()),
        (None, Some(_)) => return Err(invalid("doc_id", "A revision requires a document")),
        (_, None) => return Err(invalid("revision_id", "A revision is required")),
    };

    let language: String = conn
        .query_row(
            "SELECT d.language_tag FROM chapter_docs c JOIN docs d USING (doc_id)
         WHERE c.context_id = ?1 AND c.chapter_id = ?2 AND c.doc_id = ?3",
            params![
                request.context_id.to_bytes(),
                request.chapter_id.to_bytes(),
                doc_id.to_bytes()
            ],
            |row| row.get(0),
        )
        .optional()?
        .ok_or_else(|| invalid("doc_id", "Document is not attached to the chapter"))?;
    if !same_language(&language, request.language_tag) {
        return Err(invalid(
            "language_tag",
            "Language does not match the document",
        ));
    }

    if find_visible_revision(conn, request.context_id, doc_id, revision_id)?.is_none() {
        return Err(invalid(
            "revision_id",
            "Revision does not belong to the document in this context",
        ));
    }
    Ok(())
}

fn replace_progress(
    tx: &Transaction<'_>,
    request: &ConfirmProgress<'_>,
    progress_id: Uuid,
    batch_id: Option<Uuid>,
) -> Result<(), AppError> {
    tx.execute(
        &format!(
            "UPDATE work_progress AS mark SET revoked_utc_ms = ?5
             WHERE context_id = ?1 AND chapter_id = ?2 AND stage_code = ?4
               AND revoked_utc_ms IS NULL AND {} = {}",
            primary_sql(&mark_language_sql("mark")),
            primary_sql("?3")
        ),
        params![
            request.context_id.to_bytes(),
            request.chapter_id.to_bytes(),
            request.language_tag,
            request.stage_code,
            request.now
        ],
    )?;
    tx.execute(
        "INSERT INTO work_progress
             (progress_id, context_id, chapter_id, language_tag, stage_code, doc_id, revision_id, confirmed_utc_ms,
              batch_id)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            progress_id.as_bytes(), request.context_id.to_bytes(), request.chapter_id.to_bytes(),
            request.language_tag, request.stage_code, request.doc_id.map(|id| id.to_bytes()),
            request.revision_id.map(Uuid::into_bytes), request.now, batch_id.map(Uuid::into_bytes),
        ],
    )?;
    Ok(())
}

pub(super) fn invalid(field: &str, detail: &str) -> AppError {
    let mut error = AppError::new("input.invalid").with_detail(detail);
    error.fields = Some(vec![FieldError {
        field: field.into(),
        reason_key: "invalid".into(),
    }]);
    error
}

#[cfg(test)]
mod tests;
