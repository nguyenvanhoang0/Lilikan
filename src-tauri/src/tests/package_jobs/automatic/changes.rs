//! Bảng ca P-C47, phần 2: sửa ngoài bản văn cũng được tự sao lưu, qua IPC và luồng hẹn giờ thật.

use lilikan_core::{
    common::id::StoryId,
    foundation::n6_framework::configuration::{
        CfgModuleSetReq, ModuleChange, ModuleLevel, ScopeTarget, cfg_module_set,
    },
};

use super::{
    library::{create_goal, reopened},
    *,
};

/// Chờ ngừng gõ của P-E97.
const PAUSE: u64 = 10;

/// Một chỗ sửa ngoài bản văn của Truyện: tên, lệnh, yêu cầu.
type Edit = (&'static str, &'static str, Value);

impl Desk {
    /// Giao diện báo vừa vào màn của một Truyện, hay màn chung.
    fn enter(&self, story: Option<&Value>) {
        let mut req = json!({"op_id": Uuid::new_v4(), "trigger": "screen_changed"});
        if let Some(story) = story {
            req["scope"] = json!({ "story_id": story });
        }
        self.app.call("vault_backup_auto", req);
    }

    fn story_captures(&self) -> usize {
        self.codec.story_captures.load(Ordering::Acquire)
    }

    fn captures(&self) -> usize {
        self.codec.registered.load(Ordering::Acquire)
    }

    fn profile(&self, scope: &Value, title: &str) -> Uuid {
        let op = Uuid::new_v4();
        self.app.call(
            "wiki_profile_create",
            json!({"op_id": op, "scope_id": scope, "title": title,
                   "type_codes": ["character"]}),
        );
        op
    }

    fn story_idea(&self, story: &Value, title: &str) {
        self.app.call(
            "idea_create",
            json!({"scope_id": story, "op_id": Uuid::new_v4(), "title": title, "body": "Mưa"}),
        );
    }

    fn story_scopes(&self) -> Vec<Uuid> {
        self.published()
            .into_iter()
            .map(|(scope, _)| scope)
            .collect()
    }

    /// Bật mọi phần mà ca 6, 8 sửa ở một Truyện.
    fn use_story_modules(&self, story: &Value) {
        let set = |change| {
            cfg_module_set(
                &self.state().session().unwrap().vault,
                CfgModuleSetReq {
                    op_id: OpId::new(),
                    target: ScopeTarget::Story(StoryId(id(story))),
                    change,
                },
                crate::state::utc_now_ms().unwrap(),
            )
            .unwrap();
        };
        for (code, level) in [
            ("m02_wiki", ModuleLevel::Basic),
            ("m04_tl", ModuleLevel::Basic),
            ("m05_cal", ModuleLevel::Basic),
            ("m06_prop", ModuleLevel::Basic),
            ("m10_tr", ModuleLevel::Adv),
        ] {
            set(ModuleChange::Module {
                module_code: code.into(),
                level: level.into(),
            });
        }
        for feature in ["wiki.rel", "wiki.prop", "tl.cal", "lang.pair", "lang.term"] {
            set(ModuleChange::Feature {
                feature_key: feature.into(),
                enabled: true.into(),
            });
        }
    }

    /// Mỗi chỗ sửa của ca 6, theo thứ tự chỗ sau dùng được dữ liệu của chỗ trước.
    fn edits(&self, chapter: &Chapter) -> Vec<Edit> {
        let (story, context) = (&chapter.story, &chapter.target["context_id"]);
        let (first, second) = (
            self.profile(story, "Lão Lục"),
            self.profile(story, "Tiểu Thất"),
        );
        self.app.call(
            "rel_type_seed",
            json!({"op_id": Uuid::new_v4(), "story_id": story}),
        );
        let types = self.app.call(
            "rel_type_list",
            json!({"story_id": story, "include_removed": false}),
        )["types"]
            .clone();
        let op = Uuid::new_v4;
        let nowhere = json!({"before_story": true, "chapter_id": null, "scene_id": null});
        vec![
            (
                "profile",
                "wiki_profile_summary_set",
                json!({"op_id": op(), "profile_id": first, "summary": "Người canh sông"}),
            ),
            (
                "scene",
                "tl_scene_create",
                json!({"op_id": op(), "context_id": context, "timeline_name": "Timeline chính",
                       "fields": {"title": "Cảnh bến sông"},
                       "position": {"volume_id": null, "before_scene_id": null}}),
            ),
            (
                "calendar",
                "cal_create",
                json!({"op_id": op(), "story_id": story, "template_code": "greg",
                       "name": "Lịch", "anchor": 0}),
            ),
            (
                "relation",
                "rel_create",
                json!({"op_id": op(), "context_id": context, "type_id": types[0]["type_id"],
                       "source_id": first, "target_id": second, "variant": null, "note": null,
                       "important": null, "spans": []}),
            ),
            (
                "proposition",
                "prop_create",
                json!({"op_id": op(), "context_id": context, "question": "Ai giữ chìa khóa?",
                       "note": "", "start": nowhere, "participants": [], "first_turn": null,
                       "answers": [{"text": "Lão Lục", "is_final": false}]}),
            ),
            (
                "idea",
                "idea_create",
                json!({"scope_id": story, "op_id": op(), "title": "Mưa", "body": "Mưa"}),
            ),
            (
                "term",
                "tr_term_save",
                json!({"op_id": op(), "story_id": story, "term_id": null, "source_lang": "vi",
                       "target_lang": "en", "source_text": "Lão Lục", "target_text": "Old Six",
                       "note": null, "profile_id": null}),
            ),
        ]
    }
}

/// Kho có `count` Truyện đã được sao lưu, gói Toàn Thư viện vừa chụp, không còn gì chờ.
fn settled_stories(count: usize) -> (tempfile::TempDir, PathBuf, Desk, Vec<Chapter>) {
    let (root, destination) = root_with_backup();
    let desk = Desk::open(root.path(), "vault");
    desk.choose(&destination);
    let chapters: Vec<_> = (0..count)
        .map(|index| {
            let chapter = desk.chapter();
            desk.save(&chapter.target, &format!("Truyện {index}"), "auto");
            chapter
        })
        .collect();
    desk.report("opened");
    desk.wait_idle();
    desk.rest(PAUSE);
    assert_eq!(desk.published().len(), count);
    assert_eq!(desk.library_policies().len(), 1);
    (root, destination, desk, chapters)
}

#[test]
fn an_edit_outside_the_text_backs_up_its_story() {
    // Ca 6: app không đóng, không lượt lưu bản văn nào.
    let (_root, _destination, desk, chapters) = settled_stories(2);
    let chapter = &chapters[0];
    desk.enter(Some(&chapter.story));
    desk.use_story_modules(&chapter.story);
    let edits = desk.edits(chapter);
    desk.rest(PAUSE);
    for (name, command, req) in edits {
        let before = desk.published().len();
        desk.app.call(command, req);
        desk.rest(PAUSE - 1);
        assert_eq!(desk.published().len(), before, "{name}: too early");
        desk.rest(1);
        let scopes = desk.story_scopes();
        assert_eq!(scopes[before..], [id(&chapter.story)], "{name}");
        desk.rest(180);
        assert_eq!(desk.published().len(), before + 1, "{name}: repeated");
    }
}

#[test]
fn undoing_a_translation_review_is_backed_up_like_recording_it() {
    // Ca 8.
    let (_root, _destination, desk, chapters) = settled_stories(1);
    let chapter = &chapters[0];
    desk.enter(Some(&chapter.story));
    desk.use_story_modules(&chapter.story);
    let (context, source) = (&chapter.target["context_id"], &chapter.target["doc_id"]);
    let revision = desk.app.call(
        "ed_doc_open",
        json!({"context_id": context, "doc_id": source, "pane_id": PANE_ID,
               "is_main_pane": true, "workspace_key": WORKSPACE_KEY}),
    )["revision_id"]
        .clone();
    let made = desk.app.call(
        "tr_translation_create",
        json!({"op_id": Uuid::new_v4(), "context_id": context, "source_doc_id": source,
               "source_revision_id": revision, "language_tag": "en", "title": "Translation"}),
    );
    let row = desk.app.call(
        "tr_translation_list",
        json!({"context_id": context, "source_doc_id": source}),
    )["translations"][0]
        .clone();
    let review = desk.app.call(
        "tr_review_record",
        json!({"op_id": Uuid::new_v4(), "context_id": context,
               "translated_doc_id": made["doc_id"], "translated_version_id": made["version_id"],
               "source_revision_id": revision, "translated_revision_id": row["revision_id"]}),
    );
    desk.rest(PAUSE);
    let before = desk.published().len();
    desk.app.call("tr_review_undo", review);
    desk.rest(PAUSE);
    assert_eq!(desk.story_scopes()[before..], [id(&chapter.story)]);
}

#[test]
fn an_edit_among_twenty_stories_compares_only_its_own() {
    // Ca 9b.
    let (_root, _destination, desk, chapters) = settled_stories(20);
    let story = &chapters[7].story;
    desk.enter(Some(story));
    let (before, captures) = (desk.published().len(), desk.story_captures());
    desk.profile(story, "Lão Lục");
    desk.rest(PAUSE);
    assert_eq!(desk.story_scopes()[before..], [id(story)]);
    assert_eq!(desk.story_captures(), captures + 1);
}

#[test]
fn an_edit_on_a_shared_screen_reaches_the_last_story() {
    // Ca 9c: Truyện A đứng cuối hàng vì được viết trước nhất. Chưa biết màn thì cũng như màn chung.
    for (reported, count) in [(true, 20), (false, 4)] {
        let (_root, _destination, desk, chapters) = settled_stories(count);
        let story = &chapters[0].story;
        if reported {
            desk.enter(Some(&chapters[3].story));
            desk.enter(None);
        }
        let before = desk.published().len();
        desk.story_idea(story, "Ý ở trang chung");
        desk.rest(PAUSE);
        assert_eq!(desk.story_scopes()[before..], [id(story)], "{reported}");
        // Ngừng một lần là hết hàng: không lượt nào chạy thêm.
        let captures = desk.captures();
        desk.rest(180);
        assert_eq!(desk.captures(), captures);
    }
}

#[test]
fn a_shared_edit_lets_the_library_be_compared_again() {
    // Ca 7, 9d: gói Toàn Thư viện quá hạn đã so mà không đổi, rồi chỉ sửa phần dùng chung.
    let (root, destination, desk, _) = settled_stories(1);
    desk.age_library_package(&destination, 25);
    let desk = reopened(root.path(), desk);
    desk.report("opened");
    desk.wait_idle();
    assert_eq!(desk.library_captures(), 1);
    assert_eq!(desk.library_policies().len(), 1);
    desk.enter(None);
    desk.shared_profile("Hồ sơ dùng chung");
    desk.rest(PAUSE);
    assert_eq!(desk.library_captures(), 2);
    assert_eq!(desk.library_policies().len(), 2);

    // Gói vừa chụp còn mới: sửa tiếp thì theo nhịp, chưa chụp lại.
    desk.idea("Ý ở Thư viện");
    desk.rest(PAUSE);
    assert_eq!(desk.library_captures(), 2);
    desk.age_library_package(&destination, 25);
    desk.idea("Ý thứ hai");
    desk.rest(PAUSE);
    assert_eq!(desk.library_policies().len(), 3);
}

#[test]
fn a_library_without_stories_is_compared_after_an_edit() {
    // Kề ca 7: không có phạm vi nào để xếp thì lượt ngừng vẫn phải hỏi nhịp Toàn Thư viện.
    let (root, destination) = root_with_backup();
    let desk = Desk::open(root.path(), "vault");
    desk.choose(&destination);
    desk.chapter();
    desk.idea("Ý đầu tiên");
    desk.rest(PAUSE);
    assert_eq!(desk.library_policies().len(), 1);
}

#[test]
fn looking_around_writes_nothing_to_back_up() {
    // Ca 9: mở xem, đổi khung, tab, cỡ chữ, đổi màn. Bất biến 4.
    let (_root, _destination, desk, chapters) = settled_stories(2);
    let (captures, library) = (desk.captures(), desk.library_captures());
    for chapter in &chapters {
        desk.enter(Some(&chapter.story));
        let doc = desk.app.call(
            "ed_doc_open",
            json!({"context_id": chapter.target["context_id"], "doc_id": chapter.target["doc_id"],
                   "pane_id": PANE_ID, "is_main_pane": true, "workspace_key": WORKSPACE_KEY}),
        );
        desk.app.call(
            "ed_resume_set",
            json!({"op_id": Uuid::new_v4(), "workspace_key": WORKSPACE_KEY,
                   "scope": {"kind": "space"},
                   "point": {"target": chapter.target, "version_id": doc["version_id"],
                             "revision_id": doc["revision_id"], "caret": null,
                             "scroll_ratio": null}}),
        );
        desk.app.call(
            "cfg_local_set",
            json!({"op_id": Uuid::new_v4(), "key": "ed.font_size", "target": null,
                   "value": "large"}),
        );
    }
    desk.enter(None);
    desk.rest(180);
    assert_eq!(desk.captures(), captures);
    assert_eq!(desk.library_captures(), library);
}

#[test]
fn an_edit_waits_for_a_destination_without_failing() {
    // Ca 10: nơi lưu mất thì báo như lượt ngừng gõ, phần đổi còn nguyên cho lần ngừng kế.
    let (root, destination, desk, chapters) = settled_stories(1);
    let story = &chapters[0].story;
    desk.enter(Some(story));
    let away = root.path().join("rút");
    fs::rename(&destination, &away).unwrap();
    desk.profile(story, "Lão Lục");
    desk.rest(PAUSE);
    assert_eq!(desk.list_story(story)["state"], "failed");
    fs::rename(&away, &destination).unwrap();
    let captures = desk.captures();
    desk.rest(180);
    assert_eq!(desk.captures(), captures, "must not retry on its own");

    let before = desk.published().len();
    desk.enter(None);
    desk.shared_profile("Hồ sơ dùng chung");
    desk.rest(PAUSE);
    assert_eq!(desk.story_scopes()[before..], [id(story)]);
}

#[test]
fn an_edit_without_a_usable_destination_is_kept_quietly() {
    // Ca 10: nơi lưu đi theo thư mục kho đang mất thì tạm dừng, không báo lỗi; có lại thì phần đổi được sao lưu.
    let (root, _) = root_with_backup();
    let desk = Desk::open(root.path(), "vault");
    let story = desk.chapter().story;
    desk.report("opened");
    desk.wait_idle();
    desk.rest(PAUSE);
    desk.enter(Some(&story));
    let before = desk.published().len();
    let (folder, away) = (root.path().join("vault"), root.path().join("kho rút"));
    fs::rename(&folder, &away).unwrap();
    desk.profile(&story, "Lão Lục");
    desk.rest(PAUSE);
    fs::rename(&away, &folder).unwrap();
    assert_eq!(desk.published().len(), before);
    assert_eq!(desk.list_story(&story)["failure"], Value::Null);
    desk.enter(None);
    desk.shared_profile("Hồ sơ dùng chung");
    desk.rest(PAUSE);
    assert_eq!(desk.story_scopes()[before..], [id(&story)]);
}

#[test]
fn leaving_the_studio_covers_the_edits_of_the_written_story_only() {
    // Kề ca 6: lượt rời Studio đã chụp cả hồ sơ vừa sửa; phần đổi ở Truyện khác vẫn giữ hẹn giờ.
    let (_root, _destination, desk, chapters) = settled_stories(2);
    let (written, other) = (&chapters[0], &chapters[1]);
    desk.enter(Some(&other.story));
    desk.profile(&other.story, "Tiểu Thất");
    desk.enter(Some(&written.story));
    desk.save(&written.target, "Viết tiếp", "auto");
    desk.profile(&written.story, "Lão Lục");
    let (before, captures) = (desk.published().len(), desk.story_captures());
    desk.report("left_studio");
    desk.wait_idle();
    assert_eq!(desk.story_scopes()[before..], [id(&written.story)]);
    desk.rest(PAUSE);
    assert_eq!(
        desk.story_scopes()[before..],
        [id(&written.story), id(&other.story)]
    );
    assert_eq!(desk.story_captures(), captures + 2);
}

#[test]
fn a_screen_report_keeps_its_first_answer() {
    // Gửi lại muộn không được kéo phạm vi về màn cũ; đổi phạm vi dưới cùng `op_id` thì bị từ chối (MHT-06).
    let (_root, _destination, desk, chapters) = settled_stories(2);
    let first = json!({"op_id": Uuid::new_v4(), "trigger": "screen_changed",
                       "scope": {"story_id": chapters[0].story}});
    desk.app.call("vault_backup_auto", first.clone());
    desk.enter(Some(&chapters[1].story));
    desk.app.call("vault_backup_auto", first.clone());
    let before = desk.published().len();
    desk.profile(&chapters[1].story, "Lão Lục");
    desk.rest(PAUSE);
    assert_eq!(desk.story_scopes()[before..], [id(&chapters[1].story)]);

    let mut other = first;
    other["scope"] = Value::Null;
    let error = desk.app.invoke("vault_backup_auto", other).unwrap_err();
    assert_eq!(error["code"], "conflict.state");
}

#[test]
fn a_goal_and_an_edit_waiting_together_are_both_backed_up() {
    // Kề ca 6 và P-G65 ca 1b: rời Hành trình viết chỉ nhận mục tiêu, phần đổi ngoài bản văn vẫn giữ hẹn giờ.
    for leaves_journey in [true, false] {
        let (root, destination, desk, chapters) = settled_stories(1);
        let story = &chapters[0].story;
        crate::tests::journey::set_enabled(&desk.app, true);
        // Bật Hành trình viết là phần đổi của kho: có gói riêng trước khi xét mục tiêu.
        desk.age_library_package(&destination, 25);
        desk.rest(PAUSE);
        desk.age_library_package(&destination, 25);
        let desk = reopened(root.path(), desk);
        desk.report("opened");
        desk.wait_idle();
        let (stories, libraries) = (desk.published().len(), desk.library_policies().len());
        desk.enter(Some(story));
        desk.profile(story, "Lão Lục");
        create_goal(&desk);
        if leaves_journey {
            desk.report("left_journey");
            desk.wait_idle();
            assert_eq!(desk.library_policies().len(), libraries + 1);
            assert_eq!(desk.published().len(), stories);
        }
        desk.rest(PAUSE);
        assert_eq!(desk.library_policies().len(), libraries + 1);
        assert_eq!(desk.story_scopes()[stories..], [id(story)]);
    }
}
