//! Đọc bên trong Truyện ở Lưu trữ và chỗ cũ của cảnh (Bảng ca 10, 11, 11b, 12, 14, 14b).
use lilikan_core::modules::m04_tl::archive_scene;

use super::*;

impl Shelf {
    /// Mọi trang của danh sách, mỗi trang `limit` hàng.
    fn pages(&self, mut request: Value, limit: i64) -> Vec<Value> {
        let mut rows = vec![];
        request["limit"] = json!(limit);
        loop {
            let mut page = self.app().call("vault_archive_list", request.clone());
            rows.append(page["items"].as_array_mut().unwrap());
            if page["next"].is_null() {
                return rows;
            }
            request["after"] = page["next"].take();
        }
    }
    fn inside(&self, limit: i64) -> Vec<Value> {
        self.pages(json!({"story_id":self.case.story}), limit)
    }
}

fn ids(rows: &[Value]) -> Vec<Value> {
    rows.iter().map(|row| row["object_id"].clone()).collect()
}

// Ca 12 và hàng của chính Truyện.
#[test]
fn the_shared_list_marks_items_whose_story_is_stored() {
    let f = Shelf::new();
    f.leave();
    let chapter = json!(f.case.chapters[0]);
    f.app()
        .call("vault_archive", f.case.archive(f.case.chapters[0]));
    assert_eq!(f.row(&chapter).get("story_archived"), None);
    f.archive();
    let row = f.row(&chapter);
    assert_eq!(row["story_archived"], true);
    assert_eq!(
        (&row["story_title"], &row["root_id"]),
        (&json!("Bến Vắng"), &chapter)
    );
    let story = f.row(&f.story());
    assert_eq!(story["item_kind"], "story");
    assert_eq!(story["title"], "Bến Vắng");
    assert_eq!(story["root_id"], f.story());
    assert_eq!(story.get("story_archived"), None);
    let list = f.app().call("vault_archive_list", json!({"limit":200}));
    assert_eq!(
        list["counts"],
        json!([{"item_kind":"chapter","count":1},{"item_kind":"story","count":1}])
    );
    f.restore();
    assert_eq!(f.row(&f.story()), Value::Null);
    assert_eq!(f.row(&chapter).get("story_archived"), None);
}

// Ca 11b: Quyển rồi Chương, bản thảo của nó, mục ngoài Quyển, hồ sơ, ý; cắt trang ở đâu cũng không lặp, không sót.
#[test]
fn a_stored_story_lists_everything_inside_in_telling_order() {
    let f = Shelf::new();
    let (context, volume) = (json!(f.case.context), json!(f.case.volume));
    let inner = f.made(
        "ed_doc_create",
        json!({"context_id":context,"title":"Nháp trong Quyển","doc_kind":"prose",
               "language_tag":"vi","volume_id":volume}),
    )["doc_id"]
        .clone();
    f.leave();
    let own = json!(f.case.chapters[3]);
    f.app()
        .call("vault_archive", f.case.archive(f.case.chapters[3]));
    let story = json!({"story_id":f.story(),"limit":200});
    let in_use = f.app().invoke("vault_archive_list", story.clone());
    assert_eq!(in_use.unwrap_err()["code"], "notfound.object");
    f.store();

    let rows = f.inside(200);
    let c: Vec<_> = f.case.chapters.iter().map(|id| json!(id)).collect();
    let mut expected = vec![volume, c[2].clone(), c[3].clone(), c[4].clone(), inner];
    expected.extend([c[0].clone(), c[1].clone(), f.draft.clone()]);
    assert_eq!(ids(&rows)[..8], expected);
    let kinds: Vec<_> = rows[8..]
        .iter()
        .map(|row| row["item_kind"].clone())
        .collect();
    assert_eq!(
        kinds,
        ["wiki_profile", "wiki_profile", "wiki_profile", "idea"]
    );
    assert_eq!(rows[11]["object_id"], f.idea);
    assert_eq!(rows[9]["title"], "Lão Lục");
    for limit in 1..=5 {
        assert_eq!(f.inside(limit), rows, "page of {limit}");
    }
    // Mục cất riêng giữ lượt của nó, mục khác đi theo Truyện.
    for row in &rows {
        let root = if row["object_id"] == own {
            &own
        } else {
            &f.story()
        };
        assert_eq!(row["root_id"], *root);
        assert_eq!(row["story_archived"], true);
    }
    let count = |page: &Value, kind: &str| {
        let counts = page["counts"].as_array().unwrap().clone();
        let found = counts.into_iter().find(|row| row["item_kind"] == kind);
        found.unwrap()["count"].clone()
    };
    let page = f.app().call("vault_archive_list", story.clone());
    assert_eq!(
        (count(&page, "chapter"), count(&page, "doc")),
        (json!(5), json!(2))
    );
    let mut only = story.clone();
    only["item_kinds"] = json!(["idea"]);
    assert_eq!(
        ids(f.app().call("vault_archive_list", only)["items"]
            .as_array()
            .unwrap()),
        std::slice::from_ref(&f.idea)
    );
    let mut both = story;
    both["scope_id"] = f.story();
    let error = f.app().invoke("vault_archive_list", both).unwrap_err();
    assert_eq!(
        (&error["code"], &error["fields"][0]["field"]),
        (&json!("input.invalid"), &json!("story_id"))
    );
}

// Ca 11: đọc chữ của Chương, bản thảo trong Truyện ở Lưu trữ mà không khôi phục gì.
#[test]
fn a_chapter_of_a_stored_story_opens_read_only() {
    let f = Shelf::new();
    let (chapter, own) = (json!(f.case.chapters[2]), json!(f.case.chapters[1]));
    let doc = f.case.doc(f.case.chapters[2]);
    let expected = f
        .app()
        .open_main(&json!({"context_id":f.case.context,"doc_id":doc}));
    f.leave();
    f.app()
        .call("vault_archive", f.case.archive(f.case.chapters[1]));
    let read = |object: &Value| {
        f.app()
            .invoke("vault_archive_doc_get", json!({"object_id":object}))
    };
    assert_eq!(read(&chapter).unwrap_err()["code"], "notfound.object");
    f.store();
    let found = read(&chapter).unwrap();
    assert_eq!(
        (&found["doc_id"], &found["content"]),
        (&doc, &expected["content"])
    );
    for object in [&own, &f.draft] {
        read(object).unwrap();
    }
    // Doc của Chương chỉ đọc qua Chương; Quyển, ý, hồ sơ không có bản văn ở lệnh này.
    assert_eq!(read(&doc).unwrap_err()["code"], "notfound.object");
    for object in [&json!(f.case.volume), &f.idea, &f.profiles[0]] {
        assert_eq!(read(object).unwrap_err()["code"], "input.invalid");
    }
    assert_eq!(f.row(&f.story())["object_id"], f.story());
}

// Ca 11b: hồ sơ và ý sao chép sang Truyện khác được, trừ mục đã cất riêng từ trước.
#[test]
fn records_of_a_stored_story_can_be_copied_out() {
    let f = Shelf::new();
    let spare =
        f.made("idea_create", json!({"scope_id":f.story(),"body":"Gió"}))["idea_id"].clone();
    f.made("idea_archive", json!({"idea_id":spare}));
    f.made("wiki_profile_archive", json!({"profile_id":f.profiles[1]}));
    let copy_idea = |idea: &Value| json!({"idea_id":idea,"scope_id":f.other});
    let copy_profile = |profile: &Value| json!({"profile_id":profile,"story_id":f.other});
    let refuse = || {
        for (command, request) in [
            ("idea_copy", copy_idea(&spare)),
            ("wiki_profile_copy", copy_profile(&f.profiles[1])),
        ] {
            assert_eq!(
                f.fail(command, request)["code"],
                "conflict.state",
                "{command}"
            );
        }
    };
    refuse();
    f.archive();
    refuse();
    for idea in [&f.idea, &spare] {
        f.app().call("idea_get", json!({"idea_id":idea}));
    }
    for profile in &f.profiles {
        f.app()
            .call("wiki_profile_get", json!({"profile_id":profile}));
    }
    let idea = f.made("idea_copy", copy_idea(&f.idea))["idea_id"].clone();
    let copied = f.app().call("idea_get", json!({"idea_id":idea}));
    assert_eq!(copied["idea"]["body"], "Mưa đêm");
    let profile = f.made("wiki_profile_copy", copy_profile(&f.profiles[0]))["profile_id"].clone();
    let copied = f
        .app()
        .call("wiki_profile_get", json!({"profile_id":profile}));
    assert_eq!(
        (&copied["title"], &copied["scope_id"]),
        (&json!("Lão Lục"), &f.other)
    );
}

// Hồ sơ đã gộp không đổi trạng thái nên phải tự loại: chỉ hồ sơ giữ lại có hàng và được đếm.
#[test]
fn a_merged_profile_is_neither_listed_nor_counted() {
    let f = Shelf::new();
    let [kept, gone] = &f.profiles;
    let pair = json!({"source_id":gone,"destination_id":kept});
    let stamp = f.app().call("wiki_merge_preview", pair.clone())["stamp"].clone();
    let mut merge = pair;
    merge["stamp"] = stamp;
    f.made("wiki_profile_merge", merge);
    let preview = f
        .app()
        .call("vault_archive_preview", json!({"object_id":f.story()}));
    assert_eq!(preview["profiles"], 2);
    f.archive();
    let rows = f.inside(200);
    let profiles = rows.iter().filter(|row| row["item_kind"] == "wiki_profile");
    assert_eq!(profiles.count(), 2);
    assert!(ids(&rows).contains(kept) && !ids(&rows).contains(gone));
}

// Ca 14, 14b: hai cảnh cùng tên phân biệt được bằng Chương, Quyển; cảnh về được khi Chương còn ở Lưu trữ.
#[test]
fn stored_scenes_say_where_they_were() {
    let f = Shelf::new();
    let [outside, inside] = [f.case.scenes[0], f.case.scenes[1]];
    f.leave();
    let library = json!(f.library_context);
    let timeline = f.made(
        "tl_timeline_create",
        json!({"context_id":library,"name":"Phả hệ"}),
    );
    let alone = f.made(
        "tl_scene_create",
        json!({"context_id":library,"timeline_id":timeline["timeline"]["timeline_id"],
               "fields":{"title":"Cảnh","summary":"Lễ giỗ"},
               "position":{"volume_id":null,"before_scene_id":null}}),
    )["scene_id"]
        .clone();
    for scene in [outside, inside] {
        f.app().call("tl_scene_archive", f.case.on_scene(scene));
    }
    // Gọi thẳng lõi: `tl_scene_archive` nay từ chối cảnh của Timeline độc lập ở điểm nối của Dữ kiện theo mốc.
    let context = serde_json::from_value(library).unwrap();
    archive_scene(&f.case.vault(), context, id(&alone), OpId::new(), 5).unwrap();
    let chapter = |index: usize| {
        json!({"chapter_id":f.case.chapters[index],"number":index + 1,
               "title":format!("Chương {}", index + 1)})
    };
    let row = f.row(&json!(outside));
    assert_eq!(
        (&row["chapter"], &row["chapter_archived"]),
        (&chapter(1), &json!(false))
    );
    assert_eq!((&row["volume"], row.get("timeline")), (&Value::Null, None));
    let row = f.row(&json!(inside));
    assert_eq!(row["chapter"], chapter(2));
    assert_eq!(row["volume"]["volume_id"], json!(f.case.volume));
    let row = f.row(&alone);
    assert_eq!(
        (&row["summary"], &row["timeline"]),
        (&json!("Lễ giỗ"), &json!("Phả hệ"))
    );
    assert_eq!(
        (row.get("chapter"), row.get("chapter_archived")),
        (None, None)
    );

    f.app()
        .call("vault_archive", f.case.archive(f.case.chapters[2]));
    assert_eq!(f.row(&json!(inside))["chapter_archived"], true);
    let restore = |scene: Uuid| f.app().call("tl_scene_restore", f.case.on_scene(scene));
    assert_eq!(restore(inside), json!({"archived_chapter":chapter(2)}));
    assert_eq!(restore(outside), json!({}));
}

// Ca 10: 3.000 Chương. Bản gỡ lỗi chậm hơn bản phát hành nhiều lần nên giới hạn 1 giây ở đây là mức chặt hơn.
#[test]
fn a_story_of_three_thousand_chapters_is_stored_at_once() {
    let f = Shelf::new();
    f.leave();
    f.case.write(|tx| {
        let (story, context) = (f.case.story.to_bytes(), f.case.context.to_bytes());
        for index in 0..2_995 {
            let id = Uuid::new_v4();
            tx.execute(
                "INSERT INTO objects (object_id,kind,owner_part,owner_scope_id,created_utc_ms,updated_utc_ms)
                 SELECT ?1,kind,owner_part,owner_scope_id,1,1 FROM objects WHERE object_id=?2",
                rusqlite::params![id.as_bytes(), f.case.chapters[0].as_bytes()],
            )?;
            tx.execute(
                "INSERT INTO chapters (chapter_id,story_id,title,created_utc_ms) VALUES (?1,?2,?3,1)",
                rusqlite::params![id.as_bytes(), story, format!("Chương dài {index}")],
            )?;
            tx.execute(
                "INSERT INTO chapter_placements (context_id,chapter_id,story_id,sort_key) VALUES (?1,?2,?3,?4)",
                rusqlite::params![context, id.as_bytes(), story, format!("z{index:05}")],
            )?;
        }
        Ok(())
    });
    let timed = |command: &str, request: Value| {
        let start = std::time::Instant::now();
        let made = f.app().call(command, request);
        let spent = start.elapsed();
        assert!(
            spent < std::time::Duration::from_secs(1),
            "{command}: {spent:?}"
        );
        made
    };
    timed("vault_archive_preview", json!({"object_id":f.story()}));
    timed("vault_archive", f.case.archive(f.case.story.0));
    let page = timed(
        "vault_archive_list",
        json!({"story_id":f.story(),"limit":200}),
    );
    assert_eq!(
        page["counts"][0],
        json!({"item_kind":"chapter","count":3_000})
    );
    let chapters = f.pages(json!({"story_id":f.story(),"item_kinds":["chapter"]}), 200);
    assert_eq!(chapters.len(), 3_000);
    let numbers: Vec<_> = chapters[3..]
        .iter()
        .map(|row| row["number"].as_i64().unwrap())
        .collect();
    assert!(numbers[2..].is_sorted());
    timed("vault_restore", f.case.restore(f.case.story.0));
}
