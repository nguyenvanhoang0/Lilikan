//! Nghiệm thu P-B41 qua IPC trên kho thật.
use super::{Harness, op, package_jobs::finish};
use crate::state::utc_now_ms;
use lilikan_core::{
    common::id::{ContextId, DocId, OpId, StoryId},
    foundation::n1_vault::storage::DbFile,
    foundation::n3_editor::{
        DocTarget, EdDocOpenReq,
        anchor::{self, AnchorRange, Attachment, Boundary},
    },
    foundation::n6_framework::configuration::{
        CfgModuleSetReq, ModuleChange, ModuleLevel, ScopeTarget, cfg_module_set,
    },
};
use serde_json::{Value, json};
use uuid::Uuid;

pub(crate) mod draft_moves;
mod new_draft;
mod review;
mod sharing;
mod uses;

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
                module_code: "m01_idea".into(),
                level: level.into(),
            },
        },
        utc_now_ms().unwrap(),
    )
    .unwrap();
    (root, app, story)
}

fn create(a: &Harness, s: Uuid, title: &str) -> Value {
    a.call(
        "idea_create",
        json!({"scope_id":s,"op_id":op(),"title":title,"body":"Mưa"}),
    )["idea_id"]
        .clone()
}
fn get(a: &Harness, id: &Value) -> Value {
    a.call("idea_get", json!({"idea_id":id}))
}
fn tagged(a: &Harness, s: Uuid) -> Value {
    let id = create(a, s, "Hải đăng");
    let tag = a.call(
        "idea_tag_create",
        json!({"scope_id":s,"op_id":op(),"name":"Biển"}),
    )["tag"]
        .clone();
    assert_eq!(
        a.call("idea_tag_list", json!({"scope_id":s}))["tags"],
        json!([tag])
    );
    assert_eq!(
        a.call(
            "idea_tag_link",
            json!({"op_id":op(),"idea_id":id,"tag_id":tag["id"],"linked":true})
        ),
        json!({})
    );
    a.call(
        "idea_lifecycle_set",
        json!({"op_id":op(),"idea_id":id,"lifecycle_code":"keep"}),
    );
    let detail = get(a, &id);
    assert_eq!(detail["tags"], json!([tag]));
    assert!(detail["idea"].get("tags").is_none());
    assert_eq!(detail["idea"]["lifecycle_code"], "keep");
    assert_eq!(
        detail["use_summary"],
        json!({"used":0,"reference":0,"planned":0})
    );
    id
}
fn list(a: &Harness, s: Uuid, archived: bool, text: &str) -> Value {
    a.call(
        "idea_list",
        json!({"scope_id":s,"archived":archived,"text":text,"limit":10}),
    )["items"]
        .clone()
}

// Nghiệm thu P-B41: gửi lại trước mọi thay đổi khác trên cùng ý.
#[test]
fn replay_creates_one_idea() {
    let (_root, a, s) = setup(ModuleLevel::Adv);
    let id = op();
    let mut req = json!({"scope_id":s,"op_id":id,"body":"Mưa"});
    for _ in 0..2 {
        assert_eq!(a.call("idea_create", req.clone())["idea_id"], id);
    }
    assert_eq!(list(&a, s, false, "").as_array().unwrap().len(), 1);
    req["body"] = json!("Nắng");
    assert_eq!(
        a.invoke("idea_create", req).unwrap_err()["code"],
        "conflict.state"
    );
}

// Nghiệm thu P-B41: tiêu đề lưu khác tên hiển thị, mốc mới dùng ngay cho lượt sau.
#[test]
fn update_uses_stored_title_and_latest_revision() {
    let (_root, a, s) = setup(ModuleLevel::Adv);
    let id = create(&a, s, "   ");
    let idea = &get(&a, &id)["idea"];
    let update = |rev: &Value, title: &Value, body: &str| {
        a.invoke("idea_update",json!({"idea_id":id,"op_id":op(),"expected_rev":rev,"expected_title":title,"title":"Gió","body":body}))
    };
    let first = update(&idea["revision_id"], &idea["title"], "Một").unwrap();
    let second = update(&first["revision_id"], &json!("Gió"), "Hai").unwrap();
    assert_eq!(
        update(&first["revision_id"], &json!("Gió"), "Ba").unwrap_err()["code"],
        "conflict.stale"
    );
    assert_eq!(
        update(&second["revision_id"], &json!("Cũ"), "Ba").unwrap_err()["code"],
        "conflict.state"
    );
    assert_eq!(get(&a, &id)["idea"]["body"], "Hai");
}

// Nghiệm thu P-A80 ca 8: lệnh sửa ý dùng danh sách điểm nối của phiên Soạn thảo đang mở.
#[test]
fn update_relinks_anchors_through_the_registered_hooks() {
    const QUOTE: &str = "Sáu giấu thư.";
    let (_root, a, s) = setup(ModuleLevel::Adv);
    let id = create(&a, s, "Lá thư");
    let update = |body: &str| {
        let idea = &get(&a, &id)["idea"];
        a.call(
            "idea_update",
            json!({"idea_id":id,"op_id":op(),"expected_rev":idea["revision_id"],
                "expected_title":idea["title"],"title":idea["title"],"body":body}),
        )
    };
    update(QUOTE);
    let idea_id: Uuid = serde_json::from_value(id.clone()).unwrap();
    let session = a.state().session().unwrap();
    let target = session
        .vault
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT c.context_id, i.body_doc_id FROM ideas i, contexts c
                 WHERE i.idea_id = ?1 AND c.scope_id = ?2 AND c.context_kind = 'main'",
                [idea_id.as_bytes(), s.as_bytes()],
                |row| {
                    Ok(DocTarget {
                        context_id: ContextId::from_bytes(row.get(0)?),
                        doc_id: DocId::from_bytes(row.get(1)?),
                    })
                },
            )?)
        })
        .unwrap();
    let opened = session
        .editor
        .ed_doc_open(EdDocOpenReq {
            continue_writing: false,
            target,
            pane_id: "main".into(),
            is_main_pane: false,
            workspace_key: None,
        })
        .unwrap();
    let paragraph = opened.content["content"][0]["attrs"]["id"]
        .as_str()
        .unwrap();
    let anchor_id = session
        .vault
        .write(DbFile::Workspace, |tx| {
            let boundary = |offset| Boundary {
                paragraph_id: paragraph.into(),
                offset,
            };
            let range = AnchorRange {
                revision_id: opened.revision_id,
                start: boundary(0),
                end: boundary(QUOTE.chars().count() as i64),
            };
            let now = utc_now_ms().unwrap();
            anchor::create(tx, target, "scene_prose", "m04_tl", &range, now)
        })
        .unwrap();

    let saved = update(&format!("Mưa. {QUOTE}"));
    let moved = session
        .vault
        .read(DbFile::Workspace, |db| anchor::read_current(db, anchor_id))
        .unwrap()
        .unwrap();
    assert_eq!(moved.binding_no, 2);
    assert_eq!(moved.attachment, Attachment::Relinked);
    assert_eq!(json!(moved.range.revision_id), saved["revision_id"]);
    // Vai của cảnh là vùng hai đầu: mở ở đầu đoạn thì nhận chữ thêm ở đầu đoạn (P-G36).
    assert_eq!((moved.range.start.offset, moved.range.end.offset), (0, 18));
}

// Nghiệm thu P-B41: dùng sổ bộ chiếu đã gắn lúc mở kho.
#[test]
fn finds_title_and_tag_then_archives_and_restores() {
    let (_root, a, s) = setup(ModuleLevel::Adv);
    // P-B54: tạo và gắn thẻ qua lệnh thật khi không còn tín hiệu mở kho.
    super::search::drained(&a.state().session().unwrap());
    let id = tagged(&a, s);
    super::search::drained(&a.state().session().unwrap());
    create(&a, s, "Cây xanh");
    super::search::drained(&a.state().session().unwrap());
    for text in ["Hải", "Biển"] {
        let items = list(&a, s, false, text);
        assert_eq!(items.as_array().unwrap().len(), 1, "{items}");
        assert_eq!(items[0]["id"], id);
    }
    let before = get(&a, &id);
    a.call("idea_archive", json!({"op_id":op(),"idea_id":id}));
    assert_eq!(list(&a, s, true, "")[0]["id"], id);
    assert_eq!(list(&a, s, true, "Hải"), json!([]));
    let req = json!({"op_id":op(),"idea_id":id,"lifecycle_code":"later","linked":false,"tag_id":before["tags"][0]["id"],"expected_rev":before["idea"]["revision_id"],"expected_title":"Hải đăng","body":"Gió"});
    for (cmd, code) in [
        ("idea_update", "notfound.archived"),
        ("idea_tag_link", "notfound.archived"),
        ("idea_lifecycle_set", "conflict.state"),
    ] {
        assert_eq!(a.invoke(cmd, req.clone()).unwrap_err()["code"], code);
    }
    a.call("idea_restore", json!({"op_id":op(),"idea_id":id}));
    assert_eq!(get(&a, &id), before);
    a.call(
        "idea_tag_link",
        json!({"op_id":op(),"idea_id":id,"tag_id":before["tags"][0]["id"],"linked":false}),
    );
    assert_eq!(get(&a, &id)["tags"], json!([]));
    super::search::drained(&a.state().session().unwrap());
    a.state().close_vault();
}

// Nghiệm thu P-C34 ca 1: lọc theo `tag_id`, mỗi trang một dòng, đi tiếp bằng con trỏ.
#[test]
fn list_pages_one_tagged_idea_at_a_time() {
    let (_root, a, s) = setup(ModuleLevel::Adv);
    let tag = a.call(
        "idea_tag_create",
        json!({"scope_id":s,"op_id":op(),"name":"Biển"}),
    )["tag"]["id"]
        .clone();
    // Ý không mang thẻ nằm trước, giữa và sau các ý mang thẻ.
    let mut tagged = Vec::new();
    for (title, linked) in [
        ("Cây xanh", false),
        ("Hải đăng", true),
        ("Mái chèo", false),
        ("Lá thư", true),
        ("Bến cũ", true),
        ("Gió chướng", false),
    ] {
        let id = create(&a, s, title);
        if linked {
            a.call(
                "idea_tag_link",
                json!({"op_id":op(),"idea_id":id,"tag_id":tag,"linked":true}),
            );
            tagged.push(id);
        }
    }
    let page = |cursor: &Value, limit: u32| {
        let mut req = json!({"scope_id":s,"archived":false,"tag_id":tag,"limit":limit});
        if !cursor.is_null() {
            req["cursor"] = cursor.clone();
        }
        a.call("idea_list", req)
    };
    let ids = |res: &Value| -> Vec<Value> {
        let items = res["items"].as_array().unwrap();
        items.iter().map(|item| item["id"].clone()).collect()
    };

    let whole = page(&Value::Null, 10);
    let mut paged = Vec::new();
    let mut cursor = Value::Null;
    for left in (0..tagged.len()).rev() {
        let res = page(&cursor, 1);
        // Chỉ trang đầu mang tổng; tổng đếm theo thẻ, không theo mọi ý.
        let total = if paged.is_empty() {
            json!(3)
        } else {
            json!(null)
        };
        assert_eq!(res["total"], total);
        assert_eq!(ids(&res).len(), 1, "{res}");
        paged.extend(ids(&res));
        cursor = res["next"].clone();
        // Sau ý mang thẻ cuối cùng thì hết trang, dù còn ý không mang thẻ.
        assert_eq!(cursor.is_null(), left == 0, "{res}");
    }
    assert_eq!(paged, ids(&whole));
    for id in &tagged {
        assert!(paged.contains(id), "{id}");
    }
}

// Nghiệm thu P-B41: mỗi lệnh nhận riêng một đích không tồn tại.
macro_rules! missing_target {
    ($($cmd:ident),+ $(,)?) => {$(
        #[test]
        fn $cmd() {
            let (_root, a, _) = setup(ModuleLevel::Adv);
            let req = json!({"scope_id":op(),"op_id":op(),"idea_id":op(),"tag_id":op(),"linked":true,"limit":1,"archived":false,"lifecycle_code":"keep","expected_rev":op(),"expected_title":"","body":"An"});
            assert_eq!(a.invoke(stringify!($cmd), req).unwrap_err()["code"],"notfound.object");
        }
    )+};
}
missing_target!(
    idea_get,
    idea_archive,
    idea_restore,
    idea_tag_list,
    idea_list,
    idea_tag_link,
    idea_lifecycle_set,
    idea_update
);

// Nghiệm thu P-B41: từ chối đầu vào sai.
#[test]
fn invalid_fields() {
    let (_root, a, s) = setup(ModuleLevel::Adv);
    assert_eq!(
        a.invoke(
            "idea_tag_create",
            json!({"scope_id":s,"op_id":op(),"name":""})
        )
        .unwrap_err()["code"],
        "input.invalid"
    );
    for (cmd, req) in [
        (
            "idea_list",
            json!({"scope_id":s,"limit":0,"archived":false}),
        ),
        (
            "idea_lifecycle_set",
            json!({"idea_id":create(&a,s,"An"),"op_id":op(),"lifecycle_code":"?"}),
        ),
    ] {
        assert_eq!(
            a.invoke(cmd, req).unwrap_err()["code"],
            "input.invalid",
            "{cmd}"
        );
    }
}

// Nghiệm thu P-B41: tính năng tắt chuyển nguyên chi tiết lỗi.
#[test]
fn preserves_disabled_feature() {
    let (_root, a, s) = setup(ModuleLevel::Off);
    let err = a
        .invoke(
            "idea_create",
            json!({"scope_id":s,"op_id":op(),"body":"An"}),
        )
        .unwrap_err();
    assert_eq!(err["code"], "module.off");
    assert_eq!(err["detail"], "idea.quick");
    let (_root, a, s) = setup(ModuleLevel::Basic);
    // Cách viết mặc định có sẵn vòng đời của ý (P-F62 hàng 17).
    cfg_module_set(
        &a.state().session().unwrap().vault,
        CfgModuleSetReq {
            op_id: OpId::new(),
            target: ScopeTarget::Story(StoryId(s)),
            change: ModuleChange::Feature {
                feature_key: "idea.review".into(),
                enabled: false.into(),
            },
        },
        utc_now_ms().unwrap(),
    )
    .unwrap();
    let err = a
        .invoke(
            "idea_lifecycle_set",
            json!({"idea_id":create(&a,s,"An"),"op_id":op(),"lifecycle_code":"keep"}),
        )
        .unwrap_err();
    assert_eq!(err["code"], "module.off");
    assert_eq!(err["detail"], "idea.review");
}

// Nghiệm thu P-B41: gói Truyện giữ ý, thẻ và vòng đời.
#[test]
fn backup_restores_tagged_idea() {
    let (root, a, s) = setup(ModuleLevel::Adv);
    // Dựng bằng lõi để kiểm registry ngay cả khi lệnh tạo chưa được nối.
    use lilikan_core::modules::m01_idea::{
        CreateIdea, create_idea, create_tag, link_tag, set_idea_lifecycle,
    };
    let session = a.state().session().unwrap();
    let vault = &session.vault;
    let now = utc_now_ms().unwrap();
    let id = create_idea(
        vault,
        CreateIdea {
            op_id: OpId::new(),
            scope_id: s,
            title: Some("Hải đăng"),
            body: "Mưa",
        },
        now,
    )
    .unwrap();
    let tag = create_tag(vault, OpId::new(), s, "Biển").unwrap();
    link_tag(vault, OpId::new(), id, tag.id, true, now).unwrap();
    set_idea_lifecycle(vault, OpId::new(), id, "keep", now).unwrap();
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
    let restored = get(&target, &json!(id));
    assert_eq!(restored["idea"]["body"], "Mưa");
    assert_eq!(restored["idea"]["lifecycle_code"], "keep");
    assert_eq!(restored["tags"], json!([{"id":tag.id,"name":"Biển"}]));
}
