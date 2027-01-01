//! Chương đầu tiên của một Quyển trống qua IPC (P-G74).
use super::*;

/// Truyện có ba Quyển đặt tên sẵn, chưa có Chương.
struct Outline {
    app: Harness,
    story: Value,
    context: Value,
    volumes: [Value; 3],
}

impl Outline {
    fn new(root: &Path) -> Self {
        let folder = root.join("vault");
        std::fs::create_dir(&folder).unwrap();
        let app = Harness::with_picker(&root.join("data"), Some(folder));
        app.open_vault();
        let story = app.call("lib_story_create", json!({ "op_id": op() }))["story_id"].clone();
        let context = app.call("lib_story_get", json!({ "story_id": story }))["context_id"].clone();
        let volumes = ["Một", "Hai", "Ba"].map(|title| {
            let id = app.call(
                "lib_volume_create",
                json!({ "op_id": op(), "story_id": story }),
            )["volume_id"]
                .clone();
            app.call(
                "lib_volume_update",
                json!({ "op_id": op(), "story_id": story, "volume_id": id, "title": title }),
            );
            id
        });
        Self {
            app,
            story,
            context,
            volumes,
        }
    }

    /// Chương có tên, để lượt tạo sau không mở lại nó.
    fn chapter(&self, volume: &Value, title: &str) -> Value {
        let created = self.app.call(
            "lib_chapter_create",
            json!({ "op_id": op(), "story_id": self.story, "context_id": null, "volume_id": volume }),
        );
        self.app.call(
            "lib_chapter_update",
            json!({
                "op_id": op(), "story_id": self.story,
                "chapter_id": created["chapter_id"], "title": title
            }),
        );
        created
    }

    fn list(&self) -> Value {
        self.app.call(
            "lib_chapter_list",
            json!({ "story_id": self.story, "context_id": null, "scope": "story", "volume_id": null }),
        )
    }

    /// Số và tên của từng Chương theo thứ tự kể.
    fn shown(&self) -> Vec<String> {
        self.list()["chapters"]
            .as_array()
            .unwrap()
            .iter()
            .map(|item| format!("{} {}", item["chapter_no"], item["title"].as_str().unwrap()))
            .collect()
    }
}

// Nghiệm thu P-G74 ca 1, 6, 11: viết Quyển 3 trước, rồi thêm Chương vào Quyển 1 và tạo Chương từ bản thảo ở Quyển 2.
#[test]
fn volumes_written_out_of_order_are_told_in_order() {
    let root = tempfile::tempdir().unwrap();
    let outline = Outline::new(root.path());
    let [first, second, third] = &outline.volumes;
    let climax: Vec<_> = (1..=10)
        .map(|number| outline.chapter(third, &format!("Cao trào {number}")))
        .collect();
    let keys = |outline: &Outline| -> Vec<(Value, Value)> {
        outline.list()["chapters"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|item| item["volume_id"] == *third)
            .map(|item| (item["chapter_id"].clone(), item["sort_key"].clone()))
            .collect()
    };
    let before = keys(&outline);

    let opening = outline.chapter(first, "Mở đầu");
    assert_eq!(opening["chapter_no"], 1);
    assert_eq!(opening["renumbered_count"], 10);

    let draft = outline.app.call(
        "ed_doc_create",
        json!({
            "op_id": op(), "context_id": outline.context, "volume_id": null,
            "title": "Giữa truyện", "doc_kind": "prose", "language_tag": "vi"
        }),
    );
    outline.app.call(
        "lib_draft_to_chapter",
        json!({
            "op_id": op(), "context_id": outline.context, "doc_id": draft["doc_id"],
            "volume_id": second, "after_chapter_id": null
        }),
    );

    let mut wanted = vec!["1 Mở đầu".to_owned(), "2 Giữa truyện".to_owned()];
    wanted.extend((1..=10).map(|number| format!("{} Cao trào {number}", number + 2)));
    assert_eq!(outline.shown(), wanted);
    // Chương đã có giữ nguyên ID và khóa: mọi thứ gắn theo Chương không phải dời.
    assert_eq!(keys(&outline), before);
    assert_eq!(before[0].0, climax[0]["chapter_id"]);
}

// Nghiệm thu P-G74 ca 7b: ba lượt dời do hộp Dời tính (`renumber.test.js`), Hoàn tác trả đúng số cũ.
#[test]
fn scattered_chapters_moved_into_an_empty_volume_stand_together_and_undo() {
    let root = tempfile::tempdir().unwrap();
    let outline = Outline::new(root.path());
    let [first, second, third] = &outline.volumes;
    let [e, d, c, b, a] = [
        (&Value::Null, "e"),
        (third, "d"),
        (&Value::Null, "c"),
        (second, "b"),
        (&Value::Null, "a"),
    ]
    .map(|(volume, title)| {
        let id = outline.chapter(&Value::Null, title)["chapter_id"].clone();
        // Dựng ngược từ cuối lên: mỗi Chương dời lên đầu Truyện, vào đúng Quyển của nó.
        let head = outline.list()["chapters"][0]["chapter_id"].clone();
        let before = if head == id { Value::Null } else { head };
        outline.app.call(
            "lib_chapter_move",
            json!({
                "op_id": op(), "story_id": outline.story, "context_id": null,
                "chapter_id": id, "volume_id": volume, "before_chapter_id": before
            }),
        );
        id
    });
    let before = outline.list();
    assert_eq!(outline.shown(), ["1 a", "2 b", "3 c", "4 d", "5 e"]);

    let move_op = op();
    outline.app.call(
        "lib_chapters_move",
        json!({
            "op_id": move_op, "story_id": outline.story, "context_id": outline.context,
            "stamp": before["stamp"], "volume": { "kind": "existing", "volume_id": first },
            "moves": [
                { "chapter_id": e, "before_chapter_id": b },
                { "chapter_id": c, "before_chapter_id": e },
                { "chapter_id": a, "before_chapter_id": c }
            ]
        }),
    );
    assert_eq!(outline.shown(), ["1 a", "2 c", "3 e", "4 b", "5 d"]);
    let moved = outline.list();
    for (index, volume) in [first, first, first, second, third].into_iter().enumerate() {
        assert_eq!(&moved["chapters"][index]["volume_id"], volume);
    }
    assert_eq!(moved["chapters"][4]["chapter_id"], d);

    outline.app.call(
        "lib_chapters_move_undo",
        json!({ "op_id": op(), "move_op_id": move_op }),
    );
    assert_eq!(outline.list(), before);
}
