//! Thiết lập soạn thảo qua IPC trên kho thật (P-E57): cầu mẫu của giao diện chạy cùng tệp mẫu ở `live-settings.spec.js`.
use super::{journal::start, *};

#[test]
fn local_writing_settings_match_the_shared_sample() {
    let root = tempfile::tempdir().unwrap();
    let (app, _) = start(root.path());
    let steps: Vec<Value> = serde_json::from_str(include_str!(
        "../../../app/tests/fixtures/p-e57/local-settings.json"
    ))
    .unwrap();
    for step in steps {
        let command = step["command"].as_str().unwrap();
        let mut request = json!({ "key": step["key"], "target": null });
        if command == "cfg_local_set" {
            request["op_id"] = json!(op());
            request["value"] = step["value"].clone();
        }
        let result = app.call(command, request);
        if command == "cfg_local_get" {
            assert_eq!(result, step["result"], "{step}");
        }
    }
}
