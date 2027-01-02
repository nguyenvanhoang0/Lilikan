//! Cầu mẫu của ghi chú phiên trả đúng như lõi (phiếu P-F49): cùng tệp với `sample-session-notes.test.js`.
use super::{op, set_enabled, start};
use serde_json::{Value, json};
use std::collections::HashMap;

// Tên `@…` của tệp mẫu thành một ID mới, cùng tên thì cùng ID.
fn with_ids(value: &Value, ids: &mut HashMap<String, Value>) -> Value {
    match value {
        Value::String(name) if name.starts_with('@') => ids
            .entry(name.clone())
            .or_insert_with(|| json!(op()))
            .clone(),
        Value::Array(items) => items.iter().map(|item| with_ids(item, ids)).collect(),
        Value::Object(fields) => fields
            .iter()
            .map(|(name, item)| (name.clone(), with_ids(item, ids)))
            .collect(),
        other => other.clone(),
    }
}

// Thêm, gửi lại, sửa, xóa hai lần, Hoàn tác giữ giờ tạo cũ, ghi chú mới nhất của bài: so cả bản trả và mã lỗi.
#[test]
fn the_sample_note_steps_answer_the_same_here() {
    let root = tempfile::tempdir().unwrap();
    let (app, _) = start(root.path());
    set_enabled(&app, true);
    let story = app.create_story(1);
    app.type_twice_in_one_save(&story.docs[0]);
    let session = app.state().session().unwrap();
    session.journal.as_ref().unwrap().close();
    let listed = app.call(
        "jour_session_list",
        json!({"from_day":"1970-01-01","through_day":"9999-12-31","filter":{"story":story.id}}),
    );
    let written = &listed["sessions"][0];
    let file: Value = serde_json::from_str(include_str!(
        "../../../../app/tests/fixtures/p-f49/note-steps.json"
    ))
    .unwrap();
    let mut ids = HashMap::from([
        ("@session".to_owned(), written["session_id"].clone()),
        ("@doc".to_owned(), written["doc_id"].clone()),
        ("@day".to_owned(), written["local_day"].clone()),
    ]);
    for (index, step) in file["steps"].as_array().unwrap().iter().enumerate() {
        let command = step["command"].as_str().unwrap();
        let answer = app.invoke(command, with_ids(&step["req"], &mut ids));
        let error = answer.as_ref().err().map(|error| &error["code"]);
        assert_eq!(error, step.get("error"), "step {index}: {answer:?}");
        if let Some(expected) = step.get("expect") {
            let expected = with_ids(expected, &mut ids);
            assert_eq!(answer.as_ref().ok(), Some(&expected), "step {index}");
        }
    }
}
