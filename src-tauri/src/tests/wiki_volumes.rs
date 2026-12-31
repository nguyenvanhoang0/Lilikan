//! Nghiệm thu P-M87 qua IPC: hồ sơ theo Quyển đi cùng mọi lệnh xóa, Lưu trữ và hoàn tác Quyển.
use super::*;
use crate::state::utc_now_ms;
use lilikan_core::{
    common::id::{OpId, StoryId, VolumeId},
    foundation::{
        n1_vault::storage::DbFile,
        n6_framework::configuration::{
            CfgModuleSetReq, ModuleChange, ModuleLevel, ScopeTarget, cfg_module_set,
        },
    },
    modules::m01_idea::place_idea_in_volume,
};

struct Shelf {
    /// Khai trước `root` để kho đóng xong rồi thư mục mới bị xóa.
    app: Harness,
    root: tempfile::TempDir,
    story: Value,
    /// Quyển 1 và Quyển 2, đều chưa có Chương.
    volumes: [Value; 2],
}

impl Shelf {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir(root.path().join("source")).unwrap();
        let app = Self::start(&root);
        let story = app.call("lib_story_create", json!({"op_id":op()}))["story_id"].clone();
        // Đặt tên ngay, vì lệnh Thêm Quyển mở lại Quyển trống chưa có tên.
        let volumes = ["Quyển 1", "Quyển 2"].map(|title| {
            let id =
                app.call("lib_volume_create", json!({"op_id":op(),"story_id":story}))["volume_id"]
                    .clone();
            app.call(
                "lib_volume_update",
                json!({"op_id":op(),"story_id":story,"volume_id":id,"title":title}),
            );
            id
        });
        let shelf = Self {
            root,
            app,
            story,
            volumes,
        };
        shelf.wiki(
            ScopeTarget::Story(StoryId(typed(&shelf.story))),
            ModuleLevel::Basic,
        );
        shelf
    }

    fn start(root: &tempfile::TempDir) -> Harness {
        let app = Harness::with_picker(&root.path().join("data"), Some(root.path().join("source")));
        app.open_vault();
        app
    }

    fn reopen(mut self) -> Self {
        drop(self.app);
        self.app = Self::start(&self.root);
        self
    }

    fn wiki(&self, target: ScopeTarget, level: ModuleLevel) {
        self.module("m02_wiki", target, level);
    }

    fn module(&self, code: &str, target: ScopeTarget, level: ModuleLevel) {
        cfg_module_set(
            &self.app.state().session().unwrap().vault,
            CfgModuleSetReq {
                op_id: OpId::new(),
                target,
                change: ModuleChange::Module {
                    module_code: code.into(),
                    level: level.into(),
                },
            },
            utc_now_ms().unwrap(),
        )
        .unwrap();
    }

    fn create(&self, title: &str, volume: &Value) -> Value {
        let mut req = json!({"op_id":op(),"scope_id":self.story,"title":title,"type_codes":[]});
        if !volume.is_null() {
            req["volume_id"] = volume.clone();
        }
        let res = self.app.call("wiki_profile_create", req.clone());
        assert_eq!(self.app.call("wiki_profile_create", req), res);
        res["profile_id"].clone()
    }

    fn place(&self, profile: &Value, volume: &Value) -> Value {
        self.app.call(
            "wiki_profile_volume_set",
            json!({"op_id":op(),"profile_id":profile,"volume_id":volume}),
        )["previous_volume_id"]
            .clone()
    }

    fn list(&self, volume: &Value) -> Vec<Value> {
        let mut req = json!({"scope_id":self.story});
        if !volume.is_null() {
            req["volume_id"] = volume.clone();
        }
        self.app.call("wiki_profile_list", req)["items"]
            .as_array()
            .unwrap()
            .clone()
    }

    fn volume_of(&self, profile: &Value) -> Value {
        self.list(&Value::Null)
            .into_iter()
            .find(|item| item["id"] == *profile)
            .unwrap()["volume_id"]
            .clone()
    }

    fn delete_req(&self, volume: &Value, mode: &str) -> Value {
        json!({"op_id":op(),"story_id":self.story,"volume_id":volume,"mode":mode})
    }

    /// Số Chương, hồ sơ, ý, cảnh đang xếp ở Quyển, và khóa xếp của các cảnh.
    fn held(&self, volume: &Value) -> ([i64; 4], String) {
        let volume = VolumeId(typed(volume));
        let vault = self.app.state().session().unwrap().vault.clone();
        vault
            .read(DbFile::Workspace, |db| {
                Ok(db.query_row(
                    "SELECT (SELECT count(*) FROM chapter_placements WHERE volume_id=?1),
                            (SELECT count(*) FROM wiki_placements WHERE volume_id=?1),
                            (SELECT count(*) FROM idea_placements WHERE volume_id=?1),
                            count(*), coalesce(group_concat(title||plan_sort_key,' ' ORDER BY title),'')
                     FROM tl_scenes WHERE volume_id=?1",
                    [volume.to_bytes()],
                    |row| {
                        Ok((
                            [row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?],
                            row.get(4)?,
                        ))
                    },
                )?)
            })
            .unwrap()
    }

    fn sql(&self, batch: &str) {
        let vault = self.app.state().session().unwrap().vault.clone();
        vault
            .write(DbFile::Workspace, |tx| Ok(tx.execute_batch(batch)?))
            .unwrap();
    }
}

fn typed<T: serde::de::DeserializeOwned>(value: &Value) -> T {
    serde_json::from_value(value.clone()).unwrap()
}

// Ca 1, 10: xóa Quyển, dời một hồ sơ, hoàn tác xóa chỉ trả lại hồ sơ chưa dời.
#[test]
fn deleting_a_volume_and_undoing_moves_only_untouched_profiles() {
    let shelf = Shelf::new();
    let [one, two] = shelf.volumes.clone();
    let market = shelf.create("Chợ Nổi", &two);
    let wharf = shelf.create("Bến đò", &two);
    let shelf = shelf.reopen();
    assert_eq!(shelf.volume_of(&market), two);
    assert!(shelf.list(&one).is_empty());

    let req = shelf.delete_req(&two, "move_to_story");
    assert_eq!(
        shelf.app.call("lib_volume_delete", req.clone())["archived"],
        false
    );
    let shelf = shelf.reopen();
    assert_eq!(shelf.volume_of(&market), Value::Null);
    assert_eq!(shelf.place(&market, &one), Value::Null);
    shelf.app.call(
        "lib_volume_delete_undo",
        json!({"op_id":op(),"undo_of_op_id":req["op_id"]}),
    );
    let shelf = shelf.reopen();
    assert_eq!(shelf.volume_of(&market), one);
    assert_eq!(shelf.volume_of(&wharf), two);
    assert_eq!(shelf.place(&market, &Value::Null), one);
}

// Ca 11: Quyển chỉ có hồ sơ vẫn vào Lưu trữ như bản xem trước nói; khôi phục trả hồ sơ về (P-G33).
// Ca 20: hoàn tác lượt khôi phục trả hồ sơ về Truyện.
#[test]
fn archiving_a_volume_releases_its_profiles() {
    let shelf = Shelf::new();
    let two = shelf.volumes[1].clone();
    let market = shelf.create("Chợ Nổi", &two);
    let preview = shelf
        .app
        .call("vault_archive_preview", json!({"object_id":two}));
    assert_eq!(preview["outcome"], "archive", "{preview}");
    let req = shelf.delete_req(&two, "archive");
    assert_eq!(shelf.app.call("lib_volume_delete", req)["archived"], true);
    assert_eq!(shelf.volume_of(&market), Value::Null);

    let restore = op();
    shelf.app.call(
        "vault_restore",
        json!({"op_id":restore,"object_id":two,"outside_volume":false}),
    );
    assert_eq!(shelf.volume_of(&market), two);
    shelf.app.call(
        "vault_archive",
        json!({"op_id":op(),"object_id":two,"undo_of_op_id":restore}),
    );
    let shelf = shelf.reopen();
    assert_eq!(shelf.volume_of(&market), Value::Null);
}

// Nghiệm thu P-G33 ca 1 qua lệnh thật: sáu Chương, hai hồ sơ, ba ý, bốn cảnh dự kiến cùng về Quyển,
// khi Hoàn tác ngay và khi khôi phục sau lúc mở lại kho.
#[test]
fn taking_a_volume_back_returns_everything_it_held() {
    let shelf = Shelf::new();
    let two = shelf.volumes[1].clone();
    let story = StoryId(typed(&shelf.story));
    shelf.module("m04_tl", ScopeTarget::Story(story), ModuleLevel::Basic);
    let context = shelf.app.call("lib_story_get", json!({"story_id":story}))["context_id"].clone();
    for number in 1..=6 {
        let chapter = shelf.app.call(
            "lib_chapter_create",
            json!({"op_id":op(),"story_id":story,"context_id":null,"volume_id":two}),
        )["chapter_id"]
            .clone();
        // Chương trống chưa có tên được dùng lại ở lần tạo kế.
        shelf.app.call(
            "lib_chapter_update",
            json!({"op_id":op(),"story_id":story,"chapter_id":chapter,
                   "title":format!("Chương {number}")}),
        );
    }
    for title in ["Chợ Nổi", "Bến đò"] {
        shelf.create(title, &two);
    }
    for body in ["Mưa đầu mùa", "Chiếc đò mục", "Người lái đò"] {
        let idea = shelf.app.call(
            "idea_create",
            json!({"op_id":op(),"scope_id":story,"body":body}),
        )["idea_id"]
            .clone();
        place_idea_in_volume(
            &shelf.app.state().session().unwrap().vault,
            OpId::new(),
            typed(&idea),
            typed(&context),
            typed(&two),
            utc_now_ms().unwrap(),
        )
        .unwrap();
    }
    for title in ["Gặp lại", "Qua sông", "Lời hứa", "Trả kiếm"] {
        shelf.app.call(
            "tl_scene_create",
            json!({"op_id":op(),"context_id":context,"timeline_name":"Mạch",
                   "fields":{"title":title},
                   "position":{"volume_id":two,"before_scene_id":null}}),
        );
    }
    let before = shelf.held(&two);
    assert_eq!(before.0, [6, 2, 3, 4]);

    let take_back = |shelf: &Shelf| {
        shelf.app.call(
            "vault_restore",
            json!({"op_id":op(),"object_id":two,"outside_volume":false}),
        );
        assert_eq!(shelf.held(&two), before);
    };
    let req = shelf.delete_req(&two, "archive");
    shelf.app.call("lib_volume_delete", req);
    assert_eq!(shelf.held(&two).0, [6, 0, 0, 0]);
    take_back(&shelf);
    let req = shelf.delete_req(&two, "archive");
    shelf.app.call("lib_volume_delete", req);
    let shelf = shelf.reopen();
    take_back(&shelf);
}

// Ca 12: N2 lỗi sau khi điểm nối đã gỡ chỗ thì cả lượt quay lui.
#[test]
fn a_failed_volume_operation_keeps_every_placement() {
    let shelf = Shelf::new();
    let two = shelf.volumes[1].clone();
    let market = shelf.create("Chợ Nổi", &two);
    shelf.sql(
        "CREATE TRIGGER fail_history BEFORE INSERT ON structure_ops
         WHEN NOT EXISTS (SELECT 1 FROM wiki_placements)
         BEGIN SELECT RAISE(ABORT, 'history failed'); END",
    );
    for mode in ["move_to_story", "archive"] {
        let req = shelf.delete_req(&two, mode);
        shelf.app.invoke("lib_volume_delete", req).unwrap_err();
        assert_eq!(shelf.volume_of(&market), two, "{mode}");
    }
    shelf.sql("DROP TRIGGER fail_history");
    let req = shelf.delete_req(&two, "move_to_story");
    shelf.app.call("lib_volume_delete", req);
    assert_eq!(shelf.volume_of(&market), Value::Null);
}

// Ca 13: Quyển sinh ra từ lượt gom đã có hồ sơ thì hoàn tác gom giữ Quyển lại.
#[test]
fn undoing_a_gather_keeps_a_volume_with_profiles() {
    let shelf = Shelf::new();
    let story = &shelf.story;
    let context = shelf.app.call("lib_story_get", json!({"story_id":story}))["context_id"].clone();
    let chapter = shelf.app.call(
        "lib_chapter_create",
        json!({"op_id":op(),"story_id":story,"context_id":null,"volume_id":null}),
    )["chapter_id"]
        .clone();
    let stamp = shelf.app.call(
        "lib_chapter_list",
        json!({"story_id":story,"context_id":null,"scope":"story","volume_id":null}),
    )["stamp"]
        .clone();
    let req = json!({"op_id":op(),"story_id":story,"context_id":context,"stamp":stamp,
        "volume":{"kind":"new"},"moves":[{"chapter_id":chapter,"before_chapter_id":null}]});
    let volume = shelf.app.call("lib_chapters_move", req.clone())["volume_id"].clone();
    let market = shelf.create("Chợ Nổi", &volume);
    shelf.app.call(
        "lib_chapters_move_undo",
        json!({"op_id":op(),"move_op_id":req["op_id"]}),
    );
    assert_eq!(shelf.volume_of(&market), volume);
    assert_eq!(shelf.list(&volume).len(), 1);
}

// Ca 5, 9, 21: mã lỗi đi nguyên qua IPC.
#[test]
fn placement_errors_pass_through() {
    let shelf = Shelf::new();
    let [one, two] = shelf.volumes.clone();
    let market = shelf.create("Chợ Nổi", &one);
    let place = |volume: &Value| {
        shelf.app.invoke(
            "wiki_profile_volume_set",
            json!({"op_id":op(),"profile_id":market,"volume_id":volume}),
        )
    };
    let missing = place(&json!(op())).unwrap_err();
    assert_eq!(missing["code"], "input.invalid");
    assert_eq!(missing["fields"][0]["field"], "volume_id");
    let error = shelf
        .app
        .invoke("wiki_profile_list", json!({"volume_id":one}))
        .unwrap_err();
    assert_eq!(error["code"], "input.invalid");
    shelf.wiki(
        ScopeTarget::Volume(typed::<VolumeId>(&two)),
        ModuleLevel::Off,
    );
    assert_eq!(place(&two).unwrap_err()["code"], "module.off");
    assert_eq!(shelf.volume_of(&market), one);
}
