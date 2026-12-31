//! Nghiệm thu P-K20 qua IPC: gắn nguồn, lưu bằng đường thật của app, đọc lại, gỡ rồi Hoàn tác.
use super::*;

impl Chapter {
    fn sources(&self, profile: &str) -> Value {
        self.app
            .call("wiki_citation_list", json!({"profile_id":profile}))["texts"]
            .clone()
    }

    fn cite(&self, rev: &Value, span: &Value, profile: &str) -> Result<Value, Value> {
        self.app.invoke(
            "wiki_citation_add",
            json!({"op_id":op(),"target":{"kind":"profile","profile_id":profile},
                "place":{"kind":"span","doc":self.doc,"span":span,"expected_rev":rev}}),
        )
    }
}

// Mục tiêu và ca 4, 5: «Chương 1, đoạn 2» thành đoạn 3 khi chèn đoạn trước; mất chữ thì nói; cất
// Chương thì còn nguồn.
#[test]
fn a_source_is_read_back_at_its_current_place() {
    let c = Chapter::new();
    let sau = create(&c.app, c.story, "Ông Sáu");
    let rev = c.save(&[RAIN, BOAT]);
    let place = span(2, BOAT, "chống đò");
    let added = c.cite(&rev, &place, &sau).unwrap();
    let mut expected = json!([{
        "citation_id":added["citation_id"],"anchor_id":added["anchor_id"],
        "target":{"kind":"profile","profile_id":sau},"doc":c.doc,
        "doc_title":c.sources(&sau)[0]["doc_title"],
        "story_id":c.story,"story_title":c.sources(&sau)[0]["story_title"],
        "chapter":{"chapter_id":c.chapter_id,"number":1},"archived":false,
        "excerpt":"chống đò","place":{"paragraph_no":2,"span":place}
    }]);
    assert_eq!(c.sources(&sau), expected);

    let longer = format!("Sáng ra. {BOAT}");
    c.save(&[RAIN, &longer]);
    expected[0]["place"]["span"] = span(2, &longer, "chống đò");
    assert_eq!(c.sources(&sau), expected);
    c.save(&[RAIN, "Không còn ai."]);
    expected[0]["place"] = Value::Null;
    assert_eq!(c.sources(&sau), expected);

    // Gỡ lúc đang mất chỗ rồi Hoàn tác bằng neo cũ: nguồn về đủ, chữ trở lại thì chỗ cũng trở lại.
    let gone = json!({"op_id":op(),"citation_id":added["citation_id"]});
    c.app.call("wiki_citation_remove", gone);
    assert_eq!(c.sources(&sau), json!([]));
    let again = c.app.call(
        "wiki_citation_add",
        json!({"op_id":op(),"target":{"kind":"profile","profile_id":sau},
            "place":{"kind":"anchor","anchor_id":added["anchor_id"]}}),
    );
    assert_eq!(again["anchor_id"], added["anchor_id"]);
    c.save(&[RAIN, &longer]);
    let [text] = <[Value; 1]>::try_from(c.sources(&sau).as_array().unwrap().clone()).unwrap();
    assert_eq!(text["place"]["span"], span(2, &longer, "chống đò"));
    assert_eq!(text["citation_id"], again["citation_id"]);
}

// Kề bên: bản văn đã sang mốc khác, trường lạ.
#[test]
fn a_stale_or_foreign_source_is_refused() {
    let c = Chapter::new();
    let sau = create(&c.app, c.story, "Ông Sáu");
    let old = c.save(&[BOAT]);
    let rev = c.save(&[&format!("{BOAT} Hết.")]);
    let place = span(1, BOAT, "Ông Sáu");
    let stale = c.cite(&old, &place, &sau).unwrap_err();
    assert_eq!(stale["code"], "conflict.stale");
    let foreign = c.app.invoke(
        "wiki_citation_add",
        json!({"op_id":op(),
            "target":{"kind":"attribute","profile_id":sau,"attribute_id":Uuid::new_v4()},
            "place":{"kind":"span","doc":c.doc,"span":place,"expected_rev":rev}}),
    );
    assert_eq!(foreign.unwrap_err()["code"], "input.invalid");
    assert_eq!(c.sources(&sau), json!([]));
}

/// Thay mỗi UUID bằng số thứ tự theo lần gặp đầu, để hai lượt chạy cho cùng một tệp.
fn stable_ids(value: &mut Value, seen: &mut Vec<String>) {
    match value {
        Value::String(text) if Uuid::parse_str(text).is_ok() => {
            let index = seen.iter().position(|id| id == text).unwrap_or_else(|| {
                seen.push(text.clone());
                seen.len() - 1
            });
            *text = format!("00000000-0000-0000-0000-{:012}", index + 1);
        }
        Value::Array(items) => items.iter_mut().for_each(|item| stable_ids(item, seen)),
        Value::Object(fields) => fields.values_mut().for_each(|item| stable_ids(item, seen)),
        _ => {}
    }
}

// Tệp mẫu là bản trả thật của lõi; `sample-wiki-sources.test.js` so cầu mẫu với chính tệp này.
#[test]
fn the_sample_file_is_what_the_core_returns() {
    let c = Chapter::new();
    let sau = create(&c.app, c.story, "Ông Sáu");
    let list = |profile: &str| {
        c.app
            .invoke("wiki_citation_list", json!({"profile_id":profile}))
    };
    let rev = c.save(&[RAIN, BOAT]);
    let empty = list(&sau).unwrap();
    c.cite(&rev, &span(2, BOAT, "chống đò"), &sau).unwrap();
    let cited = list(&sau).unwrap();
    c.save(&[RAIN, "Không còn ai."]);
    let lost = list(&sau).unwrap();
    let missing = list(&op()).unwrap_err()["code"].clone();
    let mut actual = json!({"empty":empty,"cited":cited,"lost":lost,"missing":missing});
    stable_ids(&mut actual, &mut Vec::new());
    let sample: Value = serde_json::from_str(include_str!(
        "../../../../../app/tests/fixtures/p-k20/citation-list.json"
    ))
    .unwrap();
    assert_eq!(actual, sample, "core now returns:\n{actual:#}");
}
