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
        let current = opened(&editor, target).revision_id;
        editor
            .ed_doc_save(crate::foundation::n3_editor::EdDocSaveReq {
                op_id: OpId::new(),
                target,
                pane_id: PANE.into(),
                edit_token: editor.acquire_edit_rights(target, PANE).unwrap(),
                expected_rev: current,
                save_kind: crate::foundation::n3_editor::SaveKind::Auto,
                content,
            })
            .unwrap()
            .revision_id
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
