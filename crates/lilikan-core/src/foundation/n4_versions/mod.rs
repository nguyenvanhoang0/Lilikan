//! N4 · Blob nội dung, revision bất biến và đầu bản văn theo ngữ cảnh.

mod before_split;
mod compare;
mod content;
mod create;
mod create_undo;
mod empty_history;
mod latest;
mod list;
mod main_version;
pub(super) mod rebuild_rows;
mod relocation;
mod rename;
mod restore;
mod retention;
mod session_saves;
mod storage;
mod write_order;

pub use before_split::BeforeSplitInfo;
pub(super) use before_split::{BranchTextMove, pin_before_split, unpin_before_split};
pub use compare::*;
pub use create::*;
pub use create_undo::*;
pub(super) use empty_history::has_empty_history;
pub(crate) use latest::{LatestOf, latest_main_saves, latest_saves_sql};
pub use list::*;
pub use main_version::*;
pub use rename::*;
pub(super) use rename::{has_other_label, take_label};
pub use restore::*;
pub use retention::{HistoryCleanup, prune_history};
pub(crate) use session_saves::session_saves;
pub(super) use write_order::next_write_seq;
pub(crate) use write_order::revision_write_order;

#[cfg(test)]
mod tests;

#[cfg(test)]
pub(crate) use tests::write_fixture_revisions;

use rusqlite::{Connection, OptionalExtension, Row, Transaction, params};
use serde_json::Value;
use uuid::Uuid;

use self::storage::{Head, publish_doc_event, read_head, read_main_auto};
use super::n1_vault::object_registry::{create_object, purge_unused_object};
use crate::common::{
    UtcMs,
    error::AppError,
    id::{ContextId, DocId, OpId},
};

pub(super) use content::{ContentBlob, PackedBlob, read_content};
pub use content::{first_lines, readable_first_lines};
pub(super) use main_version::{
    inherited_resume_key, read_expected_tip, read_main_tip, read_version_tip,
};
pub(super) use relocation::move_head;
pub(crate) use relocation::{find_visible_revision, history_contexts};
pub(super) use storage::has_doc_head;

/// Mốc bất biến kèm đích đọc hoặc ghi trong ngữ cảnh hiện tại.
pub(crate) struct Revision {
    pub(super) context_id: ContextId,
    pub(super) doc_id: DocId,
    pub(super) version_id: Uuid,
    pub(super) revision_id: Uuid,
    pub(super) parent_revision_id: Option<Uuid>,
    pub(super) content_key: String,
    pub(super) save_kind: String,
}

/// Tạo v1, revision đầu, tip và head trong giao dịch tạo Doc. `is_content_write` sai với bản trắng: nó chưa
/// tính là lần ghi nội dung. Bản sao của bài đã viết thì đúng, để tìm kiếm và tiến độ thấy chữ của nó.
pub(super) fn initialize(
    tx: &Transaction<'_>,
    context_id: ContextId,
    doc_id: DocId,
    scope_id: Uuid,
    content: Value,
    is_content_write: bool,
    now: UtcMs,
) -> Result<Revision, AppError> {
    let blob = ContentBlob::from_content(content)?.pack()?;
    start_history(
        tx,
        (context_id, doc_id, scope_id),
        &blob,
        None,
        is_content_write,
        now,
    )
}

/// Tạo v1 với nội dung lấy từ tệp của tác giả. Mốc này là lần ghi nội dung (`import`), nên không
/// bị dọn; `label` là tên của v1, bên gọi đã kiểm theo luật đặt tên.
pub(super) fn initialize_imported(
    tx: &Transaction<'_>,
    context_id: ContextId,
    doc_id: DocId,
    scope_id: Uuid,
    (blob, label): (&PackedBlob, &str),
    now: UtcMs,
) -> Result<Revision, AppError> {
    start_history(
        tx,
        (context_id, doc_id, scope_id),
        blob,
        Some(label),
        true,
        now,
    )
}

// `imported` là tên của v1 khi nội dung đến từ tệp; `is_content_write` giữ mốc khỏi lượt dọn.
fn start_history(
    tx: &Transaction<'_>,
    (context_id, doc_id, scope_id): (ContextId, DocId, Uuid),
    blob: &PackedBlob,
    imported: Option<&str>,
    is_content_write: bool,
    now: UtcMs,
) -> Result<Revision, AppError> {
    let revision = Revision {
        context_id,
        doc_id,
        version_id: Uuid::new_v4(),
        revision_id: Uuid::new_v4(),
        parent_revision_id: None,
        content_key: blob.key().to_owned(),
        save_kind: if imported.is_some() {
            "import"
        } else {
            "manual"
        }
        .to_owned(),
    };
    create_object(tx, revision.version_id, "doc_version", Some(scope_id), now)?;
    tx.execute(
        "INSERT INTO doc_versions (version_id, doc_id, version_no, label, created_utc_ms)
         VALUES (?1, ?2, 1, ?3, ?4)",
        params![
            revision.version_id.as_bytes(),
            doc_id.to_bytes(),
            imported,
            now
        ],
    )?;
    blob.store(tx)?;
    insert_revision(tx, &revision, is_content_write, now)?;
    insert_tip(tx, &revision)?;
    tx.execute(
        "INSERT INTO doc_heads (context_id, doc_id, main_version_id, working_revision_id,
                                last_content_write_utc_ms)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            context_id.to_bytes(),
            doc_id.to_bytes(),
            revision.version_id.as_bytes(),
            revision.revision_id.as_bytes(),
            is_content_write.then_some(now),
        ],
    )?;
    Ok(revision)
}

/// Phiên bản duy nhất của Doc khi lịch sử còn đúng như lúc [`initialize`] ghi `revision_id`: một phiên bản chưa
/// đặt tên, một mốc, không ghim. Trống khi đã có gì thêm.
pub(super) fn untouched_version(
    conn: &Connection,
    doc_id: DocId,
    revision_id: Uuid,
) -> Result<Option<Uuid>, AppError> {
    Ok(conn
        .query_row(
            "SELECT v.version_id FROM doc_revisions r JOIN doc_versions v USING (doc_id, version_id)
             WHERE r.doc_id = ?1 AND r.revision_id = ?2 AND v.label IS NULL
               AND (SELECT count(*) FROM doc_revisions WHERE doc_id = ?1) = 1
               AND (SELECT count(*) FROM doc_versions WHERE doc_id = ?1) = 1
               AND NOT EXISTS (SELECT 1 FROM doc_pins WHERE revision_id = ?2)",
            params![doc_id.to_bytes(), revision_id.as_bytes()],
            |row| row.get(0).map(Uuid::from_bytes),
        )
        .optional()?)
}

/// Đọc mốc làm việc của Doc trong ảnh chụp của bên gọi. Trả `notfound.object` nếu đích không có đầu.
pub(super) fn read_working_revision(
    conn: &Connection,
    context_id: ContextId,
    doc_id: DocId,
) -> Result<Revision, AppError> {
    conn.query_row(
        "SELECT h.context_id, r.doc_id, r.version_id, r.revision_id,
                r.parent_revision_id, r.content_key, r.save_kind
         FROM doc_heads AS h
         JOIN doc_revisions AS r
           ON r.doc_id = h.doc_id AND r.revision_id = h.working_revision_id
         WHERE h.context_id = ?1 AND h.doc_id = ?2",
        params![context_id.to_bytes(), doc_id.to_bytes()],
        revision_from_row,
    )
    .optional()?
    .ok_or_else(|| AppError::new("notfound.object"))
}

/// Đọc mốc đã ghi bằng ID để đối chiếu khi gửi lại một lệnh lưu.
pub(super) fn find_revision(
    conn: &Connection,
    revision_id: Uuid,
) -> Result<Option<Revision>, AppError> {
    Ok(conn
        .query_row(
            "SELECT context_id, doc_id, version_id, revision_id,
                    parent_revision_id, content_key, save_kind
             FROM doc_revisions WHERE revision_id = ?1",
            [revision_id.as_bytes()],
            revision_from_row,
        )
        .optional()?)
}

/// Ghi mốc mới sau khi bên gọi đã đối chiếu quyền và đầu làm việc trong cùng giao dịch.
/// Tip đi theo phiên bản đang sửa. Bản chính tự động còn phụ thuộc cấu hình tại lúc ghi.
pub(super) fn write_revision(
    tx: &Transaction<'_>,
    current: &Revision,
    revision_id: Uuid,
    content: &ContentBlob,
    save_kind: &str,
    now: UtcMs,
) -> Result<(), AppError> {
    let revision = Revision {
        context_id: current.context_id,
        doc_id: current.doc_id,
        version_id: current.version_id,
        revision_id,
        parent_revision_id: Some(current.revision_id),
        content_key: content.key().to_owned(),
        save_kind: save_kind.to_owned(),
    };
    let head = read_head(tx, current.context_id, current.doc_id)?;
    content.store(tx)?;
    advance_revision(tx, &head, &revision, true, now)
}

/// Xóa mọi phiên bản và mốc của một Doc đang bị gỡ hẳn. Còn bảng khác trỏ tới mốc thì khóa ngoại từ chối.
pub(super) fn remove_doc_history(
    tx: &Transaction<'_>,
    doc_id: DocId,
    now: UtcMs,
) -> Result<(), AppError> {
    let versions = tx
        .prepare("SELECT version_id FROM doc_versions WHERE doc_id = ?1")?
        .query_map([doc_id.to_bytes()], |row| row.get(0).map(Uuid::from_bytes))?
        .collect::<Result<Vec<_>, _>>()?;
    for table in [
        "doc_heads",
        "doc_version_tips",
        "doc_checkpoints",
        "doc_revisions",
        "doc_versions",
    ] {
        tx.execute(
            &format!("DELETE FROM {table} WHERE doc_id = ?1"),
            [doc_id.to_bytes()],
        )?;
    }
    for version in versions {
        purge_unused_object(tx, version, now)?;
    }
    Ok(())
}

/// Ghi mốc cuối phiên trên revision đã lưu, kể cả khi lượt chốt dùng lại byte tự lưu.
/// Một revision có ghi nội dung chỉ có một mốc cuối phiên, cả khi lệnh được gửi lại.
pub(super) fn record_session_end(
    tx: &Transaction<'_>,
    context_id: ContextId,
    doc_id: DocId,
    revision_id: Uuid,
    op_id: OpId,
    now: UtcMs,
) -> Result<(), AppError> {
    // Lượt chốt không đổi nội dung có thể gắn vào mốc ghi trước khi Doc được dời.
    let [_, earlier] = history_contexts(tx, context_id, doc_id)?;
    tx.execute(
        "INSERT INTO doc_checkpoints
             (checkpoint_id, doc_id, revision_id, checkpoint_kind, created_utc_ms)
         SELECT ?1, r.doc_id, r.revision_id, 'session_end', ?5
         FROM doc_revisions r
         WHERE r.context_id IN (?2, ?6) AND r.doc_id = ?3 AND r.revision_id = ?4
           AND r.is_content_write = 1
           AND NOT EXISTS (
               SELECT 1 FROM doc_checkpoints c
               WHERE c.doc_id = r.doc_id AND c.revision_id = r.revision_id
                 AND c.checkpoint_kind = 'session_end'
           )",
        params![
            op_id.0.as_bytes(),
            context_id.to_bytes(),
            doc_id.to_bytes(),
            revision_id.as_bytes(),
            now,
            earlier.to_bytes(),
        ],
    )?;
    Ok(())
}

/// Ghim mốc theo lý do `(mã, phần)` của bên gọi, để lượt dọn lịch sử giữ lại. `reference` là ID mà lý do trỏ tới.
pub(super) fn pin_revision(
    tx: &Transaction<'_>,
    revision_id: Uuid,
    (code, part): (&str, &str),
    reference: Uuid,
    now: UtcMs,
) -> Result<(), AppError> {
    tx.execute(
        "INSERT INTO doc_pins (revision_id, reason_code, reason_part, reason_ref, pinned_utc_ms)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            revision_id.as_bytes(),
            code,
            part,
            reference.as_bytes(),
            now
        ],
    )?;
    Ok(())
}

fn advance_revision(
    tx: &Transaction<'_>,
    head: &Head,
    revision: &Revision,
    is_content_write: bool,
    now: UtcMs,
) -> Result<(), AppError> {
    let main_version_id = if is_content_write && head.main_auto && read_main_auto(tx, head)? {
        revision.version_id
    } else {
        head.main_version_id
    };
    insert_revision(tx, revision, is_content_write, now)?;
    let tip_count = tx.execute(
        "UPDATE doc_version_tips SET revision_id = ?4
         WHERE context_id = ?1 AND doc_id = ?2 AND version_id = ?3",
        params![
            revision.context_id.to_bytes(),
            revision.doc_id.to_bytes(),
            revision.version_id.as_bytes(),
            revision.revision_id.as_bytes(),
        ],
    )?;
    if tip_count != 1 {
        return Err(AppError::new("db.integrity").with_detail("Missing working version tip"));
    }

    let last_content_write = if is_content_write {
        Some(now)
    } else {
        head.last_content_write_utc_ms
    };
    tx.execute(
        "UPDATE doc_heads
         SET main_version_id = ?3, working_revision_id = ?4, last_content_write_utc_ms = ?5
         WHERE context_id = ?1 AND doc_id = ?2",
        params![
            revision.context_id.to_bytes(),
            revision.doc_id.to_bytes(),
            main_version_id.as_bytes(),
            revision.revision_id.as_bytes(),
            last_content_write,
        ],
    )?;
    if main_version_id != head.main_version_id {
        publish_doc_event(
            tx,
            head,
            "doc.main_changed",
            revision.revision_id,
            OpId(revision.revision_id),
            now,
        )?;
    }
    Ok(())
}

fn insert_tip(tx: &Transaction<'_>, revision: &Revision) -> Result<(), AppError> {
    tx.execute(
        "INSERT INTO doc_version_tips (context_id, doc_id, version_id, revision_id)
         VALUES (?1, ?2, ?3, ?4)",
        params![
            revision.context_id.to_bytes(),
            revision.doc_id.to_bytes(),
            revision.version_id.as_bytes(),
            revision.revision_id.as_bytes(),
        ],
    )?;
    Ok(())
}

fn insert_revision(
    tx: &Transaction<'_>,
    revision: &Revision,
    is_content_write: bool,
    now: UtcMs,
) -> Result<(), AppError> {
    tx.execute(
        "INSERT INTO doc_revisions (revision_id, doc_id, version_id, context_id, content_key,
                                    parent_revision_id, save_kind, is_content_write, saved_utc_ms, write_seq)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            revision.revision_id.as_bytes(),
            revision.doc_id.to_bytes(),
            revision.version_id.as_bytes(),
            revision.context_id.to_bytes(),
            revision.content_key,
            revision.parent_revision_id.as_ref().map(Uuid::as_bytes),
            revision.save_kind,
            is_content_write,
            now,
            next_write_seq(tx)?,
        ],
    )?;
    Ok(())
}

fn revision_from_row(row: &Row<'_>) -> rusqlite::Result<Revision> {
    Ok(Revision {
        context_id: ContextId::from_bytes(row.get(0)?),
        doc_id: DocId::from_bytes(row.get(1)?),
        version_id: Uuid::from_bytes(row.get(2)?),
        revision_id: Uuid::from_bytes(row.get(3)?),
        parent_revision_id: row.get::<_, Option<[u8; 16]>>(4)?.map(Uuid::from_bytes),
        content_key: row.get(5)?,
        save_kind: row.get(6)?,
    })
}

/// Đọc bản văn đã lưu. Sai ngữ cảnh, Doc hoặc mốc trả notfound.object.
pub fn revision_content(
    conn: &Connection,
    context_id: ContextId,
    doc_id: DocId,
    revision_id: Uuid,
) -> Result<Value, AppError> {
    let revision = find_visible_revision(conn, context_id, doc_id, revision_id)?
        .ok_or_else(|| AppError::new("notfound.object"))?;
    content::read_content(conn, &revision.content_key)
}

// Dòng đầu chỉ để xem trước nên cắt ngắn như ở danh sách Bản thảo, đếm Unicode scalar.
const FIRST_LINE_LENGTH: usize = 80;

/// Dòng đầu tiên có chữ của bản văn, bỏ qua dòng và khối trống ở đầu. `None` khi không có chữ nào.
pub fn first_written_line(content: &Value) -> Option<String> {
    let mut line = String::new();
    read_first_line(content, &mut line);
    (!line.trim().is_empty()).then_some(line)
}

// Trả `true` khi đã đủ một dòng có chữ. Định dạng có thể chia một dòng thành nhiều nút.
fn read_first_line(node: &Value, line: &mut String) -> bool {
    let kind = node["type"].as_str();
    if kind == Some("hardBreak") {
        return end_line(line);
    }
    for ch in node["text"].as_str().unwrap_or_default().chars() {
        let line_break = matches!(ch, '\r' | '\n');
        if (line_break || line.chars().count() == FIRST_LINE_LENGTH) && end_line(line) {
            return true;
        }
        if !line_break {
            line.push(ch);
        }
    }
    if let Some(children) = node["content"].as_array()
        && children.iter().any(|child| read_first_line(child, line))
    {
        return true;
    }
    matches!(kind, Some("paragraph" | "heading" | "codeBlock")) && end_line(line)
}

// Dòng trống thì bỏ và đọc tiếp.
fn end_line(line: &mut String) -> bool {
    let written = !line.trim().is_empty();
    if !written {
        line.clear();
    }
    written
}
