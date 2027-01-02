//! Nghiệm thu P-G35 qua IPC trên kho thật: xem trước, nhập, tìm, sao lưu, bỏ lượt nhập.
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use uuid::Uuid;

use super::{
    Harness, finish, op,
    search_sources::{back_up, context_of, hits_of, search, wait_for_index},
};
use crate::state::AppState;

/// App có hộp chọn tệp bản thảo luôn trả `files`; rỗng là tác giả hủy.
fn app_with_files(root: &Path, files: Option<Vec<PathBuf>>) -> Harness {
    let folder = root.join("Kho truyện");
    std::fs::create_dir_all(&folder).unwrap();
    let state = AppState::new(
        root.join("data"),
        Box::new(move || Some(folder.clone())),
        None,
    );
    let app = Harness::start(state.with_manuscript_picker(Box::new(move || files.clone())));
    app.open_vault();
    app
}

fn manuscript(root: &Path) -> PathBuf {
    let text: String = (1..=60)
        .map(|number| {
            format!("# Chương {number}: Bến {number}\n\nĐò số {number} ghé cồn Phụng.\n\n")
        })
        .collect();
    let path = root.join("Mùa gió chướng.md");
    std::fs::write(&path, text).unwrap();
    path
}

fn preview(app: &Harness, paths: Value, destination: Value) -> Value {
    app.call(
        "vault_file_import_preview",
        json!({"op_id": op(), "paths": paths, "split": null, "drop_blank_paragraphs": null,
            "skip_volumes": false, "destination": destination}),
    )
}

/// Yêu cầu nhập gửi lại đúng những gì bản xem trước đã trả.
fn request(shown: &Value, destination: Value) -> Value {
    json!({"op_id": op(), "files": shown["files"], "split": shown["split"],
        "drop_blank_paragraphs": shown["drop_blank_paragraphs"], "skip_volumes": false,
        "edits": [], "destination": destination})
}

fn import(app: &Harness, request: &Value) -> Value {
    let accepted = app.call("vault_file_import", request.clone());
    assert_eq!(accepted["status"], "accepted");
    assert_eq!(accepted["job_id"], request["op_id"]);
    finish(app, job_id(request))
}

fn job_id(request: &Value) -> Uuid {
    serde_json::from_value(request["op_id"].clone()).unwrap()
}

fn chapter_count(app: &Harness, story: &Value) -> usize {
    let list = app.call(
        "lib_chapter_list",
        json!({"story_id": story, "context_id": null, "scope": "story", "volume_id": null}),
    );
    list["chapters"].as_array().unwrap().len()
}

/// Số tiếng ở Sản lượng của mấy ngày quanh hôm nay.
fn output_words(app: &Harness) -> Value {
    let day = |offset: &str| -> String {
        rusqlite::Connection::open_in_memory()
            .unwrap()
            .query_row("SELECT date('now', ?1)", [offset], |row| row.get(0))
            .unwrap()
    };
    app.call(
        "jour_output_get",
        json!({"scope": "all", "from": day("-1 day"), "to": day("+1 day"), "tz_offset_min": 420}),
    )["total"]["words"]
        .clone()
}

// Ca 1, 9, 11, bất biến 4: chọn tệp ở hộp, nhập 60 Chương, tìm được chữ bên trong, sao lưu rồi
// phục hồi vẫn đủ, chữ nhập không vào Sản lượng.
#[test]
fn imported_chapters_are_searchable_and_survive_a_backup() {
    let root = tempfile::tempdir().unwrap();
    let app = app_with_files(root.path(), Some(vec![manuscript(root.path())]));
    let new_story = json!({"kind": "new_story", "title": null, "language_tag": null});
    let shown = preview(&app, Value::Null, new_story.clone());
    assert_eq!(shown["status"], "ready");
    assert_eq!(shown["chapters"].as_array().unwrap().len(), 60);
    let request = request(&shown, new_story);
    let status = import(&app, &request);
    assert_eq!(status["phase"], "done", "{status}");
    assert_eq!(status["item_count"], 60);
    let receipt = &status["receipt"];
    let story = &receipt["story_id"];
    assert!(receipt["first_chapter_id"].is_string());
    assert_eq!(receipt["volume_ids"], json!([]));
    assert_eq!(import(&app, &request)["receipt"], *receipt);
    assert_eq!(chapter_count(&app, story), 60);
    assert_eq!(output_words(&app), 0);

    let find = |app: &Harness| {
        wait_for_index(app);
        let found = search(app, &context_of(app, story), "đò số 40 ghé", json!({}));
        hits_of(&found, "doc")
            .into_iter()
            .cloned()
            .collect::<Vec<_>>()
    };
    let chapters = app.call(
        "lib_chapter_list",
        json!({"story_id": story, "context_id": null, "scope": "story", "volume_id": null}),
    );
    let fortieth = [chapters["chapters"][39]["doc_id"].clone()];
    assert_eq!(find(&app), fortieth);

    let package = back_up(&app, root.path(), story);
    let folder = root.path().join("restored");
    std::fs::create_dir(&folder).unwrap();
    let target = Harness::with_picker(&root.path().join("restored-data"), Some(folder.clone()));
    let job = Uuid::new_v4();
    target.call(
        "vault_backup_restore",
        json!({"op_id": job, "package_directory": package, "vault_folder": folder}),
    );
    let restored = finish(&target, job);
    assert_eq!(restored["phase"], "done", "{restored}");
    target.open_vault();
    assert_eq!(chapter_count(&target, story), 60);
    assert_eq!(find(&target), fortieth);
}

// P-G69, ca 7b: số đầu và kiểu ngoặc đi cùng lượt nhập vào Truyện mới.
#[test]
fn a_new_story_starts_at_the_number_of_the_file() {
    let root = tempfile::tempdir().unwrap();
    let app = app_with_files(root.path(), None);
    let path = root.path().join("Tiếp.md");
    std::fs::write(&path, "# Chương 41\n\n\"Về!\"\n\n# Chương 42\n\nĐêm.\n").unwrap();
    let shown = preview(&app, json!([path]), Value::Null);
    assert_eq!(shown["numbers"][0]["first"], 41);
    let new_story = json!({"kind": "new_story", "title": null, "language_tag": null,
        "first_chapter_no": shown["numbers"][0]["first"], "quote_style": shown["quote_style"]});
    let status = import(&app, &request(&shown, new_story));
    assert_eq!(status["phase"], "done", "{status}");
    let story = &status["receipt"]["story_id"];
    let list = app.call(
        "lib_chapter_list",
        json!({"story_id": story, "context_id": null, "scope": "story", "volume_id": null}),
    );
    assert_eq!(list["first_chapter_no"], 41);
    assert_eq!(list["chapters"][1]["chapter_no"], 42);
    let settings = app.call(
        "cfg_scope_get",
        json!({"target": {"kind": "story", "id": story}}),
    );
    assert_eq!(settings["settings"]["ed.quote_style"]["value"], "straight");
}

// Ca 4d: một lượt bỏ đưa cả 60 Chương ngoài Quyển vào Lưu trữ, Chương có sẵn ở lại.
#[test]
fn discarding_an_import_archives_all_of_it_at_once() {
    let root = tempfile::tempdir().unwrap();
    let app = app_with_files(root.path(), None);
    let story = app.create_story(1).id;
    let end = json!({"kind": "story_end", "story_id": story});
    let shown = preview(&app, json!([manuscript(root.path())]), end.clone());
    let request = request(&shown, end);
    assert_eq!(import(&app, &request)["phase"], "done");
    assert_eq!(chapter_count(&app, &story), 61);
    let discard = json!({"op_id": op(), "import_id": request["op_id"]});
    for _ in 0..2 {
        app.call("vault_file_import_discard", discard.clone());
        assert_eq!(chapter_count(&app, &story), 1);
    }
    let archived = app.call(
        "vault_archive_list",
        json!({"scope_id": story, "item_kinds": null, "after": null, "limit": 100}),
    );
    assert_eq!(archived["items"].as_array().unwrap().len(), 60);
}

// Hủy hộp chọn là kết quả thường; lỗi của lượt nền đi qua trạng thái việc, kho như trước.
#[test]
fn reports_a_cancelled_picker_and_a_changed_file() {
    let root = tempfile::tempdir().unwrap();
    let app = app_with_files(root.path(), None);
    let new_story = json!({"kind": "new_story", "title": "Gió", "language_tag": "vi"});
    assert_eq!(
        preview(&app, Value::Null, Value::Null),
        json!({"status": "cancelled"})
    );
    let path = manuscript(root.path());
    let shown = preview(&app, json!([path]), new_story.clone());
    std::fs::write(&path, "# Chương 1\n\nKhác.\n").unwrap();
    let status = import(&app, &request(&shown, new_story.clone()));
    assert_eq!(status["phase"], "failed");
    assert_eq!(status["error"]["code"], "conflict.stale");
    let shelf = app.call(
        "lib_shelf_list",
        json!({"offset": null, "limit": null, "title_filter": null, "sort": null}),
    );
    assert_eq!(shelf["stories"], json!([]));

    std::fs::write(&path, [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1]).unwrap();
    let refused = app
        .invoke(
            "vault_file_import_preview",
            json!({"op_id": op(), "paths": [path], "split": null, "drop_blank_paragraphs": null,
                "skip_volumes": false, "destination": null}),
        )
        .unwrap_err();
    assert!(refused["code"].as_str().unwrap().starts_with("io."));
}

// Nghiệm thu P-F66, ca 6c: một tệp hỏng trong các tệp vừa chọn ở hộp. Giao diện chưa biết đã chọn gì, nên
// câu trả lời kèm đường dẫn; lỗi chỉ nói vị trí.
#[test]
fn a_broken_file_from_the_picker_comes_back_with_the_list() {
    let root = tempfile::tempdir().unwrap();
    let paths = ["Bến 1.txt", "Bến 2.txt", "Bến 3.txt"].map(|name| root.path().join(name));
    for path in &paths {
        std::fs::write(path, "Nước lên.").unwrap();
    }
    std::fs::write(&paths[1], [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1]).unwrap();
    let app = app_with_files(root.path(), Some(paths.to_vec()));
    let shown = preview(&app, Value::Null, Value::Null);
    assert_eq!(shown["status"], "refused");
    assert_eq!(shown["paths"], json!(paths));
    assert_eq!(shown["error"]["code"], "io.unreadable");
    assert_eq!(shown["error"]["fields"][0]["field"], "files:1");
    assert!(!shown["error"]["detail"].to_string().contains("Bến"));

    std::fs::write(&paths[1], "Nước ròng.").unwrap();
    assert_eq!(preview(&app, Value::Null, Value::Null)["status"], "ready");
}

// Nghiệm thu P-F66: cầu mẫu của giao diện trả đúng như kho thật, cả bản xem trước lẫn phần đã ghi.
// `app/src/lib/bridge/sample-manuscript.test.js` chạy cùng tệp mẫu.
#[test]
fn the_sample_bridge_answers_like_the_core() {
    let cases: Vec<Value> = serde_json::from_str(include_str!(
        "../../../app/tests/fixtures/p-f66/file-import.json"
    ))
    .unwrap();
    for case in cases {
        let name = &case["name"];
        let root = tempfile::tempdir().unwrap();
        let app = app_with_files(root.path(), None);
        let mut paths = Vec::new();
        for file in case["files"].as_array().unwrap() {
            let path = root.path().join(file["name"].as_str().unwrap());
            std::fs::write(&path, file["text"].as_str().unwrap()).unwrap();
            paths.push(path);
        }
        let shown = app.call(
            "vault_file_import_preview",
            json!({"op_id": op(), "paths": paths, "split": case["split"],
                "drop_blank_paragraphs": case["drop_blank_paragraphs"], "skip_volumes": false,
                "destination": case["destination"]}),
        );
        let mut comparable = shown.clone();
        comparable.as_object_mut().unwrap().remove("files");
        assert_eq!(comparable, case["preview"], "{name}");

        let mut request = request(&shown, case["destination"].clone());
        for key in ["edits", "order", "volume_titles"] {
            request[key] = case[key].clone();
        }
        let status = import(&app, &request);
        assert_eq!(status["phase"], "done", "{name}: {status}");
        let story = &status["receipt"]["story_id"];
        let list = app.call(
            "lib_chapter_list",
            json!({"story_id": story, "context_id": null, "scope": "story", "volume_id": null}),
        );
        let book = app.call("lib_story_get", json!({"story_id": story}));
        let volumes = book["volumes"].as_array().unwrap();
        let chapters: Vec<Value> = list["chapters"]
            .as_array()
            .unwrap()
            .iter()
            .map(|chapter| {
                let volume = volumes
                    .iter()
                    .position(|volume| volume["volume_id"] == chapter["volume_id"]);
                json!({"title": chapter["title"], "chapter_no": chapter["chapter_no"],
                    "kind_id": chapter["kind_id"], "volume": volume})
            })
            .collect();
        let titles: Vec<&Value> = volumes.iter().map(|volume| &volume["title"]).collect();
        assert_eq!(
            json!({"story": book["story"]["title"], "volumes": titles, "chapters": chapters,
                "item_count": status["item_count"]}),
            case["written"],
            "{name}"
        );
    }
}
