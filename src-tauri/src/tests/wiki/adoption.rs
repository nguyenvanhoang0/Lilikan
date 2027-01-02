//! Nghiệm thu P-E45 qua IPC: đưa cả ý hoặc một câu của ý vào hồ sơ, rồi đọc lại từ ý.
use super::super::PANE_ID;
use super::*;

const BODY: &str = "🌧 Mưa suốt đêm.\nÔng Sáu 🚣 giấu thư vì sợ Hạnh bỏ đi. Bến vắng.\nHết 🌙";
const QUOTE: &str = "Ông Sáu 🚣 giấu thư vì sợ Hạnh bỏ đi.";

fn setup_both() -> (tempfile::TempDir, Harness, Uuid) {
    let (root, app, story) = setup(ModuleLevel::Basic);
    set_module(&app, story, "m01_idea", ModuleLevel::Adv);
    (root, app, story)
}

fn idea_of(a: &Harness, id: &Value) -> Value {
    a.call("idea_get", json!({"idea_id":id}))["idea"].clone()
}

fn new_idea(a: &Harness, s: Uuid) -> Value {
    a.call(
        "idea_create",
        json!({"op_id":op(),"scope_id":s,"title":"Lá thư trong mái chèo","body":BODY}),
    )["idea_id"]
        .clone()
}

fn edit(a: &Harness, id: &Value, body: &str) {
    let idea = idea_of(a, id);
    a.call(
        "idea_update",
        json!({"op_id":op(),"idea_id":id,"expected_rev":idea["revision_id"],
            "expected_title":idea["title"],"title":idea["title"],"body":body}),
    );
}

/// Vị trí như `selectionStart` của ô nhập: đơn vị UTF-16 trong cả nội dung.
fn select(body: &str, text: &str) -> Value {
    let units = |text: &str| text.encode_utf16().count();
    let start = units(&body[..body.find(text).unwrap()]);
    json!({"start":start,"end":start + units(text)})
}

/// Yêu cầu vào hồ sơ có sẵn, theo mốc ý đang có.
fn into_profile(a: &Harness, idea: &Value, selection: Value, profile: &str) -> Value {
    json!({"op_id":op(),"idea_id":idea,"expected_rev":idea_of(a, idea)["revision_id"],
        "selection":selection,"destination":{"kind":"existing","profile_id":profile},
        "fields":[],"aliases":[]})
}

fn adoptions(a: &Harness, idea: &Value) -> Value {
    a.call("wiki_idea_adoption_list", json!({"idea_id":idea}))["items"].clone()
}

fn refused(a: &Harness, req: &Value) -> (Value, Value) {
    let error = a.invoke("wiki_idea_adopt", req.clone()).unwrap_err();
    (error["code"].clone(), error["fields"][0]["field"].clone())
}

// Mục tiêu: đưa một câu vào hồ sơ mới kèm trường và bí danh, đọc từ ý thấy hồ sơ đã nhận.
#[test]
fn a_sentence_becomes_a_profile_that_the_idea_can_name() {
    let (_root, a, s) = setup_both();
    let idea = new_idea(&a, s);
    let job = a.call(
        "wiki_definition_create",
        json!({"op_id":op(),"scope_id":s,"name":"Việc làm","kind":"text","options":[]}),
    )["attribute_code"]
        .clone();
    let mut req = into_profile(&a, &idea, select(BODY, QUOTE), "");
    req["destination"] = json!({"kind":"new","scope_id":s,"title":"Ông Sáu",
        "type_codes":["character"],"summary":"Người lái đò"});
    req["aliases"] = json!(["Sáu Đò"]);
    req["fields"] = json!([{"attribute_id":op(),"section_code":"abilities",
        "attribute_code":job,"value":{"kind":"text","text":"Lái đò"},
        "mode":{"kind":"set"}}]);
    let made = a.call("wiki_idea_adopt", req.clone());
    assert_eq!(made["profile_id"], req["op_id"]);
    let profile = get(&a, req["op_id"].as_str().unwrap());
    assert_eq!(profile["title"], "Ông Sáu");
    assert_eq!(profile["summary"], "Người lái đò");
    assert_eq!(profile["aliases"][0]["text"], "Sáu Đò");
    assert!(
        profile["sections"].to_string().contains("Lái đò"),
        "{profile}"
    );

    let found = adoptions(&a, &idea);
    assert_eq!(found.as_array().unwrap().len(), 1);
    assert_eq!(found[0]["adoption_id"], made["adoption_id"]);
    assert_eq!(found[0]["profile_id"], made["profile_id"]);
    assert_eq!(found[0]["profile_title"], "Ông Sáu");
    assert_eq!(
        found[0]["part"],
        json!({"selection":select(BODY, QUOTE),"excerpt":QUOTE,"lost":false})
    );

    // Thay trường phải kèm giá trị đã xem; giá trị đã đổi thì cả lượt không ghi gì.
    let mut next = into_profile(&a, &idea, Value::Null, req["op_id"].as_str().unwrap());
    next["fields"] = req["fields"].clone();
    next["fields"][0]["value"]["text"] = json!("Đưa thư");
    next["fields"][0]["mode"] = json!({"kind":"replace","seen":{"kind":"text","text":"Đánh cá"}});
    assert_eq!(
        refused(&a, &next),
        (
            json!("conflict.stale"),
            json!(format!("fields.{}", job.as_str().unwrap()))
        )
    );
    assert_eq!(adoptions(&a, &idea), found);
    next["fields"][0]["mode"]["seen"]["text"] = json!("Lái đò");
    a.call("wiki_idea_adopt", next);
    assert_eq!(adoptions(&a, &idea)[1]["part"], Value::Null);
}

// Vùng chọn qua hai đoạn, có emoji, sát đầu và cuối nội dung: đọc lại đúng câu và đúng vị trí.
#[test]
fn selections_read_back_exactly() {
    let (_root, a, s) = setup_both();
    let sau = create(&a, s, "Ông Sáu");
    let idea = new_idea(&a, s);
    for text in [
        "🌧",
        "🌧 Mưa suốt đêm.",
        "đêm.\nÔng Sáu 🚣",
        "\nÔng",
        "🌙",
        BODY,
    ] {
        let selection = select(BODY, text);
        a.call(
            "wiki_idea_adopt",
            into_profile(&a, &idea, selection.clone(), &sau),
        );
        let found = adoptions(&a, &idea);
        let part = json!({"selection":selection,"excerpt":text,"lost":false});
        assert!(
            found
                .as_array()
                .unwrap()
                .iter()
                .any(|item| item["part"] == part),
            "{text:?}: {found}"
        );
    }

    let count = adoptions(&a, &idea).as_array().unwrap().len();
    let length = BODY.encode_utf16().count();
    for (start, end) in [
        (1, 5),
        (0, 1),
        (length - 1, length),
        (0, length + 1),
        (5, 5),
        (6, 5),
    ] {
        let req = into_profile(&a, &idea, json!({"start":start,"end":end}), &sau);
        assert_eq!(
            refused(&a, &req),
            (json!("input.invalid"), json!("selection")),
            "{start}..{end}"
        );
    }
    // Chỉ có dấu xuống dòng thì không có chữ nào để tô.
    let blank = into_profile(&a, &idea, select(BODY, "\n"), &sau);
    assert_eq!(
        refused(&a, &blank),
        (json!("input.invalid"), json!("selection"))
    );
    assert_eq!(adoptions(&a, &idea).as_array().unwrap().len(), count);
}

// Nghiệm thu P-F77 ca 11: câu dời chỗ trong cùng một đoạn vẫn nối đúng hồ sơ và đúng vị trí mới.
#[test]
fn a_sentence_moved_within_its_paragraph_keeps_its_profile() {
    let (_root, a, s) = setup_both();
    let sau = create(&a, s, "Ông Sáu");
    let idea = new_idea(&a, s);
    a.call(
        "wiki_idea_adopt",
        into_profile(&a, &idea, select(BODY, QUOTE), &sau),
    );
    let moved = format!("🌧 Mưa suốt đêm.\nBến vắng. {QUOTE}\nHết 🌙");
    edit(&a, &idea, &moved);
    let found = adoptions(&a, &idea);
    assert_eq!(found.as_array().unwrap().len(), 1);
    assert_eq!(found[0]["profile_id"], json!(sau));
    assert_eq!(
        found[0]["part"],
        json!({"selection":select(&moved, QUOTE),"excerpt":QUOTE,"lost":false})
    );
}

// Gửi lại cùng op_id sau khi ý đã sửa, rồi sau khi ý vào Lưu trữ: kết quả cũ, không thêm lượt.
#[test]
fn resending_after_an_edit_or_archive_returns_the_first_result() {
    let (_root, a, s) = setup_both();
    let sau = create(&a, s, "Ông Sáu");
    let idea = new_idea(&a, s);
    let req = into_profile(&a, &idea, select(BODY, QUOTE), &sau);
    let made = a.call("wiki_idea_adopt", req.clone());

    // Câu dời theo lượt sửa ý; vị trí tính trên nội dung mới.
    let longer = format!("Đầu ngày.\nTin: {BODY}");
    edit(&a, &idea, &longer);
    assert_eq!(a.call("wiki_idea_adopt", req.clone()), made);
    let moved = json!({"selection":select(&longer, QUOTE),"excerpt":QUOTE,"lost":false});
    assert_eq!(adoptions(&a, &idea)[0]["part"], moved);

    // Cùng op_id với chỗ khác là việc khác. Mốc cũ với op_id mới: ý đã đổi, cả khi đưa cả ý.
    let mut other = req.clone();
    other["selection"] = select(BODY, "Bến vắng.");
    assert_eq!(refused(&a, &other).0, "conflict.state");
    for selection in [req["selection"].clone(), Value::Null] {
        let mut stale = req.clone();
        stale["op_id"] = json!(op());
        stale["selection"] = selection;
        assert_eq!(refused(&a, &stale).0, "conflict.stale");
    }

    a.call("idea_archive", json!({"op_id":op(),"idea_id":idea}));
    assert_eq!(a.call("wiki_idea_adopt", req), made);
    let fresh = into_profile(&a, &idea, Value::Null, &sau);
    assert_eq!(refused(&a, &fresh).0, "notfound.archived");
    assert_eq!(adoptions(&a, &idea).as_array().unwrap().len(), 1);
    a.call("idea_restore", json!({"op_id":op(),"idea_id":idea}));

    edit(&a, &idea, "Không còn gì.");
    assert_eq!(
        adoptions(&a, &idea)[0]["part"],
        json!({"selection":null,"excerpt":QUOTE,"lost":true})
    );
}

// Ý chỉ có tiêu đề: đưa cả ý được, dù Doc rỗng hay (kho cũ) không có Doc. Mốc phải khớp loại ý.
#[test]
fn ideas_with_only_a_title_are_adopted_whole() {
    let (_root, a, s) = setup_both();
    let sau = create(&a, s, "Ông Sáu");
    let empty = new_idea(&a, s);
    let vault = a.state().session().unwrap().vault.clone();
    let id = Uuid::parse_str(empty.as_str().unwrap()).unwrap();
    let doc = vault
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT c.context_id, i.body_doc_id FROM ideas i JOIN contexts c
                    ON c.scope_id = ?2 AND c.context_kind = 'main' WHERE i.idea_id = ?1",
                [id.as_bytes(), s.as_bytes()],
                |row| {
                    let id = |index| row.get(index).map(Uuid::from_bytes);
                    Ok(json!({"context_id":id(0)?,"doc_id":id(1)?}))
                },
            )?)
        })
        .unwrap();
    let opened = a.call(
        "ed_doc_open",
        json!({"context_id":doc["context_id"],"doc_id":doc["doc_id"],"pane_id":PANE_ID,
            "is_main_pane":true,"workspace_key":"main"}),
    );
    a.call(
        "ed_doc_save",
        json!({"op_id":op(),"context_id":doc["context_id"],"doc_id":doc["doc_id"],
            "pane_id":PANE_ID,"expected_rev":opened["revision_id"],"save_kind":"manual",
            "content":{"type":"doc","content":[
                {"type":"paragraph","attrs":{"id":"p-1"},"content":[]}]}}),
    );
    assert_eq!(idea_of(&a, &empty)["body"], "");
    let bare = new_idea(&a, s);
    let id = Uuid::parse_str(bare.as_str().unwrap()).unwrap();
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE ideas SET body_doc_id = NULL WHERE idea_id = ?1",
                [id.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    assert_eq!(idea_of(&a, &bare)["revision_id"], Value::Null);

    for idea in [&empty, &bare] {
        let req = into_profile(&a, idea, Value::Null, &sau);
        let mut wrong = req.clone();
        wrong["expected_rev"] = if req["expected_rev"].is_null() {
            json!(op())
        } else {
            Value::Null
        };
        assert_eq!(
            refused(&a, &wrong),
            (json!("input.invalid"), json!("expected_rev"))
        );
        let part = into_profile(&a, idea, json!({"start":0,"end":1}), &sau);
        assert_eq!(
            refused(&a, &part),
            (json!("input.invalid"), json!("selection"))
        );
        let made = a.call("wiki_idea_adopt", req.clone());
        assert_eq!(a.call("wiki_idea_adopt", req), made);
        let found = adoptions(&a, idea);
        assert_eq!(found.as_array().unwrap().len(), 1);
        assert_eq!(found[0]["part"], Value::Null);
    }
}

// Wiki tắt: không đưa vào được, đọc theo ý vẫn trả nhưng không kèm tên. Kho chỉ đọc: chỉ đọc.
#[test]
fn turned_off_or_read_only_still_lists() {
    let (_root, a, s) = setup_both();
    let sau = create(&a, s, "Ông Sáu");
    let idea = new_idea(&a, s);
    a.call(
        "wiki_idea_adopt",
        into_profile(&a, &idea, select(BODY, QUOTE), &sau),
    );
    let mut found = adoptions(&a, &idea);
    let next = into_profile(&a, &idea, Value::Null, &sau);
    disable_wiki(&a, s);
    assert_eq!(refused(&a, &next).0, "module.off");
    reopen_read_only(&a);
    assert_eq!(refused(&a, &next).0, "vault.read_only");
    found[0]["profile_title"] = Value::Null;
    assert_eq!(adoptions(&a, &idea), found);
}
