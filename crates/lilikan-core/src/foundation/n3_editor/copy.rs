//! Tài liệu mới có sẵn chữ của một tài liệu khác (P-G44). N2 chọn nguồn, nơi nhận và ghi chỗ đặt.

use super::*;

/// Phần của bài gốc đi sang bản sao, đọc trong giao dịch của bên gọi.
pub(in crate::foundation) struct CopySource {
    pub revision_id: Uuid,
    content: Value,
    language_tag: String,
    count_rule: String,
    is_written: bool,
}

/// Đọc chữ của phiên bản đang viết. Doc không có đầu ở ngữ cảnh này trả `notfound.object`.
pub(in crate::foundation) fn read_copy_source(
    conn: &Connection,
    source: DocTarget,
) -> Result<CopySource, AppError> {
    let revision = n4_versions::read_working_revision(conn, source.context_id, source.doc_id)?;
    let content = n4_versions::read_content(conn, &revision.content_key)?;
    Ok(conn.query_row(
        "SELECT d.language_tag, d.count_rule, h.last_content_write_utc_ms IS NOT NULL
         FROM docs d JOIN doc_heads h USING (doc_id) WHERE h.context_id = ?1 AND d.doc_id = ?2",
        params![source.context_id.to_bytes(), source.doc_id.to_bytes()],
        |row| {
            Ok(CopySource {
                revision_id: revision.revision_id,
                content,
                language_tag: row.get(0)?,
                count_rule: row.get(1)?,
                is_written: row.get(2)?,
            })
        },
    )?)
}

/// Tạo Doc `copy` có một phiên bản, một mốc, mang chữ và ngôn ngữ của `source`. Đoạn nhận ID mới: hai tài
/// liệu trùng ID đoạn thì phép gắn lại theo đoạn dán không biết đoạn thuộc bài nào. Trả mốc đầu.
pub(in crate::foundation) fn create_copied_doc(
    tx: &Transaction<'_>,
    source: CopySource,
    copy: DocTarget,
    title: &str,
    op_id: OpId,
    now: UtcMs,
) -> Result<Uuid, AppError> {
    let scope_id = read_context_scope(tx, copy.context_id)?;
    create_object(tx, copy.doc_id.0, "doc", Some(scope_id), now)?;
    // Bộ định dạng vai trò thuộc phạm vi của bài gốc nên không đi theo.
    tx.execute(
        "INSERT INTO docs (doc_id, title, doc_kind, language_tag, count_rule, created_utc_ms, updated_utc_ms)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)",
        params![
            copy.doc_id.to_bytes(),
            title,
            DocKind::Prose.as_str(),
            source.language_tag,
            source.count_rule,
            now
        ],
    )?;
    let mut content = source.content;
    renew_block_ids(&mut content);
    let revision = n4_versions::initialize(
        tx,
        copy.context_id,
        copy.doc_id,
        scope_id,
        content,
        source.is_written,
        now,
    )?;
    append_core_event(
        tx,
        &NewCoreEvent {
            event_kind: "doc.created",
            scope_id: Some(scope_id),
            context_id: Some(copy.context_id.0),
            object_id: Some(copy.doc_id.0),
            object_kind: Some("doc"),
            payload: Some(&json!({ "revision_id": revision.revision_id, "op_id": op_id })),
        },
        now,
    )?;
    Ok(revision.revision_id)
}

fn renew_block_ids(node: &mut Value) {
    if let Some(id) = node.pointer_mut("/attrs/id") {
        *id = json!(Uuid::new_v4());
    }
    if let Some(children) = node.get_mut("content").and_then(Value::as_array_mut) {
        children.iter_mut().for_each(renew_block_ids);
    }
}

/// Doc có ghi chú, neo hay điều tác giả đã bỏ qua ở cột Kiểm tra không.
pub(in crate::foundation) fn has_marks(conn: &Connection, doc: DocId) -> Result<bool, AppError> {
    Ok(conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM doc_notes WHERE doc_id = ?1)
             OR EXISTS (SELECT 1 FROM text_anchors WHERE doc_id = ?1)
             OR EXISTS (SELECT 1 FROM check_dismissals WHERE doc_id = ?1)",
        [doc.to_bytes()],
        |row| row.get(0),
    )?)
}
