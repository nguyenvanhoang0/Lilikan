//! Nghiệm thu P-A76: kiểm các cặp vị trí ngay sau bước khớp đoạn.

use super::*;
use serde_json::json;

fn paragraph(id: Option<&str>, text: &str) -> Value {
    let mut node = json!({"type": "paragraph", "content": [{"type": "text", "text": text}]});
    if let Some(id) = id {
        node["attrs"] = json!({"id": id});
    }
    node
}

fn compare(before: &[Value], after: &[Value]) -> VerCompareRes {
    compare_paragraphs(
        &json!({"type":"doc","content":before}),
        &json!({"type":"doc","content":after}),
    )
}

fn unchanged(result: &VerCompareRes) -> Vec<(usize, usize)> {
    let wire = serde_json::to_value(result).unwrap();
    wire["unchanged"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|p| {
            assert_eq!(p.as_object().unwrap().len(), 2);
            (
                serde_json::from_value(p["before_position"].clone()).unwrap(),
                serde_json::from_value(p["after_position"].clone()).unwrap(),
            )
        })
        .collect()
}

// Nghiệm thu P-A76 ca 1 và 3: chỉ câu thứ ba đổi, giữ cả hai nút gốc.
#[test]
fn assigning_ids_keeps_only_the_real_edit() {
    let before = ["Một", "Hai", "Ba", "Bốn"].map(|text| paragraph(None, text));
    let after = ["Một", "Hai", "Ba!", "Bốn"].map(|text| paragraph(Some(text), text));
    let result = compare(&before, &after);
    assert_eq!(result.changed.len(), 1);
    let change = &result.changed[0];
    assert_eq!(
        (change.before_position, change.after_position),
        (Some(2), Some(2))
    );
    assert_eq!(change.before.as_ref(), Some(&before[2]));
    assert_eq!(change.after.as_ref(), Some(&after[2]));
    assert_eq!(unchanged(&result), [(0, 0), (1, 1), (3, 3)]);
}

// Nghiệm thu P-A76 ca 2: phân biệt thuộc tính của đoạn và của nút con.
#[test]
fn only_the_paragraph_id_is_ignored() {
    let mut before = ["A", "B", "C", "D"].map(|text| paragraph(None, text));
    before[1]["attrs"] = json!({});
    before[2]["attrs"] = json!({"id":null});
    before[3]["content"][0]["attrs"] = json!({"id":"child"});
    let mut after = ["A", "B", "C", "D"].map(|text| paragraph(Some(text), text));
    after[3]["content"][0]["attrs"] = json!({"id":"other"});
    for result in [compare(&before, &after), compare(&after, &before)] {
        assert_eq!(result.changed.len(), 1);
        assert_eq!(result.changed[0].after_position, Some(3));
        assert_eq!(unchanged(&result), [(0, 0), (1, 1), (2, 2)]);
    }
}

// Nghiệm thu P-A76 ca 4: hồi quy, xanh trên mã cũ.
#[test]
fn bold_and_heading_level_are_changes() {
    let before = [
        paragraph(Some("a"), "Chữ"),
        json!({"type":"heading","attrs":{"level":1,"id":"b"}}),
    ];
    let mut after = before.clone();
    after[0]["content"][0]["marks"] = json!([{"type":"bold"}]);
    after[1]["attrs"]["level"] = json!(2);
    let result = compare(&before, &after);
    assert_eq!(result.changed.len(), 2);
    assert!(unchanged(&result).is_empty());
}

// Nghiệm thu P-A76 ca 5: chỉ đoạn thuộc dãy tăng chung nằm trong unchanged.
#[test]
fn swapped_paragraphs_keep_only_the_stationary_pair() {
    let before = ["a", "b", "c"].map(|id| paragraph(Some(id), id));
    let mut after = before.clone();
    after.swap(0, 1);
    let result = compare(&before, &after);
    assert_eq!(result.moved.len(), 1);
    assert_eq!(result.moved[0].before_position, Some(1));
    assert!(result.changed.is_empty());
    assert_eq!(unchanged(&result), [(0, 1), (2, 2)]);
}

// Nghiệm thu P-A76 ca 7: vị trí lệch sau khi chèn ở đầu.
#[test]
fn insertion_shifts_unchanged_positions() {
    let after = ["a", "b", "c"].map(|id| paragraph(Some(id), id));
    let result = compare(&after[1..], &after);
    assert_eq!(result.added.len(), 1);
    assert_eq!(result.added[0].after_position, Some(0));
    assert_eq!(unchanged(&result), [(0, 1), (1, 2)]);
}

// Nghiệm thu P-A76 ca 9: cả hai bên đều không có ID.
#[test]
fn missing_ids_match_by_position() {
    let before = ["a", "b"].map(|text| paragraph(None, text));
    let after = ["a", "c"].map(|text| paragraph(None, text));
    let result = compare(&before, &after);
    assert_eq!(result.changed.len(), 1);
    assert_eq!(unchanged(&result), [(0, 0)]);
}

// Nghiệm thu P-A76 ca 10: dấu phân cảnh không chiếm vị trí.
#[test]
fn nested_paragraphs_keep_reading_order() {
    let before = [
        json!({"type":"blockquote","content":[paragraph(None,"Một")]}),
        json!({"type":"horizontalRule"}),
        json!({"type":"bulletList","content":[{"type":"listItem","content":[paragraph(None,"Hai")]}]}),
    ];
    let mut after = before.clone();
    after[0]["content"][0]["attrs"] = json!({"id":"a"});
    after[2]["content"][0]["content"][0]["attrs"] = json!({"id":"b"});
    assert_eq!(unchanged(&compare(&before, &after)), [(0, 0), (1, 1)]);
}

// Nghiệm thu P-A76 ca 11: mỗi vị trí được tính một lần, kể cả khi vừa dời vừa sửa.
#[test]
fn every_position_is_covered_once_for_500_seeded_pairs() {
    let mut seed = 76_u32;
    let mut pick = |limit: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as usize % limit
    };
    let mut failed = Vec::new();
    for case in 0..500 {
        let before: Vec<_> = (0..4 + pick(16))
            .map(|index| {
                let id = index.to_string();
                paragraph((pick(3) != 0).then_some(id.as_str()), &id)
            })
            .collect();
        let mut after = before.clone();
        for _ in 0..1 + pick(12) {
            let index = pick(after.len());
            let other = pick(after.len());
            match pick(6) {
                0 => after.insert(index, paragraph(Some("new"), "Thêm")),
                1 if after.len() > 1 => {
                    after.remove(index);
                }
                2 => after.swap(index, other),
                3 => after[index]["content"][0]["text"] = json!("Sửa"),
                4 => after[index]["attrs"] = json!({"id":format!("id{index}")}),
                _ => after[index]["attrs"] = json!({"id":"duplicate"}),
            }
        }
        let result = compare(&before, &after);
        let mut left = vec![0; before.len()];
        let mut right = vec![0; after.len()];
        for added in &result.added {
            assert!(added.before_position.is_none());
            right[added.after_position.unwrap()] += 1;
        }
        for removed in &result.removed {
            assert!(removed.after_position.is_none());
            left[removed.before_position.unwrap()] += 1;
        }
        for item in result.moved.iter().chain(&result.changed) {
            left[item.before_position.unwrap()] += 1;
            right[item.after_position.unwrap()] += 1;
        }
        for item in &result.moved {
            if result.changed.contains(item) {
                left[item.before_position.unwrap()] -= 1;
                right[item.after_position.unwrap()] -= 1;
            }
        }
        let pairs = unchanged(&result);
        assert!(pairs.windows(2).all(|pair| pair[0].1 < pair[1].1));
        for (from, to) in pairs {
            left[from] += 1;
            right[to] += 1;
        }
        if left.iter().chain(&right).any(|&count| count != 1) {
            failed.push(case);
        }
    }
    assert_eq!(failed.len(), 0, "first failure: {:?}", failed.first());
}
