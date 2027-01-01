//! Nghiệm thu P-E68 qua IPC: `ed_layout_get`, `ed_layout_set` nhớ bố cục theo kho, ở ngoài kho.

use std::path::{Path, PathBuf};

use lilikan_core::foundation::n1_vault::storage::DbFile;
use serde_json::{Value, json};

use super::{Harness, op};

fn vault_folder(root: &Path, name: &str) -> PathBuf {
    let folder = root.join(name);
    std::fs::create_dir_all(&folder).unwrap();
    folder
}

fn open(app: &Harness, folder: &Path) {
    let request =
        |create_new| json!({ "op_id": op(), "vault_folder": folder, "create_new": create_new });
    // Thư mục chưa có kho trả `unknown`: khi đó mới dựng.
    if app.call("vault_open", request(false))["status"] != "opened" {
        let opened = app.call("vault_open", request(true));
        assert_eq!(opened["status"], "opened");
    }
}

fn save(app: &Harness, vault_id: &Value, layout: &str) -> Value {
    app.call(
        "ed_layout_set",
        json!({ "op_id": op(), "vault_id": vault_id, "layout": layout }),
    )["saved"]
        .clone()
}

/// Mốc của bản làm việc: sao lưu so mốc này để biết có gì mới từ bản trước.
fn commit_seq(app: &Harness) -> i64 {
    let vault = app.state().session().unwrap().vault.clone();
    vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT commit_seq FROM workspace_marks WHERE singleton = 1",
                [],
                |row| row.get(0),
            )?)
        })
        .unwrap()
}

// Ca 3 và lượt ghi trễ: mỗi kho một bố cục, lượt ghi của kho trước không rơi vào kho sau.
#[test]
fn keeps_one_layout_per_vault() {
    let root = tempfile::tempdir().unwrap();
    let data = root.path().join("data");
    let (first, second) = (
        vault_folder(root.path(), "a"),
        vault_folder(root.path(), "b"),
    );
    let app = Harness::with_picker(&data, None);

    open(&app, &first);
    let empty = app.call("ed_layout_get", json!({}));
    assert_eq!(empty["layout"], Value::Null);
    let first_id = empty["vault_id"].clone();
    assert_eq!(
        save(&app, &first_id, r#"{"v":1,"tabs":["a"]}"#),
        json!(true)
    );

    open(&app, &second);
    let second_id = app.call("ed_layout_get", json!({}))["vault_id"].clone();
    assert_ne!(first_id, second_id);
    assert_eq!(save(&app, &first_id, "late"), json!(false));
    assert_eq!(app.call("ed_layout_get", json!({}))["layout"], Value::Null);
    assert_eq!(save(&app, &second_id, "second"), json!(true));

    open(&app, &first);
    assert_eq!(
        app.call("ed_layout_get", json!({}))["layout"],
        r#"{"v":1,"tabs":["a"]}"#
    );
}

// Quá cỡ thì giữ bố cục trước và không báo lỗi; tệp không phải chữ thì coi như chưa có.
#[test]
fn refuses_oversized_layouts_and_ignores_broken_files() {
    let root = tempfile::tempdir().unwrap();
    let data = root.path().join("data");
    let app = Harness::with_picker(&data, None);
    open(&app, &vault_folder(root.path(), "a"));
    let id = app.call("ed_layout_get", json!({}))["vault_id"].clone();

    let limit = usize::try_from(crate::default_parameter("luu", "bo_cuc_toi_da").unwrap()).unwrap();
    let largest = "x".repeat(limit * 1024);
    assert_eq!(save(&app, &id, &largest), json!(true));
    assert_eq!(save(&app, &id, &format!("{largest}x")), json!(false));
    assert_eq!(app.call("ed_layout_get", json!({}))["layout"], largest);

    let file = data
        .join("studio-layouts")
        .join(format!("{}.json", id.as_str().unwrap()));
    std::fs::write(file, [0xff, 0xfe]).unwrap();
    assert_eq!(app.call("ed_layout_get", json!({}))["layout"], Value::Null);
}

// Ca 8: đổi bố cục mười lần không chạm bản làm việc, nên mốc kho và các thế hệ sao lưu không đổi.
#[test]
fn leaves_the_workspace_untouched() {
    let root = tempfile::tempdir().unwrap();
    let app = Harness::with_picker(&root.path().join("data"), None);
    open(&app, &vault_folder(root.path(), "a"));
    let id = app.call("ed_layout_get", json!({}))["vault_id"].clone();
    let before = commit_seq(&app);
    for turn in 0..10 {
        assert_eq!(save(&app, &id, &format!("layout {turn}")), json!(true));
    }
    assert_eq!(commit_seq(&app), before);

    // Đối chứng: thiết lập lưu trong kho thì đẩy mốc, nên phép đo trên thấy được lượt ghi.
    app.call(
        "cfg_local_set",
        json!({ "op_id": op(), "key": "ed.restore_tabs", "target": null, "value": false }),
    );
    assert_ne!(commit_seq(&app), before);
}

#[test]
fn needs_an_open_vault() {
    let root = tempfile::tempdir().unwrap();
    let app = Harness::with_picker(root.path(), None);
    let error = app.invoke("ed_layout_get", json!({})).unwrap_err();
    assert_eq!(error["code"], "conflict.state");
}

// Cùng chuỗi lệnh chạy trên cầu mẫu ở `saved-layout.test.js`: hai bên phải trả cùng hình dạng và mã lỗi.
#[test]
fn matches_the_sample_bridge() {
    let root = tempfile::tempdir().unwrap();
    let app = Harness::with_picker(&root.path().join("data"), None);
    open(&app, &vault_folder(root.path(), "a"));
    let vault = app.call("ed_layout_get", json!({}))["vault_id"].clone();
    let context = app.call(
        "lib_shelf_list",
        json!({ "offset": 0, "limit": 1, "title_filter": null, "sort": null }),
    )["library_context_id"]
        .clone();
    let oversized = "x".repeat(1024 * 1024);
    let filled = |value: &Value| -> Value {
        let Value::Object(fields) = value else {
            return value.clone();
        };
        let fields = fields.iter().map(|(name, field)| {
            let field = match field.as_str() {
                Some("$op") => json!(op()),
                Some("$vault") => vault.clone(),
                Some("$other") => json!(uuid::Uuid::new_v4()),
                Some("$context") => context.clone(),
                Some("$oversized") => json!(oversized),
                _ => field.clone(),
            };
            (name.clone(), field)
        });
        Value::Object(fields.collect())
    };

    let steps: Vec<Value> = serde_json::from_str(include_str!(
        "../../../docs/phat-trien/hop-dong/mau-bo-cuc/ipc.json"
    ))
    .unwrap();
    for step in &steps {
        let result = app.invoke(step["command"].as_str().unwrap(), filled(&step["req"]));
        match step.get("error") {
            Some(code) => assert_eq!(&result.unwrap_err()["code"], code, "{step}"),
            None => assert_eq!(result.unwrap(), filled(&step["res"]), "{step}"),
        }
    }
}
