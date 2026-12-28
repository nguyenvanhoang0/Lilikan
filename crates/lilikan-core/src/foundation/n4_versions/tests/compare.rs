use serde_json::{Value, json};

use super::*;

// Nghiệm thu P-A08: thêm, bỏ, đổi định dạng, cùng byte và mốc của Doc khác.
#[test]
fn compares_paragraphs_by_id_and_preserves_the_content_schema() {
    let dir = TestDirectory::new();
    let vault = dir.open();
    let editor = Editor::new(dir.open());
    let context_id = context(&vault);
    let target = doc(&editor, context_id);
    let unrelated = doc(&editor, context_id);

    let paragraph = |id, text| {
        json!({
            "type": "paragraph",
            "attrs": { "id": id },
            "content": [{ "type": "text", "text": text }],
        })
    };
    let same = paragraph("same", "Như cũ");
    let removed = paragraph("removed", "Đã bỏ");
    let old = paragraph("changed", "Giữ chữ");
    let added = paragraph("added", "Mới");
    let mut new = old.clone();
    new["content"][0]["marks"] = json!([{ "type": "bold" }]);
    let store = |content| {
        save_content(
            &editor,
            target,
            content,
            crate::foundation::n3_editor::SaveKind::Auto,
        )
    };
    let before = store(json!({"type": "doc", "content": [old, same, removed]}));
    let after_content = json!({"type": "doc", "content": [added, same, new]});
    let after = store(after_content);
    let copy = ver_create(&vault, create_req(&editor, target), 2).unwrap();
    let req = VerCompareReq {
        context_id,
        doc_id: target.doc_id,
        before_revision_id: before,
        after_revision_id: after,
    };

    let response = ver_compare(&vault, req).unwrap();
    assert_eq!(
        response.added,
        [ParagraphChange {
            paragraph_id: Some("added".to_owned()),
            before_position: None,
            after_position: Some(0),
            before: None,
            after: Some(added),
        }]
    );
    assert_eq!(
        response.removed,
        [ParagraphChange {
            paragraph_id: Some("removed".to_owned()),
            before_position: Some(2),
            after_position: None,
            before: Some(removed),
            after: None,
        }]
    );
    assert_eq!(
        response.changed,
        [ParagraphChange {
            paragraph_id: Some("changed".to_owned()),
            before_position: Some(0),
            after_position: Some(2),
            before: Some(old),
            after: Some(new),
        }]
    );
    let schema: Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/sqlite/json/noi_dung.schema.json"
    )))
    .unwrap();
    let validator = jsonschema::validator_for(&schema).unwrap();
    for change in response
        .added
        .iter()
        .chain(&response.removed)
        .chain(&response.changed)
        .chain(&response.moved)
    {
        for node in change.before.iter().chain(&change.after) {
            assert!(validator.is_valid(node));
        }
    }
    // Nghiệm thu P-A76 ca 8: cùng mốc và hai mốc khác nhau dùng chung blob.
    assert_ne!(after, copy.revision_id);
    for revision_id in [after, copy.revision_id] {
        assert_eq!(
            ver_compare(
                &vault,
                VerCompareReq {
                    before_revision_id: after,
                    after_revision_id: revision_id,
                    ..req
                }
            )
            .unwrap(),
            VerCompareRes {
                unchanged: (0..3)
                    .map(|position| ParagraphPair {
                        before_position: position,
                        after_position: position,
                    })
                    .collect(),
                ..VerCompareRes::default()
            }
        );
    }
    assert_eq!(
        ver_compare(
            &vault,
            VerCompareReq {
                after_revision_id: opened(&editor, unrelated).revision_id,
                ..req
            }
        )
        .unwrap_err()
        .code,
        "notfound.object"
    );
}

// Nghiệm thu P-A76 ca 3 (hồi quy A08-B4, xanh trên mã cũ về sửa chữ): đoạn cũ trong bản mẫu được cấp ID ngay khi nạp vào editor.
#[test]
fn review_a08_b4_matches_a_newly_assigned_paragraph_id_by_position() {
    use crate::foundation::n3_editor::SaveKind;

    let dir = TestDirectory::new();
    let vault = dir.open();
    let editor = Editor::new(dir.open());
    let target = doc(&editor, context(&vault));
    let sample: Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../app/src/lib/samples/workspace.json"
    )))
    .unwrap();
    let old = sample["docs"]
        .as_array()
        .unwrap()
        .iter()
        .find(|doc| doc["title"] == "Cầu Bến Gió")
        .unwrap()["content"]
        .clone();
    assert!(old["content"][1]["attrs"]["id"].is_null());
    let before = save_content(&editor, target, old.clone(), SaveKind::Auto);

    let mut new = old.clone();
    new["content"][1]["attrs"] = json!({ "id": Uuid::new_v4() });
    new["content"][1]["content"][0]["text"] = json!("At Wind Wharf, Hạnh heard an oar.");
    let after = save_content(&editor, target, new.clone(), SaveKind::Auto);
    let compare = |after_revision_id| {
        ver_compare(
            &vault,
            VerCompareReq {
                context_id: target.context_id,
                doc_id: target.doc_id,
                before_revision_id: before,
                after_revision_id,
            },
        )
        .unwrap()
    };

    assert_eq!(
        compare(after),
        VerCompareRes {
            unchanged: vec![ParagraphPair {
                before_position: 0,
                after_position: 0
            }],
            changed: vec![ParagraphChange {
                paragraph_id: new["content"][1]["attrs"]["id"].as_str().map(str::to_owned),
                before_position: Some(1),
                after_position: Some(1),
                before: Some(old["content"][1].clone()),
                after: Some(new["content"][1].clone()),
            }],
            ..VerCompareRes::default()
        }
    );

    new["content"].as_array_mut().unwrap().swap(0, 1);
    let reordered = save_content(&editor, target, new.clone(), SaveKind::Auto);
    let diff = compare(reordered);
    assert_eq!(diff.added.len(), 1);
    assert_eq!(diff.added[0].after.as_ref(), Some(&new["content"][0]));
    assert_eq!(diff.removed.len(), 1);
    assert_eq!(diff.removed[0].before.as_ref(), Some(&old["content"][1]));
    assert!(diff.changed.is_empty() && diff.moved.is_empty());
}

// Nghiệm thu P-A76 ca 5–6 (hồi quy A08-Q2, xanh trên mã cũ về dời và sửa): đổi chỗ hai ID giữ nguyên byte đoạn tạo đúng một mục moved.
#[test]
fn review_a08_q2_reports_paragraph_moves_without_content_changes() {
    use crate::foundation::n3_editor::SaveKind;

    let dir = TestDirectory::new();
    let vault = dir.open();
    let editor = Editor::new(dir.open());
    let target = doc(&editor, context(&vault));
    let paragraph = |id| {
        json!({
            "type": "paragraph", "attrs": { "id": id }, "content": [{"type": "text", "text": id}]
        })
    };
    let first = paragraph("p1");
    let second = paragraph("p2");
    let before = save_content(
        &editor,
        target,
        json!({"type":"doc","content":[first,second]}),
        SaveKind::Auto,
    );
    let after = save_content(
        &editor,
        target,
        json!({"type":"doc","content":[second,first]}),
        SaveKind::Auto,
    );
    let compare = |after_revision_id| {
        ver_compare(
            &vault,
            VerCompareReq {
                context_id: target.context_id,
                doc_id: target.doc_id,
                before_revision_id: before,
                after_revision_id,
            },
        )
        .unwrap()
    };
    let res = compare(after);
    assert!(res.added.is_empty() && res.removed.is_empty() && res.changed.is_empty());
    assert_eq!(
        res.moved,
        [ParagraphChange {
            paragraph_id: Some("p2".to_owned()),
            before_position: Some(1),
            after_position: Some(0),
            before: Some(second.clone()),
            after: Some(second.clone()),
        }]
    );
    let wire = serde_json::to_value(&res).unwrap();
    assert!(wire["moved"][0]["after_position"].is_number());

    let mut edited = second;
    edited["content"][0]["text"] = json!("Hải đăng");
    let after_edit = save_content(
        &editor,
        target,
        json!({"type":"doc","content":[edited,first]}),
        SaveKind::Auto,
    );
    let res = compare(after_edit);
    assert_eq!(res.changed, res.moved);
    assert_eq!(res.moved.len(), 1);
    assert_eq!(res.moved[0].after, Some(edited));
}
