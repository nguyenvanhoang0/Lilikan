//! Khóa quyền sửa và dữ liệu N3 của Bản thảo khi dời sang ngữ cảnh khác (P-A52).

use super::*;

impl Editor {
    /// Chạy một lượt dời trong giao dịch và giữ khóa quyền sửa tới khi commit xong, để không khung
    /// nào nhận quyền giữa lúc kiểm và lúc ghi. Bên gọi nhận cờ Doc đang có khung giữ quyền.
    pub(in crate::foundation) fn with_draft_move<T>(
        &self,
        doc_id: DocId,
        relocate: impl FnOnce(&Transaction<'_>, bool) -> Result<T, AppError>,
    ) -> Result<T, AppError> {
        self.with_drafts_move(|tx, editing| relocate(tx, editing == Some(doc_id)))
    }

    /// Như [`Editor::with_draft_move`] cho lượt nhiều Doc. Bên gọi nhận Doc đang có khung giữ quyền
    /// rồi tự xét trong tập của mình, vì lượt hoàn tác chỉ biết tập đó sau khi đọc lịch sử.
    pub(in crate::foundation) fn with_drafts_move<T>(
        &self,
        relocate: impl FnOnce(&Transaction<'_>, Option<DocId>) -> Result<T, AppError>,
    ) -> Result<T, AppError> {
        let grant = self.lock_grant()?;
        let editing = grant.as_ref().map(|grant| grant.target.doc_id);
        self.vault
            .write(DbFile::Workspace, |tx| relocate(tx, editing))
    }
}

/// Kiểm còn phần đệm cứu của đúng Doc và ngữ cảnh chưa được tác giả xử lý.
pub(in crate::foundation) fn has_rescue_buffer(
    conn: &Connection,
    target: DocTarget,
) -> Result<bool, AppError> {
    Ok(conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM local_rescue_buffers WHERE context_id = ?1 AND doc_id = ?2)",
        params![target.context_id.to_bytes(), target.doc_id.to_bytes()],
        |row| row.get(0),
    )?)
}

/// Chuyển neo, căn cứ, ghi chú, điều bỏ qua khi kiểm tra, điểm Viết tiếp, khung và lần mở của Doc sang ngữ cảnh đích.
/// Các lần gắn neo trỏ revision, không mang ngữ cảnh nên giữ nguyên.
pub(in crate::foundation) fn move_doc_rows(
    tx: &Transaction<'_>,
    from: DocTarget,
    to: ContextId,
) -> Result<(), AppError> {
    let rows = [
        from.context_id.to_bytes(),
        to.to_bytes(),
        from.doc_id.to_bytes(),
    ];
    for sql in [
        // Căn cứ tìm Doc qua neo, trong khi neo còn ở ngữ cảnh cũ hay đã chuyển đều như nhau.
        "UPDATE relation_evidence SET context_id = ?2 WHERE context_id = ?1
           AND anchor_id IN (SELECT anchor_id FROM text_anchors WHERE doc_id = ?3)",
        "UPDATE text_anchors SET context_id = ?2 WHERE context_id = ?1 AND doc_id = ?3",
        "UPDATE doc_notes SET context_id = ?2 WHERE context_id = ?1 AND doc_id = ?3",
        "UPDATE check_dismissals SET context_id = ?2 WHERE context_id = ?1 AND doc_id = ?3",
        "UPDATE local_resume_points SET context_id = ?2
         WHERE context_id = ?1 AND doc_id = ?3 AND resume_kind = 'space'",
        "UPDATE local_panes SET context_id = ?2
         WHERE context_id = ?1 AND target_id = ?3 AND target_kind = 'doc'",
        "UPDATE local_doc_opens SET context_id = ?2 WHERE context_id = ?1 AND doc_id = ?3",
    ] {
        tx.execute(sql, rows)?;
    }
    // Điểm riêng của Doc mang cả ngữ cảnh trong khóa. Đổi cột mà giữ khóa cũ thì không tra lại được.
    let key = |context_id| {
        resume::doc_key(DocTarget {
            context_id,
            doc_id: from.doc_id,
        })
    };
    tx.execute(
        "UPDATE local_resume_points SET context_id = ?2, resume_key = ?3
         WHERE context_id = ?1 AND resume_kind = 'doc' AND resume_key = ?4",
        params![
            from.context_id.to_bytes(),
            to.to_bytes(),
            key(to),
            key(from.context_id)
        ],
    )?;
    Ok(())
}
