//! Bản ghi Doc và căn cứ giới hạn theo ngữ cảnh của ảnh chụp.

use std::collections::BTreeSet;

use rusqlite::Connection;
use uuid::Uuid;

use super::{
    DOCUMENTS, HistoryPolicy, REFERENCES, Snapshot,
    sql::{records_in, uuid_list},
};
use crate::common::error::AppError;

pub(super) fn collect_documents(
    conn: &Connection,
    docs: &BTreeSet<Uuid>,
    scopes: &BTreeSet<Uuid>,
    history: HistoryPolicy,
    snapshot: &mut Snapshot,
) -> Result<(), AppError> {
    let keys = uuid_list(docs);
    let context_scopes = uuid_list(scopes);
    let write_order = crate::foundation::n4_versions::revision_write_order(conn)?;
    let revisions = format!("SELECT revision_id AS id, doc_id,version_id,context_id,content_key,parent_revision_id,
                                  save_kind,is_content_write,saved_utc_ms,{write_order} AS write_seq
                            FROM doc_revisions WHERE doc_id IN ids AND context_id IN visible ORDER BY revision_id");
    for (kind, select) in [
        ("doc", "SELECT d.doc_id AS id, o.owner_scope_id, d.title, d.doc_kind, d.language_tag, d.count_rule,
                         d.format_set_id, d.created_utc_ms, d.updated_utc_ms
                 FROM docs d JOIN objects o ON o.object_id=d.doc_id WHERE d.doc_id IN ids ORDER BY d.doc_id"),
        ("doc_placement", "SELECT * FROM doc_placements WHERE doc_id IN ids AND context_id IN visible ORDER BY context_id,doc_id"),
        ("doc_origin", "SELECT * FROM doc_origins WHERE doc_id IN ids ORDER BY doc_id"),
        ("chapter_doc", "SELECT context_id, chapter_id, doc_id, role_code AS role, position AS sort FROM chapter_docs
                         WHERE doc_id IN ids AND context_id IN visible ORDER BY context_id, chapter_id, doc_id"),
        ("doc_version", "SELECT version_id AS id, doc_id, version_no, label, source_revision_id, created_utc_ms
                         FROM doc_versions WHERE doc_id IN ids ORDER BY version_id"),
        ("doc_head", "SELECT * FROM doc_heads WHERE doc_id IN ids AND context_id IN visible ORDER BY doc_id,context_id"),
        ("doc_version_tip", "SELECT * FROM doc_version_tips WHERE doc_id IN ids AND context_id IN visible ORDER BY doc_id,context_id,version_id"),
        ("doc_revision", revisions.as_str()),
        ("doc_checkpoint", "SELECT * FROM doc_checkpoints WHERE revision_id IN
               (SELECT revision_id FROM doc_revisions WHERE doc_id IN ids AND context_id IN visible) ORDER BY checkpoint_id"),
        ("doc_pin", "SELECT p.* FROM doc_pins p JOIN doc_revisions r USING (revision_id) WHERE r.doc_id IN ids AND r.context_id IN visible
                     ORDER BY revision_id, reason_code, reason_ref"),
    ] {
        snapshot.append(DOCUMENTS, records_in(conn, kind, select, &keys, &context_scopes)?);
    }
    for (kind, select) in [
        ("format_role_set", "SELECT * FROM format_role_sets WHERE set_id IN
                            (SELECT format_set_id FROM docs WHERE doc_id IN ids) ORDER BY set_id"),
        ("format_role_rule", "SELECT * FROM format_role_rules WHERE set_id IN
                             (SELECT format_set_id FROM docs WHERE doc_id IN ids) ORDER BY set_id,rule_no"),
        ("text_anchor", "SELECT * FROM text_anchors WHERE doc_id IN ids AND context_id IN visible ORDER BY anchor_id"),
        ("anchor_revision", "SELECT r.* FROM anchor_revisions r JOIN text_anchors a USING(anchor_id)
                             WHERE a.doc_id IN ids AND a.context_id IN visible ORDER BY anchor_id,binding_no"),
        ("doc_note", "SELECT * FROM doc_notes WHERE doc_id IN ids AND context_id IN visible ORDER BY note_id"),
        // Dòng của cả Truyện không có Doc, chỉ đi theo ngữ cảnh.
        ("check_dismissal", "SELECT * FROM check_dismissals WHERE context_id IN visible
                             AND (doc_id IS NULL OR doc_id IN ids) ORDER BY dismissal_id"),
        ("relation_evidence", "SELECT e.* FROM relation_evidence e JOIN text_anchors a USING(anchor_id)
                               WHERE a.doc_id IN ids AND a.context_id IN visible AND e.context_id IN visible
                               ORDER BY evidence_id"),
    ] {
        snapshot.append(REFERENCES, records_in(conn, kind, select, &keys, &context_scopes)?);
    }
    if let Some(records) = snapshot.groups.get_mut(DOCUMENTS) {
        if history == HistoryPolicy::Automatic {
            let protected = retained_revision_ids(conn)?;
            records.retain(|record| {
                record["kind"] != "doc_revision"
                    || record["save_kind"] != "auto"
                    || record["id"]
                        .as_str()
                        .and_then(|id| Uuid::parse_str(id).ok())
                        .is_some_and(|id| protected.contains(&id))
            });
        }
        snapshot.content_keys.extend(
            records
                .iter()
                .filter(|record| record["kind"] == "doc_revision")
                .filter_map(|record| record["content_key"].as_str().map(str::to_owned)),
        );
    }
    Ok(())
}

// Mốc phiên có checkpoint đi cùng. FK hiện hành bảo vệ tip, đầu, nguồn phiên bản,
// ghim, điểm rẽ, neo và mốc nghiệp vụ, kể cả tham chiếu của mô-đun đang tắt.
fn retained_revision_ids(conn: &Connection) -> Result<BTreeSet<Uuid>, AppError> {
    let mut sources = conn.prepare(
        r#"SELECT DISTINCT printf('SELECT "%w" FROM "%w" WHERE "%w" IS NOT NULL',
                                fk."from", tab.name, fk."from")
         FROM sqlite_schema tab JOIN pragma_foreign_key_list(tab.name) fk
         WHERE tab.type='table' AND fk."table"='doc_revisions' AND fk."to"='revision_id'"#,
    )?;
    let mut protected = BTreeSet::new();
    for sql in sources.query_map([], |row| row.get::<_, String>(0))? {
        let mut rows = conn.prepare(&sql?)?;
        for id in rows.query_map([], |row| row.get::<_, [u8; 16]>(0))? {
            protected.insert(Uuid::from_bytes(id?));
        }
    }
    Ok(protected)
}
