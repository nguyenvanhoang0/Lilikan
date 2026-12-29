//! Nghiệm thu P-A83 qua IPC: hỏi trước khi lưu trữ và hoàn tác xóa Quyển trống.
use lilikan_core::{
    common::id::{OpId, StoryId},
    foundation::{
        n1_vault::storage::DbFile,
        n6_framework::configuration::{
            CfgModuleSetReq, ModuleChange, ModuleLevel, ScopeTarget, cfg_module_set,
        },
    },
};
use rusqlite::params;
use serde_json::{Value, json};
use uuid::Uuid;

use super::{Harness, journal, op};

fn id(value: &Value) -> Uuid {
    serde_json::from_value(value.clone()).unwrap()
}
fn preview(app: &Harness, object: &Value) -> Value {
    app.call("vault_archive_preview", json!({"object_id":object}))
}
fn code(app: &Harness, object: &Value) -> Value {
    app.invoke("vault_archive_preview", json!({"object_id":object}))
        .unwrap_err()["code"]
        .clone()
}

#[test]
fn asks_with_the_numbers_the_archive_page_shows() {
    let root = tempfile::tempdir().unwrap();
    let (app, _) = journal::start(root.path());
    let s = app.call("lib_story_create", json!({"op_id":op()}))["story_id"].clone();
    let c = app.call("lib_story_get", json!({"story_id":s}))["context_id"].clone();
    let mut chapter = Value::Null;
    for number in 1..=12 {
        chapter = app.call("lib_chapter_create", json!({"op_id":op(),"story_id":s}))["chapter_id"]
            .clone();
        app.call(
            "lib_chapter_update",
            json!({"op_id":op(),"story_id":s,"chapter_id":chapter,"title":format!("Tên {number}")}),
        );
    }
    let draft = app.call(
        "ed_doc_create",
        json!({"op_id":op(),"context_id":c,"title":"Phần sau","doc_kind":"prose","language_tag":"vi"}),
    )["doc_id"]
        .clone();
    assert_eq!(
        preview(&app, &draft),
        json!({"item_kind":"doc","title":"Phần sau","versions":1})
    );
    // App chưa có lệnh thêm Doc thứ hai và ghi chú cho Chương.
    app.state()
        .session()
        .unwrap()
        .vault
        .write(DbFile::Workspace, |tx| {
            let (c, h, d) = (id(&c), id(&chapter), id(&draft));
            tx.execute("DELETE FROM doc_placements WHERE doc_id=?1", [d.as_bytes()])?;
            tx.execute(
                "INSERT INTO chapter_docs(context_id,chapter_id,doc_id,role_code,position)
                 VALUES (?1,?2,?3,'part',1)",
                params![c.as_bytes(), h.as_bytes(), d.as_bytes()],
            )?;
            for _ in 0..3 {
                tx.execute(
                    "INSERT INTO chapter_notes(note_id,context_id,chapter_id,body,created_utc_ms,updated_utc_ms)
                     VALUES (?1,?2,?3,'Xem lại',1,1)",
                    params![Uuid::new_v4().as_bytes(), c.as_bytes(), h.as_bytes()],
                )?;
            }
            Ok(())
        })
        .unwrap();
    let seen = preview(&app, &chapter);
    assert_eq!(
        seen,
        json!({"item_kind":"chapter","title":"Tên 12","number":12,
               "attached":{"docs":2,"notes":3,"versions":2},"extra":true})
    );
    app.call("vault_archive", json!({"op_id":op(),"object_id":chapter}));
    let row = app.call("vault_archive_list", json!({"limit":1}))["items"][0].clone();
    assert_eq!(row["object_id"], chapter);
    assert_eq!(row["attached"], seen["attached"]);
    assert_eq!(row["number"], seen["number"]);
    assert_eq!(code(&app, &chapter), "notfound.archived");
    assert_eq!(code(&app, &draft), "input.invalid");
    assert_eq!(code(&app, &json!(Uuid::new_v4())), "notfound.object");
}

#[test]
fn an_empty_volume_is_deleted_and_can_be_undone() {
    let root = tempfile::tempdir().unwrap();
    let (app, _) = journal::start(root.path());
    let s = app.call("lib_story_create", json!({"op_id":op()}))["story_id"].clone();
    let c = app.call("lib_story_get", json!({"story_id":s}))["context_id"].clone();
    let b = app.call("lib_volume_create", json!({"op_id":op(),"story_id":s}))["volume_id"].clone();
    app.call(
        "lib_volume_update",
        json!({"op_id":op(),"story_id":s,"volume_id":b,"title":"Mùa nước"}),
    );
    assert_eq!(preview(&app, &b)["outcome"], "delete_empty");
    let deletion = op();
    let archive = |op_id: &str| {
        app.call(
            "lib_volume_delete",
            json!({"op_id":op_id,"story_id":s,"volume_id":b,"mode":"archive"}),
        )["archived"]
            .clone()
    };
    assert_eq!(archive(&deletion), false);
    assert_eq!(code(&app, &b), "notfound.object");
    let undo = json!({"op_id":op(),"undo_of_op_id":deletion});
    for _ in 0..2 {
        assert_eq!(
            app.call("lib_volume_delete_undo", undo.clone())["volume_id"],
            b
        );
    }
    assert_eq!(preview(&app, &b)["title"], "Mùa nước");
    assert_eq!(
        app.invoke(
            "lib_volume_delete_undo",
            json!({"op_id":op(),"undo_of_op_id":op()})
        )
        .unwrap_err()["code"],
        "conflict.state"
    );

    // Chỉ còn một cảnh dự kiến thì Quyển vào Lưu trữ: điểm nối thật của Timeline phải được hỏi.
    cfg_module_set(
        &app.state().session().unwrap().vault,
        CfgModuleSetReq {
            op_id: OpId::new(),
            target: ScopeTarget::Story(StoryId(id(&s))),
            change: ModuleChange::Module {
                module_code: "m04_tl".into(),
                level: ModuleLevel::Basic.into(),
            },
        },
        crate::state::utc_now_ms().unwrap(),
    )
    .unwrap();
    app.call(
        "tl_scene_create",
        json!({"op_id":op(),"context_id":c,"timeline_name":"Timeline chính",
               "fields":{"title":"Trả kiếm"},"position":{"volume_id":b,"before_scene_id":null}}),
    );
    let seen = preview(&app, &b);
    assert_eq!(seen["outcome"], "archive");
    assert_eq!(seen["chapters"], 0);
    assert_eq!(archive(&op()), true);
    assert_eq!(code(&app, &b), "notfound.archived");
}

#[test]
fn a_read_only_vault_still_answers() {
    let root = tempfile::tempdir().unwrap();
    let (app, _) = journal::start(root.path());
    let s = app.call("lib_story_create", json!({"op_id":op()}))["story_id"].clone();
    let b = app.call("lib_volume_create", json!({"op_id":op(),"story_id":s}))["volume_id"].clone();
    let h = app.call(
        "lib_chapter_create",
        json!({"op_id":op(),"story_id":s,"volume_id":b}),
    )["chapter_id"]
        .clone();
    let expected = (preview(&app, &h), preview(&app, &b));
    app.state()
        .session()
        .unwrap()
        .vault
        .write(DbFile::Workspace, |tx| {
            Ok(tx.execute_batch(
                "INSERT INTO vault_capabilities
                 (capability_key,owner_part,format_version,need_to_write,first_app_version,added_utc_ms)
                 VALUES ('test.unknown','test',1,1,'9.0.0',1)",
            )?)
        })
        .unwrap();
    app.state().close_vault();
    assert_eq!(app.open_vault()["status"], "opened");
    assert!(app.state().session().unwrap().vault.is_read_only());
    assert_eq!((preview(&app, &h), preview(&app, &b)), expected);
    assert_eq!(expected.1["chapters"], 1);
    assert_eq!(
        app.invoke(
            "lib_volume_delete_undo",
            json!({"op_id":op(),"undo_of_op_id":op()})
        )
        .unwrap_err()["code"],
        "vault.read_only"
    );
}
