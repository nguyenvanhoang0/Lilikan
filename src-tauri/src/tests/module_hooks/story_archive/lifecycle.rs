//! Cất, khôi phục và hoàn tác cả một Truyện (Bảng ca 1–10, 13).
use lilikan_core::{common::id::DocId, foundation::n3_editor::DocTarget};

use super::*;
use crate::tests::{
    vault_discovery::{back_up, restore as restore_package},
    wiki::reopen_read_only,
};

impl Shelf {
    /// Mọi đối tượng trừ chính Truyện, cùng các bảng mà một lượt Lưu trữ có thể chạm.
    fn contents(&self) -> Vec<Vec<Value>> {
        let story = self.case.story.0.simple().to_string();
        let objects = format!(
            "SELECT * FROM objects WHERE hex(object_id)<>upper('{story}') ORDER BY object_id"
        );
        let mut queries = vec![objects];
        queries.extend(
            [
                "volumes",
                "chapter_placements",
                "doc_placements",
                "tl_scenes",
                "prop_turns",
                "prop_propositions",
                "review_queue",
                "structure_ops",
                "scope_shared_refs",
                "ideas",
                "wiki_profiles",
            ]
            .map(|table| format!("SELECT * FROM {table} ORDER BY 1,2")),
        );
        (queries.iter())
            .flat_map(|sql| self.case.rows(sql))
            .map(|row| row.iter().map(|cell| json!(format!("{cell:?}"))).collect())
            .collect()
    }
    /// Khung chính lưu một đoạn cho Doc của Truyện.
    fn write(&self, doc: &Value, revision: &Value, text: &str) -> Result<Value, Value> {
        self.write_at(&json!(self.case.context), doc, revision, text)
    }
    fn write_at(
        &self,
        context: &Value,
        doc: &Value,
        revision: &Value,
        text: &str,
    ) -> Result<Value, Value> {
        self.app().invoke(
            "ed_doc_save",
            json!({"op_id":op(),"context_id":context,"doc_id":doc,"pane_id":PANE_ID,
                   "expected_rev":revision,"save_kind":"manual","content":text_content(text)}),
        )
    }
    /// Đích và mã quyền khung chính đang giữ.
    fn grant(&self) -> Option<(DocTarget, Uuid)> {
        let session = self.app().state().session().unwrap();
        let grant = session.lock_grant().unwrap();
        grant.as_ref().map(|held| (held.target, held.token))
    }
    /// Cất Truyện bị từ chối vì khung chính còn giữ `doc`, và khung vẫn giữ đúng quyền cũ.
    fn assert_held_by(&self, doc: &Value) {
        let held = self.grant();
        let error = self.fail("vault_archive", json!({"object_id":self.story()}));
        assert_eq!(error["code"], "conflict.edit_rights");
        let detail: Value = serde_json::from_str(error["detail"].as_str().unwrap()).unwrap();
        assert_eq!(detail, json!({"doc_id":doc}));
        assert!(self.on_shelf());
        assert_eq!(self.grant(), held);
    }
    fn on_shelf(&self) -> bool {
        let shelf = self.app().call("lib_shelf_list", json!({}));
        (shelf["stories"].as_array().unwrap().iter()).any(|row| row["story_id"] == self.story())
    }
}

// Ca 1, 2 và Bất biến 1: không một hàng nào khác của Truyện đổi, kể cả mục đã cất riêng từ trước.
#[test]
fn restoring_brings_back_exactly_what_was_stored() {
    let f = Shelf::new();
    f.leave();
    let own = [f.case.chapters[0], f.case.chapters[1], f.case.chapters[4]];
    for chapter in own {
        f.app().call("vault_archive", f.case.archive(chapter));
    }
    let before = f.contents();
    f.store();
    assert!(!f.on_shelf());
    assert_eq!(f.contents(), before);
    let restored = f.restore();
    assert!(f.on_shelf());
    assert_eq!(f.contents(), before);
    for chapter in own {
        assert_eq!(f.row(&json!(chapter))["root_id"], json!(chapter));
    }

    // Hoàn tác lượt khôi phục đưa Truyện về Lưu trữ; hoàn tác lượt cất là khôi phục.
    let mut undo = f.case.archive(f.case.story.0);
    undo["undo_of_op_id"] = restored.clone();
    f.app().call("vault_archive", undo.clone());
    f.app().call("vault_archive", undo);
    assert!(!f.on_shelf());
    f.restore();
    assert_eq!(f.contents(), before);
    // Lượt khôi phục đầu không còn là lượt mới nhất.
    let stale = json!({"object_id":f.story(),"undo_of_op_id":restored});
    assert_eq!(f.fail("vault_archive", stale)["code"], "conflict.state");
    assert!(f.on_shelf());
}

// Ca 3: khôi phục hay cất riêng một mục khi Truyện còn ở Lưu trữ.
#[test]
fn an_item_cannot_leave_a_stored_story_alone() {
    let f = Shelf::new();
    f.leave();
    let (chapter, scene) = (f.case.chapters[0], f.case.scenes[0]);
    let context = json!(f.case.context);
    f.app().call("vault_archive", f.case.archive(chapter));
    f.made("vault_archive", json!({"object_id":f.draft}));
    f.app()
        .call("lib_volume_delete", f.case.delete_volume("archive"));
    f.made("idea_archive", json!({"idea_id":f.idea}));
    f.made("wiki_profile_archive", json!({"profile_id":f.profiles[0]}));
    f.app().call("tl_scene_archive", f.case.on_scene(scene));
    f.store();
    let stored = f.contents();
    for object in [json!(chapter), f.draft.clone(), json!(f.case.volume)] {
        for outside in [false, true] {
            let request = json!({"object_id":object,"outside_volume":outside});
            f.assert_names_story(&f.fail("vault_restore", request));
        }
    }
    let active = json!(f.case.chapters[1]);
    f.assert_names_story(&f.fail("vault_archive", json!({"object_id":active})));
    f.assert_names_story(&f.fail("idea_restore", json!({"idea_id":f.idea})));
    f.assert_names_story(&f.fail("wiki_profile_restore", json!({"profile_id":f.profiles[0]})));
    let scene = json!({"context_id":context,"scene_id":scene});
    assert_eq!(
        f.fail("tl_scene_restore", scene)["code"],
        "notfound.archived"
    );
    assert_eq!(f.contents(), stored);
    // Lấy lại Truyện rồi thì từng mục về được.
    f.restore();
    f.app().call("vault_restore", f.case.restore(chapter));
    f.made(
        "vault_restore",
        json!({"object_id":f.draft,"outside_volume":false}),
    );
}

// Ca 4: vừa viết xong rồi cất. Chữ đã lưu hết thì khung chính trả quyền, không phải mở Truyện khác trước.
#[test]
fn a_story_just_written_can_be_stored() {
    let f = Shelf::new();
    let doc = f.case.doc(f.case.chapters[3]);
    let revision = f.case.revision(&doc);
    let saved = f.write(&doc, &revision, "Vừa viết xong.").unwrap();
    f.store();
    assert!(!f.on_shelf());
    // Khung cũ hết quyền thật: lượt lưu muộn không ghi vào Truyện đã cất.
    let late = f.write(&doc, &saved["revision_id"], "Muộn.").unwrap_err();
    assert_eq!(late["code"], "conflict.edit_rights");

    f.restore();
    assert_eq!(f.case.revision(&doc), saved["revision_id"]);
    f.write(&doc, &saved["revision_id"], "Viết tiếp.").unwrap();
}

// Ca 4: lượt lưu cuối bị lỗi thì chữ còn ở khung, Truyện không được cất.
#[test]
fn text_that_failed_to_save_keeps_the_story_out_of_the_archive() {
    let f = Shelf::new();
    let doc = f.case.doc(f.case.chapters[3]);
    let revision = f.case.revision(&doc);
    let stale = json!(Uuid::new_v4());
    f.write(&doc, &stale, "Chữ chưa lưu.").unwrap_err();
    f.assert_held_by(&doc);
    // Quyền không bị xả: khung vẫn lưu lại được, lưu xong thì cất được.
    f.write(&doc, &revision, "Chữ chưa lưu.").unwrap();
    f.store();
    assert!(!f.on_shelf());
}

// Ca 4, kề bên: lượt lưu chưa trả kết quả cũng là chữ chưa chắc đã lưu.
#[test]
fn a_save_still_running_keeps_the_story_out_of_the_archive() {
    let f = Shelf::new();
    let doc = f.case.doc(f.case.chapters[3]);
    f.case.revision(&doc);
    let target = DocTarget {
        context_id: f.case.context,
        doc_id: DocId(id(&doc)),
    };
    let session = f.app().state().session().unwrap();
    let saving = session.save_outages.observe(target, || {
        f.assert_held_by(&doc);
        Ok(())
    });
    saving.unwrap();
    f.store();
    assert!(!f.on_shelf());
}

// Ca 4, kề bên: bài ở Truyện khác không cản, kể cả khi lưu lỗi, và khung của bài đó giữ nguyên quyền.
#[test]
fn writing_in_another_story_neither_blocks_nor_loses_its_rights() {
    let f = Shelf::new();
    f.leave();
    let held = f.grant().unwrap();
    let write = |rev: &Value| {
        f.write_at(
            &json!(held.0.context_id),
            &json!(held.0.doc_id),
            rev,
            "Đảo.",
        )
    };
    write(&json!(Uuid::new_v4())).unwrap_err();
    f.store();
    assert!(!f.on_shelf());
    assert_eq!(f.grant(), Some(held));
}

// Ca 4, kề bên: trả quyền rồi mà lượt cất vẫn lỗi thì khung nhận lại quyền và lưu tiếp được.
#[test]
fn rights_come_back_when_storing_fails_after_the_release() {
    let f = Shelf::new();
    let doc = f.case.doc(f.case.chapters[3]);
    let revision = f.case.revision(&doc);
    let session = f.app().state().session().unwrap();
    let codes = RefCell::new(vec!["db.busy", "conflict.edit_rights"]);
    let failed = crate::editor::retry_with_released_rights(&session, || {
        Err::<(), _>(AppError::new(codes.borrow_mut().pop().unwrap()))
    });
    assert_eq!(failed.unwrap_err().code, "db.busy");
    f.write(&doc, &revision, "Viết tiếp.").unwrap();
}

// Ca 5: mục Dùng chung giữ nguyên, chỉ tạm bớt Truyện khỏi danh sách nơi dùng.
#[test]
fn shared_records_of_the_library_are_untouched() {
    let f = Shelf::new();
    let read = || {
        let app = f.app();
        let mut profile = app.call("wiki_profile_get", json!({"profile_id":f.shared_profile}));
        let mut idea = app.call("idea_get", json!({"idea_id":f.shared_idea}));
        let used = [profile["used_in"].take(), idea["used_in"].take()];
        (profile, idea, used)
    };
    let before = read();
    assert!(before.2.iter().all(|used| used[0]["id"] == f.story()));
    f.archive();
    let stored = read();
    assert_eq!((&stored.0, &stored.1), (&before.0, &before.1));
    assert_eq!(stored.2, [json!([]), json!([])]);
    f.restore();
    assert_eq!(read(), before);
}

// Ca 6: Viết tiếp sang điểm kế và chỉ đúng Truyện ở Lưu trữ; lấy lại thì điểm trở về.
#[test]
fn resuming_moves_on_while_the_story_is_stored() {
    let f = Shelf::new();
    let doc = f.case.doc(f.case.chapters[2]);
    let target = json!({"context_id":f.case.context,"doc_id":doc});
    let opened = f.app().open_main(&target);
    let resume = || {
        let scope = json!({"workspace_key":WORKSPACE_KEY,"scope":{"kind":"space"}});
        f.app().call("ed_resume_get", scope)
    };
    f.leave();
    let point = json!({"workspace_key":WORKSPACE_KEY,"scope":{"kind":"space"},
        "point":{"target":target,"version_id":opened["version_id"],
                 "revision_id":opened["revision_id"],"caret":null,"scroll_ratio":null}});
    f.made("ed_resume_set", point.clone());
    let before = resume();
    assert_eq!(before["point"]["target"], target);
    f.store();

    let stored = resume();
    assert_ne!(stored["point"]["target"], target);
    assert_eq!(stored["point_source"], "main_pane");
    f.assert_names_story(&stored["reason"]);
    let item = json!({"kind":"story","id":f.story()});
    assert_eq!(stored["lost_archive_item"], item);
    let recent = stored["recent"].to_string();
    assert!(!recent.contains(&f.case.context.0.to_string()), "{recent}");
    // Khung cũ mở lại hay đặt điểm vào Truyện đã cất đều nhận đúng một lỗi.
    let mut open = target.clone();
    open["pane_id"] = json!(PANE_ID);
    open["is_main_pane"] = json!(true);
    open["workspace_key"] = json!(WORKSPACE_KEY);
    f.assert_names_story(&f.app().invoke("ed_doc_open", open).unwrap_err());
    f.assert_names_story(&f.fail("ed_resume_set", point));

    f.restore();
    assert_eq!(resume(), before);
}

// Ca 6: mục tiêu của Truyện và của Quyển trong Truyện tạm vắng, chỗ ghim của chúng không đổi.
#[test]
fn goals_of_a_stored_story_wait_for_it() {
    let f = Shelf::new();
    let day = "2026-12-30";
    let goal = |measure: &str, scope: Value| {
        f.made(
            "jour_goal_create",
            json!({"measure":measure,"scope":scope,"period":"day","start_day":day,"target":5,"pin":true}),
        );
    };
    goal("words", json!("all"));
    goal("words", json!({"story":f.story()}));
    goal("chapters", json!({"volume":f.case.volume}));
    goal("words", json!({"story":f.other}));
    let ids = |cmd: &str, key: &str| -> Vec<Value> {
        let request = json!({"scope":null,"today":day,"include_archived":false});
        let list = f.app().call(cmd, request)[key].clone();
        let rows = list.as_array().unwrap().iter();
        rows.map(|row| row.get("goal").unwrap_or(row)["goal_id"].clone())
            .collect()
    };
    let (goals, pins) = (
        || ids("jour_goal_list", "goals"),
        || ids("jour_goal_pin_list", "pins"),
    );
    let before = pins();
    assert_eq!(before.len(), 4);
    f.archive();
    let left = vec![before[0].clone(), before[3].clone()];
    assert_eq!((goals().len(), pins()), (2, left.clone()));
    let only = json!({"scope":f.story(),"today":day,"include_archived":false});
    assert_eq!(f.app().call("jour_goal_list", only)["goals"], json!([]));
    // Xếp lại các ghim đang hiện: màn chỉ biết hai ghim này.
    f.made("jour_goal_pin_sort", json!({"goal_ids":[left[1],left[0]]}));
    f.restore();
    let moved = [3, 1, 2, 0].map(|index: usize| before[index].clone());
    assert_eq!(pins(), moved);
    assert_eq!(goals().len(), 4);
}

// Ca 7, 13: hai Truyện cùng tên là chuyện thường, cả khi tạo mới lẫn khi khôi phục.
#[test]
fn a_new_story_may_take_the_name_of_a_stored_one() {
    let f = Shelf::new();
    f.archive();
    f.made(
        "lib_story_update",
        json!({"story_id":f.other,"title":"Bến Vắng"}),
    );
    f.restore();
    let shelf = f.app().call("lib_shelf_list", json!({}));
    let titles: Vec<_> = (shelf["stories"].as_array().unwrap().iter())
        .map(|story| story["title"].clone())
        .collect();
    assert_eq!(titles, ["Bến Vắng", "Bến Vắng"]);
}

// Ca 8: cả kho đi theo gói, Truyện vẫn ở Lưu trữ và vẫn lấy lại được; xuất riêng Truyện đó bị từ chối.
#[test]
fn a_whole_vault_backup_keeps_the_story_stored() {
    let f = Shelf::new();
    f.app()
        .call("vault_archive", f.case.archive(f.case.chapters[0]));
    f.archive();
    let packages = f.case.root.path().join("packages");
    let folder = f.case.root.path().join("restored");
    let export = f.case.root.path().join("export");
    for path in [&packages, &folder, &export] {
        std::fs::create_dir(path).unwrap();
    }
    let receipt = back_up(f.app(), &packages);
    let package = std::path::Path::new(receipt["directory"].as_str().unwrap()).join("package");
    let target = Harness::with_picker(&f.case.root.path().join("other"), Some(folder.clone()));
    let done = restore_package(&target, Uuid::new_v4(), &json!(package), &folder);
    assert_eq!(done["phase"], "done", "{done}");
    target.open_vault();
    let list = |app: &Harness| {
        let all = app.call("vault_archive_list", json!({"limit":200}));
        let inside = json!({"story_id":f.case.story,"limit":200});
        (all, app.call("vault_archive_list", inside))
    };
    assert_eq!(list(&target), list(f.app()));
    target.call("vault_restore", f.case.restore(f.case.story.0));
    let story = target.call("lib_story_get", json!({"story_id":f.case.story}));
    assert_eq!(story["story"]["title"], "Bến Vắng");

    let request = json!({"story_id":f.case.story,"context_id":null,"scope":"Story",
        "include_archived":true,"replace_existing":false,"directory":export});
    assert_eq!(f.fail("vault_export", request)["code"], "notfound.archived");
}

// Ca 9 và Bất biến 3: gửi lại không ghi thêm; mã lượt không dùng cho việc khác; kho chỉ đọc từ chối.
#[test]
fn resending_changes_nothing_and_a_read_only_vault_refuses() {
    let f = Shelf::new();
    f.leave();
    let count = || f.case.number("SELECT count(*) FROM archive_ops");
    let start = count();
    let archive = f.case.archive(f.case.story.0);
    let restore = f.case.restore(f.case.story.0);
    for (command, request) in [("vault_archive", &archive), ("vault_restore", &restore)] {
        let made = f.app().call(command, request.clone());
        assert_eq!(f.app().call(command, request.clone()), made);
    }
    assert_eq!(count(), start + 2);
    // Gửi lại lượt cất sau khi đã khôi phục vẫn là lượt cũ, không cất lần nữa.
    f.app().call("vault_archive", archive.clone());
    assert!(f.on_shelf());
    let mut reused = f.case.restore(f.case.story.0);
    reused["op_id"] = archive["op_id"].clone();
    let error = f.app().invoke("vault_restore", reused).unwrap_err();
    assert_eq!(error["code"], "conflict.state");
    let again = f.fail(
        "vault_restore",
        json!({"object_id":f.story(),"outside_volume":false}),
    );
    assert_eq!(again["code"], "conflict.state");

    reopen_read_only(f.app());
    let error = f.fail("vault_archive", json!({"object_id":f.story()}));
    assert_eq!(error["code"], "vault.read_only");
}

// Bản xem trước đếm mục đang dùng, bỏ mục đã cất riêng.
#[test]
fn the_preview_counts_what_leaves_with_the_story() {
    let f = Shelf::new();
    let preview = || {
        let request = json!({"object_id":f.story()});
        f.app().call("vault_archive_preview", request)
    };
    let all = json!({"item_kind":"story","title":"Bến Vắng","volumes":1,"chapters":5,"drafts":1,
        "ideas":1,"profiles":3});
    assert_eq!(preview(), all);
    f.leave();
    f.app()
        .call("vault_archive", f.case.archive(f.case.chapters[0]));
    f.made("idea_archive", json!({"idea_id":f.idea}));
    f.made("vault_archive", json!({"object_id":f.draft}));
    let mut fewer = all;
    for (key, count) in [("chapters", 4), ("drafts", 0), ("ideas", 0)] {
        fewer[key] = json!(count);
    }
    assert_eq!(preview(), fewer);
}
