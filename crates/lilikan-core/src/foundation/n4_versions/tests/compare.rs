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
    assert_eq!(response.added, [added]);
    assert_eq!(response.removed, [removed]);
    assert_eq!(
        response.changed,
        [ParagraphChange {
            before: old,
            after: new
        }]
    );
    let schema: Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/sqlite/json/noi_dung.schema.json"
    )))
    .unwrap();
    let validator = jsonschema::validator_for(&schema).unwrap();
    for node in response.added.iter().chain(&response.removed).chain(
        response
            .changed
            .iter()
            .flat_map(|change| [&change.before, &change.after]),
    ) {
        assert!(validator.is_valid(node));
    }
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
            VerCompareRes::default()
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

// Hồi quy A08-B4: đoạn cũ trong bản mẫu được cấp ID ngay khi nạp vào editor.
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
            added: vec![],
            removed: vec![],
            changed: vec![ParagraphChange {
                before: old["content"][1].clone(),
                after: new["content"][1].clone(),
            }],
        }
    );

    new["content"].as_array_mut().unwrap().swap(0, 1);
    let reordered = save_content(&editor, target, new.clone(), SaveKind::Auto);
    let diff = compare(reordered);
    assert_eq!(diff.added, [new["content"][0].clone()]);
    assert_eq!(diff.removed, [old["content"][1].clone()]);
    assert!(diff.changed.is_empty());
}

// Kiểm A08-Q2: đổi chỗ hai ID giữ nguyên byte đoạn tạo đúng một mục moved.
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
    let res = ver_compare(
        &vault,
        VerCompareReq {
            context_id: target.context_id,
            doc_id: target.doc_id,
            before_revision_id: before,
            after_revision_id: after,
        },
    )
    .unwrap();
    assert!(res.added.is_empty() && res.removed.is_empty() && res.changed.is_empty());
    let wire = serde_json::to_value(res).unwrap();
    let moved = wire["moved"].as_array().expect("missing moved group");
    assert_eq!(moved.len(), 1);
    assert_ne!(moved[0]["before_position"], moved[0]["after_position"]);
    assert!(matches!(
        moved[0]["paragraph_id"].as_str(),
        Some("p1" | "p2")
    ));
}
