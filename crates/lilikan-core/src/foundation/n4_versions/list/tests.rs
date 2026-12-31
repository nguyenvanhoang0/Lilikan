use super::*;
use crate::foundation::{
    n3_editor::Editor,
    n4_versions::tests::{TestDirectory, context, doc},
};

// Nghiệm thu P-E95, ca 12: hai câu đọc mốc tra theo Doc, không quét mốc của cả Truyện qua chỉ mục ngữ cảnh.
#[test]
fn history_queries_look_up_revisions_by_doc() {
    let dir = TestDirectory::new();
    let vault = dir.open();
    let target = doc(&Editor::new(dir.open()), context(&vault));
    vault
        .read(DbFile::Workspace, |conn| {
            let write_order = crate::foundation::n4_versions::revision_write_order(conn)?;
            for query in [revisions_query(write_order), CHECKPOINTS_QUERY.to_owned()] {
                let plan: Vec<String> = conn
                    .prepare(&format!("EXPLAIN QUERY PLAN {}", history_sql(&query)))?
                    .query_map(
                        params![
                            target.context_id.to_bytes(),
                            target.doc_id.to_bytes(),
                            target.context_id.to_bytes()
                        ],
                        |row| row.get(3),
                    )?
                    .collect::<Result<_, _>>()?;
                let plan = plan.join("\n");
                assert!(!plan.contains("ix_doc_revisions_context"), "{plan}");
                assert!(!plan.contains("SCAN r"), "{plan}");
                assert!(plan.contains("doc_id=? AND version_id=?"), "{plan}");
            }
            Ok(())
        })
        .unwrap();
}

#[derive(Deserialize)]
struct LastDaySample {
    now: UtcMs,
    list: VerListRes,
}

// Nghiệm thu P-E95: tệp mẫu chung với bộ lệnh mẫu của giao diện, để hai bên trả cùng hình dạng và cùng mốc.
#[test]
fn last_day_matches_the_sample_shared_with_the_app() {
    let LastDaySample { now, list } = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../app/tests/fixtures/versions-last-day.json"
    )))
    .unwrap();
    let day = last_day(&list.versions, &list.revisions, &list.checkpoints, now).unwrap();
    assert_eq!(day, list.last_day);
}
