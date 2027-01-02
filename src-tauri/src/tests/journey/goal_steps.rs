//! Cầu mẫu của mục tiêu viết trả đúng như lõi (phiếu P-F51): cùng tệp với `sample-goals.test.js`.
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
        Value::Object(fields) => fields
            .iter()
            .map(|(name, item)| (name.clone(), with_ids(item, ids)))
            .collect(),
        other => other.clone(),
    }
}

// Chỉ tiêu tuần đầu, tuần có ngày tạm dừng, số hẹn cho tuần sau và mục tiêu phút chưa có phiên nào: so cả bản trả, không bớt trường.
#[test]
fn the_sample_goal_steps_answer_the_same_here() {
    let root = tempfile::tempdir().unwrap();
    let (app, _) = start(root.path());
    set_enabled(&app, true);
    let story = app.call("lib_story_create", json!({"op_id": op()}))["story_id"].clone();
    let file: Value = serde_json::from_str(include_str!(
        "../../../../app/tests/fixtures/p-f51/goal-steps.json"
    ))
    .unwrap();
    let mut ids = HashMap::from([("@story".to_owned(), story)]);
    for (index, step) in file["steps"].as_array().unwrap().iter().enumerate() {
        let command = step["command"].as_str().unwrap();
        let answer = app.invoke(command, with_ids(&step["req"], &mut ids));
        let error = answer.as_ref().err().map(|error| &error["code"]);
        assert_eq!(error, step.get("error"), "step {index}: {answer:?}");
        if let Some(expected) = step.get("expect") {
            assert_eq!(answer.as_ref().ok(), Some(expected), "step {index}");
        }
    }
}
