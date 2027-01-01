// Nghiệm thu P-A99 ca 2, 3, 7: cắt nội dung không mất chữ.
use super::*;

fn paragraph(id: &str, inline: Value) -> Value {
    json!({"type": "paragraph", "attrs": {"id": id}, "content": inline})
}

fn sample() -> Value {
    json!({"type": "doc", "content": [
        {"type": "heading", "attrs": {"level": 2, "id": "h"},
         "content": [{"type": "text", "text": "Bến"}]},
        paragraph("a", json!([
            {"type": "text", "text": "Hạnh "},
            {"type": "text", "text": "nhóm 𝄞 bếp", "marks": [{"type": "bold"}]},
            {"type": "hardBreak"},
            {"type": "text", "text": "rồi ngủ"},
        ])),
        {"type": "sceneBreak"},
        {"type": "paragraph", "attrs": {"id": "blank"}},
        paragraph("b", json!([{"type": "text", "text": "Ghe về."}])),
    ]})
}

fn cut(content: &Value, id: &str, offset: i64) -> Result<SplitText, AppError> {
    let at = Boundary {
        paragraph_id: id.into(),
        offset,
    };
    split_text(content, &at, "new")
}

fn ids(content: &Value) -> Vec<&str> {
    content["content"]
        .as_array()
        .unwrap()
        .iter()
        .map(|block| block["attrs"]["id"].as_str().unwrap_or("-"))
        .collect()
}

/// Ghép hai nửa: đoạn mới nối lại vào đoạn bị cắt, chữ cùng dấu liền nhau thành một khúc.
fn rejoin(split: &SplitText) -> Value {
    let mut blocks = split.first["content"].as_array().unwrap().clone();
    let mut rest = split.second["content"].as_array().unwrap().clone();
    if split.split_paragraph.is_some() {
        let tail = rest.remove(0);
        let inline = blocks.last_mut().unwrap()["content"]
            .as_array_mut()
            .unwrap();
        for node in tail["content"].as_array().unwrap() {
            match inline.last_mut() {
                Some(last) if last["text"].is_string() && last["marks"] == node["marks"] => {
                    let joined = format!(
                        "{}{}",
                        last["text"].as_str().unwrap(),
                        node["text"].as_str().unwrap_or_default()
                    );
                    last["text"] = json!(joined);
                }
                _ => inline.push(node.clone()),
            }
        }
    }
    blocks.append(&mut rest);
    json!({"type": "doc", "content": blocks})
}

// Ca 2: nửa trước giữ ID, nửa sau nhận ID mới, các đoạn khác giữ ID; ở mọi vị trí trong đoạn.
#[test]
fn every_offset_inside_a_paragraph_keeps_text_and_marks() {
    let content = sample();
    // «Hạnh nhóm 𝄞 bếp», ngắt mềm, «rồi ngủ»: 5 + 10 + 1 + 7 ký tự Unicode.
    for offset in 1..23 {
        let split = cut(&content, "a", offset).unwrap();
        assert_eq!(rejoin(&split), content, "offset {offset}");
        assert_eq!(ids(&split.first), ["h", "a"]);
        assert_eq!(ids(&split.second), ["new", "-", "blank", "b"]);
        assert_eq!(split.split_paragraph.as_deref(), Some("a"));
        assert_eq!((split.moved[0].from, split.moved[0].to), (offset, 23));
    }
}

// Ca 3: đầu đoạn, và cuối đoạn trước, là cùng một chỗ.
#[test]
fn a_cut_at_a_paragraph_edge_moves_whole_paragraphs() {
    let content = sample();
    let start = cut(&content, "a", 0).unwrap();
    let end = cut(&content, "h", 3).unwrap();
    assert_eq!((&start.first, &start.second), (&end.first, &end.second));
    assert_eq!(ids(&start.second), ["a", "-", "blank", "b"]);
    assert_eq!(start.split_paragraph, None);
    assert_eq!(rejoin(&start), content);
    // Cuối đoạn «a» đứng trước ngắt cảnh: ngắt cảnh sang nửa sau.
    assert_eq!(
        ids(&cut(&content, "a", 23).unwrap().second),
        ["-", "blank", "b"]
    );
}

// Ca 7: đầu, cuối bài, và nửa chỉ có đoạn trống hay ngắt cảnh.
#[test]
fn rejects_a_half_without_words() {
    let content = sample();
    for (id, offset) in [("h", 0), ("b", 7), ("h", 4), ("h", -1), ("missing", 0)] {
        assert_eq!(
            cut(&content, id, offset).err().unwrap().code,
            "input.invalid"
        );
    }
    let blank_tail = json!({"type": "doc", "content": [
        paragraph("a", json!([{"type": "text", "text": "Ghe về."}])),
        {"type": "sceneBreak"},
        paragraph("b", json!([{"type": "text", "text": "  "}])),
    ]});
    for (id, offset) in [("a", 7), ("b", 0), ("b", 1)] {
        assert_eq!(
            cut(&blank_tail, id, offset).err().unwrap().code,
            "input.invalid"
        );
    }
    assert!(cut(&content, "b", 0).is_ok());
}
