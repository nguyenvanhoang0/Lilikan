//! Nghiệm thu P-G02: ô tìm Ý tưởng nhận vài từ rời nhau, và lọc «Chưa sử dụng».

use serde_json::{Value, json};

use super::{
    m26::enable,
    sharing::share,
    use_list::{chapter, scene},
    *,
};

const LETTER: &str = "Hạnh giấu lá thư trong mái chèo, định đưa cho ông Sáu.";

fn new_story(vault: &Vault) -> StoryId {
    let story = lib_story_create(vault, LibStoryCreateReq { op_id: OpId::new() }, NOW)
        .unwrap()
        .story_id;
    set_quick(vault, ScopeTarget::Story(story), true);
    story
}

fn sorted(ids: impl IntoIterator<Item = Uuid>) -> Vec<Uuid> {
    let mut ids: Vec<_> = ids.into_iter().collect();
    ids.sort_unstable();
    ids
}

fn listed(vault: &Vault, filters: Value) -> Vec<Uuid> {
    let page = idea_page(vault, filters);
    let rows = page["items"].as_array().unwrap();
    assert_eq!(page["total"], rows.len());
    sorted(
        rows.iter()
            .map(|row| serde_json::from_value(row["id"].clone()).unwrap()),
    )
}

/// Các ý của một Truyện khớp `text`. Mọi đường tìm phải ra cùng một tập.
fn found(vault: &Vault, story: StoryId, text: &str) -> Vec<Uuid> {
    let everywhere = listed(vault, json!({ "text": text }));
    let in_story = listed(vault, json!({ "text": text, "scope_id": story.0 }));
    assert_eq!(everywhere, in_story, "{text}: every place and one story");
    let ideas = search_ideas(vault, page(story.0), text).unwrap();
    let ideas = sorted(ideas.into_iter().map(|idea| idea.id));
    assert_eq!(ideas, in_story, "{text}: search_ideas");
    in_story
}

fn edit_body(vault: &Vault, id: Uuid, body: &str, now: UtcMs) {
    let record = read_idea(vault, id).unwrap();
    let change = EditIdea {
        op_id: OpId::new(),
        id,
        expected_rev: record.revision_id.unwrap(),
        expected_title: &record.title,
        title: Some(&record.title),
        body,
    };
    edit_idea(vault, change, &[], now).unwrap();
}

fn use_in(vault: &Vault, idea: Uuid, target: Uuid, code: &str) {
    let id = attach_idea_use(vault, OpId::new(), idea, target, NOW).unwrap();
    set_idea_use_code(vault, OpId::new(), id, code, NOW).unwrap();
}

// Ca 1, 3, 4: từ rời nhau, cụm trong dấu nháy, và dấu xét theo cả ô.
#[test]
fn scattered_words_quotes_and_accents() {
    let (_dir, vault, _, story) = fixture();
    let index = bind(&vault);
    let letter = create(&vault, story.0, None, LETTER);
    let apart = create(&vault, story.0, None, "Mái nhà cũ, bên dưới là chèo gãy.");
    create(&vault, story.0, None, "Lá thư gửi bà Sáu.");
    catch_up(&index);
    for text in [
        "thư mái chèo",
        "thư ông Sáu",
        "la thu ong sau",
        "ông Sáu, thư",
        "thư THƯ ông thư Sáu",
        "\"mái chèo\"",
        "\"mái chèo\" thư",
        "\"mai cheo\" thu",
        // Dấu nháy thiếu một bên là chữ thường.
        "ông \"lá thư",
        "\"mái chèo\" ông \"thư",
    ] {
        assert_eq!(found(&vault, story, text), [letter], "{text}");
    }
    assert_eq!(found(&vault, story, "lá thư").len(), 2);
    assert_eq!(found(&vault, story, "mái chèo"), sorted([letter, apart]));
    for text in ["thư ong", "thư ông Bảy", "!!!", "\"\"", "\"thư mái\""] {
        assert!(found(&vault, story, text).is_empty(), "{text}");
    }
}

// Ca 2: đủ từ tính trên cả ý, không đòi cùng một đoạn hay cùng một ô.
#[test]
fn words_may_come_from_the_title_a_tag_and_the_body() {
    let (_dir, vault, _, story) = fixture();
    let index = bind(&vault);
    let whole = create(
        &vault,
        story.0,
        Some("Bến Gió"),
        "Đoạn đầu có đèn.\nĐoạn sau có thuyền.",
    );
    let partial = create(&vault, story.0, Some("Bến Gió"), "Chỉ có đèn.");
    let tag = create_tag(&vault, OpId::new(), story.0, "manh mối").unwrap();
    for idea in [whole, partial] {
        link_tag(&vault, OpId::new(), idea, tag.id, true, NOW).unwrap();
    }
    catch_up(&index);
    assert_eq!(found(&vault, story, "gió mối thuyền đèn"), [whole]);
    assert_eq!(found(&vault, story, "đèn mối"), sorted([whole, partial]));
    assert!(found(&vault, story, "gió mối thuyền sóng").is_empty());
}

// Ca 6: thứ tự vẫn theo giờ sửa, nên sửa một ý đã xem không làm trang sau sót hay lặp.
#[test]
fn next_page_neither_skips_nor_repeats_after_an_edit() {
    let (_dir, vault, _, story) = fixture();
    let index = bind(&vault);
    let ideas: Vec<_> = (0..6)
        .map(|_| create(&vault, story.0, None, LETTER))
        .collect();
    for (at, id) in (1..).zip(&ideas) {
        edit_body(&vault, *id, &format!("{LETTER} Lần {at}."), NOW + at);
    }
    // Khớp nguyên cụm nhưng cũ nhất: không được lên đầu.
    let phrase = create(&vault, story.0, None, "Thư mái chèo");
    catch_up(&index);
    let ids = |page: &Value| -> Vec<Uuid> {
        let rows = page["items"].as_array().unwrap().iter();
        rows.map(|row| serde_json::from_value(row["id"].clone()).unwrap())
            .collect()
    };
    let read = |cursor: &Value| {
        let mut filters = json!({ "text": "thư mái chèo", "limit": 3 });
        if !cursor.is_null() {
            filters["cursor"] = cursor.clone();
        }
        idea_page(&vault, filters)
    };
    let first = read(&Value::Null);
    assert_eq!(first["total"], 7);
    assert_eq!(ids(&first), [ideas[5], ideas[4], ideas[3]]);
    edit_body(&vault, ideas[4], &format!("{LETTER} Sửa."), NOW + 50);
    catch_up(&index);
    let second = read(&first["next"]);
    assert_eq!(ids(&second), [ideas[2], ideas[1], ideas[0]]);
    let third = read(&second["next"]);
    assert_eq!(ids(&third), [phrase]);
    assert!(third["next"].is_null());
}

// Ca 7: thẻ, vòng đời, Chương lấy phần giao với các từ; lượt duyệt chụp đúng tập đó.
#[test]
fn filters_and_the_review_share_the_same_matches() {
    let (_dir, vault, _, story) = fixture();
    let index = bind(&vault);
    enable(&vault, story.0, true);
    let target = chapter(&vault, story, None);
    let tag = create_tag(&vault, OpId::new(), story.0, "Manh mối").unwrap();
    let ideas: Vec<_> = (0..4)
        .map(|_| create(&vault, story.0, None, LETTER))
        .collect();
    let other = create(&vault, story.0, None, "Thư gửi ông Bảy.");
    for idea in [ideas[0], ideas[1], ideas[2], other] {
        link_tag(&vault, OpId::new(), idea, tag.id, true, NOW).unwrap();
    }
    for idea in [ideas[0], ideas[1], ideas[3], other] {
        use_in(&vault, idea, target, "reference");
    }
    set_idea_lifecycle(&vault, OpId::new(), ideas[1], "keep", NOW).unwrap();
    catch_up(&index);
    let text = "thư ông Sáu";
    assert_eq!(found(&vault, story, text), sorted(ideas.clone()));
    for scope in [json!({}), json!({ "scope_id": story.0 })] {
        let list = |filters: Value| {
            let mut all = scope.clone();
            all["text"] = text.into();
            for (key, value) in filters.as_object().unwrap() {
                all[key] = value.clone();
            }
            listed(&vault, all)
        };
        assert_eq!(
            list(json!({ "tag_id": tag.id, "target_id": target, "lifecycle_code": "new" })),
            [ideas[0]]
        );
        assert_eq!(
            list(json!({ "tag_id": tag.id })),
            sorted(ideas[..3].to_vec())
        );
    }
    let filter = ReviewFilter {
        lifecycle_code: Some("new"),
        tag_id: Some(tag.id),
        text: Some(text),
    };
    let started = begin_review(&vault, OpId::new(), story.0, filter).unwrap();
    assert!(matches!(started, ReviewOutcome::Ready(_)));
    let session = open_review(&vault, story.0).unwrap().unwrap();
    assert_eq!(session.total, 2);
}

// Ca 7d: chỉ mục chưa kịp thì không ra theo chữ cũ, ở một Truyện hay ở mọi nơi, và trang nói là đang
// cập nhật (ca 8). Phần không đổi của ý vừa gắn thẻ vẫn tìm ra được.
#[test]
fn stale_index_rows_never_match_the_old_text() {
    let (_dir, vault, _, story) = fixture();
    let index = bind(&vault);
    let body = create(&vault, story.0, Some("Một"), "Chậu mai vàng");
    let title = create(&vault, story.0, Some("Chậu mai cũ"), "Hai");
    let old = create_tag(&vault, OpId::new(), story.0, "chậu mai").unwrap();
    let tagged = create(&vault, story.0, Some("Hiên nhà"), "Ba");
    link_tag(&vault, OpId::new(), tagged, old.id, true, NOW).unwrap();
    catch_up(&index);
    let updating =
        |text: &str| idea_page(&vault, json!({ "text": text }))["index_updating"].clone();
    assert_eq!(
        found(&vault, story, "mai chậu"),
        sorted([body, title, tagged])
    );
    assert_eq!(updating("mai chậu"), false);

    edit_body(&vault, body, "Khóm quỳnh", NOW + 1);
    let record = read_idea(&vault, title).unwrap();
    let change = EditIdea {
        op_id: OpId::new(),
        id: title,
        expected_rev: record.revision_id.unwrap(),
        expected_title: &record.title,
        title: Some("Hiên sau"),
        body: &record.body,
    };
    edit_idea(&vault, change, &[], NOW + 2).unwrap();
    rename_tag(&vault, OpId::new(), story.0, old.id, "bến đò", NOW + 3).unwrap();
    assert!(found(&vault, story, "mai chậu").is_empty());
    assert_eq!(found(&vault, story, "nhà hiên"), [tagged]);
    assert_eq!(updating("nhà hiên"), true);
    // Không tìm chữ thì trang không phụ thuộc chỉ mục.
    assert_eq!(idea_page(&vault, json!({}))["index_updating"], false);

    catch_up(&index);
    assert!(found(&vault, story, "mai chậu").is_empty());
    assert_eq!(found(&vault, story, "đò hiên"), [tagged]);
    assert_eq!(found(&vault, story, "quỳnh một"), [body]);
    assert_eq!(updating("nhà hiên"), false);
}

// Ca 7e: Truyện tắt Ý tưởng vẫn tìm ra theo tên, thẻ và vài từ rời.
#[test]
fn a_story_with_ideas_turned_off_is_still_searched() {
    let (_dir, vault, _, story) = fixture();
    let index = bind(&vault);
    let idea = create(&vault, story.0, Some("Bến Gió"), LETTER);
    let tag = create_tag(&vault, OpId::new(), story.0, "manh mối").unwrap();
    link_tag(&vault, OpId::new(), idea, tag.id, true, NOW).unwrap();
    for enabled in [true, false] {
        set_quick(&vault, ScopeTarget::Story(story), enabled);
        catch_up(&index);
        for text in ["gió bến", "mối manh", "thư ông Sáu", "gió mối chèo"] {
            assert_eq!(found(&vault, story, text), [idea], "{text} {enabled}");
        }
    }
}

// Ý Thư viện mà Truyện đang dùng: cùng luật nhiều từ, và ý không dùng thì không ra (P-F12 ca 8b).
#[test]
fn shared_ideas_are_found_by_scattered_words() {
    let (_dir, vault, library, story) = fixture();
    let index = bind(&vault);
    let shared = create(&vault, library, Some("Bến Gió"), LETTER);
    create(&vault, library, Some("Bến Gió"), LETTER);
    share(&vault, shared, story).unwrap();
    catch_up(&index);
    let text = "gió thư ông Sáu";
    let in_story = json!({ "text": text, "scope_id": story.0 });
    assert_eq!(listed(&vault, in_story), [shared]);
    assert_eq!(listed(&vault, json!({ "text": text })).len(), 2);
}

// Ca 7b, 7c: «Chưa sử dụng» xét trong nơi đang đứng, khác «Chưa gắn».
#[test]
fn unused_filter_looks_only_at_the_current_place() {
    let (_dir, vault, library, first) = fixture();
    let index = bind(&vault);
    let second = new_story(&vault);
    let [chapter_a, chapter_b] = [first, second].map(|story| chapter(&vault, story, None));
    let scene_a = scene(&vault, first);
    let shared = create(&vault, library, None, LETTER);
    use_in(&vault, shared, chapter_a, "used");
    use_in(&vault, shared, chapter_b, "reference");
    let noted = create(&vault, first.0, None, LETTER);
    use_in(&vault, noted, chapter_a, "reference");
    let free = create(&vault, first.0, None, LETTER);
    let used = create(&vault, first.0, None, LETTER);
    use_in(&vault, used, scene_a, "used");
    use_in(&vault, used, chapter_a, "planned");
    let detached = create(&vault, first.0, None, LETTER);
    let link = attach_idea_use(&vault, OpId::new(), detached, chapter_a, NOW).unwrap();
    set_idea_use_code(&vault, OpId::new(), link, "used", NOW).unwrap();
    detach_idea_use(&vault, OpId::new(), link, NOW).unwrap();
    catch_up(&index);

    for text in [None, Some("thư ông Sáu")] {
        let list = |mut filters: Value| {
            if let Some(text) = text {
                filters["text"] = text.into();
            }
            filters["use_code"] = "unused".into();
            listed(&vault, filters)
        };
        let in_first = sorted([noted, free, detached]);
        assert_eq!(list(json!({ "scope_id": first.0 })), in_first);
        assert_eq!(list(json!({ "scope_id": second.0 })), [shared]);
        assert!(list(json!({ "scope_id": library })).is_empty());
        assert_eq!(list(json!({})), in_first);
        assert_eq!(
            list(json!({ "target_id": chapter_a })),
            sorted([noted, used])
        );
        assert_eq!(list(json!({ "target_id": chapter_b })), [shared]);
        assert!(list(json!({ "target_id": scene_a })).is_empty());
    }
    // «Chưa gắn» giữ nghĩa cũ.
    let none = json!({ "scope_id": first.0, "use_code": "none" });
    assert_eq!(listed(&vault, none), sorted([free, detached]));
}

// Bộ ca chung với cầu mẫu (`app/tests/support/test-sample-ideas.js`): cùng ô tìm thì cùng kết quả.
#[test]
fn sample_bridge_cases_hold_on_a_real_vault() {
    let shared: Value = serde_json::from_str(include_str!(
        "../../../../../../app/tests/support/idea-search-cases.json"
    ))
    .unwrap();
    let (_dir, vault, _, story) = fixture();
    let index = bind(&vault);
    let list = |value: &Value| value.as_array().unwrap().clone();
    let mut ids = std::collections::HashMap::new();
    for idea in list(&shared["ideas"]) {
        let id = create(
            &vault,
            story.0,
            idea["title"].as_str(),
            idea["body"].as_str().unwrap(),
        );
        for name in list(&idea["tags"]) {
            let tag = create_tag(&vault, OpId::new(), story.0, name.as_str().unwrap()).unwrap();
            link_tag(&vault, OpId::new(), id, tag.id, true, NOW).unwrap();
        }
        ids.insert(idea["key"].clone(), id);
    }
    catch_up(&index);
    for case in list(&shared["cases"]) {
        let expected = sorted(list(&case["expected"]).iter().map(|key| ids[key]));
        let text = case["text"].as_str().unwrap();
        assert_eq!(found(&vault, story, text), expected, "{text}");
    }
}

// Nghiệm thu P-F77 ca 8b (hồi quy, xanh trên mã cũ từ khi tìm ý đi qua `search_objects`): lượt tìm đầu
// gặp chỉ mục hỏng thì trả trống như khi thiếu chỉ mục, lượt sau đọc chỉ mục dựng lại.
#[test]
fn a_damaged_index_answers_like_a_missing_one() {
    let (dir, vault, _, story) = fixture();
    let index = bind(&vault);
    let letter = create(&vault, story.0, None, LETTER);
    catch_up(&index);
    assert_eq!(found(&vault, story, "mái chèo"), [letter]);
    drop(index);
    drop(vault);
    // Hỏng riêng phần dữ liệu FTS5: mở kho không thấy, lượt đọc đầu mới gặp.
    let file = rusqlite::Connection::open(dir.0.join("workspace/index.sqlite3")).unwrap();
    file.execute(
        "UPDATE search_postings_data SET block = x'00' WHERE id > 10",
        [],
    )
    .unwrap();
    drop(file);
    let vault = open(&dir);
    assert!(found(&vault, story, "mái chèo").is_empty());
    let index = bind(&vault);
    catch_up(&index);
    assert_eq!(found(&vault, story, "mái chèo"), [letter]);
}
