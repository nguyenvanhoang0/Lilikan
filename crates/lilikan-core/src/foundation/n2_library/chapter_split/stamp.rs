//! Dấu của mọi hàng gắn với hai Chương, để biết có gì đổi từ lúc chia.

use rusqlite::{Connection, params};

use crate::{
    common::error::AppError,
    contracts::{profile_merge::MergeSurvey, text_move::TextPlace},
};

/// Bảng không nói lên việc sửa, dời hay gắn thêm: lịch sử cấu trúc, sổ đối tượng, việc tính lại được, và
/// mốc đã lưu. Mốc cũ có thể được dọn; lần viết mới đã hiện ở đầu Doc.
const IGNORED: &str = "'objects', 'chapters', 'docs', 'structure_ops', 'structure_op_items',
     'archive_ops', 'archive_op_items', 'core_events', 'op_item_results', 'review_queue',
     'doc_revisions', 'doc_checkpoints'";

/// Đọc khóa ngoại hiện hành nên bảng thêm sau này, kể cả của mô-đun đang tắt, cũng được xét. Tên Chương
/// và tên Doc không vào dấu (ca 13b), còn loại, ngôn ngữ và vòng đời thì có.
pub(super) fn read(conn: &Connection, places: &[TextPlace; 2]) -> Result<String, AppError> {
    let [first, second] = places;
    let args = params![
        first.chapter_id.to_bytes(),
        second.chapter_id.to_bytes(),
        first.doc_id.to_bytes(),
        second.doc_id.to_bytes(),
    ];
    let mut survey = MergeSurvey::default();
    survey.stamp_rows(
        conn,
        "SELECT c.chapter_id, c.kind_id, c.detached, d.doc_id, d.doc_kind, d.language_tag
         FROM chapters c, docs d WHERE c.chapter_id IN (?1, ?2) AND d.doc_id IN (?3, ?4)
         ORDER BY c.chapter_id, d.doc_id",
        args,
    )?;
    survey.stamp_rows(
        conn,
        "SELECT object_id, lifecycle, presence FROM objects
         WHERE object_id IN (?1, ?2, ?3, ?4) ORDER BY object_id",
        args,
    )?;
    let queries = conn
        .prepare(&format!(
            "WITH keys AS (
                 SELECT DISTINCT s.name, printf('\"%w\" IN (%s)', f.\"from\", CASE f.\"to\"
                     WHEN 'version_id' THEN 'SELECT version_id FROM doc_versions WHERE doc_id IN (?3, ?4)'
                     WHEN 'revision_id' THEN 'SELECT revision_id FROM doc_revisions WHERE doc_id IN (?3, ?4)'
                     WHEN 'anchor_id' THEN 'SELECT anchor_id FROM text_anchors WHERE doc_id IN (?3, ?4)'
                     WHEN 'evidence_id' THEN 'SELECT evidence_id FROM relation_evidence
                                              JOIN text_anchors USING (anchor_id) WHERE doc_id IN (?3, ?4)'
                     ELSE '?1, ?2, ?3, ?4' END) AS test
                 FROM sqlite_schema s JOIN pragma_foreign_key_list(s.name) f
                 WHERE s.type = 'table' AND s.name NOT LIKE 'local!_%' ESCAPE '!'
                   AND s.name NOT IN ({IGNORED})
                   AND f.\"to\" IN ('chapter_id', 'doc_id', 'version_id', 'revision_id', 'anchor_id',
                                  'evidence_id', 'object_id')
             )
             SELECT printf('SELECT * FROM \"%w\" WHERE (%s) AND ?1 IS NOT ?4 AND ?2 IS NOT ?3 ORDER BY %s',
                           linked.name, group_concat(linked.test, ' OR '),
                           (SELECT group_concat(cid + 1, ', ') FROM pragma_table_info(linked.name)))
             FROM (SELECT * FROM keys ORDER BY name, test) AS linked
             GROUP BY linked.name ORDER BY linked.name"
        ))?
        .query_map([], |row| row.get::<_, String>(0))?
        .collect::<Result<Vec<_>, _>>()?;
    for query in queries {
        survey.stamp_rows(conn, &query, args)?;
    }
    Ok(survey.finish()?.1)
}
