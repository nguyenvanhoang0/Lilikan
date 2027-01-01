//! M2 chuyển liên kết tên và trích đoạn theo chữ khi bài được chia (P-A99).

use rusqlite::{Connection, Transaction, params};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use super::OWNER_PART;
use crate::{
    common::error::AppError,
    contracts::text_move::{
        AnchorColumn, OldReference, SplitCounts, SplitPreview, TextMove, TextMoveHook, count,
        read_log, write_log,
    },
};

/// Điểm nối của M2, chạy cả khi Wiki tắt.
pub struct WikiTextMove;

const LINKS: AnchorColumn = AnchorColumn {
    table: "wiki_text_links",
    key: "link_id",
    anchor: "anchor_id",
    binding: Some("binding_no"),
};
const CITATIONS: AnchorColumn = AnchorColumn {
    table: "wiki_citations",
    key: "citation_id",
    anchor: "anchor_id",
    binding: Some("binding_no"),
};
// Neo của bảng này nằm ở nội dung của ý, không ở Chương. Vẫn đổi theo để hàm chuyển neo dùng lại được.
const ADOPTIONS: AnchorColumn = AnchorColumn {
    table: "wiki_adoptions",
    key: "adoption_id",
    anchor: "source_anchor_id",
    binding: None,
};

#[derive(Serialize, Deserialize)]
struct Log {
    links: Vec<OldReference>,
    citations: Vec<OldReference>,
    adoptions: Vec<OldReference>,
    /// Trích đoạn đổi `doc_id`, kèm Doc cũ.
    citation_docs: Vec<(Uuid, Uuid)>,
    /// Doc nhận bản chép dấu «để sau», «bỏ qua».
    marked_doc: Uuid,
}

impl TextMoveHook for WikiTextMove {
    fn part(&self) -> &'static str {
        OWNER_PART
    }

    fn survey(
        &self,
        conn: &Connection,
        preview: &SplitPreview<'_>,
        counts: &mut SplitCounts,
    ) -> Result<(), AppError> {
        let links = |anchors: &[Uuid]| {
            let ids: Vec<_> = anchors.iter().collect();
            let rows = LINKS.read(conn, &ids)?.len() + CITATIONS.read(conn, &ids)?.len();
            count(i64::try_from(rows).unwrap_or(i64::MAX))
        };
        counts.links_moved += links(preview.moved)?;
        counts.links_cut += links(preview.cut)?;
        counts.already_lost += links(preview.lost)?;
        Ok(())
    }

    fn apply(&self, tx: &Transaction<'_>, change: &TextMove<'_>) -> Result<Value, AppError> {
        let citations = change.repoint(tx, CITATIONS)?;
        let mut citation_docs = Vec::new();
        for citation in citations.iter().filter(|citation| citation.moved) {
            let moved = tx
                .prepare_cached(
                    "UPDATE wiki_citations SET doc_id = ?2 WHERE citation_id = ?1 AND doc_id = ?3",
                )?
                .execute(params![
                    citation.key.as_bytes(),
                    change.destination.doc_id.to_bytes(),
                    change.source.doc_id.to_bytes(),
                ])?;
            if moved == 1 {
                citation_docs.push((citation.key, change.source.doc_id.0));
            }
        }
        let log = Log {
            links: change.repoint(tx, LINKS)?,
            citations,
            adoptions: change.repoint(tx, ADOPTIONS)?,
            citation_docs,
            marked_doc: change.destination.doc_id.0,
        };
        // Tên đã để sau hay bỏ qua có thể nằm ở nửa nào cũng được, nên cả hai Doc cùng giữ dấu.
        tx.execute(
            "INSERT OR IGNORE INTO wiki_suggestion_marks
                 (context_id, doc_id, suggestion_key, mark, until_utc_ms)
             SELECT context_id, ?3, suggestion_key, mark, until_utc_ms
             FROM wiki_suggestion_marks WHERE context_id = ?1 AND doc_id = ?2",
            params![
                change.context_id.to_bytes(),
                change.source.doc_id.to_bytes(),
                change.destination.doc_id.to_bytes(),
            ],
        )?;
        write_log(&log)
    }

    // Doc đích của lượt chia là Doc mới, nên mọi dấu ở đó là bản chép.
    fn undo(&self, tx: &Transaction<'_>, log: &Value) -> Result<(), AppError> {
        let log: Log = read_log(log)?;
        LINKS.restore(tx, &log.links)?;
        CITATIONS.restore(tx, &log.citations)?;
        ADOPTIONS.restore(tx, &log.adoptions)?;
        for (citation, doc) in log.citation_docs {
            tx.prepare_cached("UPDATE wiki_citations SET doc_id = ?2 WHERE citation_id = ?1")?
                .execute(params![citation.as_bytes(), doc.as_bytes()])?;
        }
        tx.execute(
            "DELETE FROM wiki_suggestion_marks WHERE doc_id = ?1",
            [log.marked_doc.as_bytes()],
        )?;
        Ok(())
    }
}
