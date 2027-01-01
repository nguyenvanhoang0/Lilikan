//! Nghiệm thu P-E12: năm lệnh thuật ngữ qua IPC, trên Wiki thật.
use super::*;
use lilikan_core::modules::m02_wiki::lifecycle::merge_profiles;
use rusqlite::params;

fn wiki_level(p: &Pair, level: ModuleLevel) {
    cfg_module_set(
        &p.vault,
        CfgModuleSetReq {
            op_id: OpId::new(),
            target: ScopeTarget::Story(p.story),
            change: ModuleChange::Module {
                module_code: "m02_wiki".into(),
                level: level.into(),
            },
        },
        10,
    )
    .unwrap();
}

fn ready(root: &Path) -> Pair {
    let p = Pair::new(root);
    p.level(ModuleLevel::Adv);
    wiki_level(&p, ModuleLevel::Basic);
    p
}

fn profile(p: &Pair, title: &str) -> Uuid {
    let created = p.app.call(
        "wiki_profile_create",
        json!({"op_id":op(),"scope_id":p.story,"title":title,"type_codes":[]}),
    );
    serde_json::from_value(created["profile_id"].clone()).unwrap()
}

fn draft(p: &Pair, source: &str, target: &str, profile: Option<Uuid>) -> Value {
    json!({"op_id":op(),"story_id":p.story,"term_id":null,"source_lang":"vi","target_lang":"en",
        "source_text":source,"target_text":target,"note":null,"profile_id":profile})
}

fn table(app: &Harness, story: StoryId) -> Value {
    app.call("tr_term_list", json!({"story_id":story,"pair":null}))
}

fn code(app: &Harness, cmd: &str, req: Value) -> String {
    app.invoke(cmd, req).unwrap_err()["code"]
        .as_str()
        .unwrap()
        .to_owned()
}

fn missing(p: &Pair) -> Value {
    p.app.call(
        "tr_term_missing_list",
        json!({"story_id":p.story,"source_lang":"vi","target_lang":"en"}),
    )
}

// Ca ở Mục tiêu: thêm kèm hồ sơ, duyệt, sửa thì về Đề xuất, mở lại kho vẫn còn.
#[test]
fn a_term_survives_reopening_the_vault() {
    let root = tempfile::tempdir().unwrap();
    let p = ready(root.path());
    let six = profile(&p, "Lão Lục");
    assert_eq!(missing(&p)["total"], 1);

    let mut req = draft(&p, "Lão Lục", "Old Six", Some(six));
    let id = p.app.call("tr_term_save", req.clone())["term_id"].clone();
    assert_eq!(p.app.call("tr_term_save", req.clone())["term_id"], id);
    let status = json!({"op_id":op(),"story_id":p.story,"term_id":id,"status":"approved"});
    p.app.call("tr_term_status_set", status);
    assert_eq!(table(&p.app, p.story)["terms"][0]["status"], "approved");
    assert_eq!(missing(&p)["total"], 0);

    req["term_id"] = id;
    req["target_text"] = "Old Luc".into();
    p.app.call("tr_term_save", req);

    let (story, folder) = (p.story, root.path().join("vault"));
    drop(p);
    let app = Harness::with_picker(&root.path().join("data"), Some(folder.clone()));
    app.call("vault_open", json!({"op_id":op(),"vault_folder":folder}));
    let after = table(&app, story);
    assert_eq!(after["pairs"][0]["pending"], 1);
    let row = &after["terms"][0];
    assert_eq!(
        (&row["target_text"], &row["status"]),
        (&json!("Old Luc"), &json!("pending"))
    );
    assert_eq!(row["profile"]["title"], "Lão Lục");
}

#[test]
fn errors_keep_the_core_codes() {
    let root = tempfile::tempdir().unwrap();
    let p = ready(root.path());
    let error = p
        .app
        .invoke("tr_term_save", draft(&p, "Lão Lục", " ", None))
        .unwrap_err();
    assert_eq!(error["code"], "input.invalid");
    assert_eq!(error["fields"][0]["field"], "target_text");

    let id = p
        .app
        .call("tr_term_save", draft(&p, "Lão Lục", "Old Six", None))["term_id"]
        .clone();
    let key = json!({"op_id":op(),"story_id":p.story,"term_id":id});
    let status = |term: &Value, value: &str| json!({"op_id":op(),"story_id":p.story,"term_id":term,"status":value});
    p.app.call("tr_term_status_set", status(&id, "rejected"));
    assert_eq!(
        code(&p.app, "tr_term_remove", key.clone()),
        "conflict.state"
    );
    p.app.call("tr_term_status_set", status(&id, "pending"));
    assert_eq!(p.app.call("tr_term_remove", key.clone())["term_id"], id);
    assert_eq!(code(&p.app, "tr_term_remove", key), "notfound.object");
    assert_eq!(
        code(&p.app, "tr_term_status_set", status(&id, "approved")),
        "notfound.object"
    );
    let nowhere = Uuid::new_v4();
    assert_eq!(
        code(
            &p.app,
            "tr_term_list",
            json!({"story_id":nowhere,"pair":null})
        ),
        "notfound.object"
    );
    assert_eq!(
        code(
            &p.app,
            "tr_term_missing_list",
            json!({"story_id":nowhere,"source_lang":"vi","target_lang":"en"}),
        ),
        "notfound.object"
    );
    p.level(ModuleLevel::Off);
    assert_eq!(
        code(&p.app, "tr_term_save", draft(&p, "a", "b", None)),
        "module.off"
    );
    assert_eq!(table(&p.app, p.story)["enabled"], false);
}

// Hồ sơ đã gộp dẫn tới hồ sơ hiện hành, hồ sơ ở Lưu trữ có dấu, Wiki tắt vẫn đọc được bảng.
#[test]
fn profiles_come_from_the_real_wiki() {
    let root = tempfile::tempdir().unwrap();
    let p = ready(root.path());
    let (six, old, village) = (
        profile(&p, "Lão Lục"),
        profile(&p, "Ông Sáu"),
        profile(&p, "Xóm Lưới"),
    );
    p.app.call("tr_term_save", draft(&p, "a", "a", Some(old)));
    p.app
        .call("tr_term_save", draft(&p, "b", "b", Some(village)));
    merge_profiles(&p.vault, OpId::new(), old, six, 20).unwrap();
    p.app.call(
        "wiki_profile_archive",
        json!({"op_id":op(),"profile_id":village,"reason":null}),
    );
    let rows = table(&p.app, p.story)["terms"].clone();
    assert_eq!(rows[0]["profile_id"], json!(old));
    assert_eq!(rows[0]["profile"]["profile_id"], json!(six));
    assert_eq!(rows[1]["profile"]["archived"], true);
    assert_eq!(missing(&p)["total"], 0);

    wiki_level(&p, ModuleLevel::Off);
    let off = table(&p.app, p.story);
    assert_eq!(off["wiki_off"], true);
    assert_eq!(off["terms"][0]["profile"], Value::Null);
    assert_eq!(off["terms"][0]["profile_id"], json!(old));
    assert_eq!(missing(&p)["wiki_off"], true);
}

// P-F76 Phần 2, ca 1, 2, 3, 4: chuỗi lệnh của dòng «Tên theo ngôn ngữ». Cầu mẫu của giao diện chạy cùng tệp ở
// `app/src/lib/bridge/story-terms.test.js`.
#[test]
fn language_names_of_a_profile_match_the_sample_bridge() {
    let file: Value = serde_json::from_str(include_str!(
        "../../../../app/tests/fixtures/p-f76/profile-terms.json"
    ))
    .unwrap();
    let root = tempfile::tempdir().unwrap();
    let p = ready(root.path());
    let title = file["profile"]["title"].as_str().unwrap();
    let id = profile(&p, title);
    p.app.call(
        "wiki_alias_add",
        json!({"op_id":op(),"profile_id":id,"text":file["profile"]["other_name"]}),
    );
    let mut names = vec![(id.to_string(), "$profile".to_owned())];
    for step in file["add"].as_array().unwrap() {
        let mut req = draft(&p, title, step["target_text"].as_str().unwrap(), Some(id));
        req["target_lang"] = step["target_lang"].clone();
        let term = p.app.call("tr_term_save", req)["term_id"].clone();
        if step["status"] != "pending" {
            p.app.call(
                "tr_term_status_set",
                json!({"op_id":op(),"story_id":p.story,"term_id":term,"status":step["status"]}),
            );
        }
        names.push((
            term.as_str().unwrap().to_owned(),
            step["as"].as_str().unwrap().to_owned(),
        ));
    }
    let list = |pair: Value| {
        p.app
            .call("tr_term_list", json!({"story_id":p.story,"pair":pair}))
    };
    let read = p.app.call("wiki_profile_get", json!({"profile_id":id}));
    let mut text = json!({
        "first": list(Value::Null),
        "ja": list(json!({"source_lang":"vi","target_lang":"ja"})),
        "other_names": read["other_names"],
    })
    .to_string();
    for (id, name) in names {
        text = text.replace(&id, &name);
    }
    let mut actual: Value = serde_json::from_str(&text).unwrap();
    // Cùng tên gốc thì lõi xếp theo `term_id` ngẫu nhiên, nên so theo nhãn mục.
    for list in ["first", "ja"] {
        actual[list]["terms"]
            .as_array_mut()
            .unwrap()
            .sort_by_key(|term| term["term_id"].as_str().unwrap().to_owned());
    }
    assert_eq!(actual, file["expect"], "{actual:#}");
}

// Đo tay ở miền lớn nhất: chạy bằng `--release -- --ignored --nocapture`.
#[test]
#[ignore = "2000 terms and 3000 profiles, timing only"]
fn times_the_largest_table() {
    let root = tempfile::tempdir().unwrap();
    let p = ready(root.path());
    p.vault
        .write(DbFile::Workspace, |tx| {
            for i in 0..3000 {
                let (id, story) = (Uuid::new_v4(), p.story.to_bytes());
                tx.execute(
                    "INSERT INTO objects(object_id, kind, owner_part, owner_scope_id,
                        created_utc_ms, updated_utc_ms)
                     VALUES(?1, 'wiki_profile', 'm02_wiki', ?2, 1, 1)",
                    params![id.as_bytes(), story],
                )?;
                tx.execute(
                    "INSERT INTO wiki_profiles(profile_id, title, created_utc_ms, updated_utc_ms)
                     VALUES(?1, ?2, 1, 1)",
                    params![id.as_bytes(), format!("Hồ sơ {i:04}")],
                )?;
                if i < 2000 {
                    let input = m10_tr::TermInput {
                        profile_id: Some(id),
                        source_lang: "vi".into(),
                        source_text: format!("Hồ sơ {i:04}"),
                        target_lang: "en".into(),
                        target_text: "Profile".into(),
                        note: None,
                    };
                    m10_tr::save_term(tx, p.story, None, &input)?;
                }
            }
            Ok(())
        })
        .unwrap();
    for _ in 0..3 {
        let start = std::time::Instant::now();
        assert_eq!(
            table(&p.app, p.story)["terms"].as_array().unwrap().len(),
            2000
        );
        let listed = start.elapsed();
        assert_eq!(missing(&p)["total"], 1000);
        eprintln!("list {listed:?}, missing {:?}", start.elapsed() - listed);
    }
}
