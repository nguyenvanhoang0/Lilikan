//! Ghi chú tại Chương đi theo đoạn được nhắc tới khi chữ sang Chương khác (P-A99).

use rusqlite::{Connection, Transaction, params};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::{
    common::error::AppError,
    contracts::text_move::{
        AnchorColumn, OldReference, SplitCounts, SplitPreview, TextMove, TextMoveHook, count,
        read_log, write_log,
    },
};

pub(in crate::foundation) struct ChapterNotesTextMove;

const NOTES: AnchorColumn = AnchorColumn {
    table: "chapter_notes",
    key: "note_id",
    anchor: "anchor_id",
    binding: Some("binding_no"),
};

#[derive(Serialize, Deserialize)]
struct Log {
    source_chapter: Uuid,
    notes: Vec<OldReference>,
}

fn set_chapter(tx: &Transaction<'_>, note: Uuid, chapter: [u8; 16]) -> Result<(), AppError> {
    tx.prepare_cached("UPDATE chapter_notes SET chapter_id = ?2 WHERE note_id = ?1")?
        .execute(params![note.as_bytes(), chapter])?;
    Ok(())
}

impl TextMoveHook for ChapterNotesTextMove {
    fn part(&self) -> &'static str {
        "n1"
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

    // `doc_id`, `revision_id` là bản tác giả ghi đã gửi, vẫn là mốc của Chương đầu nên giữ nguyên.
    fn apply(&self, tx: &Transaction<'_>, change: &TextMove<'_>) -> Result<Value, AppError> {
        let notes = change.repoint(tx, NOTES)?;
        for note in notes.iter().filter(|note| note.moved) {
            set_chapter(tx, note.key, change.destination.chapter_id.to_bytes())?;
        }
        write_log(&Log {
            source_chapter: change.source.chapter_id.0,
            notes,
        })
    }

    fn undo(&self, tx: &Transaction<'_>, log: &Value) -> Result<(), AppError> {
        let log: Log = read_log(log)?;
        NOTES.restore(tx, &log.notes)?;
        for note in log.notes.iter().filter(|note| note.moved) {
            set_chapter(tx, note.key, log.source_chapter.into_bytes())?;
        }
        Ok(())
    }
}
