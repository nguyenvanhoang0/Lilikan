//! Nghiệm thu P-B42 qua IPC trên kho thật.
use super::{Harness, op, package_jobs::finish};
use crate::state::utc_now_ms;
use lilikan_core::{
    common::id::{OpId, StoryId},
    foundation::n6_framework::configuration::{
        CfgModuleSetReq, ModuleChange, ModuleLevel, ScopeTarget, cfg_module_set,
    },
};
use serde_json::{Value, json};
use uuid::Uuid;

fn setup(level: ModuleLevel) -> (tempfile::TempDir, Harness, Uuid) {
    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("source");
    std::fs::create_dir(&folder).unwrap();
    let app = Harness::with_picker(&root.path().join("data"), Some(folder));
    app.open_vault();
    let story = serde_json::from_value(
        app.call("lib_story_create", json!({"op_id":op()}))["story_id"].clone(),
    )
    .unwrap();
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
    (root, app, story)
}
fn create(app: &Harness, scope: Uuid, title: &str) -> String {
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
fn get(app: &Harness, id: &str) -> Value {
    app.call("wiki_profile_get", json!({"profile_id":id}))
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
    assert_eq!(add("Hanh"), json!({"name_id":null}));
    let name = add("Hạnh Nhi");
    assert!(name["name_id"].is_string());
    assert_eq!(add("Hanh Nhi"), name);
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
    let err = a.invoke(cmd, req).unwrap_err();
    let code = match cmd {
        "wiki_profile_create" => {
            assert_eq!(err["detail"], "wiki.prof", "{err}");
            "module.off"
        }
        "wiki_profile_list" | "wiki_profile_find" => "contract.provider_off",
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
    let before = get(&a, &id);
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
    let after = get(&target, &id);
    assert_eq!(after["type_codes"], json!([]));
    assert_eq!(after, before);
}
