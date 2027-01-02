//! Mọi lệnh `query` của danh mục, gọi trước khi cất Truyện, lúc Truyện ở Lưu trữ và sau khi khôi phục.
use super::*;

/// Điều lệnh phải làm khi Truyện nó nhắm tới đang ở Lưu trữ.
#[derive(Clone, Copy, Debug, PartialEq)]
enum WhenStored {
    /// Từ chối `notfound.archived`: khung cũ của Truyện tự đóng.
    Refuses,
    /// Danh sách nhiều Truyện: hàng của Truyện này vắng mặt.
    Hides,
    /// Đọc theo ID con, theo lịch sử hay không dính Truyện: trả như trước.
    Reads,
    /// Trả khác trước, có phép so riêng trong ca.
    Differs,
}
use WhenStored::*;

/// Không gọi trong lượt quét, kèm lý do.
const SKIPPED: [(&str, &str); 7] = [
    ("vault_folder_pick", "opens a file dialog"),
    ("vault_folder_show", "opens the file manager"),
    ("vault_replaced_folder_show", "opens the file manager"),
    ("vault_job_status", "takes a job, not a story"),
    ("lib_image_read", "takes an image file, not a story"),
    ("jour_note_list", "takes a writing session, not a story"),
    ("tl_arc_list", "not registered yet"),
];

/// Lệnh và yêu cầu nhắm vào Truyện sắp cất.
fn requests(f: &Shelf) -> Vec<(&'static str, WhenStored, Value)> {
    let c = &f.case;
    let app = f.app();
    let (s, x) = (f.story(), json!(c.context));
    let (volume, chapter, scene) = (json!(c.volume), json!(c.chapters[2]), json!(c.scenes[1]));
    let doc = c.doc(c.chapters[2]);
    let revision = c.revision(&doc);
    let made = |cmd: &str, req: Value| f.made(cmd, req);
    let [a, b] = &f.profiles;
    let day = "2026-12-30";

    let copy = made(
        "lib_draft_copy",
        json!({"doc_id":doc,"title":"Bản sao","to":{"story_id":s}}),
    )["doc_id"]
        .clone();
    made("rel_type_seed", json!({"story_id":s}));
    let types = app.call(
        "rel_type_list",
        json!({"story_id":s,"include_removed":false}),
    );
    let kind = types["types"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["name"] == "bạn của")
        .unwrap()["type_id"]
        .clone();
    let relation = made(
        "rel_create",
        json!({"context_id":x,"type_id":kind,"source_id":a,"target_id":b,"variant":null,
               "note":null,"important":null,"spans":[]}),
    )["written"]["relation"]["relation_id"]
        .clone();
    let ranks = made(
        "rel_rank_system_create",
        json!({"story_id":s,"name":"Cảnh giới","applies_to":"character"}),
    )["system_id"]
        .clone();
    let skills = made(
        "rel_skill_tree_create",
        json!({"story_id":s,"name":"Kiếm pháp"}),
    )["tree_id"]
        .clone();
    let calendar = made(
        "cal_create",
        json!({"story_id":s,"template_code":"greg","name":"Lịch","anchor":0}),
    )["calendar_id"]
        .clone();
    let events = ["Lũ về", "Cháy nhà"].map(|title| {
        made(
            "cal_event_create",
            json!({"context_id":x,"title":title,"summary":null}),
        )["event_id"]
            .clone()
    });
    made(
        "idea_use_attach",
        json!({"idea_id":f.shared_idea,"target_id":chapter}),
    );
    let pub_target =
        made("pub_target_create", json!({"story_id":s,"name":"Web"}))["target_id"].clone();
    for (scope, measure) in [
        (json!({"story":s}), "words"),
        (json!({"volume":volume}), "chapters"),
    ] {
        made(
            "jour_goal_create",
            json!({"measure":measure,"scope":scope,"period":"day","start_day":day,
                   "target":5,"pin":true}),
        );
    }
    let goal = app.call(
        "jour_goal_list",
        json!({"scope":s,"today":day,"include_archived":false}),
    )["goals"][0]["goal_id"]
        .clone();
    let milestone = made(
        "jour_milestone_create",
        json!({"scope":{"story":s},"name":"Xong Quyển 1"}),
    )["milestone_id"]
        .clone();
    made("jour_pin_add", json!({"milestone_id":milestone}));
    let proposition = app.call("prop_list", json!({"context_id":x}))["propositions"][0]["proposition"]["proposition_id"].clone();
    let timeline =
        app.call("tl_timeline_list", json!({"context_id":x}))["timelines"][0]["timeline_id"]
            .clone();
    let place = json!({"context_id":x,"doc_id":doc});
    let unit = json!({"mode":"chapter","chapter_id":chapter});
    let search = json!({"query":"Bến","scope":{"kind":"context","context_id":x},"limit":20});
    // Chỉ mục bắt kịp ở luồng nền.
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(15);
    let hit = loop {
        let found = app.call("search_query", search.clone());
        if let Some(hit) = found["hits"]
            .as_array()
            .unwrap()
            .iter()
            .find(|hit| hit["source_id"] == doc)
        {
            break hit.clone();
        }
        assert!(std::time::Instant::now() < deadline, "{found}");
        std::thread::yield_now();
    };
    let at = |extra: Value| {
        let mut req = json!({"context_id":x});
        req.as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        req
    };
    vec![
        ("vault_status", Reads, json!({"path":null})),
        ("vault_last_get", Reads, json!({})),
        ("vault_registry_list", Reads, json!({})),
        ("vault_app_info_get", Reads, json!({})),
        ("vault_workspace_check", Reads, json!({"vault_folder":null})),
        ("vault_archive_list", Differs, json!({"limit":200})),
        (
            "vault_archive_doc_get",
            Differs,
            json!({"object_id":chapter}),
        ),
        ("vault_archive_preview", Refuses, json!({"object_id":s})),
        (
            "vault_backup_list",
            Reads,
            json!({"destination":null,"scope":{"kind":"library"}}),
        ),
        ("lib_shelf_list", Hides, json!({})),
        ("lib_story_get", Refuses, json!({"story_id":s})),
        (
            "lib_chapter_list",
            Refuses,
            json!({"story_id":s,"context_id":null,"scope":"story","volume_id":null}),
        ),
        (
            "lib_review_list",
            Hides,
            json!({"state":"open","limit":200}),
        ),
        (
            "ed_doc_open",
            Refuses,
            json!({"context_id":x,"doc_id":doc,"pane_id":PANE_ID,"is_main_pane":false,"workspace_key":null,"continue_writing":false}),
        ),
        (
            "ed_resume_get",
            Differs,
            json!({"workspace_key":WORKSPACE_KEY,"scope":{"kind":"space"}}),
        ),
        ("ed_layout_get", Reads, json!({})),
        ("ver_list", Reads, place.clone()),
        (
            "lib_chapter_split_preview",
            Refuses,
            json!({"context_id":x,"doc_id":doc,"expected_rev":revision,
                   "paragraph_id":"p-viet","offset":3}),
        ),
        (
            "ver_compare",
            Reads,
            at(json!({"doc_id":doc,"before_revision_id":revision,"after_revision_id":revision})),
        ),
        (
            "ver_revision_get",
            Reads,
            at(json!({"doc_id":doc,"revision_id":revision})),
        ),
        ("search_query", Refuses, search),
        (
            "search_target_resolve",
            Differs,
            json!({"hit":hit,"version":"main_tip"}),
        ),
        ("tr_source_list", Reads, place.clone()),
        (
            "tr_translation_list",
            Reads,
            at(json!({"source_doc_id":doc})),
        ),
        ("tr_draft_list", Reads, at(json!({}))),
        ("tr_term_list", Refuses, json!({"story_id":s,"pair":null})),
        (
            "tr_term_missing_list",
            Refuses,
            json!({"story_id":s,"source_lang":"vi","target_lang":"en"}),
        ),
        (
            "tr_term_copy_preview",
            Refuses,
            json!({"story_id":s,"from":null}),
        ),
        ("idea_get", Reads, json!({"idea_id":f.idea})),
        ("idea_list", Hides, json!({"archived":false,"limit":50})),
        ("idea_tag_list", Reads, json!({"scope_id":s})),
        ("idea_use_list", Differs, json!({"idea_id":f.shared_idea})),
        ("idea_review_open", Reads, json!({"scope_id":s})),
        ("wiki_profile_get", Differs, json!({"profile_id":a})),
        ("wiki_profile_list", Hides, json!({})),
        (
            "wiki_profile_take_over_preview",
            Refuses,
            json!({"profile_id":f.shared_profile,"story_id":s}),
        ),
        (
            "wiki_profile_find",
            Refuses,
            json!({"scope_id":s,"text":"Lão Lục"}),
        ),
        (
            "wiki_profile_search",
            Refuses,
            json!({"scope_id":s,"text":"Lão Lục"}),
        ),
        (
            "wiki_profile_rename_preview",
            Refuses,
            json!({"profile_id":a}),
        ),
        ("wiki_tag_list", Reads, json!({"scope_id":s})),
        ("wiki_definition_list", Refuses, json!({"scope_id":s})),
        (
            "wiki_option_list",
            Reads,
            json!({"scope_id":s,"attribute_code":"gender"}),
        ),
        ("wiki_text_link_list", Refuses, place.clone()),
        ("wiki_citation_list", Reads, json!({"profile_id":a})),
        (
            "wiki_candidate_list",
            Refuses,
            at(json!({"doc_id":doc,"revision_id":revision})),
        ),
        (
            "wiki_review_next",
            Refuses,
            at(json!({"chapter_id":chapter,"profile_id":null})),
        ),
        ("wiki_idea_adoption_list", Reads, json!({"idea_id":f.idea})),
        (
            "wiki_merge_preview",
            Refuses,
            json!({"source_id":a,"destination_id":b}),
        ),
        ("wiki_merge_list", Reads, json!({"profile_id":a})),
        ("tl_view_get", Refuses, at(json!({"timeline_id":timeline}))),
        ("tl_timeline_list", Refuses, at(json!({}))),
        ("tl_timeline_all_list", Hides, json!({})),
        (
            "tl_chapter_scenes_get",
            Refuses,
            at(json!({"chapter_id":chapter})),
        ),
        ("tl_narrative_list", Refuses, json!({"story_id":s})),
        (
            "tl_last_scenes",
            Refuses,
            at(json!({"story_id":s,"limit":3})),
        ),
        (
            "rel_type_list",
            Reads,
            json!({"story_id":s,"include_removed":false}),
        ),
        ("rel_type_removal_preview", Refuses, json!({"type_id":kind})),
        ("rel_list", Refuses, at(json!({"profile_ids":[a]}))),
        (
            "rel_removal_preview",
            Refuses,
            at(json!({"relation_id":relation})),
        ),
        ("rel_removed_list", Refuses, at(json!({"profile_id":a}))),
        (
            "rel_family_get",
            Refuses,
            at(json!({"profile_id":a,"chapter_id":null})),
        ),
        (
            "rel_kinship_get",
            Refuses,
            at(json!({"profile_id":a,"chapter_id":null})),
        ),
        ("rel_place_tree", Refuses, at(json!({"chapter_id":null}))),
        (
            "rel_occupants_list",
            Refuses,
            at(json!({"place_id":a,"chapter_id":null})),
        ),
        ("rel_rank_system_list", Reads, json!({"story_id":s})),
        ("rel_rank_history_get", Refuses, at(json!({"holder_id":a}))),
        (
            "rel_rank_at_get",
            Refuses,
            at(json!({"system_id":ranks,"holder_id":a,"unit":unit})),
        ),
        (
            "rel_rank_holders_get",
            Refuses,
            at(json!({"system_id":ranks,"unit":unit})),
        ),
        ("rel_skill_tree_list", Reads, json!({"story_id":s})),
        ("rel_skill_tree_get", Refuses, json!({"tree_id":skills})),
        (
            "rel_skill_at_get",
            Refuses,
            at(json!({"tree_id":skills,"learner_id":a,"unit":unit})),
        ),
        (
            "rel_skill_learners_get",
            Refuses,
            at(json!({"tree_id":skills,"unit":unit})),
        ),
        (
            "rel_skill_history_get",
            Refuses,
            at(json!({"tree_id":skills,"learner_id":a})),
        ),
        ("cal_list", Reads, json!({"story_id":s})),
        ("cal_get", Refuses, json!({"calendar_id":calendar})),
        ("cal_template_list", Reads, json!({})),
        (
            "cal_removal_preview",
            Reads,
            json!({"calendar_id":calendar}),
        ),
        (
            "cal_convert",
            Refuses,
            json!({"calendar_id":calendar,"items":[{"kind":"from_world","world_min":0}]}),
        ),
        (
            "cal_scene_time_list",
            Refuses,
            at(json!({"scene_ids":[scene]})),
        ),
        (
            "cal_scene_time_preview",
            Refuses,
            at(json!({"scene_id":scene,"start_world_min":0,"start_length_min":null})),
        ),
        ("cal_event_list", Reads, at(json!({"archived":false}))),
        (
            "cal_event_conflict_get",
            Reads,
            at(json!({"left_event_id":events[0],"right_event_id":events[1]})),
        ),
        ("cal_origin_get", Reads, json!({"story_id":s})),
        ("prop_list", Refuses, at(json!({}))),
        (
            "prop_chapter_turns_count",
            Refuses,
            at(json!({"chapter_id":chapter})),
        ),
        ("prop_get", Reads, at(json!({"proposition_id":proposition}))),
        (
            "prop_turn_list",
            Refuses,
            at(json!({"proposition_id":proposition})),
        ),
        (
            "prop_table_get",
            Refuses,
            at(json!({"proposition_id":proposition})),
        ),
        (
            "prop_closing_get",
            Reads,
            at(json!({"proposition_id":proposition})),
        ),
        (
            "prop_closing_suggest",
            Refuses,
            at(
                json!({"proposition_id":proposition,"place":{"chapter_id":chapter,"scene_id":null},"count_reader":true,"count_lucky":true}),
            ),
        ),
        (
            "jour_session_list",
            Reads,
            json!({"from_day":day,"through_day":"2100-01-01","filter":"all"}),
        ),
        ("jour_milestone_list", Reads, json!({"filter":"all"})),
        ("jour_pin_list", Reads, json!({})),
        ("jour_note_latest_get", Reads, json!({"doc_id":doc})),
        (
            "jour_goal_list",
            Hides,
            json!({"scope":null,"today":day,"include_archived":false}),
        ),
        (
            "jour_goal_progress_get",
            Reads,
            json!({"goal_id":goal,"day":day,"tz_offset_min":420}),
        ),
        ("jour_goal_pin_list", Hides, json!({"today":day})),
        (
            "jour_output_get",
            Reads,
            json!({"scope":{"story":s},"from":day,"to":"2027-01-30","tz_offset_min":420}),
        ),
        ("pub_target_default_get", Reads, json!({"story_id":s})),
        (
            "pub_record_list",
            Reads,
            at(json!({"chapter_id":chapter,"language_tag":"vi","target_id":pub_target})),
        ),
        (
            "pub_progress_get",
            Reads,
            at(json!({"language_tag":"vi","target_id":pub_target})),
        ),
        ("pub_story_progress_get", Refuses, at(json!({}))),
        ("search_status", Reads, json!({})),
        (
            "cfg_scope_get",
            Refuses,
            json!({"target":{"kind":"story","id":s}}),
        ),
        (
            "cfg_tools_get",
            Refuses,
            json!({"target":{"kind":"story","id":s}}),
        ),
        (
            "cfg_local_get",
            Reads,
            json!({"key":"lib.page_size","target":null}),
        ),
        ("cfg_incident_get", Reads, json!({})),
        ("cfg_diag_report_get", Reads, json!({})),
        (
            "vault_chapter_markdown_get",
            Reads,
            at(json!({"doc_id":doc,"revision_id":revision})),
        ),
        ("lib_doc_place_get", Refuses, place.clone()),
        // Bản sao vẫn nhớ tên bài gốc, chỉ thôi chỉ chỗ mở.
        ("lib_doc_origin_get", Differs, json!({"doc_id":copy})),
        (
            "lib_draft_list",
            Refuses,
            at(json!({"volume_id":null,"offset":null,"limit":null})),
        ),
        (
            "lib_image_list",
            Reads,
            json!({"story_id":s,"offset":null,"limit":null,"name_filter":null}),
        ),
        ("ed_check_dismissal_list", Refuses, place),
        ("tr_story_status", Refuses, at(json!({"story_id":s}))),
        (
            "lib_progress_confirm_many_preview",
            Refuses,
            json!({"context_id":x,"chapter_ids":[chapter],"stage_code":"draft_done"}),
        ),
        (
            "lib_progress_get",
            Reads,
            at(json!({"chapter_id":chapter,"language_tag":"vi"})),
        ),
        (
            "lib_chapter_stages_get",
            Refuses,
            json!({"story_id":s,"context_id":null}),
        ),
    ]
}

// Nghiệm thu P-G31: quét mọi lệnh `query`. Thêm lệnh đọc mới thì phải khai ở đây nó làm gì với Truyện ở Lưu trữ.
#[test]
fn every_query_agrees_that_the_story_is_stored() {
    let f = Shelf::new();
    let all = requests(&f);
    let catalog = include_str!("../../../../../docs/phat-trien/hop-dong/lenh_nen_v0.toml");
    let declared: BTreeSet<_> = catalog
        .lines()
        .filter_map(|line| line.split_once(" = { loai = \"query\""))
        .map(|(name, _)| name)
        .collect();
    let covered: BTreeSet<_> = (all.iter().map(|(name, ..)| *name))
        .chain(SKIPPED.map(|(name, _)| name))
        .collect();
    assert_eq!(declared, covered);

    let run = |name: &str, request: &Value| f.app().invoke(name, request.clone());
    let read = || -> Vec<_> { (all.iter().map(|(name, _, request)| run(name, request))).collect() };
    f.leave();
    let before = read();
    f.store();
    let stored = read();
    f.restore();
    let after = read();
    let (story, context) = (f.case.story.0.to_string(), f.case.context.0.to_string());
    let names_story = |result: &Result<Value, Value>| {
        let text = result.as_ref().unwrap().to_string();
        [&story, &context, "Bến Vắng"]
            .iter()
            .any(|word| text.contains(*word))
    };
    let mut wrong = vec![];
    for (index, (name, expected, _)) in all.iter().enumerate() {
        let (before, stored) = (&before[index], &stored[index]);
        if *name != "vault_archive_doc_get" {
            before
                .as_ref()
                .unwrap_or_else(|error| panic!("{name}: {error}"));
        }
        let agrees = match expected {
            Refuses => stored
                .as_ref()
                .is_err_and(|error| error["code"] == "notfound.archived"),
            Hides => names_story(before) && !names_story(stored),
            Reads => stored == before,
            Differs => stored != before,
        };
        if !agrees {
            wrong.push(format!(
                "{name} is not {expected:?}: {before:?} -> {stored:?}"
            ));
        }
        // Điểm Viết tiếp đã chuyển sang Truyện khác từ lúc rời khung.
        if *name != "ed_resume_get" {
            assert_eq!(&after[index], before, "{name} after restoring");
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    let result = |name: &str| {
        let index = all.iter().position(|(found, ..)| *found == name).unwrap();
        stored[index].as_ref().unwrap()
    };
    assert_eq!(result("search_target_resolve")["status"], "bi_xoa");
    let uses = &result("idea_use_list")["uses"];
    assert_eq!(
        (&uses[0]["target_state"], &uses[0]["open_doc_id"]),
        (&json!("archived"), &Value::Null)
    );
    assert_eq!(result("wiki_profile_get")["title"], "Lão Lục");
}
