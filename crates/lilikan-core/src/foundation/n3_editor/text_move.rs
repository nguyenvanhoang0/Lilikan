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
    /// Điều bỏ qua đổi tập đoạn ở Doc nguồn hoặc đã sang hẳn Doc đích.
    dismissals: Vec<OldDismissal>,
    created: Vec<Uuid>,
}

/// Điều bỏ qua trước lượt chuyển, đủ để trả lại nguyên hàng.
#[derive(Serialize, Deserialize)]
struct OldDismissal {
    id: Uuid,
    key: String,
    paragraph_ids: String,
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
            dismissals: Vec::new(),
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
        for old in &log.dismissals {
            tx.prepare_cached(
                "UPDATE check_dismissals SET doc_id = ?2, check_key = ?3, paragraph_ids = ?4
                 WHERE dismissal_id = ?1",
            )?
            .execute(params![
                old.id.as_bytes(),
                log.source_doc.as_bytes(),
                old.key,
                old.paragraph_ids
            ])?;
        }
        Ok(())
    }
}

/// ID đoạn mà giao diện đặt trong khóa của câu dài, đoạn dài và mở đầu lặp (`writing-checks/checks.ts`):
/// `sentence:<đoạn>:…`, `paragraph:<đoạn>`, `start:<đoạn>:…`. Các điều này không kèm tập đoạn.
fn split_key(key: &str) -> Option<(&str, &str, &str)> {
    let (kind, rest) = key.split_once(':')?;
    if !matches!(kind, "sentence" | "paragraph" | "start") {
        return None;
    }
    let end = rest.find(':').unwrap_or(rest.len());
    let (paragraph, tail) = rest.split_at(end);
    Some((kind, paragraph, tail))
}

/// Một điều bỏ qua có chỗ ở cả hai Doc.
struct Shared {
    old: OldDismissal,
    arrived_key: String,
    arrived: String,
    /// Tập đoạn còn ở Doc nguồn, khi khác tập cũ.
    narrowed: Option<String>,
}

/// «Chỗ này» đi theo đoạn, đoạn bị cắt đôi thì có ở cả hai Doc vì không biết điều đó nằm ở nửa nào.
/// «Cả Chương» chép cho cả hai. «Cả Truyện» không đổi. Hai điều thành một ở Doc đích thì giữ một dòng.
fn move_dismissals(
    tx: &Transaction<'_>,
    change: &TextMove<'_>,
    log: &mut Log,
) -> Result<(), AppError> {
    let destination = change.destination.doc_id.to_bytes();
    let rows = tx
        .prepare(
            "SELECT dismissal_id, scope_code, check_key, paragraph_ids FROM check_dismissals
             WHERE context_id = ?1 AND doc_id = ?2 ORDER BY dismissal_id",
        )?
        .query_map(
            params![
                change.context_id.to_bytes(),
                change.source.doc_id.to_bytes()
            ],
            |row| {
                let old = OldDismissal {
                    id: Uuid::from_bytes(row.get(0)?),
                    key: row.get(2)?,
                    paragraph_ids: row.get(3)?,
                };
                Ok((old, row.get::<_, String>(1)? == "doc"))
            },
        )?
        .collect::<Result<Vec<_>, _>>()?;
    let mut shared = Vec::new();
    for (old, is_whole_doc) in rows {
        let paragraphs: Vec<String> = serde_json::from_str(&old.paragraph_ids)
            .map_err(|error| AppError::new("db.integrity").with_detail(error.to_string()))?;
        let keyed = split_key(&old.key);
        let places: Vec<&str> = match keyed {
            Some((_, paragraph, _)) if paragraphs.is_empty() => vec![paragraph],
            _ => paragraphs.iter().map(String::as_str).collect(),
        };
        let arrives = places.iter().any(|id| change.paragraphs.contains_key(*id));
        let stays =
            |id: &str| !change.paragraphs.contains_key(id) || change.split_paragraph == Some(id);
        if !arrives && !is_whole_doc {
            continue;
        }
        let arrived_key = match keyed {
            Some((kind, paragraph, tail)) => match change.paragraphs.get(paragraph) {
                Some(new) => format!("{kind}:{new}{tail}"),
                None => old.key.clone(),
            },
            None => old.key.clone(),
        };
        // Bảng giữ mảng xếp tăng dần, không trùng, nên tập mới cũng phải xếp lại theo ID mới.
        let arrived: BTreeSet<_> = paragraphs
            .iter()
            .filter_map(|id| change.paragraphs.get(id))
            .collect();
        let arrived = Value::from_iter(arrived.into_iter().map(String::as_str)).to_string();
        if !is_whole_doc && !places.iter().any(|id| stays(id)) {
            let moved = tx
                .prepare_cached(
                    "UPDATE OR IGNORE check_dismissals
                     SET doc_id = ?2, check_key = ?3, paragraph_ids = ?4 WHERE dismissal_id = ?1",
                )?
                .execute(params![
                    old.id.as_bytes(),
                    destination,
                    arrived_key,
                    arrived
                ])?;
            if moved == 1 {
                log.dismissals.push(old);
            }
            continue;
        }
        let staying: Vec<_> = paragraphs
            .iter()
            .map(String::as_str)
            .filter(|id| stays(id))
            .collect();
        let narrowed =
            (staying.len() < paragraphs.len()).then(|| Value::from_iter(staying).to_string());
        shared.push(Shared {
            old,
            arrived_key,
            arrived,
            narrowed,
        });
    }
    // Chép sau khi mọi điều sang hẳn đã có chỗ, để bản chép nhường chứ không chiếm khóa duy nhất của chúng.
    for Shared {
        old,
        arrived_key,
        arrived,
        narrowed,
    } in shared
    {
        let copy = Uuid::new_v4();
        let copied = tx
            .prepare_cached(
                "INSERT INTO check_dismissals (dismissal_id, context_id, scope_code, doc_id,
                     check_key, paragraph_ids, title, detail, created_utc_ms)
                 SELECT ?2, context_id, scope_code, ?3, ?4, ?5, title, detail, created_utc_ms
                 FROM check_dismissals WHERE dismissal_id = ?1
                 ON CONFLICT DO NOTHING",
            )?
            .execute(params![
                old.id.as_bytes(),
                copy.as_bytes(),
                destination,
                arrived_key,
                arrived
            ])?;
        if copied == 1 {
            log.created.push(copy);
        }
        if let Some(narrowed) = narrowed {
            // Tập thu hẹp có thể trùng một điều đã bỏ qua khác ở Doc nguồn: khi đó giữ tập cũ.
            let changed = tx
                .prepare_cached(
                    "UPDATE OR IGNORE check_dismissals SET paragraph_ids = ?2
                     WHERE dismissal_id = ?1",
                )?
                .execute(params![old.id.as_bytes(), narrowed])?;
            if changed == 1 {
                log.dismissals.push(old);
            }
        }
    }
    Ok(())
}
