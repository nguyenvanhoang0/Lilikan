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
    // `same` ở (1, 1) không thuộc LIS [None, 1, 0] (chọn 0 ở vị trí sau 2) nên nằm ở `moved`.
    assert!(response.unchanged.is_empty());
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
    let all_unchanged = VerCompareRes {
        unchanged: (0..3)
            .map(|position| ParagraphPair {
                before_position: position,
                after_position: position,
            })
            .collect(),
        ..VerCompareRes::default()
    };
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
            all_unchanged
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
            changed: vec![ParagraphChange {
                paragraph_id: new["content"][1]["attrs"]["id"].as_str().map(str::to_owned),
                before_position: Some(1),
                after_position: Some(1),
                before: Some(old["content"][1].clone()),
                after: Some(new["content"][1].clone()),
            }],
            unchanged: vec![ParagraphPair {
                before_position: 0,
                after_position: 0,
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
    assert_eq!(
        diff.unchanged,
        [ParagraphPair {
            before_position: 0,
            after_position: 1,
        }]
    );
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
    assert_eq!(
        res.unchanged,
        [ParagraphPair {
            before_position: 0,
            after_position: 1,
        }]
    );
    let wire = serde_json::to_value(&res).unwrap();
    assert!(wire["moved"][0]["after_position"].is_number());
    assert_eq!(
        wire["unchanged"][0],
        json!({ "before_position": 0, "after_position": 1 })
    );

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
    assert_eq!(
        res.unchanged,
        [ParagraphPair {
            before_position: 0,
            after_position: 1,
        }]
    );
}

fn plain_paragraph(attrs: Option<Value>, text: &str) -> Value {
    let mut node = json!({
        "type": "paragraph",
        "content": [{ "type": "text", "text": text }],
    });
    if let Some(attrs) = attrs {
        node["attrs"] = attrs;
    }
    node
}

// Nghiệm thu P-A76 (ca 1, 2): cấp ID cho đoạn cũ không tính là sửa, giữ nguyên bản nội dung ở changed.
#[test]
fn assigning_ids_leaves_only_edited_paragraph_in_changed() {
    use crate::foundation::n3_editor::SaveKind;

    let dir = TestDirectory::new();
    let vault = dir.open();
    let editor = Editor::new(dir.open());
    let target = doc(&editor, context(&vault));
    let before_doc = json!({
        "type": "doc",
        "content": [
            plain_paragraph(None, "Đoạn 1"),
            plain_paragraph(Some(json!({})), "Đoạn 2"),
            plain_paragraph(Some(json!({ "id": null })), "Đoạn 3 gốc"),
            plain_paragraph(Some(json!({ "id": "keep-4", "textAlign": "center" })), "Đoạn 4"),
            plain_paragraph(Some(json!({ "textAlign": "left" })), "Đoạn 5"),
        ],
    });
    let after_doc = json!({
        "type": "doc",
        "content": [
            plain_paragraph(Some(json!({ "id": "p1" })), "Đoạn 1"),
            plain_paragraph(Some(json!({ "id": "p2" })), "Đoạn 2"),
            plain_paragraph(Some(json!({ "id": "p3" })), "Đoạn 3 đã sửa"),
            plain_paragraph(Some(json!({ "id": "keep-4", "textAlign": "center" })), "Đoạn 4"),
            plain_paragraph(Some(json!({ "id": "p5", "textAlign": "left" })), "Đoạn 5"),
        ],
    });
    let before = save_content(&editor, target, before_doc.clone(), SaveKind::Auto);
    let after = save_content(&editor, target, after_doc.clone(), SaveKind::Auto);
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
    assert!(res.added.is_empty() && res.removed.is_empty() && res.moved.is_empty());
    assert_eq!(
        res.changed,
        [ParagraphChange {
            paragraph_id: Some("p3".to_owned()),
            before_position: Some(2),
            after_position: Some(2),
            before: Some(before_doc["content"][2].clone()),
            after: Some(after_doc["content"][2].clone()),
        }]
    );
    assert_eq!(
        res.unchanged,
        [
            ParagraphPair {
                before_position: 0,
                after_position: 0,
            },
            ParagraphPair {
                before_position: 1,
                after_position: 1,
            },
            ParagraphPair {
                before_position: 3,
                after_position: 3,
            },
            ParagraphPair {
                before_position: 4,
                after_position: 4,
            },
        ]
    );
}

// Nghiệm thu P-A76 (ca 2, 4): khác biệt thật (định dạng, cấp tiêu đề, khóa khác, ID nút con) vẫn vào changed.
#[test]
fn real_differences_and_child_ids_stay_in_changed() {
    let compare = |left: Value, right: Value| {
        compare::compare_paragraphs(
            &json!({ "type": "doc", "content": [left] }),
            &json!({ "type": "doc", "content": [right] }),
        )
    };
    let cases = vec![
        (
            plain_paragraph(Some(json!({ "id": "p1" })), "Chữ"),
            json!({
                "type": "paragraph",
                "attrs": { "id": "p1" },
                "content": [{ "type": "text", "text": "Chữ", "marks": [{ "type": "bold" }] }],
            }),
        ),
        (
            json!({
                "type": "heading",
                "attrs": { "id": "h1", "level": 1 },
                "content": [{ "type": "text", "text": "Tựa" }],
            }),
            json!({
                "type": "heading",
                "attrs": { "id": "h1", "level": 2 },
                "content": [{ "type": "text", "text": "Tựa" }],
            }),
        ),
        (
            plain_paragraph(Some(json!({ "id": "p1" })), "Tựa"),
            json!({
                "type": "heading",
                "attrs": { "id": "p1", "level": 1 },
                "content": [{ "type": "text", "text": "Tựa" }],
            }),
        ),
        (
            plain_paragraph(Some(json!({ "id": "p1", "extra": null })), "Chữ"),
            plain_paragraph(Some(json!({ "id": "p1" })), "Chữ"),
        ),
        (
            json!({
                "type": "paragraph",
                "attrs": null,
                "content": [{ "type": "text", "text": "Chữ" }],
            }),
            plain_paragraph(Some(json!({ "id": "p1" })), "Chữ"),
        ),
        (
            json!({
                "type": "paragraph",
                "attrs": { "id": "p1" },
                "content": [{ "type": "mention", "attrs": { "id": "child-1" } }],
            }),
            json!({
                "type": "paragraph",
                "attrs": { "id": "p1" },
                "content": [{ "type": "mention", "attrs": { "id": "child-2" } }],
            }),
        ),
    ];
    for (left, right) in cases {
        let res = compare(left, right);
        assert_eq!(res.changed.len(), 1);
        assert!(res.unchanged.is_empty());
    }
}

// Nghiệm thu P-A76 (ca 5, 7, 8, 9, 10): đổi chỗ, thêm đầu, cùng nội dung trùng ID, không ID và khối lồng nhau.
#[test]
fn handles_moves_inserts_duplicate_self_compare_no_ids_and_nested_blocks() {
    use crate::foundation::n3_editor::SaveKind;

    let p = |id: &str, text: &str| plain_paragraph(Some(json!({ "id": id })), text);
    // Ca 5: bốn đoạn, đổi chỗ p4 lên đầu; p1, p2, p3 đứng yên.
    let moved = compare::compare_paragraphs(
        &json!({ "type": "doc", "content": [p("p1", "1"), p("p2", "2"), p("p3", "3"), p("p4", "4")] }),
        &json!({ "type": "doc", "content": [p("p4", "4"), p("p1", "1"), p("p2", "2"), p("p3", "3")] }),
    );
    assert_eq!(moved.moved.len(), 1);
    assert_eq!(moved.moved[0].paragraph_id.as_deref(), Some("p4"));
    assert_eq!(
        moved.unchanged,
        [
            ParagraphPair {
                before_position: 0,
                after_position: 1,
            },
            ParagraphPair {
                before_position: 1,
                after_position: 2,
            },
            ParagraphPair {
                before_position: 2,
                after_position: 3,
            },
        ]
    );

    // Ca 7: thêm đầu bài -> các đoạn sau lệch vị trí +1.
    let inserted = compare::compare_paragraphs(
        &json!({ "type": "doc", "content": [p("a", "1"), p("b", "2")] }),
        &json!({ "type": "doc", "content": [p("new", "0"), p("a", "1"), p("b", "2")] }),
    );
    assert_eq!(inserted.added.len(), 1);
    assert_eq!(
        inserted.unchanged,
        [
            ParagraphPair {
                before_position: 0,
                after_position: 1,
            },
            ParagraphPair {
                before_position: 1,
                after_position: 2,
            },
        ]
    );

    // Ca 8: cùng content_key (kể cả có ID trùng) -> bốn nhóm cũ rỗng, unchanged đủ.
    let dir = TestDirectory::new();
    let vault = dir.open();
    let editor = Editor::new(dir.open());
    let target = doc(&editor, context(&vault));
    let dup = json!({ "type": "doc", "content": [p("dup", "1"), p("dup", "2")] });
    let dup_rev = save_content(&editor, target, dup, SaveKind::Auto);
    let dup_copy = ver_create(&vault, create_req(&editor, target), 2).unwrap();
    for after_revision_id in [dup_rev, dup_copy.revision_id] {
        let same = ver_compare(
            &vault,
            VerCompareReq {
                context_id: target.context_id,
                doc_id: target.doc_id,
                before_revision_id: dup_rev,
                after_revision_id,
            },
        )
        .unwrap();
        assert!(same.added.is_empty() && same.removed.is_empty());
        assert!(same.changed.is_empty() && same.moved.is_empty());
        assert_eq!(
            same.unchanged,
            [
                ParagraphPair {
                    before_position: 0,
                    after_position: 0,
                },
                ParagraphPair {
                    before_position: 1,
                    after_position: 1,
                },
            ]
        );
    }

    // Ca 9: cả hai bên đều không có ID -> khớp theo vị trí.
    let no_ids = compare::compare_paragraphs(
        &json!({
            "type": "doc",
            "content": [
                plain_paragraph(None, "Một"),
                plain_paragraph(None, "Hai"),
                plain_paragraph(None, "Ba"),
            ],
        }),
        &json!({
            "type": "doc",
            "content": [
                plain_paragraph(None, "Một"),
                plain_paragraph(None, "Hai!"),
                plain_paragraph(None, "Ba"),
            ],
        }),
    );
    assert_eq!(no_ids.changed.len(), 1);
    assert_eq!(
        no_ids.unchanged,
        [
            ParagraphPair {
                before_position: 0,
                after_position: 0,
            },
            ParagraphPair {
                before_position: 2,
                after_position: 2,
            },
        ]
    );

    // Ca 10: đoạn trong trích dẫn, danh sách và dấu phân cảnh xen giữa.
    let nested_before = json!({
        "type": "doc",
        "content": [
            { "type": "blockquote", "content": [p("q1", "Trích dẫn")] },
            { "type": "horizontalRule" },
            {
                "type": "bulletList",
                "content": [
                    { "type": "listItem", "content": [p("l1", "Mục 1")] },
                    { "type": "listItem", "content": [p("l2", "Mục 2")] },
                ],
            },
        ],
    });
    let nested_after = json!({
        "type": "doc",
        "content": [
            { "type": "blockquote", "content": [p("q1", "Trích dẫn")] },
            { "type": "horizontalRule" },
            {
                "type": "bulletList",
                "content": [
                    { "type": "listItem", "content": [p("l1", "Mục 1 đã sửa")] },
                    { "type": "listItem", "content": [p("l2", "Mục 2")] },
                ],
            },
        ],
    });
    let nested = compare::compare_paragraphs(&nested_before, &nested_after);
    assert_eq!(nested.changed.len(), 1);
    assert_eq!(nested.changed[0].before_position, Some(1));
    assert_eq!(nested.changed[0].after_position, Some(1));
    assert_eq!(
        nested.unchanged,
        [
            ParagraphPair {
                before_position: 0,
                after_position: 0,
            },
            ParagraphPair {
                before_position: 2,
                after_position: 2,
            },
        ]
    );
}

// Nghiệm thu P-A76 (ca 11): 500 cặp ngẫu nhiên hạt cố định giữ đúng Bất biến 3.
#[test]
fn fixed_seed_random_pairs_preserve_partition_invariant() {
    use std::collections::BTreeSet;

    struct Rng(u64);
    impl Rng {
        fn next(&mut self) -> u64 {
            let mut x = self.0;
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            self.0 = x;
            x
        }
        fn below(&mut self, bound: usize) -> usize {
            (self.next() as usize) % bound
        }
    }

    let mut rng = Rng(0xA760_2026_1228_0001);
    for case in 0..500 {
        let count = rng.below(10);
        let mut before_nodes = Vec::with_capacity(count);
        for index in 0..count {
            let id = match rng.below(5) {
                0 => None,
                1 => Some(Value::Null),
                2 if index > 0 => Some(json!(format!("p{}", rng.below(index)))),
                _ => Some(json!(format!("p{index}"))),
            };
            let attrs = match (id, rng.below(3)) {
                (None, 0) => None,
                (None, _) => Some(json!({})),
                (Some(id), 0) => Some(json!({ "id": id, "align": "left" })),
                (Some(id), _) => Some(json!({ "id": id })),
            };
            before_nodes.push(plain_paragraph(attrs, &format!("t{index}")));
        }
        let mut after_nodes = before_nodes.clone();
        // Bớt ngẫu nhiên.
        if !after_nodes.is_empty() && rng.below(2) == 0 {
            let at = rng.below(after_nodes.len());
            after_nodes.remove(at);
        }
        // Sửa chữ, định dạng, thuộc tính hoặc cấp/bỏ/trùng ID.
        for (index, node) in after_nodes.iter_mut().enumerate() {
            if rng.below(3) == 0 {
                node["content"][0]["text"] = json!(format!("e{case}-{index}"));
            }
            if rng.below(5) == 0 {
                node["content"][0]["marks"] = json!([{ "type": "bold" }]);
            }
            match rng.below(4) {
                0 => {
                    node.as_object_mut().unwrap().remove("attrs");
                }
                1 => {
                    let obj = node["attrs"].as_object_mut();
                    if let Some(map) = obj {
                        map.insert("id".to_owned(), json!(format!("new-{case}-{index}")));
                    } else {
                        node["attrs"] = json!({ "id": format!("new-{case}-{index}") });
                    }
                }
                2 if !before_nodes.is_empty() => {
                    node["attrs"] = json!({ "id": format!("p{}", rng.below(before_nodes.len())) });
                }
                _ => {}
            }
        }
        // Thêm ngẫu nhiên.
        if rng.below(2) == 0 {
            let at = rng.below(after_nodes.len() + 1);
            let id = if rng.below(3) == 0 {
                None
            } else {
                Some(json!(format!("add-{case}")))
            };
            after_nodes.insert(
                at,
                plain_paragraph(id.map(|id| json!({ "id": id })), "added"),
            );
        }
        // Đổi chỗ ngẫu nhiên.
        let swaps = rng.below(4);
        for _ in 0..swaps {
            if after_nodes.len() >= 2 {
                let a = rng.below(after_nodes.len());
                let b = rng.below(after_nodes.len());
                after_nodes.swap(a, b);
            }
        }

        let res = compare::compare_paragraphs(
            &json!({ "type": "doc", "content": before_nodes }),
            &json!({ "type": "doc", "content": after_nodes }),
        );
        // unchanged phải xếp tăng dần theo after_position.
        assert!(
            res.unchanged
                .windows(2)
                .all(|pair| pair[0].after_position < pair[1].after_position),
            "case {case}: unchanged not sorted"
        );
        let moved_or_changed_after: BTreeSet<usize> = res
            .moved
            .iter()
            .chain(&res.changed)
            .map(|item| item.after_position.unwrap())
            .collect();
        let moved_or_changed_before: BTreeSet<usize> = res
            .moved
            .iter()
            .chain(&res.changed)
            .map(|item| item.before_position.unwrap())
            .collect();

        let mut seen_after = BTreeSet::new();
        let mut seen_before = BTreeSet::new();
        for item in &res.added {
            assert!(seen_after.insert(item.after_position.unwrap()));
            assert!(item.before_position.is_none());
        }
        for item in &res.removed {
            assert!(seen_before.insert(item.before_position.unwrap()));
            assert!(item.after_position.is_none());
        }
        for pair in &res.unchanged {
            assert!(seen_after.insert(pair.after_position));
            assert!(seen_before.insert(pair.before_position));
        }
        for pos in moved_or_changed_after {
            assert!(seen_after.insert(pos), "case {case}: dup after {pos}");
        }
        for pos in moved_or_changed_before {
            assert!(seen_before.insert(pos), "case {case}: dup before {pos}");
        }
        assert_eq!(seen_after.len(), after_nodes.len(), "case {case}: after");
        assert_eq!(seen_before.len(), before_nodes.len(), "case {case}: before");
    }
}
