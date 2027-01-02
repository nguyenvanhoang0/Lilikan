//! Nghiệm thu P-E45 qua IPC: xác nhận tên trong bản văn, đi theo chữ qua đường lưu thật của app.
use super::super::PANE_ID;
use super::*;

/// Chương có tên «Ông Sáu» ở đoạn `p-2`.
struct Chapter {
    app: Harness,
    _root: tempfile::TempDir,
    story: Uuid,
    chapter_id: Value,
    doc: Value,
}

fn content(paragraphs: &[&str]) -> Value {
    let paragraphs: Vec<_> = paragraphs
        .iter()
        .enumerate()
        .map(|(index, text)| {
            json!({"type":"paragraph","attrs":{"id":format!("p-{}", index + 1)},
                "content":[{"type":"text","text":text}]})
        })
        .collect();
    json!({"type":"doc","content":paragraphs})
}

/// Vùng của `word` trong đoạn `p-<number>`, tính theo Unicode scalar.
fn span(number: usize, text: &str, word: &str) -> Value {
    let start = text[..text.find(word).unwrap()].chars().count();
    let at = |offset: usize| json!({"paragraph_id":format!("p-{number}"),"offset":offset});
    json!({"start":at(start),"end":at(start + word.chars().count())})
}

impl Chapter {
    fn new() -> Self {
        let (root, app, story) = setup(ModuleLevel::Basic);
        let context_id = app.call("lib_story_get", json!({"story_id":story}))["context_id"].clone();
        let made = app.call(
            "lib_chapter_create",
            json!({"op_id":op(),"story_id":story,"context_id":null,"volume_id":null}),
        );
        Self {
            doc: json!({"context_id":context_id,"doc_id":made["doc_id"]}),
            chapter_id: made["chapter_id"].clone(),
            app,
            _root: root,
            story,
        }
    }

    /// Thêm hai ID của bản văn vào yêu cầu.
    fn on_doc(&self, mut req: Value) -> Value {
        for (key, value) in self.doc.as_object().unwrap() {
            req[key] = value.clone();
        }
        req
    }

    fn try_save(&self, paragraphs: &[&str]) -> Result<Value, Value> {
        let opened = self.app.call(
            "ed_doc_open",
            self.on_doc(json!({"pane_id":PANE_ID,"is_main_pane":true,"workspace_key":"main"})),
        );
        self.app
            .invoke(
                "ed_doc_save",
                self.on_doc(json!({"op_id":op(),"pane_id":PANE_ID,"save_kind":"manual",
                    "expected_rev":opened["revision_id"],"content":content(paragraphs)})),
            )
            .map(|saved| saved["revision_id"].clone())
    }

    fn save(&self, paragraphs: &[&str]) -> Value {
        self.try_save(paragraphs).unwrap()
    }

    fn list(&self) -> Value {
        self.app.call("wiki_text_link_list", self.on_doc(json!({})))
    }

    fn decide(&self, rev: &Value, place: Value, decision: Value) -> Result<Value, Value> {
        self.app.invoke(
            "wiki_text_link_decide",
            self.decide_req(rev, place, decision),
        )
    }

    fn decide_req(&self, rev: &Value, place: Value, decision: Value) -> Value {
        self.on_doc(json!({"op_id":op(),"expected_rev":rev,"place":place,"decision":decision}))
    }
}

fn at_span(span: &Value) -> Value {
    json!({"kind":"span","span":span})
}
fn at_anchor(anchor_id: &Value) -> Value {
    json!({"kind":"anchor","anchor_id":anchor_id})
}
fn confirm(profile_id: &str) -> Value {
    json!({"kind":"confirm","profile_id":profile_id})
}

const RAIN: &str = "Mưa suốt đêm.";
const BOAT: &str = "Rồi Ông Sáu chống đò.";

// Mục tiêu: gõ thêm phía trước rồi lưu, liên kết vẫn đúng chữ. Rồi xóa mất chữ, gắn lại, hoàn tác.
#[test]
fn a_confirmed_name_follows_the_text_through_real_saves() {
    let c = Chapter::new();
    let sau = create(&c.app, c.story, "Ông Sáu");
    let rev = c.save(&[RAIN, BOAT]);
    let place = span(2, BOAT, "Ông Sáu");
    let req = c.decide_req(&rev, at_span(&place), confirm(&sau));
    let made = c.app.call("wiki_text_link_decide", req.clone());
    assert_eq!(made["link_id"], req["op_id"]);
    assert_eq!(made["previous"], Value::Null);
    let confirmed = json!({"kind":"confirmed","profile_id":sau,"title":"Ông Sáu"});
    let mut link = json!({"anchor_id":made["anchor_id"],"link_id":made["link_id"],
        "span":place,"attachment":"exact","decision":confirmed});
    assert_eq!(c.list(), json!({"links":[link],"lost":[]}));

    let longer = "Gà chưa gáy. Rồi Ông Sáu chống đò.";
    c.save(&[RAIN, longer]);
    link["span"] = span(2, longer, "Ông Sáu");
    link["attachment"] = json!("relinked");
    assert_eq!(c.list(), json!({"links":[link],"lost":[]}));
    // Gửi lại sau khi bản văn đã đổi vẫn nhận kết quả cũ; khác nội dung thì không.
    assert_eq!(c.app.call("wiki_text_link_decide", req.clone()), made);
    let mut other = req;
    other["decision"] = json!({"kind":"reject"});
    let error = c.app.invoke("wiki_text_link_decide", other).unwrap_err();
    assert_eq!(error["code"], "conflict.state", "{error}");

    let rev = c.save(&[RAIN, "Rồi ông lão chống đò."]);
    assert_eq!(
        c.list(),
        json!({"links":[],"lost":[{"anchor_id":made["anchor_id"],"link_id":made["link_id"],
            "excerpt":"Ông Sáu","decision":confirmed}]})
    );
    let again = span(2, "Rồi ông lão chống đò.", "ông lão");
    let relink =
        json!({"op_id":op(),"anchor_id":made["anchor_id"],"span":again,"expected_rev":rev});
    for _ in 0..2 {
        assert_eq!(
            c.app.call("wiki_text_link_relink", relink.clone()),
            json!({})
        );
    }
    let found = c.list();
    assert_eq!(found["links"][0]["span"], again);
    assert_eq!(found["links"][0]["decision"], confirmed);
    assert_eq!(found["lost"], json!([]));

    // Đổi quyết định trả quyết định trước, để màn hoàn tác bằng đúng lệnh này.
    let anchor = at_anchor(&made["anchor_id"]);
    let rejected = c
        .decide(&rev, anchor.clone(), json!({"kind":"reject"}))
        .unwrap();
    assert_eq!(
        rejected["previous"],
        json!({"kind":"confirmed","profile_id":sau})
    );
    assert_eq!(c.list()["links"][0]["decision"], json!({"kind":"rejected"}));
    let cleared = c.decide(&rev, anchor, json!({"kind":"clear"})).unwrap();
    assert_eq!(cleared["previous"], json!({"kind":"rejected"}));
    assert_eq!(cleared["link_id"], Value::Null);
    assert_eq!(c.list(), json!({"links":[],"lost":[]}));
}

// Khôi phục phiên bản dò lại liên kết, vì dùng cùng danh sách điểm nối với tự lưu.
#[test]
fn restoring_a_version_moves_the_link_back() {
    let c = Chapter::new();
    let sau = create(&c.app, c.story, "Ông Sáu");
    let old = c.save(&[RAIN, BOAT]);
    let longer = "Gà chưa gáy. Rồi Ông Sáu chống đò.";
    let rev = c.save(&[RAIN, longer]);
    c.decide(&rev, at_span(&span(2, longer, "Ông Sáu")), confirm(&sau))
        .unwrap();
    c.app.call(
        "ver_restore",
        c.on_doc(json!({"op_id":op(),"expected_rev":rev,"source_revision_id":old})),
    );
    let found = c.list();
    assert_eq!(
        found["links"][0]["span"],
        span(2, BOAT, "Ông Sáu"),
        "{found}"
    );
    assert_eq!(found["links"][0]["decision"]["profile_id"], json!(sau));
}

// Hai điểm nối chạy trong giao dịch của lượt lưu: cùng dời theo một lần lưu, và phần Wiki lỗi thì
// bản văn lẫn neo của Timeline đều giữ nguyên.
#[test]
fn both_owners_move_in_the_transaction_of_the_save() {
    let c = Chapter::new();
    let vault = c.app.state().session().unwrap().vault.clone();
    set_module(&c.app, c.story, "m04_tl", ModuleLevel::Basic);
    let sau = create(&c.app, c.story, "Ông Sáu");
    let rev = c.save(&[RAIN, BOAT]);
    let name = span(2, BOAT, "Ông Sáu");
    c.decide(&rev, at_span(&name), confirm(&sau)).unwrap();
    let scene = span(2, BOAT, BOAT);
    c.app.call(
        "tl_scene_create_from_text",
        c.on_doc(
            json!({"op_id":op(),"revision_id":rev,"start":scene["start"],"end":scene["end"],
            "timeline_name":"Bến Gió","fields":{"title":"Chống đò","type_code":"action"}}),
        ),
    );
    // Chủ của neo, bản văn và biên đầu của lần gắn hiện hành.
    let places = || {
        vault
            .read(DbFile::Workspace, |db| {
                let mut statement = db.prepare(
                    "SELECT a.owner_part, b.revision_id, b.start_offset
                     FROM text_anchors a JOIN anchor_revisions b ON b.anchor_id = a.anchor_id
                        AND b.binding_no = a.current_binding_no
                     ORDER BY a.owner_part, b.start_offset",
                )?;
                let rows = statement.query_map([], |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        json!(Uuid::from_bytes(row.get(1)?)),
                        row.get::<_, i64>(2)?,
                    ))
                })?;
                Ok(rows.collect::<Result<Vec<_>, _>>()?)
            })
            .unwrap()
    };
    let before = places();
    let owners: Vec<_> = before.iter().map(|place| place.0.as_str()).collect();
    assert_eq!(owners, ["m02_wiki", "m04_tl"]);

    let sql = |text: &'static str| {
        vault
            .write(DbFile::Workspace, |tx| Ok(tx.execute_batch(text)?))
            .unwrap();
    };
    sql("CREATE TRIGGER fail_wiki BEFORE INSERT ON anchor_revisions
         WHEN (SELECT owner_part FROM text_anchors WHERE anchor_id = NEW.anchor_id) = 'm02_wiki'
         BEGIN SELECT RAISE(ABORT, 'wiki hook failed'); END;");
    let longer = "Gà chưa gáy. Rồi Ông Sáu chống đò.";
    c.try_save(&[RAIN, longer]).unwrap_err();
    assert_eq!(places(), before);
    sql("DROP TRIGGER fail_wiki;");

    // Cảnh vốn chiếm trọn đoạn nên bám mép đoạn (P-G36); liên kết tên đi theo chữ.
    let saved = c.save(&[RAIN, longer]);
    assert_eq!(
        places(),
        [
            ("m02_wiki".to_owned(), saved.clone(), 17),
            ("m04_tl".to_owned(), saved, 0)
        ]
    );
}

// Wiki tắt: không quyết định, không đọc được liên kết; bản văn vẫn lưu và neo vẫn đi theo chữ.
#[test]
fn turning_wiki_off_keeps_saving_and_anchors() {
    let c = Chapter::new();
    let sau = create(&c.app, c.story, "Ông Sáu");
    let rev = c.save(&[RAIN, BOAT]);
    let place = at_span(&span(2, BOAT, "Ông Sáu"));
    let made = c.decide(&rev, place, confirm(&sau)).unwrap();
    disable_wiki(&c.app, c.story);
    let longer = "Gà chưa gáy. Rồi Ông Sáu chống đò.";
    let rev = c.save(&[RAIN, longer]);
    let error = c
        .app
        .invoke("wiki_text_link_list", c.on_doc(json!({})))
        .unwrap_err();
    assert_eq!(error["code"], "contract.provider_off", "{error}");
    let writes = [
        c.decide(
            &rev,
            at_anchor(&made["anchor_id"]),
            json!({"kind":"reject"}),
        ),
        c.app.invoke(
            "wiki_text_link_relink",
            json!({"op_id":op(),"anchor_id":made["anchor_id"],"expected_rev":rev,
                "span":span(1, RAIN, "Mưa")}),
        ),
    ];
    for error in writes.map(Result::unwrap_err) {
        assert_eq!(error["code"], "module.off", "{error}");
    }
    set_module(&c.app, c.story, "m02_wiki", ModuleLevel::Basic);
    assert_eq!(c.list()["links"][0]["span"], span(2, longer, "Ông Sáu"));
}

// Chương ở Lưu trữ không nhận quyết định mới, vẫn đọc được (duyệt #1182). Kho chỉ đọc cũng không ghi.
#[test]
fn archived_chapters_and_read_only_vaults_refuse_decisions() {
    let c = Chapter::new();
    let sau = create(&c.app, c.story, "Ông Sáu");
    let rev = c.save(&[RAIN, BOAT]);
    let place = at_span(&span(2, BOAT, "Ông Sáu"));
    let made = c.decide(&rev, place.clone(), confirm(&sau)).unwrap();
    let rev = c.save(&[RAIN, "Rồi ông lão chống đò."]);
    let writes = || {
        [
            c.decide(&rev, at_span(&span(1, RAIN, "Mưa")), confirm(&sau)),
            c.app.invoke(
                "wiki_text_link_relink",
                json!({"op_id":op(),"anchor_id":made["anchor_id"],"expected_rev":rev,
                    "span":span(1, RAIN, "Mưa")}),
            ),
        ]
        .map(|result| result.unwrap_err()["code"].clone())
    };
    let before = c.list();
    c.app.call(
        "vault_archive",
        json!({"op_id":op(),"object_id":c.chapter_id,"outside_volume":false}),
    );
    assert_eq!(writes(), ["notfound.archived", "notfound.archived"]);
    assert_eq!(c.list(), before);

    reopen_read_only(&c.app);
    assert_eq!(c.list(), before);
    assert_eq!(writes(), ["vault.read_only", "vault.read_only"]);
}

// Số đo của phiếu: Chương 20.000 tiếng, danh sách một điểm nối như trước và hai điểm nối như nay.
#[test]
#[ignore = "20000 words, timing only"]
fn save_time_with_one_and_two_owners() {
    use crate::{editor::EditorSaveKind, state::anchor_hooks};
    use lilikan_core::foundation::n3_editor::{self, EdDocOpenReq, Editor};
    use std::time::Instant;

    let c = Chapter::new();
    let sau = create(&c.app, c.story, "Ông Sáu");
    let line = format!("Ông Sáu {}", "chữ ".repeat(98));
    let body = vec![line.trim_end(); 200];
    let vault = c.app.state().session().unwrap().vault.clone();
    let target = serde_json::from_value(c.doc.clone()).unwrap();
    for links in [0, 100] {
        let rev = c.save(&body);
        for number in 1..=links {
            let place = at_span(&span(number, body[number - 1], "Ông Sáu"));
            c.decide(&rev, place, confirm(&sau)).unwrap();
        }
        let mut times = [Vec::new(), Vec::new()];
        for round in 0..40 {
            let owners = round % 2;
            let hooks = anchor_hooks().into_iter().take(owners + 1).collect();
            let editor = Editor::new_with_anchor_hooks(vault.clone(), hooks);
            let opened = editor
                .ed_doc_open(EdDocOpenReq {
                    continue_writing: false,
                    target,
                    pane_id: PANE_ID.into(),
                    is_main_pane: false,
                    workspace_key: None,
                })
                .unwrap();
            // Gõ ở đoạn không có liên kết, để lượt một điểm nối không để lại neo cũ.
            let typed = format!("{} {round}", body[199]);
            let mut next = body.clone();
            next[199] = &typed;
            let req = n3_editor::EdDocSaveReq {
                op_id: OpId::new(),
                target,
                pane_id: PANE_ID.into(),
                edit_token: editor.acquire_edit_rights(target, PANE_ID).unwrap(),
                expected_rev: opened.revision_id,
                save_kind: EditorSaveKind::Auto.into(),
                content: content(&next),
            };
            let started = Instant::now();
            editor.ed_doc_save(req).unwrap();
            times[owners].push(started.elapsed());
        }
        for (owners, times) in times.iter_mut().enumerate() {
            times.sort();
            eprintln!(
                "{links} links, {} owners: median {:?}, slowest {:?}",
                owners + 1,
                times[times.len() / 2],
                times[times.len() - 1]
            );
        }
    }
}

mod candidates;
mod citations;
mod rename;
