//! Mục tiêu của P-G01 qua IPC: ghi chú đi theo chữ qua đường lưu thật của app, còn nguyên sau khi đóng app, lưu trữ,
//! khôi phục mốc cũ, sao lưu và phục hồi.
use super::*;

struct Chapter {
    app: Harness,
    root: tempfile::TempDir,
    story: Value,
    chapter: Value,
    doc: Value,
}

const LAMP: &str = "Qua đầu cầu, mùi dầu đèn còn vương.";
const BAMBOO: &str = "Hạnh nghe tiếng tre gõ vào nhau, khô khốc.";

fn content(paragraphs: &[(&str, &str)]) -> Value {
    let paragraphs: Vec<_> = paragraphs
        .iter()
        .map(|(id, text)| {
            json!({ "type": "paragraph", "attrs": { "id": id },
                    "content": [{ "type": "text", "text": text }] })
        })
        .collect();
    json!({ "type": "doc", "content": paragraphs })
}

/// Vùng của `word` trong một đoạn, tính theo Unicode scalar.
fn place(id: &str, text: &str, word: &str) -> Value {
    let start = text[..text.find(word).unwrap()].chars().count();
    let at = |offset: usize| json!({ "paragraph_id": id, "offset": offset });
    json!({ "kind": "range", "start": at(start), "end": at(start + word.chars().count()) })
}

fn whole(id: &str) -> Value {
    json!({ "kind": "paragraph", "paragraph_id": id })
}

impl Chapter {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let folder = root.path().join("vault");
        std::fs::create_dir(&folder).unwrap();
        let app = Harness::with_picker(&root.path().join("data"), Some(folder));
        app.open_vault();
        let story = app.call("lib_story_create", json!({ "op_id": op() }))["story_id"].clone();
        let context = app.call("lib_story_get", json!({ "story_id": story }))["context_id"].clone();
        let made = app.call(
            "lib_chapter_create",
            json!({ "op_id": op(), "story_id": story, "context_id": context, "volume_id": null }),
        );
        Self {
            doc: json!({ "context_id": context, "doc_id": made["doc_id"] }),
            chapter: made["chapter_id"].clone(),
            app,
            root,
            story,
        }
    }

    fn reopen(mut self) -> Self {
        drop(self.app);
        let folder = self.root.path().join("vault");
        self.app = Harness::with_picker(&self.root.path().join("data"), Some(folder));
        self.app.open_vault();
        self
    }

    fn on_doc(&self, mut req: Value) -> Value {
        for (key, value) in self.doc.as_object().unwrap() {
            req[key] = value.clone();
        }
        req
    }

    fn save(&self, paragraphs: &[(&str, &str)]) -> Value {
        let opened = self.app.call(
            "ed_doc_open",
            self.on_doc(
                json!({ "pane_id": PANE_ID, "is_main_pane": true, "workspace_key": "main" }),
            ),
        );
        let req = json!({ "op_id": op(), "pane_id": PANE_ID, "save_kind": "manual",
            "expected_rev": opened["revision_id"], "content": content(paragraphs) });
        self.app.call("ed_doc_save", self.on_doc(req))["revision_id"].clone()
    }

    fn add(&self, revision: &Value, place: Value, body: &str) -> Result<Value, Value> {
        let req = json!({ "op_id": op(), "revision_id": revision, "place": place, "body": body });
        self.app
            .invoke("ed_note_add", self.on_doc(req))
            .map(|res| res["note"].clone())
    }

    fn list(&self) -> Result<Value, Value> {
        self.app
            .invoke("ed_note_list", self.on_doc(json!({})))
            .map(|res| res["notes"].clone())
    }

    /// Trạng thái và chỗ của các ghi chú, theo thứ tự thêm.
    fn places(&self) -> Vec<(String, String, i64)> {
        let notes = self.list().unwrap();
        let rows = notes.as_array().unwrap().iter().map(|note| {
            let anchor = &note["anchor"];
            (
                anchor["state"].as_str().unwrap().into(),
                anchor["start"]["paragraph_id"].as_str().unwrap().into(),
                anchor["start"]["offset"].as_i64().unwrap(),
            )
        });
        rows.collect()
    }
}

fn at(state: &str, id: &str, offset: i64) -> (String, String, i64) {
    (state.into(), id.into(), offset)
}

// Ca 1, 4 và Mục tiêu: lệnh lưu thật của app dời ghi chú. Thiếu điểm nối ở `anchor_hooks` thì ca này đỏ.
#[test]
fn notes_follow_the_text_through_real_saves() {
    let c = Chapter::new();
    let rev = c.save(&[("p1", LAMP), ("p2", BAMBOO)]);
    c.add(
        &rev,
        place("p2", BAMBOO, "tiếng tre gõ vào nhau"),
        "xem lại mùi dầu đèn",
    )
    .unwrap();
    c.add(&rev, whole("p1"), "đầu cầu nào?").unwrap();
    let longer = format!("Đêm. {BAMBOO}");
    c.save(&[("p1", "Qua cầu, trời tối."), ("p2", &longer)]);
    assert_eq!(
        c.places(),
        [at("attached", "p2", 15), at("attached", "p1", 0)]
    );

    c.save(&[("p3", "Chỉ còn đoạn này.")]);
    assert_eq!(c.places(), [at("lost", "p2", 15), at("lost", "p1", 0)]);
    c.save(&[("p1", LAMP), ("p2", &longer)]);
    assert_eq!(
        c.places(),
        [at("attached", "p2", 15), at("attached", "p1", 0)]
    );

    let before = c.list().unwrap();
    let c = c.reopen();
    assert_eq!(c.list().unwrap(), before);
}

// Ca 7: khôi phục mốc cũ cũng dời ghi chú; dòng không khớp thì cần gắn lại, mốc có lại chữ đó thì về.
#[test]
fn restoring_an_old_revision_moves_the_notes() {
    let c = Chapter::new();
    let old = c.save(&[("p1", LAMP)]);
    let new = c.save(&[("p1", LAMP), ("p2", BAMBOO)]);
    c.add(&new, place("p2", BAMBOO, "tiếng tre"), "x").unwrap();
    let restore = |expected: &Value, source: &Value| {
        c.app.call(
            "ver_restore",
            c.on_doc(
                json!({ "op_id": op(), "expected_rev": expected, "source_revision_id": source }),
            ),
        )["revision_id"]
            .clone()
    };
    let without = restore(&new, &old);
    assert_eq!(c.places(), [at("lost", "p2", 10)]);
    restore(&without, &new);
    assert_eq!(c.places(), [at("attached", "p2", 10)]);
}

// Ca 6: Chương vào Lưu trữ rồi trở lại thì ghi chú còn nguyên.
#[test]
fn notes_come_back_with_an_archived_chapter() {
    let c = Chapter::new();
    let rev = c.save(&[("p1", LAMP)]);
    c.add(&rev, place("p1", LAMP, "mùi dầu đèn"), "x").unwrap();
    let before = c.list().unwrap();
    let archived = op();
    c.app.call(
        "vault_archive",
        json!({ "op_id": archived, "object_id": c.chapter }),
    );
    c.app.call(
        "vault_restore",
        json!({ "op_id": op(), "batch_id": archived }),
    );
    assert_eq!(c.list().unwrap(), before);
}

// Ca 8: sao lưu cả Truyện rồi phục hồi sang kho mới thì đủ ghi chú, neo vẫn khớp và vẫn đi theo chữ.
#[test]
fn notes_survive_a_real_backup() {
    let mut c = Chapter::new();
    let rev = c.save(&[("p1", LAMP), ("p2", BAMBOO)]);
    c.add(&rev, place("p2", BAMBOO, "tiếng tre"), "một")
        .unwrap();
    c.add(&rev, whole("p1"), "hai").unwrap();
    let plain = c.add(&rev, json!({ "kind": "doc" }), "ba").unwrap();
    let done = json!({ "op_id": op(), "note_id": plain["note_id"], "done": true });
    assert_eq!(c.app.call("ed_note_update", done)["note"]["done"], true);
    let before = c.list().unwrap();
    assert_eq!(before.as_array().unwrap().len(), 3);

    let path = |name: &str| {
        let path = c.root.path().join(name);
        std::fs::create_dir(&path).unwrap();
        path
    };
    let (destination, restored) = (path("backup"), path("restored"));
    let job = Uuid::new_v4();
    c.app.call(
        "vault_backup_now",
        json!({ "op_id": job, "destination": destination,
                "scope": { "kind": "story", "id": c.story },
                "policy_version": 1, "config_version": 1 }),
    );
    let backup = finish(&c.app, job);
    assert_eq!(backup["phase"], "done", "{backup}");
    let package = Path::new(backup["receipt"]["directory"].as_str().unwrap()).join("package");
    let target = Harness::with_picker(&c.root.path().join("target"), Some(restored.clone()));
    let job = Uuid::new_v4();
    target.call(
        "vault_backup_restore",
        json!({ "op_id": job, "package_directory": package, "vault_folder": restored }),
    );
    let done = finish(&target, job);
    assert_eq!(done["phase"], "done", "{done}");
    target.call(
        "vault_open",
        json!({ "op_id": op(), "vault_folder": restored }),
    );
    c.app = target;
    assert_eq!(c.list().unwrap(), before);
    c.save(&[("p1", LAMP), ("p2", &format!("Ừ. {BAMBOO}"))]);
    let notes = c.list().unwrap();
    assert_eq!(notes[0]["anchor"]["start"]["offset"], 13);
    assert_eq!(notes[0]["anchor"]["state"], "attached");
}

/// Thay mỗi UUID bằng số thứ tự theo lần gặp đầu và bỏ giờ, để hai lượt chạy cho cùng một tệp.
fn stable(value: &mut Value, seen: &mut Vec<String>) {
    match value {
        Value::String(text) if Uuid::parse_str(text).is_ok() => {
            let index = seen.iter().position(|id| id == text).unwrap_or_else(|| {
                seen.push(text.clone());
                seen.len() - 1
            });
            *text = format!("00000000-0000-0000-0000-{:012}", index + 1);
        }
        Value::Array(items) => items.iter_mut().for_each(|item| stable(item, seen)),
        Value::Object(fields) => {
            for (key, item) in fields {
                if key.ends_with("_utc_ms") {
                    *item = json!(0);
                }
                stable(item, seen);
            }
        }
        _ => {}
    }
}

// Tệp mẫu là bản trả thật của lõi; `sample-notes.test.js` chạy cùng chuỗi lệnh trên cầu mẫu rồi so với tệp này.
#[test]
fn the_sample_file_is_what_the_core_returns() {
    let c = Chapter::new();
    let rev = c.save(&[("p1", LAMP), ("p2", BAMBOO)]);
    let range = c
        .add(&rev, place("p2", BAMBOO, "tiếng tre"), "một")
        .unwrap();
    let paragraph = c.add(&rev, whole("p1"), "hai").unwrap();
    let doc = c.add(&rev, json!({ "kind": "doc" }), "ba").unwrap();
    let fresh = c.list().unwrap();
    c.save(&[("p2", "Hạnh lặng thinh.")]);
    let edited = c.list().unwrap();
    let rev = c.save(&[("p2", "Hạnh lặng thinh."), ("p3", "Khói bay.")]);
    let relink = json!({ "op_id": op(), "note_id": paragraph["note_id"], "revision_id": rev,
                         "place": place("p3", "Khói bay.", "Khói") });
    let relinked = c.app.call("ed_note_relink", relink);
    let removed = c.app.call(
        "ed_note_remove",
        json!({ "op_id": op(), "note_id": doc["note_id"] }),
    );
    let gone = json!({ "op_id": op(), "note_id": doc["note_id"] });
    let removed_again = c.app.call("ed_note_remove", gone.clone());
    let mut row = removed["note"].clone();
    for (key, value) in [("op_id", json!(op())), ("anchor_id", Value::Null)] {
        row[key] = value;
    }
    row.as_object_mut().unwrap().remove("anchor");
    let restored = c.app.call("ed_note_restore", c.on_doc(row));
    let code = |result: Result<Value, Value>| result.unwrap_err()["code"].clone();
    let missing = json!({ "op_id": op(), "note_id": op(), "done": true });
    let errors = json!({
        "blank": code(c.add(&rev, whole("p2"), "  ")),
        "no_paragraph": code(c.add(&rev, whole("p9"), "x")),
        "missing": code(c.app.invoke("ed_note_update", missing)),
    });
    let mut actual = json!({ "range": range, "fresh": fresh, "edited": edited, "relinked": relinked,
        "removed": removed, "removed_again": removed_again, "restored": restored, "errors": errors });
    stable(&mut actual, &mut Vec::new());
    let sample: Value = serde_json::from_str(include_str!(
        "../../../app/tests/fixtures/p-g01/doc-notes.json"
    ))
    .unwrap();
    assert_eq!(actual, sample, "core now returns:\n{actual:#}");
}
