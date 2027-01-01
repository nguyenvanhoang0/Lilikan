//! Phần của N3 khi chữ sang Doc khác: căn cứ, ghi chú gắn đoạn và điều đã bỏ qua ở cột Kiểm tra (P-A99).

use std::collections::BTreeSet;

use rusqlite::{Connection, Transaction, params};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::{
    common::error::AppError,
    contracts::text_move::{
        AnchorColumn, OldReference, SplitCounts, SplitPreview, TextMove, TextMoveHook, count,
        id_list, read_log, write_log,
    },
};

pub(in crate::foundation) struct EditorTextMove;

const EVIDENCE: AnchorColumn = AnchorColumn {
    table: "relation_evidence",
    key: "evidence_id",
    anchor: "anchor_id",
    binding: Some("binding_no"),
};
const NOTES: AnchorColumn = AnchorColumn {
    table: "doc_notes",
    key: "note_id",
    anchor: "anchor_id",
    binding: None,
};

#[derive(Serialize, Deserialize)]
struct Log {
    source_doc: Uuid,
    evidence: Vec<OldReference>,
    notes: Vec<OldReference>,
    /// Điều bỏ qua đổi tập đoạn ở Doc nguồn, kèm tập đoạn cũ.
    narrowed: Vec<(Uuid, String)>,
    /// Điều bỏ qua đã sang hẳn Doc đích, kèm tập đoạn cũ.
    moved: Vec<(Uuid, String)>,
    created: Vec<Uuid>,
}

impl TextMoveHook for EditorTextMove {
    fn part(&self) -> &'static str {
        "n3"
    }

    fn survey(
        &self,
        conn: &Connection,
        preview: &SplitPreview<'_>,
        counts: &mut SplitCounts,
    ) -> Result<(), AppError> {
        let notes = |anchors: &[Uuid]| {
            let rows = NOTES.read(conn, &anchors.iter().collect::<Vec<_>>())?;
            count(i64::try_from(rows.len()).unwrap_or(i64::MAX))
        };
        counts.notes_moved += notes(preview.moved)?;
        counts.notes_cut += notes(preview.cut)?;
        counts.already_lost += notes(preview.lost)?;
        Ok(())
    }

    fn apply(&self, tx: &Transaction<'_>, change: &TextMove<'_>) -> Result<Value, AppError> {
        let evidence = change.repoint(tx, EVIDENCE)?;
        let notes = change.repoint(tx, NOTES)?;
        let moved: Vec<_> = notes
            .iter()
            .filter(|note| note.moved)
            .map(|note| note.key)
            .collect();
        tx.execute(
            "UPDATE doc_notes SET doc_id = ?1
             WHERE note_id IN (SELECT unhex(value) FROM json_each(?2))",
            params![
                change.destination.doc_id.to_bytes(),
                id_list(&moved.iter().collect::<Vec<_>>())
            ],
        )?;
        let mut log = Log {
            source_doc: change.source.doc_id.0,
            evidence,
            notes,
            narrowed: Vec::new(),
            moved: Vec::new(),
            created: Vec::new(),
        };
        move_dismissals(tx, change, &mut log)?;
        write_log(&log)
    }

    fn undo(&self, tx: &Transaction<'_>, log: &Value) -> Result<(), AppError> {
        let log: Log = read_log(log)?;
        EVIDENCE.restore(tx, &log.evidence)?;
        NOTES.restore(tx, &log.notes)?;
        for note in log.notes.iter().filter(|note| note.moved) {
            tx.prepare_cached("UPDATE doc_notes SET doc_id = ?2 WHERE note_id = ?1")?
                .execute(params![note.key.as_bytes(), log.source_doc.as_bytes()])?;
        }
        // Xóa bản chép trước, để hàng trả về không đụng khóa duy nhất.
        for id in &log.created {
            tx.prepare_cached("DELETE FROM check_dismissals WHERE dismissal_id = ?1")?
                .execute([id.as_bytes()])?;
        }
        for (id, paragraphs) in log.narrowed.iter().chain(&log.moved) {
            tx.prepare_cached(
                "UPDATE check_dismissals SET doc_id = ?2, paragraph_ids = ?3
                 WHERE dismissal_id = ?1",
            )?
            .execute(params![
                id.as_bytes(),
                log.source_doc.as_bytes(),
                paragraphs
            ])?;
        }
        Ok(())
    }
}

/// «Chỗ này» đi theo đoạn, đoạn bị cắt đôi thì có ở cả hai Doc vì không biết điều đó nằm ở nửa nào.
/// «Cả Chương» chép cho cả hai. «Cả Truyện» không đổi.
fn move_dismissals(
    tx: &Transaction<'_>,
    change: &TextMove<'_>,
    log: &mut Log,
) -> Result<(), AppError> {
    let destination = change.destination.doc_id.to_bytes();
    let rows = tx
        .prepare(
            "SELECT dismissal_id, scope_code, paragraph_ids FROM check_dismissals
             WHERE context_id = ?1 AND doc_id = ?2 ORDER BY dismissal_id",
        )?
        .query_map(
            params![
                change.context_id.to_bytes(),
                change.source.doc_id.to_bytes()
            ],
            |row| {
                Ok((
                    Uuid::from_bytes(row.get(0)?),
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                ))
            },
        )?
        .collect::<Result<Vec<_>, _>>()?;
    for (id, scope, stored) in rows {
        let paragraphs: Vec<String> = serde_json::from_str(&stored)
            .map_err(|error| AppError::new("db.integrity").with_detail(error.to_string()))?;
        // Bảng giữ mảng xếp tăng dần, không trùng, nên tập mới cũng phải xếp lại theo ID mới.
        let arrived: BTreeSet<_> = paragraphs
            .iter()
            .filter_map(|paragraph| change.paragraphs.get(paragraph))
            .collect();
        let staying: BTreeSet<_> = paragraphs
            .iter()
            .filter(|paragraph| {
                !change.paragraphs.contains_key(*paragraph)
                    || change.split_paragraph == Some(paragraph.as_str())
            })
            .collect();
        let arrived_json = Value::from_iter(arrived.iter().map(|id| id.as_str())).to_string();
        let staying_json = Value::from_iter(staying.iter().map(|id| id.as_str())).to_string();
        let copies = scope == "doc" || !arrived.is_empty();
        if scope != "doc" && !arrived.is_empty() && staying.is_empty() {
            tx.prepare_cached(
                "UPDATE check_dismissals SET doc_id = ?2, paragraph_ids = ?3
                 WHERE dismissal_id = ?1",
            )?
            .execute(params![id.as_bytes(), destination, arrived_json])?;
            log.moved.push((id, stored));
            continue;
        }
        if copies {
            let copy = Uuid::new_v4();
            let paragraphs = if arrived.is_empty() {
                &stored
            } else {
                &arrived_json
            };
            tx.prepare_cached(
                "INSERT INTO check_dismissals (dismissal_id, context_id, scope_code, doc_id,
                     check_key, paragraph_ids, title, detail, created_utc_ms)
                 SELECT ?2, context_id, scope_code, ?3, check_key, ?4, title, detail, created_utc_ms
                 FROM check_dismissals WHERE dismissal_id = ?1",
            )?
            .execute(params![
                id.as_bytes(),
                copy.as_bytes(),
                destination,
                paragraphs
            ])?;
            log.created.push(copy);
        }
        if !arrived.is_empty() && staying.len() < paragraphs.len() {
            // Tập thu hẹp có thể trùng một điều đã bỏ qua khác ở Doc nguồn: khi đó giữ tập cũ.
            let changed = tx
                .prepare_cached(
                    "UPDATE OR IGNORE check_dismissals SET paragraph_ids = ?2
                     WHERE dismissal_id = ?1",
                )?
                .execute(params![id.as_bytes(), staying_json])?;
            if changed == 1 {
                log.narrowed.push((id, stored));
            }
        }
    }
    Ok(())
}
