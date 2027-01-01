//! Nghiệm thu P-B42 qua IPC trên kho thật.
use super::{Harness, op, package_jobs::finish};
use crate::state::utc_now_ms;
use lilikan_core::{
    common::id::{OpId, StoryId},
    foundation::n1_vault::storage::DbFile,
    foundation::n6_framework::configuration::{
        CfgModuleSetReq, ModuleChange, ModuleLevel, ScopeTarget, cfg_module_set,
    },
};
use serde_json::{Value, json};
use uuid::Uuid;

mod adoption;
mod bodies;
mod merge;
mod sharing;
mod tags;
mod text_links;

pub(super) fn setup(level: ModuleLevel) -> (tempfile::TempDir, Harness, Uuid) {
    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("source");
    std::fs::create_dir(&folder).unwrap();
    let app = Harness::with_picker(&root.path().join("data"), Some(folder));
    app.open_vault();
    let story = serde_json::from_value(
        app.call("lib_story_create", json!({"op_id":op()}))["story_id"].clone(),
    )
    .unwrap();
    turn_wiki_on(&app, story, level);
    (root, app, story)
}
fn turn_wiki_on(app: &Harness, story: Uuid, level: ModuleLevel) {
    cfg_module_set(
        &app.state().session().unwrap().vault,
        CfgModuleSetReq {
            op_id: OpId::new(),
            target: ScopeTarget::Story(StoryId(story)),
            change: ModuleChange::Module {
                module_code: "m02_wiki".into(),
                level: level.into(),
            },
        },
        utc_now_ms().unwrap(),
    )
    .unwrap();
}
pub(super) fn create(app: &Harness, scope: Uuid, title: &str) -> String {
    let id = op();
    let req = json!({"op_id":id,"scope_id":scope,"title":title,"type_codes":[]});
    for _ in 0..2 {
        assert_eq!(
            app.call("wiki_profile_create", req.clone()),
            json!({"profile_id":id})
        );
    }
    id
}
/// Mở lại kho như khi một bản mới hơn đã ghi khả năng mà bản này không biết.
pub(super) fn reopen_read_only(a: &Harness) {
    a.state()
        .session()
        .unwrap()
        .vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO vault_capabilities
                    (capability_key, owner_part, format_version, need_to_write,
                     first_app_version, added_utc_ms)
                 VALUES ('test.unknown', 'test', 1, 1, '9.0.0', 1)",
                [],
            )?;
            Ok(())
        })
        .unwrap();
    a.state().close_vault();
    a.open_vault();
}
fn get(app: &Harness, id: &str) -> Value {
    app.call("wiki_profile_get", json!({"profile_id":id}))
}

// Nghiệm thu P-G47 ca 8, 8b, 9: qua lệnh thật, tên chỉ khác dấu là tên khác.
#[test]
fn a_name_that_differs_only_in_accents_can_be_added() {
    let (_root, a, s) = setup(ModuleLevel::Basic);
    let id = create(&a, s, "Thanh");
    let name = a.call(
        "wiki_alias_add",
        json!({"op_id":op(),"profile_id":id,"text":"Thành"}),
    );
    assert!(name["name_id"].is_string());
    let edit =
        |text: &str| json!({"op_id":op(),"profile_id":id,"name_id":name["name_id"],"text":text});
    let refused = a.invoke("wiki_alias_edit", edit("THANH")).unwrap_err();
    assert_eq!(refused["code"], "conflict.state");
    assert_eq!(a.call("wiki_alias_edit", edit("Thánh")), json!({}));
    assert_eq!(get(&a, &id)["aliases"][0]["text"], "Thánh");
}

// Nghiệm thu P-B42: gửi lại, đổi tên, nhãn, bí danh và vòng đời giữ ID.
#[test]
fn profile_lifecycle() {
    let (_root, a, s) = setup(ModuleLevel::Basic);
    let id = create(&a, s, "Hạnh");
    let add = |text: &str| {
        a.call(
            "wiki_alias_add",
            json!({"op_id":op(),"profile_id":id,"text":text}),
        )
    };
    assert_eq!(add("HẠNH"), json!({"name_id":null}));
    let name = add("Hạnh Nhi");
    assert!(name["name_id"].is_string());
    assert_eq!(add("hạnh nhi"), name);
    let change = |cmd: &str, mut req: Value| {
        req["op_id"] = json!(op());
        req["profile_id"] = json!(id);
        assert_eq!(a.call(cmd, req), json!({}));
    };
    change("wiki_profile_rename", json!({"title":"Thu Hạnh"}));
    change(
        "wiki_profile_types_set",
        json!({"type_codes":["character"]}),
    );
    let profile = get(&a, &id);
    assert_eq!(profile["id"], id);
    assert_eq!(profile["title"], "Thu Hạnh");
    assert_eq!(profile["type_codes"], json!(["character"]));
    let found = a.call("wiki_profile_find", json!({"scope_id":s,"text":"hanh nhi"}));
    assert_eq!(found["matches"][0]["profile_id"], id);
    assert_eq!(found["matches"][0]["role"], "alias");
    change("wiki_profile_archive", json!({"reason":"test"}));
    assert_eq!(get(&a, &id)["archived"], true);
    change("wiki_profile_restore", json!({}));
    assert_eq!(get(&a, &id), profile);
    change(
        "wiki_alias_edit",
        json!({"name_id":name["name_id"],"text":"Bé Hạnh"}),
    );
    let edited = get(&a, &id);
    assert!(
        edited["aliases"]
            .as_array()
            .unwrap()
            .iter()
            .any(|alias| alias["id"] == name["name_id"] && alias["text"] == "Bé Hạnh")
    );
    change("wiki_alias_remove", name);
    // Tên chính cũ trở thành bí danh độc lập sau khi đổi tên.
    let remaining = get(&a, &id);
    assert_eq!(remaining["aliases"].as_array().unwrap().len(), 1);
    assert_eq!(remaining["aliases"][0]["text"], "Hạnh");
}

// Nghiệm thu P-M73: hai lệnh đọc trả phần mới qua IPC, danh mục loại chỉ ở trang đầu.
#[test]
fn reads_carry_list_and_page_data() {
    let (_root, a, s) = setup(ModuleLevel::Basic);
    let id = create(&a, s, "Hạnh");
    create(&a, s, "Sáu");
    a.call(
        "wiki_alias_add",
        json!({"op_id":op(),"profile_id":id,"text":"Bé Hạnh"}),
    );
    let first = a.call("wiki_profile_list", json!({"scope_id":s,"limit":1}));
    let item = &first["items"][0];
    assert_eq!(item["id"], id);
    assert_eq!(item["summary"], Value::Null);
    assert_eq!(item["shared"], false);
    assert_eq!(
        item["other_names"],
        json!([{"text":"Bé Hạnh","merged":false}])
    );
    assert_eq!(first["types"].as_array().unwrap().len(), 7);
    let second = a.call(
        "wiki_profile_list",
        json!({"scope_id":s,"limit":1,"after":first["next"]}),
    );
    assert_eq!(second["items"][0]["title"], "Sáu");
    assert!(second.get("types").is_none());

    let profile = get(&a, &id);
    assert_eq!(profile["updated_utc_ms"], item["updated_utc_ms"]);
    assert_eq!(profile["types"], first["types"]);
    assert_eq!(profile["sections"], json!([]));
    assert_eq!(profile["redirected_from"], Value::Null);
    assert_eq!(profile["suggestions"][0]["code"], "overview");
}

// Nghiệm thu P-B42: danh sách qua ba trang.
#[test]
fn pages_cover_every_id_once() {
    let (_root, a, s) = setup(ModuleLevel::Basic);
    let mut ids: Vec<_> = ["An", "Bình", "Chi", "Đào", "Hạnh"]
        .map(|t| create(&a, s, t))
        .into();
    let mut after = Value::Null;
    let mut got = vec![];
    for count in [2, 2, 1] {
        let page = a.call(
            "wiki_profile_list",
            json!({"scope_id":s,"after":after,"limit":2}),
        );
        let items = page["items"].as_array().unwrap();
        assert_eq!(items.len(), count);
        got.extend(items.iter().map(|i| i["id"].as_str().unwrap().to_owned()));
        after = page["next"].clone();
        assert_eq!(after.is_null(), count == 1);
    }
    ids.sort();
    got.sort();
    assert_eq!(got, ids);
}

// Nghiệm thu P-B42: bộ đọc hiện không từ chối chuỗi rỗng.
#[test]
fn empty_find_follows_provider() {
    let (_root, a, s) = setup(ModuleLevel::Basic);
    assert_eq!(
        a.call("wiki_profile_find", json!({"scope_id":s,"text":""})),
        json!({"matches":[]})
    );
}

// Nghiệm thu P-B42: lỗi lõi của từng lệnh, kể cả chi tiết tính năng tắt.
macro_rules! error_cases {
 ($($cmd:ident),+ $(,)?) => {$(
 #[test]
 fn $cmd(){check_error(stringify!($cmd));}
 )+};
}
error_cases!(
    wiki_profile_create,
    wiki_profile_get,
    wiki_profile_list,
    wiki_profile_find,
    wiki_profile_search,
    wiki_profile_rename,
    wiki_profile_types_set,
    wiki_profile_archive,
    wiki_profile_restore,
    wiki_alias_add,
    wiki_alias_edit,
    wiki_alias_remove
);
fn check_error(cmd: &str) {
    let (_root, a, s) = setup(ModuleLevel::Off);
    let req = json!({
     "scope_id":s, "profile_id":op(), "op_id":op(), "name_id":op(),
     "title":"An", "text":"An", "type_codes":[]
    });
    if ["wiki_profile_list", "wiki_profile_search"].contains(&cmd) {
        assert!(a.invoke(cmd, req).is_ok());
        return;
    }
    let err = a.invoke(cmd, req).unwrap_err();
    let code = match cmd {
        "wiki_profile_create" => {
            assert_eq!(err["detail"], "wiki.prof", "{err}");
            "module.off"
        }
        "wiki_profile_find" => "contract.provider_off",
        _ => "notfound.object",
    };
    assert_eq!(err["code"], code, "{cmd} {err}");
}

// Nghiệm thu P-B42: chụp và nạp bằng registry chung, đọc lại qua IPC.
// Nghiệm thu P-M48 ca 10: hồ sơ giữ nguyên trạng thái không nhãn.
#[test]
fn backup_keeps_aliases() {
    let (root, a, s) = setup(ModuleLevel::Basic);
    let id = create(&a, s, "Hạnh");
    a.call(
        "wiki_alias_add",
        json!({"op_id":op(),"profile_id":id,"text":"Hạnh Nhi"}),
    );
    // Nghiệm thu P-M81: mục con và từ điển qua sao lưu.
    a.call(
        "wiki_section_add",
        json!({"op_id":op(),"profile_id":id,"section_code":"personality"}),
    );
    a.call(
        "wiki_section_create",
        json!({"op_id":op(),"profile_id":id,"parent_code":"personality","name":"Nỗi sợ"}),
    );
    let def = a.call(
        "wiki_definition_create",
        json!({"op_id":op(),"scope_id":s,"name":"Vai trò","kind":"option","options":["Phụ"]}),
    );
    let query = json!({"scope_id":s,"attribute_code":def["attribute_code"]});
    let options = a.call("wiki_option_list", query.clone());
    assert_eq!(options["items"][0]["name"], "Phụ");
    a.call(
        "wiki_attribute_set",
        json!({"op_id":op(),"attribute_id":op(),"profile_id":id,
        "section_code":"personality","attribute_code":def["attribute_code"],
        "value":{"kind":"option","id":options["items"][0]["id"]}}),
    );
    // Nghiệm thu P-K18 ca 1, 5, 7: tóm tắt và trường tạo từ gợi ý qua sao lưu.
    let summary = json!({
        "op_id":op(),"profile_id":id,"summary":"Con gái ông Sáu","expected_summary":null
    });
    twice(&a, "wiki_profile_summary_set", summary);
    let voice = json!({"op_id":op(),"scope_id":s,"suggestion":"voice"});
    assert_eq!(
        twice(&a, "wiki_definition_create", voice),
        json!({"attribute_code":"voice"})
    );
    a.call(
        "wiki_attribute_set",
        json!({"op_id":op(),"attribute_id":op(),"profile_id":id,
        "section_code":"personality","attribute_code":"voice",
        "value":{"kind":"text","text":"Nhỏ nhẹ"}}),
    );
    let suggestions = |app: &Harness| {
        app.call("wiki_definition_list", json!({"scope_id":s}))["suggestions"].clone()
    };
    let offered = suggestions(&a);
    assert_eq!(offered.as_array().unwrap().len(), 27);
    let before = get(&a, &id);
    assert_eq!(before["summary"], "Con gái ông Sáu");
    assert_eq!(before["aliases"][0]["text"], "Hạnh Nhi");
    assert_eq!(before["type_codes"], json!([]));
    let dest = root.path().join("backup");
    let restored = root.path().join("restored");
    for p in [&dest, &restored] {
        std::fs::create_dir(p).unwrap();
    }
    let job = Uuid::new_v4();
    a.call(
        "vault_backup_now",
        json!({
            "op_id":job, "destination":dest, "scope":{"kind":"story","id":s},
            "policy_version":1, "config_version":1
        }),
    );
    let done = finish(&a, job);
    assert_eq!(done["phase"], "done", "{done}");
    let package =
        std::path::Path::new(done["receipt"]["directory"].as_str().unwrap()).join("package");
    let target = Harness::with_picker(&root.path().join("target"), Some(restored.clone()));
    let job = Uuid::new_v4();
    target.call(
        "vault_backup_restore",
        json!({"op_id":job,"package_directory":package,"vault_folder":restored}),
    );
    let result = finish(&target, job);
    assert_eq!(result["phase"], "done", "{result}");
    target.open_vault();
    assert_eq!(target.call("wiki_option_list", query), options);
    assert_eq!(suggestions(&target), offered);
    let after = get(&target, &id);
    assert_eq!(after["type_codes"], json!([]));
    assert_eq!(after, before);
}

// Nghiệm thu P-M81: lỗi từ từng lệnh qua IPC.
macro_rules! check_writes {
 ($($cmd:ident),*) => {$(
 #[test]
 fn $cmd(){
 let (_root,a,s)=setup(ModuleLevel::Off);
 let name=stringify!($cmd);
 let req=json!({"scope_id":s,"op_id":op(),"profile_id":op(),"attribute_id":op(),"section_code":"overview","parent_code":"overview","attribute_code":"gender","name":"An","hidden":true,"kind":"text","options":[]});
 let err=a.invoke(name,req).unwrap_err();
 let expected=if matches!(name,"wiki_definition_create"|"wiki_option_add") {"module.off"}else{"notfound.object"};
 assert_eq!(err["code"],expected,"{err}");
 }
 )*};
}
check_writes!(
    wiki_section_add,
    wiki_section_create,
    wiki_section_body_create,
    wiki_section_move,
    wiki_section_hidden_set,
    wiki_section_rename,
    wiki_attribute_set,
    wiki_profile_summary_set,
    wiki_definition_create,
    wiki_option_add
);

fn disable_wiki(a: &Harness, s: Uuid) {
    set_module(a, s, "m02_wiki", ModuleLevel::Off);
}

fn set_module(a: &Harness, s: Uuid, code: &str, level: ModuleLevel) {
    cfg_module_set(
        &a.state().session().unwrap().vault,
        CfgModuleSetReq {
            op_id: OpId::new(),
            target: ScopeTarget::Story(StoryId(s)),
            change: ModuleChange::Module {
                module_code: code.into(),
                level: level.into(),
            },
        },
        utc_now_ms().unwrap(),
    )
    .unwrap();
}

// P-M81: dùng hồ sơ thật để kiểm lỗi tính năng tắt sau khi tìm được hồ sơ.
#[test]
fn m81_profile_writes_when_off() {
    let (_root, a, s) = setup(ModuleLevel::Basic);
    let id = create(&a, s, "Hạnh");
    disable_wiki(&a, s);
    for cmd in [
        "wiki_section_add",
        "wiki_section_create",
        "wiki_section_body_create",
        "wiki_section_move",
        "wiki_section_rename",
        "wiki_section_hidden_set",
        "wiki_attribute_set",
        "wiki_profile_summary_set",
    ] {
        let req = json!({
            "op_id":op(), "profile_id":id, "section_code":"overview",
            "parent_code":"overview", "name":"An", "hidden":true,
            "attribute_id":op(), "attribute_code":"gender"
        });
        let err = a.invoke(cmd, req).unwrap_err();
        assert_eq!(err["code"], "module.off", "{cmd} {err}");
        assert_eq!(err["detail"], "wiki.prof", "{cmd} {err}");
    }
}

#[test]
fn m81_lists_when_off() {
    let (_root, a, s) = setup(ModuleLevel::Basic);
    disable_wiki(&a, s);
    for cmd in ["wiki_definition_list", "wiki_option_list"] {
        assert_eq!(
            a.invoke(cmd, json!({"scope_id":op(),"attribute_code":"gender"}))
                .unwrap_err()["code"],
            "notfound.object"
        );
        assert!(
            !a.call(cmd, json!({"scope_id":s,"attribute_code":"gender"}))["items"]
                .as_array()
                .unwrap()
                .is_empty()
        );
    }
}
fn twice(a: &Harness, cmd: &str, req: Value) -> Value {
    let first = a.call(cmd, req.clone());
    assert_eq!(a.call(cmd, req), first);
    first
}
#[test]
fn m81_order_and_names() {
    let (_root, a, s) = setup(ModuleLevel::Basic);
    let id = create(&a, s, "Hạnh");
    for parent in ["personality", "trail"] {
        twice(
            &a,
            "wiki_section_add",
            json!({"profile_id":id,"section_code":parent,"op_id":op()}),
        );
    }
    let child =
        |name: &str| json!({"profile_id":id,"parent_code":"personality","name":name,"op_id":op()});
    let mut req = child("Nỗi sợ");
    let code = twice(&a, "wiki_section_create", req.clone())["section_code"].clone();
    req["name"] = json!("Khác");
    for (r, err) in [
        (req, "conflict.state"),
        (child(" noi so "), "conflict.state"),
        (child(" "), "input.invalid"),
    ] {
        assert_eq!(a.invoke("wiki_section_create", r).unwrap_err()["code"], err);
    }
    let second = a.call("wiki_section_create", child("Nhớ"))["section_code"].clone();
    for (parent, pos, expected) in [
        (None, Some(0), vec![second.clone(), code.clone()]),
        (None, None, vec![code.clone(), second.clone()]),
        (Some("trail"), None, vec![code.clone()]),
    ] {
        twice(
            &a,
            "wiki_section_move",
            json!({"profile_id":id,"op_id":op(),"section_code":second,"parent_code":parent,"position":pos}),
        );
        let page = get(&a, &id);
        let children: Vec<_> = page["sections"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|v| v["parent_code"] == "personality")
            .map(|v| (&v["code"], &v["position"]))
            .collect();
        assert_eq!(children.len(), expected.len());
        for (i, (c, p)) in children.into_iter().enumerate() {
            assert_eq!(*c, expected[i]);
            assert_eq!(*p, i);
        }
    }
    twice(
        &a,
        "wiki_section_rename",
        json!({"profile_id":id,"op_id":op(),"section_code":code,"name":"Sợ"}),
    );
    twice(
        &a,
        "wiki_section_hidden_set",
        json!({"profile_id":id,"op_id":op(),"section_code":code,"hidden":true}),
    );
    assert_eq!(
        a.invoke("wiki_section_create", child("so")).unwrap_err()["code"],
        "conflict.state"
    );
    a.call(
        "wiki_profile_archive",
        json!({"profile_id":id,"op_id":op()}),
    );
    assert_eq!(
        a.invoke("wiki_section_create", child("A")).unwrap_err()["code"],
        "notfound.archived"
    );
}

#[test]
fn m81_fields() {
    let (root, a, s) = setup(ModuleLevel::Basic);
    let id = create(&a, s, "Hạnh");
    let other = create(&a, s, "Ông Sáu");
    twice(
        &a,
        "wiki_section_add",
        json!({"profile_id":id,"section_code":"personality","op_id":op()}),
    );
    twice(
        &a,
        "wiki_section_create",
        json!({"profile_id":id,"parent_code":"personality","name":"Nỗi sợ","op_id":op()}),
    );
    let def = |name: &str, kind: &str, options: Value| json!({"scope_id":s,"op_id":op(),"name":name,"kind":kind,"options":options});
    let mut role = def("Vai trò", "option", json!(["Phụ"]));
    let code = twice(&a, "wiki_definition_create", role.clone())["attribute_code"].clone();
    role["options"] = json!(["Chính"]);
    for r in [
        role,
        def("vai tro", "text", json!([])),
        def("A", "option", json!(["Phụ", " phu "])),
    ] {
        assert_eq!(
            a.invoke("wiki_definition_create", r).unwrap_err()["code"],
            "conflict.state"
        );
    }
    let mut option = json!({"scope_id":s,"op_id":op(),"attribute_code":code,"name":"Chính"});
    let oid = twice(&a, "wiki_option_add", option.clone())["option_id"].clone();
    assert_eq!(oid, option["op_id"]);
    option["name"] = json!("Nền");
    assert_eq!(
        a.invoke("wiki_option_add", option).unwrap_err()["code"],
        "conflict.state"
    );
    let attr = op();
    let mut r = json!({"profile_id":id,"section_code":"personality","attribute_code":code,"attribute_id":attr,"op_id":op(),"value":{"kind":"option","id":oid}});
    twice(&a, "wiki_attribute_set", r.clone());
    for (name, kind, val) in [
        ("Người thân", "ref", json!({"kind":"ref","targets":[other]})),
        (
            "Bài hát hay ngâm",
            "text",
            json!({"kind":"text","text":"Mưa"}),
        ),
    ] {
        let field = a.call("wiki_definition_create", def(name, kind, json!([])));
        twice(
            &a,
            "wiki_attribute_set",
            json!({"profile_id":id,"section_code":"personality","attribute_code":field["attribute_code"],"attribute_id":op(),"op_id":op(),"value":val}),
        );
    }
    drop(a);
    let a = Harness::with_picker(&root.path().join("data"), Some(root.path().join("source")));
    a.open_vault();
    let fields = || {
        get(&a, &id)["sections"]
            .as_array()
            .unwrap()
            .iter()
            .find(|v| v["code"] == "personality")
            .unwrap()["fields"]
            .clone()
    };
    assert_eq!(fields()[0]["value"]["name"], "Chính");
    assert_eq!(fields()[1]["value"]["targets"][0]["title"], "Ông Sáu");
    assert_eq!(fields()[2]["value"]["text"], "Mưa");
    r["value"] = Value::Null;
    r["op_id"] = json!(op());
    twice(&a, "wiki_attribute_set", r);
    assert_eq!(fields().as_array().unwrap().len(), 2);
}

// Nghiệm thu P-M81: xóa và đặt lại sau gộp không cho hoàn tác đè giá trị mới.
#[test]
fn m81_reference_after_merge() {
    use lilikan_core::modules::m02_wiki::lifecycle::{count_ref_uses, merge_profiles, undo_merge};
    let (_root, a, s) = setup(ModuleLevel::Basic);
    let owner = create(&a, s, "Hạnh");
    let from = Uuid::parse_str(&create(&a, s, "Ông Sáu")).unwrap();
    let to = Uuid::parse_str(&create(&a, s, "Sáu")).unwrap();
    let session = a.state().session().unwrap();
    let v = &session.vault;
    let field = a.call(
        "wiki_definition_create",
        json!({"op_id":op(),"scope_id":s,"name":"Người thân","kind":"ref","options":[]}),
    );
    a.call(
        "wiki_section_add",
        json!({"op_id":op(),"profile_id":owner,"section_code":"overview"}),
    );
    let attr = op();
    let put = |value: Value| {
        twice(
            &a,
            "wiki_attribute_set",
            json!({"op_id":op(),"profile_id":owner,"attribute_id":attr,"attribute_code":field["attribute_code"],"section_code":"overview","value":value}),
        )
    };
    put(json!({"kind":"ref","targets":[from]}));
    let merge = merge_profiles(v, OpId::new(), from, to, utc_now_ms().unwrap()).unwrap();
    assert_eq!(count_ref_uses(v, to).unwrap(), 1);
    put(Value::Null);
    assert_eq!(count_ref_uses(v, to).unwrap(), 0);
    put(json!({"kind":"ref","targets":[to]}));
    assert_eq!(count_ref_uses(v, to).unwrap(), 1);
    assert_eq!(
        undo_merge(v, merge, utc_now_ms().unwrap())
            .unwrap_err()
            .code,
        "conflict.state"
    );
    a.call(
        "wiki_section_add",
        json!({"op_id":op(),"profile_id":from,"section_code":"personality"}),
    );
    assert!(
        get(&a, &to.to_string())["sections"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v["code"] == "personality")
    );
}

// Nghiệm thu P-M81: không dùng lại lượt thêm mục vừa ghi cho một mã khác.
#[test]
fn m81_add_rejects_reused_operation() {
    let (_root, a, s) = setup(ModuleLevel::Basic);
    let id = create(&a, s, "Hạnh");
    let mut req = json!({"profile_id":id,"op_id":op(),"section_code":"personality"});
    twice(&a, "wiki_section_add", req.clone());
    let before = get(&a, &id);
    req["section_code"] = json!("trail");
    assert_eq!(
        a.invoke("wiki_section_add", req).unwrap_err()["code"],
        "conflict.state"
    );
    assert_eq!(get(&a, &id), before);
}

// P-M81 R1: bỏ qua phản hồi rồi gửi lại trong cùng phiên, kể cả khi lượt đầu giữ mục cũ.
fn check_add_replay(first: &str, changed: &str, inserts: bool) {
    use lilikan_core::foundation::n1_vault::storage::DbFile;
    let (_root, a, s) = setup(ModuleLevel::Basic);
    let id = create(&a, s, "Hạnh");
    let snapshot = || {
        let session = a.state().session().unwrap();
        let (seq, events) = session
            .vault
            .read(DbFile::Workspace, |db| {
                let sql = "SELECT commit_seq, (SELECT count(*) FROM core_events
                       WHERE event_kind='wiki.profile_changed' AND object_id=?)
                       FROM workspace_marks WHERE singleton=1";
                let profile = Uuid::parse_str(&id).unwrap();
                Ok(db.query_row(sql, [profile.as_bytes()], |r| {
                    Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?))
                })?)
            })
            .unwrap();
        (get(&a, &id), seq, events)
    };
    a.call(
        "wiki_section_add",
        json!({"op_id":op(),"profile_id":id,"section_code":"personality"}),
    );
    let before = snapshot();
    let req = json!({"op_id":op(),"profile_id":id,"section_code":first});
    a.call("wiki_section_add", req.clone());
    let after = snapshot();
    if inserts {
        assert_eq!(after.2, before.2 + 1);
    } else {
        assert_eq!(before, after);
    }
    assert_eq!(a.call("wiki_section_add", req.clone()), json!({}));
    assert_eq!(snapshot(), after);
    let mut other = req.clone();
    other["section_code"] = json!(changed);
    let mut moved = req.clone();
    moved["position"] = json!(0);
    for different in [other.clone(), moved] {
        assert_eq!(
            a.invoke("wiki_section_add", different).unwrap_err()["code"],
            "conflict.state"
        );
        assert_eq!(snapshot(), after);
    }
    // Lượt khác bị hủy trước commit không được thay thế yêu cầu đã thành công.
    let bad = json!({"profile_id":id,"op_id":op(),"section_code":""});
    assert_eq!(
        a.invoke("wiki_section_add", bad).unwrap_err()["code"],
        "input.invalid"
    );
    assert_eq!(
        a.invoke("wiki_section_add", other).unwrap_err()["code"],
        "conflict.state"
    );
    a.call("wiki_section_add", req);
    assert_eq!(snapshot(), after);
}

#[test]
fn m81_r1_existing_then_new() {
    check_add_replay("personality", "trail", false);
}

#[test]
fn m81_r1_new_then_existing() {
    check_add_replay("trail", "personality", true);
}
