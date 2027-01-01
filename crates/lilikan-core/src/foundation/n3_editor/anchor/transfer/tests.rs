// Hợp đồng P-A99: hàm chuyển neo nhận đích là một Doc bất kỳ, kể cả Doc đã có chữ, có neo và trùng ID đoạn.
use serde_json::json;

use super::*;
use crate::{
    common::id::{ContextId, OpId},
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n2_library::{
            LibChapterCreateReq, LibStoryCreateReq, LibStoryGetReq, lib_chapter_create,
            lib_story_create, lib_story_get,
        },
        n3_editor::{anchor::create, write_moved_text},
        n4_versions::read_working_revision,
    },
};

fn paragraph(id: &str, text: &str) -> Value {
    json!({"type": "paragraph", "attrs": {"id": id}, "content": [{"type": "text", "text": text}]})
}

fn write(tx: &Transaction<'_>, target: DocTarget, blocks: &[Value]) -> Uuid {
    let current = read_working_revision(tx, target.context_id, target.doc_id).unwrap();
    let content = json!({"type": "doc", "content": blocks});
    write_moved_text(tx, target, current.revision_id, content, 1).unwrap()
}

fn chapter(vault: &Vault) -> DocTarget {
    let story_id = lib_story_create(vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
        .unwrap()
        .story_id;
    let context_id: ContextId = lib_story_get(vault, LibStoryGetReq { story_id })
        .unwrap()
        .context_id;
    let req = LibChapterCreateReq {
        op_id: OpId::new(),
        story_id,
        volume_id: None,
        context_id: None,
    };
    DocTarget {
        context_id,
        doc_id: lib_chapter_create(vault, req, 1).unwrap().doc_id,
    }
}

// Chuyển «trăng lên» từ giữa đoạn p2 của nguồn vào giữa đoạn p1 của một Doc đã có chữ và neo.
#[test]
fn moves_anchors_into_a_doc_that_already_has_text_and_the_same_paragraph_id() {
    let directory = std::env::temp_dir().join(format!("lilikan-n3-{}", Uuid::new_v4()));
    std::fs::create_dir(&directory).unwrap();
    let vault = Vault::open(&directory).unwrap();
    let source = chapter(&vault);
    let blocks = [
        paragraph("p1", "Hạnh chờ."),
        paragraph("p2", "Đêm ấy trăng lên muộn."),
        paragraph("p3", "Ghe về."),
    ];
    vault
        .write(DbFile::Workspace, |tx| {
            let revision = write(tx, source, &blocks);
            // Doc đích cùng ngữ cảnh: một bản thảo đã có chữ.
            let destination = DocTarget {
                doc_id: crate::foundation::n3_editor::create_doc(
                    tx,
                    crate::foundation::n3_editor::EdDocCreateReq {
                        op_id: OpId::new(),
                        context_id: source.context_id,
                        volume_id: None,
                        title: "Nháp".into(),
                        doc_kind: crate::foundation::n3_editor::DocKind::Prose,
                        language_tag: "vi".into(),
                    },
                )?
                .doc_id,
                ..source
            };
            let old = write(tx, destination, &[paragraph("p1", "Bến vắng, gió.")]);
            let anchor = |target, revision_id, id: &str, from, to| {
                let at = |offset| Boundary {
                    paragraph_id: id.into(),
                    offset,
                };
                let range = AnchorRange {
                    revision_id,
                    start: at(from),
                    end: at(to),
                };
                create(tx, target, "name", "m02_wiki", &range, 1)
            };
            let kept = anchor(destination, old, "p1", 0, 3)?;
            let inside = anchor(source, revision, "p2", 7, 12)?;
            let enters = anchor(source, revision, "p2", 0, 12)?;
            let leaves = anchor(source, revision, "p2", 13, 22)?;
            let after = anchor(source, revision, "p2", 17, 22)?;
            let segments = [MovedText {
                source_paragraph_id: "p2".into(),
                from: 7,
                to: 16,
                paragraph_id: "p1".into(),
                at: 10,
            }];
            let content = json!({"type": "doc", "content": blocks});
            let planned = plan(tx, source, &content, &segments, &[])?;
            let source_revision = write(
                tx,
                source,
                &[
                    blocks[0].clone(),
                    paragraph("p2", "Đêm ấy  muộn."),
                    blocks[2].clone(),
                ],
            );
            let destination_revision = write(
                tx,
                destination,
                &[paragraph("p1", "Bến vắng, trăng lêngió.")],
            );
            let result = transfer(
                tx,
                (source, source_revision),
                (destination, destination_revision),
                &planned,
                &|_, _| false,
                2,
            )?;
            let moved: BTreeMap<_, _> = result.moved.iter().map(|m| (m.from, m.to)).collect();
            assert_eq!(moved.len(), 2);
            let place = |id: Uuid| {
                let binding = read_current(tx, id).unwrap().unwrap();
                (
                    binding.target.doc_id,
                    binding.range.start.offset,
                    binding.range.end.offset,
                    binding.boundary_excerpt.unwrap(),
                )
            };
            let there = destination.doc_id;
            assert_eq!(place(moved[&inside]), (there, 10, 15, "trăng".into()));
            // Đầu ở trong vùng, cuối vượt ra: rút về cuối vùng.
            assert_eq!(place(moved[&leaves]), (there, 16, 19, "lên".into()));
            // Đầu đứng trước vùng: ở lại, rút về đầu vùng.
            assert_eq!(place(enters), (source.doc_id, 0, 7, "Đêm ấy ".into()));
            assert_eq!(place(after).0, source.doc_id);
            assert_eq!(place(kept), (there, 0, 3, "Bến".into()));
            assert_eq!(read_current(tx, inside)?, None);

            undo_transfer(tx, &result.moved, &result.cut, &result.previous)?;
            assert_eq!(place(inside), (source.doc_id, 7, 12, "trăng".into()));
            assert_eq!(place(enters).2, 12);
            let left: i64 = tx.query_row("SELECT count(*) FROM text_anchors", [], |r| r.get(0))?;
            assert_eq!(left, 5);
            Ok(())
        })
        .unwrap();
    // Giải phóng kết nối trước khi xóa thư mục trên Windows.
    drop(vault);
    std::fs::remove_dir_all(&directory).unwrap();
}
